//! `replay-result`, per `weaver-analysis-Spec` section 17: a replay held to the
//! turn it replayed, by what the model was fed and what it wrote.

use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

const RUN: &str = "2026-08-29T21:50:19.925Z-karl-93ebb51980edc046";

/// The recorded pair: a run of two turns, and the replay of both.
fn pair() -> (Vec<Value>, Vec<Value>) {
    let read = |name: &str| -> Vec<Value> {
        let text = std::fs::read_to_string(fixture(name)).unwrap();
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    (
        read("diagnostic-certified.ndjson"),
        read("serving-source.ndjson"),
    )
}

/// What the verb wrote of the two, or its refusal.
fn result(replay: &[Value], record: &[Value], turn: &str) -> Result<Value, String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "weaver-result-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    let write = |name: &str, lines: &[Value]| {
        let path = dir.join(name);
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let (replay, record) = (write("replay", replay), write("record", record));
    let said = ask(&[&replay, &record, "--run", RUN, "--turn", turn]);
    std::fs::remove_dir_all(&dir).unwrap();
    said
}

fn ask(arguments: &[&str]) -> Result<Value, String> {
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("replay-result")
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    if out.status.success() {
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(text.lines().count(), 1);
        return Ok(serde_json::from_str(&text).unwrap());
    }
    assert!(out.stdout.is_empty() && out.status.code() == Some(1));
    let said = String::from_utf8(out.stderr).unwrap();
    let why: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
    Err(why["analysis_refusal"].as_str().unwrap().to_owned())
}

/// The replay's measurement of a turn, to be changed.
fn measured<'a>(replay: &'a mut [Value], turn: &str) -> &'a mut Value {
    let of = |line: &&mut Value| line["kind"] == "model.measurement" && line["turn"] == turn;
    &mut replay.iter_mut().find(of).unwrap()["payload"]
}

fn close(replay: &mut [Value], outcome: Value) {
    replay.last_mut().unwrap()["payload"] = json!({"outcome": outcome});
}

/// The replay's lines up to the close of a turn, and its own close.
fn through(replay: &[Value], turn: &str) -> Vec<Value> {
    let at = replay
        .iter()
        .position(|line| line["kind"] == "turn.closed" && line["turn"] == turn);
    let mut cut = replay[..=at.unwrap()].to_vec();
    cut.push(replay.last().unwrap().clone());
    cut
}

/// **A replay that certified and holds the record's own tokens followed it.**
/// The line says how the two are known to belong together, and carries the
/// digest that a mark on the turn holds.
///
/// Perturbation: take the replay's word with no look at the tokens, or give
/// another digest, and this and the refusals below fail.
#[test]
fn a_replay_that_followed_the_record_says_so() {
    let (replay, record) = pair();
    // The files as recorded, since the digest is over the lines as spelled.
    let (first, second) = (
        fixture("diagnostic-certified.ndjson"),
        fixture("serving-source.ndjson"),
    );
    let line = ask(&[&first, &second, "--run", RUN, "--turn", "t-2"]).unwrap();
    assert_eq!(line["line"], "replay_result");
    assert_eq!((&line["run"], &line["turn"]), (&json!(RUN), &json!("t-2")));
    assert_eq!(line["state"], "followed");
    assert_eq!(
        line["words"],
        "The replay followed the record, word for word."
    );
    assert_eq!(line["tied"], "by_content");
    assert_eq!((&line["generations"], &line["of"]), (&json!(2), &json!(2)));
    assert_eq!(line["reader_elected"], false);
    assert_eq!(line["replay_run"], replay[0]["run"]);
    assert_eq!(line["replay_session"], replay[0]["session"]);
    assert_eq!(line["header"]["runs"], json!([replay[0]["run"], RUN]));
    assert_eq!(line["header"]["facts"][0]["bracket"], "certified");
    for absent in ["differed", "reason", "why"] {
        assert!(line.get(absent).is_none(), "{absent}");
    }
    let chat = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["chat", &fixture("serving-source.ndjson")])
        .args(["--run", RUN, "--turn", "t-2"])
        .output()
        .unwrap();
    let chat = String::from_utf8(chat.stdout).unwrap();
    let exchange: Value = serde_json::from_str(chat.lines().nth(1).unwrap()).unwrap();
    assert_eq!(line["turn_sha256"], exchange["turn_sha256"]);
    // One cut at the first turn is the first turn's.
    let line = result(&through(&replay, "t-1"), &record, "t-1").unwrap();
    assert_eq!(
        (&line["state"], &line["of"]),
        (&json!("followed"), &json!(1))
    );
}

