//! `chat --tool`, per `weaver-analysis-Spec` section 13: `chat`'s answer
//! thinned to the calls of one tool. Every record here is made up.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn chat(arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("chat")
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let mut stdin = child.stdin.take().expect("a pipe");
    // A verb that refuses its usage reads no input.
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    child.wait_with_output().expect("the binary ends")
}

fn lines(arguments: &[&str], record: &str) -> Vec<Value> {
    let out = chat(&[&["-"], arguments].concat(), record);
    assert!(out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

/// A record of one run: each event with its turn, `""` for none, its
/// sequence its place.
fn record(events: &[(&str, &str, Value)]) -> String {
    let event = |(at, (turn, kind, payload)): (usize, &(&str, &str, Value))| {
        let turn = (!turn.is_empty()).then_some(turn);
        let event = json!({
            "session": "s", "run": "r", "turn": turn, "sequence": at.to_string(),
            "kind": kind, "wall_ms": 1_000 * at, "payload": payload,
        });
        format!("{event}\n")
    };
    events.iter().enumerate().map(event).collect()
}

type Step = (&'static str, Value);

/// One turn `t-1` of these steps, closed: sequence 0 is the load, 1 the
/// start, and the first step is 2.
fn turn(steps: &[Step]) -> String {
    let mut events = vec![
        ("", "load", json!({})),
        ("t-1", "turn.started", json!({"request": "go"})),
    ];
    events.extend(steps.iter().map(|(kind, p)| ("t-1", *kind, p.clone())));
    events.push(("t-1", "turn.closed", json!({"close": "clean"})));
    record(&events)
}

fn request() -> Step {
    ("model.request", json!({"rendered": "r"}))
}

fn output(text: &str) -> Step {
    ("model.output", json!({"emission": text}))
}

fn said(text: &str) -> Step {
    let content = json!([{"type": "text", "text": text}]);
    (
        "message.assistant",
        json!({"role": "assistant", "content": content}),
    )
}

fn call(name: &str, arguments: Value) -> Step {
    (
        "tool.call.started",
        json!({"name": name, "arguments": arguments}),
    )
}

/// A call of `bash` whose arguments are a string holding an object.
fn bash(command: &str) -> Step {
    call("bash", json!(json!({"command": command}).to_string()))
}

fn done(content: &str) -> Step {
    (
        "tool.call.completed",
        json!({"outcome": "result", "content": content}),
    )
}

fn result(content: &str) -> Step {
    let content = json!([{"type": "tool_result", "content": content}]);
    (
        "message.tool_result",
        json!({"role": "tool", "content": content}),
    )
}

fn exchange(lines: &[Value]) -> &Value {
    let mut exchanges = lines.iter().filter(|l| l["line"] == "exchange");
    let one = exchanges.next().expect("an exchange");
    assert!(exchanges.next().is_none());
    one
}

/// The sequences of the steps kept, and the count of those dropped.
fn kept(arguments: &[&str], steps: &[Step]) -> (Vec<usize>, u64) {
    let lines = lines(arguments, &turn(steps));
    let exchange = exchange(&lines);
    let held = exchange["steps"].as_array().expect("steps");
    let places = held.iter().map(|step| {
        let sequence = step["sequence"].as_str().expect("a sequence");
        sequence.parse().expect("a number")
    });
    let left = exchange["left_out"].as_u64().expect("left_out");
    (places.collect(), left)
}

const BASH: &[&str] = &["--tool", "bash"];

/// **The calls of the tool named are kept and no other's**, with what the
/// model said, the call's end and its result; the other members of the
/// exchange are those of the whole turn.
///
/// Perturbation: match every call whatever its name, or take the digest
/// again over the steps kept, and this fails.
#[test]
fn a_call_is_matched_by_its_tool() {
    let steps = [
        request(),                 // 2
        output("o"),               // 3
        said("a"),                 // 4
        call("look", json!("{}")), // 5
        done("seen"),              // 6
        result("seen"),            // 7
        request(),                 // 8
        output("o"),               // 9
        said("b"),                 // 10
        bash("ls"),                // 11
        done("f"),                 // 12
        result("f"),               // 13
        request(),                 // 14
        output("over"),            // 15
        said("over"),              // 16
    ];
    assert_eq!(kept(BASH, &steps), (vec![10, 11, 12, 13], 11));

    let record = turn(&steps);
    let whole = lines(&[], &record);
    let thinned = lines(BASH, &record);
    let mut expected = exchange(&whole).clone();
    let steps = expected["steps"].as_array().expect("steps");
    expected["steps"] = json!(steps[8..12]);
    expected["left_out"] = json!(11);
    assert_eq!(*exchange(&thinned), expected);
}

/// **`--begins` holds a call to an argument that begins with the text**: a
/// member of the object the arguments hold, as a string or as itself, or the
/// whole string where it holds none. One that only holds the text is not it.
///
/// Perturbation: take `contains` for `starts_with`, look at the arguments
/// string alone, or leave out the arguments that stand as an object, and
/// this fails.
#[test]
fn a_call_is_matched_by_how_an_argument_begins() {
    let only = &["--tool", "bash", "--begins", "./play"];
    for (arguments, matched) in [
        (json!(r#"{"command":"./play move 1 5"}"#), true),
        (json!(r#"{"timeout":3,"command":"./play"}"#), true),
        (json!({"command": "./play move"}), true),
        (json!("./play move"), true),
        (json!(r#"{"command":"cat ./play"}"#), false),
        (json!({"command": "cat ./play"}), false),
        (json!("cat ./play"), false),
        (json!(r#"{"command":["./play"]}"#), false),
        (json!(r#"{"command":{"of":"./play"}}"#), false),
        (json!(r#"["./play"]"#), false),
    ] {
        let record = turn(&[request(), said("a"), call("bash", arguments.clone())]);
        let lines = lines(only, &record);
        let held = lines.iter().any(|line| line["line"] == "exchange");
        assert_eq!(held, matched, "{arguments}");
    }
    // The text does not stand in for the name.
    let record = turn(&[request(), call("sh", json!("./play"))]);
    assert_eq!(lines(only, &record).len(), 1);
}

/// **Calls of one batch are paired with their results by order**, and the
/// message they share is kept once. A batch ends at the next request.
///
/// Perturbation: give each call the batch's first result and this fails.
#[test]
fn two_calls_of_a_batch_each_keep_their_own_result() {
    let steps = [
        request(),      // 2
        said("a"),      // 3
        bash("ls"),     // 4
        done("1"),      // 5
        result("1"),    // 6
        bash("./play"), // 7
        done("2"),      // 8
        result("2"),    // 9
        request(),      // 10
        said("b"),      // 11
        bash("./play"), // 12
        done("3"),      // 13
        result("3"),    // 14
    ];
    let only = &["--tool", "bash", "--begins", "./play"];
    assert_eq!(kept(only, &steps), (vec![3, 7, 8, 9, 11, 12, 13, 14], 5));
    assert_eq!(kept(BASH, &steps).0, [3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14]);
}

/// **A batch that holds another number of results than calls keeps them
/// all**, since which is whose cannot be told. Another batch is not touched.
///
/// Perturbation: take the n-th result whatever the number, or pair over the
/// whole turn, and this fails.
#[test]
fn a_result_that_cannot_be_placed_is_kept() {
    let steps = [
        request(),      // 2
        said("a"),      // 3
        bash("./play"), // 4
        done("1"),      // 5
        bash("ls"),     // 6
        done("2"),      // 7
        result("2"),    // 8
        bash("ls"),     // 9
        done("3"),      // 10
        result("3"),    // 11
        request(),      // 12
        said("b"),      // 13
        bash("ls"),     // 14
        done("4"),      // 15
        result("4"),    // 16
    ];
    let only = &["--tool", "bash", "--begins", "./play"];
    assert_eq!(kept(only, &steps), (vec![3, 4, 5, 8, 11], 10));
}

/// **A call with no end takes no later call's**, and a turn still open is
/// read as far as it goes.
///
/// Perturbation: look for a call's end up to the end of its batch, and this
/// fails.
#[test]
fn a_call_with_no_end_keeps_none() {
    let steps = [
        request(),      // 2
        said("a"),      // 3
        bash("./play"), // 4
        bash("ls"),     // 5
        done("2"),      // 6
    ];
    let only = &["--tool", "bash", "--begins", "./play"];
    assert_eq!(kept(only, &steps), (vec![3, 4], 3));

    let open = record(&[
        ("", "load", json!({})),
        ("t-1", "turn.started", json!({"request": "go"})),
        ("t-1", "model.request", request().1),
        ("t-1", "tool.call.started", bash("./play").1),
    ]);
    let lines = lines(only, &open);
    let exchange = exchange(&lines);
    assert_eq!(exchange["steps"][0]["sequence"], "3");
    assert_eq!(exchange["left_out"], 1);
    assert!(exchange.get("closed").is_none());
}

/// **What the model said with a call is the nearest message before it in its
/// batch**, and where the batch has none its nearest output. Neither is
/// taken from an earlier batch or from after the call.
///
/// Perturbation: take no output where no message stands, take the batch's
/// first message, or look back past the request, and this fails.
#[test]
fn what_was_said_with_a_call_is_of_its_batch() {
    let steps = [
        request(),      // 2
        said("early"),  // 3
        output("x"),    // 4
        said("near"),   // 5
        bash("./play"), // 6
        said("after"),  // 7
        request(),      // 8
        output("y"),    // 9
        output("z"),    // 10
        bash("./play"), // 11
        request(),      // 12
        bash("./play"), // 13
    ];
    assert_eq!(kept(BASH, &steps), (vec![5, 6, 10, 11, 13], 7));
}

/// **The `run` line says what was dropped of its run, a `score` and a break
/// stand, and a turn with no matching call is dropped.** The counts are
/// there when they are 0.
///
/// Perturbation: drop the score or the break with the other lines between,
/// keep a turn with no matching call, or say a count only where it is not 0,
/// and this fails.
#[test]
fn the_run_line_counts_what_was_dropped() {
    let events = [
        ("", "load", json!({})),
        ("", "fault", json!({"case": "loop_broken"})),
        ("t-1", "turn.started", json!({"request": "go"})),
        ("t-1", "model.request", request().1),
        ("t-1", "tool.call.started", bash("./play").1),
        ("t-1", "turn.closed", json!({"close": "clean"})),
        ("t-2", "turn.started", json!({"request": "talk"})),
        ("t-2", "model.request", request().1),
        ("t-2", "turn.closed", json!({"close": "clean"})),
        (
            "",
            "score",
            json!({"predicate": "won", "passed": false,
                "ratio": {"measured": 1, "denominator": 3}}),
        ),
    ];
    let read = lines(BASH, &record(&events));
    let sorts: Vec<&str> = read.iter().map(|l| l["line"].as_str().unwrap()).collect();
    assert_eq!(sorts, ["run", "exchange", "between"]);
    assert_eq!(read[0]["left_out"], json!({"turns": 1, "between": 1}));
    assert_eq!(read[1]["turn"], "t-1");
    assert_eq!(read[1]["left_out"], 1);
    assert_eq!(read[2]["step"]["kind"], "score");

    let read = lines(BASH, &turn(&[request(), bash("ls")]));
    assert_eq!(read[0]["left_out"], json!({"turns": 0, "between": 0}));

    let read = lines(BASH, &broken(&record(&events)));
    let sorts: Vec<&str> = read.iter().map(|l| l["line"].as_str().unwrap()).collect();
    assert_eq!(sorts, ["run", "exchange", "break", "between"]);
}

/// The record as a run's file, with a gap told after its first turn.
fn broken(record: &str) -> String {
    let sha = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let mut bodies = vec![(
        "run",
        r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#,
    )];
    bodies.extend(record.lines().map(|line| ("event", line)));
    bodies.insert(7, ("gap", r#"{"lines":1,"bytes":4}"#));
    bodies.push(("end", r#"{"reason":"closed"}"#));
    let mut prev = sha(b"line 1");
    let mut file = String::new();
    for (at, (name, body)) in bodies.iter().enumerate() {
        let line = format!(r#"{{"n":{},"prev":"{prev}","{name}":{body}}}"#, at + 2);
        prev = sha(line.as_bytes());
        file.push_str(&line);
        file.push('\n');
    }
    file
}

/// **Each run counts its own.**
///
/// Perturbation: count over all runs, or carry a run's counts to the next,
/// and this fails.
#[test]
fn each_run_counts_its_own() {
    let one = turn(&[request(), bash("ls")]);
    let talk = turn(&[request()]).replace(r#""run":"r""#, r#""run":"q""#);
    let read = lines(BASH, &format!("{talk}{one}"));
    assert_eq!(read[0]["left_out"], json!({"turns": 1, "between": 0}));
    assert_eq!(read[1]["left_out"], json!({"turns": 0, "between": 0}));
    assert_eq!(read[0]["header"]["runs"], json!(["q", "r"]));
}

/// **Nothing matching is an answer**, and with `--turn` as well.
///
/// Perturbation: refuse an answer with no call, or drop its `run` line, and
/// this fails.
#[test]
fn no_match_is_an_answer() {
    let record = turn(&[request(), bash("ls")]);
    for more in [&[][..], &["--run", "r", "--turn", "t-1"]] {
        let read = lines(&[&["--tool", "play"], more].concat(), &record);
        assert_eq!(read.len(), 1, "{read:?}");
        assert_eq!(read[0]["line"], "run");
        assert_eq!(read[0]["left_out"], json!({"turns": 1, "between": 0}));
    }
    let read = lines(&["--tool", "bash", "--run", "r", "--turn", "t-1"], &record);
    assert_eq!(exchange(&read)["left_out"], 1);
}

/// **A tool of its own needs no `--begins`**: its name is enough.
///
/// Perturbation: hold every call to a command that begins with something,
/// or match the name `bash` alone, and this fails.
#[test]
fn a_tool_of_its_own_needs_no_text() {
    let steps = [
        request(),
        said("a"),
        call("move", json!(r#"{"row":1}"#)),
        done("ok"),
        result("ok"),
    ];
    assert_eq!(kept(&["--tool", "move"], &steps), (vec![3, 4, 5, 6], 1));
}

/// **Without `--tool` nothing says `left_out`.**
///
/// Perturbation: thin every answer, or write the counts as 0 where nothing
/// asked for thinning, and this fails.
#[test]
fn an_answer_that_was_not_thinned_says_nothing_of_it() {
    let record = turn(&[request(), bash("ls")]);
    for more in [&[][..], &["--brief"], &["--run", "r"]] {
        for line in lines(more, &record) {
            assert!(line.get("left_out").is_none(), "{line}");
        }
    }
}

/// **A call and its end give the record's own `exchange`**, thinned or not. A
/// call that was never sent has none, and a result names no call.
///
/// Perturbation: take `exchange` from either of the two kinds in `SHOWN` and
/// this fails.
#[test]
fn a_call_and_its_end_name_one_exchange() {
    let id = json!({"opener": "harness", "ordinal": 5});
    let sent = |step: Step| -> Step {
        let (kind, mut payload) = step;
        payload["exchange"] = id.clone();
        (kind, payload)
    };
    let refused = json!({"outcome": "refused", "reason": "no such tool"});
    let record = turn(&[
        request(),
        sent(bash("ls")),
        sent(done("a")),
        result("a"),
        request(),
        bash("ls -l"),
        ("tool.call.completed", refused),
        result("no such tool"),
    ]);
    for more in [&[][..], &["--tool", "bash"]] {
        let lines = lines(more, &record);
        let steps = exchange(&lines)["steps"].as_array().expect("steps");
        let named: Vec<_> = steps
            .iter()
            .filter(|step| step["kind"] != "model.request")
            .map(|step| step.get("exchange"))
            .collect();
        let want = [Some(&id), Some(&id), None, None, None, None];
        assert_eq!(named, want, "{more:?}");
    }
}

/// **The options stand together only as the usage says**, and each refusal
/// is of the usage.
///
/// Perturbation: drop any one of the conditions from `run_chat`, or let an
/// option be given twice, and this fails.
#[test]
fn options_that_do_not_go_together_are_refused() {
    let record = turn(&[request(), bash("ls")]);
    let turn = ["--run", "r", "--turn", "t-1"];
    let cases: [&[&str]; 12] = [
        &["--begins", "ls"],
        &["--tool", "bash", "--brief"],
        &["--tool", "bash", "--text"],
        &[
            "--tool", "bash", "--unsure", turn[0], turn[1], turn[2], turn[3],
        ],
        &["--tool", "bash", "--tool", "bash"],
        &["--tool", "bash", "--begins", "a", "--begins", "a"],
        &["--tool"],
        &["--tool", "bash", "--begins"],
        &["--tool", "--begins"],
        &["--tool", "bash", "--begins", "--x"],
        &["--tool", ""],
        &["--tool", "bash", "--begins", ""],
    ];
    for arguments in cases {
        let out = chat(&[&["-"], arguments].concat(), &record);
        assert!(!out.status.success(), "{arguments:?}");
        assert!(out.stdout.is_empty(), "{arguments:?}");
        let why = String::from_utf8_lossy(&out.stderr);
        assert!(why.contains("chat takes"), "{arguments:?}: {why}");
    }
}
