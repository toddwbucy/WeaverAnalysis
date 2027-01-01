//! `chat`, per `weaver-analysis-Spec` section 13: a conversation read one
//! exchange after another, and the page a person reads.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/chat-remember.ndjson"
);
const PAGE: &str = include_str!("fixtures/chat-remember.txt");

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

fn lines(out: &Output) -> Vec<Value> {
    assert!(out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

fn read(record: &str) -> Vec<Value> {
    lines(&chat(&["-"], record))
}

fn page(record: &str) -> String {
    let out = chat(&["-", "--text"], record);
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).expect("UTF-8")
}

fn exchanges(lines: &[Value]) -> Vec<&Value> {
    lines.iter().filter(|l| l["line"] == "exchange").collect()
}

fn fixture() -> String {
    std::fs::read_to_string(FIXTURE).expect("the fixture")
}

fn sha(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// One run's record: each event with its turn, `""` for none.
fn run(name: &str, events: &[(&str, &str, Value)]) -> String {
    let mut record = String::new();
    for (at, (turn, kind, payload)) in events.iter().enumerate() {
        let turn = (!turn.is_empty()).then_some(turn);
        let event = json!({
            "session": "s", "run": name, "turn": turn, "sequence": at.to_string(),
            "kind": kind, "wall_ms": 1_000 * at, "payload": payload,
        });
        record.push_str(&format!("{event}\n"));
    }
    record
}

fn message(role: &str, texts: &[&str]) -> Value {
    let blocks: Vec<Value> = texts
        .iter()
        .map(|text| json!({"type": "text", "text": text}))
        .collect();
    json!({"role": role, "content": blocks})
}

/// One turn between a start that names `typed` and the close given.
fn turn(typed: &str, middle: &[(&'static str, Value)], close: Value) -> String {
    let mut events = vec![("", "load", json!({}))];
    events.push(("t-1", "turn.started", json!({"request": typed})));
    events.extend(middle.iter().map(|(kind, p)| ("t-1", *kind, p.clone())));
    events.push(("t-1", "turn.closed", close));
    run("r", &events)
}

/// The ask of a decode that has answered, which the harness writes after all
/// the decode drew.
fn asked(value: Value) -> (&'static str, Value) {
    ("loop.ask", json!({"ask": "decode", "value": value}))
}

/// **The page of the made-up conversation, whole**: what was typed apart
/// from what else was shown, the searches, the cleared context, the tool,
/// the answers, the times and the endings.
///
/// Perturbation: any wording, order or omission on the page fails this. The
/// cases it holds are each watched through the lines, below.
#[test]
fn the_page_reads_as_pinned() {
    let page = page(&fixture());
    assert_eq!(page, PAGE, "{page}");
}

/// **Each run opens with its line and its exchanges follow in order**, over
/// inputs given apart as over one record, in the order they are given.
///
/// Perturbation: group no lines by run, or order the runs by name, and this
/// fails.
#[test]
fn runs_stand_in_the_order_given() {
    let one = |name| {
        run(
            name,
            &[
                ("", "load", json!({})),
                ("t-1", "turn.started", json!({"request": name})),
                ("t-1", "turn.closed", json!({"close": "clean"})),
            ],
        )
    };
    let (z, a) = (one("z"), one("a"));
    let mixed: String = z
        .lines()
        .zip(a.lines())
        .map(|(z, a)| format!("{z}\n{a}\n"))
        .collect();
    for record in [format!("{z}{a}"), mixed] {
        let lines = read(&record);
        let order: Vec<_> = lines
            .iter()
            .map(|l| (l["line"].as_str().unwrap(), l["run"].as_str().unwrap()))
            .collect();
        assert_eq!(
            order,
            [
                ("run", "z"),
                ("exchange", "z"),
                ("run", "a"),
                ("exchange", "a")
            ]
        );
        assert_eq!(lines[0]["header"]["runs"], json!(["z", "a"]));
        assert_eq!(lines[0]["header"]["verb"], "chat");
    }
}

/// **A prompt a load names by digest is read with its words** where an input
/// holds them, and without them where none does.
///
/// Perturbation: look for the text in the run's own lines alone, or leave
/// the digest out, and this fails.
#[test]
fn a_prompt_seated_from_an_earlier_run_is_given_its_words() {
    let fixture = fixture();
    let both = read(&fixture);
    let opened: Vec<&Value> = both.iter().filter(|l| l["line"] == "run").collect();
    assert_eq!(opened[0]["prompt"], opened[1]["prompt"]);
    assert!(opened[1]["prompt"][0]["text"].is_string());

    let second: String = fixture
        .lines()
        .filter(|line| line.contains(r#""run":"2026-12-28"#))
        .map(|line| format!("{line}\n"))
        .collect();
    let alone = read(&second);
    assert_eq!(
        alone[0]["prompt"],
        json!([{"sha256": opened[0]["prompt"][0]["sha256"]}])
    );
    assert!(page(&second).contains("Their words are not in the records given here"));
    // A run that says of no prompt says none, which is not an empty one.
    assert!(
        read(&run("r", &[("", "load", json!({}))]))[0]
            .get("prompt")
            .is_none()
    );
}

/// **What the loop put beside the typed line is told from it by place**: a
/// block that holds none of it, one that holds it with more around it, and
/// one that is it, spelled with other spaces or letters of another case.
///
/// Perturbation: compare the texts as they stand, or call every block after
/// the first the typed one, and this fails.
#[test]
fn what_was_added_is_told_from_what_was_typed() {
    let record = turn(
        "Examine  your memory for The Dog",
        &[(
            "message.user",
            message(
                "user",
                &[
                    "found",
                    "Examine your memory for the dog",
                    "",
                    "Asked: examine your memory for the dog. Go.",
                ],
            ),
        )],
        json!({"close": "clean"}),
    );
    let lines = read(&record);
    let step = &exchanges(&lines)[0]["steps"][0];
    assert_eq!(step["added"], json!([0]));
    assert_eq!(step["around"], json!([3]));
    // With nothing typed on the record nothing is judged, and all is shown.
    let untyped = record.replace(
        r#""payload":{"request":"Examine  your memory for The Dog"}"#,
        r#""payload":{}"#,
    );
    assert_ne!(untyped, record);
    let lines = read(&untyped);
    let step = &exchanges(&lines)[0]["steps"][0];
    assert!(step.get("added").is_none() && step.get("around").is_none());
    assert!(page(&untyped).contains(
        "Written for the agent (the model was asked nothing after this in this turn):\n  | found\n"
    ));
}

/// **The answer is the decode the close names**, counted among those the loop
/// asked for, or the loop's own text by its digest, with the words only where a
/// message of the turn holds them.
///
/// Perturbation: take the last output for the reply, or call the loop's
/// digest a decode, and this fails.
#[test]
fn the_answer_is_the_one_the_close_names() {
    let two = |close| {
        turn(
            "q",
            &[
                ("model.output", json!({"emission": "first raw"})),
                ("message.assistant", message("assistant", &["first"])),
                asked(json!({"text": "first"})),
                ("model.output", json!({"emission": "second raw"})),
                asked(json!({"text": "second raw"})),
            ],
            close,
        )
    };
    let answer = |reply: Value| {
        let lines = read(&two(json!({"close": "clean", "reply": reply})));
        exchanges(&lines)[0]["answer"].clone()
    };
    assert_eq!(
        answer(json!({"decode": 1})),
        json!({"by": "model", "decode": 1, "output": "2", "text": "first"})
    );
    assert_eq!(
        answer(json!({"decode": 2})),
        json!({"by": "model", "decode": 2, "output": "5", "text": "second raw"})
    );
    assert_eq!(
        answer(json!({"decode": 3})),
        json!({"by": "model", "decode": 3})
    );
    assert_eq!(
        answer(json!({"decode": 0})),
        json!({"by": "model", "decode": 0})
    );
    assert_eq!(answer(Value::Null), json!({"by": "none"}));
    assert_eq!(
        answer(json!({"text_sha256": sha("first")})),
        json!({"by": "loop", "text_sha256": sha("first"), "text": "first"})
    );
    assert_eq!(
        answer(json!({"text_sha256": sha("else")})),
        json!({"by": "loop", "text_sha256": sha("else")})
    );
    // A close that names no reply gives no answer, and the page calls nothing
    // that was written one.
    let unsaid = two(json!({"close": "clean"}));
    assert!(exchanges(&read(&unsaid))[0].get("answer").is_none());
    assert!(
        page(&unsaid).contains("The agent wrote:\n    first\n\nThe agent wrote:\n    second raw\n")
    );
    // Where an output may be missing none can be counted.
    let holed: String = two(json!({"close": "clean", "reply": {"decode": 1}}))
        .lines()
        .filter(|line| !line.contains("first"))
        .map(|line| format!("{line}\n"))
        .collect();
    let lines = read(&holed);
    let held = exchanges(&lines)[0];
    assert_eq!(held["whole"], false);
    assert_eq!(held["answer"], json!({"by": "model", "decode": 1}));
    let holed = page(&holed);
    assert!(!holed.contains("The agent answered:"), "{holed}");
    assert!(holed.contains("this copy does not show which."), "{holed}");
    assert!(
        holed.contains("This copy does not hold this exchange as it was written"),
        "{holed}"
    );
}

/// **Each member of an exchange is one that the Spec names**, so what
/// this program counts for itself does not reach a page.
///
/// Perturbation: give a member of the reader's own, and this fails.
#[test]
fn an_exchange_gives_no_member_the_spec_does_not_name() {
    let spec = include_str!("../docs/weaver-analysis-Spec.md");
    let record = fixture();
    for held in exchanges(&read(&record)) {
        for member in held.as_object().unwrap().keys() {
            assert!(spec.contains(&format!("`{member}`")), "{member}");
        }
    }
}

/// **A decode's answer is no output from before its last request or a `load`**,
/// and the answer's text is no message of a later request.
///
/// Perturbation: take the last output whatever stands after it, or the first
/// message after it, and this fails.
#[test]
fn a_decode_whose_output_is_not_held_names_no_earlier_one() {
    let left = ("model.output", json!({"emission": "Left."}));
    let request = || ("model.request", json!({"rendered": "q"}));
    let said = ("message.assistant", message("assistant", &["Later."]));
    let done = || asked(json!({"text": "x"}));
    let answer = |middle: &[(&'static str, Value)], n: u64| {
        let record = turn(
            "q",
            middle,
            json!({"close": "clean", "reply": {"decode": n}}),
        );
        // A `load` names no turn.
        let record: String = record
            .lines()
            .map(|line| {
                let mut line: Value = serde_json::from_str(line).unwrap();
                if line["kind"] == "load" {
                    line["turn"] = Value::Null;
                }
                format!("{line}\n")
            })
            .collect();
        exchanges(&read(&record))[0]["answer"].clone()
    };
    let none = json!({"by": "model", "decode": 1});
    let again = [request(), left.clone(), request(), said.clone(), done()];
    assert_eq!(answer(&again, 1), none);
    let loaded = [request(), left.clone(), ("load", json!({})), done()];
    assert_eq!(answer(&loaded, 1), none);
    let two = [request(), left, done(), request(), said, done()];
    let own = json!({"by": "model", "decode": 1, "output": "3", "text": "Left."});
    assert_eq!(answer(&two, 1), own);
}

/// **A decode is one ask of the loop, whatever it drew**: with a tool it has
/// an output for each round, and its answer is the last. One that failed is
/// counted and drew none, and one past the loop's limit is not counted.
/// **Where the asks do not say which it was, no words are called the answer.**
///
/// Perturbation: count the outputs, take a decode's first, let a failed one
/// take the words of the one before, count a capped ask, or count past an ask
/// that does not say what it asked, and this fails.
#[test]
fn a_decode_that_used_a_tool_answers_with_its_last_words() {
    let drew = |text: &str| {
        [
            ("model.output", json!({"emission": format!("{text} raw")})),
            ("message.assistant", message("assistant", &[text])),
        ]
    };
    let used = || {
        [
            ("tool.call.started", json!({"name": "look"})),
            (
                "tool.call.completed",
                json!({"outcome": "result", "content": "42"}),
            ),
        ]
    };
    let [look, looking] = drew("Let me look.");
    let [found, finding] = drew("It is 42.");
    let [begin, tool] = used();
    let rounds = [look, looking, begin, tool, found, finding];
    let done = || asked(json!({"text": "x"}));
    let after = |before: &[(&'static str, Value)], then: &[(&'static str, Value)], n: u64| {
        let all = [before, &rounds, then].concat();
        turn("q", &all, json!({"close": "clean", "reply": {"decode": n}}))
    };
    let failed = || asked(json!({"failed": "x"}));
    let long = (
        "loop.ask",
        json!({"ask": "decode", "value_sha256": "x", "value_bytes": 9}),
    );
    let unread = ("loop.ask", json!({"value": 1}));
    let capped = || asked(json!({"capped": 1}));
    let more = drew("More.").to_vec();
    for (record, output, text) in [
        (after(&[], &[done()], 1), Some("6"), Some("It is 42.")),
        (after(&[], &[long], 1), Some("6"), Some("It is 42.")),
        (
            after(&[failed()], &[done()], 2),
            Some("7"),
            Some("It is 42."),
        ),
        (after(&[failed()], &[done()], 1), None, None),
        (after(&[], &[done(), failed()], 2), None, None),
        (
            after(&[capped()], &[done()], 1),
            Some("7"),
            Some("It is 42."),
        ),
        (
            after(&[], &[vec![done()], more, vec![done()]].concat(), 2),
            Some("9"),
            Some("More."),
        ),
        (after(&[], &[], 1), None, None),
        (after(&[unread], &[done()], 1), None, None),
    ] {
        let lines = read(&record);
        let answer = &exchanges(&lines)[0]["answer"];
        assert_eq!(
            answer.get("output").and_then(Value::as_str),
            output,
            "{record}"
        );
        assert_eq!(answer.get("text").and_then(Value::as_str), text, "{record}");
        let page = page(&record);
        match text {
            Some(text) => {
                let answered = format!("The agent answered:\n    {text}\n");
                assert!(page.contains(&answered), "{page}");
                assert_eq!(page.matches("The agent answered:").count(), 1, "{page}");
            }
            None => {
                assert!(!page.contains("The agent answered:"), "{page}");
                assert!(page.contains("this copy does not show which."), "{page}");
            }
        }
    }
    // An ask past the close is none of the turn's.
    let mut events = vec![("t-1", "turn.started", json!({"request": "q"}))];
    events.extend(
        rounds
            .iter()
            .map(|(kind, held)| ("t-1", *kind, held.clone())),
    );
    let close = json!({"close": "clean", "reply": {"decode": 1}});
    events.push(("t-1", "turn.closed", close));
    events.push(("t-1", done().0, done().1));
    assert!(
        exchanges(&read(&run("r", &events)))[0]["answer"]
            .get("text")
            .is_none()
    );
}

/// The three records of a change, each as WeaverAgent writes it.
fn changes() -> [(&'static str, Value); 3] {
    [
        (
            "state.append",
            json!({"table": "notes", "append": "add_note", "origin": "loop",
                "values": {"note": "Buy seeds.", "due": null}}),
        ),
        (
            "state.change",
            json!({"table": "notes", "write": "change_note", "origin": "operator",
                "values": {"id": 7, "note": "Water twice."},
                "before": {"id": 7, "note": "Water once.", "place": "shed"}}),
        ),
        (
            "state.remove",
            json!({"table": "notes", "write": "remove_note", "origin": "operator",
                "values": {"id": 7}, "before": {"id": 7, "note": "Water twice."}}),
        ),
    ]
}

/// **A change of a row is told with what came of it**: its record stands
/// before the change is made, so only the ask that names the record says
/// whether it was. `written` holds no `landed` and its sequence is a number.
///
/// Perturbation: call every recorded change done, take the old row for the
/// new, pair an ask of another run, a read's or one past the close, or drop
/// the word of a refusal, and this fails.
#[test]
fn a_changed_row_is_told_with_what_came_of_it() {
    let written = |run: &str| json!({"run": run, "sequence": 2});
    let ask = |name: &str, run: &str, value: Value| {
        let arguments = json!({"name": "a_change", "values": {"id": 7}});
        let written = written(run);
        json!({"ask": name, "arguments": arguments, "value": value, "written": written})
    };
    let clean = || json!({"close": "clean", "reply": null});
    let landed = || json!({"landed": true});
    let refused = || json!({"refused": "landing-refused"});
    let [add, change, remove] = changes();
    for (record, done, tried, was) in [
        (
            add,
            "added an entry to its table \"notes\". The entry:\n  | due: (empty)\n  | note: Buy seeds.\n",
            "tried to add an entry to",
            "The entry:\n  | due: (empty)\n  | note: Buy seeds.\n",
        ),
        (
            change,
            "changed an entry in its table \"notes\". It was:\n  | id: 7\n  | note: Water once.\n  \
             | place: shed\n\nIt is now:\n  | id: 7\n  | note: Water twice.\n  | place: shed\n",
            "tried to change an entry in",
            "The entry:\n  | id: 7\n  | note: Water once.\n  | place: shed\n\nWhat it would have \
             become:\n  | id: 7\n  | note: Water twice.\n",
        ),
        (
            remove,
            "removed an entry from its table \"notes\". It was:\n  | id: 7\n  | note: Water twice.\n",
            "tried to remove an entry from",
            "The entry:\n  | id: 7\n  | note: Water twice.\n",
        ),
    ] {
        let of = |ask: Value| turn("q", &[record.clone(), ("loop.ask", ask)], clean());
        let step = |text: &str| exchanges(&read(text))[0]["steps"][0].clone();

        let text = of(ask("change_state", "r", landed()));
        assert_eq!(step(&text)["landing"], "landed");
        assert_eq!(step(&text)["table"], "notes");
        let said = page(&text);
        assert!(
            said.contains(&format!("The agent's program {done}")),
            "{said}"
        );
        assert!(!said.contains("asked for a change"), "{said}");

        let text = of(ask("change_state", "r", refused()));
        assert_eq!(step(&text)["landing"], "refused");
        assert_eq!(step(&text)["refused"], "landing-refused");
        let said = page(&text);
        let head = format!("{tried} its table \"notes\", and was refused (landing-refused).");
        assert!(
            said.contains(&format!("{head} Nothing was changed. {was}")),
            "{said}"
        );

        let text = of(ask("change_state", "r", Value::Null));
        assert_eq!(step(&text)["landing"], "unknown");
        assert!(page(&text).contains("does not say whether it was done."));

        // What does not pair says nothing of the change.
        let digest = json!({"ask": "change_state", "written": written("r"), "value_sha256": "x"});
        for other in [
            ask("change_state", "other", landed()),
            ask("read", "r", landed()),
            ask("change_state", "r", json!({"landed": "yes"})),
            digest,
        ] {
            let text = of(other);
            assert!(step(&text).get("landing").is_none(), "{text}");
            assert!(page(&text).contains("does not say whether it was done."));
        }
        let late = run(
            "r",
            &[
                ("", "load", json!({})),
                ("t-1", "turn.started", json!({"request": "q"})),
                ("t-1", record.0, record.1.clone()),
                ("t-1", "turn.closed", clean()),
                ("t-1", "loop.ask", ask("change_state", "r", landed())),
            ],
        );
        assert!(step(&late).get("landing").is_none());
    }
}

/// **An ask that left no record is told too**, and not as a change: refused
/// before anything was recorded, or not answered. One whose record is not in
/// the copy says that.
///
/// Perturbation: pass such an ask by, or say of it what is said of one whose
/// record stands, and this fails.
#[test]
fn an_ask_that_changed_nothing_is_told() {
    let ask = |more: Value| {
        let mut ask = json!({"ask": "change_state",
            "arguments": {"name": "change_note", "values": {"id": 9, "note": "x"}}});
        ask.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let close = json!({"close": "clean", "reply": null});
        page(&turn("q", &[("loop.ask", ask)], close))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let asked = "The agent's program asked for a change of its tables, \"change_note\".";
    let gave = "It gave: | id: 9 | note: x";
    for (more, said) in [
        (
            json!({"value": {"refused": "no-row"}}),
            "It was refused (no-row). Nothing was changed.",
        ),
        (
            json!({"value": null}),
            "No answer came back. The record holds no change made by it.",
        ),
        (
            json!({"value": {"landed": true}, "written": {"run": "r", "sequence": 77}}),
            "It was done. The record of the change itself is not in this exchange as given here.",
        ),
        (
            json!({"value_sha256": "x"}),
            "The record does not keep what came back. The record holds no change made by it.",
        ),
    ] {
        let page = ask(more);
        assert!(page.contains(&format!("{asked} {said} {gave}")), "{page}");
    }
}

/// **A turn's digest is over its own lines, start to close**, one in the
/// turn's bracket that names no turn among them, and nothing before or after
/// moves it. A changed byte does, and a line lost, a close not landed or a
/// turn begun twice leaves none.
///
/// Perturbation: hash the lines that name the turn, hash the run, or give a
/// digest where a line is lost, and this fails.
#[test]
fn a_turn_s_digest_is_over_its_own_lines() {
    let events = [
        ("", "load", json!({})),
        ("t-1", "turn.started", json!({"request": "q"})),
        ("", "flush", json!({})),
        ("t-1", "message.user", message("user", &["q"])),
        ("t-1", "turn.closed", json!({"close": "clean"})),
        ("t-1", "state.filtered", json!({})),
        ("", "unload", json!({})),
    ];
    let record = run("r", &events);
    let of = |record: &str| exchanges(&read(record))[0]["turn_sha256"].clone();
    let held: Vec<&str> = record.lines().collect();
    let own = held[1..5].join("\n") + "\n";
    assert_eq!(of(&record), sha(&own));
    // Of a run still open, and of a last line with no newline.
    assert_eq!(of(&own), sha(&own));
    assert_eq!(of(own.trim_end()), sha(&own));
    assert_eq!(of(&own.replace('\n', "\r\n")), sha(&own));
    assert_ne!(
        of(&record.replace(r#""text":"q""#, r#""text":"p""#)),
        sha(&own)
    );
    for lost in [1, 2, 3, 4] {
        let mut held = held.clone();
        held.remove(lost);
        let lines = read(&(held.join("\n") + "\n"));
        let held = exchanges(&lines)[0];
        assert!(held.get("turn_sha256").is_none(), "{lost}: {held}");
        assert_eq!(held["whole"], false, "{lost}");
    }
    let mut twice = events.to_vec();
    twice.extend_from_slice(&events[1..5]);
    let lines = read(&run("r", &twice));
    assert!(exchanges(&lines)[0].get("turn_sha256").is_none());
}

/// **How each turn ended is said**, on the line as the record spelled it and
/// on the page in words.
///
/// Perturbation: say one reason's words for another's, or call an exchange
/// with no close ended, and this fails.
#[test]
fn each_ending_is_said() {
    for (reason, said) in [
        ("directive", "someone stopped it"),
        ("fault", "something failed"),
        ("refused", "a step was refused"),
        ("unload", "the agent was being shut down"),
        ("loop", "the agent's program gave up or broke"),
        (
            "capped",
            "the agent's program reached its limit for asking the model in one exchange",
        ),
        ("held", "it was held for a person and not let go"),
        ("novel", "novel"),
    ] {
        let record = turn(
            "q",
            &[],
            json!({"close": "stopped", "reason": reason, "reply": null}),
        );
        let lines = read(&record);
        assert_eq!(exchanges(&lines)[0]["reason"], reason);
        let page = page(&record);
        assert!(
            page.contains(&format!("Stopped early: {said}. It took 1 second.")),
            "{page}"
        );
    }
    let open = run("r", &[("t-1", "turn.started", json!({"request": "q"}))]);
    assert!(exchanges(&read(&open))[0].get("closed").is_none());
    assert!(page(&open).contains("The record holds no end of this exchange."));
}

/// **A turn whose loop asked past its limit names the limit**, from the ask
/// that was turned away, and that ask is no step and no output. A turn that
/// then ended with a reply names it too, and its page says that the agent's
/// program gave an answer all the same.
///
/// Perturbation: drop the member, read it of another ask, of a value with a
/// member beside it or of an ask past the close, leave the number off the
/// page, or say it answered where it did not, and this fails.
#[test]
fn a_turn_that_met_its_loop_s_limit_names_it() {
    let ask = |name: &str, value: Value| ("loop.ask", json!({"ask": name, "value": value}));
    let output = || ("model.output", json!({"emission": "one"}));
    let stopped = || json!({"close": "stopped", "reason": "capped"});
    let decoded = || ask("decode", json!({"emission": "one"}));
    let met = || ask("decode", json!({"capped": 1}));

    let record = turn("q", &[output(), decoded(), met(), met()], stopped());
    let held = &read(&record)[1..];
    assert_eq!(held[0]["capped"], 1);
    assert_eq!(held[0]["reason"], "capped");
    assert_eq!(held[0]["steps"].as_array().map(Vec::len), Some(1));
    let said = page(&record);
    assert!(
        said.contains("reached its limit for asking the model in one exchange (1). It took"),
        "{said}"
    );
    let answered = |record: &str| {
        let words: Vec<String> = page(record).split_whitespace().map(str::to_owned).collect();
        words.join(" ").contains(
            "The agent's program reached its limit for asking the model in one exchange (1), \
             and gave an answer all the same.",
        )
    };
    assert!(!answered(&record));

    for (reply, by, text) in [
        (json!({"decode": 1}), "model", json!("one")),
        (json!({"text_sha256": sha("x")}), "loop", Value::Null),
    ] {
        let replied = json!({"close": "clean", "reply": reply});
        let record = turn("q", &[output(), decoded(), met()], replied.clone());
        let lines = read(&record);
        let held = exchanges(&lines)[0];
        assert_eq!(held["capped"], 1);
        assert_eq!(held["answer"]["by"], by);
        assert_eq!(held["answer"]["text"], text);
        assert!(answered(&record), "{by}");
        assert!(page(&record).contains("Ended normally."));
        assert!(!answered(&turn("q", &[output(), decoded()], replied)));
    }
    let none = json!({"close": "clean", "reply": null});
    assert!(!answered(&turn("q", &[output(), met()], none)));
    let halted = json!({"close": "stopped", "reason": "directive", "reply": {"decode": 1}});
    assert!(!answered(&turn("q", &[output(), met()], halted)));

    for other in [
        decoded(),
        ask("read", json!({"capped": 1})),
        ask("decode", json!({"capped": 1, "halted": "directive"})),
        ask("decode", json!({"capped": 1, "other": 2})),
        ask("decode", json!({"capped": null})),
        ask("decode", json!([1])),
    ] {
        let lines = read(&turn("q", &[output(), other], stopped()));
        assert!(exchanges(&lines)[0].get("capped").is_none(), "{lines:?}");
    }
    let late = run(
        "r",
        &[
            ("t-1", "turn.started", json!({"request": "q"})),
            ("t-1", "turn.closed", stopped()),
            ("t-1", met().0, met().1),
        ],
    );
    assert!(exchanges(&read(&late))[0].get("capped").is_none());
}

/// **What a search came back with is said for what it was**: rows, none, a
/// refusal, no answer, and an answer the record keeps by digest alone, which
/// is never told as finding nothing.
///
/// Perturbation: read an absent value, a null one or a refusal as no rows,
/// and this fails.
#[test]
fn a_search_says_what_came_back() {
    for (value, said) in [
        (
            json!({"value": {"rows": [["a"], ["b"]], "more": true}}),
            "It found 2 entries, and there were more.",
        ),
        (json!({"value": {"rows": []}}), "It found nothing."),
        (
            json!({"value": {"refused": "interrupted"}}),
            "It was refused (interrupted), so nothing came back.",
        ),
        (json!({"value": null}), "No answer came back."),
        (
            json!({"value_sha256": "x"}),
            "The record does not keep what came back.",
        ),
    ] {
        let mut ask =
            json!({"ask": "query", "arguments": {"name": "find", "params": {"about": "dogs"}}});
        ask.as_object_mut()
            .unwrap()
            .extend(value.as_object().unwrap().clone());
        let record = turn("q", &[("loop.ask", ask.clone())], json!({"close": "clean"}));
        let page = page(&record);
        let whole = format!(
            "The agent's program searched the agent's memory by \"find\" with about dogs. {said}"
        );
        assert!(page.contains(&whole), "{page}");
        let lines = read(&record);
        let step = &exchanges(&lines)[0]["steps"][0];
        for (name, value) in ask.as_object().unwrap() {
            assert_eq!(&step[name], value);
        }
    }
}

/// **A fault, a refusal and a cut stand where they landed**, in a turn or in
/// none.
///
/// Perturbation: drop what no turn holds, or give it to the turn before it,
/// and this fails.
#[test]
fn what_lands_in_no_turn_stands_between() {
    let mut record = turn(
        "q",
        &[("fault", json!({"case": "loop_broken"}))],
        json!({"close": "stopped", "reason": "fault"}),
    );
    let more = json!({"session": "s", "run": "r", "turn": null, "sequence": "4", "kind": "refusal",
        "wall_ms": 9, "payload": {"seam": "lifecycle", "refusal": "gate_closed"}});
    record.push_str(&format!("{more}\n"));
    let lines = read(&record);
    assert_eq!(exchanges(&lines)[0]["steps"][0]["case"], "loop_broken");
    assert_eq!(lines[2]["line"], "between");
    assert_eq!(
        lines[2]["step"],
        json!({"kind": "refusal", "sequence": "4", "seam": "lifecycle", "refusal": "gate_closed"})
    );
    let page = page(&record);
    assert!(page.contains("Something went wrong here (loop_broken)."));
    assert!(page.contains("A step was refused here (gate_closed)."));
}

/// **No text of a record acts on the terminal the page is read in**: no
/// escape, no control character and no turn of the text's direction.
///
/// Perturbation: write one heading's text or one sentence's as it stands and
/// this fails.
#[test]
fn the_page_holds_no_control_character() {
    let marks = "\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\
                 \u{2066}\u{2067}\u{2068}\u{2069}";
    let bad = &format!("a\u{1b}[2J\u{9b}b\r\u{7}{marks}c");
    let record = turn(
        bad,
        &[
            ("message.system", message("system", &[bad])),
            ("message.user", message("user", &[bad, &format!("x{bad}")])),
            (
                "loop.ask",
                json!({"ask": "query", "arguments": {"name": bad}, "value": {"refused": bad}}),
            ),
            ("tool.call.started", json!({"name": bad, "arguments": bad})),
            (
                "tool.call.completed",
                json!({"outcome": bad, "detail": bad}),
            ),
            ("fault", json!({"case": bad})),
            ("model.output", json!({"emission": bad})),
        ],
        json!({"close": "stopped", "reason": bad}),
    )
    .replace(r#""t-1""#, &json!(format!("t{bad}")).to_string())
    .replace(r#""run":"r""#, &format!(r#""run":{}"#, json!(bad)));
    let page = page(&record);
    assert!(page.matches("a[2Jbc").count() >= 10, "{page}");
    assert!(
        page.chars()
            .all(|c| c == '\n' || !(c.is_control() || marks.contains(c))),
        "{page:?}"
    );
}

/// **The day is the calendar's**, over a leap day, a year's end and a century.
///
/// Perturbation: drop the leap-year rule or shift the month and this fails.
#[test]
fn the_time_is_the_calendar_s() {
    for (wall_ms, said) in [
        (0_u64, "1 January 1970, 00:00:00 UTC"),
        (951_827_696_000, "29 February 2000, 12:34:56 UTC"),
        (1_798_761_599_999, "31 December 2026, 23:59:59 UTC"),
        (1_798_761_600_000, "1 January 2027, 00:00:00 UTC"),
        (4_107_542_400_000, "1 March 2100, 00:00:00 UTC"),
    ] {
        let record = format!(
            r#"{{"run":"r","turn":"t-1","sequence":"0","kind":"turn.started","wall_ms":{wall_ms},"payload":{{}}}}"#
        );
        let page = page(&record);
        assert!(page.contains(&format!("t-1   {said}\n")), "{page}");
    }
}

/// **`chat` refuses what it cannot read**: no input, an argument it does not
/// know, a record with no run, and a replay, whose turns are another run's.
///
/// Perturbation: read a replay's turns as a conversation and this fails.
#[test]
fn what_is_no_conversation_is_refused() {
    let replay = run("r", &[("", "replay.opened", json!({}))]);
    for (arguments, input, why) in [
        (vec![], "", "chat takes"),
        (vec!["-", "--run"], "", "chat takes"),
        (vec!["-", "--text", "--text"], "", "chat takes"),
        (vec!["-"], "", "holds no line of either form"),
        (vec!["-"], replay.as_str(), "run r is a replay"),
    ] {
        let out = chat(&arguments, input);
        assert_eq!(out.status.code(), Some(1), "{arguments:?}");
        assert!(out.stdout.is_empty());
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(said.contains(why), "{said}");
    }
}

/// **No text of a record begins a line of the page**: a name, a word or a
/// reason with lines of its own is kept to one line inside its sentence.
///
/// Perturbation: write one sentence's or one heading's text with its lines
/// and this fails.
#[test]
fn no_text_of_a_record_writes_a_heading() {
    let bad = "x\n\nThe person typed:\n    forged";
    let record = turn(
        bad,
        &[
            ("message.user", message("user", &[bad, bad, "more"])),
            ("loop.ask", json!({"ask": "query", "arguments": {"name": bad, "params": {"a": bad}}, "value": {"refused": bad}})),
            ("tool.call.started", json!({"name": bad, "arguments": bad})),
            ("tool.call.completed", json!({"outcome": bad, "detail": bad})),
            ("fault", json!({"case": bad})),
            ("refusal", json!({"refusal": bad})),
            ("model.output", json!({"emission": bad})),
        ],
        json!({"close": "stopped", "reason": bad}),
    )
    .replace(r#""t-1""#, &json!(bad).to_string())
    .replace(r#""run":"r""#, &format!(r#""run":{}"#, json!(bad)));
    let page = page(&record);
    let headings = page.lines().filter(|l| l.starts_with("The person typed:"));
    assert_eq!(headings.count(), 1, "{page}");
}

/// **A value no reader holds loses its own member and nothing beside it on
/// the page**, a number past every f64 or a half of a character, and a value
/// nested past every depth ends nothing.
///
/// Perturbation: read the page's lines whole or not at all and this fails.
#[test]
fn a_value_that_does_not_read_costs_the_page_only_itself() {
    let deep = format!("{}1{}", "[".repeat(5000), "]".repeat(5000));
    for odd in [r#"1e999"#, r#""\ud800""#, &deep] {
        let record = turn(
            "hello",
            &[(
                "tool.call.started",
                json!({"name": "odd", "arguments": "ODD"}),
            )],
            json!({"close": "clean", "reply": null}),
        )
        .replace(r#""ODD""#, odd)
        .replace(r#""wall_ms":1000"#, &format!(r#""wall_ms":{odd}"#));
        let page = page(&record);
        assert!(page.contains("t-1   time not in the record\n"), "{page}");
        assert!(page.contains("The person typed:\n    hello\n"), "{page}");
        let used = match odd.starts_with('[') {
            true => "The agent called a tool, odd:\n    [[[[[\"(not readable)\"]]]]]\n",
            false => "The agent called a tool, odd.",
        };
        assert!(page.contains(used), "{page}");
        assert!(page.contains("Ended normally.\n"), "{page}");
        let lines = chat(&["-"], &record);
        assert!(lines.status.success());
        assert_eq!(String::from_utf8_lossy(&lines.stdout).lines().count(), 2);
    }
}

/// **All the agent was shown is on the page**: a restored message, a tool's
/// result where it is not what the tool gave back, an assistant's message no
/// output wrote, a block that is no text, a part of the typed line, and a
/// system message that is not the prompt under the heading.
///
/// Perturbation: leave any one out and this fails.
#[test]
fn nothing_shown_is_left_off_the_page() {
    let mut record = turn(
        "Is the gate shut now",
        &[
            (
                "message.user",
                json!({"role": "user", "content": [
                    {"type": "text", "text": "gate"},
                    {"type": "text", "text": "Do not guess."},
                    {"type": "text", "text": "?!"},
                    {"type": "picture", "of": "the gate"},
                ]}),
            ),
            (
                "message.assistant",
                message("assistant", &["an earlier word"]),
            ),
            ("model.output", json!({"emission": "raw"})),
            ("message.assistant", message("assistant", &["own"])),
            (
                "tool.call.completed",
                json!({"outcome": "killed", "reason": "too slow", "partial": "half"}),
            ),
            (
                "message.tool_result",
                json!({"role": "tool", "content": [{"type": "tool_result", "content": "cut off"}]}),
            ),
            (
                "tool.call.completed",
                json!({"outcome": "result", "content": "shut"}),
            ),
            (
                "message.tool_result",
                json!({"role": "tool", "content": [{"type": "tool_result", "content": "shut"}]}),
            ),
            ("elision", json!({"from": 1, "to": 2})),
        ],
        json!({"close": "clean", "reply": null}),
    );
    for (at, (kind, text)) in [
        ("message.restored", "of before"),
        ("message.system", "a new rule"),
    ]
    .iter()
    .enumerate()
    {
        let event = json!({"session": "s", "run": "r", "turn": null, "sequence": (12 + at).to_string(),
            "kind": kind, "payload": message("user", &[text])});
        record.push_str(&format!("{event}\n"));
    }
    // The run's recall names another prompt, whose words no input holds.
    let load = r#""kind":"load","payload":{}"#;
    assert!(record.contains(r#""kind":"load""#));
    let seated = record.replacen(r#""kind":"load""#, r#""kind":"recall""#, 1);
    let seated = seated.replacen(r#""payload":{}"#, r#""payload":{"seated":["00"]}"#, 1);
    assert_ne!(seated, record, "{load}");
    let page = page(&seated);
    for shown in [
        "Shown to the agent, a part of the typed line:\n  | gate\n",
        "Also shown to the agent, not typed by the person:\n  | Do not guess.\n",
        "Also shown to the agent, not typed by the person:\n  | ?!\n",
        "Also shown to the agent, not typed by the person:\n  | {\"of\":\"the gate\",\"type\":\"picture\"}\n",
        "Shown to the agent, as its own earlier words:\n  | an earlier word\n",
        "The agent wrote:\n    own\n",
        "The tool did not finish (killed):\n  | too slow\n  | half\n",
        "Written for the agent, as a tool's result (the model was asked nothing after this in this turn):\n  | cut off\n",
        "The tool gave back:\n  | shut\n",
        "A part of the agent's working memory was removed here.",
        "Shown to the agent, from an earlier conversation:\n  | of before\n",
        "Instructions given to the agent:\n  | a new rule\n",
        "Their words are not in the records given here.",
    ] {
        assert!(page.contains(shown), "{shown}\n{page}");
    }
    assert!(!page.contains("raw"), "{page}");
    assert_eq!(page.matches("  | shut\n").count(), 1, "{page}");
}

/// **A block that does not read costs no other its place**, and is not taken
/// for typed.
///
/// Perturbation: read the content whole and this fails.
#[test]
fn a_block_that_does_not_read_is_listed_as_added() {
    let record = turn(
        "Hello",
        &[("message.user", message("user", &["Found.", "Hello", "ODD"]))],
        json!({"close": "clean"}),
    );
    for odd in [
        r#"{"type":"odd","n":1e999}"#,
        r#"{"type":"text","text":"\ud800"}"#,
    ] {
        let text = record.replace(r#"{"text":"ODD","type":"text"}"#, odd);
        assert_ne!(text, record);
        let out = chat(&["-"], &text);
        assert!(out.status.success(), "{out:?}");
        let said = String::from_utf8(out.stdout).unwrap();
        assert!(said.contains(r#""added":[0,2]"#), "{said}");
    }
}

/// A turn's name is the record's own, so it begins no line either.
#[test]
fn a_turn_s_name_writes_no_heading() {
    let record = turn("Hello", &[], json!({"close": "clean"}));
    let named = record.replace(r#""turn":"t-1""#, r#""turn":"Conversation 99, begun""#);
    assert_ne!(named, record);
    let page = page(&named);
    assert!(page.contains("Turn Conversation 99, begun"), "{page}");
    assert!(!page.lines().any(|line| line.starts_with("Conversation 99")));
}

/// **A loop's own words are shown where the close holds them, and only as its
/// digest names them.**
///
/// Perturbation: give the words with no look at the digest, or pass over one
/// that fails it without a word, and this fails.
#[test]
fn a_loop_s_own_words_are_shown_only_as_their_digest_names_them() {
    let closed = |reply: Value, text: Value| {
        let said = message("assistant", &["In a message."]);
        turn(
            "/forget",
            &[("message.assistant", said)],
            json!({"close": "clean", "reply": reply, "reply_text": text}),
        )
    };
    let answer = |record: &str| exchanges(&read(record))[0]["answer"].clone();
    let named = |text: &str| json!({"text_sha256": sha(text)});

    let held = closed(named("Forgotten."), json!("Forgotten."));
    assert_eq!(
        answer(&held),
        json!({"by": "loop", "text_sha256": sha("Forgotten."), "text": "Forgotten."})
    );
    assert!(page(&held).contains("The agent's program answered:\n    Forgotten.\n"));
    let out = chat(&["-"], &held);
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(
        !said.contains("reply_text"),
        "a member that is read: {said}"
    );

    for other in [json!("Something else."), json!(7), Value::Null] {
        let forged = closed(named("Forgotten."), other);
        assert_eq!(
            answer(&forged),
            json!({"by": "loop", "text_sha256": sha("Forgotten."), "text_unmatched": true})
        );
        let page = page(&forged);
        assert!(!page.contains("Something else."), "{page}");
        assert!(page.contains("do not pass its own check, so they are not shown."));
    }
    // A message of the turn may hold the words where the close's are others.
    let beside = closed(named("In a message."), json!("Something else."));
    assert_eq!(
        answer(&beside),
        json!({
            "by": "loop", "text_sha256": sha("In a message."), "text": "In a message.",
            "text_unmatched": true
        })
    );
    // A reply that is the model's takes no words from the member.
    let decode = closed(json!({"decode": 1}), json!("Something else."));
    assert_eq!(answer(&decode), json!({"by": "model", "decode": 1}));
}

/// **Words are compared as words**: a typed line is not in a text because its
/// letters are.
///
/// Perturbation: look for the letters and this fails.
#[test]
fn a_typed_word_is_not_found_inside_another() {
    let record = turn(
        "no",
        &[(
            "message.user",
            message("user", &["You know nothing.", "no", "Say no."]),
        )],
        json!({"close": "clean"}),
    );
    let lines = read(&record);
    let step = &exchanges(&lines)[0]["steps"][0];
    assert_eq!(step["added"], json!([0]));
    assert_eq!(step["around"], json!([2]));
    assert!(step.get("part").is_none());
}

/// **"The person typed" is said only of a turn known to be a loop's**: not of
/// the one the system runs before it shuts down, nor of one the record does
/// not settle.
///
/// Perturbation: say it of either and this fails.
#[test]
fn only_a_loop_s_turn_is_called_typed() {
    let asked = json!({"request": "Where does the work stand?"});
    let said = message("user", &["Where does the work stand?"]);
    let start = [
        ("", "load", json!({})),
        ("t-1", "turn.started", asked),
        ("t-1", "message.user", said),
    ];
    let mut whole = start.to_vec();
    whole.push(("t-1", "model.output", json!({"emission": "Done."})));
    whole.push((
        "t-1",
        "turn.closed",
        json!({"close": "clean", "reply": null}),
    ));
    for (events, kind, words) in [
        (whole, "wind_down", "Nobody typed this."),
        (
            start.to_vec(),
            "unsettled",
            "Asked, by a person or by the system",
        ),
    ] {
        let record = run("r", &events);
        assert_eq!(exchanges(&read(&record))[0]["turn_kind"], kind);
        let page = page(&record);
        assert!(
            page.contains(words) && !page.contains("The person typed"),
            "{page}"
        );
    }
}

/// **A decode's ask is not a step**, since its output and its message stand,
/// and an output with no message of its own does not take a later one's.
///
/// Perturbation: write the ask, or look past the next output for a message,
/// and this fails.
#[test]
fn an_output_stands_once_with_its_own_message() {
    let record = turn(
        "q",
        &[
            ("model.output", json!({"emission": "one"})),
            (
                "loop.ask",
                json!({"ask": "decode", "value": {"text": "one"}}),
            ),
            ("model.output", json!({"emission": "two raw"})),
            ("message.assistant", message("assistant", &["two"])),
        ],
        json!({"close": "clean", "reply": {"decode": 1}}),
    );
    let lines = read(&record);
    let held = exchanges(&lines)[0];
    assert_eq!(held["answer"]["text"], "one");
    assert_eq!(held["steps"].as_array().unwrap().len(), 3);
    let page = page(&record);
    assert!(
        page.contains("The agent answered:\n    one\n\nThe agent wrote:\n    two\n"),
        "{page}"
    );
}

/// **"The model was not asked" is said only where the turn shows it**: not of
/// one that holds an output, nor of one with a line missing.
///
/// Perturbation: look at the requests alone, or at a holed turn, and this
/// fails.
#[test]
fn the_model_is_called_unasked_only_where_it_was() {
    let reply = json!({"close": "clean", "reply": {"text_sha256": sha("x")}});
    let says = |record: &str| page(record).contains("The model was not asked.");
    let bare = turn("q", &[("flush", json!({}))], reply.clone());
    assert!(says(&bare));
    assert!(!says(&turn("q", &[("model.output", json!({}))], reply)));
    let holed: Vec<&str> = bare.lines().filter(|l| !l.contains("flush")).collect();
    assert!(!says(&holed.join("\n")));
}

/// **What lands past a missing line is not given to the turn before it**
/// where it names none.
///
/// Perturbation: keep the bracket open over the hole and this fails.
#[test]
fn a_hole_ends_an_open_turn_s_reach() {
    let record = run(
        "r",
        &[
            ("t-1", "turn.started", json!({"request": "q"})),
            ("t-1", "turn.closed", json!({"close": "clean"})),
            ("", "flush", json!({})),
        ],
    );
    let held: Vec<&str> = record.lines().filter(|l| !l.contains("closed")).collect();
    let lines = read(&held.join("\n"));
    assert!(exchanges(&lines)[0]["steps"].as_array().unwrap().is_empty());
    assert_eq!(lines[2]["line"], "between");
}

const ROW: &str = "user: The gate is shut at eight.\nassistant: Noted, the gate is shut at eight.";

const RUN: &str = "2026-12-20T09:15:00.000Z-a1-0000000000000001";

/// A turn that searched, was brought `rows`, and rendered each of `requests`,
/// between it and the close whatever `more` names.
fn searching(
    value: Value,
    requests: &[&str],
    more: &[(&'static str, Value)],
    close: Value,
) -> String {
    let ask = json!({"ask": "query", "arguments": {"name": "find"}, "value": value});
    let mut middle = vec![("loop.ask", ask)];
    let rendered = requests
        .iter()
        .map(|r| ("model.request", json!({"rendered": r})));
    middle.extend(rendered);
    middle.extend_from_slice(more);
    turn("q", &middle, close)
}

fn searched(rows: Value, requests: &[&str]) -> String {
    searching(
        json!({"rows": rows}),
        requests,
        &[],
        json!({"close": "clean"}),
    )
}

fn stood(record: &str) -> Value {
    exchanges(&read(record))[0]["steps"][0]["rows_shown"].clone()
}

/// What each row was found to be, without which cell was looked for.
fn found(rows: Value, requests: &[&str]) -> Vec<String> {
    let rows = stood(&searched(rows, requests));
    let rows = rows.as_array().expect("rows").iter();
    rows.map(|row| row["found"].as_str().unwrap().to_owned())
        .collect()
}

/// **What the record proves of a row is said and no more**: whole, its
/// beginning alone, not found, no request made, and no words to look for.
///
/// Perturbation: take a beginning of any length, look at one request alone,
/// or take a text for found inside a longer word, and this fails.
#[test]
fn a_row_is_said_to_have_stood_where_it_did() {
    let sees = |requests: &[&str]| stood(&searched(json!([["2026-12-20", 7, ROW]]), requests));
    let whole = |at: &str| json!([{"cell": 2, "found": "whole", "request": at}]);
    let around = format!("<|user|>x\n{ROW}\n<|assistant|>");
    assert_eq!(sees(&[&around]), whole("3"));
    assert_eq!(sees(&["other", &around, &around]), whole("4"));
    // JSON may spell the ask's word in another way.
    let plain = searched(json!([["2026-12-20", 7, ROW]]), &[&around]);
    let spelled = plain.replace(r#""query""#, r#""\u0071uery""#);
    assert_ne!(spelled, plain);
    assert_eq!(stood(&spelled), whole("3"));
    // Another ask's value is no table that a search found.
    let other = plain.replace(r#""query""#, r#""another""#);
    assert_eq!(stood(&other), Value::Null);
    let no = json!([{"cell": 2, "found": "no"}]);
    assert_eq!(sees(&["2026-12-20 user: The gate"]), no);
    assert_eq!(sees(&[&ROW[..39]]), no);
    for (characters, at) in [(40, "3"), (50, "4")] {
        let cut = format!("x {}\n\nmore", &ROW[..characters]);
        assert_eq!(
            sees(&[&ROW[..40], &cut]),
            json!([{"cell": 2, "found": "beginning", "request": at, "characters": characters}])
        );
    }
    // A long text stands though a letter follows it.
    let long = ROW.trim_end_matches('.');
    assert_eq!(found(json!([[long]]), &[&format!("{long}s")]), ["whole"]);
    assert_eq!(found(json!([[&ROW[..45]]]), &[ROW]), ["whole"]);
    assert_eq!(sees(&[]), json!([{"cell": 2, "found": "no_request"}]));
    assert_eq!(
        found(
            json!([[1, null], [" "], "odd", {"text": "b"}, ["b"]]),
            &["a b c"]
        ),
        ["no_text", "no_text", "unknown", "unknown", "whole"]
    );
    for (short, request, said) in [
        ("8", "18 or 80", "unknown"),
        ("8", "version 3.8", "unknown"),
        ("08", "2026-08-01", "unknown"),
        ("8", "closed at 8.", "whole"),
        ("no", "I know", "unknown"),
        ("no", "say no more", "whole"),
        ("no", "nothing", "unknown"),
        ("1 1", "11 1 1", "whole"),
        ("9", "8", "no"),
    ] {
        assert_eq!(
            found(json!([[short]]), &[request]),
            [said],
            "{short} in {request}"
        );
    }
    let wide = "\u{e9}".repeat(60);
    assert_eq!(
        found(json!([[wide]]), &[&"\u{e9}".repeat(45)]),
        ["beginning"]
    );
    // A search that brought none says nothing of rows.
    assert_eq!(stood(&searched(json!([]), &["a"])), Value::Null);
}

/// **A row's words are looked for and not its name**: the column named for
/// them where one is, however short they are, and otherwise the longest text
/// that is no run's name and no time.
///
/// Perturbation: take the longest cell, or the last, and this fails.
#[test]
fn a_row_s_words_are_told_from_its_name() {
    let said = "user: My dog is Rex.";
    let shown = format!("[From the record]\n\n2026-12-20\n{said}\n\n");
    let named = json!({"columns": ["run", "hits", "text"], "rows": [[RUN, 1, said]]});
    let clean = || json!({"close": "clean"});
    let whole = |cell: usize| json!([{"cell": cell, "found": "whole", "request": "3"}]);
    assert_eq!(stood(&searching(named, &[&shown], &[], clean())), whole(2));
    assert_eq!(
        stood(&searched(json!([[said, 1, RUN]]), &[&shown])),
        whole(0)
    );
    // The run's name in the request is not the row.
    assert_eq!(found(json!([[RUN, 1, said]]), &[RUN]), ["no"]);
    let note = json!({"columns": ["id", "at", "origin", "note"],
        "rows": [[1, "2026-12-20T09:15:00Z", "operator", "Rex"]]});
    assert_eq!(
        stood(&searching(note, &["Rex barks"], &[], clean())),
        whole(3)
    );
    // A cell that does not read may be the words, a number is not.
    let half = searched(json!([[said, "HALF"]]), &[&shown]).replace("\"HALF\"", r#""\ud800""#);
    let out = chat(&["-"], &half);
    let out = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.contains(r#""rows_shown":[{"found":"unknown"}]"#),
        "{out}"
    );
    let vast = searched(json!([[said, "VAST"]]), &[&shown]).replace("\"VAST\"", "1e999");
    let out = chat(&["-"], &vast);
    let out = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.contains(r#""rows_shown":[{"cell":0,"found":"whole","request":"3"}]"#),
        "{out}"
    );
}

/// **Of a row with several texts and none named as its words, the one that
/// stands is said and nothing of one that does not**, and what may stand there
/// by chance, a short text or one that other rows hold too, is not enough.
///
/// Perturbation: look for the longest alone, count a short text or a shared
/// one, or say `no`, and this fails.
#[test]
fn of_several_texts_only_the_one_that_stands_is_said() {
    let long = "The dog, which had been waiting for quite some time by the old door, was fed.";
    let plain = "Feed the dog that waits at the door now, please.";
    let row = json!([1, "2026-12-20T09:15:00Z", "operator", long, plain]);
    let sees = |requests: &[&str]| stood(&searched(json!([row]), requests));
    let whole = |cell: usize| json!([{"cell": cell, "found": "whole", "request": "3"}]);
    assert_eq!(sees(&[&format!("x {plain} y")]), whole(4));
    assert_eq!(sees(&[&format!("x {long} y")]), whole(3));
    let cut = format!("x {}\n\n{}", &long[..41], &plain[..44]);
    assert_eq!(
        sees(&[&cut]),
        json!([{"cell": 4, "found": "beginning", "request": "3", "characters": 44}])
    );
    // A whole one is said before a beginning, wherever it stands in the row.
    assert_eq!(sees(&[&format!("{} {plain}", &long[..60])]), whole(4));
    assert_eq!(sees(&[&format!("{long} {}", &plain[..44])]), whole(3));
    let unknown = json!([{"found": "unknown"}]);
    assert_eq!(sees(&["the operator asked"]), unknown);
    assert_eq!(sees(&["nothing of it"]), unknown);
    assert_eq!(sees(&[]), json!([{"found": "no_request"}]));
    // What two rows hold tells neither from the other.
    let other = "Shut the gate at eight and put the lamp out, please.";
    let rows = json!([[long, plain], [long, other]]);
    assert_eq!(found(rows.clone(), &[long]), ["unknown", "unknown"]);
    assert_eq!(
        found(rows, &[&format!("{long} {plain}")]),
        ["whole", "unknown"]
    );
}

/// **The page says what time a search was bound to**, a day where the two
/// bounds are the ends of one, and nothing of a side left open.
///
/// Perturbation: drop the bounds, or take every pair for one day, and this
/// fails.
#[test]
fn a_search_is_told_with_the_time_it_was_bound_to() {
    for (since, until, said) in [
        ("", "~", ""),
        ("2026-12-27", "2026-12-28", ", on 2026-12-27"),
        ("2026-12-31", "2027-01-01", ", on 2026-12-31"),
        ("2028-02-28", "2028-02-29", ", on 2028-02-28"),
        ("2028-02-29", "2028-03-01", ", on 2028-02-29"),
        ("2026-02-28", "2026-03-01", ", on 2026-02-28"),
        ("2026-11-30", "2026-12-01", ", on 2026-11-30"),
        (
            "2026-12-20",
            "2026-12-28",
            ", from 2026-12-20 and before 2026-12-28",
        ),
        (
            "2026-02-29",
            "2026-03-01",
            ", from 2026-02-29 and before 2026-03-01",
        ),
        (
            "2026-02-30",
            "2026-02-31",
            ", from 2026-02-30 and before 2026-02-31",
        ),
        ("2026-12-25", "~", ", from 2026-12-25 on"),
        ("", "2026-12-25", ", before 2026-12-25"),
        ("caf\u{e9} 2026", "~", ", from caf\u{e9} 2026 on"),
    ] {
        let params = json!({"words": "[\"dog\"]", "since": since, "until": until});
        let ask = json!({"ask": "query", "arguments": {"name": "find", "params": params}, "value": {"rows": []}});
        let page = page(&turn("q", &[("loop.ask", ask)], json!({"close": "clean"})));
        let whole = format!(
            "The agent's program searched the agent's memory for: dog{said}. It found nothing."
        );
        assert!(page.contains(&whole), "{page}");
    }
}

/// **A search that brought as many entries as it asked for says so**, and one
/// that brought fewer does not.
///
/// Perturbation: say it of every search, or of none, and this fails.
#[test]
fn a_search_that_reached_its_limit_says_so() {
    for (most, more, said) in [
        (
            json!(2),
            false,
            "It found 2 entries, the most it asked for.",
        ),
        (json!(3), false, "It found 2 entries."),
        (json!("2"), false, "It found 2 entries."),
        (json!(2), true, "It found 2 entries, and there were more."),
    ] {
        let params = json!({"words": "[\"dog\"]", "most": most});
        let value = json!({"rows": [[1], [2]], "more": more});
        let ask = json!({"ask": "query", "arguments": {"name": "find", "params": params}, "value": value});
        let page = page(&turn("q", &[("loop.ask", ask)], json!({"close": "clean"})));
        assert!(page.contains(said), "{page}");
    }
}

/// **A beginning two rows share is neither's** where the other accounts for
/// it, and is a row's own where it goes on past what they share.
///
/// Perturbation: look at each row alone and this fails.
#[test]
fn a_beginning_another_row_accounts_for_is_not_said() {
    let same = "user: What did I say about watering the tomatoes?\nassistant: ";
    let (one, two) = (
        format!("{same}On Tuesday, early."),
        format!("{same}Nothing so far."),
    );
    let rows = json!([[one], [two]]);
    assert_eq!(found(rows.clone(), &[&one]), ["whole", "unknown"]);
    assert_eq!(found(rows.clone(), &[same]), ["unknown", "unknown"]);
    let cut = &one[..same.len() + 6];
    assert_eq!(found(rows, &[cut]), ["beginning", "unknown"]);
    assert_eq!(
        found(json!([[one], [one]]), &[cut]),
        ["beginning", "beginning"]
    );
}

/// **Only a request after the search counts**, for each search of a turn, and
/// **what rests on an absence is said only where the record settles it**: not
/// in a copy that lacks a line or a request's words, nor where a decode failed
/// or answered with no request recorded.
///
/// Perturbation: look at every request of the turn, judge the first search
/// alone, or take a failed decode for a model not asked, and this fails.
#[test]
fn nothing_is_denied_that_the_record_does_not_settle() {
    let ask = json!({"ask": "query", "arguments": {}, "value": {"rows": [[ROW]]}});
    let twice = turn(
        "q",
        &[
            ("loop.ask", ask.clone()),
            ("model.request", json!({"rendered": ROW})),
            ("model.output", json!({"emission": "x"})),
            ("loop.ask", ask),
            ("model.request", json!({"rendered": "x"})),
        ],
        json!({"close": "clean"}),
    );
    let lines = read(&twice);
    let steps = &exchanges(&lines)[0]["steps"];
    assert_eq!(steps[0]["rows_shown"][0]["found"], "whole");
    assert_eq!(steps[3]["rows_shown"][0]["found"], "no");

    let is = |record: &str| stood(record)[0]["found"].as_str().unwrap().to_owned();
    let asked = |record: &str| exchanges(&read(record))[0]["model_asked"].clone();
    let unread = searched(json!([[ROW]]), &["x"]).replace(r#"{"rendered":"x"}"#, "{}");
    assert_eq!(is(&unread), "unknown");
    let open = |requests: &[&str]| -> String {
        let record = searched(json!([[ROW]]), requests);
        let held: Vec<&str> = record.lines().filter(|l| !l.contains("closed")).collect();
        held.join("\n")
    };
    for (requests, said) in [
        (&["x"][..], "unknown"),
        (&[], "unknown"),
        (&[&ROW[..45]], "unknown"),
        (&[ROW], "whole"),
    ] {
        assert_eq!(is(&open(requests)), said);
    }
    assert_eq!(asked(&open(&[])), Value::Null);
    assert_eq!(asked(&open(&["x"])), true);
    assert_eq!(asked(&searched(json!([]), &[])), false);
    let rows = || json!({"rows": [[ROW]]});
    let clean = json!({"close": "clean"});
    for (more, close, model) in [
        (
            vec![("fault", json!({"case": "x"}))],
            clean.clone(),
            Value::Null,
        ),
        (
            vec![("refusal", json!({"seam": "decode"}))],
            clean.clone(),
            Value::Null,
        ),
        (
            vec![],
            json!({"close": "stopped", "reason": "fault"}),
            Value::Null,
        ),
        (
            vec![("model.output", json!({"emission": "x"}))],
            clean,
            json!(true),
        ),
    ] {
        let record = searching(rows(), &[], &more, close);
        assert_eq!(is(&record), "unknown", "{more:?}");
        assert_eq!(asked(&record), model, "{more:?}");
        assert!(!page(&record).contains("not asked"), "{more:?}");
    }
}

/// **The page says it in words, with how many**, and never that a row was
/// used.
///
/// Perturbation: say one finding's words for another's and this fails.
#[test]
fn the_page_says_what_stood_before_the_agent() {
    let says = |rows: Value, requests: &[&str], said: &str| {
        let page = page(&searched(rows, requests));
        assert!(page.contains(&format!("{said}\n")), "{said}\n{page}");
    };
    let two = || json!([[ROW], [ROW]]);
    says(
        json!([[ROW]]),
        &[ROW],
        "It found 1 entry. The agent was shown it whole.",
    );
    says(
        two(),
        &[ROW],
        "It found 2 entries. The agent was shown all of them whole.",
    );
    says(
        json!([[ROW]]),
        &[&ROW[..45]],
        "Only its beginning was found in what the agent was shown after that.",
    );
    says(
        two(),
        &["x"],
        "Their words were not found in what the agent was shown after that.",
    );
    says(two(), &[], "The model was not asked anything after that.");
    says(json!([[1]]), &["x"], "It holds no words to look for.");
    says(
        json!(["odd"]),
        &["x"],
        "Whether the agent was shown it cannot be told.",
    );
    says(
        json!([[ROW], ["other words"], ["x"], [1], "odd"]),
        &[&format!("x {}", &ROW[..45])],
        "It found 5 entries. Of these: 1 shown to the agent whole, 1 found only in its beginning, \
         1 not found in what the agent was shown after that, 1 without words to look for, \
         1 for which it cannot be told.",
    );
}

/// A run's file of one run: its `run` line, then each event chained to the
/// line before, with a `gap` after the event at `gap`.
fn feed(record: &str, gap: Option<usize>) -> String {
    let mut bodies = vec![(
        "run",
        r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#,
    )];
    for (at, event) in record.lines().enumerate() {
        bodies.push(("event", event));
        if gap == Some(at) {
            bodies.push(("gap", r#"{"lines":1,"bytes":4}"#));
        }
    }
    bodies.push(("end", r#"{"reason":"closed"}"#));
    let mut prev = sha("line 1");
    let mut file = String::new();
    for (at, (name, body)) in bodies.iter().enumerate() {
        let line = format!(r#"{{"n":{},"prev":"{prev}","{name}":{body}}}"#, at + 2);
        prev = sha(&line);
        file.push_str(&line);
        file.push('\n');
    }
    file
}

/// Inputs written each to a file of its own, removed when the test ends.
struct Files(std::path::PathBuf, Vec<String>);

impl Files {
    fn of(name: &str, texts: &[&str]) -> Self {
        let dir = std::env::temp_dir().join(format!("weaver-chat-{}-{name}", std::process::id()));
        std::fs::create_dir(&dir).expect("a scratch directory");
        let paths = texts
            .iter()
            .enumerate()
            .map(|(at, text)| {
                let path = dir.join(at.to_string());
                std::fs::write(&path, text).expect("a file");
                path.to_str().expect("UTF-8").to_owned()
            })
            .collect();
        Self(dir, paths)
    }

    fn paths(&self) -> Vec<&str> {
        self.1.iter().map(String::as_str).collect()
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn not_ended() -> Value {
    json!({"reason": "not_ended", "words": "This turn has not ended."})
}

fn not_whole() -> Value {
    json!({"reason": "not_whole", "words": "Part of this turn is missing from the record."})
}

fn not_asked() -> Value {
    json!({"reason": "not_asked", "words": "The model was not asked anything here."})
}

/// The digest and the two reasons of a reading's one exchange.
fn why(lines: &[Value]) -> (bool, Option<Value>, Option<Value>) {
    let held = exchanges(lines)[0];
    (
        held.get("turn_sha256").is_some(),
        held.get("no_mark").cloned(),
        held.get("no_replay").cloned(),
    )
}

/// **A turn that takes no mark says why**, and in the same words why it
/// cannot be replayed: it has not ended, or the copy lost a line of it, a
/// break of a run's file among the losses.
///
/// Perturbation: say `not_whole` of a turn still open, say `not_ended` of every
/// turn with no digest or of every one with no close, or give either member beside a digest, and this
/// fails.
#[test]
fn a_turn_that_takes_no_mark_says_why() {
    let record = turn(
        "q",
        &[("model.output", json!({"emission": "a"}))],
        json!({"close": "clean"}),
    );
    assert_eq!(why(&read(&record)), (true, None, None));
    let held: Vec<&str> = record.lines().collect();
    let without = |lost: usize| {
        let mut held = held.clone();
        held.remove(lost);
        why(&read(&(held.join("\n") + "\n")))
    };
    let both = |said: Value| (false, Some(said.clone()), Some(said));
    // The close, then a line in the middle, then the start.
    assert_eq!(without(3), both(not_ended()));
    assert_eq!(without(2), both(not_whole()));
    assert_eq!(without(1), both(not_whole()));
    assert_eq!(why(&read(&feed(&record, None))), (true, None, None));
    assert_eq!(why(&read(&feed(&record, Some(2)))), both(not_whole()));
    // A close that was lost is no turn that goes on: the run went past it.
    let on = run(
        "r",
        &[
            ("t-1", "turn.started", json!({"request": "q"})),
            ("t-1", "turn.closed", json!({"close": "clean"})),
            ("", "unload", json!({})),
        ],
    );
    let lost: Vec<&str> = on.lines().filter(|l| !l.contains("turn.closed")).collect();
    assert_eq!(why(&read(&(lost.join("\n") + "\n"))), both(not_whole()));
    // A later turn that is still open says nothing of an earlier one.
    let then = json!({"session": "s", "run": "r", "turn": "t-2", "sequence": "3",
        "kind": "turn.started", "wall_ms": 9, "payload": {"request": "p"}});
    let two = read(&format!("{}\n{then}\n", lost.join("\n")));
    let said: Vec<&Value> = exchanges(&two).iter().map(|l| &l["no_mark"]).collect();
    assert_eq!(said, [&not_whole(), &not_ended()]);
    // A line after the close that does not follow it may mean the close was
    // altered, which is told after the turn was read.
    let after = format!("{record}{}", run("r", &[("", "unload", json!({}))]));
    let altered = feed(&after, None).replacen(r#""close":"clean""#, r#""close":"clear""#, 1);
    assert_eq!(why(&read(&altered)), both(not_whole()));
}

/// **A run given in two inputs says of its turn what one reading says**: given
/// twice the turn is not whole, and cut between the two it is.
///
/// Perturbation: say why from what one input held, and this fails.
#[test]
fn a_run_given_in_two_inputs_says_why() {
    let record = turn(
        "q",
        &[("model.output", json!({"emission": "a"}))],
        json!({"close": "clean"}),
    );
    let (first, rest) = record.split_at(record.match_indices('\n').nth(1).unwrap().0 + 1);
    let cut = Files::of("cut", &[first, rest]);
    assert_eq!(why(&lines(&chat(&cut.paths(), ""))), (true, None, None));
    let twice = Files::of("twice", &[&record, &record]);
    assert_eq!(
        why(&lines(&chat(&twice.paths(), ""))),
        (false, Some(not_whole()), Some(not_whole()))
    );
}

/// **A whole turn the model was not asked in takes a mark and no replay.** A
/// turn that did not close clean does not settle that it was not asked, and
/// says nothing of a replay.
///
/// Perturbation: give `not_asked` where `model_asked` is absent, or give it as
/// `no_mark` too, and this fails.
#[test]
fn a_turn_the_model_was_not_asked_in_takes_no_replay() {
    let flush = [("flush", json!({}))];
    let clean = turn("q", &flush, json!({"close": "clean"}));
    let lines = read(&clean);
    assert_eq!(exchanges(&lines)[0]["model_asked"], false);
    assert_eq!(why(&lines), (true, None, Some(not_asked())));
    // JSON may spell the same word in another way.
    let spelled = clean.replace(r#""clean""#, r#""\u0063lean""#);
    assert_ne!(spelled, clean);
    let lines = read(&spelled);
    assert_eq!(exchanges(&lines)[0]["model_asked"], false);
    assert_eq!(why(&lines), (true, None, Some(not_asked())));
    let lines = read(&turn("q", &flush, json!({"close": "stopped"})));
    assert!(exchanges(&lines)[0].get("model_asked").is_none());
    assert_eq!(why(&lines), (true, None, None));
}

/// **A turn read at its close says why of what it then holds**, as `marks`
/// gives it: a request that names it after the close is not the turn's.
///
/// Perturbation: keep the full reading's `no_replay` on a turn cut to its
/// close, and this fails.
#[test]
fn a_turn_at_its_close_says_why_anew() {
    let record = run(
        "r",
        &[
            ("", "load", json!({})),
            ("t-1", "turn.started", json!({"request": "q"})),
            ("t-1", "turn.closed", json!({"close": "clean"})),
            ("t-1", "model.request", json!({"rendered": "late"})),
        ],
    );
    let lines = read(&record);
    assert_eq!(why(&lines), (true, None, None));
    let mark = json!({
        "session": "s", "run": "r", "turn": "t-1",
        "turn_sha256": exchanges(&lines)[0]["turn_sha256"],
        "mark": "correct", "by": "a", "at_wall_ms": 1,
    });
    let files = Files::of("at-close", &[&format!("{mark}\n"), &record]);
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("marks")
        .args(files.paths())
        .output()
        .expect("the binary runs");
    let held = &self::lines(&out)[0]["exchange"];
    assert_eq!(held["model_asked"], false);
    assert_eq!(held["no_replay"], not_asked());
    assert!(held.get("no_mark").is_none());
}

/// Each line less the header, which names what the answer covers.
fn unheaded(lines: &[Value]) -> Vec<Value> {
    let mut lines = lines.to_vec();
    if let Some(first) = lines.first_mut() {
        first.as_object_mut().expect("an object").remove("header");
    }
    lines
}

/// The lines of one run in a reading of all, less the header.
fn of_run(all: &[Value], name: &Value) -> Vec<Value> {
    let own = unheaded(all).into_iter().filter(|l| l["run"] == *name);
    own.collect()
}

/// **One run is given alone, with every line of it in its order**, and the
/// words of a prompt that only another run's input holds. The header names
/// that run and no other.
///
/// Perturbation: read that run's lines alone from the inputs, drop its
/// `between` lines or its breaks, or leave the header's `runs` or `facts`
/// naming every run, and this fails.
#[test]
fn one_run_is_given_alone() {
    let fixture = fixture();
    let all = read(&fixture);
    let names: Vec<Value> = all
        .iter()
        .filter(|l| l["line"] == "run")
        .map(|l| l["run"].clone())
        .collect();
    assert_eq!(names.len(), 2);
    let split: Vec<String> = names
        .iter()
        .map(|name| {
            let named = format!(r#""run":{name}"#);
            let own = fixture.lines().filter(|line| line.contains(&named));
            own.map(|line| format!("{line}\n")).collect()
        })
        .collect();
    let apart = Files::of("apart", &[&split[0], &split[1]]);
    for name in &names {
        let run = name.as_str().expect("a name");
        for inputs in [vec!["-"], apart.paths()] {
            let arguments = [inputs, vec!["--run", run]].concat();
            let one = lines(&chat(&arguments, &fixture));
            assert_eq!(one[0]["header"]["runs"], json!([name]));
            let facts = one[0]["header"]["facts"].as_array().expect("facts");
            assert_eq!(facts.len(), 1);
            assert_eq!(facts[0]["run"], *name);
            assert_eq!(unheaded(&one), of_run(&all, name));
            assert!(one[0]["prompt"][0]["text"].is_string());
        }
    }
    let record = turn("q", &[], json!({"close": "clean"}));
    let flush = json!({"session": "s", "run": "r", "turn": null, "sequence": "3",
        "kind": "flush", "wall_ms": 9, "payload": {}});
    let file = feed(&format!("{record}{flush}\n"), Some(0));
    let one = lines(&chat(&["-", "--run", "r"], &file));
    let kinds: Vec<&Value> = one.iter().map(|l| &l["line"]).collect();
    assert_eq!(kinds, ["run", "break", "exchange", "between"]);
    assert_eq!(unheaded(&one), unheaded(&read(&file)));
}

/// **One turn is given as its `run` line and its exchange**, the same line a
/// reading of all gives, and on the page too.
///
/// Perturbation: keep the run's `between` lines or its other turns, or judge
/// the turn anew from its own lines, and this fails.
#[test]
fn one_turn_is_given_alone() {
    let fixture = fixture();
    let all = read(&fixture);
    let every = exchanges(&all);
    assert!(every.len() > 1);
    for held in &every {
        let (run, turn) = (
            held["run"].as_str().unwrap(),
            held["turn"].as_str().unwrap(),
        );
        let one = lines(&chat(&["-", "--run", run, "--turn", turn], &fixture));
        assert_eq!(one.len(), 2, "{one:?}");
        assert_eq!(unheaded(&one)[0], of_run(&all, &held["run"])[0]);
        assert_eq!(one[1], **held);
    }
    let record = run(
        "r",
        &[
            ("t-1", "turn.started", json!({"request": "alpha words"})),
            ("t-1", "turn.closed", json!({"close": "clean"})),
            ("t-2", "turn.started", json!({"request": "omega words"})),
            ("t-2", "turn.closed", json!({"close": "clean"})),
        ],
    );
    for (turn, shown, left) in [("t-1", "alpha", "omega"), ("t-2", "omega", "alpha")] {
        let out = chat(&["-", "--run", "r", "--turn", turn, "--text"], &record);
        let page = String::from_utf8(out.stdout).expect("UTF-8");
        assert!(page.contains(shown) && !page.contains(left), "{page}");
    }
}

/// **A brief reading leaves out each exchange's steps and its answer's words,
/// and nothing else.** A turn with no step says `[]` in full and nothing in
/// brief.
///
/// Perturbation: write an empty list for the steps, keep the answer's text,
/// or lose any other member or line, and this fails.
#[test]
fn a_brief_reading_leaves_out_steps_and_answer_words() {
    let fixture = fixture();
    let empty = turn("q", &[], json!({"close": "clean"}));
    for record in [fixture.as_str(), empty.as_str()] {
        let mut full = read(record);
        for line in &mut full {
            if line["line"] != "exchange" {
                continue;
            }
            let held = line.as_object_mut().expect("an object");
            assert!(held.remove("steps").is_some());
            held.remove("ran_on");
            if let Some(answer) = held.get_mut("answer") {
                answer.as_object_mut().expect("an object").remove("text");
            }
        }
        assert_eq!(lines(&chat(&["-", "--brief"], record)), full);
    }
    assert!(
        read(&fixture)
            .iter()
            .any(|l| l["answer"]["text"].is_string())
    );
    assert_eq!(exchanges(&read(&empty))[0]["steps"], json!([]));
}

/// **A run or a turn the records do not hold is refused**, and so is an option
/// with no value, given twice, or given where it means nothing.
///
/// Perturbation: answer an unknown run with no line, take `--turn` without
/// `--run`, take `--brief` beside `--text`, or take the word after an option
/// as its value where it begins another, and this fails.
#[test]
fn what_is_not_held_and_what_is_misasked_are_refused() {
    let record = turn("q", &[], json!({"close": "clean"}));
    let usage = "chat takes";
    for (arguments, why) in [
        (vec!["--run", "x"], "the records hold no run x"),
        (
            vec!["--run", "x", "--turn", "t-1"],
            "the records hold no run x",
        ),
        (
            vec!["--run", "r", "--turn", "t-9"],
            "run r holds no turn t-9",
        ),
        (vec!["--turn", "t-1"], usage),
        (vec!["--run"], usage),
        (vec!["--run", "--brief"], usage),
        (vec!["--run", "r", "--turn"], usage),
        (vec!["--run", "r", "--turn", "--text"], usage),
        (vec!["--run", "r", "--run", "r"], usage),
        (vec!["--run", "r", "--turn", "t-1", "--turn", "t-1"], usage),
        (vec!["--brief", "--brief"], usage),
        (vec!["--brief", "--text"], usage),
        (vec!["--short"], usage),
    ] {
        let arguments = [vec!["-"], arguments].concat();
        let out = chat(&arguments, &record);
        assert_eq!(out.status.code(), Some(1), "{arguments:?}");
        assert!(out.stdout.is_empty(), "{arguments:?}");
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(said.contains(why), "{arguments:?}: {said}");
    }
}

/// A line of the run that names no turn.
fn turnless(sequence: u64, kind: &str, payload: Value) -> String {
    let line = json!({"session": "s", "run": "r", "sequence": sequence.to_string(),
        "kind": kind, "wall_ms": 9, "payload": payload});
    format!("{line}\n")
}

/// **An exchange says what became of its reply**, by the turn that the record's
/// line names and not by where it stands, and the turn's digest is the same
/// without it. One of a turn that is not held says nothing, nor does a second.
///
/// Perturbation: take the open turn or the last one closed, take the later of
/// two, or say something where the record does not, and this fails.
#[test]
fn an_exchange_says_what_became_of_its_reply() {
    let gate = |ordinal: u64| json!({"opener": "gate", "ordinal": ordinal});
    let own = |name: &str| turn("q", &[], json!({"close": "clean"})).replace("t-1", name);
    let numbered = |text: &str, from: usize| -> String {
        let lines = text.lines().enumerate().map(|(at, line)| {
            let mut line: Value = serde_json::from_str(line).unwrap();
            line["sequence"] = (from + at).to_string().into();
            format!("{line}\n")
        });
        lines.collect()
    };
    let first = numbered(&own("t-1"), 1);
    let many = first.lines().count();
    let second = numbered(&own("t-2"), many + 1);
    let after = 2 * many as u64 + 1;
    let whole = first.clone() + &second;
    let ended = |turn: Value, end: Value| json!({"exchange": gate(5), "turn": turn, "end": end});
    let mut delivered = ended(json!("t-1"), json!("delivered"));
    delivered["report"] = gate(9);
    let record = [
        whole.clone(),
        turnless(after, "reply.ended", ended(json!("t-9"), json!("failed"))),
        turnless(after + 1, "reply.ended", delivered),
        turnless(
            after + 2,
            "reply.ended",
            ended(json!("t-1"), json!("failed")),
        ),
        turnless(after + 3, "reply.ended", ended(json!(7), json!("failed"))),
        turnless(after + 4, "reply.ended", json!({"turn": "t-2"})),
    ]
    .concat();
    let (before, lines) = (read(&whole), read(&record));
    let (old, new) = (exchanges(&before), exchanges(&lines));
    assert_eq!(
        new[0]["reply_end"],
        json!({"sequence": (after + 1).to_string(), "end": "delivered", "report": gate(9)})
    );
    assert!(new[1].get("reply_end").is_none(), "{}", new[1]);
    for (old, new) in old.iter().zip(&new) {
        assert!(old.get("reply_end").is_none(), "an older record: {old}");
        assert!(old["turn_sha256"].is_string(), "{old}");
        assert_eq!(old["turn_sha256"], new["turn_sha256"]);
    }
    let record = whole + &turnless(after, "reply.ended", ended(json!("t-2"), json!("failed")));
    let brief = lines_of(&["-", "--run", "r", "--turn", "t-2", "--brief"], &record);
    assert_eq!(
        exchanges(&brief)[0]["reply_end"],
        json!({"sequence": after.to_string(), "end": "failed"})
    );
}

fn lines_of(arguments: &[&str], record: &str) -> Vec<Value> {
    lines(&chat(arguments, record))
}

/// **A line that came in and opened no turn says why**, and is called no step.
/// Nothing of the gate's members is listed as unknown, those of a tool's call
/// among them.
///
/// Perturbation: leave the case off, or a member out of what is known, and
/// this fails.
#[test]
fn a_refusal_at_the_world_says_its_case_and_the_gate_s_members_are_known() {
    let gate = json!({"opener": "gate", "ordinal": 5});
    let call = json!({"opener": "harness", "ordinal": 2});
    let steps = [
        (
            "tool.call.started",
            json!({"name": "shell", "arguments": {}, "exchange": call}),
        ),
        (
            "tool.call.completed",
            json!({"outcome": "result", "content": "ok", "exchange": call}),
        ),
    ];
    let closed = json!({"close": "clean", "exchange": gate});
    let record = turn("q", &steps, closed).replace(
        r#""request":"q""#,
        r#""request":"q","exchange":{"opener":"gate","ordinal":5}"#,
    );
    let after = record.lines().count() as u64 + 1;
    let refused = json!({"seam": "world", "case": "unreadable", "exchange": gate});
    let ended = json!({"exchange": gate, "turn": "t-1", "end": "delivered", "report": gate});
    let record =
        record + &turnless(after, "refusal", refused) + &turnless(after + 1, "reply.ended", ended);
    let out = chat(&["-"], &record);
    let said = String::from_utf8(out.stderr.clone()).unwrap();
    assert_eq!(said.matches("exchange").count(), 0, "{said}");
    assert!(
        !said.contains("reply.ended") && !said.contains("payload.case"),
        "{said}"
    );
    let lines = lines(&out);
    assert_eq!(exchanges(&lines)[0]["steps"].as_array().unwrap().len(), 2);
    let between = lines.iter().find(|line| line["line"] == "between").unwrap();
    assert_eq!(
        between["step"],
        json!({"kind": "refusal", "sequence": after.to_string(), "seam": "world",
            "case": "unreadable"})
    );
    let page = page(&record);
    assert!(
        page.contains("A message was refused here (unreadable)."),
        "{page}"
    );
    assert!(!page.contains("A step was refused"), "{page}");
}

/// **A refused report is not called a message** on the page, and neither is
/// what the record counts no more.
///
/// Perturbation: take any one of the three cases for a message, or a message
/// for one of them, and this fails.
#[test]
fn a_refused_report_is_called_no_message() {
    for (case, what) in [
        ("report_other_run", "A report of a reply"),
        ("report_unknown", "A report of a reply"),
        ("more", "More than the record keeps"),
        ("no_model", "A message"),
        ("a_later_word", "A message"),
    ] {
        let record = turn("q", &[], json!({"close": "clean"}));
        let after = record.lines().count() as u64 + 1;
        let refused = json!({"seam": "world", "case": case});
        let page = page(&(record + &turnless(after, "refusal", refused)));
        let due = format!("\n{what} was refused here ({case}).");
        assert!(page.contains(&due), "{page}");
    }
}

/// **A mark's exchange is what its digest is of**, so it holds no end of the
/// reply, which stands after the close.
///
/// Perturbation: leave the end on it and this fails.
#[test]
fn a_mark_s_exchange_holds_no_end_of_the_reply() {
    let record = turn("q", &[], json!({"close": "clean"}));
    let ended = json!({"exchange": {"opener": "gate", "ordinal": 5}, "turn": "t-1",
        "end": "failed"});
    let record =
        record.clone() + &turnless(record.lines().count() as u64 + 1, "reply.ended", ended);
    let dir = std::env::temp_dir().join(format!("weaver-reply-end-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let write = |name: &str, bytes: &[u8]| -> String {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let ask = |arguments: &[&str]| {
        let mut verb = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
        verb.args(arguments).output().unwrap()
    };
    let record = write("record", record.as_bytes());
    let made = ask(&[
        "mark", &record, "--run", "r", "--turn", "t-1", "--as", "correct", "--by", "Robin",
    ]);
    assert!(made.status.success(), "{made:?}");
    let marks = write("marks", &made.stdout);
    let judged = lines(&ask(&["marks", &marks, &record]));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(judged[0]["state"], "standing", "{}", judged[0]);
    assert_eq!(judged[0]["exchange"]["turn"], "t-1", "{}", judged[0]);
    assert!(judged[0]["exchange"].get("reply_end").is_none());
}

/// **An exchange says who sent the message**, as the record spelled it, and
/// says nothing where the record names nobody.
///
/// Perturbation: leave it off, or out of what is known, and this fails.
#[test]
fn an_exchange_says_who_sent_the_message() {
    let without = turn("q", &[], json!({"close": "clean"}));
    let named = without.replace(
        r#""request":"q""#,
        r#""request":"q","person":"Robin \u0042.""#,
    );
    assert_ne!(named, without);
    let out = chat(&["-"], &named);
    assert!(String::from_utf8_lossy(&out.stdout).contains(r#""person":"Robin \u0042.""#));
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!said.contains("person"), "{said}");
    assert_eq!(exchanges(&lines(&out))[0]["person"], "Robin B.");
    let lines = read(&without);
    assert!(exchanges(&lines)[0].get("person").is_none(), "{lines:?}");
}

/// **A run whose standing instructions stand in runs that were not given names
/// those runs**, each once, so a page knows which to hand over. A run that is
/// given is not named, nor is any where every text is at hand.
///
/// Perturbations: name a run that is held, name one twice, name the run
/// itself, or name one whose words are all held, and this fails.
#[test]
fn a_run_names_the_runs_its_prompt_is_missing_from() {
    let (first, second) = ("You are a garden helper.", "Speak plainly.");
    let prompt =
        |name: &str, text: &str| run(name, &[("", "message.system", message("system", &[text]))]);
    let named = |run: &str, sequence: &str| json!({"run": run, "sequence": sequence});
    let opened = |returned: Value, seated: Value| {
        let mut payload = json!({"ask": {"verb": "identity"}, "returned": returned});
        if !seated.is_null() {
            payload["seated"] = seated;
        }
        // Another recall says nothing of the prompt.
        let other = json!({"ask": {"verb": "matches"}, "returned": [named("r-else", "0")]});
        let before = other.clone();
        run(
            "r-late",
            &[
                ("", "recall", before),
                ("", "recall", payload),
                ("", "recall", other),
            ],
        )
    };
    let missing = |record: &str| -> Option<Value> {
        let all = read(record);
        let line = all.iter().find(|line| line["run"] == "r-late").unwrap();
        assert_eq!(line["line"], "run");
        line.get("runs_not_held").cloned()
    };
    let of = json!([
        named("r-one", "0"),
        named("r-two", "0"),
        named("r-one", "1"),
        named("r-late", "0")
    ]);
    let both = json!([sha(first), sha(second)]);
    let late = opened(of.clone(), both.clone());
    let (one, two) = (prompt("r-one", first), prompt("r-two", second));

    assert_eq!(missing(&late), Some(json!(["r-one", "r-two"])));
    assert_eq!(missing(&format!("{one}{late}")), Some(json!(["r-two"])));
    // A run given after the one that names it is given all the same.
    assert_eq!(missing(&format!("{late}{two}")), Some(json!(["r-one"])));
    assert_eq!(missing(&format!("{one}{two}{late}")), None);
    // The same words from another run are the words.
    let same = format!("{}{}", prompt("r-three", first), prompt("r-four", second));
    assert_eq!(missing(&format!("{same}{late}")), None);
    // With no digest there is no telling that the words are at hand.
    let blind = opened(of, Value::Null);
    let blind = missing(&format!("{same}{blind}"));
    assert_eq!(blind, Some(json!(["r-one", "r-two"])));
    // Neither another spelling of the verb nor a member nobody knows, whose
    // number is past what a reader holds, takes a run from the list.
    let spelled = late.replace(r#""identity""#, r#""\u0069dentity""#);
    assert_ne!(spelled, late);
    assert_eq!(missing(&spelled), Some(json!(["r-one", "r-two"])));
    let beside = late.replace(r#""run":"r-one""#, r#""later":1e999,"run":"r-one""#);
    assert_ne!(beside, late);
    // The recall crosses as the record spells it, so the line is read as text.
    let beside = String::from_utf8(chat(&["-"], &beside).stdout).unwrap();
    assert!(beside.contains(r#""runs_not_held":["r-one","r-two"]"#));
    // A record that names no run leaves the words missing and says no more.
    let unnamed = opened(Value::Null, both);
    assert_eq!(missing(&unnamed), None);
    assert!(read(&unnamed)[0]["prompt"][0].get("text").is_none());

    // One run's answer, one turn's and a brief one say it too.
    let asked = lines(&chat(&["-", "--run", "r-late", "--brief"], &late));
    assert_eq!(asked[0]["runs_not_held"], json!(["r-one", "r-two"]));
}

/// **A score is given with its members as the record spelled them**, between
/// the exchanges since it names no turn, and the page says it in one line.
///
/// Perturbation: leave `score` out of the kinds shown, one of its members
/// out, or out of the page's words, and this fails.
#[test]
fn a_score_stands_between_and_is_said() {
    let held = json!({"predicate": "won", "passed": true,
        "ratio": {"measured": 3, "denominator": 5}});
    let record = run("r", &[("", "load", json!({})), ("", "score", held)]);
    let lines = read(&record);
    assert_eq!(lines[1]["line"], "between");
    assert_eq!(
        lines[1]["step"],
        json!({"kind": "score", "sequence": "1", "predicate": "won", "passed": true,
            "ratio": {"measured": 3, "denominator": 5}})
    );
    let said = page(&record);
    assert!(
        said.contains("\nThe run was scored (won): passed, 3 of 5.\n"),
        "{said}"
    );
    let failed = run("r", &[("", "score", json!({"passed": false}))]);
    assert!(page(&failed).contains("The run was scored: did not pass."));
}

/// **Each step of a turn says when it was**, as the record spelled it, so a
/// page can play a turn at its own speed. A record with no time gives none,
/// and what stands between the turns has its time on the line, once.
///
/// Perturbation: leave the time off a step, give a null for none, or say it
/// twice between the turns, and this fails.
#[test]
fn a_step_says_when_it_was() {
    let flush = json!({"resident_before": 3, "resident_after": 0});
    let record = run(
        "r",
        &[
            ("", "load", json!({})),
            ("", "flush", flush.clone()),
            ("t-1", "turn.started", json!({"request": "go"})),
            ("t-1", "model.output", json!({"emission": "a"})),
            ("t-1", "flush", flush),
            ("t-1", "turn.closed", json!({"close": "clean"})),
        ],
    );
    let lines = read(&record);
    assert_eq!(lines[1]["wall_ms"], 1_000);
    assert!(lines[1]["step"].get("wall_ms").is_none());
    let steps = &exchanges(&lines)[0]["steps"];
    assert_eq!(
        (&steps[0]["wall_ms"], &steps[1]["wall_ms"]),
        (&json!(3_000), &json!(4_000))
    );

    for none in ["", r#""wall_ms":null,"#] {
        let without = record.replace(r#""wall_ms":3000"#, none.trim_end_matches(','));
        let without = without.replace(",,", ",").replace(",}", "}");
        let steps = exchanges(&read(&without))[0]["steps"].clone();
        assert!(steps[0].get("wall_ms").is_none(), "{steps}");
        assert_eq!(steps[1]["wall_ms"], 4_000);
    }
}

/// **The columns that the harness fills stand last on the page**, after those
/// that the agent's program gave.
///
/// Perturbation: write the columns in the order of their names and this fails.
#[test]
fn the_columns_the_harness_fills_stand_last() {
    let values = json!({"at": "2026-12-30T08:00:00Z", "note": "Buy seeds.", "origin": "loop",
        "turn": "r/t-1", "zone": "shed"});
    let add = json!({"table": "notes", "append": "add_note", "values": values});
    let page = page(&turn(
        "q",
        &[("state.append", add)],
        json!({"close": "clean"}),
    ));
    let due = "  | note: Buy seeds.\n  | zone: shed\n  | at: 2026-12-30T08:00:00Z\n  \
               | origin: loop\n  | turn: r/t-1\n";
    assert!(page.contains(due), "{page}");
}

/// **A message is told as shown only where the model was asked after it**, and
/// a copy that lacks a line of the turn does not say that it was not.
///
/// Perturbation: call every message shown, count an ask past the turn's close, or
/// say that nothing was asked in a turn with a line lost, a fault or a stop, and
/// this fails.
#[test]
fn a_message_no_ask_follows_is_not_told_as_shown() {
    let said = |text: &str| ("message.user", message("user", &[text]));
    let output = ("model.output", json!({"emission": "one"}));
    let close = json!({"close": "clean", "reply": null});
    let steps = [said("early"), output, said("late")];
    let record = turn("typed", &steps, close.clone());
    let page_of = |record: &str| page(record);
    let whole = page_of(&record);
    let early = "Also shown to the agent, not typed by the person:\n  | early\n";
    assert!(whole.contains(early), "{whole}");
    let late = "Also written for the agent, not typed by the person (the model was asked nothing \
                after this in this turn):\n  | late\n";
    assert!(whole.contains(late), "{whole}");
    // The output's own line is lost, so neither is settled.
    let holed: Vec<&str> = record
        .lines()
        .filter(|line| !line.contains("model.output"))
        .collect();
    let holed = page_of(&(holed.join("\n") + "\n"));
    for text in ["early", "late"] {
        let one = format!("Also written for the agent, not typed by the person:\n  | {text}\n");
        assert!(holed.contains(&one), "{holed}");
    }
    assert!(!holed.contains("The model was not asked."), "{holed}");
    let none = page_of(&turn("typed", &[said("early")], close.clone()));
    assert!(none.contains("The model was not asked."), "{none}");
    // An ask past the close is none of the turn's.
    let short = turn("typed", &[said("early")], close.clone());
    let past = json!({"session": "s", "run": "r", "turn": "t-1",
        "sequence": short.lines().count().to_string(), "kind": "model.request",
        "payload": {"rendered": "x"}});
    let past = page_of(&format!("{short}{past}\n"));
    let early = late.replace("| late", "| early");
    assert!(past.contains(&early), "{past}");
    // An ask that failed leaves no line of its own, so nothing is denied here.
    let fault = ("fault", json!({"case": "organ"}));
    let stopped = json!({"close": "stopped", "reason": "directive"});
    for (steps, close) in [
        (vec![said("early"), fault], close),
        (vec![said("early")], stopped),
    ] {
        let page = page_of(&turn("typed", &steps, close));
        let one = "Also written for the agent, not typed by the person:\n  | early\n";
        assert!(page.contains(one), "{page}");
        assert!(!page.contains("The model was not asked."), "{page}");
    }
}

/// **What the record does not hold of a row is told as not held**, and never
/// as an empty row or as a row of the new values alone.
///
/// Perturbation: read an absent `before` or `values` as a row with nothing in
/// it and this fails.
#[test]
fn a_row_the_record_does_not_hold_is_not_told_as_empty() {
    let missing = "(not in the record)";
    for (kind, payload, said) in [
        (
            "state.append",
            json!({"table": "t"}),
            vec![format!("The entry:\n  | {missing}\n")],
        ),
        (
            "state.remove",
            json!({"table": "t"}),
            vec![format!("The entry:\n  | {missing}\n")],
        ),
        (
            "state.change",
            json!({"table": "t", "values": {"a": "new"}}),
            vec![
                format!("The entry:\n  | {missing}\n"),
                format!("What it would have become:\n  | {missing}\n"),
            ],
        ),
        (
            "state.change",
            json!({"table": "t", "before": {"a": "old"}}),
            vec![
                "The entry:\n  | a: old\n".to_owned(),
                format!("What it would have become:\n  | {missing}\n"),
            ],
        ),
    ] {
        let page = page(&turn("q", &[(kind, payload)], json!({"close": "clean"})));
        for said in said {
            assert!(page.contains(&said), "{kind} {said}\n{page}");
        }
    }
}

/// **A tool that did not run is not told as one that did not finish**, nor is
/// one whose end nobody saw, nor one of which only a part may have been killed.
///
/// Perturbation: say one sentence of every outcome but `result`, leave off
/// what ended a killed one, say of one killed for its memory that it did not
/// finish, or say of another kill that a part of it may have been stopped, and
/// this fails.
#[test]
fn a_tool_s_end_is_told_for_what_it_was() {
    for (payload, said) in [
        (
            json!({"outcome": "refused", "reason": "no such tool"}),
            "The tool was refused, and did not run:\n  | no such tool\n",
        ),
        (
            json!({"outcome": "errored", "detail": "no pipe"}),
            "The tool did not finish (errored):\n  | no pipe\n",
        ),
        (
            json!({"outcome": "killed", "partial": "half", "by": "clock"}),
            "The tool did not finish (killed, clock):\n  | half\n",
        ),
        (
            json!({"outcome": "killed", "partial": "half", "by": "memory"}),
            "The tool was stopped, or a part of it (killed, memory):\n  | half\n",
        ),
        (
            json!({"outcome": "killed", "partial": null, "by": "cancel"}),
            "The tool did not finish (killed, cancel).\n",
        ),
        (
            json!({"outcome": "killed", "partial": null, "by": "fault"}),
            "What became of the tool is not known (killed, fault).\n",
        ),
    ] {
        let steps = [("tool.call.completed", payload)];
        let page = page(&turn("q", &steps, json!({"close": "clean"})));
        assert!(page.contains(said), "{said}\n{page}");
    }
}

/// **A search for words tells every other thing it was bound by.**
///
/// Perturbation: tell the words and the time alone, or the count beside them,
/// and this fails.
#[test]
fn a_search_for_words_tells_what_else_bound_it() {
    let params =
        json!({"words": "[\"dog\"]", "since": "", "until": "~", "most": 5, "platform": "x"});
    let ask = json!({"ask": "query", "arguments": {"name": "find", "params": params},
        "value": {"rows": []}});
    let page = page(&turn("q", &[("loop.ask", ask)], json!({"close": "clean"})));
    let said = "memory for: dog, with platform x. It found nothing.";
    assert!(page.contains(said), "{page}");
}

/// **An output that was cut off is told so**, once and after its words, and an
/// answer without words is told as one.
///
/// Perturbation: leave the end off, say it of one that completed, or pass an
/// empty answer over, and this fails.
#[test]
fn an_output_that_was_cut_off_says_so() {
    let clean = json!({"close": "clean", "reply": {"decode": 1}});
    let decode = || {
        (
            "loop.ask",
            json!({"ask": "decode", "value": {"emission": "one"}}),
        )
    };
    let of = |emission: &str, finish: &str| {
        let output = json!({"emission": emission, "finish": finish});
        page(&turn(
            "q",
            &[("model.output", output), decode()],
            clean.clone(),
        ))
    };
    let cut = "The agent's writing was cut off there, at its limit of length.\n";
    let long = of("one", "length");
    assert!(long.contains(&format!("    one\n\n{cut}")), "{long}");
    assert_eq!(long.matches(cut).count(), 1);
    assert!(of("one", "stopped").contains("    one\n\nThe agent's writing was stopped there.\n"));
    let done = of("one", "completed");
    assert!(!done.contains("writing was"), "{done}");
    assert!(!done.contains("holds no words"), "{done}");
    let bare = of("", "length");
    assert!(
        bare.contains(cut) && bare.contains("The answer holds no words."),
        "{bare}"
    );
}

/// **An answer that could not be sent is told so**, and one the record says
/// nothing of is not.
///
/// Perturbation: pass `reply_end` over, or read its absence as either, and
/// this fails.
#[test]
fn the_page_says_what_became_of_the_answer() {
    let output = ("model.output", json!({"emission": "one"}));
    let record = turn(
        "q",
        &[output],
        json!({"close": "clean", "reply": {"decode": 1}}),
    );
    let (sent, failed) = ("The answer was delivered.", "The answer could not be sent.");
    let silent = page(&record);
    assert!(
        !silent.contains(sent) && !silent.contains(failed),
        "{silent}"
    );
    let at = record.lines().count();
    for (end, said, not) in [("delivered", sent, failed), ("failed", failed, sent)] {
        let event = json!({"session": "s", "run": "r", "turn": null, "sequence": at.to_string(),
            "kind": "reply.ended", "payload": {"turn": "t-1", "end": end}});
        let page = page(&format!("{record}{event}\n"));
        assert!(page.contains(said) && !page.contains(not), "{page}");
    }
}

/// **A history that was cut says so, and how much of it**: on the line as the
/// record spelled it and on the page in words. A recall that left nothing out
/// reads as before, with no member and no word.
///
/// Perturbations: leave `omitted` off the line and this fails; tell every
/// recall on the page and it does; tell an empty answer as a cut one and it
/// does.
#[test]
fn a_recall_that_was_cut_says_how_many_turns_were_left_out() {
    let whole = json!({"ask": "recall", "returned": [{"run": "r", "sequence": "1"}], "count": 1});
    let mut cut = whole.clone();
    cut["omitted"] = json!({"turns": 3, "events": 6});
    let none = json!({"ask": "recall", "returned": [], "count": 0,
        "omitted": {"turns": 4, "events": 8}});
    let told = |recall: &Value| {
        let close = json!({"close": "clean", "reply": null});
        let record = turn("q", &[("recall", recall.clone())], close);
        let step = exchanges(&read(&record))[0]["steps"][0].clone();
        (step["omitted"].clone(), page(&record))
    };

    let (omitted, said) = told(&whole);
    assert_eq!(omitted, Value::Null);
    assert!(!said.contains("conversation so far"), "{said}");

    let (omitted, said) = told(&cut);
    assert_eq!(omitted, json!({"turns": 3, "events": 6}));
    assert!(
        said.contains(
            "for the conversation so far, and was not given all of it, since the whole was \
             too large. The oldest turns were left out. Turns left out: 3.\n"
        ),
        "{said}"
    );

    let (omitted, said) = told(&none);
    assert_eq!(omitted, json!({"turns": 4, "events": 8}));
    assert!(
        said.contains(
            "and was given none of it, since its newest turn alone was too large. Turns left \
             out: 4.\n"
        ),
        "{said}"
    );
}

/// **An answer too large to give is told with its ask and both sizes**, in a
/// turn and in none.
///
/// Perturbation: leave out one of the three and this fails.
#[test]
fn an_answer_past_its_bound_is_told_with_its_ask_and_sizes() {
    let account = json!({"organ": "state", "ask": "shape", "bytes": 1_048_577, "bound": 1_048_576});
    let fault = |case: &str| ("fault", json!({"case": case, "account": account}));
    let mut record = turn(
        "q",
        &[fault("state_answer_past_bound")],
        json!({"close": "clean", "reply": null}),
    );
    let (kind, payload) = fault("state_answer_past_bound");
    let more = json!({"session": "s", "run": "r", "turn": null, "sequence": "5", "kind": kind,
        "payload": payload});
    record.push_str(&format!("{more}\n"));
    let lines = read(&record);
    let steps = &exchanges(&lines)[0]["steps"];
    assert_eq!(steps[0]["account"], account);
    assert_eq!(lines[2]["line"], "between");
    assert_eq!(lines[2]["step"]["account"], account);
    let page = page(&record);
    let said = "Something went wrong here (state_answer_past_bound). The agent's memory had an \
                answer too large to give, to the ask shape. It was 1048577 bytes long, and \
                1048576 is the most that fits.\n";
    assert_eq!(page.matches(said).count(), 2, "{page}");
}

/// **A fault with a sentence of its own hides no member of its account**: one
/// that the sentence does not tell stands below it by its name and its value, and
/// one that it tells does not stand there again. So does a member whose value the
/// sentence cannot tell, and a refused line's `detail`.
///
/// Perturbations: give any of the three sentences alone and this fails; take any
/// member as told whatever its value is and it does; say of a place that the
/// record holds that it is not known and it does; show the members that the
/// sentence tells and it does.
#[test]
fn a_fault_with_its_own_sentence_hides_no_member() {
    let told = |kind: &'static str, payload: Value| {
        let middle = [(kind, payload)];
        page(&turn(
            "q",
            &middle,
            json!({"close": "clean", "reply": null}),
        ))
    };
    let lost = |account: Value| told("fault", json!({"case": "state_lost", "account": account}));
    let sentence = "The agent's memory lost some of what this record holds, and from where on is \
                    not known. It may have been short in any exchange above.";
    // Neither sentence says which of the two was lost.
    let said = lost(
        json!({"organ": "state", "lost": "seam", "first_missing": null,
        "memory": "the box had none left", "name": "state-2"}),
    );
    let rest = " The record says of it:\n    lost: seam\n    memory: the box had none left\n    \
                name: state-2\n\n";
    assert!(said.contains(&format!("{sentence}{rest}")), "{said}");
    // A place that the record holds is shown, and is not said to be unknown.
    let said = lost(json!({"organ": "state", "lost": "tee", "first_missing": "41"}));
    let rest = "had stopped taking in what this record holds. The record says of it:\n    \
                first_missing: 41\n    lost: tee\n\n";
    assert!(said.contains(rest), "{said}");
    assert!(!said.contains("is not known"), "{said}");
    let said = told("fault", json!({"case": "state_lost"}));
    assert!(said.contains(&format!("{sentence}\n")), "{said}");
    let odd = lost(json!({"organ": "other", "lost": "half", "first_missing": 7}));
    for member in ["organ: other", "lost: half", "first_missing: 7"] {
        assert!(odd.contains(&format!("    {member}\n")), "{odd}");
    }
    assert!(!odd.contains("is not known"), "{odd}");
    let bare = lost(json!("a text"));
    assert!(bare.contains("    account: a text\n"), "{bare}");

    let past = |account: Value| {
        let case = "state_answer_past_bound";
        told("fault", json!({"case": case, "account": account}))
    };
    let said = past(
        json!({"organ": "state", "ask": "shape", "bytes": 9, "bound": 8,
        "name": "state-2"}),
    );
    let rest = "to the ask shape. It was 9 bytes long, and 8 is the most that fits. The record \
                says of it:\n    name: state-2\n";
    assert!(said.contains(rest), "{said}");
    let said = past(json!({"organ": "state", "ask": "shape", "bytes": 9}));
    let rest = "to the ask shape. The record says of it:\n    bytes: 9\n";
    assert!(said.contains(rest), "{said}");

    let said = past(json!({"organ": "other", "ask": null, "bytes": 9, "bound": "8"}));
    let rest = "too large to give. The record says of it:\n    ask: null\n    bound: 8\n    \
                bytes: 9\n    organ: other\n";
    assert!(said.contains(rest), "{said}");

    let line = json!({"seam": "world", "case": "unreadable", "detail": "no such word"});
    let said = told("refusal", line);
    let rest = "A message was refused here (unreadable). The record says of it:\n    detail: no \
                such word\n";
    assert!(said.contains(rest), "{said}");
}

/// **What the record says went wrong crosses as it was recorded**: the whole
/// `account` of a fault, and of a refusal its `name`, `code` and `detail`, in a
/// turn and in none. The text has each of them, and the turn's digest is of the
/// record's own lines.
///
/// Perturbations: take any of the four from what is shown and this fails; spell
/// the account anew and it does; leave either out of the text and it does.
#[test]
fn the_recorded_error_crosses_as_it_was_recorded() {
    let broke = json!({"case": "loop_broken",
        "account": {"reason": "ValueError: no such row", "last_word": {"at": 7}}});
    let consult = json!({"seam": "consult", "name": "second", "asked": {"ask": "open"},
        "refusal": {"kind": "not_open"}});
    let placed = json!({"seam": "placement", "assembly_id": "4", "code": "invalid_cut",
        "detail": "the cut is past the end"});
    let middle = [
        ("fault", broke.clone()),
        ("refusal", consult),
        ("refusal", placed),
        ("fault", json!({"case": "listener_lost"})),
    ];
    let spelled = turn("q", &middle, json!({"close": "clean", "reply": null}))
        .replace(r#""at":7"#, r#""at":7.0e0"#)
        + &turnless(9, "fault", broke);
    let lines = read(&spelled);
    let steps = &exchanges(&lines)[0]["steps"];
    assert_eq!(steps[0]["account"]["reason"], "ValueError: no such row");
    assert_eq!(steps[1]["name"], "second");
    assert_eq!(steps[1]["refusal"]["kind"], "not_open");
    assert_eq!(steps[2]["code"], "invalid_cut");
    assert_eq!(steps[2]["detail"], "the cut is past the end");
    assert_eq!(steps[3].get("account"), None);
    assert_eq!(lines[2]["step"]["account"]["last_word"]["at"], 7);
    let raw = String::from_utf8(chat(&["-"], &spelled).stdout).unwrap();
    assert!(raw.contains(r#""last_word":{"at":7.0e0}"#), "{raw}");

    let page = page(&spelled);
    for said in [
        "Something went wrong here (loop_broken). The record says of it:\n",
        "    reason: ValueError: no such row\n",
        "A step was refused here ({\"kind\":\"not_open\"}). The record says of it:\n",
        "    name: second\n",
        "A step was refused here (placement). The record says of it:\n",
        "    code: invalid_cut\n    detail: the cut is past the end\n",
        "Something went wrong here (listener_lost).\n",
    ] {
        assert!(page.contains(said), "{said}: {page}");
    }
}
