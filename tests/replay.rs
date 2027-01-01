//! conforms: analysis-a-context-not-told-is-refused
//! `replay-plan`, the cut of `derive` and what a diagnostic preload is fed,
//! per `weaver-analysis-Spec` section 15. Every record here is made up.

use std::process::{Command, Output, Stdio};

use serde_json::value::RawValue;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use weaver_analysis::parse_record;
use weaver_analysis::replay::{fed, fits};

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-replay-{}-{}",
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
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn refusal(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "nothing is written before a refusal");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

const PROMPT: &str = "You are a careful garden helper.";
const SEED: &str = "r-seed";
const CHAT: &str = "r-chat";

type Said = (&'static str, Option<&'static str>, Value);

/// A run's lines, numbered from 0.
fn lines(run: &str, events: &[Said]) -> String {
    let line = |(at, (kind, turn, payload)): (usize, &Said)| {
        let line = json!({
            "session": "garden", "run": run, "turn": turn, "sequence": at.to_string(),
            "kind": kind, "wall_ms": 1_797_758_101_000_u64 + at as u64, "payload": payload,
        });
        format!("{line}\n")
    };
    events.iter().enumerate().map(line).collect()
}

fn message(role: &str, text: &str) -> Value {
    json!({"role": role, "content": [{"type": "text", "text": text}]})
}

/// The run that entered the prompt and asked nothing.
fn seeding() -> String {
    lines(
        SEED,
        &[
            (
                "load",
                None,
                json!({"tee": {"all_kinds": true, "keys": []}}),
            ),
            ("message.system", None, message("system", "Not the one.")),
            ("message.system", None, message("system", PROMPT)),
        ],
    )
}

/// One turn that asks the model once.
fn turn(name: &'static str, asks: &str) -> Vec<Said> {
    let name = Some(name);
    vec![
        (
            "turn.started",
            name,
            json!({"request": asks, "loop": "chat"}),
        ),
        ("message.user", name, message("user", asks)),
        (
            "model.request",
            name,
            json!({
                "rendered": format!("<|user|>{asks}<|assistant|>"), "template": "chatml",
                "sampling": {
                    "temperature": 0.7, "top_k": 40, "top_p": 0.9, "repetition_penalty": 1.0,
                    "repetition_window": 64, "seed": 7, "generation_seed": 11
                },
                "stop": {"max_tokens": 256}
            }),
        ),
        (
            "model.output",
            name,
            json!({"emission": "Yes.", "capacity": 4096}),
        ),
        (
            "model.measurement",
            name,
            json!({"input_tokens": [1, 2], "output_tokens": [3], "model": "made-up", "weights_hash": "ab"}),
        ),
        ("message.assistant", name, message("assistant", "Yes.")),
        ("turn.closed", name, json!({"outcome": "completed"})),
    ]
}

fn flush() -> Said {
    (
        "flush",
        None,
        json!({"resident_before": 9, "resident_after": 3}),
    )
}

/// What the loop asked for, by name.
fn ask(what: &str) -> Said {
    ("loop.ask", None, json!({"ask": what}))
}

fn recall(verb: &str, returned: Value, seated: Value) -> Said {
    let mut payload = json!({"ask": {"verb": verb}, "returned": returned});
    if !seated.is_null() {
        payload["seated"] = seated;
    }
    ("recall", None, payload)
}

/// A run of three turns that opened under the prompt the seeding entered.
fn chat() -> Vec<Said> {
    let sha = format!("{:x}", Sha256::digest(PROMPT.as_bytes()));
    let named = json!([{"run": SEED, "sequence": "2", "kind": "message.system"}]);
    let mut events = vec![
        (
            "load",
            None,
            json!({"tee": {"all_kinds": true, "keys": []}}),
        ),
        recall("identity", named, json!([sha])),
    ];
    for (name, asks) in [
        ("t-1", "Shall I water?"),
        ("t-2", "And feed?"),
        ("t-3", "And prune?"),
    ] {
        events.extend(turn(name, asks));
    }
    events
}

/// Marks of `turns` made by the verb itself.
fn marks(records: &[&str], turns: &[(&str, &str, &str)]) -> String {
    let made = |(turn, says, by): &(&str, &str, &str)| {
        let mut all = vec!["mark"];
        all.extend(records);
        all.extend(["--run", CHAT, "--turn", turn, "--as", says, "--by", by]);
        let out = verb(&all);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    turns.iter().map(made).collect()
}

/// The lines of a plan and its status.
fn plan(marks: &str, records: &[&str]) -> (Vec<Value>, Option<i32>) {
    let mut all = vec!["replay-plan", marks];
    all.extend(records);
    all.extend(["--as", "again", "--devices", "0,1"]);
    let out = verb(&all);
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert!(
        !lines.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    (lines, out.status.code())
}

fn arguments(of: &Value) -> Vec<&str> {
    of.as_array()
        .unwrap()
        .iter()
        .map(|one| one.as_str().unwrap())
        .collect()
}

/// The replay's answer as WeaverAgent's member writes it, from the stream a
/// preload wrote: every event whole behind the ask's name.
fn answer(stream: &str) -> String {
    let frames: Vec<&str> = stream.lines().collect();
    let events: Vec<Box<RawValue>> = frames[1..frames.len() - 1]
        .iter()
        .map(|frame| serde_json::from_str(frame).unwrap())
        .collect();
    let events = serde_json::to_string(&events).unwrap();
    format!("{{\"answer\":{{\"replay\":{{\"events\":{events}}}}}}}\n")
}

#[test]
fn a_marked_turn_gets_the_two_calls_that_replay_it() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let record = scratch.write("chat", &lines(CHAT, &chat()));
    let other = scratch.write("other", &lines("r-other", &turn("t-1", "Elsewhere?")));
    let made = marks(
        &[&record],
        &[
            ("t-2", "correct", "Robin"),
            ("t-2", "replay", "Robin"),
            ("t-2", "replay", "Alex"),
        ],
    );
    let file = scratch.write("marks", &made);
    let (lines, status) = plan(&file, &[&other, &seed, &record]);
    assert_eq!(status, Some(0), "{lines:?}");
    assert_eq!(lines.len(), 2);
    let line = &lines[0];
    assert_eq!(line["header"]["verb"], "replay-plan");
    let said = |name: &str| line[name].clone();
    assert_eq!(
        json!([
            said("line"),
            said("run"),
            said("turn"),
            said("marks"),
            said("state"),
            said("session")
        ]),
        json!(["replay", CHAT, "t-2", [2, 3], "ready", "again"])
    );
    assert_eq!(json!([said("turns"), said("generations")]), json!([2, 2]));
    assert_eq!(
        said("derive"),
        json!([
            "derive",
            record,
            "--through",
            "r-chat:2",
            "--devices",
            "0,1",
            "--as",
            "again"
        ])
    );
    assert_eq!(
        said("preload"),
        json!([
            "preload",
            seed,
            record,
            "-",
            "--diagnostic",
            "--through",
            "r-chat:2",
            "--as",
            "again"
        ])
    );
    let total = &lines[1];
    assert_eq!(
        json!([
            total["line"],
            total["replays"],
            total["ready"],
            total["refused"],
            total["bound"]
        ]),
        json!(["total", 1, 1, 0, 16_777_216])
    );
    assert_eq!(total["file"]["bytes"], made.len());

    // The calls work as they are printed, and feed what the plan counted.
    let declared = verb(&arguments(&line["derive"]));
    assert!(declared.status.success(), "{declared:?}");
    let declared = String::from_utf8(declared.stdout).unwrap();
    assert!(declared.contains("session = \"again\""), "{declared}");
    let sent = verb(&arguments(&line["preload"]));
    assert!(sent.status.success(), "{sent:?}");
    let stream = String::from_utf8(sent.stdout).unwrap();
    assert_eq!(said("bytes"), answer(&stream).len());
    let events: Vec<Value> = stream
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let events = &events[1..events.len() - 1];
    let elsewhere: Vec<&Value> = events
        .iter()
        .filter(|event| event["envelope"]["run"] != CHAT)
        .collect();
    assert_eq!(
        elsewhere.len(),
        1,
        "the prompt and nothing else of another run"
    );
    assert_eq!(elsewhere[0]["envelope"]["run"], SEED);
    assert_eq!(elsewhere[0]["envelope"]["session"], "again");
    assert_eq!(elsewhere[0]["pairs"], message("system", PROMPT));
    assert!(
        events
            .iter()
            .all(|event| event["envelope"]["turn"] != "t-3")
    );
    let recall = events
        .iter()
        .find(|event| event["envelope"]["kind"] == "recall")
        .unwrap();
    assert!(recall["pairs"]["seated"].is_array() && recall["pairs"]["ask"].is_object());
}

#[test]
fn several_marked_turns_get_a_session_each_and_a_refused_mark_none() {
    let scratch = Scratch::new();
    let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, &chat())));
    let mut made = marks(
        &[&record],
        &[("t-3", "replay", "Robin"), ("t-1", "replay", "Robin")],
    );
    let mut stale: Value =
        serde_json::from_str(&marks(&[&record], &[("t-2", "replay", "Alex")])).unwrap();
    stale["turn_sha256"] = "00".into();
    made += &format!("{stale}\n");
    let (lines, status) = plan(&scratch.write("marks", &made), &[&record]);
    assert_eq!(status, Some(1));
    let of =
        |name: &str| -> Vec<Value> { lines[..3].iter().map(|line| line[name].clone()).collect() };
    assert_eq!(json!(of("turn")), json!(["t-3", "t-1", "t-2"]));
    assert_eq!(json!(of("state")), json!(["ready", "ready", "refused"]));
    assert_eq!(json!(of("session")), json!(["again-1", "again-2", null]));
    assert!(
        lines[2]["why"]
            .as_str()
            .unwrap()
            .contains("is not the one marked")
    );
    assert!(lines[2].get("derive").is_none());
    assert_eq!(lines[3]["refused"], 1);

    // No turn marked for replay is no fault.
    let none = scratch.write("none", &marks(&[&record], &[("t-1", "correct", "Robin")]));
    let (lines, status) = plan(&none, &[&record]);
    assert_eq!((lines.len(), status), (1, Some(0)));
    assert_eq!(lines[0]["replays"], 0);
    // Nor is one that was taken back.
    let one = marks(&[&record], &[("t-1", "replay", "Robin")]);
    let back = one.replacen(
        "\"mark\":\"replay\"",
        "\"mark\":\"replay\",\"withdrawn\":true",
        1,
    );
    let taken = scratch.write("taken", &format!("{one}{back}"));
    assert_eq!(plan(&taken, &[&record]).0[0]["replays"], 0);
}