/// **A replay that is not this turn's is refused**, whatever its close says:
/// one that ends elsewhere, was fed or wrote other tokens, or ran another
/// model.
///
/// Perturbation: leave out any one of the comparisons and this fails.
#[test]
fn a_replay_of_something_else_is_refused() {
    let (replay, record) = pair();
    let refused = |change: &dyn Fn(&mut Vec<Value>), turn: &str| {
        let mut replay = replay.clone();
        change(&mut replay);
        result(&replay, &record, turn).unwrap_err()
    };
    let why = refused(&|_| (), "t-1");
    assert!(
        why.contains("holds 2 generations and the run holds 1"),
        "{why}"
    );
    let why = refused(&|replay| *replay = through(replay, "t-1"), "t-2");
    assert!(
        why.contains("holds 1 generations and the run holds 2"),
        "{why}"
    );
    for (name, value, what) in [
        ("model", json!("another"), "the model"),
        ("weights_hash", json!("00"), "the weights"),
        ("input_tokens", json!([1, 2]), "the input"),
        ("output_tokens", json!([1, 2]), "the output"),
    ] {
        let why = refused(
            &|replay| measured(replay, "t-2")[name] = value.clone(),
            "t-2",
        );
        let whole = format!("they differ in {what}, at generation 0 of turn t-2");
        assert!(why.contains(&whole), "{why}");
        let why = refused(&|replay| measured(replay, "t-2")[name] = Value::Null, "t-2");
        assert!(
            why.contains(&format!("holds no {name} that reads")),
            "{why}"
        );
    }
    // The run's own measurement may be the one that does not read.
    let mut unread = record.clone();
    measured(&mut unread, "t-1")["output_tokens"] = json!("many");
    let why = result(&replay, &unread, "t-2").unwrap_err();
    assert!(why.contains("holds no output_tokens that reads"), "{why}");
    assert!(why.contains(RUN), "{why}");
    let renamed = |replay: &mut Vec<Value>| {
        for line in replay.iter_mut().filter(|line| line["turn"] == "t-2") {
            line["turn"] = "t-7".into();
        }
    };
    let why = refused(&renamed, "t-2");
    assert!(why.contains("they differ in the turn's name"), "{why}");
    // One token more is another answer.
    let longer = |replay: &mut Vec<Value>| {
        let tokens = &mut measured(replay, "t-2")["output_tokens"];
        tokens.as_array_mut().unwrap().push(json!(1));
    };
    assert!(refused(&longer, "t-2").contains("the output"));
}

