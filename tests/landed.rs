//! conforms: analysis-a-play-on-lands-over-its-save-point
//!
//! The changes a `load` landed after a crash, per `weaver-analysis-Spec`
//! section 4: a rebuild that follows them holds what the agent held. **Every
//! record here is made up**, since no agent has landed any yet.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let at = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("weaver-landed-{}-{at}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Standard output, standard error and whether it did well.
fn ask(arguments: &[&str]) -> (String, String, bool) {
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (text(out.stdout), text(out.stderr), out.status.success())
}

/// What crossed of the records given as files, each as its run and sequence,
/// or the refusal, which writes nothing.
fn rebuilt(files: &[&str], more: &[&str]) -> Result<Vec<(String, u64)>, String> {
    let (wire, said, well) = ask(&[&["preload"], files, &["-"], more].concat());
    if !well {
        assert_eq!(wire, "", "a refusal wrote to the channel");
        let word: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
        assert!(
            word["reason"].is_string(),
            "a refusal gives its word: {said}"
        );
        return Err(said);
    }
    let lines: Vec<&str> = wire.lines().collect();
    let crossed = lines[1..lines.len() - 1].iter().map(|line| {
        let envelope = &serde_json::from_str::<Value>(line).unwrap()["envelope"];
        let sequence = envelope["sequence"].as_str().unwrap().parse().unwrap();
        (envelope["run"].as_str().unwrap().to_owned(), sequence)
    });
    Ok(crossed.collect())
}

fn one(record: &str) -> Result<Vec<(String, u64)>, String> {
    let scratch = Scratch::new();
    rebuilt(&[&scratch.write("record", record)], &[])
}

fn line(run: &str, sequence: u64, kind: &str, turn: Option<&str>, payload: &Value) -> String {
    let mut line = json!({"session": "s", "run": run, "sequence": sequence.to_string(),
        "kind": kind, "payload": payload});
    if let Some(turn) = turn {
        line["turn"] = turn.into();
    }
    format!("{line}\n")
}

fn every_kind() -> Value {
    json!({"all_kinds": true, "keys": []})
}

/// A run's `load` under a rule, with what it names of what it began with.
fn load(run: &str, tee: &Value, named: &Value) -> String {
    let mut payload = named.clone();
    payload["tee"] = tee.clone();
    line(run, 0, "load", None, &payload)
}

/// Finished turns of three events each, from sequence 1.
fn turns(run: &str, many: u64) -> String {
    let turn = |at: u64| {
        let name = format!("t-{}", at + 1);
        let of = |place, kind| line(run, at * 3 + place, kind, Some(&name), &json!({}));
        [
            of(1, "turn.started"),
            of(2, "message.user"),
            of(3, "turn.closed"),
        ]
        .concat()
    };
    (0..many).map(turn).collect()
}

/// The turn a crash left without its end.
fn half(run: &str, sequence: u64) -> String {
    line(run, sequence, "turn.started", Some("t-9"), &json!({}))
        + &line(run, sequence + 1, "message.user", Some("t-9"), &json!({}))
}

fn saved(run: &str, sequence: u64) -> Value {
    json!({"save_point": "aa", "run": run, "sequence": sequence, "turn": 1,
        "named_at_restore": false})
}

fn changes(run: &str, count: u64, sequence: u64) -> Value {
    json!({"run": run, "count": count, "sequence": sequence})
}

fn through(run: &str, last: u64) -> Vec<(String, u64)> {
    (0..=last).map(|at| (run.to_owned(), at)).collect()
}

/// A run that ended well after one turn, and one that stood from it, finished
/// two turns and crashed in a third.
fn saved_then_crashed() -> String {
    let every = every_kind();
    [
        load("a", &every, &json!({})),
        turns("a", 1),
        line("a", 4, "unload", None, &json!({})),
        load("b", &every, &json!({"lineage": saved("a", 3)})),
        turns("b", 2),
        half("b", 7),
    ]
    .concat()
}

/// **The finished turns of a crashed run are in the state of the next**, and
/// its half turn is not. After two crashes in a row both runs' are, and an
/// agent that crashed before its first save point has no `lineage` to name.
///
/// Perturbation: follow the `lineage` alone, or take the crashed run whole,
/// and this fails.
#[test]
fn a_rebuild_follows_what_a_load_landed() {
    let every = every_kind();
    let c = [
        load(
            "c",
            &every,
            &json!({"lineage": saved("a", 3), "changes": changes("b", 6, 6)}),
        ),
        turns("c", 1),
        half("c", 4),
    ]
    .concat();
    let first = saved_then_crashed() + &c;
    let mut held = [through("a", 3), through("b", 6), through("c", 5)].concat();
    assert_eq!(one(&first).unwrap(), held);
    let d = |named: &Value| load("d", &every, named) + &turns("d", 1);
    let named = json!({"lineage": saved("a", 3), "changes": changes("c", 9, 3)});
    held.truncate(4 + 7 + 4);
    held.extend(through("d", 3));
    assert_eq!(one(&(first.clone() + &d(&named))).unwrap(), held);
    // One that says nothing of changes began with none, as every older one.
    let named = json!({"lineage": saved("a", 3)});
    let held = [through("a", 3), through("d", 3)].concat();
    assert_eq!(one(&(first + &d(&named))).unwrap(), held);

    let record = load("b", &every, &json!({})) + &turns("b", 1) + &half("b", 4);
    let record = record + &d(&json!({"changes": changes("b", 3, 3)}));
    let held = [through("b", 3), through("d", 3)].concat();
    assert_eq!(one(&record).unwrap(), held);
}

/// **A record that cannot give what was landed is refused**, before anything
/// is written: one that ends before the last change, one without the run, one
/// whose changes do not lead to the save point named, and a member that does
/// not read.
///
/// Perturbation: leave out any one of the checks and this fails.
#[test]
fn a_rebuild_that_would_lack_something_is_refused() {
    let every = every_kind();
    let after = |named: Value| saved_then_crashed() + &load("d", &every, &named) + &turns("d", 1);
    let over = |changes: Value| after(json!({"lineage": saved("a", 3), "changes": changes}));
    assert!(
        one(&over(changes("b", 8, 8))).is_ok(),
        "its very last event"
    );
    for (record, words) in [
        (over(changes("b", 9, 9)), "that run ends at 8"),
        (over(changes("e", 6, 6)), "does not hold"),
        (
            over(json!({"run": "b", "sequence": 6})),
            "load.changes is malformed",
        ),
        (
            over(json!({"run": "b", "count": 6})),
            "load.changes is malformed",
        ),
        (over(Value::Null), "load.changes is malformed"),
        (over(json!([])), "load.changes is malformed"),
        (
            after(json!({"lineage": saved("a", 4), "changes": changes("b", 6, 6)})),
            "do not lead back to it",
        ),
        (
            after(json!({"lineage": saved("elsewhere", 1), "changes": changes("b", 6, 6)})),
            "do not lead back to it",
        ),
        // A save point is held to the same end.
        (
            after(json!({"lineage": saved("b", 9)})),
            "that run ends at 8",
        ),
    ] {
        let why = one(&record).unwrap_err();
        assert!(why.contains(words), "{words}: {why}");
    }
}

