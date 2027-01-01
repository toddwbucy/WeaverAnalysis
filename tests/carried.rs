//! conforms: analysis-the-rules-members-cross
//!
//! What the operator's rules read of a line crosses beside its pairs, per
//! `weaver-analysis-Spec` section 3 as of 2026-12-31. **The two files are
//! WeaverAgent's**: a made-up run of Chat as the agent writes it, and the same
//! lines as its tee writes them, copied byte for byte. What they do not reach,
//! the bounds of a frame, is held by lines made here to the byte.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const TRACE: &str = include_str!("fixtures/chat-lines-trace.ndjson");
const TEE: &str = include_str!("fixtures/chat-lines-tee.ndjson");
const SAVED: &str = "2026-12-31T08:00:00.000Z-example-0000000000000000";

/// What `preload` writes of a record, what it says on standard error, and
/// whether it did well.
fn ask(record: &str, more: &[&str]) -> (String, String, bool) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let one = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("weaver-carried-{}-{one}", std::process::id()));
    std::fs::write(&path, record).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["preload", path.to_str().unwrap(), "-"])
        .args(more)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (text(out.stdout), text(out.stderr), out.status.success())
}

/// The stream line by line with its opener first, or the refusal.
fn preload(record: &str, more: &[&str]) -> Result<Vec<String>, String> {
    let (wire, said, well) = ask(record, more);
    if !well {
        assert_eq!(wire, "", "a refusal wrote to the channel");
        return Err(said);
    }
    let mut lines: Vec<String> = wire.split_inclusive('\n').map(str::to_owned).collect();
    lines.pop().expect("the seal");
    Ok(lines)
}

/// The trace after a run of one turn that made the save point it opened on.
fn over_a_save_point() -> String {
    let mut lines: Vec<Value> = TRACE
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let line = |sequence: usize, kind: &str, turn: Option<&str>, payload: Value| {
        let mut line = json!({"session": "s-example", "run": SAVED,
            "sequence": sequence.to_string(), "kind": kind, "payload": payload});
        if let Some(turn) = turn {
            line["turn"] = turn.into();
        }
        line
    };
    let before = [
        line(0, "load", None, lines[0]["payload"].clone()),
        line(1, "turn.started", Some("t-1"), json!({"request": "Hello."})),
        line(
            2,
            "turn.closed",
            Some("t-1"),
            json!({"close": "clean", "reply": null}),
        ),
        line(3, "unload", None, json!({})),
    ];
    lines[0]["payload"]["lineage"] = json!({"save_point": "ab".repeat(32), "run": SAVED,
        "sequence": 3, "turn": 1, "named_at_restore": false});
    let all = before.iter().chain(&lines);
    all.map(|line| format!("{line}\n")).collect()
}

/// The two files are the ones that were given, to the byte.
#[test]
fn the_two_files_are_the_agents_own() {
    for (text, sum) in [
        (
            TRACE,
            "a3461008416391daa665d9aa316db2784181c7bd17168ab0f2c3945be6196b94",
        ),
        (
            TEE,
            "871d5039c5ee128613804965c90936251fc6c4a0bc951e981abb1f1d64e37732",
        ),
    ] {
        assert_eq!(format!("{:x}", Sha256::digest(text.as_bytes())), sum);
    }
}