/// **A replay that came out differently says where**: the turn, the
/// generation, the token's place in it, and the two tokens. The close and the
/// tokens must agree on them.
///
/// Perturbation: count the place from 1, take the close's word where the
/// tokens part elsewhere, or let one part before its last generation, and
/// this fails.
#[test]
fn a_replay_that_differed_says_where() {
    let (replay, record) = pair();
    let mut other = replay.clone();
    let was = measured(&mut other, "t-2")["output_tokens"][3].clone();
    measured(&mut other, "t-2")["output_tokens"][3] = json!(5);
    // What it drew afterwards parts too, and is not looked at.
    measured(&mut other, "t-2")["output_tokens"][6] = json!(6);
    let parted = |recorded: &Value, came: u64| {
        json!({"kind": "diverged", "divergence": {"kind": "token_path", "position": 77,
            "recorded": recorded, "recomputed": came}})
    };
    close(&mut other, parted(&was, 5));
    let line = result(&other, &record, "t-2").unwrap();
    assert_eq!(
        (&line["state"], &line["tied"]),
        (&json!("differed"), &json!("by_content"))
    );
    assert_eq!(
        line["differed"],
        json!({"turn": "t-2", "generation": 0, "part": "output", "token": 3,
            "position": 77, "recorded": was, "recomputed": 5})
    );
    close(&mut other, parted(&was, 8));
    assert!(result(&other, &record, "t-2").is_err());

    // It ended at the first turn, so the second was never reached.
    let mut early = through(&replay, "t-1");
    let was = measured(&mut early, "t-1")["input_tokens"][0].clone();
    measured(&mut early, "t-1")["input_tokens"][0] = json!(9);
    close(&mut early, parted(&was, 9));
    let line = result(&early, &record, "t-2").unwrap();
    assert_eq!(line["differed"]["part"], "input");
    assert_eq!((&line["generations"], &line["of"]), (&json!(1), &json!(2)));

    // The same in the first of two is no replay's end.
    let mut both = replay.clone();
    measured(&mut both, "t-1")["input_tokens"][0] = json!(9);
    close(&mut both, parted(&was, 9));
    assert!(result(&both, &record, "t-2").is_err());

    // Every word the same, and the inside of the model not.
    let mut inside = replay.clone();
    close(
        &mut inside,
        json!({"kind": "diverged", "divergence": {"kind": "readout", "position": 9, "layer": 4}}),
    );
    let line = result(&inside, &record, "t-2").unwrap();
    assert_eq!(line["differed"], json!({"position": 9, "layer": 4}));
}

