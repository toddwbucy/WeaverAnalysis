//! conforms: analysis-a-game-is-read-from-its-messages
//!
//! `herobench`, per `weaver-analysis-Spec` section 18. **The messages are the
//! driver's own**, written by its code for a task that is made up, and held
//! here by their digest: a driver that writes another word changes that file,
//! and this says so. The records around them are made here.

use std::process::{Command, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const MESSAGES: &str = include_str!("fixtures/herobench-messages.ndjson");
const SUM: &str = "576da337d6713e143f31a030150bb03894c678be372de4e7b880ee76a893ca9e";

fn said(name: &str) -> String {
    let mut lines = MESSAGES
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    let held = lines.find(|line| line["name"] == name).unwrap();
    held["text"].as_str().unwrap().to_owned()
}

/// A run of a session, as its bare record.
struct Made {
    run: &'static str,
    from: Option<Value>,
    lines: Vec<(Option<String>, &'static str, Value)>,
    turn: u64,
}

impl Made {
    fn new(run: &'static str) -> Self {
        Self {
            run,
            from: None,
            lines: Vec::new(),
            turn: 0,
        }
    }

    fn after(run: &'static str, from: &str, through: u64) -> Self {
        let mut made = Self::new(run);
        made.from = Some(json!({"parent": "s", "run": from, "through": through}));
        made.turn = through;
        made
    }

    /// A turn whose lines between its start and its close are these kinds.
    fn turn(mut self, text: &str, inside: &[&'static str], reply: Value) -> Self {
        self.turn += 1;
        let turn = Some(format!("t-{}", self.turn));
        let request = json!({ "request": text });
        self.lines.push((turn.clone(), "turn.started", request));
        for kind in inside {
            self.lines.push((turn.clone(), kind, json!({})));
        }
        let close = json!({"close": "clean", "reply": reply});
        self.lines.push((turn, "turn.closed", close));
        self
    }

    fn says(self, name: &str) -> Self {
        self.turn(&said(name), &["message.user"], json!({"decode": 1}))
    }

    fn line(mut self, kind: &'static str, payload: Value) -> Self {
        self.lines.push((None, kind, payload));
        self
    }

    fn record(&self) -> String {
        let load = match &self.from {
            Some(from) => json!({"lineage": {"save_point": "aa", "run": "zero", "sequence": 4,
                "turn": 1, "named_at_restore": false, "built_from": from}}),
            None => json!({}),
        };
        let load = (None, "load", load);
        let event = |(at, (turn, kind, payload)): (usize, &(Option<String>, &str, Value))| {
            let event = json!({"session": "s", "run": self.run, "turn": turn,
                "sequence": at.to_string(), "kind": kind, "payload": payload});
            format!("{event}\n")
        };
        [&load]
            .into_iter()
            .chain(&self.lines)
            .enumerate()
            .map(event)
            .collect()
    }
}

/// What the verb answered of the records, or the refusal's word.
fn ask(name: &str, records: &[&Made], run: &str) -> Result<Vec<Value>, String> {
    let dir = std::env::temp_dir().join(format!("weaver-game-{name}-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut asked = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
    asked.arg("herobench");
    for (at, made) in records.iter().enumerate() {
        let path = dir.join(at.to_string());
        std::fs::write(&path, made.record()).unwrap();
        asked.arg(path);
    }
    let out = asked
        .args(["--run", run])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let read = |bytes: &[u8]| -> Vec<Value> {
        let lines = std::str::from_utf8(bytes).unwrap().lines();
        lines
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    if out.status.success() {
        return Ok(read(&out.stdout));
    }
    assert!(out.stdout.is_empty(), "a refusal wrote an answer");
    Err(read(&out.stderr)[0]["reason"].as_str().unwrap().to_owned())
}

fn names(lines: &[Value]) -> Vec<&str> {
    lines.iter().map(|l| l["line"].as_str().unwrap()).collect()
}

/// **The driver's words are the ones this was taught.** The file is written by
/// the driver's code, which holds the same digest.
///
/// Perturbation: change a letter of the file, and this fails.
#[test]
fn the_messages_are_the_drivers() {
    assert_eq!(format!("{:x}", Sha256::digest(MESSAGES)), SUM);
}

/// Every message of the file reads, and each says what it said.
///
/// Perturbation: let a list take the piece after its last, drop a member of
/// the state, or give one outcome the word of another, and this fails.
#[test]
fn every_form_of_a_message_is_read() {
    let mut made = Made::new("r");
    let all: Vec<Value> = MESSAGES
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    for one in &all {
        made = made.says(one["name"].as_str().unwrap());
    }
    let read = ask("forms", &[&made], "r").unwrap();
    assert!(!names(&read).contains(&"other"));
    let of = |name: &str| {
        let at = all.iter().position(|one| one["name"] == name).unwrap() + 1;
        let turn = format!("t-{at}");
        let line = read
            .iter()
            .find(|line| line["turn"] == turn.as_str() && line["line"] != "game");
        line.unwrap().clone()
    };
    let games: Vec<&Value> = read.iter().filter(|line| line["line"] == "game").collect();
    assert_eq!(
        games.len(),
        2,
        "one for each task, and not for each message"
    );
    let craft = games[0];
    assert_eq!(craft["goal"], json!({"do": "craft", "what": "plum_spoon"}));
    let places = json!([
        [1, -1, "plum_rocks"],
        [2, 0, "weaponcrafting workshop"],
        [-3, 4, "Grand Exchange"]
    ]);
    assert_eq!(craft["places"], places);
    let needs = json!([["plum_ore", 3], ["odd_string", 1]]);
    let recipe = json!([{"what": "plum_spoon", "needs": needs, "workshop": "weaponcrafting",
        "level": 1}]);
    assert_eq!(craft["recipes"], recipe);
    let ore = json!([{"what": "plum_ore", "skill": "mining", "level": 1}]);
    assert_eq!(
        (&craft["gathered"], &craft["bought"]),
        (&ore, &json!(["odd_string"]))
    );
    let fight = games[1];
    assert_eq!(fight["goal"], json!({"do": "fight", "what": "paper_goose"}));
    let monsters = json!([
        {"what": "paper_goose", "health": 30, "attack": [["air", 5]],
            "resist": [["fire", -10], ["air", 20]], "gives": ["odd_string", "goose_ink"]},
        {"what": "tin_moth", "health": 30, "attack": [], "resist": [], "gives": []}
    ]);
    assert_eq!(fight["monsters"], monsters);
    let items = json!([{"what": "plum_spoon", "type": "weapon", "level": 2,
        "effects": [["attack_air", 4], ["haste", -1]]}]);
    assert_eq!(fight["items"], items);

    let bag = of("with a bag");
    assert_eq!(bag["bag"], json!([["plum_ore", 3], ["odd_string", 1]]));
    assert_eq!((&bag["at"], &bag["health"]), (&json!([1, -1]), &json!(120)));
    assert_eq!(bag["levels"], json!([["mining", 2], ["weaponcrafting", 1]]));
    for absent in ["worn", "empty", "attack", "bonus", "resist", "beside"] {
        assert!(bag.get(absent).is_none(), "{absent} was not told");
    }
    let begun = of("a fight");
    assert_eq!(begun["worn"], json!([["weapon", "wooden_leaf"]]));
    assert_eq!(begun["empty"].as_array().unwrap().len(), 13);
    let fights = [&begun["attack"], &begun["bonus"], &begun["resist"]];
    assert_eq!(
        fights,
        [&json!([["air", 3]]), &json!([["air", 5]]), &json!([])]
    );
    let all_worn = of("all worn");
    assert_eq!(all_worn["empty"], json!([]));
    assert_eq!(all_worn["resist"], json!([["earth", -2]]));

    let why = "Destination (3,0) is not adjacent. Move one tile.";
    let nothing = |why: &str| json!({"what": "nothing_done", "why": why});
    for (name, last) in [
        ("new", json!({"what": "new"})),
        ("taken", json!({"what": "taken", "action": "move 1 0"})),
        (
            "refused",
            json!({"what": "refused", "action": "move 3 0", "why": why}),
        ),
        (
            "a lost fight",
            json!({"what": "lost_fight", "action": "fight"}),
        ),
        ("no action", nothing("no_action")),
        ("the word alone", nothing("no_action_after_the_word")),
        (
            "three actions",
            json!({"what": "nothing_done", "why": "more_than_one_action", "actions": 3}),
        ),
        ("cut", nothing("cut_off")),
        ("stopped", nothing("stopped")),
        ("no reply", nothing("no_reply")),
        ("too many", nothing("too_many_at_once")),
    ] {
        assert_eq!(of(name)["last"], last, "{name}");
    }
    let end = of("reached");
    assert_eq!(
        (&end["line"], &end["reached"]),
        (&json!("end"), &json!(true))
    );
    assert_eq!(end["last"]["action"], "craft plum_spoon 1");
    assert_eq!(of("not reached")["reached"], false);
}

/// **A tile is new until an answered turn was told of it.** The first message
/// here has no reply, so what it named is new again in the second. A turn whose
/// close says nothing of a reply has no `answered`.
///
/// Perturbation: count a tile where the turn has no answer, or never count
/// one, and this fails.
#[test]
fn a_tile_counts_where_its_turn_was_answered() {
    let shown = &["message.user"];
    let made = Made::new("r")
        .turn(&said("new"), shown, Value::Null)
        .says("no reply")
        .says("taken")
        .says("on a resource")
        .turn(&said("at a workshop"), shown, json!({}));
    let read = ask("tiles", &[&made], "r").unwrap();
    let states: Vec<&Value> = read.iter().filter(|line| line["line"] == "state").collect();
    let named = json!([
        [1, -1, "plum_rocks", "named"],
        [2, 0, "weaponcrafting workshop", "named"],
        [-3, 4, "Grand Exchange", "named"],
        [0, 0, null, "stood"]
    ]);
    assert_eq!(
        (&states[0]["answered"], &states[0]["seen"]),
        (&json!(false), &named)
    );
    assert_eq!(
        (&states[1]["answered"], &states[1]["seen"]),
        (&json!(true), &named)
    );
    assert_eq!(states[2]["seen"], json!([[1, 0, null, "stood"]]));
    assert_eq!(states[3]["seen"], json!([]), "it was named before");
    assert!(states[4].get("answered").is_none());
    assert!(read.iter().all(|line| line.get("waits").is_none()));
}

/// **The newest move waits** where its reply is there and no message says what
/// came of it, and nothing waits once the closing message stands.
///
/// Perturbation: say it of each state, or of one with an end after it, and
/// this fails.
#[test]
fn the_newest_move_waits() {
    let made = Made::new("r").says("new").says("taken");
    let waits = |read: &[Value]| -> Vec<bool> {
        let states = read.iter().filter(|line| line["line"] == "state");
        states.map(|line| line["waits"] == true).collect()
    };
    let read = ask("waits", &[&made], "r").unwrap();
    assert_eq!(waits(&read), [false, true]);
    let made = made.turn("hello", &["message.user"], json!({"decode": 1}));
    assert_eq!(
        waits(&ask("waits-on", &[&made], "r").unwrap()),
        [false, true]
    );
    let made = made.says("reached");
    let read = ask("waits-not", &[&made], "r").unwrap();
    assert_eq!(waits(&read), [false, false]);
    assert_eq!(names(&read), ["game", "state", "state", "other", "end"]);
}

/// **A flush stands before the message it did not take away**, and after the
/// one it did. What came before the game stands behind the `game` line, which
/// is first.
///
/// Perturbation: put each flush after its turn's message, or the `game` line in
/// its place, and this fails.
#[test]
fn a_flush_stands_in_its_place() {
    let answer = || json!({"decode": 1});
    let made = Made::new("r")
        .turn("hello", &["message.user"], answer())
        .says("new")
        .turn(&said("taken"), &["flush", "message.user"], answer())
        .turn(&said("refused"), &["message.user", "flush"], answer())
        .line("flush", json!({}))
        .says("on a resource")
        .turn("not the game's", &["flush"], answer());
    let read = ask("flush", &[&made], "r").unwrap();
    let at: Vec<String> = read
        .iter()
        .map(|line| {
            let turn = line["turn"].as_str().unwrap_or("-");
            format!("{} {turn}", line["line"].as_str().unwrap())
        })
        .collect();
    let order = [
        "game t-2",
        "other t-1",
        "state t-2",
        "flush t-3",
        "state t-3",
        "state t-4",
        "flush t-4",
        "flush -",
        "state t-5",
        "other t-6",
        "flush t-6",
    ];
    assert_eq!(at, order);
}

/// **One line of no form, and the message is not the game's.** No part of it is
/// given.
///
/// Perturbation: pass over a line that does not read, take the lines in any
/// order, or leave a fixed line unread, and this fails.
#[test]
fn a_message_is_read_whole_or_not() {
    let text = said("with a bag");
    let mut swapped: Vec<&str> = text.split('\n').collect();
    swapped.swap(1, 2);
    let mut made = Made::new("r").says("new");
    let bent = [
        text.replace("Health 120", "Health many"),
        text.replace("Health 120", "Health 99999999999999999999"),
        text.replace("Your task", "A line.\nYour task"),
        text.replace("\nReply in", "\nA line.\nReply in"),
        text.replace(" workshop, level 1", " workshop"),
        text.replace("unequip SLOT", "unequip a SLOT"),
        text.replace("\ndone (only", "\nsleep\ndone (only"),
        text.replace("gather 3", "dance 3"),
        text.replace("It worked.", "It worked"),
        format!("{text}\n"),
        swapped.join("\n"),
        said("reached").replace("The task", "\nThe task"),
        String::new(),
    ];
    for one in &bent {
        assert_ne!(*one, text);
        made = made.turn(one, &["message.user"], json!({"decode": 1}));
    }
    // The example's words are free.
    let other = text.replace("unequip helmet", "buy odd_string 2");
    assert_ne!(other, text);
    made = made.turn(&other, &["message.user"], json!({"decode": 1}));
    let read = ask("whole", &[&made], "r").unwrap();
    let mut wanted = vec!["game", "state"];
    wanted.extend(vec!["other"; bent.len()]);
    wanted.push("state");
    assert_eq!(names(&read), wanted);
    assert!(
        read[2..2 + bent.len()]
            .iter()
            .all(|line| line.get("bag").is_none())
    );
}

/// **A run that plays on is read behind the turns it was cut after**, and what
/// a person put into its first message stands beside the state, also where it
/// has the words of a fact.
///
/// Perturbation: read the first run past its cut, take the changed message by
/// its forms alone, count the old example as added, pass over a second copy of
/// a line on how to reply, or let a closing message in the place of a state end
/// the game, and this fails.
#[test]
fn a_game_that_was_played_on_is_read_from_both() {
    let one = Made::new("one")
        .says("new")
        .says("taken")
        .line("flush", json!({}))
        .says("on a resource")
        .says("reached");
    let text = said("on a resource");
    let lie = "odd_ink is bought at the Grand Exchange.";
    let first = "plum_ore is gathered";
    let changed = format!("Think first.\n{text}").replace(first, &format!("{lie}\n{first}"));
    let on = |text: &str| {
        Made::after("two", "one", 2)
            .turn(text, &["message.user"], json!({"decode": 1}))
            .says("with a bag")
    };
    let read = ask("on", &[&on(&changed), &one], "two").unwrap();
    assert_eq!(read[0]["header"]["runs"], json!(["one", "two"]));
    let place = |line: &Value| {
        let of = |name: &str| line[name].as_str().unwrap_or("-").to_owned();
        [of("line"), of("run"), of("turn")].join(" ")
    };
    let places: Vec<String> = read.iter().map(place).collect();
    let wanted = [
        "game one t-1",
        "state one t-1",
        "state one t-2",
        "state two t-3",
        "state two t-4",
    ];
    assert_eq!(places, wanted);
    assert_eq!(read[3]["beside"], json!(["Think first.", lie]));
    assert_eq!(read[3]["at"], json!([1, -1]));

    // One that nobody changed has nothing beside it. A line on how to reply that
    // is there twice is a person's once, and stands where they put it.
    let same = ask("on-same", &[&one, &on(&text)], "two").unwrap();
    assert!(same[3].get("beside").is_none());
    let (craft, helmet) = ("craft CODE N", "Action: unequip helmet");
    let twice = on(&format!("{craft}\nThink first.\n{text}\n{helmet}"));
    let read = ask("on-twice", &[&one, &twice], "two").unwrap();
    assert_eq!(read[3]["beside"], json!([craft, "Think first.", helmet]));

    // A closing message in the place of a state is a person's, and the game goes
    // on. In the place of a closing message it is read as one.
    let ended = on(&said("reached"));
    let read = ask("on-ended", &[&one, &ended], "two").unwrap();
    assert_eq!(names(&read), ["game", "state", "state", "other", "state"]);
    let closed = Made::after("two", "one", 3).says("not reached");
    let read = ask("on-closed", &[&one, &closed], "two").unwrap();
    let wanted = ["game", "state", "state", "flush", "state", "end"];
    assert_eq!(names(&read), wanted);

    // One that changes a fact is none of the game's, and spoils nothing.
    let bent = on(&text.replace("Health 120", "Health 500"));
    let read = ask("on-bent", &[&one, &bent], "two").unwrap();
    assert_eq!(names(&read), ["game", "state", "state", "other", "state"]);

    let refused = |name, records: &[&Made], run| ask(name, records, run).unwrap_err();
    let made = on(&changed);
    assert_eq!(refused("alone", &[&made], "two"), "run_not_held");
    let third = Made::after("three", "two", 3).says("with a bag");
    let twice = refused("twice", &[&one, &made, &third], "three");
    assert_eq!(twice, "run_plays_on");
}

/// What it refuses, each by its word.
///
/// Perturbation: answer a run with no game in it with no lines, and this fails.
#[test]
fn a_run_with_no_game_is_refused() {
    let talk = Made::new("r").turn("hello", &["message.user"], json!({"decode": 1}));
    assert_eq!(ask("none", &[&talk], "r").unwrap_err(), "no_game");
    assert_eq!(ask("gone", &[&talk], "x").unwrap_err(), "run_not_held");
    for more in [&["a"][..], &["a", "--run", "r", "--brief"], &["--run", "r"]] {
        let mut asked = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
        let out = asked.arg("herobench").args(more).output().unwrap();
        assert!(!out.status.success());
        let why: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(why["reason"], "ask_not_known");
    }
}