/// **A flush owes no recall once the state was lost**, in the turn the fault
/// follows and after it, and one in an earlier turn still does.
///
/// Perturbation: pass the fault by, let it excuse every flush, or take any
/// fault for it, and this fails.
#[test]
fn a_flush_owes_no_recall_once_the_state_was_lost() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let fault = |case: &str| ("fault", None, json!({"case": case}));
    let refused = |emptied: &'static str, after: &'static str, case: &str, turn: &str| {
        let mut events = chat();
        let at = place(&events, "turn.closed", Some(after)) + 1;
        events.insert(at, fault(case));
        let at = place(&events, "model.request", Some(emptied));
        let (kind, _, payload) = flush();
        events.insert(at, (kind, Some(emptied), payload));
        let record = scratch.write("chat", &lines(CHAT, &events));
        let marks = scratch.write("marks", &marks(&[&record], &[(turn, "replay", "Robin")]));
        let line = plan(&marks, &[&seed, &record]).0[0].clone();
        line["why"].as_str().map(str::to_owned)
    };
    for turn in ["t-2", "t-3"] {
        assert_eq!(refused("t-2", "t-2", "state_lost", turn), None, "{turn}");
        let other = refused("t-2", "t-2", "loop_broken", turn).unwrap();
        assert!(other.contains("with no recall between them"), "{other}");
    }
    assert_eq!(refused("t-3", "t-1", "state_lost", "t-3"), None);
    for turn in ["t-1", "t-2", "t-3"] {
        let earlier = refused("t-1", "t-2", "state_lost", turn).unwrap();
        assert!(earlier.contains("with no recall between them"), "{earlier}");
    }
}

/// **The turn that met the loss may have asked the model nothing**, and a
/// flush in the turn before it still owes its recall. One in the silent turn
/// itself owes none.
///
/// **A preload made with no plan names the silent turn too**, by its close and
/// nothing of its payload: the replay takes the last turn named before the
/// fault for the one that met the loss.
///
/// Perturbation: read the last turn that asked for the one that met the loss, or
/// drop `turn.closed` from the election, and this fails.
#[test]
fn a_silent_turn_that_met_the_loss_excuses_no_earlier_flush() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    for (emptied, refuses) in [("t-1", true), ("t-2", false)] {
        let mut events = chat();
        events.retain(|(kind, turn, _)| {
            *turn != Some("t-2") || matches!(*kind, "turn.started" | "turn.closed")
        });
        let closed = place(&events, "turn.closed", Some("t-2"));
        events.insert(closed + 1, ("fault", None, json!({"case": "state_lost"})));
        let before = match refuses {
            true => place(&events, "model.request", Some("t-1")),
            false => closed,
        };
        let (kind, _, payload) = flush();
        events.insert(before, (kind, Some(emptied), payload));
        let record = scratch.write("chat", &lines(CHAT, &events));
        let marks = scratch.write("marks", &marks(&[&record], &[("t-3", "replay", "Robin")]));
        let line = plan(&marks, &[&seed, &record]).0[0].clone();
        let why = line["why"].as_str().unwrap_or_default();
        assert_eq!(
            why.contains("with no recall between them"),
            refuses,
            "{line}"
        );

        let whole = ["preload", &record, "-", "--diagnostic", "--as", "again"];
        let sent = verb(&whole);
        assert_eq!(line["state"] == "ready", !refuses, "{line}");
        if refuses {
            assert!(refusal(&sent).contains(why), "{sent:?}");
            continue;
        }
        assert!(sent.status.success(), "{sent:?}");
        let stream = String::from_utf8(sent.stdout).unwrap();
        let frames: Vec<Value> = stream
            .lines()
            .map(|frame| serde_json::from_str(frame).unwrap())
            .collect();
        let fault = frames
            .iter()
            .position(|frame| frame["pairs"]["case"] == "state_lost")
            .unwrap();
        let named = frames[..fault]
            .iter()
            .rfind(|frame| frame["envelope"]["turn"].is_string())
            .unwrap();
        assert_eq!(named["envelope"]["turn"], "t-2", "{stream}");
        assert_eq!(named["envelope"]["kind"], "turn.closed", "{stream}");
        assert_eq!(named["pairs"], json!({}), "{stream}");
    }
}

/// **A turn that changed a row is replayed from what the model was shown**, and
/// the change is not fed: what crosses is the same with it as without. A turn
/// that asked the model nothing is refused as any other such turn.
///
/// Perturbation: feed a replay the kinds of a change and this fails.
#[test]
fn a_replay_is_fed_no_change_of_a_row() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let row = json!({"table": "notes", "write": "w", "values": {"id": 7},
        "before": {"id": 7}, "origin": "loop"});
    let asked = json!({"ask": "change_state", "value": {"landed": true},
        "written": {"run": CHAT, "sequence": 9}});
    let changed = |events: &mut Vec<Said>, turn: &'static str| {
        let at = place(events, "turn.closed", Some(turn));
        let ask = ("loop.ask", Some(turn), asked.clone());
        events.splice(at..at, [("state.change", Some(turn), row.clone()), ask]);
    };
    let mut events = chat();
    changed(&mut events, "t-1");
    changed(&mut events, "t-2");
    let record = scratch.write("chat", &lines(CHAT, &events));
    let all = marks(&[&record], &[("t-2", "replay", "Robin")]);
    let line = plan(&scratch.write("marks", &all), &[&seed, &record]).0[0].clone();
    assert_eq!(line["state"], "ready", "{line}");
    let sent = verb(&arguments(&line["preload"]));
    let stream = String::from_utf8(sent.stdout).unwrap();
    assert!(stream.contains("model.request") && !stream.contains("state.change"));

    let mut events = chat();
    events.retain(|(kind, turn, _)| *turn != Some("t-3") || kind.starts_with("turn."));
    changed(&mut events, "t-3");
    let record = scratch.write("chat", &lines(CHAT, &events));
    let all = marks(&[&record], &[("t-3", "replay", "Robin")]);
    let line = plan(&scratch.write("marks", &all), &[&seed, &record]).0[0].clone();
    assert_eq!(line["state"], "refused", "{line}");
    let why = line["why"].as_str().unwrap();
    assert!(why.contains("asked the model for nothing"), "{why}");
}