/// **A replay that stopped or has no end says so**, with the reason it gives,
/// and says that nothing shows whose it is where it generated nothing.
///
/// Perturbation: call either tied by its content with no generation in it,
/// lose the reason, or refuse a record with no close, and this fails.
#[test]
fn a_replay_that_stopped_or_has_no_end_says_so() {
    let (replay, record) = pair();
    let stopped = fixture("diagnostic-abandoned.ndjson");
    let line = ask(&[
        &stopped,
        &fixture("serving-source.ndjson"),
        "--run",
        RUN,
        "--turn",
        "t-2",
    ])
    .unwrap();
    assert_eq!(
        (&line["state"], &line["tied"]),
        (&json!("stopped"), &json!("not_shown"))
    );
    assert_eq!(line["reason"], "replay_ask_unanswered");
    assert!(line.get("why").is_none());
    let mut refused = replay[..1].to_vec();
    refused.push(replay.last().unwrap().clone());
    let reason = |reason: Value| json!({"kind": "abandoned", "reason": reason});
    close(
        &mut refused,
        reason(json!({"kind": "identity_refused", "detail": "no prompt"})),
    );
    let line = result(&refused, &record, "t-2").unwrap();
    assert_eq!(
        (&line["reason"], &line["why"]),
        (&json!("identity_refused"), &json!("no prompt"))
    );
    close(
        &mut refused,
        reason(json!({"kind": "replay_answer_past_bound", "bytes": 9, "bound": 8})),
    );
    let line = result(&refused, &record, "t-2").unwrap();
    assert_eq!(line["why"], r#"{"bound":8,"bytes":9}"#);

    let mut open = replay[..replay.len() - 1].to_vec();
    let tokens = &mut measured(&mut open, "t-2")["output_tokens"];
    tokens.as_array_mut().unwrap().truncate(4);
    let line = result(&open, &record, "t-2").unwrap();
    assert_eq!(
        (&line["state"], &line["tied"]),
        (&json!("not_ended"), &json!("by_content"))
    );
    // Cut off or not, what stands of it must be the record's.
    measured(&mut open, "t-2")["output_tokens"][0] = json!(3);
    assert!(result(&open, &record, "t-2").is_err());
}

/// **What cannot be judged is refused**: a first file that is no replay or
/// holds two, a record that is one, a turn that is not whole or stands after
/// one that is not, one the model was not asked in, a close that says nothing
/// known, and a wrong usage.
///
/// Perturbation: judge any of these and this fails.
#[test]
fn what_cannot_be_judged_is_refused() {
    let (replay, record) = pair();
    let said =
        |replay: &[Value], record: &[Value], turn: &str| result(replay, record, turn).unwrap_err();
    assert!(said(&record, &record, "t-2").contains("not a replay's record"));
    let two = [replay.clone(), replay.clone()].concat();
    assert!(said(&two, &record, "t-2").contains("more than one replay"));
    assert!(said(&replay, &replay, "t-2").contains("is a replay, whose turns"));
    assert!(said(&replay, &record, "t-9").contains("holds no turn t-9"));
    let without = |turn: &str, kind: &str| -> Vec<Value> {
        let gone = |line: &&Value| !(line["turn"] == turn && line["kind"] == kind);
        record.iter().filter(gone).cloned().collect()
    };
    let why = said(&replay, &without("t-2", "model.output"), "t-2");
    assert!(
        why.contains("turn t-2") && why.contains("is not whole"),
        "{why}"
    );
    let why = said(&replay, &without("t-1", "model.output"), "t-2");
    assert!(
        why.contains("a replay of turn t-2 goes through it"),
        "{why}"
    );
    let mut silent = record.clone();
    let sequence = record.len();
    for (at, kind) in ["turn.started", "turn.closed"].iter().enumerate() {
        let mut line = record.last().unwrap().clone();
        line["turn"] = "t-3".into();
        line["kind"] = (*kind).into();
        line["sequence"] = (sequence + at).to_string().into();
        line["payload"] = json!({"close": "clean"});
        silent.push(line);
    }
    assert!(said(&replay, &silent, "t-3").contains("asked the model for nothing"));
    let mut newer = replay.clone();
    close(&mut newer, json!({"kind": "paused"}));
    assert!(said(&newer, &record, "t-2").contains("a newer one may read it"));
    newer.last_mut().unwrap()["payload"] = json!({});
    assert!(said(&newer, &record, "t-2").contains("states no outcome"));

    let (a, b) = (
        fixture("diagnostic-certified.ndjson"),
        fixture("serving-source.ndjson"),
    );
    for usage in [
        &[a.as_str()][..],
        &[&a, "--run", RUN, "--turn", "t-2"],
        &[&a, &b, "--run", RUN],
        &[&a, &b, "--turn", "t-2"],
        &[&a, "-", "--run", RUN, "--turn", "t-2"],
        &[&a, &b, "--run", RUN, "--turn", "t-2", "--turn", "t-2"],
        &[&a, &b, "--run", RUN, "--turn", "--brief"],
    ] {
        assert!(
            ask(usage).unwrap_err().contains("replay-result takes"),
            "{usage:?}"
        );
    }
}

/// **A place is counted within its turn**, so the second generation of the
/// second turn is 1 there, and not the third of the run.
///
/// Perturbation: count the generations over the run, or never past the first
/// of a turn, and this fails.
#[test]
fn a_generation_is_counted_within_its_turn() {
    let (replay, record) = pair();
    // Each asks and is answered three times in the second turn.
    let thrice = |lines: &[Value]| -> Vec<Value> {
        let of_it = |line: &&Value| {
            let kind = line["kind"].as_str().unwrap();
            line["turn"] == "t-2" && kind.starts_with("model.")
        };
        let asked: Vec<Value> = lines.iter().filter(of_it).cloned().collect();
        let after = lines.iter().rposition(|line| of_it(&line)).unwrap() + 1;
        let (before, rest) = lines.split_at(after);
        let mut all = [before, &asked, &asked, rest].concat();
        for (at, line) in all.iter_mut().enumerate() {
            line["sequence"] = at.to_string().into();
        }
        all
    };
    let (mut replay, record) = (thrice(&replay), thrice(&record));
    let line = result(&replay, &record, "t-2").unwrap();
    assert_eq!(
        (&line["state"], &line["of"]),
        (&json!("followed"), &json!(4))
    );
    let last = replay
        .iter()
        .rposition(|line| line["kind"] == "model.measurement")
        .unwrap();
    let was = replay[last]["payload"]["output_tokens"][0].clone();
    replay[last]["payload"]["output_tokens"][0] = json!(5);
    let parted = json!({"kind": "token_path", "position": 7, "recorded": was, "recomputed": 5});
    close(
        &mut replay,
        json!({"kind": "diverged", "divergence": parted}),
    );
    let line = result(&replay, &record, "t-2").unwrap();
    assert_eq!(line["differed"]["turn"], "t-2");
    assert_eq!(line["differed"]["generation"], 2);
}

/// **One answer may be the longer one**: the replay's close writes 0 for the
/// token that the other does not have, and the line leaves it out.
///
/// Perturbation: hold the close's 0 against no token, or give it as a token,
/// and this fails.
#[test]
fn a_replay_that_ended_sooner_or_later_says_where() {
    let (replay, record) = pair();
    let mut other = replay.clone();
    let tokens = &mut measured(&mut other, "t-2")["output_tokens"];
    let last = tokens.as_array_mut().unwrap().pop().unwrap();
    let place = tokens.as_array().unwrap().len();
    let parted = |recorded: &Value, came: &Value| {
        json!({"kind": "diverged", "divergence": {"kind": "token_path", "position": 9,
            "recorded": recorded, "recomputed": came}})
    };
    close(&mut other, parted(&last, &json!(0)));
    let line = result(&other, &record, "t-2").unwrap();
    assert_eq!(
        line["differed"],
        json!({"turn": "t-2", "generation": 0, "part": "output", "token": place,
            "position": 9, "recorded": last})
    );
    close(&mut other, parted(&last, &json!(4)));
    assert!(result(&other, &record, "t-2").is_err());

    let mut longer = replay.clone();
    let tokens = &mut measured(&mut longer, "t-2")["output_tokens"];
    tokens.as_array_mut().unwrap().push(json!(6));
    close(&mut longer, parted(&json!(0), &json!(6)));
    let line = result(&longer, &record, "t-2").unwrap();
    assert_eq!(line["differed"]["token"], place + 1);
    assert_eq!(line["differed"]["recomputed"], 6);
    assert!(line["differed"].get("recorded").is_none());
}

/// **A close that names two tokens over a replay with every token the
/// record's is refused**: the agent writes a generation before it compares it,
/// so no true record says so.
///
/// Perturbation: answer `differed` with no place, and this fails.
#[test]
fn a_replay_that_differed_nowhere_is_refused() {
    let (mut replay, record) = pair();
    let parted = json!({"kind": "token_path", "position": 7, "recorded": 3, "recomputed": 5});
    close(
        &mut replay,
        json!({"kind": "diverged", "divergence": parted}),
    );
    let why = result(&replay, &record, "t-2").unwrap_err();
    assert!(
        why.contains("every token it holds is the record's"),
        "{why}"
    );
}

/// **A replay may refuse the model after a generation**, and says so with other
/// weights in its record than the run's. That generation shows nothing of
/// whose replay it is, and the ones before it do.
///
/// Perturbation: hold that generation to the record's, count it as showing
/// something, or let one before it differ, and this fails.
#[test]
fn a_replay_that_refused_the_model_after_a_generation_says_so() {
    let (replay, record) = pair();
    let refused = json!({"kind": "abandoned",
        "reason": {"kind": "identity_refused", "detail": "other weights"}});
    for (turn, tied) in [("t-1", "not_shown"), ("t-2", "by_content")] {
        let mut other = through(&replay, turn);
        close(&mut other, refused.clone());
        assert_eq!(
            result(&other, &record, "t-2").unwrap()["tied"],
            "by_content"
        );
        measured(&mut other, turn)["weights_hash"] = json!("00");
        let line = result(&other, &record, "t-2").unwrap();
        assert_eq!(
            (&line["state"], &line["tied"]),
            (&json!("stopped"), &json!(tied))
        );
        assert_eq!(line["why"], "other weights");
    }
    let mut other = replay.clone();
    close(&mut other, refused);
    measured(&mut other, "t-1")["weights_hash"] = json!("00");
    assert!(result(&other, &record, "t-2").is_err());
    // A stop for any other reason says nothing against the model.
    let mut other = replay.clone();
    let unanswered = json!({"kind": "abandoned", "reason": {"kind": "replay_ask_unanswered"}});
    close(&mut other, unanswered);
    measured(&mut other, "t-2")["weights_hash"] = json!("00");
    assert!(result(&other, &record, "t-2").is_err());
}
