//! conforms: analysis-a-side-run-ends-no-run
//! conforms: analysis-a-run-that-does-not-say-is-refused
//! conforms: analysis-a-fork-is-shown-between-the-turns
//!
//! Two runs of one agent that stand open at once in one record, per
//! `weaver-analysis-Spec` section 4: the agent's own run, and one cut from it
//! while it goes on. **No agent writes such a record yet**, so these are made
//! up. What is held is that each run is read as if the other were not there.

use std::process::{Command, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: &str = "seed";
const OWN: &str = "own";
const SIDE: &str = "own-play-on";

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("weaver-open-{name}-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, lines: &[String]) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, lines.concat()).unwrap();
        path.to_str().unwrap().to_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A run's lines, numbered from 0.
fn lines(run: &str, events: &[(&str, Option<&str>, Value)]) -> Vec<String> {
    let line = |(at, (kind, turn, payload)): (usize, &(&str, Option<&str>, Value))| {
        let line = json!({
            "session": "s", "run": run, "turn": turn, "sequence": at.to_string(),
            "kind": kind, "wall_ms": 1_797_758_101_000_u64 + at as u64, "payload": payload,
        });
        format!("{line}\n")
    };
    events.iter().enumerate().map(line).collect()
}

fn load(member: Value) -> Value {
    let mut load = json!({"tee": {"all_kinds": true, "keys": []}});
    for (key, value) in member.as_object().unwrap() {
        load[key] = value.clone();
    }
    load
}

fn turn<'a>(name: &'a str, asks: &str) -> Vec<(&'a str, Option<&'a str>, Value)> {
    let message =
        |role: &str, text: &str| json!({"role": role, "content": [{"type": "text", "text": text}]});
    let said = format!("On {asks}");
    let all = [
        ("turn.started", json!({"request": asks, "loop": "chat"})),
        ("message.user", message("user", asks)),
        (
            "model.request",
            json!({"rendered": asks, "template": "chatml",
                "stop": {"max_tokens": 512}, "sampling": {"temperature": 0.7,
                "top_k": 40, "top_p": 0.9, "repetition_penalty": 1.0, "repetition_window": 64,
                "seed": 7, "generation_seed": 11}}),
        ),
        ("model.output", json!({"emission": said, "capacity": 4096})),
        (
            "model.measurement",
            json!({"input_tokens": [1, 2], "output_tokens": [3, 4], "entropies": [0.2, 1.5],
                "model": "made-up", "weights_hash": "ab"}),
        ),
        ("message.assistant", message("assistant", &said)),
        (
            "loop.ask",
            json!({"ask": "decode", "arguments": {}, "value": {}}),
        ),
        (
            "turn.closed",
            json!({"close": "clean", "reply": {"decode": 1}}),
        ),
    ];
    all.into_iter()
        .map(|(kind, payload)| (kind, Some(name), payload))
        .collect()
}

/// The seed, the agent's own run of four turns, and the run that was cut from
/// it after its second.
fn made() -> [Vec<String>; 3] {
    let prompt = "You keep a garden.";
    let text = json!({"role": "system", "content": [{"type": "text", "text": prompt}]});
    let seed = [
        ("load", None, load(json!({}))),
        ("message.system", None, text),
        (
            "save_point",
            None,
            json!({"save_point": "aa", "run": SEED, "sequence": 1, "turn": 0, "name": "n"}),
        ),
        ("unload", None, json!({})),
    ];
    let seated = format!("{:x}", Sha256::digest(prompt));
    let recall = json!({"ask": {"verb": "identity"}, "count": 1, "seated": [seated],
        "returned": [{"run": SEED, "sequence": "1", "kind": "message.system"}]});
    let under = json!({"save_point": "aa", "run": SEED, "sequence": 1, "turn": 0,
        "named_at_restore": false});
    let mut from = under.clone();
    from["built_from"] = json!({"parent": "s", "run": OWN, "through": 2});
    let run = |load: Value, turns: &[(&'static str, &str)]| {
        let mut events = vec![("load", None, load), ("recall", None, recall.clone())];
        for (name, asks) in turns {
            events.extend(turn(name, asks));
        }
        events.push(("unload", None, json!({})));
        events
    };
    let own = run(
        load(json!({"lineage": under})),
        &[
            ("t-1", "water"),
            ("t-2", "feed"),
            ("t-3", "prune"),
            ("t-4", "sow"),
        ],
    );
    let close = own
        .iter()
        .position(|event| event.0 == "turn.closed" && event.1 == Some("t-2"));
    let landed = json!({"run": OWN, "count": 4, "sequence": close.unwrap()});
    let side = run(
        load(json!({"lineage": from, "changes": landed})),
        &[("t-3", "mow"), ("t-4", "rake")],
    );
    [lines(SEED, &seed), lines(OWN, &own), lines(SIDE, &side)]
}

/// The two runs in one record: the side run's lines stand in the agent's own
/// before the lines of these places, as many as are said with each.
fn mixed(own: &[String], side: &[String], at: &[(usize, usize)]) -> Vec<String> {
    let (mut all, mut left) = (Vec::new(), side.iter());
    for (place, line) in own.iter().enumerate() {
        for (_, many) in at.iter().filter(|(before, _)| *before == place) {
            all.extend(left.by_ref().take(*many).cloned());
        }
        all.push(line.clone());
    }
    all.extend(left.cloned());
    all
}

/// The answer without its header, which names the files, and the refusal.
/// Of a preload's stream nothing is left out.
fn ask(verb: &str, records: &[&str], more: &[&str]) -> (Vec<Value>, Vec<Value>) {
    let (success, stdout, stderr) = answer(verb, records, more);
    assert!(success, "{verb} {more:?}: {stderr:?}");
    (stdout, stderr)
}

/// The same, with whether the program answered 0.
fn answer(verb: &str, records: &[&str], more: &[&str]) -> (bool, Vec<Value>, Vec<Value>) {
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg(verb)
        .args(records)
        .args(more)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let read = |bytes: &[u8]| -> Vec<Value> {
        let text = std::str::from_utf8(bytes).unwrap();
        text.lines()
            .map(|line| {
                let mut line: Value = serde_json::from_str(line).unwrap();
                for member in ["header", "feeds"] {
                    line.as_object_mut().unwrap().remove(member);
                }
                line
            })
            .collect()
    };
    (out.status.success(), read(&out.stdout), read(&out.stderr))
}

/// **Each run is read as if the other were not there**, wherever the side
/// run's `load`, its turns and its `unload` fall, inside a turn of the agent's
/// own run too, and with the side run's end past the other's.
///
/// Perturbation: let a `load` that says `built_from` end the run before it, end
/// a rebuild with the record's last run whichever it is, or keep the turns of
/// two runs by their names alone, and this fails.
#[test]
fn each_of_two_open_runs_is_read_alone() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("alone");
    let seed = scratch.write("seed", &seed);
    let apart = [
        seed.clone(),
        scratch.write("own", &own),
        scratch.write("side", &side),
    ];
    let place = |kind: &str, turn: &str| place(&own, kind, turn);
    let whole = side.len();
    let cases = [
        (
            "between two turns",
            vec![(place("turn.started", "t-4"), whole)],
        ),
        (
            "its load and its turns inside turns",
            vec![
                (place("model.request", "t-3"), 2),
                (place("model.measurement", "t-3"), 5),
                (place("message.assistant", "t-4"), 6),
            ],
        ),
        (
            "line for line, and past the end of the other",
            (place("message.user", "t-3")..own.len())
                .map(|at| (at, 1))
                .collect(),
        ),
        ("behind it", vec![]),
    ];
    let run = |run: &'static str| vec!["--run", run];
    let turn = |run: &'static str| vec!["--run", run, "--turn", "t-3", "--unsure"];
    let cut = vec!["-", "--through", "own:3", "--as", "again"];
    let replay = [&cut[..], &["--diagnostic"]].concat();
    let asks: Vec<(&str, Vec<&str>)> = vec![
        ("chat", vec![]),
        ("chat", run(OWN)),
        ("chat", turn(OWN)),
        ("chat", turn(SIDE)),
        ("branch", run(SIDE)),
        ("runs", vec![]),
        ("stages", vec![]),
        ("transcript", run(OWN)),
        ("transcript", run(SIDE)),
        ("preload", vec!["-"]),
        ("preload", cut),
        ("preload", replay),
    ];
    let apart: Vec<&str> = apart.iter().map(String::as_str).collect();
    let alone: Vec<_> = asks
        .iter()
        .map(|(verb, more)| ask(verb, &apart, more))
        .collect();

    // What the two files say, so that no two empty answers are held alike.
    let exchanges = |lines: &[Value]| -> Vec<String> {
        let of = |line: &Value, name: &str| line[name].as_str().unwrap().to_owned();
        let held = lines.iter().filter(|line| line["line"] == "exchange");
        held.inspect(|line| assert_eq!(line["whole"], true, "{line}"))
            .map(|line| format!("{} {}", of(line, "run"), of(line, "turn")))
            .collect()
    };
    let wanted = [
        "own t-1",
        "own t-2",
        "own t-3",
        "own t-4",
        "own-play-on t-3",
        "own-play-on t-4",
    ];
    assert_eq!(exchanges(&alone[0].0), wanted);
    let rebuilt = &alone[9];
    let report = &rebuilt.1[0];
    assert_eq!(report["runs_played_on"], json!([SIDE]));
    assert!(report.get("turns_lost").is_none() && report.get("runs_open").is_none());
    let last = &rebuilt.0[rebuilt.0.len() - 2]["envelope"];
    assert_eq!(
        (&last["run"], &last["kind"]),
        (&json!(OWN), &json!("unload"))
    );

    for (name, at) in cases {
        let both = mixed(&own, &side, &at);
        assert_eq!(both.len(), own.len() + side.len(), "{name}");
        let both = scratch.write("both", &both);
        for ((verb, more), alone) in asks.iter().zip(&alone) {
            let read = ask(verb, &[&seed, &both], more);
            assert_eq!(&read, alone, "{name}: {verb} {more:?}");
        }
    }
}

/// **A side run that is still open keeps nothing from the other**, and the
/// other's finished turns are not lost by its `load`, though the agent's own
/// run has no `unload` yet either.
///
/// Perturbation: let a `load` that says `built_from` prove the run it names
/// over, and this fails.
#[test]
fn a_side_run_proves_no_run_over() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("over");
    let seed = scratch.write("seed", &seed);
    let own = &own[..own.len() - 1];
    let side = &side[..side.len() - 1];
    let both = scratch.write("both", &mixed(own, side, &[]));
    let (stream, report) = ask("preload", &[&seed, &both], &["-"]);
    let kept: Vec<&Value> = stream
        .iter()
        .map(|line| &line["envelope"])
        .filter(|line| line["run"] == OWN && line["kind"] == "turn.closed")
        .map(|line| &line["turn"])
        .collect();
    assert_eq!(kept, ["t-1", "t-2", "t-3", "t-4"]);
    assert!(report[0].get("turns_lost").is_none(), "{report:?}");
    assert_eq!(report[0]["runs_open"][0]["run"], OWN);
    assert_eq!(report[0]["runs_played_on"], json!([SIDE]));
}

