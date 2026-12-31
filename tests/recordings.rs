//! The real service output, per `weaver-analysis-Spec` section 6 as of
//! 2026-12-21: two recordings of WeaverAgent's trace contract test, made live
//! on 2026-12-20 with a stub model, decoded to run files and read.
//!
//! **The source.** Each recording is WeaverAgent's
//! `tools/trace-catcher/fixtures/<row>-<name>.ndjson` at its main's commit
//! `3c1fa48da040ec178f5573f08eb7d5bc2bb1fe22`, copied byte for byte and held
//! here by its sha256: B05, `mark_gap_drops_counts`, a gap under `mark_gap`,
//! and M06, `large_event_carried_whole`, a large event carried whole.
//!
//! **A recording is a socket recording, not a store file**, so four things in
//! it are said rather than read past:
//! - **The feed lines:** each line is one read or write on a connection. The
//!   trace connection is the one whose received lines are feed lines, and its
//!   received segments, decoded in order after the opening's answer, are the
//!   lines a catcher received.
//! - **Recorded patterns:** a large line is recorded as runs of the stub
//!   SPU's pattern, `{"pattern":<length>,"phase":<0 to 15>}`, byte `i` being
//!   `0123456789abcdef`'s byte `(phase + i) % 16`, as the recording's writer
//!   (`tools/trace-catcher/fixture.py` at the same commit) defines it. Each
//!   received line is rebuilt so and checked against its recorded `len` and
//!   `sha256` before any line is read; a line that does not rebuild to its
//!   digest is not used.
//! - **Stood-in ids:** the recording stands in the machine's uids, pids and
//!   gids, so a line that carried one does not hash to the next line's
//!   `prev`. Those are expected `chain` breaks, each named below by its line,
//!   and no other line breaks but B05's gaps.
//! - **The whole feed:** a recording is the feed from its line 1, the `feed`
//!   line. It is split at the `run` line as the catcher does: one file for
//!   the run, and the feed's own line apart, which is no run's file.
//!
//! **No `end`:** neither recording reaches the run's `end`, so its absence
//! is read here, and `end_hash` and `end_reason` are witnessed by built
//! fixtures alone.

use std::process::{Command, Output, Stdio};

use serde_json::Value;
use sha2::{Digest, Sha256};

const B05: &[u8] = include_bytes!("fixtures/recording-B05-mark_gap_drops_counts.ndjson");
const M06: &[u8] = include_bytes!("fixtures/recording-M06-large_event_carried_whole.ndjson");

const PATTERN: &[u8] = b"0123456789abcdef";

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Standard base64, as the recording writes each segment.
fn base64(text: &str) -> Vec<u8> {
    let value = |byte: u8| -> u32 {
        match byte {
            b'A'..=b'Z' => (byte - b'A') as u32,
            b'a'..=b'z' => (byte - b'a' + 26) as u32,
            b'0'..=b'9' => (byte - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => panic!("not base64: {byte}"),
        }
    };
    let text = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for chunk in text.chunks(4) {
        let mut word = 0u32;
        for (at, byte) in chunk.iter().enumerate() {
            word |= value(*byte) << (18 - 6 * at);
        }
        let bytes = word.to_be_bytes();
        out.extend_from_slice(&bytes[1..chunk.len()]);
    }
    out
}

/// A run of the stub SPU's pattern.
fn pattern(length: usize, phase: usize) -> Vec<u8> {
    PATTERN.repeat((phase + length) / PATTERN.len() + 1)[phase..phase + length].to_vec()
}

/// A received line as rebuilt, beside the recording's event for it.
type Received<'a> = (Vec<u8>, &'a Value);