/// **A cut at a turn that asked the model nothing is refused, and no stream is
/// written**: the turn holds no generation, so there is nothing of it to replay.
/// Such a turn before the cut is passed over, and one that a person stopped is
/// fed like any other, since the model had begun.
///
/// Perturbation: ask nothing of the cut's turn, take any line of the turn for an
/// ask, take another turn's ask for its own, or refuse a turn by its close, and
/// this fails.
#[test]
fn a_cut_at_a_turn_that_asked_nothing_is_refused() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let cut = |record: &str, turn: &str| {
        let through = format!("{CHAT}:{turn}");
        let mut all = vec!["preload", &seed, record, "-", "--diagnostic"];
        all.extend(["--through", &through, "--as", "again"]);
        verb(&all)
    };
    let own_words = |kind: &str| matches!(kind, "turn.started" | "turn.closed");
    let refused_ask = |kind: &str| own_words(kind) || kind == "message.user";
    let cases: [&dyn Fn(&str) -> bool; 2] = [&own_words, &refused_ask];
    for keeps in cases {
        let mut events = chat();
        events.retain(|(kind, turn, _)| *turn != Some("t-2") || keeps(kind));
        // A line that crosses and is no ask of the model.
        let at = place(&events, "turn.closed", Some("t-2"));
        let looked = json!({"ask": "query", "value": []});
        events.insert(at, ("loop.ask", Some("t-2"), looked));
        let record = scratch.write("chat", &lines(CHAT, &events));

        let out = cut(&record, "2");
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        let said: Value = serde_json::from_str(&refusal(&out)).unwrap();
        assert_eq!(said["reason"], "not_asked", "{said}");
        let why = said["analysis_refusal"].as_str().unwrap();
        assert!(why.starts_with("turn t-2 asked the model"), "{why}");

        for turn in ["1", "3"] {
            assert!(cut(&record, turn).status.success(), "{turn}");
        }
    }
    let mut events = chat();
    let at = place(&events, "turn.closed", Some("t-2"));
    events[at].2 = json!({"close": "stopped", "reason": "directive"});
    let record = scratch.write("chat", &lines(CHAT, &events));
    let out = cut(&record, "2");
    assert!(out.status.success(), "{out:?}");
    let stream = String::from_utf8(out.stdout).unwrap();
    assert_eq!(stream.matches("model.request\"").count(), 3, "{stream}");
}

/// **The fault crosses with the turn it follows and with no earlier one**, in
/// the call the plan prints, and the plan counts its bytes.
///
/// Perturbation: cut at the turn's close, or carry the fault with any turn, and
/// this fails.
#[test]
fn the_fault_of_a_lost_state_is_fed_with_the_turn_it_follows() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let mut events = chat();
    let at = place(&events, "turn.closed", Some("t-2")) + 1;
    let fault = json!({"case": "state_lost", "account": {"first_missing": "9"}});
    events.insert(at, ("fault", None, fault));
    let record = scratch.write("chat", &lines(CHAT, &events));
    for (turn, faults) in [("t-1", 0), ("t-2", 1), ("t-3", 1)] {
        let marks = scratch.write("marks", &marks(&[&record], &[(turn, "replay", "Robin")]));
        let line = &plan(&marks, &[&seed, &record]).0[0];
        let sent = verb(&arguments(&line["preload"]));
        assert!(sent.status.success(), "{sent:?}");
        let stream = String::from_utf8(sent.stdout).unwrap();
        let held = stream.matches("state_lost").count();
        assert_eq!(held, faults, "{turn}: {stream}");
        assert_eq!(line["bytes"], answer(&stream).len(), "{turn}");
    }
}