/// The place of the first line of a kind in a turn.
fn place(run: &[String], kind: &str, turn: &str) -> usize {
    let is = |line: &String| {
        let line: Value = serde_json::from_str(line).unwrap();
        line["kind"] == kind && line["turn"] == turn
    };
    run.iter().position(is).unwrap()
}

/// The side run with a `load` that does not say what it is: as it would come
/// without `built_from`, and without a word of what it landed too.
fn unsaid(side: &[String], members: &[&str]) -> Vec<String> {
    let mut load: Value = serde_json::from_str(&side[0]).unwrap();
    let payload = load["payload"].as_object_mut().unwrap();
    for member in members {
        match *member {
            "built_from" => payload["lineage"].as_object_mut().unwrap().remove(*member),
            _ => payload.remove(*member),
        }
        .unwrap();
    }
    let mut side = side.to_vec();
    side[0] = format!("{load}\n");
    side
}

fn rebuilt_runs(stream: &[Value]) -> std::collections::BTreeSet<&str> {
    stream
        .iter()
        .filter_map(|line| line["envelope"]["run"].as_str())
        .collect()
}

/// **A run that began while another was open, and does not say what it is, is
/// refused**, where the record ends with it, where the other goes on after it,
/// and where a cut or a play-on stands on it. A cut of the other run stands on
/// nothing in doubt, and gives what it gave.
///
/// Perturbation: take the run as the agent's own next one, ask it of the
/// record's end alone, ask it of the cut's part of the record alone, leave it
/// out of the play-on's stream, or ask of the last run begun alone whether it is
/// open, and this fails.
#[test]
fn a_run_that_does_not_say_what_it_is_is_refused() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("unsaid");
    let seed = scratch.write("seed", &seed);
    let alone = scratch.write("alone", &own);
    let refused = |record: &str, more: &[&str], name: &str| {
        let (success, stream, said) = answer("preload", &[&seed, record], more);
        assert!(!success && stream.is_empty(), "{name} {more:?}");
        assert_eq!(
            said[0]["reason"], "runs_overlap",
            "{name} {more:?}: {said:?}"
        );
        let why = said[0]["analysis_refusal"].as_str().unwrap();
        assert!(why.contains(SIDE) && why.contains("built_from"), "{why}");
    };
    let within = place(&own, "model.request", "t-4");
    for members in [&["built_from"][..], &["built_from", "changes"]] {
        let side = unsaid(&side, members);
        // The other run is written to for the last time after the side run's
        // `load`, and the record ends with the side run: until 2026-12-31 the
        // rebuild was of the side run, and answered 0.
        let ends_with_it = mixed(&own, &side, &[(within, 2)]);
        let goes_on = mixed(&own, &side, &[(within, side.len())]);
        let between = place(&own, "turn.started", "t-4");
        let between = mixed(&own, &side, &[(between, side.len())]);
        for (name, lines) in [
            ("ends with it", ends_with_it),
            ("goes on after it", goes_on),
            ("between two turns", between),
        ] {
            let both = scratch.write("both", &lines);
            refused(&both, &["-"], name);
            refused(&both, &["-", "--run", SIDE, "--as", "again"], name);
            let through = format!("{SIDE}:3");
            refused(&both, &["-", "--through", &through, "--as", "again"], name);
            refused(
                &both,
                &["-", "--through", &through, "--over-save-point"],
                name,
            );
            for more in [
                &["-", "--run", OWN, "--as", "again"][..],
                &["-", "--through", "own:3", "--as", "again"],
                &["-", "--through", "own:3", "--over-save-point"],
            ] {
                let cut = ask("preload", &[&seed, &both], more).0;
                assert_eq!(
                    cut,
                    ask("preload", &[&seed, &alone], more).0,
                    "{name} {more:?}"
                );
            }
        }
        // Of three, the third began when the second was over, and the first was
        // still open.
        let name = |line: &String| line.replace(SIDE, "third");
        let third: Vec<String> = side.iter().map(name).collect();
        let two = [side.clone(), third].concat();
        let three = scratch.write("three", &mixed(&own, &two, &[(within, two.len())]));
        let more = ["-", "--run", "third", "--as", "again"];
        let (_, _, said) = answer("preload", &[&seed, &three], &more);
        assert_eq!(said[0]["reason"], "runs_overlap", "{said:?}");
        // **Two records say nothing of it**: the member in the `load` is the
        // guard there. This holds what is, not what is wished.
        let side = scratch.write("side", &side);
        let (stream, _) = ask("preload", &[&seed, &alone, &side], &["-"]);
        assert!(rebuilt_runs(&stream).contains(SIDE));
    }
}

