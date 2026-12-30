//! conforms: analysis-branch-calls-nothing-a-difference
//!
//! `branch`, per `weaver-analysis-Spec` section 13: a run that plays on beside
//! the run it was cut from. **Every record here is made up**, since no agent
//! plays on yet.

use std::process::{Command, Stdio};

use serde_json::{Value, json};

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("weaver-branch-{name}-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Each record given as a file, and what was answered, or the refusal's word.
fn branch(name: &str, records: &[&str], more: &[&str]) -> Result<Vec<Value>, String> {
    let scratch = Scratch::new(name);
    let mut asked = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
    asked.arg("branch");
    for (at, record) in records.iter().enumerate() {
        let path = scratch.0.join(at.to_string());
        std::fs::write(&path, record).unwrap();
        asked.arg(path);
    }
    let out = asked.args(more).stdin(Stdio::null()).output().unwrap();
    let read = |bytes: &[u8]| -> Vec<Value> {
        let text = std::str::from_utf8(bytes).unwrap();
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    if out.status.success() {
        return Ok(read(&out.stdout));
    }
    assert!(out.stdout.is_empty(), "a refusal wrote an answer");
    Err(read(&out.stderr)[0]["reason"].as_str().unwrap().to_owned())
}

/// What a run stands on, and what of it a test changes.
struct Made {
    run: &'static str,
    session: &'static str,
    load: Value,
    weights: &'static str,
    heat: f64,
    /// Lines that land between the load and the first turn.
    before: Vec<(&'static str, Value)>,
}

const LOOP: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn first() -> Made {
    let composer = json!({"file": "/loop.py", "sha256": LOOP});
    Made {
        run: "one",
        session: "s",
        load: json!({"composer": composer, "loops": [{"name": "l", "sha256": LOOP}]}),
        weights: "w",
        heat: 0.5,
        before: Vec::new(),
    }
}

fn second(through: u64) -> Made {
    let mut made = first();
    made.run = "one-play-on";
    let from = json!({"parent": "s", "run": "one", "through": through});
    made.load["lineage"] = json!({"save_point": "aa", "run": "zero", "sequence": 4,
        "turn": 1, "named_at_restore": false, "built_from": from});
    made
}

impl Made {
    /// The record, with a turn for each message, the first by its number.
    fn turns(&self, from: u64, messages: &[&str]) -> String {
        let mut events = vec![(None, "load", self.load.clone())];
        let before = self.before.iter();
        events.extend(before.map(|(kind, payload)| (None, *kind, payload.clone())));
        for (at, message) in messages.iter().enumerate() {
            let turn = Some(format!("t-{}", from + at as u64));
            let sampling = json!({"temperature": self.heat, "generation_seed": at});
            for (kind, payload) in [
                ("turn.started", json!({"request": message})),
                (
                    "model.request",
                    json!({"rendered": message, "sampling": sampling}),
                ),
                ("model.output", json!({"emission": "said"})),
                ("model.measurement", json!({"weights_hash": self.weights})),
                ("turn.closed", json!({"close": "clean"})),
            ] {
                events.push((turn.clone(), kind, payload));
            }
        }
        let line = |(at, (turn, kind, payload)): (usize, &(Option<String>, &str, Value))| {
            let event = json!({"session": self.session, "run": self.run, "turn": turn,
                "sequence": at.to_string(), "kind": kind, "payload": payload});
            format!("{event}\n")
        };
        events.iter().enumerate().map(line).collect()
    }
}

const RUN: &[&str] = &["--run", "one-play-on"];

/// **The two runs stand beside each other**: the turns that both stand on, the
/// two next lines, and then each run's own lines, the first's first, whichever
/// file came first. A third run is not among them.
///
/// Perturbation: count the turn after the cut among the shared, take the
/// first run's own first line for its next, or give the lines in the order of
/// the files, and this fails.
#[test]
fn two_runs_are_given_beside_each_other() {
    let one = first().turns(1, &["a", "b", "c", "d"]);
    let two = second(2).turns(3, &["changed", "more"]);
    let mut other = first();
    other.run = "other";
    let other = other.turns(1, &["z"]);
    let read = branch("beside", &[&two, &other, &one], RUN).unwrap();
    let said = &read[0];
    assert_eq!(said["line"], "branch");
    assert_eq!(said["header"]["verb"], "branch");
    assert_eq!(said["header"]["runs"], json!(["one", "one-play-on"]));
    let from = json!({"parent": "s", "run": "one", "through": 2});
    assert_eq!(said["from"], from);
    assert_eq!(said["shared"], json!(["t-1", "t-2"]));
    let changed = json!({"first": {"turn": "t-3", "request": "c"},
        "second": {"turn": "t-3", "request": "changed"}, "same": false});
    assert_eq!(said["changed"], changed);
    assert_eq!(
        (&said["unlike"], &said["not_known"]),
        (&json!([]), &json!([]))
    );
    assert!(said.get("fed").is_none());
    let place = |line: &Value| {
        let of = |name: &str| line[name].as_str().unwrap_or_default().to_owned();
        [of("run"), of("turn")].join(" ")
    };
    let places: Vec<String> = read[1..].iter().map(place).collect();
    let due = [
        "one ",
        "one t-1",
        "one t-2",
        "one t-3",
        "one t-4",
        "one-play-on ",
        "one-play-on t-3",
        "one-play-on t-4",
    ];
    assert_eq!(places, due);
    assert!(read[2].get("steps").is_some());
    let brief = branch("brief", &[&one, &two], &[RUN, &["--brief"]].concat()).unwrap();
    assert!(brief[2].get("steps").is_none());
}

/// **A side that is not there yet is absent**, and the same message is told as
/// the same, by the run's own digests before the typed lines. How the run was
/// fed is given as it recorded it.
///
/// Perturbation: compare the typed lines first, call a missing side a change,
/// or leave out what the run says of its feeding, and this fails.
#[test]
fn what_was_changed_is_told_as_far_as_the_records_say() {
    let one = first().turns(1, &["a", "b"]);
    let changed = |two: &str, one: &str| branch("said", &[one, two], RUN).unwrap()[0].clone();
    let ended = changed(&second(2).turns(3, &["c"]), &one);
    let due = json!({"second": {"turn": "t-3", "request": "c"}});
    assert_eq!(ended["changed"], due);
    let waiting = changed(&second(1).turns(2, &[]), &one);
    let due = json!({"first": {"turn": "t-2", "request": "b"}});
    assert_eq!(waiting["changed"], due);
    // It has asked nothing of the model yet.
    assert_eq!(waiting["not_known"], json!(["weights", "sampling"]));
    assert_eq!(
        changed(&second(1).turns(2, &["b"]), &one)["changed"]["same"],
        true
    );

    let mut made = second(1);
    let fed = json!({"run": "one", "through": 1, "turns": 1, "tokens": 9,
        "sha256": LOOP, "outcome": "certified", "tools": "off"});
    let digests =
        |to: &str| json!({"at": 2, "what": "message", "from_sha256": "11", "to_sha256": to});
    made.before = vec![
        ("replay.fed", fed.clone()),
        ("replay.changed", digests("11")),
    ];
    let told = changed(&made.turns(2, &["b, at noon"]), &one);
    assert_eq!(told["fed"], fed);
    assert_eq!(told["changed"]["recorded"], digests("11"));
    assert_eq!(told["changed"]["same"], true);
    made.before[1].1 = digests("22");
    assert_eq!(
        changed(&made.turns(2, &["b"]), &one)["changed"]["same"],
        false
    );
}

/// **What makes the two unlike for another reason is said**, and what the
/// records do not say is not taken for alike.
///
/// Perturbation: leave out any of the three, hold the seed of each generation
/// against the other's, take a missing member for the same, or a loop that is
/// not named for another, and this fails.
#[test]
fn another_reason_to_be_unlike_is_said() {
    let one = first().turns(1, &["a", "b"]);
    let said = |made: Made| {
        let read = branch("unlike", &[&one, &made.turns(2, &["c"])], RUN).unwrap();
        (read[0]["unlike"].clone(), read[0]["not_known"].clone())
    };
    let with = |change: &dyn Fn(&mut Made)| {
        let mut made = second(1);
        change(&mut made);
        said(made)
    };
    let sum = "b".repeat(64);
    assert_eq!(with(&|_| {}), (json!([]), json!([])));
    assert_eq!(
        with(&|made| made.weights = "v"),
        (json!(["weights"]), json!([]))
    );
    assert_eq!(
        with(&|made| made.heat = 0.9),
        (json!(["sampling"]), json!([]))
    );
    let other = with(&|made| made.load["composer"]["sha256"] = json!(sum));
    assert_eq!(other, (json!(["loop"]), json!([])));
    let other = with(&|made| made.load["loops"][0]["sha256"] = json!(sum));
    assert_eq!(other, (json!(["loop"]), json!([])));
    // A path names no bytes, nor does a sum that is none.
    for spelled in [Value::Null, json!("abc")] {
        let unnamed = with(&|made| made.load["composer"]["sha256"] = spelled.clone());
        assert_eq!(unnamed, (json!([]), json!(["loop"])), "{spelled}");
    }
    for member in ["composer", "loops"] {
        let without = with(&|made| {
            made.load.as_object_mut().unwrap().remove(member);
        });
        assert_eq!(without, (json!([]), json!(["loop"])), "{member}");
    }
}

/// **What a run ran on is not known where its `load` does not stand before it
/// all**: what came before was under another.
///
/// Perturbation: compare such a run by what it holds, and this fails.
#[test]
fn a_run_loaded_out_of_its_place_is_not_compared() {
    let one = first().turns(1, &["a", "b"]);
    let mut other = second(1);
    (other.weights, other.heat) = ("v", 0.9);
    let two = other.turns(2, &["c", "d"]);
    let all = json!(["weights", "sampling", "loop"]);
    let lines: Vec<&str> = two.lines().collect();
    let late = [&lines[1..6], &lines[..1], &lines[6..]].concat();
    let twice = [&lines[..6], &lines[..1], &lines[6..]].concat();
    for moved in [late, twice] {
        let moved = moved.join("\n") + "\n";
        let read = branch("place", &[&one, &moved], RUN).unwrap();
        assert_eq!(
            (&read[0]["unlike"], &read[0]["not_known"]),
            (&json!([]), &all)
        );
    }
}

/// **What is no such pair is refused by a word.**
///
/// Perturbation: leave any of the checks out and this fails.
#[test]
fn what_is_no_branch_is_refused() {
    let one = first().turns(1, &["a", "b"]);
    let two = second(1).turns(2, &["c"]);
    let mut foreign = first();
    foreign.session = "elsewhere";
    let mut itself = second(1);
    itself.load["lineage"]["built_from"]["run"] = json!("one-play-on");
    let mut torn = second(1);
    torn.load["lineage"]["built_from"] = json!({"run": "one"});
    for (records, run, reason) in [
        (vec![one.clone(), two.clone()], "nobody", "run_not_held"),
        (vec![two.clone()], "one-play-on", "run_not_held"),
        (vec![one.clone(), two.clone()], "one", "plays_on_from_none"),
        (
            vec![one.clone(), second(9).turns(10, &["c"])],
            "one-play-on",
            "turn_not_held",
        ),
        (
            vec![foreign.turns(1, &["a"]), two.clone()],
            "one-play-on",
            "other_session",
        ),
        (
            vec![one.clone(), itself.turns(2, &["c"])],
            "one-play-on",
            "other",
        ),
        (
            vec![one.clone(), torn.turns(2, &["c"])],
            "one-play-on",
            "other",
        ),
    ] {
        let records: Vec<&str> = records.iter().map(String::as_str).collect();
        assert_eq!(
            branch("none", &records, &["--run", run]).unwrap_err(),
            reason
        );
    }
    for more in [
        &[][..],
        &["--run"],
        &["--run", "one", "--run", "one"],
        &["--run", "one", "--text"],
    ] {
        assert_eq!(branch("usage", &[&one], more).unwrap_err(), "ask_not_known");
    }
}

/// **The agent's own turn at a shutdown is no next message**, of either run: a
/// page finds none there, as where the run ended at the cut. One that the
/// record does not settle is given.
///
/// Perturbation: give the turn whatever its kind on the first run or on the
/// second, or leave out one that is not settled, and this fails.
#[test]
fn a_shutdown_s_turn_is_no_next_message() {
    let ends = |record: &str, turn: &str, reply: Value| {
        let mut text = record.to_owned();
        let run = serde_json::from_str::<Value>(record.lines().next().unwrap()).unwrap();
        let mut close = json!({"close": "clean"});
        if !reply.is_string() {
            close["reply"] = reply;
        }
        let from = record.lines().count();
        for (at, (kind, payload)) in [
            ("turn.started", json!({"request": "Write down the work."})),
            ("message.user", json!({"role": "user", "content": []})),
            ("model.output", json!({"emission": "x"})),
            ("turn.closed", close),
        ]
        .iter()
        .enumerate()
        {
            let event = json!({"session": "s", "run": run["run"], "turn": turn,
                "sequence": (from + at).to_string(), "kind": kind, "payload": payload});
            text += &format!("{event}\n");
        }
        text
    };
    let one = first().turns(1, &["a", "b"]);
    let two = second(2).turns(3, &["c"]);
    let changed =
        |one: &str, two: &str| branch("shutdown", &[one, two], RUN).unwrap()[0]["changed"].clone();
    let typed = json!({"turn": "t-3", "request": "c"});
    let shut = ends(&one, "t-3", Value::Null);
    assert_eq!(changed(&shut, &two), json!({"second": typed}));
    let none = ends(&second(2).turns(3, &[]), "t-3", Value::Null);
    assert_eq!(changed(&shut, &none), json!({}));
    let unsettled = changed(&ends(&one, "t-3", "none".into()), &two);
    assert_eq!(unsettled["first"]["turn"], "t-3");
}
