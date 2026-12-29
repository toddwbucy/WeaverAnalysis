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
    run_file_of("2026-12-20T12:13:36Z", record, end)
}

/// The same, with the time at which the file began.
fn run_file_of(started: &str, record: &str, end: bool) -> String {
    let sha = |text: &str| format!("{:x}", Sha256::digest(text.as_bytes()));
    let run = format!(r#"{{"started":"{started}","on_full":"mark_gap","buffer":33554432}}"#);
    let mut bodies = vec![("run", run.as_str())];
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

/// What a rebuild says of the turns that a crash lost, each as its run and
/// turn.
fn lost(files: &[&str], more: &[&str]) -> Vec<(String, String)> {
    let (_, said, well) = ask(&[&["preload"], files, &["-"], more].concat());
    assert!(well, "{said}");
    let report: Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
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

/// **A crashed run that no later `load` names is over where a later run of its
/// session loaded**, and nothing of it is applied. A turn that it finished was
/// lost in the crash, which the report says. One that a `load` names stays as
/// it was, and a run named in part has the rest of its turns said.
///
/// Perturbation: refuse the open file, apply it, or leave the lost turn unsaid,
/// and this fails.
#[test]
fn a_crash_that_no_load_names_is_passed_over_and_its_turns_are_said() {
    let scratch = Scratch::new();
    let every = every_kind();
    let at = |minute: u64| format!("2026-12-20T12:{minute}:36Z");
    let file = |name: &str, minute, record: String, end| {
        scratch.write(name, &run_file_of(&at(minute), &record, end))
    };
    let named = |run: &str, last| json!({"changes": changes(run, last, last)});
    let b = load("b", &every, &json!({})) + &turns("b", 2) + &half("b", 7);
    let b = file("b", 10, b, false);
    let c = |many: u64| {
        let record = load("c", &every, &named("b", 6)) + &turns("c", many);
        record + &half("c", many * 3 + 1)
    };
    let (none, one, two) = (
        file("c0", 11, c(0), false),
        file("c1", 11, c(1), false),
        file("c2", 11, c(2), false),
    );
    let d = |name, by: &Value| file(name, 12, load("d", &every, by) + &turns("d", 1), true);
    let over_b = d("d-b", &named("b", 6));
    let over_c = d("d-c", &named("c", 3));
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
    let e = load("e", &every, &json!({})) + &turns("e", 1);
    let e = file("e", 13, e, true);
    assert_eq!(
        rebuilt(&[&b, &one, &over_c, &e], &[]).unwrap(),
        through("e", 3)
    );
    assert_eq!(lost(&[&b, &one, &over_c, &e], &[]), []);
    // Nor is one of a run that ended well.
    let ended = file("ended", 11, c(1), true);
    assert_eq!(lost(&[&b, &ended, &over_b], &[]), []);
}

/// **Where the files do not prove the order, an open file is refused**: a run
/// still being written that is given before an older one, two that began in the
/// same second, a later `load` with no time of its own, and a run of another
/// session.
///
/// Perturbation: trust the order given, or leave out the session, and this
/// fails.
#[test]
fn an_open_file_with_no_later_run_proved_is_refused() {
    let scratch = Scratch::new();
    let every = every_kind();
    let b = load("b", &every, &json!({})) + &turns("b", 1);
    let d = load("d", &every, &json!({})) + &turns("d", 1);
    let open = |started| scratch.write("open", &run_file_of(started, &b, false));
    let other = d.replace(r#""session":"s""#, r#""session":"z""#);
    let (noon, later) = ("2026-12-20T12:00:00Z", "2026-12-20T12:00:01Z");
    let closed = |record: &str| run_file_of(noon, record, true);
    for (began, after, over) in [
        ("2026-12-20T11:59:59Z", closed(&d), true),
        ("2026-12-20T11:59:59.5Z", closed(&d), true),
        (noon, closed(&d), false),
        ("2026-12-20T12:00:00.5Z", closed(&d), false),
        (later, closed(&d), false),
        ("yesterday", closed(&d), false),
        ("2026-12-20T11:59:59+00:00", closed(&d), false),
        ("2026-12-20T11:59:59Z", d.clone(), false),
        ("2026-12-20T11:59:59Z", closed(&other), false),
    ] {
        let (open, after) = (open(began), scratch.write("after", &after));
        match rebuilt(&[&open, &after], &[]) {
            Ok(held) => assert!(over && held == through("d", 3), "{began}: {held:?}"),
            Err(why) => assert!(!over && why.contains("holds no `end`"), "{began}: {why}"),
        }
    }
}
