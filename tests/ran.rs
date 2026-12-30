//! conforms: analysis-an-output-names-what-it-ran-on
//!
//! What each output of a turn ran on, per `weaver-analysis-Spec` section 13.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn chat(arguments: &[&str], input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["chat", "-"])
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let mut stdin = child.stdin.take().expect("a pipe");
    stdin.write_all(input.as_bytes()).expect("it reads");
    drop(stdin);
    let out = child.wait_with_output().expect("the binary ends");
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).expect("UTF-8")
}

/// The first exchange of a record.
fn turn(record: &str, arguments: &[&str]) -> Value {
    let out = chat(arguments, record);
    let mut lines = out.lines().map(|l| serde_json::from_str(l).unwrap());
    lines
        .find(|l: &Value| l["line"] == "exchange")
        .expect("a turn")
}

/// One turn, its events numbered from 1 after its start, less those at `lost`.
fn record(events: &[(&str, Value)], lost: &[usize]) -> String {
    let start = ("turn.started", json!({"request": "go"}));
    let mut text = String::new();
    for (at, (kind, payload)) in [start].iter().chain(events).enumerate() {
        if lost.contains(&at) {
            continue;
        }
        let event = json!({"session": "s", "run": "r", "turn": "t-1", "wall_ms": at,
            "sequence": at.to_string(), "kind": kind, "payload": payload});
        text.push_str(&format!("{event}\n"));
    }
    text
}

fn request(temperature: Value, adapter: Value) -> (&'static str, Value) {
    let sampling = json!({"temperature": temperature, "top_k": 40});
    (
        "model.request",
        json!({"rendered": "x", "sampling": sampling, "adapter": adapter}),
    )
}

fn output() -> (&'static str, Value) {
    ("model.output", json!({"emission": "a"}))
}

fn measured(model: &str) -> (&'static str, Value) {
    ("model.measurement", json!({"model": model}))
}

fn closed() -> (&'static str, Value) {
    (
        "turn.closed",
        json!({"close": "clean", "reply": {"decode": 1}}),
    )
}