/// **A generation that drew nothing is planned like any other**, in the marked
/// turn or an earlier one, and crosses with its empty list.
///
/// Perturbation: refuse an empty `output_tokens` and this fails.
#[test]
fn a_generation_that_drew_nothing_is_replayed() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    for (empty, turn) in [("t-2", "t-2"), ("t-1", "t-3")] {
        let mut events = chat();
        let at = place(&events, "model.measurement", Some(empty));
        events[at].2["output_tokens"] = json!([]);
        let record = scratch.write("chat", &lines(CHAT, &events));
        let marks = scratch.write("marks", &marks(&[&record], &[(turn, "replay", "Robin")]));
        let line = &plan(&marks, &[&seed, &record]).0[0];
        assert_eq!(line["state"], "ready", "{line}");
        let sent = verb(&arguments(&line["preload"]));
        assert!(sent.status.success(), "{sent:?}");
        let stream = String::from_utf8(sent.stdout).unwrap();
        assert_eq!(stream.matches(r#""output_tokens":[]"#).count(), 1);
    }
}

/// Where a turn's first event of a kind stands.
fn place(events: &[Said], kind: &str, turn: Option<&str>) -> usize {
    let is = |event: &Said| event.0 == kind && event.1 == turn;
    events.iter().position(is).unwrap()
}

/// What a replay cannot do is said before it is set up, with its reason.
#[test]
fn a_replay_that_cannot_work_is_refused_with_its_reason() {
    let first = |kind: &'static str| {
        move |events: &mut Vec<Said>| {
            let at = place(events, kind, Some("t-1"));
            events.remove(at);
        }
    };
    let lacks = |kind: &'static str, member: &'static str| {
        move |events: &mut Vec<Said>| {
            let at = place(events, kind, Some("t-1"));
            events[at].2.as_object_mut().unwrap().remove(member);
        }
    };
    let before_second = |said: Vec<Said>| {
        move |events: &mut Vec<Said>| {
            let at = place(events, "turn.started", Some("t-2"));
            events.splice(at..at, said.clone());
        }
    };
    type Change = Box<dyn Fn(&mut Vec<Said>)>;
    let cases: Vec<(&str, Change)> = vec![
        (
            "was never measured",
            Box::new(|events| {
                let at = place(events, "model.measurement", Some("t-2"));
                events.remove(at);
            }),
        ),
        (
            "asks before its earlier ask was measured",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                let again = events[at].clone();
                events.insert(at, again);
            }),
        ),
        (
            "turn t-1 asks and was never measured",
            Box::new(first("model.measurement")),
        ),
        ("measured with no ask", Box::new(first("model.request"))),
        (
            "holds no template",
            Box::new(lacks("model.request", "template")),
        ),
        (
            "holds no weights_hash",
            Box::new(lacks("model.measurement", "weights_hash")),
        ),
        (
            "holds no sampling.top_p",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]
                    .as_object_mut()
                    .unwrap()
                    .remove("top_p");
            }),
        ),
        (
            "with no recall between them",
            Box::new(before_second(vec![flush()])),
        ),
        (
            "holds no resident_after",
            Box::new(before_second(vec![
                ("flush", None, json!({"resident_before": 9})),
                recall("recall", json!([]), Value::Null),
            ])),
        ),
        (
            "holds no from",
            Box::new(before_second(vec![(
                "elision",
                None,
                json!({"resident_before": 9, "resident_after": 3}),
            )])),
        ),
        (
            "falls inside a generation",
            Box::new(|events| {
                let at = place(events, "model.output", Some("t-1"));
                let recalled = recall("recall", json!([]), Value::Null);
                events.splice(at..at, [flush(), recalled]);
            }),
        ),
        (
            "did not record the prompt",
            Box::new(before_second(vec![(
                "fault",
                None,
                json!({"case": "identity_prefix_unrecorded"}),
            )])),
        ),
        (
            "is not the one the run says",
            Box::new(|events| {
                events[1].2["seated"] = json!(["00"]);
            }),
        ),
        (
            "give that run's record too",
            Box::new(|events| {
                events[1].2["returned"][0]["run"] = "r-lost".into();
            }),
        ),
        (
            // An event of that run which is no prompt.
            "holds no prompt there",
            Box::new(|events| {
                events[1].2["returned"][0]["sequence"] = "0".into();
            }),
        ),
        (
            // The recall of another ask accounts for no flush.
            "with no recall between them",
            Box::new(before_second(vec![
                flush(),
                recall("identity", json!([]), Value::Null),
            ])),
        ),
        (
            "holds no rendered",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["rendered"] = json!(1);
            }),
        ),
        (
            "holds no sampling.top_k",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]["top_k"] = json!(40.0);
            }),
        ),
        (
            "holds no sampling.top_k",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]["top_k"] = json!(4_294_967_296_u64);
            }),
        ),
        (
            "holds no sampling.repetition_window",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]["repetition_window"] = json!(-1);
            }),
        ),
        (
            "holds no sampling.temperature",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]["temperature"] = json!("warm");
            }),
        ),
        (
            "holds no sampling.seed",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]["seed"] = json!(7.0);
            }),
        ),
        (
            "holds no input_tokens",
            Box::new(|events| {
                let at = place(events, "model.measurement", Some("t-1"));
                events[at].2["input_tokens"] = json!([1.5]);
            }),
        ),
        (
            "holds no output_tokens",
            Box::new(|events| {
                let at = place(events, "model.measurement", Some("t-1"));
                events[at].2["output_tokens"] = json!(null);
            }),
        ),
        (
            "holds no output_tokens",
            Box::new(|events| {
                let at = place(events, "model.measurement", Some("t-1"));
                events[at].2["output_tokens"] = json!([4_294_967_296_u64]);
            }),
        ),
        (
            "holds no model",
            Box::new(|events| {
                let at = place(events, "model.measurement", Some("t-1"));
                events[at].2["model"] = json!(null);
            }),
        ),
        (
            "holds no resident_before",
            Box::new(before_second(vec![
                (
                    "flush",
                    None,
                    json!({"resident_before": -1, "resident_after": 3}),
                ),
                recall("recall", json!([]), Value::Null),
            ])),
        ),
        // The recall of the replay port accounts for no flush.
        (
            "with no recall between them",
            Box::new(before_second(vec![
                flush(),
                recall("replay", json!([]), Value::Null),
            ])),
        ),
        (
            "goes on after another turn began",
            Box::new(|events| {
                let at = place(events, "turn.closed", Some("t-2"));
                events.splice(at..at, turn("t-1", "Again?")[2..5].to_vec());
            }),
        ),
        (
            "a flush names a turn after another turn began",
            Box::new(|events| {
                let at = place(events, "turn.closed", Some("t-2"));
                let (kind, _, payload) = flush();
                events.insert(at, (kind, Some("t-1"), payload));
            }),
        ),
        (
            "a model.request names no turn",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].1 = None;
            }),
        ),
        (
            "a model.measurement names no turn",
            Box::new(|events| {
                let at = place(events, "model.measurement", Some("t-1"));
                events[at].1 = None;
            }),
        ),
        // A recall that names no digest vouches for no prompt of another run.
        (
            "does not say by digest which",
            Box::new(|events| {
                events[1].2.as_object_mut().unwrap().remove("seated");
            }),
        ),
        (
            "does not say by digest which",
            Box::new(|events| {
                events[1].2["seated"] = Value::Null;
            }),
        ),
        (
            "asked the model for nothing",
            Box::new(|events| {
                for kind in ["model.request", "model.output", "model.measurement"] {
                    let at = place(events, kind, Some("t-2"));
                    events.remove(at);
                }
            }),
        ),
        (
            "no declaration can be derived",
            Box::new(|events| {
                let at = place(events, "model.request", Some("t-1"));
                events[at].2["sampling"]["seed"] = json!(8);
            }),
        ),
    ];
    let scratch = Scratch::new();
    for (reason, change) in cases {
        let mut events = chat();
        change(&mut events);
        let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, &events)));
        let file = scratch.write("marks", &marks(&[&record], &[("t-2", "replay", "Robin")]));
        let (lines, status) = plan(&file, &[&record]);
        assert_eq!(
            (status, &lines[0]["state"]),
            (Some(1), &json!("refused")),
            "{reason}"
        );
        let why = lines[0]["why"].as_str().unwrap();
        assert!(why.contains(reason), "{reason}: {why}");
        let word = match reason {
            "give that run's record too" => "prompt_run_not_held",
            "did not record the prompt"
            | "is not the one the run says"
            | "holds no prompt there"
            | "does not say by digest which" => "prompt_not_known",
            "asked the model for nothing" => "not_asked",
            "with no recall between them" => "context_not_known",
            _ => "not_replayable",
        };
        assert_eq!(lines[0]["reason"], word, "{reason}");
        let named = (word == "prompt_run_not_held").then(|| json!(["r-lost"]));
        assert_eq!(lines[0].get("runs_not_held"), named.as_ref(), "{reason}");
    }
    // What stands in the way of none of it.
    let recalled = recall("recall", json!([]), Value::Null);
    let passes: Vec<Change> = vec![
        Box::new(before_second(vec![flush(), recalled])),
        Box::new(move |events| {
            events[0].2["turn_context"] = "independent".into();
            before_second(vec![flush()])(events);
        }),
        // After the marked turn, so no part of its replay.
        Box::new(|events| {
            let at = place(events, "model.request", Some("t-3"));
            events[at].2["sampling"]["seed"] = json!(8);
            events[at].2.as_object_mut().unwrap().remove("template");
        }),
        // A run whose prompt is its own.
        Box::new(|events| {
            events[1] = ("message.system", None, message("system", "Mine."));
        }),
        // One whose recall names its own prompt.
        Box::new(|events| {
            events[1].2["returned"] = json!([{"run": CHAT, "sequence": "1"}]);
            events.insert(1, ("message.system", None, message("system", PROMPT)));
        }),
        // A run that records no recall at all owes none for its flush.
        Box::new(move |events| {
            events[1] = ("message.system", None, message("system", "Mine."));
            before_second(vec![flush()])(events);
        }),
        // One that holds its own prompt beside the other run's, and names
        // its own alone.
        Box::new(|events| {
            events[1].2["seated"] = json!([format!("{:x}", Sha256::digest(b"Mine."))]);
            events.insert(1, ("message.system", None, message("system", "Mine.")));
        }),
        // A prompt of its own needs no digest.
        Box::new(|events| {
            events[1] = recall("identity", json!([]), Value::Null);
            events.insert(1, ("message.system", None, message("system", "Mine.")));
        }),
    ];
    for (at, change) in passes.into_iter().enumerate() {
        let mut events = chat();
        change(&mut events);
        let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, &events)));
        let file = scratch.write("marks", &marks(&[&record], &[("t-2", "replay", "Robin")]));
        let (lines, status) = plan(&file, &[&record]);
        assert_eq!(status, Some(0), "{at}: {}", lines[0]);
    }
}

#[test]
fn an_answer_past_the_bound_names_the_last_turn_inside_it() {
    let events = parse_record(&format!("{}{}", seeding(), lines(CHAT, &chat())));
    let sized = |turn: u64, bound: usize| {
        let fed = fed(&events, CHAT, turn).unwrap();
        fits(&fed, &format!("t-{turn}"), "again", bound)
    };
    let [one, two, three] = [1, 2, 3].map(|turn| sized(turn, usize::MAX).unwrap().bytes);
    assert!(one < two && two < three);
    assert_eq!(
        sized(3, three).unwrap().bytes,
        three,
        "a bound is inside itself"
    );
    let last = |bound| {
        let refused = sized(3, bound).unwrap_err();
        assert_eq!(refused.reason, "too_long");
        refused.last_turn
    };
    let why = sized(3, three - 1).unwrap_err().why;
    assert!(
        why.contains(&format!("{three} bytes")) && why.ends_with("to is t-2"),
        "{why}"
    );
    // The turn is a member of its own, absent where none fits.
    assert_eq!(last(two).as_deref(), Some("t-2"));
    assert_eq!(last(two - 1).as_deref(), Some("t-1"));
    assert_eq!(last(one - 1), None);
    assert!(
        sized(3, one - 1)
            .unwrap_err()
            .why
            .ends_with("no turn of the run can be replayed to")
    );
}

