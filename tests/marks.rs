//! `mark` and `marks`, per `weaver-analysis-Spec` section 14: what a person
//! says of a turn, tied to it by its digest.

use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/chat-remember.ndjson"
);
const FIRST: &str = "2026-12-20T09:15:00.000Z-a1-0000000000000001";
const SECOND: &str = "2026-12-28T16:40:00.000Z-a1-0000000000000002";

fn sha(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-marks-{}-{}",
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

/// A mark made by the verb itself, as the caller would add it to a file.
fn mark(record: &str, run: &str, turn: &str, says: &str, by: &str, more: &[&str]) -> String {
    let mut all = vec![
        "mark", record, "--run", run, "--turn", turn, "--as", says, "--by", by,
    ];
    all.extend(more);
    let out = verb(&all);
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn refusal(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "nothing is written before a refusal");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The lines of `marks` and its status.
fn judged(arguments: &[&str]) -> (Vec<Value>, Option<i32>) {
    let mut all = vec!["marks"];
    all.extend(arguments);
    let out = verb(&all);
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    (lines, out.status.code())
}

fn states(lines: &[Value]) -> Vec<&str> {
    let marks = lines.iter().filter(|line| line["line"] == "mark");
    marks.map(|line| line["state"].as_str().unwrap()).collect()
}

/// **A mark names its turn, its turn's digest, what it says, who and when**,
/// and the note where one was given. The name is the one given.
///
/// Perturbation: take the digest of the run, or leave the note or the name
/// out, and this fails.
#[test]
fn a_mark_holds_what_ties_it_to_its_turn() {
    let made = mark(
        FIXTURE,
        SECOND,
        "t-1",
        "correct",
        " Robin ",
        &["--note", "it looked\nand found"],
    );
    assert_eq!(made.lines().count(), 1);
    let made: Value = serde_json::from_str(&made).unwrap();
    let chat = verb(&["chat", FIXTURE]);
    let turn = String::from_utf8_lossy(&chat.stdout)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|line| line["run"] == SECOND && line["turn"] == "t-1")
        .unwrap();
    let bare = mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &["--note", ""]);
    assert!(!bare.contains("note"), "{bare}");
    let at = made["at_wall_ms"].as_u64().unwrap();
    assert!(at > 1_700_000_000_000);
    assert_eq!(
        made,
        json!({
            "session": "garden", "run": SECOND, "turn": "t-1", "turn_sha256": turn["turn_sha256"],
            "mark": "correct", "note": "it looked\nand found", "by": "Robin", "at_wall_ms": at,
        })
    );
}

/// **A mark that stands comes beside its turn**, as `chat` wrote it, and the
/// total counts each state and names the file it read.
///
/// Perturbation: give the turn of another run, or none, and this fails.
#[test]
fn a_mark_that_stands_comes_with_its_turn() {
    let scratch = Scratch::new();
    let text = mark(FIXTURE, FIRST, "t-2", "correct", "Robin", &[])
        + "\n"
        + &mark(FIXTURE, SECOND, "t-2", "should_have_looked", "Robin", &[]);
    let file = scratch.write("marks", &text);
    let (lines, status) = judged(&[&file, FIXTURE]);
    assert_eq!(status, Some(0));
    assert_eq!(states(&lines), ["standing", "standing"]);
    assert_eq!(lines[0]["header"]["verb"], "marks");
    assert_eq!((&lines[0]["at"], &lines[1]["at"]), (&json!(1), &json!(3)));
    assert_eq!(
        lines[0]["mark"],
        serde_json::from_str::<Value>(text.lines().next().unwrap()).unwrap()
    );
    let chat = verb(&["chat", FIXTURE]);
    for line in &lines[..2] {
        let turn = String::from_utf8_lossy(&chat.stdout)
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .find(|held| held["run"] == line["mark"]["run"] && held["turn"] == "t-2")
            .unwrap();
        let mut turn = turn.as_object().unwrap().clone();
        turn.remove("line");
        assert_eq!(line["exchange"], Value::Object(turn));
    }
    let total = &lines[2];
    assert_eq!(total["line"], "total");
    assert_eq!(total["marks"], 2);
    assert_eq!(total["standing"], 2);
    let read = json!({"sha256": sha(&text), "bytes": text.len()});
    assert_eq!(total["file"], read);
}

