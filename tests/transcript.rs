//! The watches of `transcript`, one run's turns, messages and generations
//! in landing order, per `weaver-analysis-Spec` section 5 as of 2026-12-02.
//! The real record is `tests/fixtures/two-loads.ndjson`, whose provenance and
//! sha256 `tests/runs.rs` holds.

use std::process::{Command, Output, Stdio};

const FIXTURE: &str = include_str!("fixtures/two-loads.ndjson");
const LEFT: &str = "2026-11-18T20:46:33.019Z-a1-c7d00f68c4fd6cff";
const RIGHT: &str = "2026-11-18T21:23:50.100Z-a1-6fce877b6b0deae6";

fn verb(arguments: &[&str], stdin: &str) -> Output {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn lines(out: &Output) -> (Vec<serde_json::Value>, String) {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let raw = String::from_utf8(out.stdout.clone()).unwrap();
    (
        raw.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        raw,
    )
}

/// **A run's transcript is its turn, its messages and its generation, in the
/// order the record landed them, and only that run's.** The real record's
/// first run reads as its turn opening, the system and user messages, the
/// generation with the text the model emitted, the assistant's message and
/// the turn's close. The content crosses as the record spelled it. The
/// generation's index is the one `signals` gives its entry for the run, and
/// its text is the entry's `emission`, so the two join.
///
/// Perturbations: write lines from the other run too and the count fails;
/// sort the lines by kind and the order fails; re-encode the content and the
/// spelling check fails; drop the output's emission and the join fails.
/// Watched under each.
#[test]
fn a_run_reads_in_landing_order_and_joins_the_series() {
    for (run, other) in [(LEFT, RIGHT), (RIGHT, LEFT)] {
        let out = verb(&["transcript", "-", "--run", run], FIXTURE);
        let (list, raw) = lines(&out);
        let kinds: Vec<&str> = list.iter().map(|l| l["kind"].as_str().unwrap()).collect();
        assert_eq!(
            kinds,
            [
                "turn.started",
                "message.system",
                "message.user",
                "generation",
                "message.assistant",
                "turn.closed"
            ]
        );
        let sequences: Vec<&str> = list
            .iter()
            .map(|l| l["sequence"].as_str().unwrap())
            .collect();
        assert_eq!(sequences, ["2", "3", "4", "6", "8", "9"]);
        assert_eq!(list[0]["header"]["runs"], serde_json::json!([run]));
        assert!(!raw.contains(other));
        let generation = &list[3];
        assert_eq!(generation["generation"], 0);
        assert_eq!(generation["emission"], "implementation");
        assert_eq!(generation["finish"], "completed");
        assert_eq!(generation["output_count"], 1);
        assert_eq!(generation["measured"], "7");
        assert_eq!(list[5]["close"], "clean");
        assert!(raw.contains(r#""content":[{"type":"text","text":"implementation"}]"#));

        let series = verb(&["signals", "-"], FIXTURE);
        let summary: serde_json::Value =
            serde_json::from_slice(series.stdout.split(|b| *b == b'\n').next().unwrap()).unwrap();
        let entries: Vec<&serde_json::Value> = summary["generations"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["run"] == run)
            .collect();
        assert_eq!(entries[0]["emission"], generation["emission"]);
        assert_eq!(entries[0]["output_count"], generation["output_count"]);
    }
}

fn line(run: &str, sequence: u64, kind: &str, turn: Option<&str>, payload: &str) -> String {
    let turn = turn.map_or(String::new(), |t| format!(r#""turn":"{t}","#));
    format!(
        r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
    ) + "\n"
}

/// **Each generation stands where its output landed, and its index counts as
/// `signals` counts.** A measurement whose tokens do not read gets no index,
/// and the next readable one takes the next. An output no measurement closed
/// shows its text with no index, a measurement with no output before it in
/// its turn stands where it landed, and a `null` emission is absent. A tool
/// result is a message like the others, with its content spelled as the
/// record spelled it.
///
/// Perturbations: index every measurement and the indices fail; move an
/// unmeasured output after the lines that landed after it and the order fails; let a `null` cross and
/// the absence check fails; carry an output into a measurement of another
/// turn and the stand-alone case fails; drop messages other than the three
/// conversation roles and the tool result is lost. Watched under each.
#[test]
fn generations_stand_where_they_landed_and_index_as_signals_does() {
    let text = [
        line("r", 0, "load", None, "{}"),
        line("r", 1, "turn.started", Some("t-1"), "{}"),
        line(
            "r",
            2,
            "model.output",
            Some("t-1"),
            r#"{"emission":"one","finish":"tool_call"}"#,
        ),
        line(
            "r",
            3,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":[1,2]}"#,
        ),
        line(
            "r",
            4,
            "message.tool_result",
            Some("t-1"),
            r#"{"role":"tool", "content":[ {"type":"text","text":"ok"} ]}"#,
        ),
        line("r", 5, "model.output", Some("t-1"), r#"{"emission":null}"#),
        line(
            "r",
            6,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":"unreadable"}"#,
        ),
        line(
            "r",
            7,
            "model.output",
            Some("t-1"),
            r#"{"emission":"never measured"}"#,
        ),
        line("r", 8, "turn.closed", Some("t-1"), r#"{"close":"clean"}"#),
        line("r", 9, "turn.started", Some("t-2"), "{}"),
        line(
            "r",
            10,
            "model.measurement",
            Some("t-2"),
            r#"{"output_tokens":[3]}"#,
        ),
        line("r", 11, "unload", None, "{}"),
    ]
    .concat();
    let out = verb(&["transcript", "-"], &text);
    let (list, raw) = lines(&out);
    let shape: Vec<(String, String, Option<u64>)> = list
        .iter()
        .map(|l| {
            (
                l["kind"].as_str().unwrap().to_string(),
                l["sequence"].as_str().unwrap().to_string(),
                l.get("generation").and_then(|g| g.as_u64()),
            )
        })
        .collect();
    let expected: Vec<(String, String, Option<u64>)> = [
        ("turn.started", "1", None),
        ("generation", "2", Some(0)),
        ("message.tool_result", "4", None),
        ("generation", "5", None),
        ("generation", "7", None),
        ("turn.closed", "8", None),
        ("turn.started", "9", None),
        ("generation", "10", Some(1)),
    ]
    .into_iter()
    .map(|(k, s, g)| (k.to_string(), s.to_string(), g))
    .collect();
    assert_eq!(shape, expected);
    assert_eq!(list[1]["emission"], "one");
    assert_eq!(list[1]["measured"], "3");
    assert!(
        list[3].get("emission").is_none(),
        "a null emission is absent"
    );
    assert_eq!(list[3]["measured"], "6");
    assert_eq!(list[4]["emission"], "never measured");
    assert!(list[4].get("measured").is_none());
    assert!(list[7].get("emission").is_none());
    assert_eq!(list[7]["measured"], "10");
    assert!(
        raw.contains(r#""content":[ {"type":"text","text":"ok"} ]"#),
        "{raw}"
    );
}

/// **Which run is read is never guessed.** A record of two runs refuses
/// without `--run`, naming both; `--run` naming a run the record does not hold
/// refuses naming it; and a record holding no run refuses.
///
/// Perturbations: take the first run when none is named and the two-run case
/// answers; answer an unknown run with an empty success and that case does.
/// Watched under each.
#[test]
fn the_run_is_named_or_the_only_one() {
    for (arguments, named) in [
        (
            vec!["transcript", "-"],
            format!("more than one run ({LEFT} and {RIGHT})"),
        ),
        (
            vec!["transcript", "-", "--run", "z"],
            "the record holds no run z".to_string(),
        ),
    ] {
        let out = verb(&arguments, FIXTURE);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(&named),
            "{named}"
        );
    }
    let out = verb(&["transcript", "-"], "not an event\n");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("the record holds no run"));
}

/// **A run the record holds with nothing to show is named as present**, per
/// CodeRabbit's review of #19 (2026-12-02): `--run` naming a run of only a
/// `load` and an `unload` refuses saying the run holds no turn, message or
/// generation, not that the record holds no such run.
///
/// Perturbation: name every empty answer as a run the record does not hold
/// and this case fails. Watched.
#[test]
fn a_present_run_with_nothing_to_show_is_named_as_present() {
    let text = line("r", 0, "load", None, "{}") + &line("r", 1, "unload", None, "{}");
    let out = verb(&["transcript", "-", "--run", "r"], &text);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("run r holds no turn, message or generation"),
        "{stderr}"
    );
}
