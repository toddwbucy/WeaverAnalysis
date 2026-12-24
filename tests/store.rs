//! The watches of the verbs over run files from Weaver Web's store, per
//! `weaver-analysis-Spec` sections 1, 2 and 5 as of 2026-12-21: each verb
//! reads a run's file as it reads the bare record the file carries, the
//! header names each input's feed, a run is whole only from a clean file,
//! and a path that names no file refuses the reading.
//!
//! **Every run's file here is built, not caught.** Each wraps one run of a
//! fixture under `tests/fixtures/`, its lines in the fixture's order, in a
//! `run` line, the events and an `end` `closed`, numbered and chained over
//! the bytes written, the files of one session numbered on from each other
//! in feed order. A run's file caught from a real service is sub-act F's.

use std::process::{Command, Output, Stdio};

use serde_json::Value;
use sha2::{Digest, Sha256};

const SERVING: &str = include_str!("fixtures/serving-source.ndjson");
const TWO_LOADS: &str = include_str!("fixtures/two-loads.ndjson");
const CERTIFIED: &str = include_str!("fixtures/diagnostic-certified.ndjson");
const ADMIN_ACTS: &str = include_str!("fixtures/admin-acts.ndjson");
const TURN_KEYS_ALL: &str = include_str!("fixtures/turn-keys-all.ndjson");
const TURN_KEYS_NONE: &str = include_str!("fixtures/turn-keys-none.ndjson");
const TURN_KEYS_REQUEST: &str = include_str!("fixtures/turn-keys-request.ndjson");