/// **A mark whose record changed is refused and says both digests**, as is one
/// of a run or a turn the records do not hold, or of another session, and the
/// status is 1. The marks beside it stand.
///
/// Perturbation: take a mark by its run and turn alone, pass over one that
/// does not hold, or end with 0, and this fails.
#[test]
fn a_mark_whose_record_changed_is_refused() {
    let scratch = Scratch::new();
    let good = mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &[]);
    let of = |member: &str, value: &str| {
        let mut made: Value = serde_json::from_str(&good).unwrap();
        made[member] = value.into();
        format!("{made}\n")
    };
    let file = scratch.write("marks", &good);
    let changed = std::fs::read_to_string(FIXTURE).unwrap();
    let changed = changed.replacen("You told me so on 20 December.", "You told me so.", 1);
    let record = scratch.write("changed.ndjson", &changed);
    let (lines, status) = judged(&[&file, &record]);
    assert_eq!(status, Some(1));
    assert_eq!(states(&lines), ["refused"]);
    assert!(lines[0].get("exchange").is_none());
    let why = lines[0]["why"].as_str().unwrap();
    let held = mark(&record, SECOND, "t-1", "correct", "Robin", &[]);
    for made in [&good, &held] {
        let made: Value = serde_json::from_str(made).unwrap();
        assert!(why.contains(made["turn_sha256"].as_str().unwrap()), "{why}");
    }
    let file = scratch.write(
        "odd",
        &[
            of("run", "gone"),
            of("turn", "t-9"),
            of("session", "shed").replace("Robin", "Alex"),
            good.clone(),
        ]
        .concat(),
    );
    let (lines, status) = judged(&[&file, FIXTURE]);
    assert_eq!(status, Some(1));
    assert_eq!(
        states(&lines),
        ["refused", "refused", "refused", "standing"]
    );
    for (line, why) in lines.iter().zip([
        "hold no run gone",
        "holds no turn t-9",
        "names session shed, and",
    ]) {
        assert!(line["why"].as_str().unwrap().contains(why), "{line}");
    }
    assert_eq!(lines[4]["refused"], 3);
}

/// **One person's later answer to a question takes the earlier's place, and
/// no other's**: `correct` and `incorrect` answer one question, the other two
/// marks one each. A withdrawal is the later answer and is not a mark. One
/// that was replaced is not held to the record.
///
/// Perturbation: let `should_have_looked` replace `correct`, one person's mark
/// another's, or a withdrawal stand, and this fails.
#[test]
fn a_later_mark_takes_the_place_of_the_same_question_s() {
    let scratch = Scratch::new();
    let of = |says: &str, by: &str, more: &[&str]| mark(FIXTURE, SECOND, "t-1", says, by, more);
    let stale = {
        let mut made: Value = serde_json::from_str(&of("correct", "Robin", &[])).unwrap();
        made["turn_sha256"] = "00".into();
        format!("{made}\n")
    };
    let text = [
        stale,
        of("should_have_looked", "Robin", &[]),
        of("correct", "Alex", &[]),
        of("replay", "Alex", &[]),
        of("incorrect", "Robin", &[]),
        of("replay", "Alex", &["--withdraw"]),
        mark(FIXTURE, SECOND, "t-3", "correct", "Robin", &[]),
        of("replay", "Robin", &[]),
        of("replay", "Robin", &["--withdraw"]),
        of("replay", "Robin", &[]).replace("Robin", " Robin "),
    ]
    .concat();
    let (lines, status) = judged(&[&scratch.write("marks", &text), FIXTURE]);
    assert_eq!(status, Some(0));
    assert_eq!(
        states(&lines),
        [
            "replaced",
            "standing",
            "standing",
            "replaced",
            "standing",
            "withdrawn",
            "standing",
            "replaced",
            "withdrawn",
            "standing",
        ]
    );
    let total = lines.last().unwrap();
    assert_eq!(
        [
            &total["standing"],
            &total["replaced"],
            &total["withdrawn"],
            &total["refused"]
        ],
        [&json!(5), &json!(3), &json!(2), &json!(0)]
    );
}