/// **A turn that asked with several settings names each once, with its
/// outputs**, so that a page can name the answer's and not the first. The
/// folders of a file are not given, and a number is spelled as the record has
/// it.
///
/// Perturbation: give the first setting alone, join two that differ in one
/// member, write one twice, leave the folders on, or read what landed after
/// the close, and this fails.
#[test]
fn each_setting_stands_once_with_its_outputs() {
    let scaled =
        |scale: Value| json!({"artifact": "/a/b/ste.gguf", "sha256": "ab", "scale": scale});
    let mut events = Vec::new();
    for (temperature, scale) in [(0.7, 0.5), (1.1, 0.5), (0.7, 0.0), (0.7, 0.5)] {
        events.extend([
            request(json!(temperature), scaled(json!(scale))),
            output(),
            measured("/models/one/base-4.2.gguf"),
        ]);
    }
    let decode = json!({"ask": "decode", "value": {"decode": 1, "text": "a"}});
    events.extend([("loop.ask", decode), closed()]);
    events.extend([request(json!(9), Value::Null), output(), measured("late")]);
    let of = |temperature: f64, scale: f64, outputs: &[&str]| {
        json!({"model": "base-4.2.gguf", "adapter": {"name": "ste.gguf", "scale": scale},
            "temperature": temperature, "outputs": outputs})
    };
    let text = record(&events, &[]);
    let told = turn(&text, &[]);
    let all = json!([
        of(0.7, 0.5, &["2", "11"]),
        of(1.1, 0.5, &["5"]),
        of(0.7, 0.0, &["8"])
    ]);
    assert_eq!(told["ran_on"], all);
    assert_eq!(told["answer"]["output"], "11");
    assert!(turn(&text, &["--brief"]).get("ran_on").is_none());

    let long = text.replace("\"temperature\":0.7,", "\"temperature\":0.699999988079071,");
    assert!(chat(&[], &long).contains(r#""temperature":0.699999988079071"#));
}

/// **`null` says that no adapter was loaded and an absent one says nothing.**
/// A member of a form not known here is as one that is absent, and the
/// measurement names the adapter where the request does not.
///
/// Perturbation: write `null` for an absent adapter, or leave a `null` out,
/// and this fails.
#[test]
fn no_adapter_is_told_from_one_the_record_does_not_name() {
    let ran = |request: Value, measured: Value| {
        let events = [
            ("model.request", request),
            output(),
            ("model.measurement", measured),
            closed(),
        ];
        turn(&record(&events, &[]), &[])["ran_on"][0].clone()
    };
    let outputs = json!(["2"]);
    assert_eq!(
        ran(json!({"adapter": null}), json!({"model": "/m/folder/"})),
        json!({"model": "folder", "adapter": null, "outputs": outputs})
    );
    for (request, measured) in [
        (json!({}), json!({})),
        (
            json!({"adapter": "ste", "sampling": {"temperature": null}}),
            json!({"model": 7}),
        ),
        (json!({"sampling": null}), json!({"model": "/"})),
    ] {
        assert_eq!(ran(request, measured), json!({"outputs": outputs}));
    }
    assert_eq!(
        ran(json!({}), json!({"adapter": null})),
        json!({"adapter": null, "outputs": outputs})
    );
    assert_eq!(
        ran(
            json!({"adapter": {"scale": null}}),
            json!({"adapter": null})
        )["adapter"],
        json!({})
    );
}

/// **An output whose own lines are lost borrows none**: not the request of an
/// output that is not there, nor the measurement of a later one.
///
/// Perturbation: keep a request past a lost line, give a measurement to an
/// output that is not its own, or join two models, and this fails.
#[test]
fn an_output_borrows_nothing_of_another() {
    let events = [
        request(json!(1), Value::Null),
        output(),
        measured("one"),
        request(json!(2), Value::Null),
        output(),
        measured("two"),
        closed(),
    ];
    let ran = |lost: &[usize]| turn(&record(&events, lost), &[])["ran_on"].clone();
    let one = json!({"model": "one", "adapter": null, "temperature": 1, "outputs": ["2"]});
    let two = json!({"model": "two", "adapter": null, "temperature": 2, "outputs": ["5"]});
    assert_eq!(ran(&[]), json!([one, two]));
    let same = request(json!(1), Value::Null);
    let alike = [
        same.clone(),
        output(),
        measured("one"),
        same,
        output(),
        measured("two"),
    ];
    let models = turn(&record(&alike, &[]), &[])["ran_on"].clone();
    assert_eq!(
        (&models[0]["model"], &models[1]["model"]),
        (&json!("one"), &json!("two"))
    );
    // The first output is lost, with its measurement and the next request.
    let bare = json!([{"model": "two", "outputs": ["5"]}]);
    assert_eq!(ran(&[2, 3, 4]), bare);
    assert_eq!(ran(&[2, 4]), bare);
    // The first measurement is lost, and the next request and output with it.
    let unmeasured = json!([{"adapter": null, "temperature": 1, "outputs": ["2"]}]);
    assert_eq!(ran(&[3, 4, 5]), unmeasured);
    assert_eq!(ran(&[3, 5]), unmeasured);
    // Nor over a line lost before an ask, or before a line of no turn.
    for between in ["loop.ask", "recall"] {
        let ask = json!({"ask": "decode", "value": {"text": "x"}});
        let events = [
            request(json!(1), Value::Null),
            ("fault", json!({})),
            (between, ask),
            output(),
        ];
        let ran = |lost: &[usize]| {
            let text: String = record(&events, lost)
                .lines()
                .map(|line| {
                    let mut line: Value = serde_json::from_str(line).unwrap();
                    if line["kind"] == "recall" {
                        line.as_object_mut().unwrap().remove("turn");
                    }
                    format!("{line}\n")
                })
                .collect();
            turn(&text, &[])["ran_on"].clone()
        };
        let own = json!([{"adapter": null, "temperature": 1, "outputs": ["4"]}]);
        assert_eq!(ran(&[]), own, "{between}");
        assert_eq!(ran(&[2]), json!([{"outputs": ["4"]}]), "{between}");
    }
    // No output, so nothing ran.
    assert_eq!(ran(&[2, 5]), Value::Null);
}

/// **An output that was not measured takes nothing of a later generation**, and
/// an output with no request of its own takes nothing of an earlier one. No
/// line is lost here.
///
/// Perturbation: keep an output over a request or a `load`, or a request over a
/// measurement or a `load`, and this fails.
#[test]
fn an_output_left_unmeasured_names_no_later_model() {
    let ran = |events: &[(&str, Value)]| {
        let text =
            record(events, &[]).replace(r#""kind":"load","#, r#""turn":null,"kind":"load","#);
        let text: String = text
            .lines()
            .map(|line| {
                let mut line: Value = serde_json::from_str(line).unwrap();
                if line["kind"] == "load" {
                    line.as_object_mut().unwrap().remove("turn");
                }
                format!("{line}\n")
            })
            .collect();
        turn(&text, &[])["ran_on"].clone()
    };
    let load = || ("load", json!({}));
    let ask = |at: u64| request(json!(at), Value::Null);
    let own =
        |at: u64, output: &str| json!([{"adapter": null, "temperature": at, "outputs": [output]}]);
    assert_eq!(
        ran(&[ask(1), output(), ask(2), measured("two")]),
        own(1, "2")
    );
    assert_eq!(
        ran(&[ask(1), output(), load(), measured("two")]),
        own(1, "2")
    );
    let bare = |output: &str| json!([{"model": "two", "outputs": [output]}]);
    assert_eq!(
        ran(&[ask(1), measured("one"), output(), measured("two")]),
        bare("3")
    );
    assert_eq!(ran(&[ask(1), load(), output(), measured("two")]), bare("3"));
}

/// **What a cut of the working memory left is said as the record has it**,
/// since a loop may leave a part, and no cause is given.
///
/// Perturbation: say that it was cleared, and this fails.
#[test]
fn a_cut_of_the_working_memory_says_its_sizes() {
    let page = |payload: Value| chat(&["--text"], &record(&[("flush", payload), closed()], &[]));
    let whole = page(json!({"resident_before": 90, "resident_after": 40}));
    assert!(
        whole.contains("memory was cut back here, from 90 tokens to 40.\n"),
        "{whole}"
    );
    let less = page(json!({"resident_before": 90}));
    assert!(less.contains("memory was cut back here.\n"), "{less}");
}