/// **A rebuild sends what the tee sent, byte for byte**, the session's name
/// apart, and its opener names the whole rule.
///
/// Perturbation: leave out `carried` or `elided`, write them before the pairs,
/// name an elided path that the payload lacks, or leave the opener as it was,
/// and this fails.
#[test]
fn a_rebuild_sends_the_tees_own_lines() {
    let lines = preload(TRACE, &["--as", "s-other"]).unwrap();
    let opener: Value = serde_json::from_str(&lines[0]).unwrap();
    let load: Value = serde_json::from_str(TRACE.lines().next().unwrap()).unwrap();
    assert_eq!(opener["election"], load["payload"]["tee"]);
    let sent: String = lines[1..].concat();
    assert_eq!(
        sent.replace(r#""session":"s-other""#, r#""session":"s-example""#),
        TEE
    );
}

/// **A play-on sends them too**, up to the close of its cut: what stands
/// between that close and the next turn does not land.
///
/// Perturbation: refuse a rule with `carried`, and this fails.
#[test]
fn a_play_on_sends_the_tees_own_lines() {
    let record = over_a_save_point();
    let run = serde_json::from_str::<Value>(TRACE.lines().next().unwrap()).unwrap()["run"].clone();
    let tee: Vec<&str> = TEE.split_inclusive('\n').collect();
    for (turn, held) in [(1, 7), (2, 14)] {
        let cut = format!("{}:{turn}", run.as_str().unwrap());
        let lines = preload(&record, &["--through", &cut, "--over-save-point"]).unwrap();
        assert_eq!(lines[1..].concat(), tee[..held].concat(), "turn {turn}");
    }
}

/// A record of a `load` with this rule, and one line of a kind.
fn record(rule: &Value, kind: &str, payload: &str) -> String {
    format!(
        "{}\n{{\"session\":\"s\",\"run\":\"r\",\"sequence\":\"1\",\"kind\":\"{kind}\",\"payload\":{payload}}}\n",
        json!({"session": "s", "run": "r", "sequence": "0", "kind": "load", "payload": {"tee": rule}})
    )
}

/// The one line as it crossed, under a session of the length given.
fn crossed(rule: &Value, kind: &str, payload: &str, session: &str) -> Option<String> {
    let lines = preload(&record(rule, kind, payload), &["--as", session]).unwrap();
    let holds = format!(r#""kind":"{kind}""#);
    lines[1..]
        .iter()
        .find(|line| line.contains(&holds))
        .cloned()
}

/// What stands in `carried` by name, and in `elided`.
fn members(line: &str) -> (Vec<String>, Vec<String>) {
    let line: Value = serde_json::from_str(line).unwrap();
    let carried = line
        .get("carried")
        .map(|of| of.as_object().unwrap().keys().cloned().collect());
    let elided = line
        .get("elided")
        .map(|of| serde_json::from_value(of.clone()).unwrap());
    (carried.unwrap_or_default(), elided.unwrap_or_default())
}

fn rule(all: bool, keys: Value, kind: &str, paths: &[&str]) -> Value {
    json!({"all_kinds": all, "keys": keys, "carried": [{"kind": kind, "paths": paths}]})
}

/// A JSON string that takes so many bytes, its quotes among them.
fn wide(bytes: usize) -> String {
    format!("\"{}\"", "x".repeat(bytes - 2))
}

/// What a pair under a key of one letter takes: `"a":`, the value and a comma.
fn pair(value: usize) -> usize {
    3 + 1 + value + 1
}

fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|name| (*name).to_owned()).collect()
}