#[test]
fn derive_through_a_turn_declares_the_run_as_it_stood() {
    let scratch = Scratch::new();
    let mut events = chat();
    let at = events
        .iter()
        .rposition(|event| event.0 == "model.request")
        .unwrap();
    events[at].2["sampling"]["seed"] = json!(8);
    let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, &events)));
    let own = scratch.write("own", &lines(CHAT, &events));
    let derive = |record: &str, more: &[&str]| {
        let mut all = vec!["derive", record, "--devices", "0", "--as", "again"];
        all.extend(more);
        verb(&all)
    };
    assert!(refusal(&derive(&own, &[])).contains("tunable-values.seed"));
    assert!(refusal(&derive(&own, &["--through", "r-chat:3"])).contains("tunable-values.seed"));
    let cut = derive(&record, &["--through", "r-chat:2"]);
    assert!(cut.status.success(), "{cut:?}");
    assert!(String::from_utf8(cut.stdout).unwrap().contains("seed = 7"));
    for (more, reason) in [
        (&["--through"][..], "takes"),
        (&["--through", "r-chat"], "no colon"),
        (&["--through", "r-chat:x"], "not a number"),
        (&["--through", "r-lost:1"], "no run"),
        (&["--through", "r-chat:9"], "no turn"),
    ] {
        assert!(refusal(&derive(&record, more)).contains(reason), "{more:?}");
    }
}

/// **One run is picked out of a record that holds many**, whole, by `--run`:
/// `derive` reads it alone, and a diagnostic `preload` feeds it with the prompt
/// it opened under. An ordinary one rebuilds the state at its end, so a later
/// run decides nothing.
///
/// Perturbations: leave the other runs' events in either, leave the prompt out,
/// end the run at its first event, take a second cut in silence, or let `derive`
/// not ask whether the run began inside another, and this fails.
#[test]
fn one_run_is_picked_out_of_a_record_that_holds_many() {
    let scratch = Scratch::new();
    let mut other = turn("t-1", "And the shed?");
    other[2].2["sampling"]["seed"] = json!(8);
    // Another run with another rule, whose lines stand among the first one's.
    let rule = json!({"tee": {"all_kinds": false, "keys": []}});
    other.insert(0, ("load", None, rule));
    let (own, other) = (lines(CHAT, &chat()), lines("r-other", &other));
    let (half, rest) = own.split_at(own.match_indices('\n').nth(9).unwrap().0 + 1);
    let many = format!("{}{half}{other}{rest}", seeding());
    let many = scratch.write("many", &many);
    let last = scratch.write("last", &format!("{}{own}{other}", seeding()));
    let alone = scratch.write("alone", &own);
    let both = scratch.write("both", &format!("{}{own}", seeding()));
    let given = |arguments: &[&str]| {
        let out = verb(arguments);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };

    let derive = |record: &str, more: &[&str]| {
        given(
            &[
                &["derive", record, "--devices", "0", "--as", "again"][..],
                more,
            ]
            .concat(),
        )
    };
    let picked = derive(&many, &["--run", CHAT]);
    assert_eq!(picked, derive(&alone, &[]));
    assert!(picked.contains("seed = 7"));
    // The other began while the first was open, and does not say what it is.
    let inside = ["derive", &many, "--devices", "0", "--as", "again"];
    for cut in [["--run", "r-other"], ["--through", "r-other:1"]] {
        let said = refusal(&verb(&[&inside[..], &cut].concat()));
        assert!(said.contains(r#""reason":"runs_overlap""#), "{said}");
    }
    assert!(derive(&last, &["--run", "r-other"]).contains("seed = 8"));

    let replay = ["-", "--diagnostic", "--as", "again"];
    let fed =
        |record: &str, more: &[&str]| given(&[&["preload", record][..], &replay, more].concat());
    let stream = fed(&many, &["--run", CHAT]);
    assert_eq!(stream, fed(&many, &["--through", "r-chat:3"]));
    assert!(stream.contains(PROMPT) && stream.contains("And prune?"));
    assert!(!stream.contains("r-other") && !stream.contains("Not the one."));

    let state = |record: &str, more: &[&str]| {
        given(&[&["preload", record, "-", "--as", "again"][..], more].concat())
    };
    assert_eq!(state(&last, &["--run", CHAT]), state(&both, &[]));
    assert_ne!(state(&last, &["--run", CHAT]), state(&last, &[]));

    for (arguments, reason) in [
        (&["--run"][..], "--run takes <run>"),
        (&["--run", "--as"], "--run takes <run>"),
        (&["--run", "r-lost", "--as", "again"], "no run"),
        (&["--run", CHAT], "distinct"),
        (&["--run", CHAT, "--through", "r-chat:1"], "one cut"),
        (&["--through", "r-chat:1", "--run", CHAT], "one cut"),
    ] {
        let preload = [&["preload", &many, "-"][..], arguments].concat();
        assert!(refusal(&verb(&preload)).contains(reason), "{arguments:?}");
        if reason != "distinct" {
            let derive = [&["derive", &many, "--devices", "0"][..], arguments].concat();
            assert!(refusal(&verb(&derive)).contains(reason), "{arguments:?}");
        }
    }
}

#[test]
fn a_plan_refuses_its_usage_and_what_it_cannot_read() {
    let scratch = Scratch::new();
    let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, &chat())));
    let file = scratch.write("marks", &marks(&[&record], &[("t-1", "replay", "Robin")]));
    let (file, record) = (file.as_str(), record.as_str());
    for (more, reason) in [
        (&[file, record, "--as", "again"][..], "takes <marks>"),
        (&[file, record, "--devices", "0"], "takes <marks>"),
        (&[file, "--as", "again", "--devices", "0"], "takes <marks>"),
        (
            &[file, "-", "--as", "again", "--devices", "0"],
            "takes <marks>",
        ),
        (&[file, record, "--as", "--devices", "0"], "takes <marks>"),
        (
            &[file, record, "--as", "a", "--as", "b", "--devices", "0"],
            "takes <marks>",
        ),
        (
            &[file, record, "--as", "again", "--devices", "0", "--odd"],
            "takes <marks>",
        ),
        (
            &[file, record, "--as", "again", "--devices", "0,x"],
            "not a device ordinal: x",
        ),
        (
            &[record, record, "--as", "again", "--devices", "0"],
            "is no mark",
        ),
        (
            &["absent", record, "--as", "again", "--devices", "0"],
            "do not read",
        ),
    ] {
        let mut all = vec!["replay-plan"];
        all.extend(more);
        assert!(refusal(&verb(&all)).contains(reason), "{more:?}");
    }
    // The source's own name is no name for its replay.
    let out = verb(&[
        "replay-plan",
        file,
        record,
        "--as",
        "garden",
        "--devices",
        "0",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("destination")
    );
}

