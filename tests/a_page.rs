//! The whole way of `weaver-analysis-web-contract` section 2.8 through the
//! program alone, as a page would go it: which marks there are, the list of
//! turns, one turn, a mark, the marks, the plan and the replay's feed. **There
//! is no page here**, which is the proof that none is needed.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const RECORD: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/serving-source.ndjson"
);

/// One ask: its lines, its status and what it said on standard error.
fn ask(arguments: &[&str], input: &str) -> (Vec<Value>, Option<i32>, String) {
    let mut started = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A program that reads none of it may have ended already.
    let _ = started.stdin.take().unwrap().write_all(input.as_bytes());
    let out = started.wait_with_output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.is_empty() || text.ends_with('\n'), "a cut answer");
    (
        text.lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect(),
        out.status.code(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn of<'a>(lines: &'a [Value], line: &str) -> Vec<&'a Value> {
    lines.iter().filter(|held| held["line"] == line).collect()
}

/// **Read, mark, list and plan, by what the program itself says.** Every name
/// of a mark, of a text and of a turn below is taken from an answer, as a page
/// takes it.
///
/// Perturbation: leave a mark out of `mark-kinds`, name a text there that
/// `mark` refuses, or give a plan whose calls do not run, and this fails.
#[test]
fn the_whole_way_needs_no_page() {
    let (kinds, status, _) = ask(&["mark-kinds"], "");
    assert_eq!(status, Some(0));
    assert_eq!(kinds[0]["header"]["verb"], "mark-kinds");
    let named = |words: &str| {
        let kind = kinds.iter().find(|kind| kind["words"] == words).unwrap();
        assert_eq!(kind["line"], "mark_kind");
        kind["mark"].as_str().unwrap()
    };

    let (list, status, _) = ask(&["chat", RECORD, "--brief"], "");
    assert_eq!(status, Some(0));
    let turns = of(&list, "exchange");
    assert_eq!(turns.len(), 2);
    assert!(turns.iter().all(|turn| turn.get("steps").is_none()));
    let (run, turn) = (turns[1]["run"].as_str(), turns[1]["turn"].as_str());
    let (run, turn) = (run.unwrap(), turn.unwrap());

    let (one, status, _) = ask(&["chat", RECORD, "--run", run, "--turn", turn], "");
    assert_eq!(status, Some(0));
    let shown = of(&one, "exchange");
    assert_eq!(shown.len(), 1);
    assert!(!shown[0]["steps"].as_array().unwrap().is_empty());
    assert!(shown[0].get("no_mark").is_none() && shown[0].get("no_replay").is_none());

    // Every mark is made with every text it is said to take. The page keeps
    // the file, and adds each line as it was given.
    let words = "--not an option, and\nof two lines";
    let mut file = String::new();
    let mut make = |mark: &str, texts: &Value, more: &[&str]| {
        let mut all = vec!["mark", RECORD, "--run", run, "--turn", turn, "--as", mark];
        all.extend(["--by", "Robin", "--by-id", "pe-0123456789abcdef"]);
        all.extend(["--texts", "-"]);
        all.extend(more);
        let (made, status, why) = ask(&all, &texts.to_string());
        assert_eq!(status, Some(0), "{why}");
        file += &format!("{}\n", made[0]);
    };
    for kind in &kinds {
        let texts = kind["texts"].as_array().unwrap().iter();
        let texts: Value = texts
            .map(|text| (text["member"].as_str().unwrap().to_owned(), json!(words)))
            .collect::<serde_json::Map<_, _>>()
            .into();
        make(kind["mark"].as_str().unwrap(), &texts, &[]);
    }
    make(named("Should have looked"), &json!({}), &["--withdraw"]);

    let scratch = std::env::temp_dir().join(format!("weaver-a-page-{}", std::process::id()));
    std::fs::write(&scratch, &file).unwrap();
    let marks = scratch.to_str().unwrap();
    let (held, status, _) = ask(&["marks", marks, RECORD, "--run", run], "");
    // The list of marks needs no trace, and says that none was asked.
    let (alone, unasked, _) = ask(&["marks", marks], "");
    let (brief, _, _) = ask(&["marks", marks, RECORD, "--run", run, "--brief"], "");
    let session = "a-replay";
    let mut all = vec!["replay-plan", marks, RECORD, "--as", session];
    all.extend(["--devices", "0", "--run", run, "--turn", turn]);
    let (plan, planned, _) = ask(&all, "");
    std::fs::remove_file(&scratch).unwrap();

    assert_eq!((status, planned), (Some(0), Some(0)));
    let stands: Vec<(&str, &str)> = of(&held, "mark")
        .iter()
        .map(|line| {
            (
                line["mark"]["mark"].as_str().unwrap(),
                line["state"].as_str().unwrap(),
            )
        })
        .collect();
    // What `replaces` says is what the file's reading does.
    let expected: Vec<(&str, &str)> = kinds
        .iter()
        .enumerate()
        .map(|(at, kind)| {
            let mark = kind["mark"].as_str().unwrap();
            let gone = mark == named("Should have looked")
                || kinds[at + 1..]
                    .iter()
                    .any(|later| later["replaces"].as_array().unwrap().contains(&json!(mark)));
            (mark, if gone { "replaced" } else { "standing" })
        })
        .chain([(named("Should have looked"), "withdrawn")])
        .collect();
    assert_eq!(stands, expected);
    let wrong = of(&held, "mark")[1];
    let mut turn_alone = shown[0].clone();
    turn_alone.as_object_mut().unwrap().remove("line");
    assert!(
        wrong["exchange"] == turn_alone,
        "another turn, or another reading"
    );
    assert_eq!(unasked, Some(0));
    for (alone, held) in of(&alone, "mark").iter().zip(of(&held, "mark")) {
        assert_eq!(alone["mark"], held["mark"]);
        let state = held["state"].as_str().unwrap();
        assert_eq!(alone["state"], state.replace("standing", "unchecked"));
    }
    // A page reads a standing mark's texts here to send them again, so each is
    // given as it was typed, in the list without the turns too.
    for (at, kind) in kinds.iter().enumerate() {
        for text in kind["texts"].as_array().unwrap() {
            let member = text["member"].as_str().unwrap();
            assert_eq!(of(&held, "mark")[at]["mark"][member], words);
            assert_eq!(of(&brief, "mark")[at]["mark"][member], words);
        }
    }
    assert!(
        of(&brief, "mark")
            .iter()
            .all(|line| line.get("exchange").is_none())
    );

    // The plan's calls are lists to start the program with as they stand.
    let ready = of(&plan, "replay");
    assert_eq!((ready.len(), &ready[0]["state"]), (1, &json!("ready")));
    assert_eq!(ready[0]["session"], session);
    for call in ["derive", "preload"] {
        let call = ready[0][call].as_array().unwrap();
        let call: Vec<&str> = call.iter().map(|word| word.as_str().unwrap()).collect();
        let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(&call)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success() && !out.stdout.is_empty(), "{call:?}");
    }
}

