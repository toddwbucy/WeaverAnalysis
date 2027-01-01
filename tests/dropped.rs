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
            "tool.call.started",
            r#"{"name":"run_python","arguments":"{}"}"#,
        ),
        (
            "t-1",
            "tool.call.completed",
            r#"{"outcome":"killed","partial":null,"by":"clock"}"#,
        ),
        (
            "t-1",
            "tool.call.completed",
            r#"{"outcome":"result","content":"{}"}"#,
        ),
        (
            "t-1",
            "tool.call.completed",
            r#"{"outcome":"refused","reason":"{}"}"#,
        ),
        (
            "t-1",
            "tool.call.completed",
            r#"{"outcome":"errored","detail":"{}"}"#,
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
        vec!["chat", path],
        vec!["stages", path, "--docs", "any"],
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
/// two clocks, the load's `schema`, `turn.started`'s `request`, a tool call's
/// `partial`, `reason` and `detail`, and the whole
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

/// **A member of a laid loop past the four the agent writes is named**, over
/// every entry of `loops`, so one the agent adds does not pass unseen. A
/// `loops` that is no list and an entry that is no object are named by their
/// shape, a `null` is nothing, and a key a record spells `loops[]` is not the
/// step to an entry.
///
/// Perturbations: know `loops` whole and this fails; walk the first entry
/// alone and the count does; pass over a value of another shape and its
/// cases do; ask the known paths of a key spelled `loops[]` and the last
/// does. Each watched.
#[test]
fn a_member_of_a_laid_loop_past_its_four_is_named() {
    let scratch = Scratch::new("loops");
    let sum = "a".repeat(64);
    let entry = |name: &str, more: &str| {
        format!(r#"{{"name":"{name}","file":"/f","sha256":"{sum}","max_decodes":8{more}}}"#)
    };
    let more = r#","runtime":{"v":1}"#;
    for (member, expected) in [
        (
            format!(r#""loops":[{},{}]"#, entry("a", ""), entry("b", "")),
            vec![],
        ),
        (
            format!(r#""loops":[{},{}]"#, entry("a", more), entry("b", more)),
            vec!["payload.loops[].runtime 2", "payload.loops[].runtime.v 2"],
        ),
        // A key of an entry is spelled, and one given twice counted, as any.
        (
            format!(
                r#""loops":[{}]"#,
                entry("a", r#","x.y":1,"new":{"p":1},"new":{"q":1}"#)
            ),
            vec![
                "payload.loops[].new 1",
                "payload.loops[].new.q 1",
                r"payload.loops[].x\.y 1",
            ],
        ),
        (r#""loops":7"#.to_string(), vec!["payload.loops(shape) 1"]),
        (
            r#""loops":{"name":"a"}"#.to_string(),
            vec!["payload.loops(shape) 1"],
        ),
        (
            r#""loops":[7,null,"a"]"#.to_string(),
            vec!["payload.loops[](shape) 2"],
        ),
        (r#""loops":null"#.to_string(), vec![]),
        (
            r#""loops[]":{"name":"a"}"#.to_string(),
            vec![r"payload.loops\[] 1", r"payload.loops\[].name 1"],
        ),
    ] {
        let load = format!(r#"{{"composer":{{"binary":"w"}},{member}}}"#);
        let path = scratch.write("record.ndjson", &event(0, "", "load", "", &load));
        let out = verb(&["runs", &path]);
        assert!(out.status.success(), "{member}: {:?}", said(&out));
        let named: Vec<String> = said(&out).iter().flat_map(|line| names(line)).collect();
        let expected: Vec<String> = expected.iter().map(|path| format!("load {path}")).collect();
        assert_eq!(named, expected, "{member}");
    }
}

/// **A member of a composer past `binary`, `file` and `sha256` is named**, by
/// `runs`, which splices the composer whole, and by `compare-runs`, which
/// holds it to agree: one the agent adds does not pass unseen. A composer
/// that is no object holds none of the three and is named by its shape, and
/// a `null` one is no composer.
///
/// Perturbation: know the composer whole, as `KNOWN` did until 2026-12-26,
/// and this fails. Watched.
#[test]
fn a_member_of_a_composer_past_its_three_is_named() {
    let scratch = Scratch::new("composer");
    let sum = "a".repeat(64);
    let load = |composer: &str| {
        let line = format!(r#"{{"composer":{composer},"declaration":"d","state_member":true}}"#);
        event(0, "", "load", "", &line)
    };
    let three = format!(r#""binary":"w","file":"/f","sha256":"{sum}""#);
    for (composer, expected) in [
        (format!("{{{three}}}"), vec![]),
        (
            format!(r#"{{{three},"runtime":{{"v":1}}}}"#),
            vec!["payload.composer.runtime", "payload.composer.runtime.v"],
        ),
        ("7".to_string(), vec!["payload.composer(shape)"]),
        ("null".to_string(), vec![]),
    ] {
        let path = scratch.write("record.ndjson", &load(&composer));
        let out = verb(&["runs", &path]);
        assert!(out.status.success(), "{composer}: {:?}", said(&out));
        let named: Vec<String> = said(&out).iter().flat_map(|line| names(line)).collect();
        let expected: Vec<String> = expected
            .iter()
            .map(|path| format!("load {path} 1"))
            .collect();
        assert_eq!(named, expected, "{composer}");
    }
    let real = include_str!("fixtures/two-loads.ndjson");
    let added = real.replace(r#""composer":{"#, r#""composer":{"runtime":"x","#);
    assert_ne!(added, real, "the fixture's loads name composers");
    let path = scratch.write("two.ndjson", &added);
    let out = verb(&["compare-runs", &path]);
    assert!(out.status.success(), "{:?}", said(&out));
    let last = said(&out).pop().expect("a line");
    assert!(
        names(&last).contains(&"load payload.composer.runtime 2".to_string()),
        "{last}"
    );
}

/// The `(kind, path, count)` names a test expects, in the line's order.
fn sorted(mut expected: Vec<(String, String, u64)>) -> Vec<String> {
    expected.sort();
    expected
        .into_iter()
        .map(|(kind, path, count)| format!("{kind} {path} {count}"))
        .collect()
}

/// **The line is bounded, however long the record and whatever its keys, and
/// a name once given is kept**: of a map whose keys are data the first 32 seen
/// are named, each with what is beneath it, and only those past them count
/// under `*`. So do the kinds past the bound, and a key too long to be a name
/// counts under `*` wherever it lands.
///
/// Perturbations: fold every child once the bound is passed, as the walk did
/// until 2026-12-24, and this fails, one name `*` for all 500; never bound a
/// member's children and this fails, 500 keys named; name a key of any length
/// and it fails. Each watched.
#[test]
fn keys_that_are_data_keep_their_first_names() {
    let scratch = Scratch::new("bounded");
    let flushes: Vec<String> = (0..500)
        .map(|at| {
            format!(
                r#"{{"by_digest":{{"k{at:03}":{{"n":1}}}},"resident_before":3,"resident_after":0}}"#
            )
        })
        .collect();
    let flushes: Vec<&str> = flushes.iter().map(String::as_str).collect();
    let load = LOAD.replacen('{', &format!(r#"{{"{}":1,"#, "x".repeat(65)), 1);
    let mut text = record(&load, "", &flushes);
    for at in 0..100 {
        text.push_str(&event(600 + at, "", &format!("kind.{at:03}"), "", "{}"));
    }
    let path = scratch.write("record.ndjson", &text);
    let lines = said(&verb(&["runs", &path]));
    assert_eq!(lines.len(), 1);
    let flush = |path: &str, count| {
        (
            "flush".to_owned(),
            format!("payload.by_digest{path}"),
            count,
        )
    };
    let mut expected = vec![
        ("*".to_owned(), "(line)".to_owned(), 68),
        flush("", 500),
        flush(".*", 468),
        flush(".*.n", 468),
        ("load".to_owned(), "payload.*".to_owned(), 1),
    ];
    for at in 0..32 {
        expected.push((format!("kind.{at:03}"), "(line)".to_owned(), 1));
        expected.push(flush(&format!(".k{at:03}"), 1));
        expected.push(flush(&format!(".k{at:03}.n"), 1));
    }
    assert_eq!(names(&lines[0]), sorted(expected));
}

/// **The names kept are the first seen, in the order the lines are read**,
/// and never the first in the line's own order: 40 keys of one member, and 40
/// kinds, land last in byte order first, so the 32 kept are the last 32 by
/// name. A name kept still counts under itself past the bound, and one that
/// was not kept counts under `*` again. **Over several inputs the order is the
/// inputs' and then each input's own**, and the line is the same for one
/// input however often it is read.
///
/// Perturbations: fold every child once the bound is passed, as the walk did
/// until 2026-12-24, and this fails, one name `*`; count a name kept under
/// `*` once the bound is met and it fails, `k39` counted once; join a later
/// input's names in byte order and the second half fails, `k00` named. Each
/// watched.
#[test]
fn the_names_kept_are_the_first_seen() {
    let scratch = Scratch::new("first-seen");
    let flush = |key: usize| {
        format!(r#"{{"map":{{"k{key:02}":1}},"resident_before":3,"resident_after":0}}"#)
    };
    // The keys from `k39` down to `k00`, then the first and the last again.
    let order: Vec<usize> = (0..40).rev().chain([39, 0]).collect();
    let flushes: Vec<String> = order.iter().map(|key| flush(*key)).collect();
    let flushes: Vec<&str> = flushes.iter().map(String::as_str).collect();
    let mut text = record(LOAD, "", &flushes);
    for (at, kind) in order.iter().enumerate() {
        text.push_str(&event(600 + at, "", &format!("kind.{kind:02}"), "", "{}"));
    }
    let path = scratch.write("record.ndjson", &text);
    let lines = said(&verb(&["runs", &path]));
    assert_eq!(lines.len(), 1);
    let mut expected = vec![
        ("*".to_owned(), "(line)".to_owned(), 9),
        ("flush".to_owned(), "payload.map".to_owned(), 42),
        ("flush".to_owned(), "payload.map.*".to_owned(), 9),
    ];
    for key in 8..40 {
        let count = if key == 39 { 2 } else { 1 };
        expected.push((format!("kind.{key:02}"), "(line)".to_owned(), count));
        expected.push(("flush".to_owned(), format!("payload.map.k{key:02}"), count));
    }
    assert_eq!(names(&lines[0]), sorted(expected));
    assert_eq!(said(&verb(&["runs", &path])), lines, "one input, one line");

    // Two inputs: 20 keys in the first, and in the second 20 more, last in
    // byte order first, of which the first 12 seen are kept.
    let run = |name: &str, keys: &mut dyn Iterator<Item = usize>| {
        let flushes: Vec<String> = keys.map(flush).collect();
        let flushes: Vec<&str> = flushes.iter().map(String::as_str).collect();
        record(LOAD, "", &flushes).replace(r#""run":"r""#, &format!(r#""run":"{name}""#))
    };
    let first = scratch.write("first.ndjson", &run("r-1", &mut (40..60)));
    let second = scratch.write("second.ndjson", &run("r-2", &mut (0..20).rev()));
    let lines = said(&verb(&["runs", &first, &second]));
    assert_eq!(lines.len(), 1);
    let mut expected = vec![
        ("flush".to_owned(), "payload.map".to_owned(), 40),
        ("flush".to_owned(), "payload.map.*".to_owned(), 8),
    ];
    for key in (8..20).chain(40..60) {
        expected.push(("flush".to_owned(), format!("payload.map.k{key:02}"), 1));
    }
    assert_eq!(names(&lines[0]), sorted(expected));
}

/// **The names in all are bounded too, and the first seen are kept**: nine
/// members of 30 keys each are 279 names, the `payload` they stand under
/// being a member the crate knows and no name, so the first 256 are named
/// and each one past them counts under the `*` of the member it stands in. A
/// name kept still counts under itself.
///
/// Perturbation: take a name past the total and this fails, 279 named; count
/// `payload` as a name and it fails, one name short. Each watched. The walk
/// of before 2026-12-24 failed it too: it counted each `*` as a name where
/// one input's counts were joined.
#[test]
fn names_past_the_total_count_under_a_star() {
    let scratch = Scratch::new("total");
    let members: Vec<String> = (0..9)
        .map(|member| {
            let keys: Vec<String> = (0..30).map(|key| format!(r#""k{key:02}":1"#)).collect();
            format!(r#""m{member}":{{{}}}"#, keys.join(","))
        })
        .collect();
    let all = format!(
        r#"{{{},"resident_before":3,"resident_after":0}}"#,
        members.join(",")
    );
    let later = r#"{"m9":1,"m0":{"k00":1},"m8":{"k29":1},"resident_before":3,"resident_after":0}"#;
    let path = scratch.write("record.ndjson", &record(LOAD, "", &[&all, later]));
    let lines = said(&verb(&["runs", &path]));
    assert_eq!(lines.len(), 1);
    let flush = |path: String, count| ("flush".to_owned(), path, count);
    // Each member is a name and each key one; `payload` is none.
    let mut expected = vec![
        flush("payload.*".to_owned(), 1),
        flush("payload.m8.*".to_owned(), 24),
    ];
    for member in 0..9 {
        let again = u64::from(member == 0 || member == 8);
        expected.push(flush(format!("payload.m{member}"), 1 + again));
        for key in 0..30 {
            if member == 8 && key >= 7 {
                continue;
            }
            let again = u64::from(member == 0 && key == 0);
            expected.push(flush(format!("payload.m{member}.k{key:02}"), 1 + again));
        }
    }
    assert_eq!(expected.len(), 256 + 2, "256 names and two `*`");
    assert_eq!(names(&lines[0]), sorted(expected));
}

/// A `flush` payload that holds exactly `names` names the crate does not
/// know: members of 30 keys, 31 names each, and plain keys for the rest.
fn filled(names: usize) -> String {
    let keys: Vec<String> = (0..30).map(|key| format!(r#""k{key:02}":1"#)).collect();
    let mut members: Vec<String> = (0..names / 31)
        .map(|member| format!(r#""m{member}":{{{}}}"#, keys.join(",")))
        .collect();
    members.extend((0..names % 31).map(|plain| format!(r#""x{plain}":1"#)));
    assert!(members.len() <= 32, "the payload's own bound is not met");
    format!(
        r#"{{{},"resident_before":3,"resident_after":0}}"#,
        members.join(",")
    )
}

/// The names of a `dropped` line that are none of [`filled`]'s.
fn past_the_filled(line: &str) -> Vec<String> {
    let names = names(line).into_iter();
    names
        .filter(|name| !name.starts_with("flush payload.m") && !name.starts_with("flush payload.x"))
        .collect()
}

/// **Where several inputs' counts are joined, the names kept are the first
/// read**, per `weaver-analysis-Spec` section 2 as of 2026-12-24: a later
/// input's names join in the one order it first read them, across its kinds
/// and its members, and not kind by kind or member by member. The first input
/// here leaves one name of the 256 free, or two, and the second holds more
/// names than are free.
/// 1. A member the crate knows, `adapter`, takes no place ahead of a name
///    read before it: `novel` is kept and the key beneath `adapter` counts
///    under `*`.
/// 2. A kind read first is joined first: the measurement's `novel` is kept,
///    though `flush` stands before it in byte order.
/// 3. A key read on a later line, beneath a member read before, joins after
///    the member read between them: `b` and `a` are kept and `b.y` is not.
/// 4. A mark joins where the name above it does and not ahead of it: `zed`,
///    read first, is kept, and `keyed`, whose 33rd key counts under a `*`,
///    is not. This one held before that date, and watches the join's own
///    rule.
///
/// Perturbations, each watched:
/// - join each member with all beneath it before the next, a member's keys
///   in the order first read and a known member first, as the join did
///   until that date, and the first three fail: `payload.adapter.new`, the
///   `flush` key and `payload.b.y` kept;
/// - join kind by kind in byte order, each kind's names in the order read,
///   and the second fails alone;
/// - join a mark by no name's place, ahead of every name, and the fourth
///   fails alone, `keyed` kept and `zed` under `*`.
#[test]
fn a_join_keeps_the_first_names_read() {
    let scratch = Scratch::new("join-order");
    let measured = |more: &str| format!(r#""surprisals":[0.5]{more}"#);
    let run =
        |name: &str, text: String| text.replace(r#""run":"r""#, &format!(r#""run":"{name}""#));
    let joined = |free: usize, second: String| -> Vec<String> {
        let first = scratch.write(
            "first.ndjson",
            &run("r-1", record(LOAD, "", &[&filled(256 - free)])),
        );
        let second = scratch.write("second.ndjson", &run("r-2", second));
        let out = verb(&["runs", &first, &second]);
        let lines = said(&out);
        assert!(out.status.success(), "{lines:?}");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(
            names(&lines[0]).len() - past_the_filled(&lines[0]).len(),
            256 - free,
            "every name of the first input is kept"
        );
        past_the_filled(&lines[0])
    };
    let flush = |members: &str| format!(r#"{{{members},"resident_before":3,"resident_after":0}}"#);

    let known_between = record(LOAD, "", &[CUT]).replace(
        &measured(""),
        &measured(r#","novel":1,"adapter":{"new":1}"#),
    );
    let two_kinds = record(LOAD, "", &[&flush(r#""late":1"#)])
        .replace(&measured(""), &measured(r#","novel":1"#));
    let two_branches = record(
        LOAD,
        "",
        &[&flush(r#""b":1,"a":1"#), &flush(r#""b":{"y":1}"#)],
    );
    let keys: Vec<String> = (0..33).map(|key| format!(r#""k{key:02}":1"#)).collect();
    let a_mark = record(
        LOAD,
        "",
        &[
            &flush(r#""zed":1"#),
            &flush(&format!(r#""keyed":{{{}}}"#, keys.join(","))),
        ],
    );
    assert_eq!(
        [
            joined(1, known_between),
            joined(1, two_kinds),
            joined(2, two_branches),
            joined(1, a_mark),
        ],
        [
            vec![
                "model.measurement payload.adapter.* 1",
                "model.measurement payload.novel 1",
            ],
            vec!["flush payload.* 1", "model.measurement payload.novel 1"],
            vec![
                "flush payload.a 1",
                "flush payload.b 2",
                "flush payload.b.* 1",
            ],
            vec![
                "flush payload.* 1",
                "flush payload.*.* 33",
                "flush payload.zed 1",
            ],
        ]
    );
}

/// **A member the crate knows by a path beneath it, and that is no object, is
/// named `(shape)`**: a `model.request` whose `stop` is a number, and a
/// `model.measurement` whose `timings` is a number and whose `adapter` is a
/// string. The crate reads `stop.max_tokens` and finds none, so what stands
/// there was passed over, and every verb that wrote a reading says so.
///
/// Perturbation: walk such a member as an object, which names nothing of a
/// value that holds no member, and this fails, nothing said. Watched.
#[test]
fn a_member_known_beneath_and_of_another_shape_is_named() {
    let scratch = Scratch::new("shape");
    let text = record(LOAD, "", &[CUT])
        .replace(r#""stop":{"max_tokens":8}"#, r#""stop":5"#)
        .replace(
            r#""surprisals":[0.5]"#,
            r#""surprisals":[0.5],"timings":7,"adapter":"x""#,
        );
    let path = scratch.write("record.ndjson", &text);
    for arguments in verbs(&path) {
        // `derive` refuses a request that names no token bound.
        if arguments[0] == "derive" {
            continue;
        }
        let out = verb(&arguments);
        let lines = said(&out);
        assert!(out.status.success(), "{arguments:?}: {lines:?}");
        let more = usize::from(matches!(arguments[0], "signals" | "preload"));
        assert_eq!(lines.len(), 1 + more, "{arguments:?}: {lines:?}");
        assert_eq!(
            names(&lines[more]),
            [
                "model.measurement payload.adapter(shape) 1",
                "model.measurement payload.timings(shape) 1",
                "model.request payload.stop(shape) 1",
            ],
            "{arguments:?}"
        );
    }
}

/// **A member the crate knows is no name, so no bound counts it**: `payload`,
/// and `adapter` and `timings`, which are known by a path beneath them.
/// - Beside 32 keys not known, a `model.measurement` whose `adapter` is a
///   string is still named `payload.adapter(shape)`, by the member and not
///   under `*`.
/// - Where the two known members land first, the 32 keys after them are all
///   named: a known member takes no name's place.
///
/// Perturbation: bound a known member as a key is bounded and this fails,
/// `payload.*(shape)` in the first and two keys under `*` in the second.
/// Watched.
#[test]
fn a_known_member_stands_under_no_bound() {
    let scratch = Scratch::new("known-unbounded");
    let keys: String = (0..32).map(|i| format!(r#","k{i:02}":{i}"#)).collect();
    let mut named: Vec<(String, String, u64)> = (0..32)
        .map(|i| {
            (
                "model.measurement".to_owned(),
                format!("payload.k{i:02}"),
                1,
            )
        })
        .collect();
    named.push((
        "model.measurement".to_owned(),
        "payload.adapter(shape)".to_owned(),
        1,
    ));
    let after = record(LOAD, "", &[CUT]).replace(
        r#""surprisals":[0.5]"#,
        &format!(r#""surprisals":[0.5]{keys},"adapter":"x""#),
    );
    let mut both = named.clone();
    both.push((
        "model.measurement".to_owned(),
        "payload.timings(shape)".to_owned(),
        1,
    ));
    let before = record(LOAD, "", &[CUT]).replace(
        r#"{"model":"m","#,
        r#"{"adapter":"x","timings":7,"model":"m","#,
    );
    let before = before.replace(
        r#""surprisals":[0.5]"#,
        &format!(r#""surprisals":[0.5]{keys}"#),
    );
    for (name, text, expected) in [("after", after, named), ("before", before, both)] {
        assert!(
            text.contains(r#""adapter":"x""#),
            "{name}: the member is set"
        );
        assert!(text.contains(r#""k31":31"#), "{name}: the keys are set");
        let path = scratch.write(&format!("{name}.ndjson"), &text);
        let out = verb(&["runs", &path]);
        let lines = said(&out);
        assert!(out.status.success(), "{name}: {lines:?}");
        assert_eq!(lines.len(), 1, "{name}: {lines:?}");
        assert_eq!(names(&lines[0]), sorted(expected), "{name}");
    }
}

/// **A payload that is no object is named `payload(shape)`**, of a kind
/// known by its members and of one known whole: a `flush` whose payload is a
/// number, a string and an array, and a `loop.ask` whose payload is a number.
/// A `null` payload holds nothing and names nothing, as an absent one does.
///
/// Perturbation: walk such a payload as an object and this fails, nothing
/// said; pass over the payload of a kind known whole and the `loop.ask` is
/// not named. Each watched.
#[test]
fn a_payload_that_is_no_object_is_named() {
    let scratch = Scratch::new("payload-shape");
    let mut text = record(LOAD, "", &[CUT, "5", r#""text""#, "[1,{\"a\":2}]", "null"]);
    // Two more before the run's last line, the second with no payload.
    let bare = event(701, "", "flush", "", "0").replace(r#","payload":0"#, "");
    assert!(!bare.contains("payload"), "a line with no payload");
    let last = text.trim_end().rfind('\n').unwrap() + 1;
    text.insert_str(last, &(event(700, "", "loop.ask", "", "7") + &bare));
    let path = scratch.write("record.ndjson", &text);
    for arguments in verbs(&path) {
        let out = verb(&arguments);
        let lines = said(&out);
        assert!(out.status.success(), "{arguments:?}: {lines:?}");
        let more = usize::from(matches!(arguments[0], "signals" | "preload"));
        assert_eq!(lines.len(), 1 + more, "{arguments:?}: {lines:?}");
        assert_eq!(
            names(&lines[more]),
            ["flush payload(shape) 3", "loop.ask payload(shape) 1"],
            "{arguments:?}"
        );
    }
}

/// **A preload names a payload that is no object wherever it did not cross**,
/// which is everywhere: the projection reads a payload by its members, so of
/// such an event the envelope alone goes, where it goes at all. One of a kind
/// that crosses whole does not cross, one elected by a path crosses as its
/// envelope, and so does one of a kind not known under an election of every
/// kind, which is then not `(line)`.
///
/// Perturbation: name a payload of another shape only where its event did
/// not cross and this fails, the two that crossed as envelopes unnamed.
/// Watched.
#[test]
fn a_preload_names_a_payload_that_is_no_object() {
    let scratch = Scratch::new("preload-shape");
    let load = load_electing(true, &[("flush", &["resident_before"])]);
    let text = lines(&[
        ("", "load", &load),
        ("", "message.restored", "5"),
        ("", "flush", "6"),
        ("", "kind.of_tomorrow", "[7]"),
        ("", "unload", "{}"),
    ]);
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(!stream.contains("message.restored"), "{stream}");
    assert_eq!(stream.matches(r#""pairs":{}"#).count(), 4, "{stream}");
    assert_eq!(
        named,
        [
            "flush payload(shape) 1",
            "kind.of_tomorrow payload(shape) 1",
            "message.restored payload(shape) 1",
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

/// A record of the lines given, each `(turn, kind, payload)`, numbered in
/// order from 0.
fn lines(lines: &[(&str, &str, &str)]) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(at, (turn, kind, payload))| event(at, turn, kind, "", payload))
        .collect()
}

/// A `load` whose tee elects `keys`, each `(kind, paths)`, in that order.
fn load_electing(all_kinds: bool, keys: &[(&str, &[&str])]) -> String {
    let keys: Vec<String> = keys
        .iter()
        .map(|(kind, paths)| serde_json::json!({"kind": kind, "paths": paths}).to_string())
        .collect();
    format!(
        r#"{{"composer":{{"binary":"w"}},"state_member":true,"tee":{{"all_kinds":{all_kinds},"keys":[{}]}}}}"#,
        keys.join(",")
    )
}

/// The stream of a `preload` of `text` after its opener, which spells the
/// election, and the names it said, with `more` its added arguments.
fn preloaded(scratch: &Scratch, text: &str, more: &[&str]) -> (String, Vec<String>) {
    let path = scratch.write("record.ndjson", text);
    let mut arguments = vec!["preload", path.as_str(), "-"];
    arguments.extend(more);
    let out = verb(&arguments);
    let said = said(&out);
    assert!(out.status.success(), "{said:?}");
    let report: serde_json::Value = serde_json::from_str(&said[0]).unwrap();
    assert!(report["destination_session"].is_string(), "{said:?}");
    assert!(said.len() <= 2, "{said:?}");
    let named = said.get(1).map_or(Vec::new(), |line| names(line));
    let stream = String::from_utf8(out.stdout).unwrap();
    let (opener, frames) = stream.split_once('\n').expect("an opener");
    assert!(opener.starts_with(r#"{"election":"#), "{opener}");
    (frames.to_owned(), named)
}

/// **A line with no `session` is counted**: `runs`, `signals` and
/// `transcript` read a record written before the envelope carried one, so
/// each names what such a record holds and the crate does not know. **A line
/// that is no event is still not counted**: one with no `kind`, one whose
/// `sequence` is no string, one that gives its `run` twice, and one that is
/// no object, none of which any reader reads.
///
/// Perturbations: ask a `session` of a counted line again and this fails,
/// nothing said; ask no `sequence` of it, or take a member given twice, and
/// it fails on the lines that are no event. Each watched.
#[test]
fn a_line_with_no_session_is_counted_and_a_line_that_is_no_event_is_not() {
    let scratch = Scratch::new("no-session");
    let load = LOAD.replacen('{', r#"{"new":{"a":1},"#, 1);
    let mut text = record(&load, r#","added":1"#, &[CUT]).replace(r#""session":"s","#, "");
    assert!(!text.contains("session"));
    for line in [
        r#"{"run":"r","sequence":"90","payload":{"no_kind":1}}"#,
        r#"{"run":"r","sequence":91,"kind":"flush","payload":{"numbered":1}}"#,
        r#"{"run":"r","run":"r","sequence":"92","kind":"flush","payload":{"twice":1}}"#,
        r#"["93","r","flush",{"listed":1}]"#,
    ] {
        text.push_str(line);
        text.push('\n');
    }
    let path = scratch.write("record.ndjson", &text);
    for arguments in [
        vec!["runs", path.as_str()],
        vec!["signals", path.as_str()],
        vec!["transcript", path.as_str()],
        vec!["stages", path.as_str()],
    ] {
        let out = verb(&arguments);
        let lines = said(&out);
        assert!(out.status.success(), "{arguments:?}: {lines:?}");
        assert!(!out.stdout.is_empty(), "{arguments:?} wrote its reading");
        let more = usize::from(arguments[0] == "signals");
        // The four lines are said as passed over, and named nowhere.
        assert_eq!(lines.len(), 2 + more, "{arguments:?}: {lines:?}");
        assert!(lines[more].contains(r#""lines":4,"#), "{lines:?}");
        assert_eq!(
            names(&lines[1 + more]),
            ["load added 1", "load payload.new 1", "load payload.new.a 1",],
            "{arguments:?}"
        );
    }
}

/// **A preload names a member under a path only its kind's first entry
/// would not carry**: the projection reads the first entry of a kind and no
/// later one, so a path a second entry names did not cross and is named.
///
/// Perturbation: take a path from any entry of the kind in `distill` and the
/// stream changes with the line; say what crossed from a second reading of
/// the election, any entry of the kind, and this fails with the stream as it
/// was. Watched under the second.
#[test]
fn a_preload_names_what_a_later_entry_of_the_kind_did_not_carry() {
    let scratch = Scratch::new("first-entry");
    let load = load_electing(
        false,
        &[
            ("flush", &["resident_before"]),
            ("flush", &["carried", "resident_after"]),
        ],
    );
    let flush = r#"{"carried":{"a":1},"resident_before":3,"resident_after":0}"#;
    let text = lines(&[
        ("", "load", &load),
        ("", "flush", flush),
        ("", "unload", "{}"),
    ]);
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(
        stream.contains(r#""pairs":{"resident_before":3}"#),
        "{stream}"
    );
    assert!(
        !stream.contains("carried\":{"),
        "the stream holds none of it"
    );
    assert_eq!(
        named,
        ["flush payload.carried 1", "flush payload.carried.a 1"]
    );
}

/// **A preload names the members of a `turn.path` and a `match` whatever
/// paths were elected**: each crosses as its envelope only, so a member not
/// known under an elected path of either did not cross.
///
/// Perturbation: say that an elected path of the two kinds crossed and this
/// fails, nothing named. Watched.
#[test]
fn a_preload_names_the_members_of_the_kinds_that_cross_as_envelopes() {
    let scratch = Scratch::new("envelopes");
    let load = load_electing(false, &[("turn.path", &["novel"]), ("match", &["novel"])]);
    let text = lines(&[
        ("", "load", &load),
        (
            "t-1",
            "turn.path",
            r#"{"state":"released","novel":{"a":1}}"#,
        ),
        ("t-1", "match", r#"{"state":"fired","novel":2}"#),
        ("", "unload", "{}"),
    ]);
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert_eq!(stream.matches(r#""pairs":{}"#).count(), 2, "{stream}");
    assert!(!stream.contains("novel"), "{stream}");
    assert_eq!(
        named,
        [
            "match payload.novel 1",
            "turn.path payload.novel 1",
            "turn.path payload.novel.a 1",
        ]
    );
}

/// **A preload does not name what crossed whole**: a `message.system` with
/// no turn crosses with every member of its payload, whatever was elected,
/// so a member of it that is not known is not named, and the same member of
/// a turned one, which crosses by the election, is, counted once. A member
/// of the envelope never crosses and is named of both.
///
/// Perturbation: name the members of the whole-crossing event too and the
/// count is 2; sort the two by their kind's count and not event by event,
/// and no count is right for both. Watched under the first.
#[test]
fn a_preload_does_not_name_what_crossed_whole() {
    let scratch = Scratch::new("whole");
    let load = load_electing(false, &[("message.system", &["role"])]);
    let system = r#"{"role":"system","content":[],"extra":{"a":1}}"#;
    let text = lines(&[("", "load", &load), ("", "unload", "{}")]).replace(
        r#"{"session":"s","run":"r","sequence":"1","#,
        &(event(1, "", "message.system", r#","added":1"#, system)
            + &event(2, "t-1", "message.system", r#","added":1"#, system)
            + r#"{"session":"s","run":"r","sequence":"3","#),
    );
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(
        stream.contains(r#""pairs":{"content":[],"extra":{"a":1},"role":"system"}"#),
        "the turn-less one whole: {stream}"
    );
    assert!(
        stream.contains(r#""pairs":{"role":"system"}"#),
        "the turned one by the election: {stream}"
    );
    assert_eq!(
        named,
        [
            "message.system added 2",
            "message.system payload.extra 1",
            "message.system payload.extra.a 1",
        ]
    );
}

/// **A member under an elected path of an ordinary kind is still not
/// named**, at the path, beneath it, and where the path runs into a member
/// that is not known: what stands at the path crossed, and the member above
/// it and its other members did not.
///
/// Perturbation: name every member in `preload` too and this fails, the
/// members under each path named. Watched.
#[test]
fn a_preload_does_not_name_a_member_under_an_elected_path() {
    let scratch = Scratch::new("under");
    let load = load_electing(
        false,
        &[
            ("flush", &["carried", "new.kept"]),
            ("model.request", &["stop"]),
        ],
    );
    let flush = r#"{"carried":{"a":{"b":1}},"new":{"kept":{"c":1},"left":2},"resident_before":3,"resident_after":0}"#;
    let request = r#"{"rendered":"p","stop":{"other":[],"max_tokens":8}}"#;
    let text = lines(&[
        ("", "load", &load),
        ("t-1", "model.request", request),
        ("", "flush", flush),
        ("", "unload", "{}"),
    ]);
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(stream.contains(r#""carried":{"a":{"b":1}}"#), "{stream}");
    assert!(stream.contains(r#""new.kept":{"c":1}"#), "{stream}");
    assert!(
        stream.contains(r#""stop":{"other":[],"max_tokens":8}"#),
        "{stream}"
    );
    assert_eq!(named, ["flush payload.new 1", "flush payload.new.left 1"]);
}

/// **An event that does not cross carried nothing, though its kind and its
/// path were elected**: an `admin.act`, which no election carries, a line
/// after a cut, a run off the rebuild's chain, and an event of a kind not
/// known that was not elected, which is `(line)`. **One of a kind not known
/// that crossed is named by what of it did not**, its envelope having gone.
///
/// Perturbations: say that an elected path crossed wherever its kind stands,
/// and this fails on the act, on the line after the cut and on the run off
/// the chain; say `(line)` of an event that crossed, or nothing of it, and
/// it fails on the kind not known. Each watched.
#[test]
fn a_preload_names_the_members_of_an_event_that_did_not_cross() {
    let scratch = Scratch::new("uncrossed");
    let act = r#"{"act":"a","verb":"load","started_wall_ms":1,"ended_wall_ms":2,"started_monotonic_ns":"1","ended_monotonic_ns":"2","novel":1}"#;
    let flush = r#"{"carried":1,"resident_before":3,"resident_after":0}"#;
    let load = load_electing(
        false,
        &[
            ("admin.act", &["novel"]),
            ("flush", &["carried"]),
            ("kind.elected", &["a"]),
        ],
    );
    let text = lines(&[
        ("", "load", &load),
        ("", "admin.act", act),
        ("t-1", "turn.started", r#"{"request":"q"}"#),
        ("t-1", "flush", flush),
        ("t-1", "kind.elected", r#"{"a":1,"b":{"c":2}}"#),
        ("t-1", "kind.of_tomorrow", r#"{"a":1}"#),
        ("t-1", "turn.closed", r#"{"close":"clean","reply":null}"#),
        ("", "flush", flush),
        ("", "unload", "{}"),
    ]);
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(!stream.contains("admin.act"), "{stream}");
    assert!(stream.contains(r#""kind":"kind.elected","sequence":"4"},"pairs":{"a":1}"#));
    assert_eq!(
        named,
        [
            "admin.act payload.novel 1",
            "kind.elected payload.b 1",
            "kind.elected payload.b.c 1",
            "kind.of_tomorrow (line) 1",
        ]
    );

    let (stream, named) = preloaded(&scratch, &text, &["--through", "r:1", "--as", "d"]);
    assert_eq!(stream.matches(r#""kind":"flush""#).count(), 1, "{stream}");
    assert_eq!(
        named,
        [
            "admin.act payload.novel 1",
            "flush payload.carried 1",
            "kind.elected payload.b 1",
            "kind.elected payload.b.c 1",
            "kind.of_tomorrow (line) 1",
        ]
    );

    // Two runs, the second standing from no save point: the first is on no
    // chain, and its lines are in the input all the same.
    let load = load_electing(false, &[("flush", &["carried"])]);
    let run = lines(&[
        ("", "load", &load),
        ("", "flush", flush),
        ("", "unload", "{}"),
    ]);
    let text = run.replace(r#""run":"r""#, r#""run":"q""#) + &run;
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert_eq!(stream.matches(r#""kind":"flush""#).count(), 1, "{stream}");
    assert!(!stream.contains(r#""run":"q""#), "{stream}");
    assert_eq!(named, ["flush payload.carried 1"]);
}

/// **A preload's event of a kind not known joins in the order it was
/// read**, per `weaver-analysis-Spec` section 2 as of 2026-12-24: its members
/// are gathered apart and joined, the envelope's first and the payload's
/// after, as every event is read. Here one name is free once the kind is
/// named, so the envelope's member is kept and the payload's counts under
/// `*`, though `payload` stands first in byte order.
///
/// Perturbation: join a member the crate knows, `payload`, ahead of its
/// siblings and this fails, `payload.a` kept and `zed` under `*`. Watched.
#[test]
fn a_preload_joins_an_event_of_a_kind_not_known_in_the_order_read() {
    let scratch = Scratch::new("join-crossed");
    let text = event(0, "", "load", "", &load_electing(true, &[]))
        + &event(1, "", "flush", "", &filled(254))
        + &event(2, "", "kind.of_tomorrow", r#","zed":1"#, r#"{"a":1}"#)
        + &event(3, "", "unload", "", "{}");
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(stream.contains(r#""kind":"kind.of_tomorrow""#), "{stream}");
    let named: Vec<&String> = named
        .iter()
        .filter(|name| name.starts_with("kind.of_tomorrow"))
        .collect();
    assert_eq!(
        named,
        ["kind.of_tomorrow payload.* 1", "kind.of_tomorrow zed 1"]
    );
}

/// **A preload counts each input by itself and joins the counts in the
/// order given**, per `weaver-analysis-Spec` section 2 as of 2026-12-24, as
/// every verb of several inputs does. The second input holds 33 keys of one
/// map, the last of them the one key the first input holds: it is past the
/// second input's own bound, so it counts under `*` though the first input
/// named it, and `runs` over the two says the same of the map. **What
/// crossed is still told event by event over the inputs as one record**:
/// the first input's run is off the rebuild's chain, so its elected member
/// did not cross and is named, and the second input's crossed and is not.
///
/// Perturbations: count every input's lines into one count, as `preload`
/// did until this date, and this fails, `k00` counted twice and one key
/// under `*`; count the events from 0 again at each input and it fails, a
/// line of the second input counted beside another event's account, so its
/// elected member is named where it crossed. Each watched.
#[test]
fn a_preload_counts_each_input_by_itself() {
    let scratch = Scratch::new("preload-inputs");
    let load = LOAD.replace(
        r#""keys":["#,
        r#""keys":[{"kind":"flush","paths":["carried"]},"#,
    );
    let run = |name: &str, keys: &mut dyn Iterator<Item = usize>| {
        let flushes: Vec<String> = keys
            .map(|key| {
                format!(
                    r#"{{"map":{{"k{key:02}":1}},"carried":1,"resident_before":3,"resident_after":0}}"#
                )
            })
            .collect();
        let flushes: Vec<&str> = flushes.iter().map(String::as_str).collect();
        record(&load, "", &flushes).replace(r#""run":"r""#, &format!(r#""run":"{name}""#))
    };
    let first = scratch.write("first.ndjson", &run("r-1", &mut (0..1)));
    let second = scratch.write("second.ndjson", &run("r-2", &mut (1..33).chain(0..1)));
    let map = |carried: u64| {
        let flush = |path: &str, count| ("flush".to_owned(), path.to_owned(), count);
        let mut expected = vec![
            flush("payload.carried", carried),
            flush("payload.map", 34),
            flush("payload.map.*", 2),
        ];
        expected.extend((0..32).map(|key| flush(&format!("payload.map.k{key:02}"), 1)));
        sorted(expected)
    };
    let out = verb(&["preload", &first, &second, "-"]);
    let lines = said(&out);
    assert!(out.status.success(), "{lines:?}");
    assert_eq!(lines.len(), 2, "{lines:?}");
    let stream = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stream.matches(r#""pairs":{"carried":1}"#).count(),
        33,
        "{stream}"
    );
    assert_eq!(names(&lines[1]), map(1));
    let lines = said(&verb(&["runs", &first, &second]));
    assert_eq!(names(&lines[0]), map(34), "`runs` joins the map alike");
}

/// **The diagnostic preload is counted by its own projection too**: it
/// carries this crate's election and not the record's, so a path the record
/// elected and the crate did not is named, and a keyed `turn.started`, which
/// only an ordinary preload carries, crosses nothing of its own there.
///
/// Perturbation: take every payload that crossed as crossed whole and this
/// fails in both modes, neither member named. Watched.
#[test]
fn a_diagnostic_preload_is_counted_by_what_it_carried() {
    let scratch = Scratch::new("diagnostic");
    let load = load_electing(true, &[("flush", &["carried"])]);
    let flush = r#"{"carried":1,"resident_before":3,"resident_after":0}"#;
    let text = lines(&[
        ("", "load", &load),
        (
            "t-1",
            "turn.started",
            r#"{"request":"q","source":{"dialer":7},"novel":1}"#,
        ),
        ("", "flush", flush),
        ("", "unload", "{}"),
    ]);
    let (stream, named) = preloaded(&scratch, &text, &[]);
    assert!(
        stream.contains(r#""pairs":{"source":{"dialer":7}}"#),
        "{stream}"
    );
    assert_eq!(named, ["turn.started payload.novel 1"]);

    let (stream, named) = preloaded(&scratch, &text, &["--diagnostic", "--as", "d"]);
    assert!(!stream.contains("turn.started"), "{stream}");
    assert!(stream.contains(r#""pairs":{"resident_after":0,"resident_before":3}"#));
    assert_eq!(
        named,
        ["flush payload.carried 1", "turn.started payload.novel 1"]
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

/// **A key spelled as a mark, or one that holds a `.`, has a path of its
/// own, and a key given twice is one member**, under every verb, by the one
/// mechanism: a `\` stands before each `\`, `.`, `*`, `[` and `(` of a key.
/// The four members this repository's issue #54 measured, `*`, `q[]`,
/// `r(shape)` and `(line)` on one event, are four names and none of the four
/// marks, and of issue #53's `{"a.b":1,"a":{"b":2}}` the one key is
/// `payload.a\.b` and the nested member `payload.a.b`. A `novel` given twice
/// is counted once.
///
/// Perturbation: spell a key as the record does, or walk a key given twice
/// twice, and this fails under each verb. Each watched.
#[test]
fn a_key_spelled_as_a_mark_is_named_apart_from_it_by_every_verb() {
    let scratch = Scratch::new("spelled");
    let text = record(
        LOAD,
        r#","*":1,"q[]":1,"r(shape)":1,"(line)":1"#,
        &[r#"{"resident_before":3,"a.b":1,"a":{"b":2},"novel":1,"novel":2,"resident_after":0}"#],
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
                "flush payload.a 1",
                "flush payload.a.b 1",
                r"flush payload.a\.b 1",
                "flush payload.novel 1",
                r"load \(line) 1",
                r"load \* 1",
                r"load q\[] 1",
                r"load r\(shape) 1",
            ],
            "{arguments:?}"
        );
    }
}

const ACT: &str = r#"{"act":"0123456789abcdef","verb":"load","answer":"loaded","started_wall_ms":1,"ended_wall_ms":2,"started_monotonic_ns":"1000000","ended_monotonic_ns":"3000000"}"#;

/// **A verb whose reader asks a `session` says the events it passed over
/// for want of one**, each kind's under `(no session)`: `acts`, `derive` and
/// `preload` read through `record.rs`, whose envelope holds a `session`, so
/// a `flush` and an `admin.act` without one reach none of them. `acts`
/// counted no act and said nothing of the one it passed over until
/// 2026-12-24. **A verb whose reader asks none says no such row**: `runs`,
/// `signals`, `transcript`, `chat` and `stages` read both lines, and their line
/// is as it was.
/// Standard output is the same either way.
///
/// Perturbations: ask no `session` of any reader's count and the first three
/// say nothing; answer that every reader asks one and the other five name
/// the two events. Each watched.
#[test]
fn a_verb_says_the_events_it_passed_over_for_want_of_a_session() {
    let scratch = Scratch::new("passed-over");
    // The act stands before the run's last line, its `unload`.
    let mut whole = record(LOAD, "", &[CUT]);
    let last = whole.trim_end().rfind('\n').unwrap() + 1;
    whole.insert_str(
        last,
        &event(13, "", "admin.act", "", ACT).replace(r#""13""#, r#""12b""#),
    );
    let mut mixed = String::new();
    for line in whole.lines() {
        let passed = line.contains(r#""kind":"flush""#) || line.contains(r#""kind":"admin.act""#);
        mixed.push_str(&match passed {
            true => line.replace(r#""session":"s","#, ""),
            false => line.to_owned(),
        });
        mixed.push('\n');
    }
    assert_eq!(mixed.matches("session").count(), whole.lines().count() - 2);
    let path = scratch.write("record.ndjson", &mixed);
    for arguments in verbs(&path) {
        let out = verb(&arguments);
        let lines = said(&out);
        assert!(out.status.success(), "{arguments:?}: {lines:?}");
        assert!(!out.stdout.is_empty(), "{arguments:?} wrote its reading");
        let more = usize::from(matches!(arguments[0], "signals" | "preload"));
        if matches!(
            arguments[0],
            "runs" | "signals" | "transcript" | "chat" | "stages"
        ) {
            assert_eq!(lines.len(), more, "{arguments:?}: {lines:?}");
            continue;
        }
        // The two are lines passed over as well, said by their number.
        assert_eq!(lines.len(), 2 + more, "{arguments:?}: {lines:?}");
        assert!(lines[more].contains(r#""lines":2,"#), "{lines:?}");
        assert_eq!(
            names(&lines[1 + more]),
            ["admin.act (no session) 1", "flush (no session) 1"],
            "{arguments:?}"
        );
    }
    let acts = String::from_utf8(verb(&["acts", &path]).stdout).unwrap();
    assert!(
        acts.contains(r#""line":"total","acts":0,"standings":0"#),
        "{acts}"
    );
}

/// **A record none of whose events holds a `session` refuses by that**,
/// under `acts` and under `preload`, each naming how many events it passed
/// over, and the refusal stands alone. Until 2026-12-24 `acts` answered "the
/// record holds no run" and `preload` "the record holds no event", of a
/// record that holds a run. `derive` names the member, as
/// it did.
///
/// Perturbation: answer either verb's refusal as it was and this fails.
/// Each watched.
#[test]
fn a_record_with_no_session_refuses_by_what_it_holds() {
    let scratch = Scratch::new("none-read");
    let text = format!(
        "{}{}",
        record(LOAD, "", &[CUT]),
        event(90, "", "admin.act", "", ACT)
    )
    .replace(r#""session":"s","#, "");
    assert!(!text.contains("session"));
    let events = text.lines().count();
    let path = scratch.write("record.ndjson", &text);
    for (arguments, typed, refusal) in [
        (
            vec!["acts", path.as_str()],
            "analysis_refusal",
            format!(
                "the record holds {events} events with no `session`, and acts reads no event \
                 without one: it read none"
            ),
        ),
        (
            vec!["preload", path.as_str(), "-"],
            "analysis_refusal",
            format!(
                "the record holds {events} events with no `session`, and preload reads no \
                 event without one: it read none"
            ),
        ),
        (
            vec!["derive", path.as_str(), "--as", "d", "--devices", "0"],
            "derive_refusal",
            r#"MemberAbsent { member: "session" }"#.to_owned(),
        ),
    ] {
        let out = verb(&arguments);
        assert_eq!(out.status.code(), Some(1), "{arguments:?}");
        assert!(out.stdout.is_empty(), "{arguments:?}");
        let lines = said(&out);
        assert_eq!(lines.len(), 1, "{arguments:?}: {lines:?}");
        let line: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!(line[typed], refusal.as_str(), "{arguments:?}");
    }
}

/// **What a cut recall, a fault and a refusal say is known**, by every verb,
/// and a diagnostic preload carries the recall's `omitted`.
///
/// Perturbations: take `omitted`, the account or one of a refusal's three from the
/// known members and this fails; take `omitted` from the election and it does.
#[test]
fn a_cut_recall_and_an_answer_past_its_bound_are_known() {
    let scratch = Scratch::new("omitted");
    let recall = r#"{"ask":"recall","returned":[],"count":0,"omitted":{"turns":4,"events":8}}"#;
    let fault = r#"{"case":"state_answer_past_bound","account":{"organ":"state","ask":"shape","bytes":9,"bound":8}}"#;
    let text = lines(&[
        ("", "load", &load_electing(true, &[])),
        ("t-1", "turn.started", r#"{"request":"q"}"#),
        ("t-1", "recall", recall),
        ("t-1", "fault", fault),
        (
            "t-1",
            "fault",
            r#"{"case":"loop_broken","account":{"reason":"r","new":{"a":1}}}"#,
        ),
        (
            "t-1",
            "refusal",
            r#"{"seam":"placement","code":"c","detail":"d","name":"n"}"#,
        ),
        ("t-1", "turn.closed", r#"{"close":"clean"}"#),
        ("", "unload", "{}"),
    ]);
    let path = scratch.write("record.ndjson", &text);
    let out = verb(&["chat", &path]);
    assert!(out.status.success(), "{:?}", said(&out));
    assert_eq!(said(&out), Vec::<String>::new());
    let (stream, named) = preloaded(&scratch, &text, &["--diagnostic", "--as", "d"]);
    assert!(
        stream.contains(r#""omitted":{"turns":4,"events":8}"#),
        "{stream}"
    );
    assert_eq!(named, Vec::<String>::new());
}
