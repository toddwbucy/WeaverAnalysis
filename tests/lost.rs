//! conforms: analysis-a-lost-state-is-said
//!
//! What each reader says of a run whose state lost events, per
//! `weaver-analysis-Spec` section 16. Every record here is made up.

use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-lost-{}-{}",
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn read(arguments: &[&str]) -> Vec<Value> {
    let out = verb(arguments);
    assert!(out.status.success(), "{out:?}");
    let lines = text(&out.stdout);
    lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The fault as the harness writes it.
fn lost(first_missing: Value) -> Value {
    let how = if first_missing.is_null() {
        "seam"
    } else {
        "tee"
    };
    json!({"case": "state_lost",
        "account": {"organ": "state", "lost": how, "first_missing": first_missing}})
}

/// A run of three turns that each searched and found nothing: `t-1` stands at
/// 1 to 8, `t-2` at 9 to 16, the fault at 17 and `t-3` at 18 to 25. The third
/// turn drew `drawn` and was shown `shown`.
fn run_of(name: &str, fault: Option<Value>, shown: &str, drawn: &str) -> String {
    let mut events: Vec<(Option<&str>, &str, Value)> = vec![(
        None,
        "load",
        json!({"tee": {"all_kinds": true, "keys": []}, "composer": {"binary": "made-up"}}),
    )];
    for turn in ["t-1", "t-2", "t-3"] {
        if turn == "t-3" {
            let other = json!({"case": "made_up", "account": {"first_missing": "1"}});
            events.push((None, "fault", fault.clone().unwrap_or(other)));
        }
        let (shown, drawn) = if turn == "t-3" {
            (shown, drawn)
        } else {
            ("same", "0.5")
        };
        let entropy: Value = serde_json::from_str(drawn).unwrap();
        let said = |role: &str, text: &str| json!({"role": role, "content": [{"type": "text", "text": text}]});
        let sampling = json!({"temperature": 0.7, "top_k": 40, "top_p": 0.9,
            "repetition_penalty": 1.0, "repetition_window": 64, "seed": 7});
        for (kind, payload) in [
            ("turn.started", json!({"request": "Ask."})),
            (
                "loop.ask",
                json!({"ask": "query",
                "arguments": {"name": "find", "params": {"words": "[\"dog\"]"}},
                "value": {"rows": []}}),
            ),
            ("message.user", said("user", "Ask.")),
            (
                "model.request",
                json!({"rendered": shown, "template": "chatml", "sampling": sampling, "stop": {"max_tokens": 256}}),
            ),
            (
                "model.output",
                json!({"emission": "Yes.", "capacity": 4096}),
            ),
            (
                "model.measurement",
                json!({"input_tokens": [1], "output_tokens": [3],
                "entropies": [entropy], "model": "made-up", "weights_hash": "ab"}),
            ),
            ("message.assistant", said("assistant", "Yes.")),
            (
                "turn.closed",
                json!({"close": "clean", "reply": {"decode": 1}}),
            ),
        ] {
            events.push((Some(turn), kind, payload));
        }
    }
    let line = |(at, (turn, kind, payload)): (usize, &(Option<&str>, &str, Value))| {
        let line = json!({"session": "garden", "run": name, "turn": turn,
            "sequence": at.to_string(), "kind": kind, "wall_ms": at, "payload": payload});
        format!("{line}\n")
    };
    events.iter().enumerate().map(line).collect()
}

fn run(fault: Option<Value>) -> String {
    run_of("r", fault, "same", "0.5")
}

fn shorts(lines: &[Value]) -> Vec<Option<&str>> {
    let exchanges = lines.iter().filter(|line| line["line"] == "exchange");
    exchanges.map(|line| line["state_short"].as_str()).collect()
}

const YES: Option<&str> = Some("yes");
const UNKNOWN: Option<&str> = Some("unknown");

/// **A turn is short from the first event that did not cross and not from the
/// fault**, and where that event is not known the turns before the fault are
/// not known either.
///
/// Perturbation: count from the fault, take a turn's own close for something
/// it went on past, or call an unknown beginning none, and this fails.
#[test]
fn a_turn_is_short_from_the_first_event_that_is_missing() {
    let scratch = Scratch::new();
    for (fault, turns, from) in [
        (None, [None, None, None], None),
        (Some(lost(json!("3"))), [YES, YES, YES], Some("t-1")),
        (Some(lost(json!("8"))), [None, YES, YES], Some("t-2")),
        (Some(lost(json!("10"))), [None, YES, YES], Some("t-2")),
        (Some(lost(json!("16"))), [None, None, YES], Some("t-3")),
        (Some(lost(json!("25"))), [None, None, None], None),
        (
            Some(lost(Value::Null)),
            [UNKNOWN, UNKNOWN, YES],
            Some("t-3"),
        ),
        (
            Some(lost(json!("odd"))),
            [UNKNOWN, UNKNOWN, YES],
            Some("t-3"),
        ),
        (
            Some(json!({"case": "state_lost"})),
            [UNKNOWN, UNKNOWN, YES],
            Some("t-3"),
        ),
    ] {
        let record = scratch.write("r", &run(fault.clone()));
        let lines = read(&["chat", &record]);
        assert_eq!(shorts(&lines), turns, "{fault:?}");
        let entry = &read(&["runs", &record])[0]["state_lost"];
        assert_eq!(&lines[0]["state_lost"], entry, "{fault:?}");
        assert_eq!(entry["from_turn"].as_str(), from, "{fault:?}");
        assert_eq!(entry["sequence"].as_str(), fault.map(|_| "17"));
    }
    // What names a turn after its close was not in front of it.
    let late = json!({"session": "garden", "run": "r", "turn": "t-1", "sequence": "26",
        "kind": "state.write", "wall_ms": 26, "payload": {"key": "k"}});
    let record = scratch.write("r", &format!("{}{late}\n", run(Some(lost(json!("10"))))));
    assert_eq!(shorts(&read(&["chat", &record])), [None, YES, YES]);
    let record = scratch.write("r", &run(Some(lost(json!("10")))));
    assert_eq!(
        read(&["runs", &record])[0]["state_lost"],
        json!({"sequence": "17", "lost": "tee", "first_missing": "10", "from_turn": "t-2"})
    );
}

/// **The page says once where the memory began to be short**, before the turn
/// it reached, and does not take an empty search there for an empty record.
///
/// Perturbation: say it at every turn, at the fault alone, or leave an empty
/// search as it was, and this fails.
#[test]
fn the_page_says_where_the_memory_was_short() {
    let scratch = Scratch::new();
    let page = |fault| {
        let record = scratch.write("r", &run(fault));
        text(&verb(&["chat", &record, "--text"]).stdout)
    };
    let began = "From here on the agent's memory lacked some of what this record holds.";
    let found = "found here that the agent's memory had stopped";
    let maybe = "It may have been short in any exchange above.";
    let empty =
        "The agent's memory was short by then, so this does not say that nothing was there.";
    let perhaps = "The agent's memory may have been short by then";
    let at = |page: &str, what: &str| page.find(what).unwrap_or_else(|| panic!("{what}: {page}"));
    let known = page(Some(lost(json!("10"))));
    let counts = [began, found, maybe, empty, perhaps].map(|what| known.matches(what).count());
    assert_eq!(counts, [1, 1, 0, 2, 0], "{known}");
    assert!(at(&known, "Turn t-1") < at(&known, began));
    assert!(at(&known, began) < at(&known, "Turn t-2"));
    assert!(at(&known, "Turn t-2") < at(&known, found));
    assert!(!known.contains("Something went wrong"), "{known}");
    let unknown = page(Some(lost(Value::Null)));
    let counts = [began, found, maybe, empty, perhaps].map(|what| unknown.matches(what).count());
    assert_eq!(counts, [1, 0, 1, 1, 2], "{unknown}");
    assert!(at(&unknown, maybe) < at(&unknown, began));
    assert!(at(&unknown, began) < at(&unknown, "Turn t-3"));
    let none = page(None);
    let counts = [began, found, maybe, empty, perhaps].map(|what| none.matches(what).count());
    assert_eq!(counts, [0; 5], "{none}");
    assert!(none.contains("Something went wrong here (made_up)."));
}

/// **The transcript gives the loss a line and each later line of a turn its
/// mark**, and shows no other fault.
///
/// Perturbation: show every fault, or mark the lines after the fault alone,
/// and this fails.
#[test]
fn the_transcript_holds_the_loss_in_its_place() {
    let scratch = Scratch::new();
    let record = scratch.write("r", &run(Some(lost(json!("10")))));
    let lines = read(&["transcript", &record]);
    let place = lines.iter().position(|line| line["kind"] == "state_lost");
    let place = place.expect("a line of its own");
    assert_eq!(lines[place]["sequence"], "17");
    assert_eq!(
        lines[place]["record"],
        json!({"lost": "tee", "first_missing": "10"})
    );
    assert_eq!(lines[place - 1]["turn"], "t-2");
    assert_eq!(lines[place + 1]["turn"], "t-3");
    for line in &lines {
        let short = matches!(line["turn"].as_str(), Some("t-2" | "t-3"));
        assert_eq!(
            line["state_short"].as_str(),
            short.then_some("yes"),
            "{line}"
        );
    }
    let record = scratch.write("r", &run(None));
    let lines = read(&["transcript", &record]);
    assert!(
        lines
            .iter()
            .all(|line| line["kind"] != "state_lost" && line["kind"] != "fault")
    );
}

/// **A turn that was short is planned and says so**, and one that was not says
/// nothing. A mark gives its turn with the member.
///
/// Perturbation: refuse the turn, or say it of every turn of the run, and this
/// fails.
#[test]
fn a_replay_of_a_short_turn_is_ready_and_says_so() {
    let scratch = Scratch::new();
    for (missing, said) in [
        (json!("10"), "was short from turn t-2 on"),
        (Value::Null, "from where on is not known"),
    ] {
        let record = scratch.write("r", &run(Some(lost(missing.clone()))));
        let mark = |turn: &str| {
            let out = verb(&[
                "mark", &record, "--run", "r", "--turn", turn, "--as", "replay", "--by", "Robin",
            ]);
            assert!(out.status.success(), "{out:?}");
            text(&out.stdout)
        };
        let marks = scratch.write("marks", &(mark("t-1") + &mark("t-3")));
        let lines = read(&[
            "replay-plan",
            &marks,
            &record,
            "--as",
            "again",
            "--devices",
            "0",
        ]);
        assert_eq!(
            (&lines[0]["state"], &lines[1]["state"]),
            (&json!("ready"), &json!("ready"))
        );
        assert_eq!(
            lines[0].get("note").is_some(),
            missing.is_null(),
            "{}",
            lines[0]
        );
        assert_eq!(lines[1]["state_lost"]["sequence"], "17");
        assert!(
            lines[1]["note"].as_str().unwrap().contains(said),
            "{}",
            lines[1]
        );
        let judged = read(&["marks", &marks, &record]);
        assert_eq!(judged[1]["exchange"]["state_short"], "yes");
    }
}

/// **A preload that carries a run past its loss says so in its report**, though
/// a cut leaves out the fault, and calls a rebuilt state fuller than the one
/// that stood. One cut before the loss says nothing.
///
/// Perturbation: read the loss from what crosses, or say it of every cut, and
/// this fails.
#[test]
fn a_preload_past_the_loss_says_so() {
    let scratch = Scratch::new();
    let report = |missing: Value, more: &[&str]| -> Value {
        let record = scratch.write("r", &run(Some(lost(missing))));
        let mut all = vec!["preload", &record, "-"];
        all.extend(more);
        let out = verb(&all);
        assert!(out.status.success(), "{out:?}");
        let said = text(&out.stderr);
        let line = said.lines().find(|line| line.contains("\"preloaded\""));
        serde_json::from_str(line.expect("a report")).unwrap()
    };
    let note = |report: &Value| {
        report["state_lost"][0]["note"]
            .as_str()
            .unwrap_or("")
            .to_owned()
    };
    let whole = report(json!("10"), &[]);
    assert_eq!(whole["state_lost"][0]["run"], "r");
    assert_eq!(whole["state_lost"][0]["first_missing"], "10");
    assert!(
        note(&whole).contains("is fuller than the one that stood"),
        "{whole}"
    );
    let cut = report(json!("10"), &["--through", "r:2", "--as", "again"]);
    assert_eq!(note(&cut), note(&whole));
    let before = report(json!("10"), &["--through", "r:1", "--as", "again"]);
    assert_eq!(before.get("state_lost"), None);
    // The fault is fed with the turn it follows, which the loss did not reach.
    let met = report(
        json!("17"),
        &["--diagnostic", "--through", "r:2", "--as", "again"],
    );
    assert_eq!(met.get("state_lost"), None, "{met}");
    let unknown = report(Value::Null, &["--through", "r:1", "--as", "again"]);
    assert!(note(&unknown).contains("may be fuller"), "{unknown}");
    let again = report(
        json!("10"),
        &["--diagnostic", "--through", "r:2", "--as", "again"],
    );
    assert!(note(&again).contains("The replay gives again"), "{again}");
}

/// **Two runs are compared all the same, and say where a state was short**:
/// beside the verdict, where they part in such a turn, and in the refusal
/// over two prompts.
///
/// Perturbation: say it wherever a run lost state, or of the wrong side, and
/// this fails.
#[test]
fn a_comparison_says_where_a_state_was_short() {
    let scratch = Scratch::new();
    let whole = scratch.write("whole", &run_of("a", None, "same", "0.5"));
    let compared = |missing: &str, shown: &str, drawn: &str| {
        let right = run_of("b", Some(lost(json!(missing))), shown, drawn);
        let right = scratch.write("right", &right);
        let out = verb(&["compare-runs", &whole, &right]);
        (text(&out.stdout), text(&out.stderr))
    };
    let verdict = |out: &str| serde_json::from_str::<Value>(out).unwrap_or_default();
    let same = verdict(&compared("10", "same", "0.5").0);
    assert_eq!(same["verdict"], "identical");
    assert_eq!(same["state_lost"]["right"]["first_missing"], "10");
    assert_eq!(same["state_lost"].get("left"), None);
    assert_eq!(same.get("state_short"), None);
    let parted = verdict(&compared("10", "same", "0.6").0);
    assert_eq!(parted["verdict"], "diverged");
    let there = "the right run's state was short there";
    assert!(
        parted["state_short"].as_str().unwrap().starts_with(there),
        "{parted}"
    );
    // The loss came after the turn they part in.
    let late = verdict(&compared("25", "same", "0.6").0);
    assert_eq!(late["verdict"], "diverged");
    assert_eq!(late.get("state_short"), None);
    let refused = compared("10", "other", "0.5").1;
    assert!(refused.contains("the rendered prompts differ"), "{refused}");
    assert!(refused.contains(there), "{refused}");
    let refused = compared("25", "other", "0.5").1;
    assert!(refused.contains("the rendered prompts differ"), "{refused}");
    assert!(!refused.contains("short"), "{refused}");
}