/// **A line that does not hold changes nothing before it**: it takes no mark
/// back and takes no mark's place. A withdrawal takes back the mark it names,
/// one refused since its record changed among them, and one of a mark not in
/// force is refused.
///
/// Perturbation: count a refused line as the later answer, take any mark of
/// the question back, or take back what was never made, and this fails.
#[test]
fn a_line_that_does_not_hold_changes_nothing() {
    let scratch = Scratch::new();
    let of = |says: &str, more: &[&str]| mark(FIXTURE, SECOND, "t-1", says, "Robin", more);
    let stale = |line: String| {
        let mut made: Value = serde_json::from_str(&line).unwrap();
        made["turn_sha256"] = "00".into();
        format!("{made}\n")
    };
    let back = &["--withdraw"][..];
    for (file, states_of, status) in [
        (
            vec![of("correct", &[]), stale(of("correct", back))],
            vec!["standing", "refused"],
            1,
        ),
        (
            vec![of("correct", &[]), stale(of("incorrect", &[]))],
            vec!["standing", "refused"],
            1,
        ),
        (
            vec![of("correct", &[]), of("incorrect", back)],
            vec!["standing", "refused"],
            1,
        ),
        (vec![of("replay", back)], vec!["refused"], 1),
        (
            vec![of("replay", &[]), of("replay", back), of("replay", back)],
            vec!["replaced", "withdrawn", "refused"],
            1,
        ),
        (
            vec![stale(of("correct", &[])), of("correct", back)],
            vec!["replaced", "withdrawn"],
            0,
        ),
        (
            vec![stale(of("correct", &[])), of("incorrect", &[])],
            vec!["replaced", "standing"],
            0,
        ),
        (
            vec![of("correct", back), of("correct", back)],
            vec!["refused", "refused"],
            1,
        ),
        (
            vec![
                stale(of("correct", &[])),
                stale(of("incorrect", &[])),
                of("correct", back),
            ],
            vec!["replaced", "refused", "withdrawn"],
            1,
        ),
        (
            vec![
                of("correct", &[]),
                of("incorrect", &[]).replace("Robin", " Robin "),
            ],
            vec!["replaced", "standing"],
            0,
        ),
    ] {
        let (lines, ended) = judged(&[&scratch.write("marks", &file.concat()), FIXTURE]);
        assert_eq!(states(&lines), states_of, "{file:?}");
        assert_eq!(ended, Some(status), "{file:?}");
        for line in lines.iter().filter(|line| line["state"] == "replaced") {
            assert!(line.get("why").is_none() && line.get("exchange").is_none());
        }
    }
}

/// **What names a turn after its close is not shown with its mark**, since
/// its digest does not hold it, and the answer is not read from it.
///
/// Perturbation: give the turn as `chat` does, or read the answer past the
/// close, and this fails.
#[test]
fn a_marked_turn_is_the_turn_its_digest_holds() {
    let scratch = Scratch::new();
    let event = |at: usize, kind: &str, payload: Value| {
        json!({"session": "s", "run": "r", "turn": "t-1", "sequence": at.to_string(),
            "kind": kind, "payload": payload})
        .to_string()
    };
    let assistant = json!({"role": "assistant", "content": [{"type": "text", "text": "added"}]});
    let plain = [
        event(0, "turn.started", json!({"request": "q"})),
        event(1, "model.output", json!({"emission": "own"})),
        event(
            2,
            "loop.ask",
            json!({"ask": "decode", "value": {"text": "own"}}),
        ),
        event(
            3,
            "turn.closed",
            json!({"close": "clean", "reply": {"decode": 1}}),
        ),
    ]
    .join("\n");
    let before = scratch.write("before", &plain);
    let after = scratch.write(
        "after",
        &format!("{plain}\n{}", event(4, "message.assistant", assistant)),
    );
    let file = scratch.write("marks", &mark(&before, "r", "t-1", "correct", "Robin", &[]));
    let (alone, _) = judged(&[&file, &before]);
    let (added, status) = judged(&[&file, &after]);
    assert_eq!(status, Some(0));
    assert_eq!(alone[0]["exchange"], added[0]["exchange"]);
    assert_eq!(added[0]["exchange"]["answer"]["text"], "own");
}

/// **What a search's rows are said to have reached is judged at the close
/// too**: a request that names the turn later shows a row to nobody in it.
///
/// Perturbation: keep what `chat` proved with the later request, and this
/// fails.
#[test]
fn a_marked_turn_s_rows_are_judged_without_what_came_later() {
    let scratch = Scratch::new();
    let event = |at: usize, kind: &str, payload: Value| {
        let line = json!({"session": "s", "run": "r", "turn": "t-1", "sequence": at.to_string(),
            "kind": kind, "payload": payload});
        format!("{line}\n")
    };
    let row = "The spare key is under the third pot from the left.";
    let found = json!({"columns": ["run", "hits", "text"], "rows": [["r-0", 1, row]]});
    let plain = [
        event(0, "turn.started", json!({"request": "q"})),
        event(
            1,
            "loop.ask",
            json!({"ask": "query", "arguments": {}, "value": found}),
        ),
        event(2, "turn.closed", json!({"close": "clean", "reply": null})),
    ]
    .concat();
    let later = event(3, "model.request", json!({"rendered": row}));
    let before = scratch.write("before", &plain);
    let after = scratch.write("after", &format!("{plain}{later}"));
    let file = scratch.write("marks", &mark(&before, "r", "t-1", "correct", "Robin", &[]));
    let (alone, _) = judged(&[&file, &before]);
    let (added, status) = judged(&[&file, &after]);
    assert_eq!(status, Some(0));
    let exchange = &added[0]["exchange"];
    assert_eq!(&alone[0]["exchange"], exchange);
    assert_eq!(exchange["steps"][0]["rows_shown"][0]["found"], "no_request");
    assert_eq!(exchange["model_asked"], false);
}

