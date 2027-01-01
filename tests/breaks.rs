//! The watches of breaks in each reading, per `weaver-analysis-Spec`
//! section 5 as of 2026-12-21: `transcript` writes a line of its own at a
//! break's place and joins no turn across it, `compare-runs` answers
//! incomparable over a run with a break or without its `end`, `read`,
//! `compare`, `derive` and `preload` refuse over either, naming the first,
//! and `signals` over a diagnostic record refuses over a break it drained
//! before the bracket's close.
//!
//! Each run's file here is built from a fixture's run, as `tests/store.rs`
//! builds them, with the break written where the test says.

use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SERVING: &str = include_str!("fixtures/serving-source.ndjson");
const TWO_LOADS: &str = include_str!("fixtures/two-loads.ndjson");
const CERTIFIED: &str = include_str!("fixtures/diagnostic-certified.ndjson");

const RUN_LINE: &str =
    r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#;
const GAP: &str = r#"{"lines":1,"bytes":4}"#;
const SENTENCE: &str = "the agent dropped 1 lines (4 bytes) while its buffer was full";

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-breaks-{}-{}",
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

/// One line of a run's file to write: a body's name and the body.
enum Put<'a> {
    Event(&'a str),
    Body(&'static str, &'a str),
    /// A line that is not a feed line, written as it stands.
    Raw(&'a str),
}

/// The feed lines, numbered from 2 after a feed's line 1, each chained to
/// the line before it.
fn file(puts: &[Put]) -> String {
    let mut prev = sha(b"line 1");
    let mut n = 2;
    let mut text = String::new();
    for put in puts {
        let (name, body) = match put {
            Put::Event(event) => ("event", *event),
            Put::Body(name, body) => (*name, *body),
            Put::Raw(raw) => {
                text.push_str(raw);
                text.push('\n');
                continue;
            }
        };
        let line = format!(r#"{{"n":{n},"prev":"{prev}","{name}":{body}}}"#);
        prev = sha(line.as_bytes());
        n += 1;
        text.push_str(&line);
        text.push('\n');
    }
    text
}

fn events(record: &str) -> Vec<&str> {
    record.lines().filter(|line| !line.is_empty()).collect()
}

/// A run's events wrapped whole: its `run` line, each event with `extra`
/// written after the event at `after` (or before every event for `None`),
/// and its `end` where `end` asks for it.
fn wrapped(events: &[&str], after: Option<usize>, extra: &[Put], end: bool) -> String {
    let mut puts = vec![Put::Body("run", RUN_LINE)];
    let mut extra: Vec<&Put> = extra.iter().collect();
    if after.is_none() {
        puts.extend(extra.drain(..).map(copy));
    }
    for (at, event) in events.iter().enumerate() {
        puts.push(Put::Event(event));
        if after == Some(at) {
            puts.extend(extra.drain(..).map(copy));
        }
    }
    if end {
        puts.push(Put::Body("end", r#"{"reason":"closed"}"#));
    }
    file(&puts)
}

fn copy<'a>(put: &Put<'a>) -> Put<'a> {
    match put {
        Put::Event(event) => Put::Event(event),
        Put::Body(name, body) => Put::Body(name, body),
        Put::Raw(raw) => Put::Raw(raw),
    }
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// The reading's lines, the header taken off the first.
fn lines(out: &Output) -> Vec<Value> {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut lines: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    if let Some(first) = lines.first_mut() {
        first.as_object_mut().unwrap().remove("header");
    }
    lines
}

fn run_of(event: &str) -> String {
    serde_json::from_str::<Value>(event).unwrap()["run"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn refusal(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "nothing is written before a refusal");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn transcript_says_a_break_at_its_place_and_joins_no_turn_across_it() {
    let scratch = Scratch::new();
    let events = events(SERVING);
    let run = run_of(events[0]);
    let bare = scratch.write("bare.ndjson", SERVING);
    // The gap stands between turn t-1's output and its measurement.
    let file = scratch.write(
        "gapped.feed",
        &wrapped(&events, Some(5), &[Put::Body("gap", GAP)], true),
    );
    let before = lines(&verb(&["transcript", &bare]));
    let after = lines(&verb(&["transcript", &file]));
    let at = before
        .iter()
        .position(|line| line["sequence"] == "5")
        .unwrap();
    let mut output = before[at].clone();
    let object = output.as_object_mut().unwrap();
    let joined = [
        "generation",
        "output_count",
        "measured",
        "input_count",
        "prefill_ns",
        "decode_ns",
    ];
    for member in joined {
        object.remove(member);
    }
    let measured = serde_json::json!({
        "kind": "generation", "turn": "t-1", "sequence": "6", "generation": 0,
        "output_count": before[at]["output_count"], "measured": "6",
        "input_count": before[at]["input_count"], "prefill_ns": before[at]["prefill_ns"],
        "decode_ns": before[at]["decode_ns"],
    });
    let said = serde_json::json!({
        "kind": "break", "run": run,
        "break": {"position": 8, "line": 9, "kind": "gap", "sentence": SENTENCE},
    });
    let mut expected = before[..at].to_vec();
    expected.extend([output, said, measured]);
    expected.extend(before[at + 1..].iter().cloned().map(unchained));
    assert_eq!(after, expected);

    // **No count crosses a break**: a gap between the turns leaves the second
    // turn's generation with no count before it, and every other line as the
    // bare record reads it.
    let file = scratch.write(
        "between.feed",
        &wrapped(&events, Some(8), &[Put::Body("gap", GAP)], true),
    );
    let after = lines(&verb(&["transcript", &file]));
    let at = before
        .iter()
        .position(|line| line["sequence"] == "9")
        .unwrap();
    let said = serde_json::json!({
        "kind": "break", "run": run,
        "break": {"position": 11, "line": 12, "kind": "gap", "sentence": SENTENCE},
    });
    let mut expected = before[..at].to_vec();
    expected.push(said);
    expected.extend(before[at..].iter().cloned().map(unchained));
    assert_eq!(before[at + 2]["resident_before"], 73, "{}", before[at + 2]);
    assert_eq!(after, expected);
}

/// A generation line as it reads with no count standing before it.
fn unchained(mut line: Value) -> Value {
    let object = line.as_object_mut().unwrap();
    object.remove("resident_before");
    object.remove("residual");
    line
}

#[test]
fn transcript_says_a_break_before_the_first_event_and_after_the_end() {
    let scratch = Scratch::new();
    let events = events(SERVING);
    let run = run_of(events[0]);
    let mut text = wrapped(&events, None, &[Put::Body("gap", GAP)], true);
    text.push_str("past the end\nand again\n");
    let file = scratch.write("ends.feed", &text);
    let read = lines(&verb(&["transcript", &file]));
    assert_eq!(read[0]["kind"], "break", "{}", read[0]);
    assert_eq!(read[0]["run"], run.as_str());
    assert_eq!(read[0]["break"]["kind"], "gap");
    let last = read.last().unwrap();
    assert_eq!(last["kind"], "break", "{last}");
    assert_eq!(last["break"]["kind"], "after_end");
    assert_eq!(last["break"]["count"], 2, "the count is whole");
}

#[test]
fn transcript_says_only_its_own_run_s_breaks() {
    let scratch = Scratch::new();
    let events = events(TWO_LOADS);
    let first = run_of(events[0]);
    let split = events.iter().position(|e| run_of(e) != first).unwrap();
    let second = run_of(events[split]);
    let gapped = scratch.write(
        "first.feed",
        &wrapped(&events[..split], Some(2), &[Put::Body("gap", GAP)], true),
    );
    let clean = scratch.write("second.feed", &wrapped(&events[split..], None, &[], true));
    let breaks = |run: &str| {
        lines(&verb(&["transcript", &gapped, &clean, "--run", run]))
            .into_iter()
            .filter(|line| line["kind"] == "break")
            .count()
    };
    assert_eq!(breaks(&first), 1);
    assert_eq!(breaks(&second), 0, "the other run's file holds the break");
}

#[test]
fn the_numbering_of_entries_holds_across_a_gap_as_it_stands() {
    let scratch = Scratch::new();
    let events = events(SERVING);
    // The gap took turn t-1's measurement.
    let mut kept: Vec<&str> = events.clone();
    kept.remove(6);
    let file = scratch.write(
        "taken.feed",
        &wrapped(&kept, Some(5), &[Put::Body("gap", GAP)], true),
    );
    let transcript = lines(&verb(&["transcript", &file]));
    let generations: Vec<&Value> = transcript
        .iter()
        .filter(|line| line["kind"] == "generation")
        .collect();
    assert_eq!(generations.len(), 2);
    assert!(
        generations[0].get("generation").is_none(),
        "no entry for t-1"
    );
    assert_eq!(generations[1]["generation"], 0, "t-2 is the first entry");
    let summary = &lines(&verb(&["signals", &file]))[0];
    assert_eq!(summary["generations"].as_array().unwrap().len(), 1);
    assert!(summary["generations"][0].get("digest").is_none());
}

#[test]
fn compare_runs_is_incomparable_over_a_break_or_a_missing_end() {
    let scratch = Scratch::new();
    let events = events(TWO_LOADS);
    let first = run_of(events[0]);
    let split = events.iter().position(|e| run_of(e) != first).unwrap();
    let second = run_of(events[split]);
    let left = scratch.write("left.feed", &wrapped(&events[..split], None, &[], true));
    let clean = scratch.write("clean.feed", &wrapped(&events[split..], None, &[], true));
    let gapped = scratch.write(
        "gapped.feed",
        &wrapped(&events[split..], Some(2), &[Put::Body("gap", GAP)], true),
    );
    let open = scratch.write("open.feed", &wrapped(&events[split..], None, &[], false));
    let out = verb(&["compare-runs", &left, &clean]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let incomparable = |right: &str| {
        let out = verb(&["compare-runs", &left, right]);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        let detail: Value = serde_json::from_slice(&out.stderr).unwrap();
        detail["incomparable"].as_str().unwrap().to_owned()
    };
    assert_eq!(
        incomparable(&gapped),
        format!("run {second} holds a break at line 6 of {gapped}, its first, a gap: {SENTENCE}")
    );
    assert_eq!(
        incomparable(&open),
        format!(
            "run {second}'s file {open} holds no `end`: a run still being written is not compared"
        )
    );
}

#[test]
fn the_gating_verbs_refuse_over_a_break_naming_the_first() {
    let scratch = Scratch::new();
    let serving = events(SERVING);
    let certified = events(CERTIFIED);
    let gapped = |name: &str, events: &[&str]| {
        scratch.write(
            name,
            &wrapped(
                events,
                Some(3),
                &[Put::Raw("not a feed line"), Put::Body("gap", GAP)],
                true,
            ),
        )
    };
    let serving_file = gapped("serving.feed", &serving);
    let certified_file = gapped("certified.feed", &certified);
    let first = |verb: &str, path: &str| {
        format!(
            "the input {path} holds a break, and {verb} reads no run across one: its first is \
             not_feed: the copy's line at position 6 is not a feed line: it is not read"
        )
    };
    for (arguments, path, name) in [
        (vec!["read", &certified_file], &certified_file, "read"),
        (
            vec!["compare", &certified_file, &certified_file],
            &certified_file,
            "compare",
        ),
        (
            vec!["derive", &serving_file, "--as", "s", "--devices", "0"],
            &serving_file,
            "derive",
        ),
        (
            vec!["preload", &serving_file, "-"],
            &serving_file,
            "preload",
        ),
        (
            vec!["signals", &certified_file],
            &certified_file,
            "signals over a diagnostic record",
        ),
    ] {
        let error = refusal(&verb(&arguments));
        assert!(error.contains(&first(name, path)), "{arguments:?}: {error}");
    }
}

#[test]
fn the_gating_verbs_refuse_over_a_run_s_file_without_its_end() {
    let scratch = Scratch::new();
    let serving = scratch.write("serving.feed", &wrapped(&events(SERVING), None, &[], false));
    let certified = scratch.write(
        "certified.feed",
        &wrapped(&events(CERTIFIED), None, &[], false),
    );
    let missing = |verb: &str, path: &str| {
        format!(
            "the input {path} holds no `end` for its run, and {verb} reads closed runs only: a \
             run still being written is not read"
        )
    };
    for (arguments, path, name) in [
        (vec!["read", &certified], &certified, "read"),
        (
            vec!["compare", &certified, &certified],
            &certified,
            "compare",
        ),
        (
            vec!["derive", &serving, "--as", "s", "--devices", "0"],
            &serving,
            "derive",
        ),
        (vec!["preload", &serving, "-"], &serving, "preload"),
    ] {
        let error = refusal(&verb(&arguments));
        assert!(
            error.contains(&missing(name, path)),
            "{arguments:?}: {error}"
        );
    }
}

#[test]
fn diagnostic_signals_reads_past_a_break_it_never_drained() {
    let scratch = Scratch::new();
    let certified = events(CERTIFIED);
    // The gap stands after the bracket's close, past where signals stops,
    // and the copy holds no `end`: neither is asked for.
    let file = scratch.write(
        "late.feed",
        &wrapped(
            &certified,
            Some(certified.len() - 1),
            &[Put::Body("gap", GAP)],
            false,
        ),
    );
    let read = lines(&verb(&["signals", &file]));
    let closing = read.last().unwrap();
    assert!(closing["feeds"][0]["breaks"].as_array().unwrap().is_empty());
    // A serving series reads across a break, its run without its digest.
    let serving = scratch.write(
        "serving.feed",
        &wrapped(&events(SERVING), Some(3), &[Put::Body("gap", GAP)], true),
    );
    let summary = &lines(&verb(&["signals", &serving]))[0];
    assert!(summary["generations"][0].get("digest").is_none());
}

#[test]
fn compare_runs_checks_each_side_s_own_input() {
    let scratch = Scratch::new();
    let events = events(TWO_LOADS);
    let first = run_of(events[0]);
    let split = events.iter().position(|e| run_of(e) != first).unwrap();
    let run = &events[..split];
    let clean = scratch.write("clean.feed", &wrapped(run, None, &[], true));
    let gapped = scratch.write(
        "gapped.feed",
        &wrapped(run, Some(2), &[Put::Body("gap", GAP)], true),
    );
    let bare = scratch.write("bare.ndjson", &(run.join("\n") + "\n"));
    let pair = format!("{first},{first}");
    for left in [&clean, &bare] {
        let out = verb(&["compare-runs", left, &gapped, "--runs", &pair]);
        assert_eq!(out.status.code(), Some(1), "{left}");
        assert!(out.stdout.is_empty(), "{left}");
        let detail: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(
            detail["incomparable"],
            format!(
                "run {first} holds a break at line 6 of {gapped}, its first, a gap: {SENTENCE}"
            ),
            "{left}"
        );
    }
}

#[test]
fn signals_refuses_a_break_that_may_have_taken_the_opening() {
    let scratch = Scratch::new();
    let certified = events(CERTIFIED);
    // The gap took `replay.opened`, so the copy reads as no replay at all.
    let file = scratch.write(
        "opening-taken.feed",
        &wrapped(&certified[1..], None, &[Put::Body("gap", GAP)], true),
    );
    let error = refusal(&verb(&["signals", &file]));
    assert!(
        error.contains(&format!(
            "the input {file} holds a break before its first event, so whether its run is a \
             replay is not in the copy, and signals reads no series it cannot gate: its first \
             is gap: {SENTENCE}"
        )),
        "{error}"
    );
}

#[test]
fn compare_runs_checks_the_left_side_too() {
    let scratch = Scratch::new();
    let events = events(TWO_LOADS);
    let first = run_of(events[0]);
    let split = events.iter().position(|e| run_of(e) != first).unwrap();
    let gapped = scratch.write(
        "left-gapped.feed",
        &wrapped(&events[..split], Some(2), &[Put::Body("gap", GAP)], true),
    );
    let open = scratch.write(
        "left-open.feed",
        &wrapped(&events[..split], None, &[], false),
    );
    let right = scratch.write("right.feed", &wrapped(&events[split..], None, &[], true));
    let incomparable = |left: &str| {
        let out = verb(&["compare-runs", left, &right]);
        assert_eq!(out.status.code(), Some(1), "{left}");
        assert!(out.stdout.is_empty(), "{left}");
        let detail: Value = serde_json::from_slice(&out.stderr).unwrap();
        detail["incomparable"].as_str().unwrap().to_owned()
    };
    assert_eq!(
        incomparable(&gapped),
        format!("run {first} holds a break at line 6 of {gapped}, its first, a gap: {SENTENCE}")
    );
    assert_eq!(
        incomparable(&open),
        format!(
            "run {first}'s file {open} holds no `end`: a run still being written is not compared"
        )
    );
}

/// **`chat` says a break at its place, and a turn it falls in has no
/// digest**: its lines may not be the ones sent. A turn beside it keeps the
/// digest the bare record gives it.
///
/// Perturbation: keep the open turn's digest across a break, or say no line
/// for it, and this fails.
#[test]
fn chat_says_a_break_and_gives_its_turn_no_digest() {
    let scratch = Scratch::new();
    let events = events(SERVING);
    let run = run_of(events[0]);
    let bare = scratch.write("bare.ndjson", SERVING);
    let whole = scratch.write("whole.feed", &wrapped(&events, None, &[], true));
    let file = scratch.write(
        "gapped.feed",
        &wrapped(&events, Some(5), &[Put::Body("gap", GAP)], true),
    );
    let before = lines(&verb(&["chat", &bare]));
    assert_eq!(before, lines(&verb(&["chat", &whole])));
    let after = lines(&verb(&["chat", &file]));
    let turns = |lines: &[Value]| -> Vec<(Value, Value)> {
        let turns = lines.iter().filter(|line| line["line"] == "exchange");
        turns
            .map(|line| (line["whole"].clone(), line["turn_sha256"].clone()))
            .collect()
    };
    let (before, held) = (turns(&before), turns(&after));
    assert!(
        before.len() > 1
            && before
                .iter()
                .all(|(whole, sha)| *whole == true && sha.is_string())
    );
    assert_eq!(held[0], (Value::Bool(false), Value::Null));
    assert_eq!(held[1..], before[1..]);
    let said: Vec<&Value> = after
        .iter()
        .filter(|line| line["line"] == "break")
        .collect();
    assert_eq!(said.len(), 1);
    assert_eq!(
        *said[0],
        serde_json::json!({
            "line": "break", "run": run,
            "break": {"position": 8, "line": 9, "kind": "gap", "sentence": SENTENCE},
        })
    );
}

/// **A break before a run's first event stands under the run**, and **a close
/// that the next line does not follow has no digest**: its line may be
/// altered, and only the next line tells.
///
/// Perturbation: say no break of a run not yet seen, or keep the digest of a
/// close whose chain breaks, and this fails.
#[test]
fn chat_says_an_early_break_and_trusts_no_close_the_chain_denies() {
    let scratch = Scratch::new();
    let events = events(SERVING);
    let file = scratch.write(
        "early.feed",
        &wrapped(&events, None, &[Put::Body("gap", GAP)], true),
    );
    let after = lines(&verb(&["chat", &file]));
    assert_eq!(after[0]["line"], "run");
    assert_eq!(after[1]["line"], "break");
    assert_eq!(after[1]["break"]["kind"], "gap");
    let page = verb(&["chat", &file, "--text"]);
    assert!(String::from_utf8_lossy(&page.stdout).contains("damaged or incomplete at this place"));

    let whole = wrapped(&events, None, &[], true);
    let close = r#""close": "clean""#;
    assert!(whole.contains(close));
    let altered = scratch.write(
        "altered.feed",
        &whole.replacen(close, r#""close": "cleam""#, 1),
    );
    let after = lines(&verb(&["chat", &altered]));
    let turns: Vec<&Value> = after.iter().filter(|l| l["line"] == "exchange").collect();
    assert_eq!(turns[0]["close"], "cleam");
    assert_eq!(turns[0]["whole"], false);
    assert!(turns[0].get("turn_sha256").is_none());
    assert!(turns[1]["turn_sha256"].is_string());
}

/// A run of the lines given, each its kind, its turn and its payload, numbered
/// from 0 as the agent numbers them.
fn run_with(events: &[(&str, Option<&str>, &str)]) -> Vec<String> {
    let line = |(sequence, (kind, turn, payload)): (usize, &(&str, Option<&str>, &str))| {
        let turn = turn.map_or(String::new(), |turn| format!(r#""turn":"{turn}","#));
        format!(
            r#"{{"session":"s","run":"r",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
        )
    };
    events.iter().enumerate().map(line).collect()
}

/// A run's file of these events, the ones named lost with a `gap` in the place
/// of each, or with nothing there where `said` is false.
fn without(events: &[String], lost: &[usize], said: bool) -> String {
    let mut puts = vec![Put::Body("run", RUN_LINE)];
    for (at, event) in events.iter().enumerate() {
        if !lost.contains(&at) {
            puts.push(Put::Event(event));
        } else if said {
            puts.push(Put::Body("gap", GAP));
        }
    }
    puts.push(Put::Body("end", r#"{"reason":"closed"}"#));
    file(&puts)
}

const HELD: &str = r#"{"state":"held","by":"hold"}"#;
const RELEASED: &str = r#"{"state":"released","line":"release-turn","uid":0}"#;

/// A turn held and released, and one after it that is held and released too.
fn two_holds() -> Vec<String> {
    run_with(&[
        ("load", None, "{}"),
        ("turn.started", Some("t-1"), "{}"),
        ("turn.path", Some("t-1"), HELD),
        ("turn.path", Some("t-1"), RELEASED),
        ("turn.closed", Some("t-1"), "{}"),
        ("turn.started", Some("t-2"), "{}"),
        ("turn.path", Some("t-2"), HELD),
        ("turn.path", Some("t-2"), RELEASED),
        ("turn.closed", Some("t-2"), "{}"),
    ])
}

/// **`transcript` reads on past a hold whose `held` or end was lost**, where the
/// file shows the loss: a break, and the events' own numbers with a hole there.
/// The `break` line stands in the place, and every other line as it was.
///
/// Perturbations: refuse as for a whole file; clear the open hold alone, or the
/// ended ones alone. Each fails here.
#[test]
fn transcript_reads_on_past_a_hold_that_lost_a_line() {
    let scratch = Scratch::new();
    let events = two_holds();
    let kinds = |text: &str| -> Vec<Value> {
        let file = scratch.write("run.feed", text);
        lines(&verb(&["transcript", &file]))
            .into_iter()
            .map(|line| json!([line["kind"], line["sequence"], line["record"]["state"]]))
            .collect()
    };
    let whole = kinds(&without(&events, &[], true));
    let paths = |lines: &[Value]| -> Vec<Value> {
        let path = |line: &&Value| line[0] == "turn.path";
        lines.iter().filter(path).cloned().collect()
    };
    assert_eq!(paths(&whole).len(), 4);
    // The `held` lost, its end, both, and the end of one with the `held` of the
    // next, by which a second end would stand in one turn.
    for lost in [&[2][..], &[3], &[2, 3], &[3, 4, 5, 6], &[2, 7]] {
        let said = kinds(&without(&events, lost, true));
        let gone = |line: &Value| lost.iter().any(|at| line[1] == json!(at.to_string()));
        let mut left = paths(&whole);
        left.retain(|line| !gone(line));
        assert_eq!(paths(&said), left, "{lost:?}");
        let breaks = said.iter().filter(|line| line[0] == "break").count();
        assert_eq!(breaks, lost.len(), "{lost:?}");
    }

    // One turn held twice, the second `held` lost.
    let mut twice = two_holds();
    for line in &mut twice[5..] {
        *line = line.replace("t-2", "t-1");
    }
    let said = kinds(&without(&twice, &[6], true));
    assert_eq!(paths(&said).len(), 3);
}

/// **Where the file shows no loss, the hold's table refuses as before**: with no
/// break, with a break where the events' numbers have no hole, and where the loss
/// stands before the turn began or after the hold's own fault.
///
/// Perturbations: read on over every break, over every hole, over a number that
/// is not the next one and leaves no hole, over a hole after an
/// earlier break, over a hold of a turn that began after the loss, or over any
/// number of ends. Each fails here.
#[test]
fn a_hold_with_no_partner_refuses_where_nothing_was_lost_there() {
    let scratch = Scratch::new();
    let events = two_holds();
    let refused = |text: &str, why: &str| {
        let file = scratch.write("run.feed", text);
        let said = refusal(&verb(&["transcript", &file]));
        assert!(said.contains(why), "{why}: {said}");
    };
    let (no_held, inside) = ("with no held before it", "stands between the held");
    // Nothing says that a line was lost, though the numbers have a hole.
    refused(&without(&events, &[2], false), no_held);
    refused(&without(&events, &[3], false), inside);
    // The agent numbered the lines so, and the gap took no event of the run.
    let numbered = |mut events: Vec<String>, out: usize| {
        events.remove(out);
        for (at, event) in events.iter_mut().enumerate().skip(out) {
            *event = event.replace(
                &format!(r#""sequence":"{}""#, at + 1),
                &format!(r#""sequence":"{at}""#),
            );
        }
        events
    };
    for (out, why) in [(2, no_held), (3, inside)] {
        let events = numbered(two_holds(), out);
        let events: Vec<&str> = events.iter().map(String::as_str).collect();
        let gap = [Put::Body("gap", GAP)];
        refused(&wrapped(&events, Some(out - 1), &gap, true), why);
    }
    // The first turn's own `held` is not there, and no line of it was lost: the
    // loss came before it began, or after its end.
    let bad = numbered(two_holds(), 6);
    refused(&without(&bad, &[4], true), no_held);
    refused(&without(&bad, &[7], true), no_held);
    // A break that took nothing lends nothing to a hole further on.
    let mut puts = vec![Put::Body("run", RUN_LINE), Put::Event(&events[0])];
    puts.push(Put::Body("gap", GAP));
    puts.extend([1, 3, 4].map(|at| Put::Event(&events[at])));
    puts.push(Put::Body("end", r#"{"reason":"closed"}"#));
    refused(&file(&puts), no_held);
    // One `held` was lost, and two ends stand for it.
    let ends = run_with(&[
        ("load", None, "{}"),
        ("turn.started", Some("t-1"), "{}"),
        ("turn.path", Some("t-1"), HELD),
        ("turn.path", Some("t-1"), RELEASED),
        ("turn.path", Some("t-1"), RELEASED),
    ]);
    refused(&without(&ends, &[2], true), "a second end of the hold");
    // A number that is no number, one that stands already and one that goes back
    // are no hole, and neither is the next number after one of them.
    let end = |sequence: &str| {
        events[3].replace(r#""sequence":"3""#, &format!(r#""sequence":"{sequence}""#))
    };
    let fault = |sequence: &str| {
        format!(
            r#"{{"session":"s","run":"r","sequence":"{sequence}","kind":"fault","payload":{{}}}}"#
        )
    };
    for (before, sequence) in [
        (None, "bad"),
        (None, "1"),
        (None, "0"),
        (None, "18446744073709551616"),
        (Some("bad"), "3"),
        (Some("0"), "2"),
    ] {
        let (before, end) = (before.map(&fault), end(sequence));
        let mut puts = vec![Put::Body("run", RUN_LINE)];
        puts.extend(
            events[..2]
                .iter()
                .chain(&before)
                .map(|event| Put::Event(event)),
        );
        puts.extend([Put::Body("gap", GAP), Put::Event(&end)]);
        puts.push(Put::Body("end", r#"{"reason":"closed"}"#));
        refused(&file(&puts), no_held);
    }
    // A bare record has no line for a break, so it refuses over its hole.
    let bare: String = [0, 1, 3, 4].map(|at| events[at].clone() + "\n").concat();
    refused(&bare, no_held);
}
