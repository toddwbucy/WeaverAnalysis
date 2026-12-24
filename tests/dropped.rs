//! conforms: analysis-dropped-members-are-named
//!
//! What a record holds and this crate does not know, said on standard error,
//! per `weaver-analysis-Spec` section 2 as of 2026-12-24. Every record here
//! is built in the test, and none is a real run's.

use std::process::{Command, Output};

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "weaver-analysis-dropped-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        Self(dir)
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).expect("the record writes");
        path.to_str().unwrap().to_owned()
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .output()
        .expect("runs")
}

fn said(out: &Output) -> Vec<String> {
    String::from_utf8(out.stderr.clone())
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The names of a `dropped` line, each `kind path count`.
fn names(line: &str) -> Vec<String> {
    let line: serde_json::Value = serde_json::from_str(line).expect("the line is JSON of its own");
    assert_eq!(line.as_object().unwrap().len(), 1, "one member: {line}");
    line["dropped"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|name| {
            format!(
                "{} {} {}",
                name["kind"].as_str().unwrap(),
                name["path"].as_str().unwrap(),
                name["count"]
            )
        })
        .collect()
}

/// A line of the one run, its envelope whole: four of its members are known
/// and unread.
fn event(sequence: usize, turn: &str, kind: &str, more: &str, payload: &str) -> String {
    let turn = match turn {
        "" => String::new(),
        turn => format!(r#""turn":"{turn}","#),
    };
    format!(
        "{{\"session\":\"s\",\"run\":\"r\",{turn}\"sequence\":\"{sequence}\",\"kind\":\"{kind}\",\
         \"subsystem\":\"harness\",\"causal_parent\":\"0\",\"wall_ms\":1,\"monotonic_ns\":\"1\"\
         {more},\"payload\":{payload}}}\n"
    )
}

const REQUEST: &str = r#"{"rendered":"p","template":"t","sampling":{"temperature":0.5,"top_p":0.9,"top_k":0,"repetition_penalty":1.0,"repetition_window":0,"seed":1,"generation_seed":2},"stop":{"max_tokens":8}}"#;
const MEASURED: &str = r#"{"model":"m","weights_hash":"h","input_tokens":[1],"output_tokens":[2],"entropies":[0.5],"surprisals":[0.5]}"#;
const OUTPUT: &str = r#"{"emission":"a","finish":"completed","resident":3,"capacity":64}"#;

/// One run that every reading of a serving record answers, `load` and
/// `flushes` its payloads as given, and `more` the first line's added
/// envelope members.
fn record(load: &str, more: &str, flushes: &[&str]) -> String {
    let mut lines = vec![
        ("", "load", load),
        ("", "message.system", r#"{"role":"system","content":[]}"#),
        ("t-1", "turn.started", r#"{"request":"q"}"#),
        ("t-1", "message.user", r#"{"role":"user","content":[]}"#),
        ("t-1", "model.request", REQUEST),
        ("t-1", "model.output", OUTPUT),
        ("t-1", "model.measurement", MEASURED),
        (
            "t-1",
            "message.assistant",
            r#"{"role":"assistant","content":[]}"#,
        ),
        (
            "t-1",
            "loop.ask",
            r#"{"ask":"decode","tag":0,"arguments":{"free":1},"value":{}}"#,
        ),
        (
            "t-1",
            "turn.closed",
            r#"{"close":"clean","reply":{"decode":1}}"#,
        ),
    ];
    lines.extend(flushes.iter().map(|payload| ("", "flush", *payload)));
    lines.push(("", "save_point", r#"{"name":"n","anything":1}"#));
    lines.push(("", "unload", "{}"));
    lines
        .iter()
        .enumerate()
        .map(|(at, (turn, kind, payload))| {
            event(at, turn, kind, if at == 0 { more } else { "" }, payload)
        })
        .collect()
}

const LOAD: &str = r#"{"composer":{"binary":"w"},"declaration":"d","state_member":true,"schema":{"version":1},"tee":{"all_kinds":false,"keys":[{"kind":"message.user","paths":["role","content"]}]}}"#;
const CUT: &str = r#"{"resident_before":3,"resident_after":0}"#;

/// Every verb that reads a serving record, over the one at `path`.
fn verbs(path: &str) -> Vec<Vec<&str>> {
    vec![
        vec!["runs", path],
        vec!["acts", path],
        vec!["transcript", path],
        vec!["signals", path],
        vec!["derive", path, "--as", "d", "--devices", "0"],
        vec!["preload", path, "-"],
    ]
}

/// **Each verb names what the crate does not know, once, last, with a
/// count**, by one mechanism: a member of the envelope, a member of a known
/// payload with what is beneath it, one beside a known member of an object
/// known in part, and an event of a kind that is not known. A number that no
/// f64 holds stops no count after it. The reading is as it was, the same
/// bytes as the record without them where the verb names no digest of it.
///
/// Perturbation: leave a line uncounted on the road of the verbs that drain
/// or on that of the verbs that read whole, say nothing in one verb, or take
/// a member that is not known as known, and this fails. Each watched.
#[test]
fn every_verb_names_what_the_crate_does_not_know() {
    let scratch = Scratch::new("named");
    let load = LOAD.replacen(
        '{',
        r#"{"new":{"huge":1e999,"list":[{"a":1},{"a":null}],"plain":[1,2]},"#,
        1,
    );
    let mut text = record(
        &load,
        r#","added":1"#,
        &[
            r#"{"resident_before":3,"extra":0,"resident_after":0}"#,
            r#"{"resident_before":3,"extra":null,"resident_after":0}"#,
        ],
    )
    .replace(
        r#""stop":{"max_tokens":8}"#,
        r#""stop":{"other":[],"max_tokens":8}"#,
    );
    // An event of another kind, before the run's last line.
    let last = text.trim_end().rfind('\n').unwrap() + 1;
    text.insert_str(
        last,
        &event(13, "", "kind.of_tomorrow", "", r#"{"a":1}"#).replace(r#""13""#, r#""12b""#),
    );
    let path = scratch.write("record.ndjson", &text);
    for arguments in verbs(&path) {
        let out = verb(&arguments);
        let lines = said(&out);
        assert!(out.status.success(), "{arguments:?}: {lines:?}");
        let more = usize::from(matches!(arguments[0], "signals" | "preload"));
        assert_eq!(lines.len(), 1 + more, "{arguments:?}: {lines:?}");
        assert_eq!(
            names(&lines[more]),
            [
                "flush payload.extra 2",
                "kind.of_tomorrow (line) 1",
                "load added 1",
                "load payload.new 1",
                "load payload.new.huge 1",
                "load payload.new.list 1",
                "load payload.new.list[] 2",
                "load payload.new.list[].a 2",
                "load payload.new.plain 1",
                "model.request payload.stop.other 1",
            ],
            "{arguments:?}"
        );
    }
}

/// **A member known and not read is not dropped, and where nothing is
/// dropped nothing is said**: the envelope's `subsystem`, `causal_parent` and
/// two clocks, the load's `schema`, `turn.started`'s `request`, and the whole
/// payload of a `loop.ask` and a `save_point`.
///
/// Perturbation: take any of them from the known members and this fails;
/// say the line where it names nothing and this fails. Each watched.
#[test]
fn a_known_member_that_is_not_read_is_not_dropped() {
    let scratch = Scratch::new("known");
    let path = scratch.write("record.ndjson", &record(LOAD, "", &[CUT]));
    for arguments in verbs(&path) {
        let out = verb(&arguments);
        assert!(out.status.success(), "{arguments:?}: {:?}", said(&out));
        let own = usize::from(matches!(arguments[0], "signals" | "preload"));
        assert_eq!(said(&out).len(), own, "{arguments:?}: {:?}", said(&out));
    }
}

/// **The line is bounded, however long the record and whatever its keys**: a
/// map whose keys are data counts under `*`, and so do kinds past the bound
/// and a key too long to be a name.
///
/// Perturbation: never fold a member's children and this fails, 500 keys
/// named; name a key of any length and it fails. Each watched.
#[test]
fn keys_that_are_data_count_as_one_name() {
    let scratch = Scratch::new("bounded");
    let flushes: Vec<String> = (0..500)
        .map(|at| {
            format!(
                r#"{{"by_digest":{{"k{at}":{{"n":1}}}},"resident_before":3,"resident_after":0}}"#
            )
        })
        .collect();
    let flushes: Vec<&str> = flushes.iter().map(String::as_str).collect();
    let load = LOAD.replacen('{', &format!(r#"{{"{}":1,"#, "x".repeat(65)), 1);
    let mut text = record(&load, "", &flushes);
    for at in 0..100 {
        text.push_str(&event(600 + at, "", &format!("kind.{at}"), "", "{}"));
    }
    let path = scratch.write("record.ndjson", &text);
    let lines = said(&verb(&["runs", &path]));
    assert_eq!(lines.len(), 1);
    assert_eq!(
        names(&lines[0]),
        [
            "* (line) 100",
            "flush payload.by_digest 500",
            "flush payload.by_digest.* 500",
            "flush payload.by_digest.*.n 500",
            "load payload.* 1",
        ]
    );
}

/// **A path the record's own election carried is not dropped**: a preload
/// sends it as the record spelled it, known here or not. Every other verb
/// still names it.
///
/// Perturbation: name every member in `preload` too and this fails. Watched
/// under exactly that change.
#[test]
fn a_preload_does_not_name_what_its_election_carried() {
    let scratch = Scratch::new("elected");
    let load = LOAD.replace(
        r#""keys":["#,
        r#""keys":[{"kind":"flush","paths":["carried"]},"#,
    );
    let flush = r#"{"carried":{"a":1},"left":2,"resident_before":3,"resident_after":0}"#;
    let path = scratch.write("record.ndjson", &record(&load, "", &[flush]));
    let out = verb(&["preload", &path, "-"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains(r#""carried":{"a":1}"#));
    assert_eq!(names(&said(&out)[1]), ["flush payload.left 1"]);
    assert_eq!(
        names(&said(&verb(&["runs", &path]))[0]),
        [
            "flush payload.carried 1",
            "flush payload.carried.a 1",
            "flush payload.left 1",
        ]
    );
}

/// **A refusal stands alone**: a verb that wrote no reading says its one
/// typed line and names no member. **A divergence is a reading** and names
/// them, over both inputs.
///
/// Perturbation: say the line where the verb refuses, or not where it
/// diverges, and this fails. Each watched.
#[test]
fn a_refusal_stands_alone_and_a_divergence_names_them() {
    let scratch = Scratch::new("refused");
    let text = record(&LOAD.replacen('{', r#"{"new":1,"#, 1), "", &[CUT]);
    let left = scratch.write("left.ndjson", &text);
    let out = verb(&["transcript", &left, "--run", "absent"]);
    assert_eq!(out.status.code(), Some(1));
    let lines = said(&out);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with(r#"{"analysis_refusal":"#));

    let other = text.replace(r#""output_tokens":[2]"#, r#""output_tokens":[4]"#);
    let right = scratch.write("right.ndjson", &other);
    let out = verb(&["compare-runs", &left, &right]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains(r#""verdict":"diverged""#));
    assert_eq!(names(&said(&out)[0]), ["load payload.new 2"]);
}

/// **The verbs that read a capture or a position name them too**: `read`,
/// `compare` over both its inputs, and `field`, on a record whose bracket
/// closed certified.
///
/// Perturbation: say nothing in any of the three and this fails. Each
/// watched.
#[test]
fn the_readings_of_a_capture_and_a_position_name_them() {
    let scratch = Scratch::new("capture");
    let text: String = [
        ("", "replay.opened", r#"{"reader_elected":false}"#),
        (
            "",
            "load",
            r#"{"composer":{"binary":"w"},"state_member":true,"field":1,"new":1}"#,
        ),
        (
            "t-1",
            "residual.column",
            r#"{"position":1,"values":[[1.0]]}"#,
        ),
        (
            "t-1",
            "model.field",
            r#"{"position":1,"ranked":[{"token":2,"probability":0.5}],"realized":0}"#,
        ),
        ("t-1", "model.measurement", MEASURED),
        ("", "replay.closed", r#"{"outcome":{"kind":"certified"}}"#),
    ]
    .iter()
    .enumerate()
    .map(|(at, (turn, kind, payload))| event(at, turn, kind, "", payload))
    .collect();
    let path = scratch.write("record.ndjson", &text);
    for (arguments, count) in [
        (vec!["read", &path], 1),
        (vec!["compare", &path, &path], 2),
        (vec!["field", &path, "--position", "t-1:1"], 1),
    ] {
        let out = verb(&arguments);
        let lines = said(&out);
        assert!(out.status.success(), "{arguments:?}: {lines:?}");
        assert_eq!(lines.len(), 1, "{arguments:?}: {lines:?}");
        assert_eq!(
            names(&lines[0]),
            [format!("load payload.new {count}")],
            "{arguments:?}"
        );
    }
}