/// **A turn that has not ended or is not whole takes no mark**, nor does a
/// run or a turn the records do not hold, and `mark` writes no line for it.
///
/// Perturbation: mark a turn with no digest and this fails.
#[test]
fn a_turn_that_is_not_whole_takes_no_mark() {
    let scratch = Scratch::new();
    let whole = std::fs::read_to_string(FIXTURE).unwrap();
    let second: Vec<&str> = whole.lines().filter(|l| l.contains(SECOND)).collect();
    let open: Vec<&str> = second.iter().take(8).copied().collect();
    let open = scratch.write("open", &open.join("\n"));
    let holed: Vec<&str> = second
        .iter()
        .filter(|l| !l.contains("model.output"))
        .copied()
        .collect();
    let holed = scratch.write("holed", &holed.join("\n"));
    for (record, run, turn, why) in [
        (open.as_str(), SECOND, "t-1", "has not ended"),
        (&holed, SECOND, "t-1", "is not whole"),
        (FIXTURE, "gone", "t-1", "hold no run gone"),
        (FIXTURE, FIRST, "t-3", "holds no turn t-3"),
    ] {
        let out = verb(&[
            "mark", record, "--run", run, "--turn", turn, "--as", "correct", "--by", "Robin",
        ]);
        let said = refusal(&out);
        assert!(said.contains(why), "{said}");
    }
}

/// **`mark` refuses what it does not know**: a mark that is none, a name that
/// is empty, a word given twice or left out. **No name is taken from the
/// machine**: one left out is refused.
///
/// Perturbation: take the account's name where none is given and this fails.
#[test]
fn a_mark_that_does_not_say_enough_is_refused() {
    let good = [
        "mark", FIXTURE, "--run", SECOND, "--turn", "t-1", "--as", "correct", "--by", "Robin",
    ];
    assert!(verb(&good).status.success());
    for left in [1, 2, 4, 6, 8] {
        let mut less = good.to_vec();
        less.drain(left..if left == 1 { 2 } else { left + 2 });
        assert!(refusal(&verb(&less)).contains("mark takes"), "{less:?}");
    }
    let with = |at: usize, value| {
        let mut other = good;
        other[at] = value;
        refusal(&verb(&other))
    };
    assert!(with(7, "right").contains("right is no mark"));
    assert!(with(9, " ").contains("--by is empty"));
    for more in [
        &["--by", "Alex"][..],
        &["--note"],
        &["--note", "--withdraw"],
        &["--withdraw", "--withdraw"],
        &["--odd"],
    ] {
        let all: Vec<&str> = good.iter().chain(more).copied().collect();
        assert!(refusal(&verb(&all)).contains("mark takes"), "{more:?}");
    }
}

/// **A line that is no mark refuses the file and is named by its number**, and
/// so do a file that is not there and one that names nobody. A file with no
/// mark is a file with none.
///
/// Perturbation: pass over a line that does not read and this fails.
#[test]
fn a_line_that_is_no_mark_refuses_the_file() {
    let scratch = Scratch::new();
    let good = mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &[]);
    for (odd, why) in [
        ("{}", "line 3 of the marks is no mark"),
        (
            &*good.replace("correct", "right"),
            "line 3 of the marks is no mark",
        ),
        (
            &*good.replace("Robin", " "),
            "line 3 of the marks names nobody",
        ),
        (
            &*good.replace(r#""by""#, r#""withdraw":true,"by""#),
            "unknown field `withdraw`",
        ),
        (
            &*format!(r#"["garden","{SECOND}","t-1","00","correct",false,null,"Robin",1]"#),
            "line 3 of the marks is no mark",
        ),
    ] {
        let file = scratch.write("marks", &format!("{good}\n{odd}"));
        let said = refusal(&verb(&["marks", &file, FIXTURE]));
        assert!(said.contains(why), "{said}");
    }
    let gone = scratch.0.join("gone");
    let gone = gone.to_str().unwrap();
    assert!(refusal(&verb(&["marks", gone, FIXTURE])).contains("do not read"));
    for usage in [
        &["marks"][..],
        &["marks", FIXTURE],
        &["marks", "-", FIXTURE],
    ] {
        assert!(refusal(&verb(usage)).contains("marks takes"), "{usage:?}");
    }
    let (lines, status) = judged(&[&scratch.write("none", "\n"), FIXTURE]);
    assert_eq!((lines.len(), status), (1, Some(0)));
    assert_eq!(lines[0]["marks"], 0);
}