/// The trace connection's feed lines, each rebuilt and checked against the
/// digest the recording holds for it, each with its newline.
fn feed_lines(recording: &[u8]) -> Vec<Vec<u8>> {
    let events: Vec<Value> = recording
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .skip(1)
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect();
    let rebuilt = |event: &Value| -> Vec<u8> {
        let mut line = Vec::new();
        for segment in event["segments"].as_array().unwrap() {
            match (segment.get("b64"), segment.get("pattern")) {
                (Some(text), None) => line.extend(base64(text.as_str().unwrap())),
                (None, Some(length)) => line.extend(pattern(
                    length.as_u64().unwrap() as usize,
                    segment["phase"].as_u64().unwrap() as usize,
                )),
                _ => panic!("a segment of neither shape: {segment}"),
            }
        }
        line
    };
    // Each connection's received lines, rebuilt once, in the order received.
    let mut connections: Vec<(&Value, Vec<Received>)> = Vec::new();
    for event in events.iter().filter(|event| event["dir"] == "recv") {
        let line = (rebuilt(event), event);
        match connections
            .iter_mut()
            .find(|(conn, _)| **conn == event["conn"])
        {
            Some((_, lines)) => lines.push(line),
            None => connections.push((&event["conn"], vec![line])),
        }
    }
    let mut traces = connections
        .into_iter()
        .filter(|(_, lines)| lines.iter().any(|(line, _)| line.starts_with(b"{\"n\":")));
    let (_, lines) = traces.next().expect("a trace connection");
    assert!(traces.next().is_none(), "one trace connection");
    let opening = lines
        .iter()
        .position(|(line, _)| line.starts_with(b"{\"n\":"))
        .unwrap();
    assert_eq!(opening, 1, "the opening's one answer, then the feed");
    assert!(lines[0].0.starts_with(b"{\"open\":"));
    lines[opening..]
        .iter()
        .map(|(line, event)| {
            assert_eq!(line.len() as u64, event["len"].as_u64().unwrap(), "{event}");
            assert_eq!(
                sha(line),
                event["sha256"].as_str().unwrap(),
                "a line that does not rebuild to its digest is not used"
            );
            assert!(
                line.ends_with(b"\n"),
                "each received line is one whole line"
            );
            line.clone()
        })
        .collect()
}

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-recordings-{}-{}",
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
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The feed split at its `run` line: the feed's own line, and the run's file.
fn split(scratch: &Scratch, name: &str, recording: &[u8]) -> (String, String, Vec<Vec<u8>>) {
    let lines = feed_lines(recording);
    assert!(
        lines[0].windows(8).any(|w| w == b"\"feed\":{"),
        "line 1 is the feed line"
    );
    assert!(
        lines[1].windows(7).any(|w| w == b"\"run\":{"),
        "line 2 is the run line"
    );
    let own = scratch.write(&format!("{name}-feed.feed"), &lines[0]);
    let run = scratch.write(&format!("{name}-run.feed"), &lines[1..].concat());
    (own, run, lines)
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn header(out: &Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let first: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    first["header"].clone()
}

/// The three lines whose `prev` the stood-in ids break: those after the
/// `load` and after each `admin.act`, which carried a uid, a pid or a gid.
const STOOD_IN: [u64; 3] = [4, 5, 6];

fn chain(line: u64) -> Value {
    serde_json::json!({
        "position": line - 1, "line": line, "kind": "chain",
        "sentence": format!("line {line} does not follow line {}: the chain breaks here", line - 1),
    })
}

#[test]
fn the_recordings_are_weaver_agent_s_byte_for_byte() {
    assert_eq!(
        sha(B05),
        "ce74f453e17e7ecf2c99599464e093d89c34cd3b5ab74c1d7e4d36f8838a13f9"
    );
    assert_eq!(
        sha(M06),
        "3c208f78267d19245cb20e0d2c6b639bf5aa549a771040856f05112e6bf17693"
    );
    for (recording, row, name) in [
        (B05, "B05", "mark_gap_drops_counts"),
        (M06, "M06", "large_event_carried_whole"),
    ] {
        let first = recording.split(|byte| *byte == b'\n').next().unwrap();
        let head: Value = serde_json::from_slice(first).unwrap();
        assert_eq!(head["row"], row);
        assert_eq!(head["name"], name);
    }
}

#[test]
fn b05_reads_its_gaps_under_mark_gap_and_its_stood_in_breaks_alone() {
    let scratch = Scratch::new();
    let (own, run, lines) = split(&scratch, "b05", B05);
    assert_eq!(lines.len(), 134);
    let out = verb(&["runs", &run]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let feeds = &header(&out)["feeds"][0];
    assert_eq!(feeds["first"], 2);
    assert_eq!(feeds["last"], 134);
    assert_eq!(feeds["on_full"], "mark_gap");
    assert_eq!(feeds["buffer"], 33554432);
    assert!(feeds.get("end_hash").is_none() && feeds.get("end_reason").is_none());
    let mut expected: Vec<Value> = STOOD_IN.iter().map(|line| chain(*line)).collect();
    for (line, bytes) in [
        (65, 4194872),
        (73, 4194872),
        (81, 4194874),
        (89, 4194874),
        (97, 4194874),
        (105, 4194875),
        (113, 4194875),
        (121, 4194875),
    ] {
        expected.push(serde_json::json!({
            "position": line - 1, "line": line, "kind": "gap",
            "sentence": format!(
                "the agent dropped 1 lines ({bytes} bytes) while its buffer was full"
            ),
        }));
    }
    assert_eq!(feeds["breaks"], Value::Array(expected));
    let entry: Value =
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).lines().next().unwrap()).unwrap();
    assert_eq!(entry["whole"], false);
    assert!(entry.get("digest").is_none());
    assert_eq!(entry["turns"], 16);
    let feed = verb(&["runs", &own]);
    assert_eq!(feed.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&feed.stderr).contains("a feed's own file holds no run"),
        "the feed's own line is no run's file"
    );
}