/// **An ask that is refused gives nothing to draw**, and one line that says why.
///
/// Perturbation: write a line before the refusal, or refuse in another form,
/// and this fails.
#[test]
fn a_refused_ask_gives_one_sentence_and_no_line() {
    for arguments in [
        &["mark-kinds", "more"][..],
        &["chat", RECORD, "--run", "no-such-run"],
        &["marks", "/no/such/marks", RECORD],
        &["an-ask-of-a-later-version"],
    ] {
        let (lines, status, said) = ask(arguments, "");
        assert!(lines.is_empty() && status == Some(1), "{arguments:?}");
        let why: Value = serde_json::from_str(said.trim_end()).unwrap();
        assert!(why["analysis_refusal"].is_string(), "{said}");
    }
}

/// **A mark on a turn whose close was lost is refused for the part that is
/// missing**, as the turn itself says, and not as a turn that goes on.
///
/// Perturbation: say that every turn with no close has not ended, and this
/// fails.
#[test]
fn mark_and_chat_give_one_reason() {
    let record = std::fs::read_to_string(RECORD).unwrap();
    let close = record
        .lines()
        .position(|line| line.contains(r#""turn.closed""#))
        .unwrap();
    let but = |keep: &dyn Fn(usize) -> bool| -> String {
        let lines = record.lines().enumerate().filter(|(at, _)| keep(*at));
        lines.map(|(_, line)| format!("{line}\n")).collect()
    };
    for (copy, reason, why) in [
        (but(&|at| at != close), "not_whole", "is not whole"),
        (but(&|at| at < close), "not_ended", "has not ended"),
    ] {
        let (list, _, _) = ask(&["chat", "-", "--brief"], &copy);
        let turn = of(&list, "exchange")[0];
        assert_eq!(turn["no_mark"]["reason"], reason);
        let (run, name) = (turn["run"].as_str(), turn["turn"].as_str());
        let mut all = vec!["mark", "-", "--as", "correct", "--by", "Robin"];
        all.extend(["--run", run.unwrap(), "--turn", name.unwrap()]);
        let (lines, status, said) = ask(&all, &copy);
        assert!(lines.is_empty() && status == Some(1));
        assert!(said.contains(why), "{said}");
    }
}

/// **A refused ask says why by a fixed word beside its sentence**, one line
/// with the two members and nothing on standard output, for every ask of the
/// section. A page that knows no word still has the sentence.
///
/// Perturbation: give any ground below another word, or leave the word out,
/// and this fails.
#[test]
fn a_refused_ask_says_its_word() {
    let dir = std::env::temp_dir().join(format!("weaver-refused-asks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let record = std::fs::read_to_string(RECORD).unwrap();
    let (list, _, _) = ask(&["chat", RECORD, "--brief"], "");
    let turn = of(&list, "exchange")[0];
    let run = turn["run"].as_str().unwrap();
    let turn = turn["turn"].as_str().unwrap();
    let who = ["--run", run, "--turn", turn];
    let says = ["--as", "replay", "--by", "Robin"];
    let to = ["--as", "again", "--devices", "0"];

    let (made, _, _) = ask(&[&["mark", RECORD][..], &who, &says].concat(), "");
    let made = made[0].to_string();
    let marks = write("marks", &format!("{made}\n"));
    let later = made.replacen('{', r#"{"of_a_later_version":1,"#, 1);
    let later = write("later", &format!("{made}\n{later}\n"));
    let kind = write("kind", &made.replace(r#""replay""#, r#""a_later_mark""#));
    let cut = write("cut", &made[..made.len() / 2]);
    let cut_later = write("cut-later", r#"{"of_a_later_version":"#);
    let cut_kind = made.replace(r#""replay""#, r#""a_later_mark""#);
    let cut_kind = write("cut-kind", cut_kind.strip_suffix('}').unwrap());
    let gone = dir.join("gone");
    let gone = gone.to_str().unwrap();
    let junk = write("junk", "no record\n");
    let empty = write("empty", "");
    let replay = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/diagnostic-certified.ndjson"
    );
    let started = |line: &&str| line.contains(r#""turn.started""#);
    let first = record.lines().find(started).unwrap();
    let part = write("part", &record.replacen(&format!("{first}\n"), "", 1));
    let start = record
        .lines()
        .take_while(|line| !line.contains(r#""turn.closed""#));
    let open = write(
        "open",
        &start.map(|line| format!("{line}\n")).collect::<String>(),
    );

    let mut asks: Vec<(&str, Vec<&str>)> = vec![
        ("ask_not_known", vec![]),
        ("ask_not_known", vec!["an-ask-of-a-later-version"]),
        ("ask_not_known", vec!["mark-kinds", "--later"]),
        ("ask_not_known", vec!["chat", RECORD, "--later"]),
        ("ask_not_known", vec!["chat", RECORD, "--turn", turn]),
        ("ask_not_known", vec!["mark", RECORD]),
        ("ask_not_known", vec!["marks"]),
        ("ask_not_known", vec!["replay-plan", &marks, RECORD]),
        ("ask_not_known", vec!["replay-result", replay, RECORD]),
        ("marks_line_not_known", vec!["marks", &later]),
        ("marks_line_not_known", vec!["marks", &kind, RECORD]),
        ("other", vec!["marks", &cut]),
        ("other", vec!["marks", &cut_later]),
        ("other", vec!["marks", &cut_kind]),
        ("other", vec!["marks", gone]),
        ("run_not_held", vec!["chat", RECORD, "--run", "r-gone"]),
        (
            "run_not_held",
            vec!["marks", &marks, RECORD, "--run", "r-gone"],
        ),
        (
            "turn_not_held",
            vec!["chat", RECORD, "--run", run, "--turn", "t-99"],
        ),
        ("record_not_read", vec!["chat", gone]),
        ("record_not_read", vec!["chat", &empty]),
        ("record_not_read", vec!["marks", &marks, gone]),
        ("record_is_replay", vec!["chat", replay]),
        ("record_is_replay", vec!["marks", &marks, replay]),
    ];
    let plan = |marks, record, more: &[&'static str]| {
        [&["replay-plan", marks, record][..], &to, more].concat()
    };
    asks.extend([
        ("marks_line_not_known", plan(&later, RECORD, &[])),
        ("run_not_held", plan(&marks, RECORD, &["--run", "r-gone"])),
        ("record_not_read", plan(&marks, gone, &[])),
        ("record_not_read", plan(&marks, &empty, &[])),
        ("record_is_replay", plan(&marks, replay, &[])),
    ]);
    let mut devices = plan(&marks, RECORD, &[]);
    *devices.last_mut().unwrap() = "a-card";
    asks.push(("other", devices));
    let mark = |record, who: &[&'static str], more: &[&'static str]| {
        [&["mark", record][..], &says, who, more].concat()
    };
    let none = ["--run", "r-gone", "--turn", "t-1"];
    asks.extend([
        ("run_not_held", mark(RECORD, &none, &[])),
        ("record_not_read", mark(gone, &none, &[])),
        ("record_is_replay", mark(replay, &none, &[])),
        ("other", mark(RECORD, &none, &["--by-id", "Robin"])),
        ("ask_not_known", mark(RECORD, &none, &["--texts", "words"])),
        ("ask_not_known", mark("-", &none, &["--texts", "-"])),
        (
            "ask_not_known",
            mark(RECORD, &none, &["--note", "a", "--texts", "-"]),
        ),
    ]);
    asks.push((
        "turn_not_held",
        [&["mark", RECORD, "--run", run, "--turn", "t-99"][..], &says].concat(),
    ));
    asks.push(("not_whole", [&["mark", &part][..], &who, &says].concat()));
    asks.push(("not_ended", [&["mark", &open][..], &who, &says].concat()));
    let later_mark = ["--as", "a_later_mark", "--by", "Robin"];
    asks.push((
        "ask_not_known",
        [&["mark", RECORD][..], &who, &later_mark].concat(),
    ));
    let result = |replay, record, who: &[_]| [&["replay-result", replay, record][..], who].concat();
    asks.extend([
        ("record_not_read", result(gone, RECORD, &who)),
        ("record_not_read", result(&junk, gone, &who)),
        ("record_is_replay", result(replay, replay, &who)),
        ("run_not_held", result(replay, RECORD, &none)),
        ("not_whole", result(replay, &part, &who)),
        ("other", result(replay, RECORD, &who)),
    ]);
    for (word, arguments) in &asks {
        let (lines, status, said) = ask(arguments, "");
        assert!(lines.is_empty() && status == Some(1), "{arguments:?}");
        assert_eq!(said.lines().count(), 1, "{arguments:?}: {said}");
        let line: Value = serde_json::from_str(&said).unwrap();
        assert_eq!(line["reason"], *word, "{arguments:?}: {said}");
        assert!(!line["analysis_refusal"].as_str().unwrap().is_empty());
        assert_eq!(line.as_object().unwrap().len(), 2, "{said}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