/// **A run that says what it is passes**, between two turns and inside one, and
/// the rebuild is of the agent's own run. So does the agent's own next run that
/// began while such a side run was still open.
///
/// Perturbation: refuse each run that began while another was open, or each
/// that began beside a run which says what it is, and this fails.
#[test]
fn a_side_run_that_says_what_it_is_passes() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("said");
    let seed = scratch.write("seed", &seed);
    let alone = scratch.write("alone", &own);
    let (wanted, _) = ask("preload", &[&seed, &alone], &["-"]);
    for (name, at) in [
        (
            "between two turns",
            (place(&own, "turn.started", "t-4"), side.len()),
        ),
        (
            "inside one",
            (place(&own, "model.request", "t-4"), side.len()),
        ),
        (
            "inside one, and the record ends with it",
            (place(&own, "model.request", "t-4"), 2),
        ),
    ] {
        let both = scratch.write("both", &mixed(&own, &side, &[at]));
        let (stream, report) = ask("preload", &[&seed, &both], &["-"]);
        assert_eq!(stream, wanted, "{name}");
        assert_eq!(report[0]["runs_played_on"], json!([SIDE]), "{name}");
    }

    let end = own.len() as u64 - 1;
    let under = json!({"save_point": "bb", "run": OWN, "sequence": end, "turn": 4,
        "named_at_restore": false});
    let mut events = vec![("load", None, load(json!({"lineage": under})))];
    events.extend(turn("t-5", "weed"));
    events.push(("unload", None, json!({})));
    let next = lines("next", &events);
    let after = scratch.write("next", &next);
    let (wanted, _) = ask("preload", &[&seed, &alone, &after], &["-"]);
    assert!(rebuilt_runs(&wanted).contains("next"));
    let beside = scratch.write("beside", &mixed(&side, &next, &[(4, 3)]));
    let (stream, _) = ask("preload", &[&seed, &alone, &beside], &["-"]);
    assert_eq!(stream, wanted);
}