/// A run's file, each line chained to the one before it, with its `end` or
/// still being written.
fn run_file(record: &str, end: bool) -> String {
    let sha = |text: &str| format!("{:x}", Sha256::digest(text.as_bytes()));
    let run = r#"{"started":"2026-12-20T12:13:36Z","on_full":"mark_gap","buffer":33554432}"#;
    let mut bodies = vec![("run", run)];
    bodies.extend(record.lines().map(|line| ("event", line)));
    if end {
        bodies.push(("end", r#"{"reason":"closed"}"#));
    }
    let mut prev = sha("line 1");
    let mut text = String::new();
    for (at, (name, body)) in bodies.into_iter().enumerate() {
        let line = format!(r#"{{"n":{},"prev":"{prev}","{name}":{body}}}"#, at + 2);
        prev = sha(&line);
        text += &format!("{line}\n");
    }
    text
}

/// A run still being written is not replayed, and one the calls do not read
/// stands in no replay's way.
#[test]
fn only_the_inputs_a_replay_reads_must_have_ended() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let whole = scratch.write("whole", &run_file(&lines(CHAT, &chat()), true));
    let open = scratch.write("open", &run_file(&lines(CHAT, &chat()), false));
    let other = lines("r-other", &turn("t-1", "Elsewhere?"));
    let other = scratch.write("other", &run_file(&other, false));
    let file = scratch.write("marks", &marks(&[&whole], &[("t-2", "replay", "Robin")]));
    let (lines, status) = plan(&file, &[&seed, &whole, &other]);
    assert_eq!(status, Some(0), "{}", lines[0]);
    let (lines, status) = plan(&file, &[&seed, &open]);
    assert_eq!(status, Some(1));
    assert!(
        lines[0]["why"].as_str().unwrap().contains("holds no `end`"),
        "{}",
        lines[0]
    );
}

/// The turn a refusal names is one that can be marked: one that asked.
#[test]
fn the_last_turn_that_fits_is_one_that_asked_the_model() {
    let mut said = chat();
    said.retain(|(kind, turn, _)| *turn != Some("t-2") || !kind.starts_with("model."));
    let events = parse_record(&format!("{}{}", seeding(), lines(CHAT, &said)));
    let fed = fed(&events, CHAT, 3).unwrap();
    let whole = fits(&fed, "t-3", "again", usize::MAX).unwrap().bytes;
    let why = fits(&fed, "t-3", "again", whole - 1).unwrap_err().why;
    assert!(why.ends_with("to is t-1"), "{why}");
}

/// `derive` reads one record, so a run in two pieces is refused where both
/// hold what is fed, and planned where the second holds only what is later.
#[test]
fn a_run_in_two_inputs_is_not_planned_from_one_of_them() {
    let scratch = Scratch::new();
    let whole = lines(CHAT, &chat());
    let at = whole.match_indices('\n').nth(8).unwrap().0 + 1;
    let [first, second] = [&whole[..at], &whole[at..]];
    let first = scratch.write("first", first);
    let second = scratch.write("second", second);
    let seed = scratch.write("seed", &seeding());
    let made = marks(
        &[&first, &second],
        &[("t-2", "replay", "Robin"), ("t-1", "replay", "Robin")],
    );
    let (lines, status) = plan(&scratch.write("marks", &made), &[&seed, &first, &second]);
    assert_eq!(status, Some(1));
    assert!(
        lines[0]["why"]
            .as_str()
            .unwrap()
            .contains("more than one of the inputs"),
        "{}",
        lines[0]
    );
    assert_eq!(lines[0]["reason"], "run_in_pieces");
    assert_eq!(lines[1]["state"], "ready", "{}", lines[1]);
    assert_eq!(lines[1]["session"], "again-2");
    assert_eq!(
        lines[1]["preload"].as_array().unwrap()[1..3],
        [json!(seed), json!(first)]
    );
}

#[test]
fn a_prompt_of_another_session_and_a_run_of_none_are_refused() {
    let scratch = Scratch::new();
    for (seed, chat, reason) in [
        ("shed", "garden", "of two sessions"),
        ("", "", "names no session"),
    ] {
        let named = |text: String, name: &str| {
            text.replace("\"session\":\"garden\"", &format!("\"session\":\"{name}\""))
        };
        let seed = scratch.write("seed", &named(seeding(), seed));
        let record = scratch.write("record", &named(lines(CHAT, &self::chat()), chat));
        let file = scratch.write("marks", &marks(&[&record], &[("t-1", "replay", "Robin")]));
        let (lines, status) = plan(&file, &[&seed, &record]);
        assert_eq!(status, Some(1));
        assert!(
            lines[0]["why"].as_str().unwrap().contains(reason),
            "{}",
            lines[0]
        );
    }
}

/// **A plan of one run, or of one turn of it, passes over the other marks**,
/// counts them, and plans none of them. One turn's replay takes the name as
/// given.
///
/// Perturbation: plan a mark passed over, give one turn's session a suffix,
/// count nothing, or hold `--turn` to a whole turn, and this fails.
#[test]
fn a_plan_of_one_run_or_turn_passes_over_the_rest() {
    let scratch = Scratch::new();
    let open = lines(CHAT, &chat());
    // A third run whose one turn has not ended.
    let open_turn = lines("r-open", &turn("t-1", "Still there?")[..2]);
    let other = lines("r-other", &turn("t-1", "Elsewhere?"));
    let record = scratch.write("record", &format!("{}{open}{other}{open_turn}", seeding()));
    let mine = marks(
        &[&record],
        &[
            ("t-1", "replay", "Robin"),
            ("t-3", "replay", "Robin"),
            ("t-3", "correct", "Robin"),
        ],
    );
    let out = verb(&[
        "mark", &record, "--run", "r-other", "--turn", "t-1", "--as", "replay", "--by", "Robin",
    ]);
    let theirs = String::from_utf8(out.stdout).unwrap();
    let mut stale: Value = serde_json::from_str(&theirs).unwrap();
    stale["turn_sha256"] = "00".into();
    let mut old: Value = serde_json::from_str(mine.lines().next().unwrap()).unwrap();
    old["turn_sha256"] = "00".into();
    let file = scratch.write("marks", &format!("{mine}{stale}\n{old}\n"));
    let ask = |more: &[&str]| {
        let mut all = vec!["replay-plan", file.as_str(), record.as_str()];
        all.extend(["--as", "again", "--devices", "0"]);
        all.extend(more);
        verb(&all)
    };
    let planned = |more: &[&str]| -> (Vec<Value>, Option<i32>) {
        let out = ask(more);
        let text = String::from_utf8_lossy(&out.stdout);
        let lines = text.lines().map(|l| serde_json::from_str(l).unwrap());
        (lines.collect(), out.status.code())
    };
    let of = |lines: &[Value], name: &str| -> Vec<Value> {
        lines.iter().map(|line| line[name].clone()).collect()
    };

    let (all, status) = planned(&[]);
    assert_eq!(status, Some(1));
    assert!(all.last().unwrap().get("elsewhere").is_none());

    let (some, _) = planned(&["--run", CHAT]);
    assert_eq!(json!(of(&some[..3], "turn")), json!(["t-1", "t-3", "t-1"]));
    assert_eq!(
        json!(of(&some[..3], "session")),
        json!(["again-1", "again-2", null])
    );
    assert_eq!(some[0]["header"]["runs"], json!([CHAT]));
    assert_eq!(some[3]["elsewhere"], 1);

    let (one, status) = planned(&["--run", CHAT, "--turn", "t-3"]);
    assert_eq!(status, Some(0), "{one:?}");
    assert_eq!(one.len(), 2);
    assert_eq!(one[0]["session"], "again");
    assert_eq!(one[0]["marks"], json!([2]));
    assert_eq!(
        (&one[1]["replays"], &one[1]["elsewhere"]),
        (&json!(1), &json!(3))
    );

    // A stale mark beside the good one is a line of its own, and the replay
    // keeps the name.
    let (two, status) = planned(&["--run", CHAT, "--turn", "t-1"]);
    assert_eq!(status, Some(1));
    assert_eq!(json!(of(&two[..2], "session")), json!(["again", null]));

    // A turn that takes no mark is still one the records hold.
    let (none, status) = planned(&["--run", "r-open", "--turn", "t-1"]);
    assert_eq!(status, Some(0), "{none:?}");
    assert_eq!(
        (&none[0]["replays"], &none[0]["elsewhere"]),
        (&json!(0), &json!(5))
    );

    for (more, why) in [
        (&["--run", "gone"][..], "the records hold no run gone"),
        (
            &["--run", CHAT, "--turn", "t-9"],
            "run r-chat holds no turn t-9",
        ),
        (&["--turn", "t-1"], "replay-plan takes"),
        (&["--run"], "replay-plan takes"),
        (&["--run", "--turn"], "replay-plan takes"),
        (&["--run", CHAT, "--turn"], "replay-plan takes"),
        (&["--run", CHAT, "--run", CHAT], "replay-plan takes"),
        (
            &["--run", CHAT, "--turn", "t-1", "--turn", "t-1"],
            "replay-plan takes",
        ),
    ] {
        let said = refusal(&ask(more));
        assert!(said.contains(why), "{more:?}: {said}");
    }
}

/// **A page acts on a refused plan by its members and never by its sentence**:
/// `reason` is a fixed word, a mark's own where the mark is refused, and
/// `runs_not_held` names every run of the prompt that was not given, once each
/// and in the recall's order, so one ask more is enough for the prompt.
///
/// Perturbation: name one run of several, one that is held, or one twice, call
/// a held run missing, or give two grounds one word, and this fails.
#[test]
fn a_refused_plan_says_what_a_page_can_act_on() {
    let scratch = Scratch::new();
    let prompt = |run: &str| lines(run, &[("message.system", None, message("system", run))]);
    let sha = |run: &str| format!("{:x}", Sha256::digest(run.as_bytes()));
    let mut said = chat();
    let at = |run: &str, sequence: &str| json!({"run": run, "sequence": sequence});
    let named = [
        at("r-b", "0"),
        at("r-c", "0"),
        at("r-a", "0"),
        at("r-b", "0"),
    ];
    said[1] = recall("identity", json!(named), json!([sha("r-a")]));
    let record = lines(CHAT, &said);
    let bare = scratch.write("bare", &record);
    let [a, b, c] = ["r-a", "r-b", "r-c"].map(|run| scratch.write(run, &prompt(run)));
    let file = scratch.write("marks", &marks(&[&bare], &[("t-2", "replay", "Robin")]));
    let refused = |records: &[&str]| {
        let (mut lines, status) = plan(&file, records);
        assert_eq!((status, &lines[0]["state"]), (Some(1), &json!("refused")));
        lines.remove(0)
    };
    for (given, missing) in [
        (vec![bare.as_str()], vec!["r-b", "r-c", "r-a"]),
        (vec![&c, &bare], vec!["r-b", "r-a"]),
        (vec![&a, &b, &bare], vec!["r-c"]),
    ] {
        let line = refused(&given);
        assert_eq!(line["reason"], "prompt_run_not_held");
        assert_eq!(line["runs_not_held"], json!(missing));
    }
    // A run that is held and lacks its prompt is not missing, and no further
    // run would mend it, whatever else is missing.
    let empty = scratch.write("empty", &lines("r-c", &[("load", None, json!({}))]));
    for given in [vec![bare.as_str(), &empty], vec![&a, &b, &empty, &bare]] {
        let line = refused(&given);
        assert_eq!(line["reason"], "prompt_not_known");
        assert!(line.get("runs_not_held").is_none(), "{line}");
    }

    // A file that a replay needs, the prompt's or the run's own.
    let seed = scratch.write("seed", &seeding());
    let whole = run_file(&lines(CHAT, &chat()), true);
    let cut: Vec<&str> = whole.lines().collect();
    // A line of the third turn is lost, so the marked one is whole.
    let cut = [&cut[..cut.len() - 4], &cut[cut.len() - 3..]].concat();
    let broken = scratch.write("broken", &(cut.join("\n") + "\n"));
    let open = scratch.write("open", &run_file(&lines(CHAT, &chat()), false));
    let closed = scratch.write("closed", &whole);
    let open_seed = scratch.write("open-seed", &run_file(&seeding(), false));
    let file = scratch.write("marks", &marks(&[&closed], &[("t-2", "replay", "Robin")]));
    let refused = |records: &[&str]| plan(&file, records).0.remove(0)["reason"].clone();
    assert_eq!(refused(&[&seed, &broken]), "record_broken");
    assert_eq!(refused(&[&seed, &open]), "record_open");
    assert_eq!(refused(&[&open_seed, &closed]), "record_open");
    assert_eq!(refused(&[&seed, &closed]), Value::Null);

    // A refused mark keeps its own word.
    assert_eq!(refused(&[&seed]), "run_not_held");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut stale: Value = serde_json::from_str(&text).unwrap();
    stale["turn_sha256"] = "00".into();
    let stale = scratch.write("stale", &format!("{stale}\n"));
    assert_eq!(
        plan(&stale, &[&seed, &closed]).0[0]["reason"],
        "turn_changed"
    );
}

/// A plan past the bound names the last turn that fits as a member of its
/// line, and the turn it names can be planned.
///
/// Perturbation: leave the member out, and this fails.
#[test]
fn a_plan_past_the_bound_names_the_last_turn_that_fits() {
    let scratch = Scratch::new();
    let mut said = chat();
    let at = place(&said, "model.request", Some("t-3"));
    said[at].2["rendered"] = "a".repeat(weaver_analysis::replay::ANSWER_BOUND).into();
    let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, &said)));
    let made = marks(
        &[&record],
        &[("t-3", "replay", "Robin"), ("t-2", "replay", "Robin")],
    );
    let (lines, _) = plan(&scratch.write("marks", &made), &[&record]);
    assert_eq!(lines[0]["reason"], "too_long");
    assert_eq!(lines[0]["last_turn"], "t-2");
    assert_eq!(lines[1]["state"], "ready", "{}", lines[1]);
    assert!(lines[1].get("last_turn").is_none());
}