#[test]
fn m06_carries_its_large_event_whole_and_breaks_only_where_ids_stood_in() {
    let scratch = Scratch::new();
    let (_, run, lines) = split(&scratch, "m06", M06);
    assert_eq!(lines.len(), 14);
    // The padded request, line 9, carried whole: its body crosses as received.
    let large = &lines[8];
    assert_eq!(large.len(), 1053329 + 1);
    assert!(large.starts_with(b"{\"n\":9,"));
    let out = verb(&["runs", &run]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let feeds = &header(&out)["feeds"][0];
    assert_eq!(feeds["on_full"], "hold");
    assert_eq!(feeds["buffer"], 67108864);
    assert!(feeds.get("end_hash").is_none());
    let expected: Vec<Value> = STOOD_IN.iter().map(|line| chain(*line)).collect();
    assert_eq!(feeds["breaks"], Value::Array(expected));
}

/// **The readings are pinned**: each verb's standard output over each run's
/// file by its sha256, and its standard error as it reads, as this crate
/// reads them on 2026-12-21. A change to any reading
/// of real service output moves its pin, and the act that moves it says why.
/// The two `runs` pins are of 2026-12-24, when an entry took the three counts
/// that `turns` is made of.
/// The digests of what the crate does not know joined that day too,
/// standard output staying as it was. **Those eight digests moved once that
/// day**, when a load's `loops` became known (`weaver-analysis-Spec` section
/// 5, the laid-loop rule): each run's load lays one loop, and each line is
/// the line it was less `payload.loops` and the five paths beneath it.
#[test]
fn the_readings_of_each_run_s_file_are_pinned() {
    let scratch = Scratch::new();
    let (_, b05, _) = split(&scratch, "b05", B05);
    let (_, m06, _) = split(&scratch, "m06", M06);
    let mut said = Vec::new();
    for (name, run) in [("b05", &b05), ("m06", &m06)] {
        for arguments in [
            vec!["runs"],
            vec!["acts"],
            vec!["transcript"],
            vec!["signals"],
            vec!["read"],
            vec!["derive", "--as", "s", "--devices", "0"],
            vec!["preload", "-"],
        ] {
            let mut all = vec![arguments[0], run.as_str()];
            all.extend(&arguments[1..]);
            let out = verb(&all);
            // Standard output by its digest, with the emitter's commit set
            // aside; standard error, at most one
            // short line, as it reads, with the scratch path set aside, and
            // after it the line of what the crate does not know by its digest.
            let err = String::from_utf8_lossy(&out.stderr).replace(run.as_str(), "<run>");
            let (dropped, mut err): (Vec<&str>, Vec<&str>) = err
                .lines()
                .partition(|line| line.starts_with(r#"{"dropped":"#));
            assert!(err.len() <= 1 && dropped.len() <= 1, "{err:?}");
            let dropped = dropped.first().map(|line| sha(line.as_bytes()));
            let dropped = dropped.map(|sha| format!("dropped {sha}"));
            err.extend(dropped.as_deref());
            let err = err.join(" ");
            let line = format!(
                "{name} {} {:?} {} {}",
                arguments[0],
                out.status.code(),
                sha(plain(&out.stdout).as_bytes()),
                err.trim_end()
            );
            said.push(line.trim_end().to_owned());
        }
    }
    let pinned: Vec<String> = PINNED.trim().lines().map(str::to_owned).collect();
    assert_eq!(said, pinned, "{}", said.join("\n"));
}

/// A reading as a build that knows no commit writes it, so that the digests
/// below are the same at every commit.
fn plain(stdout: &[u8]) -> String {
    let own = format!(r#""emitter":"{}""#, weaver_analysis::header::emitter());
    let of = concat!(
        r#""emitter":"weaver-analysis/"#,
        env!("CARGO_PKG_VERSION"),
        "\""
    );
    String::from_utf8(stdout.to_vec())
        .unwrap()
        .replacen(&own, of, 1)
}

const PINNED: &str = r#"
b05 runs Some(0) 4d8795e6287f5a1a28e27cc8af07ae92563a78b2a9d2cdea856321c4015bdefb dropped 656bc038806f30a4dbdba11469ff6b41a398a7df28835b140040705534a9714f
b05 acts Some(0) 01a1b3b8c5283b55bf3f1494a945bd26bbc75dae5a563c61681110b84c290d9a dropped 656bc038806f30a4dbdba11469ff6b41a398a7df28835b140040705534a9714f
b05 transcript Some(0) 3007b0049324ca14fa9a6d95a4697eae2d73e7569674d01740b792b48faf8151 dropped 656bc038806f30a4dbdba11469ff6b41a398a7df28835b140040705534a9714f
b05 signals Some(0) 0ae6a49d004d73aa4c4c4f602f142fd508f3d027e5ee0995759118c911ee5f03 {"spike_bar_deviations":2.0,"spikes":[]} dropped 656bc038806f30a4dbdba11469ff6b41a398a7df28835b140040705534a9714f
b05 read Some(1) e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 {"analysis_refusal":"the input <run> holds a break, and read reads no run across one: its first is chain: line 4 does not follow line 3: the chain breaks here"}
b05 derive Some(1) e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 {"analysis_refusal":"the input <run> holds a break, and derive reads no run across one: its first is chain: line 4 does not follow line 3: the chain breaks here"}
b05 preload Some(1) e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 {"analysis_refusal":"the input <run> holds a break, and preload reads no run across one: its first is chain: line 4 does not follow line 3: the chain breaks here","reason":"other"}
m06 runs Some(0) 683a2157cca1c613828ed4300f0051ecc4c828ad033707a7bcb6476d2d64f8bd dropped 57e42a95a9d8afda40e6afe15c2360fe52008c450d943f2130136344a36070c2
m06 acts Some(0) d04be81a5b2027090628043f1611f1f61fc1ceda36acd730dcf491d67284bfc7 dropped 57e42a95a9d8afda40e6afe15c2360fe52008c450d943f2130136344a36070c2
m06 transcript Some(0) c0284d0c38325bb500ec8e6422094a5236f9ef8c2ec08780a5e166a8558b561c dropped 57e42a95a9d8afda40e6afe15c2360fe52008c450d943f2130136344a36070c2
m06 signals Some(0) 5455d0bfb270f9b41160516f7c2934ef5e3abff9512a34bec917e987f2101b3e {"spike_bar_deviations":2.0,"spikes":[]} dropped 57e42a95a9d8afda40e6afe15c2360fe52008c450d943f2130136344a36070c2
m06 read Some(1) e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 {"analysis_refusal":"the input <run> holds a break, and read reads no run across one: its first is chain: line 4 does not follow line 3: the chain breaks here"}
m06 derive Some(1) e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 {"analysis_refusal":"the input <run> holds a break, and derive reads no run across one: its first is chain: line 4 does not follow line 3: the chain breaks here"}
m06 preload Some(1) e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 {"analysis_refusal":"the input <run> holds a break, and preload reads no run across one: its first is chain: line 4 does not follow line 3: the chain breaks here","reason":"other"}
"#;
