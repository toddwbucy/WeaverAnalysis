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
    Err(said.lines().next().unwrap().to_owned())
}

/// The replay with what its record says of the run and the last turn.
fn named(replay: &[Value], run: Value, through: Value) -> Vec<Value> {
    let mut replay = replay.to_vec();
    let identity = |line: &&mut Value| line["kind"] == "replay.identity";
    let said = &mut replay.iter_mut().find(identity).unwrap()["payload"];
    for (member, value) in [("replayed_run", run), ("through", through)] {
        if !value.is_null() {
            said[member] = value;
        }
    }
    replay
}

/// The replay's measurement of a turn, to be changed.
fn measured<'a>(replay: &'a mut [Value], turn: &str) -> &'a mut Value {
    let of = |line: &&mut Value| line["kind"] == "model.measurement" && line["turn"] == turn;
    &mut replay.iter_mut().find(of).unwrap()["payload"]
}

/// The lines numbered on from the first, as no line was lost.
fn numbered(lines: &mut [Value]) {
    for (at, line) in lines.iter_mut().enumerate() {
        line["sequence"] = at.to_string().into();
    }
}

/// Each turn of the answer with what became of it.
fn states(line: &Value) -> Vec<String> {
    let of = |turn: &Value| {
        let word = |name: &str| turn[name].as_str().unwrap().to_owned();
        format!("{} {}", word("turn"), word("state"))
    };
    line["turns"].as_array().unwrap().iter().map(of).collect()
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
    for absent in ["differed", "parted", "reason", "why"] {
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
    assert_eq!(states(&line), ["t-1 same", "t-2 same"]);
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

/// The recorded turn with words of its own: each token wrote its number and a
/// blank, but the fourth and the fifth, which share one character.
fn worded(record: &mut [Value], turn: &str) -> usize {
    let tokens = measured(record, turn)["output_tokens"].as_array().unwrap();
    let many = tokens.len();
    let each = |at: usize| match at {
        3 => ("\u{e9}".to_owned(), 1),
        4 => (String::new(), 1),
        _ => (format!("{at} "), format!("{at} ").len()),
    };
    let (text, lengths): (String, Vec<usize>) = (0..many).map(each).unzip();
    measured(record, turn)["output_token_bytes"] = json!(lengths);
    let of = |line: &&mut Value| line["kind"] == "model.output" && line["turn"] == turn;
    record.iter_mut().find(of).unwrap()["payload"]["emission"] = json!(text);
    many
}

/// **The place where a replay parted can be drawn**: the recorded text before
/// it, the recorded piece, and the piece the replay chose where its close says
/// it. Nothing else of the replay is a word it chose.
///
/// Perturbation: cut inside a shared character, take the replay's own text for
/// its choice, name another output, leave a lack unsaid, or say a side that had
/// not ended, and this fails.
#[test]
fn a_place_that_parted_can_be_drawn() {
    let (replay, mut record) = pair();
    let many = worded(&mut record, "t-2");
    let output = |line: &&Value| line["kind"] == "model.output" && line["turn"] == "t-2";
    let sequence = record.iter().find(output).unwrap()["sequence"].clone();
    let at = |place: usize, record: &[Value], more: Value| {
        let mut other = replay.clone();
        let was = measured(&mut other, "t-2")["output_tokens"][place].clone();
        measured(&mut other, "t-2")["output_tokens"][place] = json!(5);
        let mut said = json!({"kind": "token_path", "position": 77, "recorded": was,
            "recomputed": 5});
        said.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        close(&mut other, json!({"kind": "diverged", "divergence": said}));
        let line = result(&other, record, "t-2").unwrap();
        assert_eq!(states(&line), ["t-1 same", "t-2 differed"]);
        line["parted"].clone()
    };
    let none = json!({"reason": "not_in_record"});
    assert_eq!(
        at(2, &record, json!({})),
        json!({"turn": "t-2", "what": "answer", "output": sequence, "piece": 2, "pieces": many,
            "before": "0 1 ", "recorded": "2 ", "no_replayed": none})
    );
    let texts = json!({"recorded_text": "x", "recomputed_text": "ten"});
    let told = at(2, &record, texts.clone());
    assert_eq!(
        (&told["recorded"], &told["replayed"]),
        (&json!("2 "), &json!("ten"))
    );
    assert!(told.get("no_replayed").is_none());
    for place in [3, 4] {
        let shared = at(place, &record, json!({}));
        assert_eq!(shared["piece"], place);
        assert_eq!(shared["before"], "0 1 2 ");
        assert_eq!(shared["recorded"], "\u{e9}");
    }

    let lack = |change: &dyn Fn(&mut Vec<Value>), reason: &str| {
        let mut record = record.clone();
        change(&mut record);
        let parted = at(2, &record, json!({}));
        assert_eq!(parted["no_words"], json!({"reason": reason}));
        assert!(parted.get("before").is_none() && parted.get("recorded").is_none());
        // The close may still say both pieces.
        let parted = at(2, &record, texts.clone());
        assert_eq!(
            (&parted["recorded"], &parted["replayed"]),
            (&json!("x"), &json!("ten"))
        );
    };
    let bytes = |to: Value| {
        move |record: &mut Vec<Value>| measured(record, "t-2")["output_token_bytes"] = to.clone()
    };
    let without = |record: &mut Vec<Value>| {
        let of = measured(record, "t-2").as_object_mut().unwrap();
        of.remove("output_token_bytes");
    };
    lack(&without, "no_lengths");
    lack(&bytes(json!([1])), "not_fitting");
    lack(&bytes(json!("many")), "not_fitting");
    let mute = |record: &mut Vec<Value>| {
        let of = |line: &&mut Value| line["kind"] == "model.output" && line["turn"] == "t-2";
        record.iter_mut().find(of).unwrap()["payload"]["emission"] = json!(7);
    };
    lack(&mute, "no_text");
}

/// **A measurement takes no output from before the run's `load` or the request
/// it answers**, since that text is another answer's.
///
/// Perturbation: keep the output over either of the two, and this fails.
#[test]
fn an_output_left_unmeasured_is_no_later_answer_s() {
    let (replay, mut record) = pair();
    worded(&mut record, "t-2");
    let mut other = replay.clone();
    let was = std::mem::replace(
        &mut measured(&mut other, "t-2")["output_tokens"][2],
        json!(5),
    );
    let said = json!({"kind": "token_path", "position": 77, "recorded": was, "recomputed": 5});
    close(&mut other, json!({"kind": "diverged", "divergence": said}));
    let place = |record: &[Value], kind: &str| {
        let of = |line: &Value| line["kind"] == kind && line["turn"] == "t-2";
        record.iter().position(of).unwrap()
    };
    let (request, output) = (
        place(&record, "model.request"),
        place(&record, "model.output"),
    );
    let mut asked_again = record.clone();
    let left = asked_again.remove(output);
    asked_again.insert(request, left);
    let mut loaded_again = record.clone();
    let mut load = record[0].clone();
    assert_eq!(load["kind"], "load");
    load["payload"] = json!({});
    loaded_again.insert(output + 1, load);
    for mut record in [asked_again, loaded_again] {
        numbered(&mut record);
        let line = result(&other, &record, "t-2").unwrap();
        let parted = &line["parted"];
        assert_eq!(parted["no_words"], json!({"reason": "no_text"}), "{line}");
        for absent in ["output", "before", "recorded"] {
            assert!(parted.get(absent).is_none(), "{absent}: {line}");
        }
    }
}

/// **A side that had ended is said**, what went in parts with no words, and so
/// does the inside of the model.
///
/// Perturbation: say the other side, give the words of an answer for what went
/// in, or name no turn where every word is the same, and this fails.
#[test]
fn a_place_with_no_piece_on_one_side_says_which() {
    let (replay, mut record) = pair();
    let many = worded(&mut record, "t-2");
    let parted = |replay: &[Value]| {
        let line = result(replay, &record, "t-2").unwrap();
        assert_eq!(states(&line), ["t-1 same", "t-2 differed"]);
        line["parted"].clone()
    };
    let token = |recorded: &Value, came: &Value| {
        json!({"kind": "diverged", "divergence": {"kind": "token_path", "position": 7,
            "recorded": recorded, "recomputed": came}})
    };
    let mut longer = replay.clone();
    let tokens = &mut measured(&mut longer, "t-2")["output_tokens"];
    tokens.as_array_mut().unwrap().push(json!(6));
    close(&mut longer, token(&json!(0), &json!(6)));
    let line = parted(&longer);
    assert_eq!(
        (&line["ended"], &line["piece"]),
        (&json!("recorded"), &json!(many))
    );
    assert!(
        line["before"]
            .as_str()
            .unwrap()
            .ends_with(&format!(" {} ", many - 1))
    );
    assert!(line.get("recorded").is_none() && line.get("no_replayed").is_some());

    let mut shorter = replay.clone();
    let tokens = &mut measured(&mut shorter, "t-2")["output_tokens"];
    let last = tokens.as_array_mut().unwrap().pop().unwrap();
    close(&mut shorter, token(&last, &json!(0)));
    let line = parted(&shorter);
    assert_eq!(line["ended"], "replayed");
    assert_eq!(line["recorded"], format!("{} ", many - 1));
    assert!(line.get("replayed").is_none() && line.get("no_replayed").is_none());

    let mut fed = replay.clone();
    let input = &mut measured(&mut fed, "t-2")["input_tokens"];
    let (was, of) = (input[1].clone(), input.as_array().unwrap().len());
    input[1] = json!(9);
    close(&mut fed, token(&was, &json!(9)));
    let whole = json!({"turn": "t-2", "what": "input", "piece": 1, "pieces": of});
    assert_eq!(parted(&fed), whole);

    let mut inside = replay.clone();
    let readout = json!({"kind": "readout", "position": 9, "layer": 4});
    close(
        &mut inside,
        json!({"kind": "diverged", "divergence": readout}),
    );
    let whole = json!({"turn": "t-2", "what": "inside", "layer": 4});
    assert_eq!(parted(&inside), whole);
}

/// **Each turn up to the one asked for says what became of it**, also one that
/// asked the model for nothing, and one the replay ended in or before.
///
/// Perturbation: call a turn the same that the replay did not reach or did not
/// end, leave a silent turn out, or list one past the one asked for, and this
/// fails.
#[test]
fn every_turn_says_what_became_of_it() {
    let (replay, record) = pair();
    let at = |lines: &[Value], turn: &str| {
        let of = |line: &Value| line["turn"] == turn;
        lines.iter().position(of).unwrap()
    };
    // A turn between the two that asked the model for nothing.
    let mut silent = record.clone();
    let second = at(&silent, "t-2");
    let like = |kind: &str| {
        let of = |line: &&Value| line["kind"] == kind && line["turn"] == "t-1";
        let mut line = record.iter().find(of).unwrap().clone();
        line["turn"] = "t-1b".into();
        line
    };
    silent.splice(second..second, [like("turn.started"), like("turn.closed")]);
    numbered(&mut silent);
    let line = result(&replay, &silent, "t-2").unwrap();
    assert_eq!(states(&line), ["t-1 same", "t-1b not_asked", "t-2 same"]);
    let line = result(&through(&replay, "t-1"), &silent, "t-1").unwrap();
    assert_eq!(states(&line), ["t-1 same"]);

    let mut early = through(&replay, "t-1");
    let was = measured(&mut early, "t-1")["output_tokens"][0].clone();
    measured(&mut early, "t-1")["output_tokens"][0] = json!(9);
    let said = json!({"kind": "token_path", "position": 7, "recorded": was, "recomputed": 9});
    close(&mut early, json!({"kind": "diverged", "divergence": said}));
    let line = result(&early, &silent, "t-2").unwrap();
    assert_eq!(
        states(&line),
        ["t-1 differed", "t-1b not_asked", "t-2 not_reached"]
    );

    // It broke off in the middle of an answer, or between two of one turn.
    let mut open = replay[..replay.len() - 1].to_vec();
    let tokens = &mut measured(&mut open, "t-2")["output_tokens"];
    tokens.as_array_mut().unwrap().truncate(2);
    let line = result(&open, &record, "t-2").unwrap();
    assert_eq!(states(&line), ["t-1 same", "t-2 not_whole"]);
    let rename = |lines: &[Value]| -> Vec<Value> {
        let mut lines = lines.to_vec();
        let of = |line: &&mut Value| line["turn"] == "t-1" || line["turn"] == "t-2";
        lines
            .iter_mut()
            .filter(of)
            .for_each(|line| line["turn"] = "t-1".into());
        lines
    };
    let joined: Vec<Value> = {
        let mut once = rename(&record);
        let close = at(&record, "t-2") - 1;
        assert_eq!(once[close]["kind"], "turn.closed");
        once.drain(close..=close + 1);
        numbered(&mut once);
        once
    };
    let mut half = through(&replay, "t-1");
    half.pop();
    let line = result(&half, &joined, "t-1").unwrap();
    assert_eq!(states(&line), ["t-1 not_whole"]);

    // A replay that refused the model after a generation compared none of it.
    let mut refused = through(&replay, "t-1");
    measured(&mut refused, "t-1")["weights_hash"] = json!("00");
    let reason = json!({"kind": "identity_refused", "detail": "other weights"});
    close(&mut refused, json!({"kind": "abandoned", "reason": reason}));
    let line = result(&refused, &record, "t-2").unwrap();
    assert_eq!(states(&line), ["t-1 not_reached", "t-2 not_reached"]);
    assert!(line.get("parted").is_none());
}

/// **A replay that says whose it is is taken at its word where it speaks
/// against the ask, and held to its tokens all the same**: another run and
/// another turn are refused by a word, with the name to ask again with. One
/// that does not say both is read as before.
///
/// Perturbation: pass over either name, read a turn with no run, leave the
/// member out, take the name in place of the tokens, or say `not_shown` of a
/// replay that names its turn, and this fails.
#[test]
fn a_replay_that_says_whose_it_is_is_asked_first() {
    let (replay, record) = pair();
    let through_two = |run: &str| named(&replay, run.into(), 2.into());
    let tied = |replay: &[Value]| result(replay, &record, "t-2").unwrap()["tied"].clone();
    assert_eq!(tied(&through_two(RUN)), "by_name");
    for bare in [
        named(&replay, RUN.into(), Value::Null),
        named(&replay, Value::Null, 2.into()),
        // A turn of a run that is not named is no turn of this one.
        named(&replay, Value::Null, 1.into()),
    ] {
        assert_eq!(tied(&bare), "by_content");
    }

    let refused = |replay: &[Value], turn: &str| -> Value {
        serde_json::from_str(&result(replay, &record, turn).unwrap_err()).unwrap()
    };
    let other = refused(&through_two("r-other"), "t-2");
    assert_eq!(
        (&other["reason"], &other["replayed_run"]),
        (&json!("other_run"), &json!("r-other"))
    );
    let other = refused(&named(&replay, "r-other".into(), Value::Null), "t-2");
    assert_eq!(other["reason"], "other_run");
    let earlier = refused(&through_two(RUN), "t-1");
    assert_eq!(
        (&earlier["reason"], &earlier["replayed_turn"]),
        (&json!("other_turn"), &json!("t-2"))
    );
    assert!(earlier.get("replayed_run").is_none(), "{earlier}");
    let short = named(&through(&replay, "t-1"), RUN.into(), 1.into());
    let later = refused(&short, "t-2");
    assert_eq!(
        (&later["reason"], &later["replayed_turn"]),
        (&json!("other_turn"), &json!("t-1"))
    );
    assert_eq!(result(&short, &record, "t-1").unwrap()["tied"], "by_name");

    // The name does not stand in for the tokens.
    let mut false_name = through_two(RUN);
    measured(&mut false_name, "t-2")["output_tokens"] = json!([1, 2]);
    let why = refused(&false_name, "t-2");
    assert_eq!(why["reason"], "other");
    assert!(
        why["analysis_refusal"]
            .as_str()
            .unwrap()
            .contains("they differ in the output")
    );

    // One that ended before its first answer shows nothing, and says it.
    let begun = |replay: Vec<Value>| -> Vec<Value> {
        let at = replay
            .iter()
            .position(|line| line["kind"] == "model.measurement");
        replay[..at.unwrap()].to_vec()
    };
    assert_eq!(tied(&begun(replay.clone())), "not_shown");
    assert_eq!(tied(&begun(through_two(RUN))), "by_name");
}

/// **What a replay's record says of itself is known, read or not**: the line on
/// what was dropped names no part of it but a member that no agent has written.
///
/// Perturbation: leave `replay.identity` out of the known kinds, or one of its
/// members, and this fails.
#[test]
fn what_a_replay_says_of_itself_is_not_dropped() {
    let (replay, record) = pair();
    let mut replay = named(&replay, RUN.into(), 2.into());
    let identity = |line: &&mut Value| line["kind"] == "replay.identity";
    let said = &mut replay.iter_mut().find(identity).unwrap()["payload"];
    said["fed_sha256"] = "ab".repeat(32).into();
    said["of_tomorrow"] = 1.into();
    let dir = std::env::temp_dir().join(format!("weaver-result-known-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let write = |name: &str, lines: &[Value]| {
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(dir.join(name), text).unwrap();
    };
    write("replay", &replay);
    write("record", &record);
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .current_dir(&dir)
        .args([
            "replay-result",
            "replay",
            "record",
            "--run",
            RUN,
            "--turn",
            "t-2",
        ])
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let said = String::from_utf8(out.stderr).unwrap();
    assert!(said.contains("of_tomorrow"), "{said}");
    assert_eq!(said.matches("replay.identity").count(), 1, "{said}");
}
