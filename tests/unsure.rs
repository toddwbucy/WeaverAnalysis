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

/// **An output left unmeasured is no later generation's**: not past a request,
/// and not past a `load`.
///
/// Perturbation: keep the output over either of the two, and this fails.
#[test]
fn an_output_before_a_request_or_a_load_is_not_taken() {
    for (kind, turn) in [("model.request", "t-1"), ("load", "")] {
        let record = run(&[
            ("turn.started", "t-1", r#"{"request":"Hello?"}"#),
            ("model.output", "t-1", OUTPUT),
            (kind, turn, "{}"),
            ("model.measurement", "t-1", FIRST),
            ("turn.closed", "t-1", r#"{"close":"clean"}"#),
        ]);
        let line = unsure(&record.replace(r#""turn":"","#, ""));
        let each = line["unsure"]["generations"].as_array().unwrap();
        assert_eq!(each.len(), 1, "{line}");
        assert!(each[0].get("output").is_none(), "{kind}: {line}");
    }
}

/// A turn of one generation, with the text it wrote as the record spells it.
fn wrote(emission: &str, measurement: &str) -> Value {
    let output = format!(r#"{{"emission":{emission},"finish":"completed"}}"#);
    let line = unsure(&run(&[
        ("turn.started", "t-1", r#"{"request":"Hello?"}"#),
        ("model.output", "t-1", &output),
        ("model.measurement", "t-1", measurement),
        ("turn.closed", "t-1", r#"{"close":"clean"}"#),
    ]));
    line["unsure"]["generations"][0].clone()
}

/// A measurement of tokens by their lengths and entropies.
fn lengths(lengths: &str, bits: &[f64]) -> String {
    let tokens = vec![7; bits.len()];
    format!(r#"{{"output_tokens":{tokens:?},"entropies":{bits:?},"output_token_bytes":{lengths}}}"#)
}

/// The parts of a text, each its text, first token, tokens and whether it was
/// unsure.
fn parts(said: &Value) -> Vec<(&str, u64, u64, bool)> {
    assert!(said.get("no_written").is_none(), "{said}");
    let of = |part: &'_ Value| {
        part.get("unsure")
            .is_some_and(|unsure| *unsure == json!(true))
    };
    said["written"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| {
            assert_ne!(part.get("unsure"), Some(&json!(false)));
            let number = |name: &str| part[name].as_u64().unwrap();
            let text = part["text"].as_str().unwrap();
            (text, number("token"), number("tokens"), of(part))
        })
        .collect()
}

/// **The words where the model was unsure are named, and joined the parts are
/// the text.** Tokens that split a character are one part, unsure where any of
/// them was, a token that wrote nothing among them. One that wrote nothing
/// between characters is a part of its own with no text. The lengths are of
/// the text and not of its spelling in the record.
///
/// Perturbation: cut at each token, take the first token's number alone, drop
/// the empty part, or count the record's spelling, and this fails.
#[test]
fn the_words_where_the_model_was_unsure_are_named() {
    let said = wrote(r#""Hi you.""#, &lengths("[2,4,1,0]", &[0.1, 1.0, 0.0, 3.0]));
    assert_eq!(
        parts(&said),
        [
            ("Hi", 0, 1, false),
            (" you", 1, 1, true),
            (".", 2, 1, false),
            ("", 3, 1, true)
        ]
    );
    // Four bytes of one character over three tokens, one of them empty, then a
    // token that ends a character and holds a letter more.
    let said = wrote(
        r#""a\ud83d\ude00\u00e9b""#,
        &lengths("[1,2,0,2,1,2]", &[0.0, 0.0, 2.0, 0.0, 0.5, 0.5]),
    );
    assert_eq!(
        parts(&said),
        [
            ("a", 0, 1, false),
            ("\u{1f600}", 1, 3, true),
            ("\u{e9}b", 4, 2, false)
        ]
    );
    // A bad sequence of bytes is one replacement character, at its first token.
    let said = wrote(
        r#""a\ufffdb""#,
        &lengths("[1,3,0,1]", &[0.0, 1.5, 0.0, 0.0]),
    );
    assert_eq!(
        parts(&said),
        [
            ("a", 0, 1, false),
            ("\u{fffd}", 1, 1, true),
            ("", 2, 1, false),
            ("b", 3, 1, false)
        ]
    );
    assert_eq!(
        parts(&wrote(r#""""#, &lengths("[0]", &[0.0]))),
        [("", 0, 1, false)]
    );
}

/// **The lengths that WeaverAgent's own test expects are read as it means
/// them** (`every_token_counts_the_bytes_it_wrote_of_the_recorded_text`, its
/// `weaver-spu`): a character over two tokens with an empty one between, a
/// call, an answer cut inside a character, and bytes that are not UTF-8.
///
/// Perturbation: cut at each token, or drop the empty part, and this fails.
#[test]
fn the_lengths_the_agent_counts_are_read_as_it_means_them() {
    let cases: [(&str, &str, &[&str]); 6] = [
        ("Hello there.", "[3,2,6,1]", &["Hel", "lo", " there", "."]),
        (
            "caf\u{e9} \u{1f600}!",
            "[5,3,0,3]",
            &["caf\u{e9}", " \u{1f600}!"],
        ),
        (
            r#"<tool_call>{"name":"sh"}</tool_call>"#,
            "[11,8,5,12]",
            &["<tool_call>", r#"{"name":"#, r#""sh"}"#, "</tool_call>"],
        ),
        ("so \u{fffd}", "[3,3]", &["so ", "\u{fffd}"]),
        ("so \u{fffd}", "[6,0]", &["so \u{fffd}", ""]),
        (
            "Perfect! \u{fffd}(\u{fffd}89",
            "[9,3,4,2]",
            &["Perfect! ", "\u{fffd}", "(\u{fffd}", "89"],
        ),
    ];
    for (text, counts, expected) in cases {
        let bits = vec![0.0; counts.split(',').count()];
        let said = wrote(&json!(text).to_string(), &lengths(counts, &bits));
        let read: Vec<&str> = parts(&said).iter().map(|part| part.0).collect();
        assert_eq!(read, expected, "{counts}");
    }
}

/// **Where the lengths are not the text's, no word is named and the reading
/// says why**, and the numbers stand as before. A record with no such member
/// is every older one.
///
/// Perturbation: name what fits of the text, or give one reason for all, and
/// this fails.
#[test]
fn no_word_is_named_where_the_lengths_do_not_fit() {
    let fitting = |bits: &str| lengths(bits, &[0.0, 2.0]);
    let not_fitting = "The lengths in the record do not fit the text, so no word is named.";
    let bare = r#"{"output_tokens":[7,7],"entropies":[0.0,2.0]}"#.to_owned();
    for (emission, measurement, reason, words) in [
        (
            r#""Hello.""#,
            bare,
            "no_lengths",
            "The record does not say which words these pieces are.",
        ),
        (
            "null",
            fitting("[5,1]"),
            "no_text",
            "The record does not hold the text that these pieces wrote.",
        ),
        (r#""Hello.""#, fitting("[4,1]"), "not_fitting", not_fitting),
        (r#""Hello.""#, fitting("[5,2]"), "not_fitting", not_fitting),
        (r#""Hello.""#, fitting("[6]"), "not_fitting", not_fitting),
        (
            r#""Hello.""#,
            fitting("[5,1,0]"),
            "not_fitting",
            not_fitting,
        ),
        (r#""Hello.""#, fitting("[7,-1]"), "not_fitting", not_fitting),
        (r#""Hello.""#, fitting("null"), "not_fitting", not_fitting),
        (
            r#""Hello.""#,
            fitting("[1,18446744073709551615]"),
            "not_fitting",
            not_fitting,
        ),
        // The last token ends inside a character.
        (r#""a\u00e9""#, fitting("[1,1]"), "not_fitting", not_fitting),
    ] {
        let said = wrote(emission, &measurement);
        assert!(said.get("written").is_none(), "{measurement}: {said}");
        assert_eq!(
            said["no_written"],
            json!({"reason": reason, "words": words}),
            "{measurement}"
        );
        assert_eq!((&said["unsure"], &said["pieces"]), (&json!(1), &json!(2)));
    }
    // One that was not measured names nothing, and says that already.
    let said = wrote(
        r#""Hello.""#,
        r#"{"output_tokens":[7,7],"output_token_bytes":[5,1]}"#,
    );
    assert!(said.is_null(), "{said}");
    let both = two(
        r#"{"output_tokens":[7,7],"output_token_bytes":[5,1]}"#,
        SECOND,
    );
    let first = unsure(&both)["unsure"]["generations"][0].clone();
    assert!(first.get("written").is_none() && first.get("no_written").is_none());
    // The member is known, so nothing says that it was dropped.
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["chat", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child.stdin.take().unwrap().write_all(both.as_bytes())?;
            child.wait_with_output()
        })
        .unwrap();
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(!said.contains("output_token_bytes"), "{said}");
}

/// **An output that drew no token left nothing unmeasured**, so the words do
/// not say that a part was not measured.
///
/// Perturbation: ask at least one token of a measured generation, and the
/// words say it.
#[test]
fn an_output_with_no_token_is_measured() {
    let none = r#"{"output_tokens":[],"entropies":[],"output_token_bytes":[]}"#;
    let record = two(FIRST, none).replacen(OUTPUT, r#"{"emission":"","finish":"stop"}"#, 2);
    let line = unsure(&record);
    let read = &line["unsure"];
    let words = read["words"].as_str().unwrap();
    assert!(words.starts_with("At 2 of the 3 pieces"), "{words}");
    assert!(!words.contains("not measured"), "{words}");
    assert_eq!(read["generations"][1]["pieces"], 0);
    assert_eq!(read["generations"][1]["unsure"], 0);
    assert_eq!(read["generations"][1]["written"], json!([]));

    // Alone it says nothing of the model, as before.
    let line = unsure(&two(none, none));
    assert!(line["unsure"].is_null(), "{line}");
}
