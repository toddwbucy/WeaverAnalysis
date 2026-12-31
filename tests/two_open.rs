//! conforms: analysis-a-side-run-ends-no-run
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
            json!({"rendered": asks, "template": "chatml", "sampling": {"temperature": 0.7,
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
    let said = read(&out.stderr);
    assert!(out.status.success(), "{verb} {more:?}: {said:?}");
    (read(&out.stdout), said)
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
    let place = |kind: &str, turn: &str| {
        let is = |line: &String| {
            let line: Value = serde_json::from_str(line).unwrap();
            line["kind"] == kind && line["turn"] == turn
        };
        own.iter().position(is).unwrap()
    };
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
