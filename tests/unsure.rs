//! `chat --unsure`, per `weaver-analysis-Spec` section 13.2: how unsure the
//! model was in one turn, in words and numbers a page shows as they stand.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const TURN: [&str; 4] = ["--run", "r", "--turn", "t-1"];

/// What `chat` says of a record on its standard input, or its refusal.
fn chat(record: &str, more: &[&str]) -> Result<Vec<Value>, String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["chat", "-"])
        .args(more)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A usage refused reads no input, so the pipe may be closed.
    let _ = child.stdin.take().unwrap().write_all(record.as_bytes());
    let out = child.wait_with_output().unwrap();
    if !out.status.success() {
        assert!(out.stdout.is_empty());
        return Err(String::from_utf8(out.stderr).unwrap());
    }
    let text = String::from_utf8(out.stdout).unwrap();
    Ok(text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect())
}

/// The one exchange asked for.
fn unsure(record: &str) -> Value {
    let lines = chat(record, &[&TURN[..], &["--unsure"]].concat()).unwrap();
    assert_eq!(lines.len(), 2);
    lines[1].clone()
}

/// A run of events, each a kind, its turn and its payload as spelled.
fn run(events: &[(&str, &str, &str)]) -> String {
    let line = |(at, (kind, turn, payload)): (usize, &(&str, &str, &str))| {
        format!(
            r#"{{"session":"s","run":"r","turn":"{turn}","sequence":"{at}","kind":"{kind}","payload":{payload}}}"#
        ) + "\n"
    };
    events.iter().enumerate().map(line).collect()
}

const OUTPUT: &str = r#"{"emission":"Hello.","finish":"stop"}"#;

