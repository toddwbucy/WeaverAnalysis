//! The watches of `acts`, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-12: each `admin.act` a record carries, in landing order, its time
//! from its monotonic pair, an act that stands twice read once, one summary
//! per verb, and a refusal for an act line whose record is malformed.
//!
//! **The fixture is written by hand to the Spec**, since no real record holds
//! an `admin.act` yet: `tests/fixtures/admin-acts.ndjson` follows
//! `weaver-trace-Spec` section 3 and the floor's `AdminActRecord` as
//! WeaverAgent #771 merged them on 2026-12-12, each record turnless,
//! `subsystem` `admin` and `causal_parent` its `load`, directly after that
//! `load`. Its three runs:
//!
//! - run 1's load carries the loop's install and its own load;
//! - run 2's load carries run 1's unload, whose wall clock stepped back during
//!   the act, and a refused load, and run 2 never answers `Ready`;
//! - run 3's load carries those two again, as admin hands a record again when
//!   a load wrote it and did not answer `Ready`, and then its own load.
//!
//! The first test holds its sha256. A real record is pinned later, on the
//! Planner's word of 2026-12-12.

use std::process::{Command, Output};

const FIXTURE: &str = include_str!("fixtures/admin-acts.ndjson");
const FIXTURE_SHA256: &str = "c21c296fcab870adc3c55b274f5b09b4a04de46204f644cb5ed3da5e4844e0a7";
const R1: &str = "2026-12-12T01:00:00.000Z-a1-1111111111111111";
const R2: &str = "2026-12-12T02:00:00.000Z-a1-2222222222222222";
const R3: &str = "2026-12-12T03:00:00.000Z-a1-3333333333333333";

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-acts-{}-{}",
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

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .output()
        .unwrap()
}

/// The reading's lines, each parsed, for a record written to a scratch file.
fn acts_of(record: &str) -> Vec<serde_json::Value> {
    let scratch = Scratch::new();
    let path = scratch.write("record.ndjson", record);
    let output = verb(&["acts", &path]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The refusal a record draws.
fn refusal_of(record: &str) -> String {
    let scratch = Scratch::new();
    let path = scratch.write("record.ndjson", record);
    let output = verb(&["acts", &path]);
    assert!(!output.status.success(), "the record was read");
    assert!(output.stdout.is_empty());
    let refusal: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
    refusal["analysis_refusal"].as_str().unwrap().to_string()
}

fn of_line<'a>(lines: &'a [serde_json::Value], kind: &str) -> Vec<&'a serde_json::Value> {
    lines.iter().filter(|line| line["line"] == kind).collect()
}

/// The fixture with one line's text replaced, the line being the `admin.act`
/// at `run` and `sequence`.
fn with_line(run: &str, sequence: u64, from: &str, to: &str) -> String {
    with_line_in(FIXTURE, run, sequence, from, to)
}