/// **A plan refuses a run that plays on from another by its own word**, though
/// everything else a replay asks for is there, and plans the run it was cut
/// from beside it.
///
/// Perturbation: leave the check out and the plan calls it ready, of a stream
/// that lacks the turns the run was fed, and this fails.
#[test]
fn a_plan_refuses_a_run_that_plays_on() {
    let scratch = Scratch::new();
    let said = chat();
    let from = json!({"parent": "s", "run": "elsewhere", "through": 4});
    let mut cut = said.clone();
    cut[0].2["lineage"] = json!({"built_from": from});
    for (said, reason) in [(&said, Value::Null), (&cut, json!("run_plays_on"))] {
        let record = scratch.write("record", &format!("{}{}", seeding(), lines(CHAT, said)));
        let made = scratch.write("marks", &marks(&[&record], &[("t-2", "replay", "Robin")]));
        let (lines, _) = plan(&made, &[&record]);
        let state = if reason.is_null() { "ready" } else { "refused" };
        assert_eq!(lines[0]["state"], state, "{}", lines[0]);
        assert_eq!(lines[0]["reason"], reason, "{}", lines[0]);
    }
}

/// The lines of a fork as they stand in the run it was taken beside, its
/// `flush` between them where it has one.
fn fork(outcome: &str, emptied: bool) -> Vec<Said> {
    let source = json!({"session": "garden", "run": CHAT, "through": 1});
    let closed = json!({"run": "r-side", "outcome": {"kind": outcome}, "lost": 0});
    let mut said = vec![(
        "fork.opened",
        None,
        json!({"run": "r-side", "source": source}),
    )];
    said.extend(emptied.then(flush));
    said.push(("fork.closed", None, closed));
    said
}