/// **One value may take 61,440 bytes**, and one of a byte more is named, once
/// where the rule names its path twice.
///
/// Perturbation: move the bound by one either way, or read a path as often as
/// it is named, and this fails.
#[test]
fn a_value_past_its_bound_is_named() {
    let rule = rule(true, json!([]), "k", &["a", "a", "b"]);
    for (bytes, carried, elided) in [
        (61_440, names(&["a", "b"]), names(&[])),
        (61_441, names(&["b"]), names(&["a"])),
    ] {
        let payload = format!(r#"{{"a":{},"b":1}}"#, wide(bytes));
        let line = crossed(&rule, "k", &payload, "d").unwrap();
        assert_eq!(members(&line), (carried, elided), "{bytes}");
    }
}

/// **The pairs of the rules may take 131,072 bytes together**, and one left
/// out stops none after it.
///
/// Perturbation: move the bound by one either way, or stop at the first path
/// left out, and this fails.
#[test]
fn the_pairs_together_stay_within_their_bound() {
    let rule = rule(true, json!([]), "k", &["a", "b", "c", "d"]);
    let last = 131_072 - 2 * pair(60_000) - pair(0);
    for (bytes, carried, elided) in [
        (last, names(&["a", "b", "c"]), names(&["d"])),
        (last + 1, names(&["a", "b", "d"]), names(&["c"])),
    ] {
        let of = wide(60_000);
        let payload = format!(r#"{{"a":{of},"b":{of},"c":{},"d":1}}"#, wide(bytes));
        let line = crossed(&rule, "k", &payload, "d").unwrap();
        assert_eq!(members(&line), (carried, elided), "{bytes}");
    }
}

/// A line whose own part, its envelope and the pair `w` with the newline, takes
/// so many bytes under the record's session, with `a` and `b` beside it.
fn beside(own: usize, a: usize, b: usize) -> String {
    let least =
        r#"{"envelope":{"session":"s","run":"r","kind":"k","sequence":"1"},"pairs":{"w":}}"#;
    let w = wide(own - least.len() - 1);
    format!(r#"{{"w":{w},"a":{},"b":{}}}"#, wide(a), wide(b))
}

/// **The whole line may take 204,800 bytes, with the names of all it may leave
/// out**, and the measure is the recorded line's: a rebuild under a longer name
/// leaves out what the tee did.
///
/// Perturbation: move the bound by one either way, leave the names or the
/// marks of the two members out of the count, or measure the line under the
/// name asked for, and this fails.
#[test]
fn a_line_stays_within_its_bound_as_it_was_recorded() {
    let rule = rule(
        true,
        json!([{"kind": "k", "paths": ["w"]}]),
        "k",
        &["a", "b"],
    );
    let own = 100_000;
    // Less `,"carried":{}`, `,"elided":[]`, and `"a",` with `"b",`.
    let room = 204_800 - own - 13 - 12 - 8;
    let last = room - pair(50_000) - pair(0);
    for session in ["s", "a-far-longer-name-than-the-one-that-the-record-has"] {
        for (bytes, carried, elided) in [
            (last, names(&["a", "b"]), names(&[])),
            (last + 1, names(&["a"]), names(&["b"])),
        ] {
            let payload = beside(own, 50_000, bytes);
            let line = crossed(&rule, "k", &payload, session).unwrap();
            assert_eq!(members(&line), (carried, elided), "{bytes} under {session}");
        }
    }
}

/// **A line whose own part passes 196,608 bytes gains nothing and names
/// nothing.** At the number it still does both.
///
/// Perturbation: move the bound by one either way, and this fails.
#[test]
fn a_line_too_long_by_itself_gains_nothing() {
    let rule = rule(
        true,
        json!([{"kind": "k", "paths": ["w"]}]),
        "k",
        &["a", "b"],
    );
    for session in ["s", "a-far-longer-name-than-the-one-that-the-record-has"] {
        for (own, carried, elided) in [
            (196_608, names(&["a"]), names(&["b"])),
            (196_609, names(&[]), names(&[])),
        ] {
            let line = crossed(&rule, "k", &beside(own, 5, 9_000), session).unwrap();
            let grown = session.len() - 1;
            if own == 196_609 {
                assert_eq!(line.len(), own + grown, "the line is the election's own");
            }
            assert_eq!(members(&line), (carried, elided), "{own} under {session}");
        }
    }
}

/// **A line of a kind that a rule reads crosses under every election**, and
/// what the election names stays in `pairs` alone. A path that the payload
/// lacks is in neither member, and the first entry of a kind holds.
///
/// Perturbation: drop the line where the election does not name its kind, name
/// an elected path twice, or read a later entry, and this fails.
#[test]
fn a_rule_brings_its_kind_across_under_every_election() {
    let bare = |line: Option<String>| -> Value {
        let mut line: Value = serde_json::from_str(&line.expect("the line crosses")).unwrap();
        line.as_object_mut().unwrap().remove("envelope");
        line
    };
    let payload = r#"{"a":{"b":1.50},"c":[2]}"#;
    let none = rule(false, json!([]), "k", &["c", "a.b", "a.z", "c"]);
    let line = crossed(&none, "k", payload, "d").unwrap();
    assert!(
        line.contains(r#""pairs":{},"carried":{"a.b":1.50,"c":[2]}}"#),
        "{line}"
    );
    let elected = rule(
        false,
        json!([{"kind": "k", "paths": ["c"]}]),
        "k",
        &["c", "a.b"],
    );
    assert_eq!(
        bare(crossed(&elected, "k", payload, "d")),
        json!({"pairs": {"c": [2]}, "carried": {"a.b": 1.5}})
    );
    // A rule that copies the envelope alone names no path.
    let bare_rule = rule(false, json!([]), "k", &[]);
    assert_eq!(
        bare(crossed(&bare_rule, "k", payload, "d")),
        json!({"pairs": {}})
    );
    let mut twice = rule(true, json!([]), "k", &["c"]);
    let later = json!({"kind": "k", "paths": ["a"]});
    twice["carried"].as_array_mut().unwrap().push(later);
    assert_eq!(
        bare(crossed(&twice, "k", payload, "d")),
        json!({"pairs": {}, "carried": {"c": [2]}})
    );
}

/// **What the tee holds back stays back**: a `save_point`, an `admin.act` and a
/// `tool.files` never cross, a `turn.path` and a `match` cross as their envelopes only, and
/// a kind that crosses whole says nothing twice.
///
/// Perturbation: ask the rules before the kinds that never cross, or give an
/// envelope what a rule reads, and this fails.
#[test]
fn a_rule_widens_no_kind_that_is_held_back() {
    for kind in ["save_point", "admin.act", "tool.files"] {
        let rule = rule(true, json!([]), kind, &["a"]);
        assert_eq!(crossed(&rule, kind, r#"{"a":1}"#, "d"), None, "{kind}");
    }
    for kind in ["turn.path", "match"] {
        let rule = rule(false, json!([]), kind, &["a"]);
        let line = crossed(&rule, kind, r#"{"a":1}"#, "d").expect("its envelope crosses");
        assert!(line.ends_with("\"pairs\":{}}\n"), "{line}");
    }
    let rule = rule(true, json!([]), "conversation.set", &["a", "b.c"]);
    let line = crossed(&rule, "conversation.set", r#"{"a":1,"b":{"c":2}}"#, "d").unwrap();
    assert!(
        line.ends_with("\"pairs\":{\"a\":1,\"b\":{\"c\":2}},\"carried\":{\"b.c\":2}}\n"),
        "{line}"
    );
}

/// **What crossed for a rule is not said to be dropped, and what was left out
/// for its size is**, as any member that no verb reads.
///
/// Perturbation: tell the count of dropped members the pairs alone, and this
/// fails.
#[test]
fn the_line_on_dropped_members_knows_what_a_rule_brought() {
    let rule = rule(true, json!([]), "k", &["a", "b"]);
    let payload = format!(r#"{{"a":1,"b":{},"c":1}}"#, wide(61_441));
    let (_, said, well) = ask(&record(&rule, "k", &payload), &["--as", "d"]);
    assert!(well, "{said}");
    let last: Value = serde_json::from_str(said.lines().last().unwrap()).unwrap();
    let of_k = last["dropped"].as_array().unwrap().iter();
    let paths: Vec<&str> = of_k
        .filter(|one| one["kind"] == "k")
        .map(|one| one["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["payload.b", "payload.c"]);
}

/// **A replay is fed by its own rule**, whatever the record's reads.
///
/// Perturbation: give the diagnostic rule the record's `carried`, and this
/// fails.
#[test]
fn a_replay_is_not_fed_what_the_rules_read() {
    let lines = preload(TRACE, &["--diagnostic", "--as", "d"]).unwrap();
    for line in lines {
        let line: Value = serde_json::from_str(&line).unwrap();
        for holds in [&line, &line["election"]] {
            assert!(holds.get("carried").is_none(), "{line}");
        }
    }
}

/// **Two runs of one stream have one rule, the order of its paths among it**,
/// since the room of a line is spent in that order. An absent `carried` and an
/// empty one are the same rule, and the opener names neither.
///
/// Perturbation: compare no `carried`, compare its paths in any order, or
/// write an empty one, and this fails.
#[test]
fn two_runs_of_one_stream_have_one_rule() {
    let two = |first: &Value, second: &Value| {
        let line = |run: &str, sequence: u8, kind: &str, payload: Value| {
            let line = json!({"session": "s", "run": run, "sequence": sequence.to_string(),
                "kind": kind, "payload": payload});
            format!("{line}\n")
        };
        let opened = json!({"save_point": "aa", "run": "r-1", "sequence": 1, "turn": 0,
            "named_at_restore": false});
        let record = line("r-1", 0, "load", json!({"tee": first}))
            + &line("r-1", 1, "unload", json!({}))
            + &line("r-1", 2, "save_point", opened.clone())
            + &line("r-2", 0, "load", json!({"tee": second, "lineage": opened}));
        preload(&record, &["--as", "d"])
    };
    let none = json!({"all_kinds": true, "keys": []});
    let empty = json!({"all_kinds": true, "keys": [], "carried": []});
    let of = |paths: &[&str]| rule(true, json!([]), "k", paths);
    for (first, second) in [(&none, &empty), (&empty, &none)] {
        let lines = two(first, second).unwrap();
        assert!(!lines[0].contains("carried"), "{}", lines[0]);
    }
    assert!(two(&of(&["a", "b"]), &of(&["a", "b", "a"])).is_ok());
    for (first, second) in [
        (&none, &of(&["a"])),
        (&of(&["a", "b"]), &of(&["b", "a"])),
        (&of(&["a"]), &of(&["a", "b"])),
    ] {
        let why = two(first, second).unwrap_err();
        assert!(why.contains("different effective election"), "{why}");
    }
    // A close that an older rule did not name is no other rule, and what the
    // rules read is compared there too.
    let narrow = |closes: bool, paths: &[&str]| {
        let keys = json!([{"kind": "turn.closed", "paths": []}]);
        rule(false, if closes { keys } else { json!([]) }, "k", paths)
    };
    assert!(two(&narrow(false, &["a"]), &narrow(true, &["a"])).is_ok());
    assert!(two(&narrow(false, &["a"]), &narrow(true, &["b"])).is_err());
    // One that does not read is missing evidence, and refuses.
    let broken = json!({"all_kinds": true, "keys": [], "carried": "k"});
    let why = two(&broken, &broken).unwrap_err();
    assert!(why.contains("load.tee is malformed"), "{why}");
}

/// **A close crosses for a rule that reads it**, where the election names no
/// close: the run's turns are then known to have ended in the state too.
///
/// Perturbation: ask `keys` alone whether a rule carries a close, and this
/// fails.
#[test]
fn a_close_that_only_a_rule_reads_lands_in_a_play_on() {
    let mut lines: Vec<Value> = over_a_save_point()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    for line in lines.iter_mut().filter(|line| line["kind"] == "load") {
        let tee = &mut line["payload"]["tee"];
        (tee["all_kinds"], tee["keys"]) = (false.into(), json!([]));
    }
    let run = lines.last().unwrap()["run"].as_str().unwrap().to_owned();
    let record: String = lines.iter().map(|line| format!("{line}\n")).collect();
    let cut = format!("{run}:1");
    let sent = preload(&record, &["--through", &cut, "--over-save-point"]).unwrap();
    assert!(
        sent.last().unwrap().contains(r#""kind":"turn.closed""#),
        "{sent:?}"
    );
}