/// As [`with_line`], over a record already changed.
fn with_line_in(record: &str, run: &str, sequence: u64, from: &str, to: &str) -> String {
    let at = format!(r#""run":"{run}","sequence":"{sequence}","kind":"admin.act""#);
    let mut changed = 0;
    let record: String = record
        .lines()
        .map(|line| {
            if line.contains(&at) {
                assert!(line.contains(from), "{from} in {line}");
                changed += 1;
                format!("{}\n", line.replacen(from, to, 1))
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    assert_eq!(changed, 1, "{run} {sequence}");
    record
}

/// The fixture is the one the watches below were written against.
#[test]
fn the_fixture_is_its_pin() {
    use sha2::{Digest, Sha256};
    assert_eq!(
        format!("{:x}", Sha256::digest(FIXTURE.as_bytes())),
        FIXTURE_SHA256
    );
}

/// **The acts come in landing order**, each with the run that carried it and
/// that line's sequence, its outcome, the run it stood or directed and its
/// save point, and its two wall readings as written. The header names every
/// run, each opening with `load`. Run 1's unload is carried by run 2, and its
/// own `run` names run 1.
///
/// Perturbation: order the acts by `started_wall_ms`, and the refused load,
/// started after the wall clock stepped back, comes before run 1's unload.
#[test]
fn the_acts_come_in_landing_order() {
    let lines = acts_of(FIXTURE);
    let header = &lines[0]["header"];
    assert_eq!(header["verb"], "acts");
    assert_eq!(header["runs"], serde_json::json!([R1, R2, R3]));
    assert!(
        header["facts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|fact| fact["opening"] == "load"),
        "{header}"
    );
    let acts = of_line(&lines, "act");
    let shown: Vec<(&str, &str, &str, &str)> = acts
        .iter()
        .map(|act| {
            (
                act["act"].as_str().unwrap(),
                act["verb"].as_str().unwrap(),
                act["carried_by"].as_str().unwrap(),
                act["sequence"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        vec![
            ("a111111111111111", "install-loop", R1, "1"),
            ("a122222222222222", "load", R1, "2"),
            ("a133333333333333", "unload", R2, "1"),
            ("a144444444444444", "load", R2, "2"),
            ("a155555555555555", "load", R3, "3"),
        ]
    );
    assert_eq!(acts[0]["answer"], "loop_installed");
    assert!(acts[0].get("run").is_none(), "{}", acts[0]);
    assert_eq!(acts[1]["run"], R1);
    assert_eq!(acts[2]["answer"], "left");
    assert_eq!(acts[2]["run"], R1);
    assert_eq!(acts[2]["save_point"], "sp-1");
    assert_eq!(acts[3]["refused"], "agent_running");
    assert!(acts[3].get("answer").is_none(), "{}", acts[3]);
    assert_eq!(acts[4]["run"], R3);
    assert_eq!(acts[2]["started_wall_ms"], 1_797_000_010_000_u64);
    assert_eq!(acts[2]["ended_wall_ms"], 1_797_000_009_000_u64);
}

/// **An act's time is its monotonic pair**, in whole milliseconds rounded
/// down: 420, 1840, 250, 12 and 1500. Run 1's unload ran 250 ms while its wall
/// clock stepped back a second, and the refused load's 12,999,999 ns read as
/// 12.
///
/// Perturbation: take the wall pair's difference, saturating, and the unload
/// reads 0; round to the nearest millisecond, and the refused load reads 13.
#[test]
fn an_acts_time_is_its_monotonic_pair() {
    let lines = acts_of(FIXTURE);
    let elapsed: Vec<u64> = of_line(&lines, "act")
        .iter()
        .map(|act| act["elapsed_ms"].as_u64().unwrap())
        .collect();
    assert_eq!(elapsed, vec![420, 1840, 250, 12, 1500]);
}

/// **An act that stands twice is one act**: run 1's unload and the refused
/// load each stand in run 2 and again in run 3, and each is reported once, at
/// run 2, with `stood` 2. The total counts five acts and seven standings.
///
/// Perturbation: drop the reading's memory of the acts it has seen, and
/// seven act lines are written.
#[test]
fn an_act_that_stands_twice_is_one_act() {
    let lines = acts_of(FIXTURE);
    let stood: Vec<u64> = of_line(&lines, "act")
        .iter()
        .map(|act| act["stood"].as_u64().unwrap())
        .collect();
    assert_eq!(stood, vec![1, 1, 2, 2, 1]);
    let total = lines.last().unwrap();
    assert_eq!(total["line"], "total");
    assert_eq!(total["acts"], 5);
    assert_eq!(total["standings"], 7);
}

/// **One summary per verb, each act counted once**, in the verbs' sorted
/// order, after the acts and before the total: three loads, two answered and
/// one refused, 12 to 1840 ms and 3352 in all; one install of 420; one unload
/// of 250. This is the timing across runs: the loads were carried by three
/// different runs.
///
/// Perturbation: count each standing as an act, and the loads count four and
/// the unloads two.
#[test]
fn one_summary_per_verb_counts_each_act_once() {
    let lines = acts_of(FIXTURE);
    let kinds: Vec<&str> = lines
        .iter()
        .map(|line| line["line"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        vec![
            "act", "act", "act", "act", "act", "verb", "verb", "verb", "total"
        ]
    );
    let summaries: Vec<serde_json::Value> = of_line(&lines, "verb").into_iter().cloned().collect();
    assert_eq!(
        summaries,
        vec![
            serde_json::json!({"line":"verb","verb":"install-loop","acts":1,"answered":1,"refused":0,"elapsed_ms":{"min":420,"max":420,"total":420}}),
            serde_json::json!({"line":"verb","verb":"load","acts":3,"answered":2,"refused":1,"elapsed_ms":{"min":12,"max":1840,"total":3352}}),
            serde_json::json!({"line":"verb","verb":"unload","acts":1,"answered":1,"refused":0,"elapsed_ms":{"min":250,"max":250,"total":250}}),
        ]
    );
}

/// **Two standings of one act that disagree are refused**, naming both: a
/// record handed again is the same record.
///
/// Perturbation: keep the first standing and pass the second, and the
/// record is read.
#[test]
fn two_standings_of_one_act_that_disagree_refuse() {
    let record = with_line(
        R3,
        1,
        r#""ended_monotonic_ns":"9250000000""#,
        r#""ended_monotonic_ns":"9260000000""#,
    );
    let refusal = refusal_of(&record);
    assert!(refusal.contains("a133333333333333"), "{refusal}");
    assert!(
        refusal.contains(&format!("run {R2} sequence 1")),
        "{refusal}"
    );
    assert!(
        refusal.contains(&format!("run {R3} sequence 1")),
        "{refusal}"
    );
}

/// **An `admin.act` whose record is malformed refuses, naming its run and
/// sequence**: both outcomes named, neither named, an `act` that is not 16
/// lowercase hexadecimal characters, a monotonic reading that is not the
/// decimal spelling of an integer, a monotonic end before its start, and a
/// wall reading missing, and a payload that is a positional array rather
/// than an object, which serde would read into the record's members in order.
/// Each is a record the floor refuses, so the harness never wrote it.
///
/// Perturbation: pass such a line over as a reader passes an unknown kind,
/// and each record is read.
#[test]
fn an_act_whose_record_is_malformed_refuses() {
    let at = format!("run {R1} sequence 2");
    for (from, to) in [
        (
            r#""answer":"ready""#,
            r#""answer":"ready","refused":"agent_running""#,
        ),
        (r#""answer":"ready","#, ""),
        (r#""act":"a122222222222222""#, r#""act":"A122222222222222""#),
        (
            r#""started_monotonic_ns":"6000000000""#,
            r#""started_monotonic_ns":"06000000000""#,
        ),
        (
            r#""ended_monotonic_ns":"7840000000""#,
            r#""ended_monotonic_ns":"5000000000""#,
        ),
        (r#""started_wall_ms":1797000001000,"#, ""),
    ] {
        let refusal = refusal_of(&with_line(R1, 2, from, to));
        assert!(refusal.contains(&at), "{to}: {refusal}");
    }
    let (head, _) = FIXTURE
        .lines()
        .find(|line| line.contains(&format!(r#""run":"{R1}","sequence":"2""#)))
        .unwrap()
        .split_once(r#""payload":"#)
        .unwrap();
    let positional = concat!(
        r#"["a122222222222222","load","ready",null,null,null,"#,
        r#"1797000001000,1797000002840,"6000000000","7840000000"]"#
    );
    let record: String = FIXTURE
        .lines()
        .map(|line| {
            if line.starts_with(head) {
                format!("{head}\"payload\":{positional}}}\n")
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    let refusal = refusal_of(&record);
    assert!(refusal.contains(&at), "a positional array: {refusal}");
}

/// **A member this reader does not know is passed over, whatever it holds**,
/// and an act that stands twice is compared by its record as written. Run 1's
/// unload, standing in runs 2 and 3, gains a member holding a number past
/// what a float holds, the same in both, and still reads once with `stood` 2.
/// The harness writes every record in the floor's one rendering, so a record
/// handed again is the same bytes.
///
/// Perturbation: compare the standings as parsed values, and the second parse
/// fails on the number.
#[test]
fn an_unknown_member_is_passed_over_whatever_it_holds() {
    let boot = r#""boot":"6f1c2a3b-4d5e-4f60-8a7b-9c0d1e2f3a4b"}"#;
    let later = r#""boot":"6f1c2a3b-4d5e-4f60-8a7b-9c0d1e2f3a4b","later":1e400}"#;
    let record = with_line_in(&with_line(R2, 1, boot, later), R3, 1, boot, later);
    let lines = acts_of(&record);
    let unload = of_line(&lines, "act")
        .into_iter()
        .find(|act| act["verb"] == "unload")
        .unwrap()
        .clone();
    assert_eq!(unload["stood"], 2, "{unload}");
    assert_eq!(unload["elapsed_ms"], 250, "{unload}");
}

/// **A record whose runs carry no act answers its total alone**, a reading
/// and not a refusal: the serving fixture, written before the kind existed.
///
/// Perturbation: refuse a record that carries no act, and the serving record
/// is refused.
#[test]
fn a_record_with_no_act_answers_its_total() {
    let lines = acts_of(include_str!("fixtures/serving-source.ndjson"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["header"]["verb"], "acts");
    assert_eq!(lines[0]["line"], "total");
    assert_eq!(lines[0]["acts"], 0);
    assert_eq!(lines[0]["standings"], 0);
}

/// **A guard, which passes on main**: `compare-runs` sets every `admin.act`
/// aside, as the replay identity does (`weaver-trace-Spec` section 3).
/// WeaverAgent's real two-load record, with an act after each `load`, still
/// compares identical. It is held here so that reading the kind never draws
/// it into a comparison.
#[test]
fn compare_runs_sets_the_acts_aside() {
    let mut record = String::new();
    let mut acted: Vec<String> = Vec::new();
    for line in include_str!("fixtures/two-loads.ndjson").lines() {
        let mut event: serde_json::Value = serde_json::from_str(line).unwrap();
        let run = event["run"].as_str().unwrap().to_string();
        // Each line after an inserted act moves one place along its run.
        if acted.contains(&run) {
            let sequence: u64 = event["sequence"].as_str().unwrap().parse().unwrap();
            event["sequence"] = serde_json::json!((sequence + 1).to_string());
        }
        record.push_str(&event.to_string());
        record.push('\n');
        if event["kind"] == "load" {
            acted.push(run.clone());
            let act = acted.len();
            let line = serde_json::json!({
                "session": event["session"],
                "run": run,
                "sequence": (event["sequence"].as_str().unwrap().parse::<u64>().unwrap() + 1).to_string(),
                "kind": "admin.act",
                "subsystem": "admin",
                "wall_ms": event["wall_ms"],
                "monotonic_ns": event["monotonic_ns"],
                "causal_parent": event["sequence"],
                "payload": {
                    "act": format!("b00000000000000{act}"),
                    "verb": "load",
                    "command": "weaver-admin load a1",
                    "uid": 0,
                    "answer": "ready",
                    "run": run,
                    "started_wall_ms": act * 1000,
                    "ended_wall_ms": act * 1000 + 900,
                    "started_monotonic_ns": format!("{act}000000"),
                    "ended_monotonic_ns": format!("{act}900000000"),
                    "boot": "6f1c2a3b-4d5e-4f60-8a7b-9c0d1e2f3a4b",
                },
            });
            record.push_str(&line.to_string());
            record.push('\n');
        }
    }
    let act = acted.len();
    assert_eq!(act, 2);
    let scratch = Scratch::new();
    let path = scratch.write("record.ndjson", &record);
    let output = verb(&["compare-runs", &path]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["verdict"], "identical");
}