/// **A close of a turn named with no paths is no other rule**, since an agent
/// that keeps its changes adds it to every rule. A run whose own rule carried
/// none had none in its state, so none of its closes cross. Every other
/// difference is refused still.
///
/// Perturbation: compare the rules whole, take any difference in the close, or
/// let an older run's closes cross, and this fails.
#[test]
fn a_rule_that_only_adds_the_close_is_the_same_rule() {
    let rule = |more: &[(&str, &[&str])]| {
        let mut keys = vec![json!({"kind": "message.user", "paths": ["content"]})];
        keys.extend(
            more.iter()
                .map(|(kind, paths)| json!({"kind": kind, "paths": paths})),
        );
        json!({"all_kinds": false, "keys": keys})
    };
    let record = |old: &Value, new: &Value| {
        [
            load("a", old, &json!({})),
            turns("a", 1),
            line("a", 4, "unload", None, &json!({})),
            load("b", new, &json!({"lineage": saved("a", 3)})),
            turns("b", 1),
        ]
        .concat()
    };
    let (old, new) = (rule(&[]), rule(&[("turn.closed", &[])]));
    let of = |run: &str, sequence| (run.to_owned(), sequence);
    let held = one(&record(&old, &new)).unwrap();
    assert_eq!(held, [of("a", 2), of("b", 2), of("b", 3)]);
    // The other way round, as after a step back to an older agent.
    let held = one(&record(&new, &old)).unwrap();
    assert_eq!(held, [of("a", 2), of("a", 3), of("b", 2)]);
    let scratch = Scratch::new();
    let file = scratch.write("record", &record(&old, &new));
    let (_, said, _) = ask(&["preload", &file, "-"]);
    let report: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
    assert_eq!(report["election"], new);
    for other in [
        rule(&[("turn.closed", &["close"])]),
        rule(&[("turn.closed", &[]), ("turn.started", &[])]),
        every_kind(),
    ] {
        for (left, right) in [(&old, &other), (&new, &other), (&other, &old)] {
            let why = one(&record(left, right)).unwrap_err();
            assert!(why.contains("a different effective election"), "{why}");
        }
    }
}

/// A run's file, each line chained to the one before it, with its `end` or
/// without.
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

/// **A crashed run's file is read without its `end` where a later `load` names
/// the run**, by its changes or by a save point, since the run is over then.
/// Every other open file is refused as before, a replay's input among them,
/// and so is one with a break.
///
/// Perturbation: take any open file, or none, or one that an earlier `load`
/// names, and this fails.
#[test]
fn a_crashed_run_s_file_needs_no_end_where_a_later_load_names_it() {
    let scratch = Scratch::new();
    let every = every_kind();
    let b = load("b", &every, &json!({})) + &turns("b", 2) + &half("b", 7);
    let d = |named: &Value| run_file(&(load("d", &every, named) + &turns("d", 1)), true);
    let open = scratch.write("open", &run_file(&b, false));
    let landed = scratch.write("landed", &d(&json!({"changes": changes("b", 6, 6)})));
    let restored = scratch.write("restored", &d(&json!({"lineage": saved("b", 3)})));
    let silent = scratch.write("silent", &d(&json!({})));
    let held = [through("b", 6), through("d", 3)].concat();
    assert_eq!(rebuilt(&[&open, &landed], &[]).unwrap(), held);
    let held = [through("b", 3), through("d", 3)].concat();
    assert_eq!(rebuilt(&[&open, &restored], &[]).unwrap(), held);

    let no_end = format!("the input {open} holds no `end`");
    let replay = ["--diagnostic", "--as", "other"];
    for (files, more) in [
        (vec![open.as_str(), silent.as_str()], &[][..]),
        (vec![&open], &[]),
        (vec![&landed, &open], &[]),
        (vec![&open, &landed], &replay),
    ] {
        let why = rebuilt(&files, more).unwrap_err();
        assert!(why.contains(&no_end), "{files:?}: {why}");
    }
    let text = run_file(&b, false);
    let broken: Vec<&str> = text
        .lines()
        .enumerate()
        .filter(|(at, _)| *at != 3)
        .map(|(_, l)| l)
        .collect();
    let broken = scratch.write("broken", &(broken.join("\n") + "\n"));
    let why = rebuilt(&[&broken, &landed], &[]).unwrap_err();
    assert!(why.contains("holds a break"), "{why}");
}