/// One run that elects the field, for `field`: the field tests' record's
/// first run.
const FIELDED: &str = concat!(
    r#"{"session":"s","run":"r-1","sequence":"0","kind":"load","payload":{"residual_readout":false,"field":3,"surprisal":false}}"#,
    "\n",
    r#"{"session":"s","run":"r-1","turn":"t-1","sequence":"1","kind":"turn.started"}"#,
    "\n",
    r#"{"session":"s","run":"r-1","turn":"t-1","sequence":"2","kind":"model.field","payload":{"position":10,"ranked":[{"token":100,"probability":0.9},{"token":101,"probability":0.05}],"realized":0}}"#,
    "\n",
    r#"{"session":"s","run":"r-1","turn":"t-1","sequence":"3","kind":"model.measurement","payload":{"output_tokens":[100],"entropies":[0.5]}}"#,
    "\n",
    r#"{"session":"s","run":"r-1","turn":"t-1","sequence":"4","kind":"turn.closed","payload":{}}"#,
    "\n",
    r#"{"session":"s","run":"r-1","sequence":"5","kind":"unload"}"#,
    "\n",
);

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
            "weaver-store-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_string()
    }

    fn missing(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The feed's lines being written: the next number and the last line's hash.
struct Feed {
    next: u64,
    prev: String,
}

impl Feed {
    fn new() -> Self {
        // Line 1 is the feed's own `feed` line, in the feed's own file.
        let first = format!(
            r#"{{"n":1,"prev":"{}","feed":{{"agent":"a1","instance":"bc3268939b55f4ff"}}}}"#,
            "0".repeat(64)
        );
        Self {
            next: 2,
            prev: sha(first.as_bytes()),
        }
    }

    fn line(&mut self, name: &str, body: &str) -> String {
        let text = format!(
            r#"{{"n":{},"prev":"{}","{name}":{body}}}"#,
            self.next, self.prev
        );
        self.next += 1;
        self.prev = sha(text.as_bytes());
        text
    }

    /// One run's file: its `run` line, the events, and `end` `closed`.
    fn run_file(&mut self, events: &[&str]) -> Vec<String> {
        let mut lines = vec![self.line(
            "run",
            r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#,
        )];
        for event in events {
            lines.push(self.line("event", event));
        }
        lines.push(self.line("end", r#"{"reason":"closed"}"#));
        lines
    }
}

fn bytes(lines: &[String]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|line| [line.as_bytes(), b"\n"].concat())
        .collect()
}

/// A record's events split by run, in the order each run first landed. Each
/// fixture's runs are contiguous, which this holds.
fn runs_of(record: &str) -> Vec<Vec<&str>> {
    let mut runs: Vec<(String, Vec<&str>)> = Vec::new();
    for line in record.lines().filter(|line| !line.is_empty()) {
        let run = serde_json::from_str::<Value>(line).unwrap()["run"]
            .as_str()
            .unwrap()
            .to_owned();
        match runs.last_mut() {
            Some((last, lines)) if *last == run => lines.push(line),
            _ => {
                assert!(
                    runs.iter().all(|(seen, _)| *seen != run),
                    "runs are contiguous"
                );
                runs.push((run, vec![line]));
            }
        }
    }
    runs.into_iter().map(|(_, lines)| lines).collect()
}

/// Each run of a record written as its own run's file, in feed order.
fn run_files(scratch: &Scratch, name: &str, record: &str) -> Vec<String> {
    let mut feed = Feed::new();
    runs_of(record)
        .iter()
        .enumerate()
        .map(|(at, events)| {
            scratch.write(&format!("{name}-{at}.feed"), &bytes(&feed.run_file(events)))
        })
        .collect()
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// A reading's output with what names its inputs set aside: the header's
/// `records` and `feeds`, and the closing line. What is left is the reading.
fn reading(out: &[u8]) -> (Option<Value>, Vec<String>) {
    let text = String::from_utf8(out.to_vec()).unwrap();
    let mut lines: Vec<String> = text
        .lines()
        .filter(|line| {
            serde_json::from_str::<Value>(line).ok().and_then(|value| {
                value
                    .as_object()
                    .map(|o| o.len() == 1 && o.contains_key("feeds"))
            }) != Some(true)
        })
        .map(str::to_owned)
        .collect();
    let first = (!lines.is_empty()).then(|| lines.remove(0)).map(|line| {
        // A declaration is TOML: a first line that is not JSON is kept as text.
        let mut value: Value = serde_json::from_str(&line).unwrap_or(Value::String(line));
        if let Some(header) = value.get_mut("header").and_then(Value::as_object_mut) {
            header.remove("records");
            header.remove("feeds");
        }
        value
    });
    (first, lines)
}

/// The report, standard error's first line, with its `feeds` set aside.
fn report(err: &[u8]) -> Value {
    let first = err.split(|byte| *byte == b'\n').next().unwrap();
    let mut value: Value = serde_json::from_slice(first).unwrap();
    value.as_object_mut().unwrap().remove("feeds");
    value
}

fn header(out: &Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let first: Value = serde_json::from_str(text.lines().next().expect("a first line")).unwrap();
    first["header"].clone()
}

/// The two invocations, over the bare record and over its run files, answer
/// alike: the same status, the same reading, the same report.
fn alike(bare: &[&str], wrapped: &[&str]) -> (Output, Output) {
    let (a, b) = (verb(bare), verb(wrapped));
    assert_eq!(
        a.status.code(),
        b.status.code(),
        "{bare:?}: {}",
        String::from_utf8_lossy(&b.stderr)
    );
    assert_eq!(
        reading(&a.stdout),
        reading(&b.stdout),
        "{bare:?} against {wrapped:?}"
    );
    // What the crate does not know is the same on both roads.
    let dropped = |err: &[u8]| {
        let text = String::from_utf8_lossy(err).into_owned();
        text.lines()
            .find(|line| line.starts_with(r#"{"dropped":"#))
            .map(str::to_owned)
    };
    assert_eq!(
        dropped(&a.stderr),
        dropped(&b.stderr),
        "{bare:?} against {wrapped:?}"
    );
    // A refusal over the bare record is the same refusal over its run files.
    if !a.status.success() {
        assert_eq!(a.stderr, b.stderr, "{bare:?} against {wrapped:?}");
    }
    (a, b)
}

#[test]
fn each_fixture_wrapped_in_run_files_reads_as_its_bare_record() {
    let scratch = Scratch::new();
    for (name, record) in [
        ("serving", SERVING),
        ("two-loads", TWO_LOADS),
        ("certified", CERTIFIED),
        ("admin-acts", ADMIN_ACTS),
        ("turn-keys-all", TURN_KEYS_ALL),
        ("turn-keys-none", TURN_KEYS_NONE),
        ("turn-keys-request", TURN_KEYS_REQUEST),
        ("fielded", FIELDED),
    ] {
        let bare = scratch.write(&format!("{name}.ndjson"), record.as_bytes());
        let files = run_files(&scratch, name, record);
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        let with = |verb: &str, paths: &[&str], tail: &[&str]| -> Vec<String> {
            [verb]
                .iter()
                .chain(paths)
                .chain(tail)
                .map(|s| s.to_string())
                .collect()
        };
        let call = |verb: &str, tail: &[&str]| {
            let bare_args = with(verb, &[bare.as_str()], tail);
            let wrapped_args = with(verb, &files, tail);
            let bare_args: Vec<&str> = bare_args.iter().map(String::as_str).collect();
            let wrapped_args: Vec<&str> = wrapped_args.iter().map(String::as_str).collect();
            alike(&bare_args, &wrapped_args)
        };

        // The verbs that read one or more files as one record.
        let (out, _) = call("runs", &[]);
        assert!(out.status.success(), "{name}: runs lists the record");
        let entries: Vec<Value> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        for entry in &entries {
            if entry["whole"] == true {
                assert!(
                    entry["digest"].is_string(),
                    "{name}: a whole run keeps its digest"
                );
            }
        }
        if name != "certified" && name != "fielded" {
            call("acts", &[]);
        }
        if runs_of(record).len() == 1 {
            call("transcript", &[]);
        }
        let mut wrapped_preload = vec!["preload"];
        wrapped_preload.extend(&files);
        wrapped_preload.push("-");
        if name == "serving" || name == "two-loads" {
            let (a, b) = alike(&["preload", &bare, "-"], &wrapped_preload);
            assert_eq!(
                a.stdout, b.stdout,
                "{name}: the preload's stream is the same bytes"
            );
            assert_eq!(report(&a.stderr), report(&b.stderr), "{name}");
        }

        // The verbs that read one run's file.
        if files.len() == 1 {
            let file = files[0];
            match name {
                "certified" => {
                    alike(&["read", &bare], &["read", file]);
                    let (_, b) = alike(&["signals", &bare], &["signals", file]);
                    let last = String::from_utf8_lossy(&b.stdout)
                        .lines()
                        .last()
                        .unwrap()
                        .to_owned();
                    assert!(last.starts_with(r#"{"feeds":[{"form":"feed""#), "{last}");
                }
                "fielded" => {
                    alike(
                        &["field", &bare, "--position", "t-1:10"],
                        &["field", file, "--position", "t-1:10"],
                    );
                }
                _ => {
                    alike(&["signals", &bare], &["signals", file]);
                }
            }
            if name == "serving" {
                let (a, b) = alike(
                    &["derive", &bare, "--as", "s", "--devices", "0"],
                    &["derive", file, "--as", "s", "--devices", "0"],
                );
                assert_eq!(a.stdout, b.stdout, "the declaration is the same bytes");
            }
        }
        if name == "two-loads" {
            let (_, _) = alike(
                &["compare-runs", &bare],
                &["compare-runs", files[0], files[1]],
            );
        }
    }

    // `compare` reads two captures: the column fixture behind a `load` that
    // names its loop and its member, as `tests/header.rs` builds it, the
    // `load` in the columns' run so the capture is one run's file.
    let capture = concat!(
        r#"{"session":"s-karl-1","run":"2026-09-01T14:06:58.645Z-karl-11d2735470f06979","sequence":"0","kind":"load","payload":{"composer":{"binary":"worker"},"state_member":true}}"#,
        "\n",
        include_str!("fixtures/columns-a.ndjson")
    );
    let bare = scratch.write("capture.ndjson", capture.as_bytes());
    let file = run_files(&scratch, "capture", capture).remove(0);
    alike(&["compare", &bare, &bare], &["compare", &file, &file]);
}

/// A run's file with one line replaced by a `gap`, chained as written.
fn with_gap(record: &str) -> Vec<String> {
    let events: Vec<&str> = record.lines().filter(|l| !l.is_empty()).collect();
    let mut feed = Feed::new();
    let mut lines = vec![feed.line(
        "run",
        r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#,
    )];
    for (at, event) in events.iter().enumerate() {
        if at == 3 {
            lines.push(feed.line("gap", r#"{"lines":1,"bytes":400}"#));
        } else {
            lines.push(feed.line("event", event));
        }
    }
    lines.push(feed.line("end", r#"{"reason":"closed"}"#));
    lines
}

#[test]
fn a_break_takes_the_digest_of_its_own_file_s_run_alone() {
    let scratch = Scratch::new();
    let runs = runs_of(TWO_LOADS);
    let mut feed = Feed::new();
    let first = scratch.write("first.feed", &bytes(&feed.run_file(&runs[0])));
    let second = scratch.write("second.feed", &bytes(&with_gap(&runs[1].join("\n"))));
    let bare = scratch.write("bare.ndjson", TWO_LOADS.as_bytes());
    let entries = |out: Output| -> Vec<Value> {
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    let read = entries(verb(&["runs", &first, &second]));
    let whole = entries(verb(&["runs", &bare]));
    assert_eq!(read[0]["whole"], true);
    assert_eq!(
        read[0]["digest"], whole[0]["digest"],
        "the clean file's run keeps its digest"
    );
    assert_eq!(
        read[1]["whole"], false,
        "the run read across a gap is not whole"
    );
    assert!(read[1].get("digest").is_none());
}

#[test]
fn a_run_s_file_without_its_end_is_not_whole() {
    let scratch = Scratch::new();
    let mut lines = Feed::new().run_file(&runs_of(SERVING)[0]);
    lines.pop();
    let file = scratch.write("open.feed", &bytes(&lines));
    let bare = scratch.write("bare.ndjson", SERVING.as_bytes());
    let out = verb(&["runs", &file]);
    let entry: Value =
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).lines().next().unwrap()).unwrap();
    assert_eq!(entry["whole"], false);
    assert!(entry.get("digest").is_none());
    let summary = |path: &str| -> Value {
        let out = verb(&["signals", path]);
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).lines().next().unwrap()).unwrap()
    };
    assert!(summary(&bare)["generations"][0]["digest"].is_string());
    assert!(
        summary(&file)["generations"][0].get("digest").is_none(),
        "no digest from a copy without its end"
    );
}

#[test]
fn the_header_names_each_input_s_form_and_feed() {
    let scratch = Scratch::new();
    let runs = runs_of(TWO_LOADS);
    let mut feed = Feed::new();
    let lines = feed.run_file(&runs[0]);
    let file = scratch.write("first.feed", &bytes(&lines));
    let bare = scratch.write("second.ndjson", (runs[1].join("\n") + "\n").as_bytes());
    let out = verb(&["runs", &file, &bare]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let feeds = header(&out)["feeds"].clone();
    let end = lines.last().unwrap();
    assert_eq!(
        feeds,
        serde_json::json!([
            {
                "form": "feed",
                "first": 2,
                "last": lines.len() + 1,
                "first_prev": serde_json::from_str::<Value>(&lines[0]).unwrap()["prev"],
                "last_hash": sha(end.as_bytes()),
                "end_hash": sha(end.as_bytes()),
                "end_reason": "closed",
                "started": "2026-12-20T12:13:36Z",
                "on_full": "mark_gap",
                "buffer": 33554432,
                "unknown": 0,
                "breaks": [],
            },
            {"form": "record"},
        ])
    );
}

#[test]
fn every_break_kind_is_named_in_the_header() {
    let scratch = Scratch::new();
    let events = runs_of(SERVING)[0].clone();
    let run_line = r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#;
    let mut feed = Feed::new();
    // Within a run: each break that leaves the run read on.
    let mut many = vec![feed.line("run", run_line)];
    many.push(feed.line("event", events[0]));
    many.push("not a feed line".into());
    many.push(feed.line("gap", r#"{"lines":1,"bytes":4}"#));
    many.push(feed.line(
        "malformed",
        &format!(r#"{{"bytes":9,"sha256":"{}"}}"#, "c".repeat(64)),
    ));
    many.push(feed.line("feed", r#"{"agent":"a1","instance":"bc3268939b55f4ff"}"#));
    many.push(feed.line("event", r#"{"x":1}"#));
    let held = many.last().unwrap().clone();
    many.push(held);
    feed.next += 2;
    let late = feed.line("event", events[1]);
    many.push(feed.line("event", events[2]));
    many.push(late);
    // A `prev` that does not follow the last line in order.
    let mut chained = Feed {
        next: feed.next,
        prev: "f".repeat(64),
    };
    many.push(chained.line("event", events[3]));
    many.push(chained.line("end", r#"{"reason":"closed"}"#));
    // A suffix, a second run and lines past the end, and a partial line.
    let mut suffix_feed = Feed::new();
    suffix_feed.next = 40;
    let suffix = vec![suffix_feed.line("event", events[0])];
    let mut second = Feed::new();
    let mut two_runs = second.run_file(&events[..2]);
    two_runs.insert(2, second.line("run", run_line));
    let mut past_end = Feed::new().run_file(&events[..2]);
    past_end.push("past the end".into());
    // A copy cut inside its last line, before the run's `end`.
    let mut open = Feed::new().run_file(&events[..2]);
    open.pop();
    let mut partial = bytes(&open);
    partial.extend_from_slice(b"{\"n\":9");
    // One file whose events name two runs.
    let loads = runs_of(TWO_LOADS);
    let both: Vec<&str> = loads[0].iter().chain(&loads[1]).copied().collect();
    let two_named = Feed::new().run_file(&both);
    let paths = [
        scratch.write("two-named.feed", &bytes(&two_named)),
        scratch.write("many.feed", &bytes(&many)),
        scratch.write("suffix.feed", &bytes(&suffix)),
        scratch.write("two-runs.feed", &bytes(&two_runs)),
        scratch.write("past-end.feed", &bytes(&past_end)),
        scratch.write("partial.feed", &partial),
    ];
    let mut kinds = std::collections::BTreeSet::new();
    for path in &paths {
        let out = verb(&["runs", path]);
        assert!(
            out.status.success(),
            "{path}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        for entry in header(&out)["feeds"].as_array().unwrap() {
            for said in entry["breaks"].as_array().unwrap() {
                assert!(
                    said["sentence"].is_string() && said["position"].is_u64(),
                    "{said}"
                );
                kinds.insert(said["kind"].as_str().unwrap().to_owned());
            }
        }
        let entry: Value =
            serde_json::from_str(String::from_utf8_lossy(&out.stdout).lines().next().unwrap())
                .unwrap();
        assert!(
            entry.get("digest").is_none(),
            "{path}: no run is whole across a break"
        );
    }
    let all = [
        "not_feed",
        "skip",
        "repeat",
        "order",
        "chain",
        "feed_line",
        "gap",
        "malformed",
        "partial",
        "suffix",
        "run_line",
        "unparsed",
        "after_end",
        "second_run",
    ];
    assert_eq!(kinds, all.iter().map(|k| k.to_string()).collect());
}

#[test]
fn the_closing_line_carries_the_feeds_a_header_cannot() {
    let scratch = Scratch::new();
    let file = run_files(&scratch, "fielded", FIELDED).remove(0);
    let out = verb(&["field", &file, "--position", "t-1:10"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        header(&out).get("feeds").is_none(),
        "the header is written before the input's end"
    );
    let closing: Value = serde_json::from_str(lines.last().unwrap()).unwrap();
    assert_eq!(
        closing.as_object().unwrap().len(),
        1,
        "the closing line's one member is feeds"
    );
    assert_eq!(closing["feeds"][0]["form"], "feed");
    assert_eq!(closing["feeds"][0]["end_reason"], "closed");

    // A diagnostic series stops at the bracket's close: its entry says where.
    let file = run_files(&scratch, "certified", CERTIFIED).remove(0);
    let out = verb(&["signals", &file]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let closing: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    let entry = &closing["feeds"][0];
    assert!(entry["drained"].is_u64(), "{entry}");
    assert_eq!(entry["drained"], entry["last"]);
}

#[test]
fn a_path_naming_no_file_refuses_the_reading_by_name() {
    let scratch = Scratch::new();
    let file = run_files(&scratch, "serving", SERVING).remove(0);
    let gone = scratch.missing("dropped.feed");
    for arguments in [
        vec!["runs", &file, &gone],
        vec!["acts", &gone, &file],
        vec!["transcript", &file, &gone],
        vec!["preload", &file, &gone, "-"],
        vec!["signals", &gone],
        vec!["field", &gone, "--position", "t-1:10"],
        vec!["read", &gone],
        vec!["derive", &gone, "--as", "s", "--devices", "0"],
        vec!["compare", &file, &gone],
        vec!["compare-runs", &file, &gone],
    ] {
        let out = verb(&arguments);
        assert_eq!(out.status.code(), Some(1), "{arguments:?}");
        assert!(out.stdout.is_empty(), "{arguments:?}: nothing is written");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(
            error.contains(&format!("the input {gone} does not open")),
            "{arguments:?}: {error}"
        );
    }
}

#[test]
fn standard_input_stands_only_as_the_sole_input() {
    let scratch = Scratch::new();
    let file = run_files(&scratch, "serving", SERVING).remove(0);
    let out = verb(&["runs", "-", &file]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("standard input stands only as the sole input")
    );
}

#[test]
fn a_run_s_file_of_a_record_without_session_reads_as_its_bare_record() {
    let scratch = Scratch::new();
    let older: String = SERVING
        .lines()
        .map(|line| {
            let mut value: Value = serde_json::from_str(line).unwrap();
            value.as_object_mut().unwrap().remove("session");
            value.to_string() + "\n"
        })
        .collect();
    let bare = scratch.write("older.ndjson", older.as_bytes());
    let file = run_files(&scratch, "older", &older).remove(0);
    let (out, wrapped) = alike(&["runs", &bare], &["runs", &file]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let feeds = &header(&wrapped)["feeds"][0];
    assert_eq!(
        feeds["breaks"],
        serde_json::json!([]),
        "no event is unparsed"
    );
    alike(&["signals", &bare], &["signals", &file]);
}

#[test]
fn compare_runs_opens_every_input_first() {
    let scratch = Scratch::new();
    let file = run_files(&scratch, "serving", SERVING).remove(0);
    let out = verb(&["compare-runs", "-", &file]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("standard input stands only as the sole input"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A FIFO input is opened once: its open pairs the reader with the writer,
/// and a second open would wait for a writer that already left.
#[test]
fn a_fifo_input_is_opened_once() {
    let scratch = Scratch::new();
    let mut record = runs_of(SERVING)[0].join("\n");
    record.push('\n');
    let fielded = FIELDED.to_owned();
    for (arguments, text) in [
        (vec!["signals"], record),
        (vec!["field", "--position", "t-1:10"], fielded),
    ] {
        let fifo = scratch.missing(&format!("{}.fifo", arguments[0]));
        let made = Command::new("mkfifo").arg(&fifo).status().unwrap();
        assert!(made.success());
        let mut command = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
        command.arg(arguments[0]).arg(&fifo).args(&arguments[1..]);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let written = std::thread::spawn({
            let fifo = fifo.clone();
            move || {
                use std::io::Write;
                let mut writer = std::fs::OpenOptions::new().write(true).open(&fifo).unwrap();
                let _ = writer.write_all(text.as_bytes());
            }
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break Some(status);
            }
            if std::time::Instant::now() > deadline {
                let _ = child.kill();
                break None;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let out = child.wait_with_output().unwrap();
        assert!(
            status.is_some_and(|status| status.success()),
            "{arguments:?} over a FIFO: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        // Joined only once the child is known to have read: a child that
        // never opens the FIFO leaves the writer's open blocked, and the
        // assertion above must still name what the child said.
        let _ = written.join();
    }
}

/// **Each input's lines are its own** (`weaver-analysis-Spec` section 1): a
/// bare record whose last line has no newline ends there, and the next
/// input's first line is not joined to it.
#[test]
fn an_input_s_last_line_never_joins_the_next_input_s_first() {
    let scratch = Scratch::new();
    let runs = runs_of(TWO_LOADS);
    assert_eq!(runs.len(), 2);
    let whole = scratch.write("two-loads.ndjson", TWO_LOADS.as_bytes());
    let first = scratch.write("first.ndjson", runs[0].join("\n").as_bytes());
    let mut second = runs[1].join("\n");
    second.push('\n');
    let second = scratch.write("second.ndjson", second.as_bytes());
    let (a, b) = (
        verb(&["preload", &whole, "-"]),
        verb(&["preload", &first, &second, "-"]),
    );
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    assert_eq!(a.stdout, b.stdout, "the preload's stream is the same bytes");
    assert_eq!(report(&a.stderr), report(&b.stderr));
}

#[test]
fn a_run_s_file_whose_events_name_two_runs_vouches_for_neither() {
    let scratch = Scratch::new();
    let loads = runs_of(TWO_LOADS);
    let both: Vec<&str> = loads[0].iter().chain(&loads[1]).copied().collect();
    let file = scratch.write("both.feed", &bytes(&Feed::new().run_file(&both)));
    let out = verb(&["runs", &file]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let entries: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(entries.len(), 2, "both runs are listed");
    for entry in &entries {
        assert_eq!(entry["whole"], false, "{entry}");
        assert!(entry.get("digest").is_none(), "{entry}");
    }
    let said = &header(&out)["feeds"][0]["breaks"];
    assert_eq!(said.as_array().unwrap().len(), 1, "{said}");
    assert_eq!(said[0]["kind"], "second_run");
}

#[test]
fn a_bare_record_holding_a_feed_line_is_refused_by_name() {
    let scratch = Scratch::new();
    let feed = Feed::new().run_file(&runs_of(SERVING)[0]);
    let stray = runs_of(SERVING)[0][0];
    let text = format!("{stray}\n{}", String::from_utf8(bytes(&feed)).unwrap());
    let file = scratch.write("stray.feed", text.as_bytes());
    let named = format!(
        "the input {file} is neither form: it opens as a bare record, and its line at position 2 is a feed line"
    );
    for arguments in [
        vec!["runs", &file],
        vec!["derive", &file, "--as", "s", "--devices", "0"],
        vec!["preload", &file, "-"],
    ] {
        let out = verb(&arguments);
        assert_eq!(out.status.code(), Some(1), "{arguments:?}");
        assert!(out.stdout.is_empty(), "{arguments:?}");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains(&named), "{arguments:?}: {error}");
    }
}

#[test]
fn field_closes_what_it_wrote_before_a_refusal() {
    let scratch = Scratch::new();
    let feed = Feed::new().run_file(&runs_of(SERVING)[0]);
    let text = format!("{FIELDED}{}\n", feed[0]);
    let file = scratch.write("fielded-then-feed.ndjson", text.as_bytes());
    let out = verb(&["field", &file, "--position", "t-1:10"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let written = String::from_utf8_lossy(&out.stdout).into_owned();
    let lines: Vec<&str> = written.lines().collect();
    assert_eq!(lines.len(), 2, "{written}");
    assert!(
        lines[0].contains("\"header\""),
        "the answer leads with the header"
    );
    assert_eq!(lines[1], r#"{"feeds":[{"form":"record"}]}"#);
}