/// **A replay of a run that does not say what it is is refused too**, and the
/// three that speak of a replay say so by one word: `chat` in `no_replay`,
/// `replay-plan`, and `preload --diagnostic`, with a cut and without. The other
/// run is replayed as if it stood alone, and so are two runs of two sessions.
///
/// Perturbation: leave the check out of any of the three, hold it against the
/// other run as well, or hold runs of two sessions against each other, and this
/// fails.
#[test]
fn a_run_that_does_not_say_what_it_is_is_not_replayed() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("replay");
    let seed = scratch.write("seed", &seed);
    let within = place(&own, "model.request", "t-4");
    let marks = |both: &str| {
        let mark = |run: &str| {
            let more = ["--run", run, "--turn", "t-3", "--as", "replay", "--by", "x"];
            let (line, _) = ask("mark", &[&seed, both], &more);
            format!("{}\n", line[0])
        };
        scratch.write("marks", &[mark(OWN), mark(SIDE)])
    };
    // What each of the three says of the third turn of the two runs.
    let said = |both: &str| -> [[Value; 2]; 3] {
        let (_, chat, _) = answer("chat", &[&seed, both], &["--brief"]);
        let marks = marks(both);
        let plan = ["--as", "again", "--devices", "0"];
        let (_, plan, _) = answer("replay-plan", &[&marks, &seed, both], &plan);
        let of = |lines: &[Value], run: &str| {
            let is = |line: &&Value| line["run"] == run && line["turn"] == "t-3";
            lines.iter().find(is).unwrap().clone()
        };
        [
            [OWN, SIDE].map(|run| of(&chat, run)["no_replay"]["reason"].clone()),
            [OWN, SIDE].map(|run| of(&plan, run)["reason"].clone()),
            [OWN, SIDE].map(|run| {
                let through = format!("{run}:3");
                let more = ["-", "--through", &through, "--as", "again", "--diagnostic"];
                let (success, _, said) = answer("preload", &[&seed, both], &more);
                assert_eq!(success, said[0]["reason"].is_null(), "{said:?}");
                said[0]["reason"].clone()
            }),
        ]
    };
    let one_word = |word: &str| [(); 3].map(|()| [Value::Null, json!(word)]);

    let quiet = unsaid(&side, &["built_from"]);
    for at in [2, quiet.len()] {
        let both = scratch.write("both", &mixed(&own, &quiet, &[(within, at)]));
        assert_eq!(said(&both), one_word("runs_overlap"));
        for more in [
            &["-", "--as", "again", "--diagnostic"][..],
            &["-", "--run", SIDE, "--as", "again", "--diagnostic"],
        ] {
            let (success, _, said) = answer("preload", &[&seed, &both], more);
            assert!(!success, "{more:?}");
            assert_eq!(said[0]["reason"], "runs_overlap", "{more:?}");
        }
    }
    let both = scratch.write("both", &mixed(&own, &side, &[(within, 2)]));
    assert_eq!(said(&both), one_word("run_plays_on"));

    let elsewhere = |line: &String| line.replace(r#""session":"s""#, r#""session":"z""#);
    let quiet: Vec<String> = quiet.iter().map(elsewhere).collect();
    assert!(quiet.iter().all(|line| line.contains(r#""session":"z""#)));
    let both = scratch.write("both", &mixed(&own, &quiet, &[(within, 2)]));
    for reasons in said(&both) {
        assert!(!reasons.contains(&json!("runs_overlap")), "{reasons:?}");
    }
}

/// A run as a file of the store: each line in its place in the chain, and the
/// `end` behind them.
fn stored(lines: &[String]) -> Vec<String> {
    let run = r#""run":{"started":"2026-12-31T12:00:00Z","on_full":"hold","buffer":1024}"#;
    let events = lines
        .iter()
        .map(|line| format!(r#""event":{}"#, line.trim_end()));
    let end = r#""end":{"reason":"closed"}"#;
    let mut prev = "0".repeat(64);
    std::iter::once(run.to_owned())
        .chain(events)
        .chain([end.to_owned()])
        .enumerate()
        .map(|(at, body)| {
            let line = format!(r#"{{"n":{},"prev":"{prev}",{body}}}"#, at + 1);
            prev = format!("{:x}", Sha256::digest(&line));
            line + "\n"
        })
        .collect()
}

/// The answer with the words on what was passed over apart, as `kind path`.
fn ask_apart(
    verb: &str,
    records: &[&str],
    more: &[&str],
) -> ((bool, Vec<Value>, Vec<Value>), String) {
    let (success, mut stdout, mut stderr) = answer(verb, records, more);
    let mut names = String::new();
    for line in &mut stderr {
        for one in line["dropped"].take().as_array().into_iter().flatten() {
            let of = |name: &str| one[name].as_str().unwrap().to_owned();
            names += &format!("{} {}\n", of("kind"), of("path"));
        }
    }
    stderr.retain(|line| line["dropped"].is_null() && line.as_object().unwrap().len() > 1);
    // `runs` gives the digest of a run's own lines, and `mark` when it was made.
    for line in stdout.iter_mut().filter_map(Value::as_object_mut) {
        line.remove("digest");
        line.remove("at_wall_ms");
    }
    ((success, stdout, stderr), names)
}

/// The agent's own run with a fork between its second turn and its third: the
/// two lines of WeaverAgent's text of 2026-12-31, and, where the fork took the
/// model's context, a `flush`, as for any context that was emptied.
fn forked(own: &[String], emptied: bool) -> Vec<String> {
    let closing = place(own, "turn.closed", "t-2") + 1;
    let asking = place(own, "message.user", "t-3");
    let source = json!({"session": "s", "run": OWN, "through": 1});
    let mut events: Vec<Value> = own
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let event = |kind: &str, turn: Value, payload: Value| {
        json!({"session": "s", "run": OWN, "turn": turn, "sequence": "",
            "kind": kind, "wall_ms": 1_797_758_101_000_u64, "payload": payload})
    };
    if emptied {
        let recall = json!({"ask": {"verb": "recall"}, "returned": []});
        events.insert(asking, event("recall", json!("t-3"), recall));
    }
    let outcome = if emptied { "certified" } else { "context_kept" };
    let closed = json!({"run": SIDE, "outcome": {"kind": outcome}, "lost": 2});
    let mut fork = vec![
        event(
            "fork.opened",
            Value::Null,
            json!({"run": SIDE, "source": source}),
        ),
        event("fork.closed", Value::Null, closed),
    ];
    if emptied {
        let counts = json!({"keep": 0, "resident_before": 9, "resident_after": 3, "scale": null});
        fork.insert(1, event("flush", Value::Null, counts));
    }
    events.splice(closing..closing, fork);
    let numbered = |(at, mut event): (usize, Value)| {
        event["sequence"] = json!(at.to_string());
        format!("{event}\n")
    };
    events.into_iter().enumerate().map(numbered).collect()
}

/// **A fork's two lines change nothing of the run they stand in.** Each verb
/// says what it says without them. `chat` alone shows them, each on a line of
/// its own between the turns, with its members as the record spells them. A rebuild
/// alone carries them, as it carries every line. That the context was emptied is
/// the `flush`'s to say, and a replay carries that.
///
/// Perturbation: read `fork.closed` as a flush or as the end of the run, drop
/// `source`, `outcome` or `lost` from its step, leave the two out of the kinds
/// that are known, or leave out a flush that stands under no turn, and this fails.
#[test]
fn a_fork_leaves_the_run_it_stands_in_as_it_was() {
    let [seed, own, _] = made();
    let scratch = Scratch::new("forked");
    let seed = scratch.write("seed", &seed);
    for emptied in [true, false] {
        let with = forked(&own, emptied);
        let is_fork_line = |line: &str| line.contains(r#""kind":"fork."#);
        assert_eq!(with.iter().filter(|l| is_fork_line(l)).count(), 2);
        let without = with.iter().filter(|l| !is_fork_line(l));
        let without: Vec<String> = without.cloned().collect();
        // The one record or the other in the same file, whose name is answered.
        let own_file = scratch.write("own", &with);
        let marked = [
            "--run", OWN, "--turn", "t-4", "--as", "replay", "--by", "ann",
        ];
        let (mark, _) = ask("mark", &[&seed, &own_file], &marked);
        let marks = scratch.write("marks", &[format!("{}\n", mark[0])]);
        let run = ["--run", OWN];
        let turn = ["--run", OWN, "--turn", "t-3", "--unsure"];
        let replay = ["-", "--through", "own:4", "--as", "x", "--diagnostic"];
        let over = ["-", "--through", "own:3", "--over-save-point"];
        let plan = ["--as", "x", "--devices", "0"];
        let asks: [(&str, &[&str]); 12] = [
            ("chat", &[]),
            ("chat", &turn),
            ("runs", &[]),
            ("stages", &[]),
            ("transcript", &run),
            ("acts", &[]),
            ("mark", &marked),
            ("replay-plan", &plan),
            ("herobench", &run),
            ("preload", &replay),
            ("preload", &["-"]),
            ("preload", &over),
        ];
        for (verb, more) in asks {
            let read = |record: &[String]| {
                let record = scratch.write("own", record);
                let records = [&*marks, &*seed, &*record];
                let skipped = usize::from(verb != "replay-plan");
                ask_apart(verb, &records[skipped..], more)
            };
            let ((mut said, named), (due, unnamed)) = (read(&with), read(&without));
            assert_eq!(due.0, verb != "herobench", "{verb} {more:?}: {due:?}");
            assert!(!unnamed.contains("fork.") && !named.contains("fork."));
            if verb == "chat" {
                let is_fork = |line: &Value| {
                    let kind = line["step"]["kind"].as_str().unwrap_or_default();
                    kind.starts_with("fork.")
                };
                let shown: Vec<Value> = said.1.iter().filter(|l| is_fork(l)).cloned().collect();
                said.1.retain(|line| !is_fork(line));
                let at = with.iter().position(|line| is_fork_line(line)).unwrap();
                let outcome = if emptied { "certified" } else { "context_kept" };
                let line = |step: Value| {
                    json!({"line": "between", "run": OWN, "wall_ms": 1_797_758_101_000_u64,
                        "step": step})
                };
                let source = json!({"session": "s", "run": OWN, "through": 1});
                let due = [
                    line(
                        json!({"kind": "fork.opened", "sequence": at.to_string(), "run": SIDE,
                        "source": source}),
                    ),
                    line(json!({"kind": "fork.closed", "run": SIDE, "lost": 2,
                        "sequence": (at + 1 + usize::from(emptied)).to_string(),
                        "outcome": {"kind": outcome}})),
                ];
                // One turn alone is given with the `run` line and no other.
                let due = if more.is_empty() { &due[..] } else { &[] };
                assert_eq!(shown, due);
            }
            if verb == "preload" && !more.contains(&"--diagnostic") {
                let before = said.1.len();
                said.1.retain(|line| {
                    let kind = line["envelope"]["kind"].as_str().unwrap_or_default();
                    !kind.starts_with("fork.")
                });
                assert_eq!(said.1.len() + 2, before);
                assert_eq!(said.1, due.1, "{more:?}");
                continue;
            }
            assert_eq!(said, due, "{verb} {more:?}");
            if verb == "preload" {
                let flush = |line: &&Value| line["envelope"]["kind"] == "flush";
                let flushes: Vec<&Value> = said.1.iter().filter(flush).collect();
                assert_eq!(flushes.len(), usize::from(emptied));
                assert!(
                    flushes
                        .iter()
                        .all(|line| line["pairs"]["resident_after"] == 3)
                );
            }
        }
    }
}

/// **A side run is read as a play-on of today**: its `load` says `beside`, and
/// where its last lines were lost its file has an `end` and no `unload`. Then
/// it is not whole, and each turn that ended is read, marked and refused as one
/// of a run that was unloaded. A turn whose end was lost has not ended.
///
/// Perturbation: ask for the `unload` before a turn is marked or a rebuild goes
/// by the run, drop `beside` from its `run` line, take the run for one that a crash ended, or let a side run be
/// replayed, and this fails.
#[test]
fn a_side_run_with_no_unload_is_read_as_far_as_it_goes() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("side");
    let seed = scratch.write("seed", &stored(&seed));
    let own = scratch.write("own", &stored(&own));
    let beside = |lines: &[String]| -> Vec<String> {
        let mut lines = lines.to_vec();
        let mut load: Value = serde_json::from_str(&lines[0]).unwrap();
        load["payload"]["beside"] = json!(OWN);
        lines[0] = format!("{load}\n");
        stored(&lines)
    };
    let last = place(&side, "turn.closed", "t-4");
    let today = scratch.write("today", &stored(&side));
    let whole = scratch.write("whole", &beside(&side));
    let lost = scratch.write("lost", &beside(&side[..side.len() - 1]));
    let torn = scratch.write("torn", &beside(&side[..last]));

    let run = ["--run", SIDE];
    let marked = [
        "--run", SIDE, "--turn", "t-3", "--as", "replay", "--by", "ann",
    ];
    let through = ["-", "--through", "own-play-on:3", "--as", "x"];
    let replay = [&through[..], &["--diagnostic"]].concat();
    let over = ["-", "--through", "own-play-on:3", "--over-save-point"];
    let asks: [(&str, &[&str]); 9] = [
        ("chat", &[]),
        ("chat", &["--run", SIDE, "--turn", "t-4", "--unsure"]),
        ("branch", &run),
        ("transcript", &run),
        ("mark", &marked),
        ("preload", &["-"]),
        ("preload", &through),
        ("preload", &replay),
        ("preload", &over),
    ];
    for (verb, more) in asks {
        let read = |record: &str| ask_apart(verb, &[&seed, &own, record], more);
        let (due, unnamed) = read(&today);
        for record in [&whole, &lost] {
            let (mut said, named) = read(record);
            // `chat` says on the side run's line whose model it used.
            let mut told = 0;
            for line in said.1.iter_mut().filter(|line| line["line"] == "run") {
                if let Some(beside) = line.as_object_mut().unwrap().remove("beside") {
                    assert_eq!((&line["run"], beside), (&json!(SIDE), json!(OWN)));
                    told += 1;
                }
            }
            assert_eq!(
                told,
                usize::from(["chat", "branch"].contains(&verb)),
                "{verb}"
            );
            assert_eq!(said, due, "{verb} {more:?}");
            assert_eq!(named, unnamed, "{verb}");
        }
        let refused = more == replay.as_slice() || more == over.as_slice();
        assert_eq!(due.0, !refused, "{verb} {more:?}: {due:?}");
        if refused {
            assert_eq!(due.2[0]["reason"], "run_plays_on");
        }
    }

    let entry = |record: &str| ask("runs", &[record], &[]).0.pop().unwrap();
    assert_eq!(entry(&whole)["whole"], true);
    let said = entry(&lost);
    assert_eq!(
        (&said["unloaded"], &said["whole"]),
        (&json!(false), &json!(false))
    );
    assert_eq!(said["turns"], 2);
    let last = [
        "--run", SIDE, "--turn", "t-4", "--as", "replay", "--by", "ann",
    ];
    let ((marked, _, why), _) = ask_apart("mark", &[&seed, &own, &torn], &last);
    assert_eq!((marked, &why[0]["reason"]), (false, &json!("not_ended")));
}

/// **The page for a person says of a fork what the record says**: where it was
/// taken, what it is named and what was lost of its record, and on the side
/// talk's own heading that another waited for it.
///
/// Perturbation: say of a kept context that the talk ended, drop an outcome's
/// word that has no sentence of its own, or leave out the
/// lines that were lost or the run that waited, and this fails.
#[test]
fn the_text_page_tells_of_a_fork() {
    let [seed, own, side] = made();
    let scratch = Scratch::new("told");
    let seed = scratch.write("seed", &seed);
    let mut load: Value = serde_json::from_str(&side[0]).unwrap();
    load["payload"]["beside"] = json!(OWN);
    let side = scratch.write("side", &[&[format!("{load}\n")], &side[1..]].concat());
    for (word, ended) in [
        ("certified", "The side talk ended here."),
        ("stopped", "The side talk ended here."),
        ("context_kept", "The side talk could not be opened."),
        (
            "some_new_word",
            "The side talk ended here. The record says of its end: some_new_word.",
        ),
    ] {
        let emptied = word != "context_kept";
        let own: Vec<String> = forked(&own, emptied)
            .iter()
            .map(|line| {
                line.replace(
                    r#"{"kind":"certified"}"#,
                    &format!(r#"{{"kind":"{word}"}}"#),
                )
            })
            .collect();
        let own = scratch.write("own", &own);
        let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(["chat", &seed, &own, &side, "--text"])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let page = String::from_utf8(out.stdout).unwrap();
        let page = page.split_whitespace().collect::<Vec<_>>().join(" ");
        for said in [
            &format!("A side talk was opened here, from turn t-1. Its name in the record: {SIDE}."),
            &format!("{ended} Lines of its record that were lost: 2."),
            &format!("it was held while the conversation named {OWN} waited."),
        ] {
            assert_eq!(page.matches(said.as_str()).count(), 1, "{said}: {page}");
        }
    }
}