/// **What a run began with is said** by `runs`, by `chat` in both its forms,
/// and in a `transcript` of the crashed run that shows the next `load`.
///
/// Perturbation: drop the member from any of them, or give a `null` one, and
/// this fails.
#[test]
fn a_run_that_began_with_anothers_turns_says_so() {
    let scratch = Scratch::new();
    let landed = changes("b", 6, 6);
    let named = json!({"lineage": saved("a", 3), "changes": landed,
        "reset": {"prior_run": "b"}});
    let d = load("d", &every_kind(), &named) + &turns("d", 1);
    let e = load("e", &every_kind(), &json!({"changes": null})) + &turns("e", 1);
    let held = line("b", 9, "turn.path", Some("t-9"), &json!({"state": "held"}));
    let file = scratch.write("record", &(saved_then_crashed() + &held + &d + &e));
    let lines = |arguments: &[&str]| -> Vec<Value> {
        let (text, said, well) = ask(arguments);
        assert!(well, "{said}");
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    for verb in ["runs", "chat"] {
        for line in lines(&[verb, &file]) {
            if verb == "chat" && line["line"] != "run" {
                continue;
            }
            if line["run"] == "d" {
                assert_eq!(line["changes"], landed, "{verb}");
            } else {
                assert!(line.get("changes").is_none(), "{verb}: {line}");
            }
        }
    }
    let (page, _, _) = ask(&["chat", &file, "--text"]);
    let said = "It began this conversation with the finished turns of the one named b.";
    let page = page.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(page.matches(said).count(), 1, "{page}");
    let shown = lines(&["transcript", &file, "--run", "b"]);
    let load = shown.iter().find(|line| line["kind"] == "load");
    assert_eq!(
        load.expect("the next load is shown")["record"]["changes"],
        landed
    );
    // The member is known, so nothing says that it was dropped.
    let (_, said, _) = ask(&["runs", &file]);
    assert!(!said.contains("changes"), "{said}");
}

fn report(files: &[&str], more: &[&str]) -> Value {
    let (_, said, well) = ask(&[&["preload"], files, &["-"], more].concat());
    assert!(well, "{said}");
    serde_json::from_str(said.lines().next().unwrap()).unwrap()
}

/// The runs a rebuild does not know to be over, and whether it says of each
/// that finished turns of it were left out.
fn open(files: &[&str], more: &[&str]) -> Vec<(String, bool)> {
    let report = report(files, more);
    let runs = report.get("runs_open").map(|runs| runs.as_array().unwrap());
    let of = |line: &Value| {
        let out = line["note"]
            .as_str()
            .unwrap()
            .contains("leaves its finished turns out");
        (line["run"].as_str().unwrap().to_owned(), out)
    };
    runs.into_iter().flatten().map(of).collect()
}

/// What a rebuild says of the turns that a crash lost, each as its run and
/// turn.
fn lost(files: &[&str], more: &[&str]) -> Vec<(String, String)> {
    let report = report(files, more);
    let Some(turns) = report.get("turns_lost") else {
        return Vec::new();
    };
    let of = |line: &Value, name: &str| line[name].as_str().unwrap().to_owned();
    let turns = turns.as_array().unwrap().iter().map(|line| {
        let (run, turn) = (of(line, "run"), of(line, "turn"));
        assert!(of(line, "note").contains(&format!("run {run} finished turn {turn}")));
        (run, turn)
    });
    turns.collect()
}

/// **A crashed run that no later `load` took anything of is over where one says
/// so in its `reset`**, and nothing of it is applied. A turn that it finished
/// was lost in the crash, which the report says. One that a `load` names stays
/// as it was, and a run named in part has the rest of its turns said.
///
/// Perturbation: refuse the open file, apply it, leave the lost turn unsaid, ask
/// for a file with no `end`, or say a turn of a run that was unloaded, and this
/// fails.
#[test]
fn a_crash_that_left_nothing_is_passed_over_and_its_turns_are_said() {
    let scratch = Scratch::new();
    let every = every_kind();
    let file = |name: &str, record: String, end| scratch.write(name, &run_file(&record, end));
    let after = |prior: &str, run: &str, last| {
        json!({"changes": changes(run, last, last),
            "reset": {"prior_run": prior, "reason": "no-clean-unload"}})
    };
    let b = load("b", &every, &json!({})) + &turns("b", 2) + &half("b", 7);
    let b = file("b", b, false);
    let c = |many: u64| {
        let record = load("c", &every, &after("b", "b", 6)) + &turns("c", many);
        record + &half("c", many * 3 + 1)
    };
    let none = file("c0", c(0), false);
    let one = file("c1", c(1), false);
    let two = file("c2", c(2), false);
    let d = |name, by: &Value| file(name, load("d", &every, by) + &turns("d", 1), true);
    let over_b = d("d-b", &after("c", "b", 6));
    let over_c = d("d-c", &after("c", "c", 3));
    let turn = |run: &str, turn: &str| (run.to_owned(), turn.to_owned());

    let held = [through("b", 6), through("d", 3)].concat();
    assert_eq!(rebuilt(&[&b, &none, &over_b], &[]).unwrap(), held);
    assert_eq!(lost(&[&b, &none, &over_b], &[]), []);
    assert_eq!(rebuilt(&[&b, &one, &over_b], &[]).unwrap(), held);
    assert_eq!(lost(&[&b, &one, &over_b], &[]), [turn("c", "t-1")]);

    let held = [through("b", 6), through("c", 3), through("d", 3)].concat();
    for (file, turns) in [(&one, vec![]), (&two, vec![turn("c", "t-2")])] {
        assert_eq!(rebuilt(&[&b, file, &over_c], &[]).unwrap(), held);
        assert_eq!(lost(&[&b, file, &over_c], &[]), turns);
    }
    // A rebuild to an earlier turn, or to the lost one, passes nothing over.
    for cut in ["b:1", "c:1", "c:2"] {
        let cut = ["--through", cut, "--as", "other"];
        assert_eq!(lost(&[&b, &two, &over_b], &cut), [], "{cut:?}");
    }
    // A turn that a run began with is not lost, though the last run left it.
    let e = file("e", load("e", &every, &json!({})) + &turns("e", 1), true);
    assert_eq!(
        rebuilt(&[&b, &one, &over_c, &e], &[]).unwrap(),
        through("e", 3)
    );
    assert_eq!(lost(&[&b, &one, &over_c, &e], &[]), []);
    // The form of the input is not asked. A file may hold its `end` though the
    // agent crashed, and a bare record has none to lack, one of all runs or
    // one of each.
    let ended = file("ended", c(1), true);
    assert_eq!(lost(&[&b, &ended, &over_b], &[]), [turn("c", "t-1")]);
    let bare_b = load("b", &every, &json!({})) + &turns("b", 2) + &half("b", 7);
    let unload = |run, at| line(run, at, "unload", None, &json!({"forced": false}));
    let bare_d = load("d", &every, &after("c", "b", 6)) + &turns("d", 1) + &unload("d", 4);
    let all = scratch.write("all", &(bare_b.clone() + &c(2) + &bare_d));
    let said = [turn("c", "t-1"), turn("c", "t-2")];
    assert_eq!(lost(&[&all], &[]), said);
    let each = [("bb", bare_b), ("bc", c(2)), ("bd", bare_d)];
    let each = each.map(|(name, record)| scratch.write(name, &record));
    assert_eq!(lost(&each.each_ref().map(String::as_str), &[]), said);
    // One of a run that was unloaded is not lost in a crash.
    let whole = load("c", &every, &after("b", "b", 6)) + &turns("c", 1) + &unload("c", 4);
    for (name, end) in [("unloaded", true), ("unloaded-open", false)] {
        let whole = file(name, whole.clone(), end);
        assert_eq!(lost(&[&b, &whole, &over_b], &[]), []);
    }
}

/// **A run that plays on from another says nothing of what became of it**, and
/// is none of the agent's own. A crashed run it was cut from is not over by it,
/// nor are that run's later turns lost, and a rebuild goes on as if it were not
/// there, saying so. One cut at a turn of the played run is a rebuild of that.
///
/// Perturbation: take its `load` for the agent's in `is_over`, in `lost_turns`
/// or in the `reset`, end the rebuild with it, pass it over in silence, or say
/// nothing of one that is picked and still open, and this fails.
#[test]
fn a_run_that_plays_on_is_none_of_the_agents_own() {
    let scratch = Scratch::new();
    let every = every_kind();
    let write = |name: &str, record: &str| scratch.write(name, record);
    let mut from = saved("b", 3);
    from["built_from"] = json!({"parent": "s", "run": "b", "through": 1});
    let reset = json!({"prior_run": "b", "reason": "no-clean-unload"});
    let b = load("b", &every, &json!({})) + &turns("b", 2) + &half("b", 7);
    let p = |named: &Value| load("p", &every, named) + &turns("p", 1);
    let cut = p(&json!({"lineage": from}));
    let d = load(
        "d",
        &every,
        &json!({"changes": changes("b", 6, 6), "reset": reset}),
    );
    let d = d + &turns("d", 1);

    let ahead = [through("b", 6), through("d", 3)].concat();
    let (b_, p_, d_) = (write("b", &b), write("p", &cut), write("d", &d));
    for files in [[&b_, &p_, &d_], [&b_, &d_, &p_]] {
        let files = files.map(String::as_str);
        assert_eq!(rebuilt(&files, &[]).unwrap(), ahead, "{files:?}");
        assert_eq!(lost(&files, &[]), []);
        assert_eq!(report(&files, &[])["runs_played_on"], json!(["p"]));
    }
    // One cut past what the agent went on with keeps no turn from being lost.
    let mut later = saved("b", 6);
    later["built_from"] = json!({"parent": "s", "run": "b", "through": 2});
    let later = write("later", &p(&json!({"lineage": later})));
    let short = json!({"changes": changes("b", 3, 3), "reset": reset});
    let short = write("short", &(load("d", &every, &short) + &turns("d", 1)));
    let gone = [("b".to_owned(), "t-2".to_owned())];
    assert_eq!(lost(&[&b_, &later, &short], &[]), gone);
    // Nothing but the run played on names the crashed one, so it stays open.
    let named = json!({"lineage": from, "reset": reset});
    let named = write("named", &p(&named));
    for played in [&p_, &named] {
        let files = [b_.as_str(), played.as_str()];
        assert_eq!(rebuilt(&files, &[]).unwrap(), through("b", 8));
        assert_eq!(lost(&files, &[]), []);
        assert_eq!(report(&files, &[])["runs_open"][0]["run"], "b");
        let open = write("open", &run_file(&b, false));
        let refused = rebuilt(&[&open, played], &[]).unwrap_err();
        assert!(refused.contains("end"), "{refused}");
    }
    let of_p = ["--through", "p:1", "--as", "other"];
    let held = [through("b", 3), through("p", 3)].concat();
    assert_eq!(rebuilt(&[&b_, &p_], &of_p).unwrap(), held);
    assert!(report(&[&b_, &p_], &of_p).get("runs_played_on").is_none());
    // One that the cut picked may still be written, as any other run.
    let picked = ("p".to_owned(), false);
    assert!(open(&[&b_, &p_], &of_p).contains(&picked));
    let over = p(&json!({"lineage": from})) + &line("p", 4, "unload", None, &json!({}));
    let over = write("over", &over);
    assert!(!open(&[&b_, &over], &of_p).contains(&picked));
    let whole = ["--run", "p", "--as", "other"];
    assert_eq!(rebuilt(&[&b_, &p_], &whole).unwrap(), held);
    // Such a `load` names what it holds in `changes` too, as after a crash.
    let mut over = saved("a", 3);
    over["built_from"] = from["built_from"].clone();
    let named = json!({"lineage": over, "changes": changes("b", 3, 3)});
    let record = saved_then_crashed() + &p(&named);
    let held = [through("a", 3), through("b", 3), through("p", 3)].concat();
    let record = write("landed", &record);
    assert_eq!(rebuilt(&[&record], &whole).unwrap(), held);

    // `chat` names what a run was cut from, as its `load` spells it.
    let (said, _, _) = ask(&["chat", &b_, &p_, "--brief"]);
    let said = said.lines().map(|line| serde_json::from_str(line).unwrap());
    let runs: Vec<Value> = said.filter(|line: &Value| line["line"] == "run").collect();
    assert!(runs[0].get("built_from").is_none());
    assert_eq!(runs[1]["built_from"], from["built_from"]);
}

/// **The report says what the stream is**, its size and its digest, for whoever
/// carries it on.
///
/// Perturbation: leave the opener or the seal out of either, and this fails.
#[test]
fn a_preload_reports_the_size_and_digest_of_its_stream() {
    let scratch = Scratch::new();
    let record = scratch.write("record", &saved_then_crashed());
    let (stream, _, well) = ask(&["preload", &record, "-"]);
    assert!(well);
    let report = report(&[&record], &[]);
    assert_eq!(report["bytes"], stream.len());
    assert_eq!(report["sha256"], format!("{:x}", Sha256::digest(&stream)));
}

/// **A run that nothing proves over is said to be open, and no turn of it to be
/// lost**: a bare record may be of a run still being written, given before an
/// older one or as the last, or of a crash whose `reset` names another run. A
/// run that was unloaded, one that a later `load` names, one whose file holds
/// its `end`, and one the rebuild was cut in are not said.
///
/// Perturbation: name its turns as lost, keep silent of it, or say it of a run
/// that is over, and this fails.
#[test]
fn a_run_that_nothing_proves_over_is_said_to_be_open() {
    let scratch = Scratch::new();
    let every = every_kind();
    let unload = |run, at| line(run, at, "unload", None, &json!({"forced": false}));
    let live = load("n", &every, &json!({})) + &turns("n", 2) + &half("n", 7);
    let old = load("o", &every, &json!({})) + &turns("o", 1) + &unload("o", 4);
    let other = json!({"reset": {"prior_run": "failed", "reason": "no-clean-unload"}});
    let next = load("p", &every, &other) + &turns("p", 1) + &unload("p", 4);
    let write = |name: &str, record: &str| scratch.write(name, record);
    let (n, o, p) = (write("n", &live), write("o", &old), write("p", &next));
    let said = |run: &str, out: bool| (run.to_owned(), out);

    for files in [[&n, &o], [&n, &p]] {
        let files = files.map(String::as_str);
        assert_eq!(open(&files, &[]), [said("n", true)]);
        assert_eq!(lost(&files, &[]), []);
    }
    // The last run, with its open turn, and the same in a file with an `end`.
    assert_eq!(open(&[&o, &n], &[]), [said("n", false)]);
    assert_eq!(lost(&[&o, &n], &[]), []);
    let ended = write("ended", &run_file(&live, true));
    assert_eq!(open(&[&ended], &[]), []);
    let old = write("old", &run_file(&old, true));
    assert_eq!(open(&[&ended, &old], &[]), [said("n", true)]);
    // A cut in it asks nothing of its end, and one before it does not reach it.
    for cut in ["n:1", "n:2", "o:1"] {
        assert_eq!(open(&[&o, &n], &["--through", cut, "--as", "other"]), []);
    }
    // A run with no finished turn leaves nothing out.
    let none = write("none", &(load("n", &every, &json!({})) + &half("n", 1)));
    assert_eq!(open(&[&none, &o], &[]), []);
    assert_eq!(open(&[&o], &[]), []);
    // One that a later `load` names is over.
    let by = json!({"changes": changes("n", 6, 6)});
    let by = write("by", &(load("q", &every, &by) + &unload("q", 1)));
    assert_eq!(open(&[&n, &by], &[]), []);
    // Named in part, the rest of its turns are lost, and no `reset` is needed.
    let part = json!({"changes": changes("n", 3, 3)});
    let part = write("part", &(load("q", &every, &part) + &unload("q", 1)));
    assert_eq!(open(&[&n, &part], &[]), []);
    assert_eq!(lost(&[&n, &part], &[]), [("n".into(), "t-2".into())]);
}

/// **An open file that no later `load` says is over is refused**, whatever the
/// order and the times of the files: a run still being written that is given
/// before an older one, one whose next run is not among the inputs, and one
/// that a `load` before it names. The name is read as the string it holds.
///
/// Perturbation: take any later `load`, or one before the run, and this fails.
#[test]
fn an_open_file_that_no_later_load_says_is_over_is_refused() {
    let scratch = Scratch::new();
    let every = every_kind();
    let b = load("b", &every, &json!({})) + &turns("b", 1);
    let open = scratch.write("open", &run_file(&b, false));
    let next = |reset: &str| {
        let record = load("d", &every, &json!({"reset": "here"})) + &turns("d", 1);
        run_file(&record.replace(r#""here""#, reset), true)
    };
    for (reset, over) in [
        (r#"{"prior_run":"b"}"#, true),
        (r#"{"prior_run":"\u0062"}"#, true),
        (r#"{"prior_run":"b","reason":"forced-unload"}"#, true),
        (r#"{"prior_run":"c"}"#, false),
        (r#"{"prior_run":7}"#, false),
        (r#"{"reason":"no-clean-unload"}"#, false),
        ("null", false),
    ] {
        let after = scratch.write("after", &next(reset));
        match rebuilt(&[&open, &after], &[]) {
            Ok(held) => assert!(over && held == through("d", 3), "{reset}: {held:?}"),
            Err(why) => assert!(!over && why.contains("holds no `end`"), "{reset}: {why}"),
        }
        let why = rebuilt(&[&after, &open], &[]).unwrap_err();
        assert!(why.contains("holds no `end`"), "{reset}: {why}");
        let replay = ["--diagnostic", "--as", "other"];
        let why = rebuilt(&[&open, &after], &replay).unwrap_err();
        assert!(why.contains("holds no `end`"), "{reset}: {why}");
    }
}

/// **The files of failed loads belong to the inputs**, in both forms: after a
/// crash a `load` can fail before the next good one, and each names the run
/// before it in its `reset`. So the crashed run is proved over through every
/// failed one. Where one is left out, a file with no `end` is refused and the
/// refusal names the run that is missing, and a bare record says the run is
/// open. A run that a `load` before the open one names is not said, nor is one
/// where the replay asks for the `end`.
///
/// Perturbation: name no missing run, one that an input holds, one that the open
/// run or an older one names, or the last in place of the first, and this fails.
#[test]
fn the_files_of_failed_loads_lead_back_to_the_crashed_run() {
    let scratch = Scratch::new();
    let every = every_kind();
    let after = |run: &str, prior: &str| {
        let reset = json!({"reset": {"prior_run": prior, "reason": "no-clean-unload"}});
        load(run, &every, &reset)
    };
    // The open run's own `load` names one that is not held either.
    let crashed = after("b", "gone") + &turns("b", 2) + &half("b", 7);
    let good = after("d", "f2") + &turns("d", 1) + &line("d", 4, "unload", None, &json!({}));
    let both = |name: &str, record: &str, end| {
        let file = scratch.write(&format!("{name}-file"), &run_file(record, end));
        (file, scratch.write(name, record))
    };
    let (b, bare_b) = both("b", &crashed, false);
    let (f1, bare_f1) = both("f1", &after("f1", "b"), false);
    let (f2, bare_f2) = both("f2", &after("f2", "f1"), true);
    let (d, bare_d) = both("d", &good, true);
    let turn = |turn: &str| ("b".to_owned(), turn.to_owned());

    for files in [[&b, &f1, &f2, &d], [&bare_b, &bare_f1, &bare_f2, &bare_d]] {
        let files = files.map(String::as_str);
        assert_eq!(rebuilt(&files, &[]).unwrap(), through("d", 4));
        assert_eq!(lost(&files, &[]), [turn("t-1"), turn("t-2")]);
        assert_eq!(open(&files, &[]), []);
    }

    let says = |by: &str, prior: &str| {
        format!(r#"The `load` of run \"{by}\" names run \"{prior}\" in its `reset`"#)
    };
    let no_end = format!("the input {b} holds no `end`");
    for (files, by, prior) in [
        (vec![b.as_str(), &f2, &d], "f2", "f1"),
        (vec![&b, &d], "d", "f2"),
    ] {
        let why = rebuilt(&files, &[]).unwrap_err();
        assert!(why.contains(&no_end), "{why}");
        assert!(why.contains(&says(by, prior)), "{why}");
    }
    // Two are missing, and the one nearest to the open run is said.
    let e = scratch.write("e", &run_file(&after("e", "f3"), true));
    let why = rebuilt(&[&b, &d, &e], &[]).unwrap_err();
    assert!(why.contains(&says("d", "f2")), "{why}");
    assert!(!why.contains("f3"), "{why}");
    // A `load` between them that names a run among the inputs is passed over.
    let y = scratch.write("y", &run_file(&load("y", &every, &json!({})), true));
    let x = scratch.write("x", &run_file(&after("x", "y"), true));
    let why = rebuilt(&[&y, &b, &x, &d], &[]).unwrap_err();
    assert!(why.contains(&says("d", "f2")), "{why}");
    // None is said by a `load` that the open run does not stand before, nor in
    // a replay, which asks for the `end` whatever proves the run over.
    let replay = ["--diagnostic", "--as", "other"];
    for (files, more) in [
        (vec![b.as_str()], &[][..]),
        (vec![&d, &b], &[]),
        (vec![&b, &d], &replay),
    ] {
        let why = rebuilt(&files, more).unwrap_err();
        assert!(why.contains(&no_end), "{why}");
        assert!(!why.contains("in its `reset`"), "{why}");
    }
    // One with nothing but its `load` does not name its own forerun.
    let only = scratch.write("only", &run_file(&after("b", "gone"), false));
    let why = rebuilt(&[&only], &[]).unwrap_err();
    assert!(!why.contains("gone"), "{why}");

    for files in [
        vec![bare_b.as_str(), &bare_f2, &bare_d],
        vec![&bare_b, &bare_d],
    ] {
        assert_eq!(open(&files, &[]), [("b".to_owned(), true)]);
        assert_eq!(lost(&files, &[]), []);
    }
}

/// What crossed over the save point up to a turn, or the refusal's word.
fn over(record: &str, cut: &str) -> Result<Vec<(String, u64)>, String> {
    let scratch = Scratch::new();
    let file = scratch.write("record", record);
    rebuilt(&[&file], &["--through", cut, "--over-save-point"]).map_err(|said| {
        let said: Value = serde_json::from_str(&said).unwrap();
        said["reason"].as_str().unwrap().to_owned()
    })
}

/// What `changes` or a save point let through of a run, from one line on.
fn from(run: &str, first: u64, last: u64) -> Vec<(String, u64)> {
    (first..=last).map(|at| (run.to_owned(), at)).collect()
}

/// **A play-on's stream is what landed over the save point and nothing before
/// it**, under the agent's own session, and asks for no file from before it. A
/// crashed run's changes come first, from its save point on where it took one,
/// and after two crashes both runs' do.
///
/// Perturbation: land the save point's own lines, stop at the run's own lines,
/// or walk on past the save point, and this fails.
#[test]
fn a_play_on_lands_what_came_after_its_save_point() {
    let every = every_kind();
    let b = load("b", &every, &json!({"lineage": saved("a", 3)})) + &turns("b", 2);
    assert_eq!(over(&b, "b:1").unwrap(), through("b", 3));
    assert_eq!(over(&b, "b:2").unwrap(), through("b", 6));

    let crashed = b + &half("b", 7);
    let c = |lineage| {
        let named = json!({"lineage": lineage, "changes": changes("b", 6, 6)});
        load("c", &every, &named) + &turns("c", 2)
    };
    let two = crashed.clone() + &c(saved("a", 3));
    let both = |b, c| [b, c].concat();
    let whole = both(through("b", 6), through("c", 3));
    assert_eq!(over(&two, "c:1").unwrap(), whole);
    // The crashed run had taken a save point of its own.
    let own = crashed.clone() + &c(saved("b", 3));
    let after = both(from("b", 4, 6), through("c", 3));
    assert_eq!(over(&own, "c:1").unwrap(), after);

    let d = json!({"lineage": saved("a", 3), "changes": changes("c", 9, 3)});
    let three = two + &load("d", &every, &d) + &turns("d", 1);
    let all = [through("b", 6), through("c", 3), through("d", 3)].concat();
    assert_eq!(over(&three, "d:1").unwrap(), all);

    let scratch = Scratch::new();
    let file = scratch.write("record", &own);
    let (wire, said, _) = ask(&[
        "preload",
        &file,
        "-",
        "--through",
        "c:1",
        "--over-save-point",
    ]);
    let opener: Value = serde_json::from_str(wire.lines().next().unwrap()).unwrap();
    assert!(opener.to_string().contains(r#""session":"s""#), "{opener}");
    let report: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
    assert_eq!(report["mode"], "over_save_point");
    let under = json!({"save_point": "aa", "run": "b", "sequence": 3});
    assert_eq!(report["over"], under);
}

/// **A save point that a run on the way names must be on the way too**, as in
/// an ordinary rebuild, or that run held what the stream does not say. Where
/// the save point under the stream may lead on to it, the runs behind say so.
///
/// Perturbation: ask for none of them, refuse the one that stands behind, or
/// take one that is not reached far enough, and this fails.
#[test]
fn a_save_point_named_on_the_way_must_be_reached() {
    let every = every_kind();
    let z = load("z", &every, &json!({})) + &turns("z", 1);
    let a = load("a", &every, &json!({"lineage": saved("z", 3)})) + &turns("a", 2);
    let rest = |lineage: Value| {
        let named = json!({"lineage": lineage, "changes": changes("a", 6, 6)});
        let own = json!({"lineage": saved("a", 3), "changes": changes("b", 6, 6)});
        load("b", &every, &named)
            + &turns("b", 2)
            + &half("b", 7)
            + &load("c", &every, &own)
            + &turns("c", 1)
    };
    let landed = [from("a", 4, 6), through("b", 6), through("c", 3)].concat();
    for (lineage, held) in [
        (saved("a", 3), true),
        (saved("z", 3), true),
        (saved("z", 4), false),
        (saved("elsewhere", 1), false),
    ] {
        let rest = rest(lineage.clone());
        let whole = [&*z, &*a, &*rest].concat();
        assert_eq!(one(&whole).is_ok(), held, "the rebuild: {lineage}");
        let said = over(&whole, "c:1");
        let stands = if held {
            Ok(landed.clone())
        } else {
            Err("other".to_owned())
        };
        assert_eq!(said, stands, "{lineage}");
    }
    // The run under the save point names the one owed, so its file is not
    // needed. Where only that file could tell, it is asked for.
    let without = |lineage| over(&(a.clone() + &rest(lineage)), "c:1");
    assert_eq!(without(saved("z", 3)), Ok(landed));
    assert_eq!(without(saved("y", 1)), Err("run_not_held".to_owned()));
}

/// **No run on the way may be one that plays on**, nor one behind the save
/// point that the way is looked for in.
///
/// Perturbation: check the run asked for alone, or leave out either of the
/// other two, and this fails.
#[test]
fn a_play_on_goes_back_over_no_run_that_plays_on() {
    let every = every_kind();
    let cut = |mut lineage: Value| {
        lineage["built_from"] = json!({"parent": "s", "run": "z", "through": 1});
        lineage
    };
    let of = |run: &str, named: Value, count| load(run, &every, &named) + &turns(run, count);
    let c = |lineage| json!({"lineage": lineage, "changes": changes("b", 3, 3)});
    for (b, said) in [
        (
            saved("a", 3),
            Ok([through("b", 3), through("c", 3)].concat()),
        ),
        (cut(saved("a", 3)), Err("run_plays_on".to_owned())),
    ] {
        let record = of("b", json!({"lineage": b}), 1) + &of("c", c(saved("a", 3)), 1);
        assert_eq!(over(&record, "c:1"), said);
    }
    let y = of("y", json!({}), 1);
    for (z, held) in [(saved("y", 3), true), (cut(saved("y", 3)), false)] {
        let behind =
            of("z", json!({"lineage": z}), 1) + &of("a", json!({"lineage": saved("z", 3)}), 1);
        // The crashed run landed changes over a save point of the oldest.
        let b = json!({"lineage": saved("y", 3), "changes": changes("a", 3, 3)});
        let c = json!({"lineage": saved("a", 2), "changes": changes("b", 3, 3)});
        let record = y.clone() + &behind + &of("b", b, 1) + &of("c", c, 1);
        let said = over(&record, "c:1");
        match held {
            true => assert!(said.is_ok(), "{said:?}"),
            false => assert_eq!(said, Err("run_plays_on".to_owned())),
        }
    }
}

/// **A rebuild goes through a play-on only where nothing of it is left out in
/// silence**: its `load` names the changes it landed, or it was cut where its
/// save point stands and had none.
///
/// Perturbation: let every play-on through, refuse every one that names no
/// changes, or take a save point of another run or one before the cut for the
/// cut's own, and this fails.
#[test]
fn a_rebuild_through_a_play_on_leaves_nothing_out_in_silence() {
    let scratch = Scratch::new();
    let every = every_kind();
    let b = |lineage: &Value| load("b", &every, lineage) + &turns("b", 3);
    let z = load("z", &every, &json!({})) + &turns("z", 3) + &b(&json!({"lineage": saved("z", 9)}));
    let refused = Err("run_plays_on".to_owned());
    let of_b = |last| [through("z", 9), through("b", last)].concat();
    for (save, cut, landed, held) in [
        (saved("b", 6), 2, None, Ok(of_b(6))),
        (saved("b", 3), 2, Some(changes("b", 3, 6)), Ok(of_b(6))),
        (saved("b", 3), 2, None, refused.clone()),
        (saved("z", 9), 1, None, refused.clone()),
        (saved("z", 9), 9, None, refused),
    ] {
        let mut lineage = save.clone();
        lineage["built_from"] = json!({"parent": "s", "run": "b", "through": cut});
        let mut named = json!({"lineage": lineage});
        if let Some(landed) = &landed {
            named["changes"] = landed.clone();
        }
        let p = load("p", &every, &named) + &turns("p", 1);
        // A run that went on from it after a crash is held to the same.
        let q = json!({"lineage": save, "changes": changes("p", 3, 3)});
        let q = load("q", &every, &q) + &turns("q", 1);
        let file = scratch.write("record", &(z.clone() + &p + &q));
        for (at, after) in [("p:1", vec![]), ("q:1", through("q", 3))] {
            let said = rebuilt(&[&file], &["--through", at, "--as", "other"]);
            let said = said.map_err(|said| {
                let said: Value = serde_json::from_str(&said).unwrap();
                said["reason"].as_str().unwrap().to_owned()
            });
            let whole = |held: Vec<_>| [held, through("p", 3), after.clone()].concat();
            assert_eq!(
                said,
                held.clone().map(whole),
                "{at} over {save} cut at {cut}"
            );
        }
    }
}

/// **A stream that would come out short is refused by a word**, and so is one
/// that a page asks for wrongly.
///
/// Perturbation: leave any of the checks out and this fails.
#[test]
fn a_play_on_that_would_come_out_short_is_refused() {
    let every = every_kind();
    let on = |tee: &Value, named: Value| load("c", tee, &named) + &turns("c", 2);
    let saved_at = |at| json!({"lineage": saved("a", at)});
    let landed = |lineage, last| json!({"lineage": lineage, "changes": changes("b", last, last)});
    let crashed = |lineage| load("b", &every, &lineage) + &turns("b", 2) + &half("b", 7);
    let lost = |first: &str| {
        let account = json!({"lost": "tee", "first_missing": first});
        let fault = json!({"case": "state_lost", "account": account});
        on(&every, saved_at(3)) + &line("c", 7, "fault", None, &fault)
    };
    let carried = |rules: Value| json!({"all_kinds": true, "keys": [], "carried": rules});
    let b = crashed(saved_at(3));
    let took = |lineage, last| on(&every, landed(lineage, last));
    for (record, cut, reason) in [
        (on(&every, json!({})), "c:1", "no_save_point"),
        (on(&every, saved_at(3)), "z:1", "run_not_held"),
        (on(&every, saved_at(3)), "c:9", "turn_not_held"),
        (on(&every, saved_at(3)) + &half("c", 7), "c:9", "not_ended"),
        (lost("2"), "c:1", "state_lost"),
        (lost("5"), "c:2", "state_lost"),
        (on(&carried(json!(["t"])), saved_at(3)), "c:1", "other"),
        (on(&carried(json!("t")), saved_at(3)), "c:1", "other"),
        (took(saved("a", 3), 6), "c:1", "run_not_held"),
        (b.clone() + &took(saved("a", 3), 9), "c:1", "run_not_held"),
        (b.clone() + &took(saved("a", 2), 6), "c:1", "other"),
        (b.clone() + &took(saved("b", 6), 6), "c:1", "other"),
        (crashed(json!({})) + &took(saved("a", 3), 6), "c:1", "other"),
    ] {
        assert_eq!(over(&record, cut).unwrap_err(), reason, "{cut} of {record}");
    }
    assert!(
        over(&lost("5"), "c:1").is_ok(),
        "the loss came after the cut"
    );
    assert!(over(&on(&carried(json!([])), saved_at(3)), "c:1").is_ok());

    let scratch = Scratch::new();
    let file = scratch.write("record", &on(&every, saved_at(3)));
    for more in [
        &["--over-save-point"][..],
        &["--over-save-point", "--run", "c"],
        &["--over-save-point", "--through", "c:1", "--as", "s"],
        &["--over-save-point", "--through", "c:1", "--diagnostic"],
    ] {
        let said = rebuilt(&[&file], more).unwrap_err();
        assert!(said.contains(r#""reason":"ask_not_known""#), "{said}");
    }
}

/// **What is wrong with the ask or with a file has its word too**, per
/// `weaver-analysis-web-contract` section 2.7, since a page starts this verb.
///
/// Perturbation: give any of these the sentence alone, or the word of another,
/// and this fails.
#[test]
fn a_preload_that_never_reached_the_cut_says_its_word() {
    let scratch = Scratch::new();
    let record = load("c", &every_kind(), &json!({})) + &turns("c", 2);
    let whole = scratch.write("whole", &run_file(&record, true));
    let open = scratch.write("open", &run_file(&record, false));
    let lost = run_file(&record, true);
    let lost: String = lost
        .split_inclusive('\n')
        .enumerate()
        .filter(|(at, _)| *at != 3)
        .map(|(_, line)| line)
        .collect();
    let lost = scratch.write("lost", &lost);
    let nameless = scratch.write("nameless", &record.replace(r#""session":"#, r#""was":"#));
    let cut = ["--through", "c:1", "--over-save-point"];
    for (file, more, reason) in [
        // A file with no `end`, and not a turn with none, whose word is another.
        (&open, &cut[..], "record_open"),
        (&open, &["--diagnostic", "--as", "d"][..], "record_open"),
        (&lost, &cut[..], "other"),
        (&nameless, &[][..], "record_not_read"),
        (&whole, &["--through", "c"][..], "ask_not_known"),
        (&whole, &["--through", "c:x"][..], "ask_not_known"),
        (&whole, &["--through"][..], "ask_not_known"),
        (
            &whole,
            &["--through", "c:1", "--run", "c"][..],
            "ask_not_known",
        ),
        (&whole, &["--as"][..], "ask_not_known"),
        (&whole, &["--sideways"][..], "ask_not_known"),
    ] {
        let said = rebuilt(&[file], more).unwrap_err();
        let said: Value = serde_json::from_str(&said).unwrap();
        assert_eq!(said["reason"], reason, "{more:?}: {said}");
    }
    let (_, said, well) = ask(&["preload", &whole]);
    assert!(
        !well && said.contains(r#""reason":"ask_not_known""#),
        "{said}"
    );
}

/// **A run that plays on from another is not told as one after a crash**,
/// though its `load` names changes as that one's does.
///
/// Perturbation: read `changes` before `built_from` and this fails.
#[test]
fn the_page_tells_a_play_on_from_a_crash() {
    let scratch = Scratch::new();
    let from = json!({"parent": "s", "run": "one", "through": 2});
    let load = json!({"lineage": {"built_from": from},
        "changes": {"run": "one", "sequence": 13, "count": 13}});
    let event = json!({"session": "s", "run": "one-play-on", "turn": null, "sequence": "0",
        "kind": "load", "payload": load});
    let path = scratch.write("one", &format!("{event}\n"));
    let (page, _, _) = ask(&["chat", &path, "--text"]);
    let words: Vec<&str> = page.split_whitespace().collect();
    let page = words.join(" ");
    let said = "It was cut from another: it plays on from turn t-2 of the one named one. The \
                turns up to there stand in that one.";
    assert!(page.contains(said), "{page}");
    assert!(!page.contains("without saving"), "{page}");
}

/// **A run that plays on from another is not gone back into**: neither played
/// on from nor replayed, with one word for all, before a byte is written. A
/// page is told on the turn. The run it was cut from is as free as before.
///
/// Perturbation: take the check from any one of the asks and this fails.
#[test]
fn a_run_that_plays_on_is_not_gone_back_into() {
    let every = every_kind();
    let mut lineage = saved("a", 3);
    // Its first turn asks the model, without which nothing of it is replayed.
    let asks = turns("one", 3).replacen("message.user", "model.request", 1);
    let one = load("one", &every, &json!({"lineage": lineage})) + &asks;
    lineage["built_from"] = json!({"parent": "s", "run": "one", "through": 1});
    let played = json!({"lineage": lineage, "changes": changes("one", 3, 3)});
    let two = one.clone() + &load("two", &every, &played) + &turns("two", 2) + &half("two", 7);
    let scratch = Scratch::new();
    let file = scratch.write("record", &two);
    let replay = ["--diagnostic", "--as", "other"];
    for more in [
        &["--through", "two:1", "--over-save-point"][..],
        &["--through", "two:9", "--over-save-point"],
        &[&replay[..], &["--through", "two:1"]].concat(),
        &[&replay[..], &["--run", "two"]].concat(),
        &replay,
    ] {
        let mut asked = vec!["preload", &file, "-"];
        asked.extend(more);
        let (wire, said, well) = ask(&asked);
        assert!(!well && wire.is_empty(), "{more:?}: {wire}");
        let said: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
        assert_eq!(said["reason"], "run_plays_on", "{more:?}");
    }
    for more in [
        &["--through", "one:1", "--over-save-point"][..],
        &[&replay[..], &["--through", "one:1"]].concat(),
    ] {
        rebuilt(&[&file], more).unwrap();
    }

    let (lines, _, _) = ask(&["chat", &file]);
    let lines: Vec<Value> = lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let of = |run: &str| {
        let held = lines.iter().filter(|line| line["line"] == "exchange");
        let held = held.filter(|line| line["run"] == run);
        held.map(|line| line["no_replay"]["reason"].clone())
            .collect::<Vec<_>>()
    };
    assert!(of("one").iter().all(|reason| reason != "run_plays_on"));
    // A turn that takes no mark says that first.
    assert_eq!(of("two"), ["run_plays_on", "run_plays_on", "not_ended"]);
    // The save point is told before a cut is chosen, and of no other run.
    let runs = lines.iter().filter(|line| line["line"] == "run");
    assert!(runs.clone().count() == 2 && runs.clone().all(|line| line["save_point"] == "aa"));
    let bare = scratch.write("bare", &(load("z", &every, &json!({})) + &turns("z", 1)));
    let (lines, _, _) = ask(&["chat", &bare]);
    assert!(!lines.contains("save_point"), "{lines}");
}

/// **The report names what a play-on changes**: the turn after the cut and the
/// digest of the source's own message there, `null` where it holds no later
/// turn of a person's, and nothing where the message does not read.
///
/// Perturbation: take the shutdown's own turn for a person's, or one that is
/// not settled for the shutdown's, take the digest of the cut's own message, of the JSON and not
/// the text, or call a message that does not read none at all, and this fails.
#[test]
fn a_play_on_s_report_names_the_message_it_changes() {
    let every = every_kind();
    let named = json!({"lineage": saved("a", 3)});
    let say = |sequence, turn, request: Value| {
        line("c", sequence, "turn.started", Some(turn), &request)
            + &line("c", sequence + 1, "turn.closed", Some(turn), &json!({}))
    };
    let record = load("c", &every, &named)
        + &say(1, "t-1", json!({"request": "one"}))
        + &say(3, "t-2", json!({"request": "a \"b\"\n\u{e9}"}))
        + &say(5, "t-3", json!({"request": 7}));
    let scratch = Scratch::new();
    let file = scratch.write("record", &record);
    let change = |cut: &str| {
        let (_, said, well) = ask(&["preload", &file, "-", "--through", cut, "--over-save-point"]);
        assert!(well, "{said}");
        let report: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
        report["change"].clone()
    };
    let sha = "7ddedd5f1d8f635faec456d7998dffde775702ad8f744f9adbee848a54887d1d";
    assert_eq!(change("c:1"), json!({"at": 2, "from_sha256": sha}));
    assert_eq!(change("c:2"), json!({"at": 3}));
    assert_eq!(change("c:3"), json!({"at": 4, "from_sha256": null}));
    // The agent's own turn at a shutdown is no person's, and one that the
    // record does not settle is not taken for it.
    let words = json!({"role": "user", "content": []});
    let ends = |close: Value| {
        let text = load("c", &every, &named)
            + &say(1, "t-1", json!({"request": "one"}))
            + &line(
                "c",
                3,
                "turn.started",
                Some("t-2"),
                &json!({"request": "one"}),
            )
            + &line("c", 4, "message.user", Some("t-2"), &words)
            + &line(
                "c",
                5,
                "model.output",
                Some("t-2"),
                &json!({"emission": "x"}),
            )
            + &line("c", 6, "turn.closed", Some("t-2"), &close);
        let file = scratch.write("ends", &text);
        let (_, said, _) = ask(&[
            "preload",
            &file,
            "-",
            "--through",
            "c:1",
            "--over-save-point",
        ]);
        let report: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
        report["change"].clone()
    };
    let shutdown = ends(json!({"close": "clean", "reply": null}));
    assert_eq!(shutdown, json!({"at": 2, "from_sha256": null}));
    let unsettled = ends(json!({"close": "clean"}));
    assert_eq!(
        unsettled,
        json!({"at": 2, "from_sha256": "7692c3ad3540bb803c020b3aee66cd8887123234ea0c6e7143c0add73ff431ed"})
    );
    // Only such a stream has a change to name.
    let bare = scratch.write("bare", &(load("z", &every, &json!({})) + &turns("z", 1)));
    let (_, said, _) = ask(&["preload", &bare, "-", "--through", "z:1", "--as", "other"]);
    assert!(
        said.contains("preloaded") && !said.contains(r#""change""#),
        "{said}"
    );
}
