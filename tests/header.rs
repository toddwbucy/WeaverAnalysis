//! The watches of the header every reading's first line carries, per
//! `weaver-analysis-Spec` section 5 and `weaver-analysis-web-contract`
//! section 2.4 as of 2026-12-02.

use std::process::{Command, Output, Stdio};

use sha2::{Digest, Sha256};

const TWO_LOADS: &str = include_str!("fixtures/two-loads.ndjson");
const CERTIFIED: &str = include_str!("fixtures/diagnostic-certified.ndjson");
const COLUMNS: &str = include_str!("fixtures/columns-a.ndjson");
const LEFT: &str = "2026-11-18T20:46:33.019Z-a1-c7d00f68c4fd6cff";
const RIGHT: &str = "2026-11-18T21:23:50.100Z-a1-6fce877b6b0deae6";

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-header-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(arguments: &[&str], stdin: Option<&str>) -> Output {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    if let Some(text) = stdin {
        input.write_all(text.as_bytes()).unwrap();
    }
    drop(input);
    child.wait_with_output().unwrap()
}

fn sha256(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// A capture the comparison admits: the column fixture behind a `load` that
/// names its loop and its member.
fn capture() -> String {
    r#"{"session":"s-karl-1","run":"r","sequence":"0","kind":"load","payload":{"composer":{"binary":"worker"},"state_member":true}}"#
        .to_string()
        + "\n"
        + COLUMNS
}

/// A serving record of one run with the field elected, so `field` answers
/// one line at `t-1:10`.
fn field_record() -> String {
    [
        r#"{"session":"s","run":"r-1","sequence":"0","kind":"load","payload":{"field":3}}"#,
        r#"{"session":"s","run":"r-1","turn":"t-1","sequence":"1","kind":"model.field","payload":{"position":10,"ranked":[{"token":100,"probability":0.9}],"realized":0}}"#,
        r#"{"session":"s","run":"r-1","turn":"t-1","sequence":"2","kind":"model.measurement","payload":{"output_tokens":[100],"entropies":[0.5]}}"#,
        r#"{"session":"s","run":"r-1","sequence":"3","kind":"unload"}"#,
    ]
    .join("\n")
        + "\n"
}

/// **Every reading verb's first line leads with its header, and no other
/// line carries one.** The header names the verb and the emitter, each input
/// by its sha256 and length where the verb read it to its end before the
/// line, and the runs the reading covers. The verb's own members follow it
/// on the same line.
///
/// Perturbations: write the header as a line of its own and the own-members
/// check fails; put it after the verb's members and the leading check fails;
/// put it on every line and the later-lines check fails; hash nothing in
/// `consume` and the digests fail. Watched under each.
#[test]
fn every_reading_verb_leads_with_its_header() {
    let scratch = Scratch::new();
    let two = scratch.write("two.ndjson", TWO_LOADS);
    let certified = scratch.write("certified.ndjson", CERTIFIED);
    let capture_text = capture();
    let capture = scratch.write("capture.ndjson", &capture_text);
    let emitter = format!("weaver-analysis/{}", env!("CARGO_PKG_VERSION"));
    let both = vec![LEFT, RIGHT];
    for (verb, arguments, own, records, runs) in [
        (
            "signals",
            vec!["signals", two.as_str()],
            "generations",
            Some(vec![sha256(TWO_LOADS)]),
            Some(both.clone()),
        ),
        (
            "runs",
            vec!["runs", two.as_str()],
            "whole",
            Some(vec![sha256(TWO_LOADS)]),
            Some(both.clone()),
        ),
        (
            "compare-runs",
            vec!["compare-runs", two.as_str()],
            "verdict",
            Some(vec![sha256(TWO_LOADS)]),
            Some(both.clone()),
        ),
        (
            "read",
            vec!["read", certified.as_str()],
            "outcome",
            Some(vec![sha256(CERTIFIED)]),
            Some(vec!["2026-09-01T01:29:13.421Z-karl-098198ee15c3580f"]),
        ),
        (
            "compare",
            vec!["compare", capture.as_str(), capture.as_str()],
            "verdict",
            Some(vec![sha256(&capture_text), sha256(&capture_text)]),
            None,
        ),
    ] {
        let out = run(&arguments, None);
        let stdout = String::from_utf8(out.stdout).unwrap();
        let mut lines = stdout.lines();
        let first = lines
            .next()
            .unwrap_or_else(|| panic!("{verb}: no line; {}", String::from_utf8_lossy(&out.stderr)));
        assert!(
            first.starts_with(&format!(
                r#"{{"header":{{"verb":"{verb}","emitter":"{emitter}""#
            )),
            "{verb}: {first}"
        );
        let line: serde_json::Value = serde_json::from_str(first).unwrap();
        assert!(
            line.get(own).is_some(),
            "{verb}: its own member {own} rides the same line"
        );
        let header = &line["header"];
        let named: Option<Vec<String>> = header.get("records").map(|r| {
            r.as_array()
                .unwrap()
                .iter()
                .map(|e| e["sha256"].as_str().unwrap().to_string())
                .collect()
        });
        assert_eq!(named, records, "{verb}");
        if let Some(records) = header.get("records") {
            for record in records.as_array().unwrap() {
                assert!(record["bytes"].as_u64().unwrap() > 0, "{verb}");
            }
        }
        let covered: Option<Vec<&str>> = header.get("runs").map(|r| {
            r.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect()
        });
        assert_eq!(covered, runs, "{verb}");
        for later in lines {
            assert!(!later.contains(r#""header":"#), "{verb}: {later}");
        }
    }
}

/// **A record is named only where the verb read it to its end before its
/// first line.** `field` answers as it drains, so its first line names no
/// record, and names the run only where the invocation named one.
/// `signals` over a diagnostic record stops at the bracket's close, before
/// the input's end, so it names none either. A pipe read to its end is
/// named as a file is.
///
/// Perturbations: name every input whether or not it was read to its end
/// and the diagnostic case fails; name the run `field` did not ask for and
/// the unnamed case fails. Watched under each.
#[test]
fn only_an_input_read_to_its_end_is_named() {
    let scratch = Scratch::new();
    let field = scratch.write("field.ndjson", &field_record());
    for (arguments, runs) in [
        (vec!["field", field.as_str(), "--position", "t-1:10"], None),
        (
            vec![
                "field",
                field.as_str(),
                "--position",
                "t-1:10",
                "--run",
                "r-1",
            ],
            Some(serde_json::json!(["r-1"])),
        ),
    ] {
        let out = run(&arguments, None);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let first: serde_json::Value =
            serde_json::from_slice(out.stdout.split(|b| *b == b'\n').next().unwrap()).unwrap();
        assert_eq!(first["header"]["verb"], "field");
        assert!(first["header"].get("records").is_none(), "{first}");
        assert_eq!(first["header"].get("runs").cloned(), runs);
        assert_eq!(first["position"], 10);
    }

    let certified = scratch.write("certified.ndjson", CERTIFIED);
    let out = run(&["signals", &certified], None);
    let first: serde_json::Value =
        serde_json::from_slice(out.stdout.split(|b| *b == b'\n').next().unwrap()).unwrap();
    assert!(
        first["header"].get("records").is_none(),
        "{}",
        first["header"]
    );

    let out = run(&["runs", "-"], Some(TWO_LOADS));
    let first: serde_json::Value =
        serde_json::from_slice(out.stdout.split(|b| *b == b'\n').next().unwrap()).unwrap();
    assert_eq!(
        first["header"]["records"],
        serde_json::json!([{"sha256": sha256(TWO_LOADS), "bytes": TWO_LOADS.len()}])
    );
}

/// **The counting stream hashes exactly what its reader consumed**, read by
/// lines or read whole, and names nothing until its reader reaches the end.
///
/// Perturbation: hash in `fill_buf` instead of `consume` and the line-read
/// digest counts bytes twice. Watched.
#[test]
fn the_counted_stream_hashes_what_was_consumed() {
    use std::io::{BufRead, Read};
    use weaver_analysis::header::Counted;
    let text = "first line\nsecond line\nno final newline";
    let mut by_lines = Counted::new(std::io::Cursor::new(text.as_bytes()));
    let mut line = String::new();
    by_lines.read_line(&mut line).unwrap();
    assert!(by_lines.record().is_none(), "not at the end yet");
    while by_lines.read_line(&mut line).unwrap() > 0 {}
    let record = by_lines.record().expect("read to the end");
    assert_eq!(record.sha256, sha256(text));
    assert_eq!(record.bytes, text.len() as u64);

    let mut whole = Counted::new(std::io::BufReader::with_capacity(
        4,
        std::io::Cursor::new(text.as_bytes()),
    ));
    let mut held = Vec::new();
    whole.read_to_end(&mut held).unwrap();
    assert_eq!(whole.record().unwrap().sha256, sha256(text));
}

const ABANDONED: &str = include_str!("fixtures/diagnostic-abandoned.ndjson");
const SERVING: &str = include_str!("fixtures/serving-source.ndjson");
const REPLAY: &str = "2026-09-01T01:29:13.421Z-karl-098198ee15c3580f";

/// The header's `facts` member of a verb's first line, as written.
fn facts_of(arguments: &[&str], stdin: Option<&str>) -> serde_json::Value {
    let out = run(arguments, stdin);
    let stdout = String::from_utf8(out.stdout).unwrap();
    let first = stdout.lines().next().unwrap_or_else(|| {
        panic!(
            "{arguments:?}: no line; {}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let line: serde_json::Value = serde_json::from_str(first).unwrap();
    line["header"]["facts"].clone()
}

/// **The record's own facts ride the header once per run**, per
/// `weaver-analysis-web-contract` section 2.3 as of 2026-12-10: each run's
/// opening kind and, where its close landed, its bracket's outcome, each as
/// the record spelled it. A serving run names `load` and no bracket; a
/// certified replay names `replay.opened` and `certified`; an abandoned one
/// `abandoned`; a later close changes nothing, and a close stating an outcome
/// no reading recognizes is passed over; a replay whose close never landed,
/// or landed stating no outcome, names its opening alone,
/// the unclosed answer; and a drain begun after a run's opening names no
/// opening, since what it saw first opens nothing. Only the runs the header
/// names are described.
///
/// Perturbations: drop `.facts(..)` from `signals` and its cases fail; take
/// the opening from whatever event a run first drains and the mid-run case
/// fails; take the outcome from the close's whole payload and the bracket
/// cases fail; let every close replace the bracket and the re-closed case
/// fails; accept any outcome kind and the unrecognized-close case fails; describe every drained run rather than the named ones and the
/// transcript case fails. Watched under each.
#[test]
fn each_run_carries_the_records_own_facts() {
    let scratch = Scratch::new();
    let certified = scratch.write("certified.ndjson", CERTIFIED);
    let abandoned = scratch.write("abandoned.ndjson", ABANDONED);
    let two = scratch.write("two.ndjson", TWO_LOADS);
    assert_eq!(
        facts_of(&["signals", &certified], None),
        serde_json::json!([{"run": REPLAY, "opening": "replay.opened", "bracket": "certified"}])
    );
    assert_eq!(
        facts_of(&["read", &certified], None),
        serde_json::json!([{"run": REPLAY, "opening": "replay.opened", "bracket": "certified"}])
    );
    assert_eq!(
        facts_of(&["signals", &two], None),
        serde_json::json!([{"run": LEFT, "opening": "load"}, {"run": RIGHT, "opening": "load"}])
    );
    assert_eq!(
        facts_of(&["runs", &abandoned], None),
        serde_json::json!([{
            "run": "2026-09-01T01:18:54.615Z-karl-9107b1ec10790e22",
            "opening": "replay.opened",
            "bracket": "abandoned"
        }])
    );
    let unclosed: String = CERTIFIED
        .lines()
        .filter(|l| !l.contains(r#""kind":"replay.closed""#))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(unclosed, CERTIFIED, "the close left the record");
    assert_eq!(
        facts_of(&["runs", "-"], Some(&unclosed)),
        serde_json::json!([{"run": REPLAY, "opening": "replay.opened"}])
    );
    // A later close neither replaces nor clears the first stated outcome,
    // which is the one the reading itself answers by.
    let reclosed = format!(
        "{CERTIFIED}{}\n{}\n",
        r#"{"session":"s-karl-1","run":"2026-09-01T01:29:13.421Z-karl-098198ee15c3580f","sequence":"15","kind":"replay.closed","payload":{"outcome":{"kind":"abandoned"}}}"#,
        r#"{"session":"s-karl-1","run":"2026-09-01T01:29:13.421Z-karl-098198ee15c3580f","sequence":"16","kind":"replay.closed","payload":{}}"#,
    );
    for verb in ["runs", "read"] {
        assert_eq!(
            facts_of(&[verb, "-"], Some(&reclosed)),
            serde_json::json!([{"run": REPLAY, "opening": "replay.opened", "bracket": "certified"}]),
            "{verb}"
        );
    }
    // A close stating an outcome no reading recognizes is passed over, as
    // `brackets` passes over it, and the later certified close is the bracket.
    let close_line = CERTIFIED
        .lines()
        .find(|l| l.contains(r#""kind":"replay.closed""#))
        .unwrap();
    let unrecognized = close_line.replace(r#"{"kind":"certified"}"#, r#"{"kind":"unheard"}"#);
    assert_ne!(unrecognized, close_line, "the outcome was replaced");
    let preceded = CERTIFIED.replace(close_line, &format!("{unrecognized}\n{close_line}"));
    for verb in ["runs", "read"] {
        assert_eq!(
            facts_of(&[verb, "-"], Some(&preceded)),
            serde_json::json!([{"run": REPLAY, "opening": "replay.opened", "bracket": "certified"}]),
            "{verb}"
        );
    }
    // A close stating no outcome at all names no bracket, which reads as not
    // certified, exactly as a close that never landed does.
    let bare = CERTIFIED.replace(
        close_line,
        &close_line.replace(
            r#""payload":{"outcome":{"kind":"certified"}}"#,
            r#""payload":{}"#,
        ),
    );
    assert_ne!(bare, CERTIFIED, "the outcome left the close");
    assert_eq!(
        facts_of(&["runs", "-"], Some(&bare)),
        serde_json::json!([{"run": REPLAY, "opening": "replay.opened"}])
    );
    let serving_run = "2026-08-29T21:50:19.925Z-karl-93ebb51980edc046";
    let mid_run: String = SERVING
        .lines()
        .filter(|l| !l.contains(r#""kind": "load""#) && !l.contains(r#""kind":"load""#))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(mid_run, SERVING, "the opening left the record");
    assert_eq!(
        facts_of(&["transcript", "-"], Some(&mid_run)),
        serde_json::json!([{"run": serving_run}])
    );
    let both = format!("{SERVING}{TWO_LOADS}");
    assert_eq!(
        facts_of(&["transcript", "-", "--run", LEFT], Some(&both)),
        serde_json::json!([{"run": LEFT, "opening": "load"}])
    );
}