/// **A turn whose context the record does not tell is refused by all three that
/// speak of a replay**, with one word: the plan, `preload --diagnostic` and
/// `chat`. Two things take it away, a flush that no recall follows and a fork
/// that took the context and says no flush, and it stays away for every later
/// turn. A run given whole is refused where any turn of it is.
///
/// Perturbation: take the check from `fed`, from `fed_whole`, from the preload
/// with no cut or from `chat`, take a fork with no `flush` for one that says it,
/// ask one of `context_kept` or of a fork before the first ask, or forget that a
/// `flush` emptied the context the next fork finds, and this fails. So it does
/// where the loop's asks are not read, where any ask is taken for one for a
/// recall, or where one from before the flush is taken for one after it.
#[test]
fn a_context_that_is_not_told_is_refused_by_every_verb() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    let recalled = || recall("recall", json!([]), Value::Null);
    let at = |turn: &'static str, said: Vec<Said>| (turn, said);
    let both = |mut one: Vec<Said>, two: Vec<Said>| {
        one.extend(two);
        one
    };
    let lost = || ("fault", None, json!({"case": "state_lost"}));
    // What lands before the start of a turn, or at the end, and the first turn
    // that is refused.
    type Case = (&'static str, Vec<(&'static str, Vec<Said>)>, Option<usize>);
    let cases: Vec<Case> = vec![
        (
            "a fork with no flush",
            vec![at("t-3", fork("certified", false))],
            Some(3),
        ),
        (
            "one that was stopped",
            vec![at("t-2", fork("stopped", false))],
            Some(2),
        ),
        (
            "one whose outcome is no word we know",
            vec![at("t-2", fork("other", false))],
            Some(2),
        ),
        (
            "a flush and a recall",
            vec![at("t-3", both(fork("certified", true), vec![recalled()]))],
            None,
        ),
        (
            "a flush and no recall",
            vec![at("t-3", fork("certified", true))],
            Some(3),
        ),
        (
            "the context was kept",
            vec![at("t-2", fork("context_kept", false))],
            None,
        ),
        (
            "nothing was asked yet",
            vec![at("t-1", fork("certified", false))],
            None,
        ),
        (
            "the run ended with it",
            vec![at("", fork("stopped", false))],
            None,
        ),
        (
            "a second fork at once, with nothing left to empty",
            vec![at(
                "t-3",
                both(
                    both(fork("certified", true), fork("certified", false)),
                    vec![recalled()],
                ),
            )],
            None,
        ),
        (
            "a first fork with no flush, and a second with one",
            vec![at(
                "t-3",
                both(
                    both(fork("certified", false), fork("certified", true)),
                    vec![recalled()],
                ),
            )],
            Some(3),
        ),
        (
            "a kept context, and then a fork that took it",
            vec![at(
                "t-3",
                both(fork("context_kept", false), fork("certified", false)),
            )],
            Some(3),
        ),
        (
            "a fork that never closed, and a turn after it",
            vec![at("t-3", fork("certified", false)[..1].to_vec())],
            Some(3),
        ),
        // A loss excuses the recall and not the flush.
        (
            "the state was lost before it",
            vec![at("t-3", both(vec![lost()], fork("certified", false)))],
            Some(3),
        ),
        (
            "the state was lost, and a flush owes no recall",
            vec![at("t-2", vec![lost()]), at("t-3", fork("certified", true))],
            None,
        ),
        // The loss follows the turn's close, and excuses that turn too.
        (
            "a flush with no recall in the turn that met the loss",
            vec![at("t-2", vec![flush()]), at("t-3", vec![lost()])],
            None,
        ),
        (
            "a loop's own flush with no recall",
            vec![at("t-2", vec![flush()])],
            Some(2),
        ),
        // Where the record holds the loop's asks, they say what a flush owes.
        (
            "a loop that asked for no recall",
            vec![at("t-2", vec![flush(), ask("shape")])],
            None,
        ),
        (
            "a loop that asked for a recall, and none was recorded",
            vec![at("t-2", vec![flush(), ask("recall")])],
            Some(2),
        ),
        (
            "a loop that asked for a recall, and it was recorded",
            vec![at("t-2", vec![flush(), ask("recall"), recalled()])],
            None,
        ),
        (
            "a recall that was asked for before the flush",
            vec![at(
                "t-2",
                vec![ask("recall"), recalled(), flush(), ask("shape")],
            )],
            None,
        ),
        (
            "an unanswered ask for a recall, from before the flush",
            vec![at("t-2", vec![ask("recall"), flush(), ask("shape")])],
            None,
        ),
        (
            "a first flush that owes none, and a second that owes one",
            vec![
                at("t-2", vec![flush(), ask("shape")]),
                at("t-3", vec![flush(), ask("recall")]),
            ],
            Some(3),
        ),
        (
            "a recall that one flush was given, and a second flush that asked for none",
            vec![
                at("t-2", vec![flush(), ask("recall"), recalled()]),
                at("t-3", vec![flush(), ask("shape")]),
            ],
            None,
        ),
        // WeaverAgent's replay forgets the ask at its `recall` and not at a
        // second flush, so it refuses this, and a replay that it refuses is not
        // offered. Its own agent says after the turn that the state was lost,
        // and that excuses the flush there too.
        (
            "a recall with no answer, and a second flush that asked for none",
            vec![at("t-2", vec![flush(), ask("recall"), flush()])],
            Some(2),
        ),
        (
            "a recall with no answer, a second flush, and the loss of state after the turn",
            vec![
                at("t-2", vec![flush(), ask("recall"), flush()]),
                at("t-3", vec![lost()]),
            ],
            None,
        ),
        (
            "the loss of state, in the turn that asked for a recall",
            vec![
                at("t-2", vec![flush(), ask("recall")]),
                at("t-3", vec![lost()]),
            ],
            None,
        ),
        (
            "the loss of state, a turn after the one that asked for a recall",
            vec![
                at("t-2", vec![flush(), ask("recall")]),
                at("", vec![lost()]),
            ],
            Some(2),
        ),
    ];
    for (name, landed, first) in cases {
        let mut events = chat();
        for (turn, said) in landed {
            let to = match turn {
                "" => events.len(),
                turn => place(&events, "turn.started", Some(turn)),
            };
            events.splice(to..to, said);
        }
        let record = scratch.write("chat", &lines(CHAT, &events));
        let out = verb(&["chat", &seed, &record]);
        let told = String::from_utf8(out.stdout).unwrap();
        let told: Vec<Value> = told
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        for (n, turn) in ["t-1", "t-2", "t-3"].into_iter().enumerate() {
            let word = first.is_some_and(|first| n + 1 >= first);
            let word = word.then_some("context_not_known");
            let marks = scratch.write("marks", &marks(&[&record], &[(turn, "replay", "Robin")]));
            let line = plan(&marks, &[&seed, &record]).0[0].clone();
            assert_eq!(line["reason"].as_str(), word, "{name}, {turn}: {line}");
            let state = if word.is_some() { "refused" } else { "ready" };
            assert_eq!(line["state"], state, "{name}, {turn}: {line}");

            let cut = format!("{CHAT}:{}", n + 1);
            let sent = verb(&[
                "preload",
                &seed,
                &record,
                "-",
                "--through",
                &cut,
                "--as",
                "again",
                "--diagnostic",
            ]);
            assert_eq!(
                sent.status.success(),
                word.is_none(),
                "{name}, {turn}: {sent:?}"
            );
            if word.is_some() {
                let said: Value = serde_json::from_str(&refusal(&sent)).unwrap();
                assert_eq!(said["reason"].as_str(), word, "{name}, {turn}");
                assert_eq!(said["analysis_refusal"], line["why"], "{name}, {turn}");
            }

            let held = told.iter().find(|line| line["turn"] == turn).unwrap();
            let why = &held["no_replay"];
            assert_eq!(why["reason"].as_str(), word, "{name}, {turn}: {held}");
            assert!(held.get("no_mark").is_none(), "{name}, {turn}: {held}");
        }
        for run in [&[][..], &["--run", CHAT]] {
            let all = [
                "preload",
                &seed,
                &record,
                "-",
                "--as",
                "again",
                "--diagnostic",
            ];
            let sent = verb(&[&all[..], run].concat());
            assert_eq!(
                sent.status.success(),
                first.is_none(),
                "{name}, {run:?}: {sent:?}"
            );
            if first.is_some() {
                assert!(
                    refusal(&sent).contains("context_not_known"),
                    "{name}, {run:?}"
                );
            }
        }
    }
}

/// **A turn that a further model was asked in, and each after it, is refused by
/// all three that speak of a replay**, since WeaverAgent replays no agent that
/// has one. What a replay is fed leaves those lines out, so nothing behind it
/// could tell. A turn before the first such line is replayed.
///
/// Perturbation: take either kind from the check, let the word of an untold
/// context go before it, or forget it at the next turn, and this fails.
#[test]
fn a_further_model_is_refused_by_every_verb() {
    let scratch = Scratch::new();
    let seed = scratch.write("seed", &seeding());
    for kind in ["consult.request", "consult.output"] {
        let mut events = chat();
        let to = place(&events, "model.request", Some("t-2"));
        let said = [flush(), (kind, Some("t-2"), json!({"name": "second"}))];
        events.splice(to..to, said);
        let record = scratch.write("chat", &lines(CHAT, &events));
        let told = String::from_utf8(verb(&["chat", &seed, &record]).stdout).unwrap();
        for (turn, refused) in [("t-1", false), ("t-2", true), ("t-3", true)] {
            let word = refused.then_some("further_model");
            let marks = scratch.write("marks", &marks(&[&record], &[(turn, "replay", "Robin")]));
            let line = plan(&marks, &[&seed, &record]).0[0].clone();
            assert_eq!(line["reason"].as_str(), word, "{kind}, {turn}: {line}");
            let cut = format!("{CHAT}:{}", &turn[2..]);
            let ask = ["preload", &seed, &record, "-", "--as", "again"];
            let sent = verb(&[&ask[..], &["--diagnostic", "--through", &cut]].concat());
            assert_eq!(sent.status.success(), !refused, "{kind}, {turn}: {sent:?}");
            if refused {
                let said: Value = serde_json::from_str(&refusal(&sent)).unwrap();
                assert_eq!(said["reason"].as_str(), word, "{kind}, {turn}");
                assert_eq!(said["analysis_refusal"], line["why"], "{kind}, {turn}");
            }
            let held = told.lines().find(|line| {
                line.contains(r#""line":"exchange""#)
                    && line.contains(&format!(r#""turn":"{turn}""#))
            });
            let held: Value = serde_json::from_str(held.unwrap()).unwrap();
            let why = &held["no_replay"]["reason"];
            assert_eq!(why.as_str(), word, "{kind}, {turn}: {held}");
            if refused {
                // The sentence promises no earlier turn.
                let words = "The agent asked a second model, and it is not yet possible to go \
                             back in the conversation of an agent that has one.";
                assert_eq!(held["no_replay"]["words"], words);
            }
        }
        let whole = verb(&[
            "preload",
            &seed,
            &record,
            "-",
            "--as",
            "again",
            "--diagnostic",
        ]);
        assert!(
            refusal(&whole).contains("further_model"),
            "{kind}: {whole:?}"
        );
    }
}