/// A turn of two generations, and one after it.
fn two(first: &str, second: &str) -> String {
    run(&[
        ("turn.started", "t-1", r#"{"request":"Hello?"}"#),
        ("model.output", "t-1", OUTPUT),
        ("model.measurement", "t-1", first),
        ("model.output", "t-1", OUTPUT),
        ("model.measurement", "t-1", second),
        ("turn.closed", "t-1", r#"{"close":"clean"}"#),
        ("turn.started", "t-2", r#"{"request":"And?"}"#),
        ("model.output", "t-2", OUTPUT),
        (
            "model.measurement",
            "t-2",
            r#"{"output_tokens":[9],"entropies":[7.5]}"#,
        ),
        ("turn.closed", "t-2", r#"{"close":"clean"}"#),
    ])
}

const FIRST: &str = r#"{"output_tokens":[5,6,7],"entropies":[0.0,1.0,2.50]}"#;
const SECOND: &str = r#"{"output_tokens":[5,6],"entropies":[0.999,1e0]}"#;

/// **One bit counts and less does not**, each generation is told with the
/// output it wrote, and no other turn's is among them. The numbers are the
/// record's own spelling.
///
/// Perturbation: count from past one bit, name one output for both, let the
/// second turn's in, or spell the numbers anew, and this fails.
#[test]
fn a_turn_says_where_the_model_was_unsure() {
    let line = unsure(&two(FIRST, SECOND));
    let said = &line["unsure"];
    assert_eq!(
        said["words"],
        "At 3 of the 5 pieces it wrote, the model was as unsure as between two equal choices, \
         or more so."
    );
    assert_eq!(
        said["note"],
        "Unsure does not mean wrong, and sure does not mean right."
    );
    assert_eq!((&said["unsure"], &said["pieces"]), (&json!(3), &json!(5)));
    assert_eq!(said["limit_bits"], 1);
    let each = said["generations"].as_array().unwrap();
    assert_eq!(each.len(), 2);
    assert_eq!(
        (&each[0]["output"], &each[1]["output"]),
        (&json!("1"), &json!("3"))
    );
    assert_eq!(
        (&each[0]["unsure"], &each[1]["unsure"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(
        (&each[0]["pieces"], &each[1]["pieces"]),
        (&json!(3), &json!(2))
    );
    assert!(line.get("no_unsure").is_none());
    // Nothing else of the line is moved by the asking.
    let mut plain = chat(&two(FIRST, SECOND), &TURN).unwrap().remove(1);
    assert!(plain.get("unsure").is_none() && plain.get("no_unsure").is_none());
    plain["unsure"] = said.clone();
    assert_eq!(plain, line);

    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["chat", "--unsure", "--brief"])
        .args(TURN)
        .arg({
            let path = std::env::temp_dir().join(format!("weaver-unsure-{}", std::process::id()));
            std::fs::write(&path, two(FIRST, SECOND)).unwrap();
            path
        })
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains(r#""bits":[0.0,1.0,2.50]"#), "{text}");
    assert!(text.contains(r#""bits":[0.999,1e0]"#), "{text}");
}

/// **A turn that was unsure nowhere says none**, and one measured in part says
/// so and counts what was measured.
///
/// Perturbation: count the pieces of a generation with no measure, or keep
/// silent of it, and this fails.
#[test]
fn a_turn_measured_in_part_says_so() {
    let sure = r#"{"output_tokens":[5,6],"entropies":[0.2,0.1]}"#;
    let said = unsure(&two(sure, sure))["unsure"].clone();
    assert!(
        said["words"]
            .as_str()
            .unwrap()
            .starts_with("At none of the 4 pieces")
    );
    for bad in [
        r#"{"output_tokens":[5,6,7]}"#,
        r#"{"output_tokens":[5,6,7],"entropies":[1.5,1.5]}"#,
        r#"{"output_tokens":[5,6,7],"entropies":[1.5,null,1.5]}"#,
        r#"{"output_tokens":[5,6,7],"entropies":"high"}"#,
    ] {
        let said = unsure(&two(bad, SECOND))["unsure"].clone();
        assert_eq!(
            (&said["unsure"], &said["pieces"]),
            (&json!(1), &json!(2)),
            "{bad}"
        );
        assert!(
            said["words"]
                .as_str()
                .unwrap()
                .ends_with(" Part of what it wrote was not measured."),
            "{bad}"
        );
        let first = &said["generations"][0];
        assert_eq!(first["pieces"], 3, "{bad}");
        assert!(
            first.get("bits").is_none() && first.get("unsure").is_none(),
            "{bad}"
        );
    }
}

/// **A turn with no measure says why there is none**: the model was not asked,
/// or the record does not say. What lands after the close is not the turn's.
///
/// Perturbation: give one reason for both, or read past the close, and this
/// fails.
#[test]
fn a_turn_that_holds_no_measure_says_why() {
    let bare = r#"{"output_tokens":[5]}"#;
    let line = unsure(&two(bare, bare));
    assert!(line.get("unsure").is_none());
    assert_eq!(
        line["no_unsure"],
        json!({"reason": "not_measured",
            "words": "The record does not say how unsure the model was here."})
    );
    let silent = run(&[
        ("turn.started", "t-1", r#"{"request":"Hello?"}"#),
        ("turn.closed", "t-1", r#"{"close":"clean"}"#),
        ("model.measurement", "t-1", FIRST),
    ]);
    let line = unsure(&silent);
    assert!(line.get("unsure").is_none());
    assert_eq!(
        line["no_unsure"],
        json!({"reason": "not_asked", "words": "The model was not asked anything here."})
    );
}

/// It is asked of one turn, and not of the page in words.
///
/// Perturbation: take it with no turn, and this fails.
#[test]
fn it_is_asked_of_one_turn() {
    let record = two(FIRST, SECOND);
    for usage in [
        &["--unsure"][..],
        &["--unsure", "--run", "r"],
        &["--unsure", "--unsure", "--run", "r", "--turn", "t-1"],
        &["--unsure", "--text", "--run", "r", "--turn", "t-1"],
    ] {
        let why = chat(&record, usage).unwrap_err();
        assert!(why.contains("--unsure with --turn"), "{usage:?}: {why}");
    }
}

/// **Each measurement goes with the output it closes and with its own turn.**
/// One whose output the record does not hold names none, a step of another kind
/// is no output, and a turn that lost its close takes nothing of the next.
///
/// Perturbation: name the output before for one that has none, name any step,
/// or read the next turn's measurement, and this fails.
#[test]
fn a_measurement_goes_with_its_own_output() {
    let user = r#"{"content":[{"type":"text","text":"Hello?"}]}"#;
    let line = unsure(&run(&[
        ("turn.started", "t-1", r#"{"request":"Hello?"}"#),
        ("message.user", "t-1", user),
        ("model.output", "t-1", OUTPUT),
        ("model.measurement", "t-1", FIRST),
        ("message.user", "t-1", user),
        ("model.measurement", "t-1", SECOND),
        ("turn.started", "t-2", r#"{"request":"And?"}"#),
        ("model.output", "t-2", OUTPUT),
        ("model.measurement", "t-2", FIRST),
    ]));
    let each = line["unsure"]["generations"].as_array().unwrap();
    assert_eq!(each.len(), 2, "{line}");
    assert_eq!(each[0]["output"], "2");
    assert!(each[1].get("output").is_none());
    assert_eq!(each[1]["pieces"], 2);
}
