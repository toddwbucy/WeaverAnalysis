//! `mark` and `marks`, per `weaver-analysis-Spec` section 14: what a person
//! says of a turn, tied to it by its digest.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use weaver_analysis::marks::{Says, kinds};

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

/// **A name is what follows `--by`, whatever it is**: a person chooses their
/// own, and one that reads as an option is a name there and no option. The same
/// stands for `--by-id`, whose form is then judged.
///
/// Perturbation: refuse a name that begins with two hyphens, or take it for
/// the option it reads as, and this fails.
#[test]
fn a_name_never_reads_as_an_option() {
    let scratch = Scratch::new();
    for name in ["--withdraw", "--by", "--by-id", "--", "--Robin", "-"] {
        let line = mark(FIXTURE, SECOND, "t-1", "correct", name, &["--by-id", ROBIN]);
        let held: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(held["by"], name);
        assert!(held.get("withdrawn").is_none_or(|w| w == false), "{line}");
        let file = scratch.write("marks", &line);
        let (lines, status) = judged(&[&file, FIXTURE]);
        assert_eq!((&lines[0]["state"], status), (&json!("standing"), Some(0)));
        // The option itself still works after such a name.
        let taken = mark(FIXTURE, SECOND, "t-1", "correct", name, &["--withdraw"]);
        let held: Value = serde_json::from_str(&taken).unwrap();
        assert_eq!(
            (&held["by"], &held["withdrawn"]),
            (&json!(name), &json!(true))
        );
    }
    let said = refusal(&told("correct", &["--by-id", "--withdraw"], b""));
    assert!(said.contains("--by-id is pe- and sixteen"), "{said}");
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
        &["marks", "--brief"],
        &["marks", "-"],
        &["marks", "-", FIXTURE],
    ] {
        assert!(refusal(&verb(usage)).contains("marks takes"), "{usage:?}");
    }
    let (lines, status) = judged(&[&scratch.write("none", "\n"), FIXTURE]);
    assert_eq!((lines.len(), status), (1, Some(0)));
    assert_eq!(lines[0]["marks"], 0);
}

const ROBIN: &str = "pe-0123456789abcdef";

/// `mark` of the second run's first turn, with `input` on its standard input.
fn told(says: &str, more: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["mark", FIXTURE, "--run", SECOND, "--turn", "t-1"])
        .args(["--as", says, "--by", "Robin"])
        .args(more)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A verb that refuses before it reads closes the pipe under this.
    let _ = child.stdin.take().unwrap().write_all(input);
    child.wait_with_output().unwrap()
}

/// The line `mark` made of what was told it.
fn made(says: &str, more: &[&str], input: &str) -> Value {
    let mut all = vec!["--texts", "-"];
    all.extend(more);
    let out = told(says, &all, input.as_bytes());
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

/// **The table says each mark's button, whose place it takes and the words it
/// takes**, in the order a page shows them, and each name is the one a line
/// holds and `--as` takes.
///
/// Perturbation: change a word, a text or a rule of replacing, or reorder the
/// rows, and this fails.
#[test]
fn the_table_of_marks_is_what_a_page_is_told() {
    let text = |member: &str, words: &str| -> Value { json!({"member": member, "words": words}) };
    let note = text("note", "Note");
    let judgements = ["correct", "incorrect"];
    assert_eq!(
        serde_json::to_value(kinds()).unwrap(),
        json!([
            {"mark": "correct", "words": "Right", "replaces": judgements, "texts": [note]},
            {"mark": "incorrect", "words": "Wrong", "replaces": judgements,
             "texts": [note, text("right_answer", "The right answer")]},
            {"mark": "should_have_looked", "words": "Should have looked",
             "replaces": ["should_have_looked"],
             "texts": [note, text("look_for", "What it should have looked for")]},
            {"mark": "replay", "words": "Replay", "replaces": ["replay"], "texts": [note]},
        ])
    );
    for kind in kinds() {
        assert_eq!(json!(kind.mark), kind.mark.name());
        assert_eq!(Says::named(kind.mark.name()), Some(kind.mark));
    }
}

/// **A person's words and id are written as given and read back**, a word that
/// begins with `--` among them.
///
/// Perturbation: drop one of the three members, trim a text, or put a text
/// under another's member, and this fails.
#[test]
fn the_words_and_the_id_are_written_and_read_back() {
    let wrong = made(
        "incorrect",
        &["--by-id", ROBIN],
        "{\"note\": \"--not so\", \"right_answer\": \" Friday.\\n\"}\n",
    );
    assert_eq!(wrong["note"], "--not so");
    assert_eq!(wrong["right_answer"], " Friday.\n");
    assert_eq!(wrong["by_id"], ROBIN);
    assert!(wrong.get("look_for").is_none());
    let looked = made("should_have_looked", &[], r#"{"look_for": "the date"}"#);
    assert_eq!(looked["look_for"], "the date");
    for absent in ["note", "right_answer", "by_id"] {
        assert!(looked.get(absent).is_none(), "{looked}");
    }
    let scratch = Scratch::new();
    let file = scratch.write("marks", &format!("{wrong}\n{looked}\n"));
    let (lines, status) = judged(&[&file, FIXTURE]);
    assert_eq!((states(&lines), status), (vec!["standing"; 2], Some(0)));
    assert_eq!((&lines[0]["mark"], &lines[1]["mark"]), (&wrong, &looked));
    let out = told("correct", &["--note", "--not so"], b"");
    assert!(refusal(&out).contains("mark takes"));
}

/// **An empty text, or one of white space, is as one not given**, and so is an
/// object with none.
///
/// Perturbation: keep an empty text, or judge its size before its emptiness,
/// and this fails.
#[test]
fn an_empty_text_is_as_one_not_given() {
    let blank = " ".repeat(20_000);
    for input in [
        "{}".to_owned(),
        r#"{"note": "", "right_answer": " \n\t "}"#.to_owned(),
        json!({"note": blank, "right_answer": ""}).to_string(),
    ] {
        let line = made("incorrect", &[], &input);
        assert!(line.get("note").is_none() && line.get("right_answer").is_none());
    }
}

/// **`--texts` reads one object of the mark's texts and nothing else**, and no
/// refusal repeats what the person typed. A mark taken back takes a note
/// alone.
///
/// Perturbation: keep a repeated member's last value, stop at the object's
/// end, pass over a member, or carry the parser's sentence, and this fails.
#[test]
fn what_is_not_one_object_of_the_mark_s_texts_is_refused() {
    let dash = &["--texts", "-"][..];
    let back = &["--texts", "-", "--withdraw"][..];
    for (says, more, input, why) in [
        (
            "correct",
            dash,
            r#"{"right_answer": "SECRET"}"#,
            "the mark correct does not take: it takes note",
        ),
        (
            "incorrect",
            dash,
            r#"{"look_for": ""}"#,
            "it takes note and right_answer",
        ),
        ("correct", dash, r#"{"SECRET": "x"}"#, "does not take"),
        (
            "correct",
            dash,
            r#"{"note": 7}"#,
            "note in --texts is no string",
        ),
        ("correct", dash, r#"{"note": null}"#, "is no string"),
        ("correct", dash, r#"{"note": ["SECRET"]}"#, "is no string"),
        (
            "correct",
            dash,
            r#"{"note": "SECRET", "note": "SECRET"}"#,
            "holds note twice",
        ),
        (
            "correct",
            dash,
            r#"{"note": "SECRET"} {}"#,
            "not one JSON object",
        ),
        (
            "correct",
            dash,
            r#"{"note": "SECRET"}x"#,
            "not one JSON object",
        ),
        ("correct", dash, r#""SECRET""#, "not one JSON object"),
        ("correct", dash, r#"["SECRET"]"#, "not one JSON object"),
        ("correct", dash, "SECRET", "not one JSON object"),
        ("correct", dash, "", "not one JSON object"),
        (
            "incorrect",
            back,
            r#"{"right_answer": "SECRET"}"#,
            "a mark taken back does not take: it takes note",
        ),
        (
            "correct",
            &["--texts", "SECRET"],
            "{}",
            "--texts takes - alone",
        ),
        (
            "correct",
            &["--texts", "-", "--note", "SECRET"],
            "{}",
            "--note is not given beside --texts",
        ),
        ("correct", &["--texts", "-", "-"], "{}", "no record is -"),
        ("correct", &["--texts"], "{}", "mark takes"),
        (
            "correct",
            &["--texts", "-", "--texts", "-"],
            "{}",
            "mark takes",
        ),
        ("correct", &["--texts", "--withdraw"], "{}", "mark takes"),
    ] {
        let said = refusal(&told(says, more, input.as_bytes()));
        assert!(said.contains(why), "{input} {more:?}: {said}");
        assert!(!said.contains("SECRET"), "{said}");
    }
    let said = refusal(&told("correct", dash, b"{\"note\": \"\xff\"}"));
    assert!(said.contains("not one JSON object"), "{said}");
    let line = made("incorrect", &["--withdraw"], r#"{"note": "I misread"}"#);
    assert_eq!(
        (&line["note"], &line["withdrawn"]),
        (&json!("I misread"), &json!(true))
    );
}

/// **Each bound holds at its size and refuses one byte past it**: a text by
/// either way in, all that is read, and a name. A text's size is its bytes.
///
/// Perturbation: move a bound by one, count characters, or judge the name
/// before it is trimmed, and this fails.
#[test]
fn each_bound_holds_at_its_size_and_one_byte_past() {
    let at = "\u{e9}".repeat(8192);
    let past = format!("{at}x");
    for member in ["note", "right_answer"] {
        let line = made("incorrect", &[], &json!({member: at}).to_string());
        assert_eq!(line[member], at.as_str());
        let input = json!({member: past}).to_string();
        let said = refusal(&told("incorrect", &["--texts", "-"], input.as_bytes()));
        let why = format!("{member} is 16385 bytes, past the 16384");
        assert!(said.contains(&why) && !said.contains('\u{e9}'), "{said}");
    }
    assert!(told("correct", &["--note", &at], b"").status.success());
    let said = refusal(&told("correct", &["--note", &past], b""));
    assert!(said.contains("note is 16385 bytes"), "{said}");

    let padded = |bytes: usize| format!("{{}}{}", " ".repeat(bytes - 2));
    made("correct", &[], &padded(262_144));
    let input = padded(262_145);
    let said = refusal(&told("correct", &["--texts", "-"], input.as_bytes()));
    assert!(said.contains("past 262144 bytes"), "{said}");

    let named = |by: &str| {
        verb(&[
            "mark", FIXTURE, "--run", SECOND, "--turn", "t-1", "--as", "correct", "--by", by,
        ])
    };
    let name = "n".repeat(1024);
    assert!(named(&format!("  {name}  ")).status.success());
    let said = refusal(&named(&format!("{name}n")));
    assert!(said.contains("--by is 1025 bytes, past the 1024"), "{said}");
    assert!(!said.contains("nnn"), "{said}");
}

/// **An endless input is not read to its end**: the verb takes one byte past
/// the bound and refuses.
///
/// Perturbation: read the whole input before its size is judged, and this
/// fails.
#[test]
fn an_endless_input_is_not_read_whole() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["mark", FIXTURE, "--run", SECOND, "--turn", "t-1"])
        .args(["--as", "correct", "--by", "Robin", "--texts", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let block = [b' '; 4096];
    // Far past the bound and what a pipe holds, and still an end, so a verb
    // that reads it all fails this and does not hang it.
    let taken = (0..2048)
        .take_while(|_| pipe.write_all(&block).is_ok())
        .count();
    drop(pipe);
    let said = refusal(&child.wait_with_output().unwrap());
    assert!(said.contains("past 262144 bytes"), "{said}");
    assert!(taken < 2048, "all {taken} blocks were read");
}

/// **A `by_id` is `pe-` and sixteen lower-case hex digits**, and `mark` writes
/// none of another form.
///
/// Perturbation: take any id, or one of upper case, and this fails.
#[test]
fn a_by_id_of_another_form_is_refused() {
    let good = mark(
        FIXTURE,
        SECOND,
        "t-1",
        "correct",
        "Robin",
        &["--by-id", ROBIN],
    );
    let scratch = Scratch::new();
    for odd in [
        "pe-0123456789abcde",
        "pe-0123456789abcdef0",
        "pe-0123456789ABCDEF",
        "pe-0123456789abcdeg",
        "0123456789abcdef",
        "pf-0123456789abcdef",
        "",
    ] {
        let said = refusal(&told("correct", &["--by-id", odd], b""));
        assert!(said.contains("--by-id is pe- and sixteen"), "{odd}: {said}");
        let file = scratch.write("marks", &good.replace(ROBIN, odd));
        let said = refusal(&verb(&["marks", &file, FIXTURE]));
        assert!(said.contains("line 1 of the marks is no mark"), "{said}");
        assert!(said.contains("its by_id is not pe-"), "{said}");
    }
    for usage in [&["--by-id"][..], &["--by-id", ROBIN, "--by-id", ROBIN]] {
        assert!(refusal(&told("correct", usage, b"")).contains("mark takes"));
    }
}

/// **A line with a text its mark does not take, or more than a note on a mark
/// taken back, refuses the file**, and a member or a mark this program does
/// not know says that a newer one may have written it. No size is judged.
///
/// Perturbation: read such a line, say "newer" of every refusal or of none, or
/// hold a file to the bounds, and this fails.
#[test]
fn a_line_that_could_not_be_made_refuses_the_file() {
    let scratch = Scratch::new();
    let good: Value =
        serde_json::from_str(&mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &[])).unwrap();
    let of = |members: Value| {
        let mut line = good.clone();
        for (name, value) in members.as_object().unwrap() {
            line[name] = value.clone();
        }
        let file = scratch.write("marks", &format!("{good}\n{line}\n"));
        verb(&["marks", &file, FIXTURE])
    };
    for (members, why, newer) in [
        (
            json!({"right_answer": "x"}),
            "correct takes no right_answer",
            false,
        ),
        (json!({"look_for": "x"}), "correct takes no look_for", false),
        (
            json!({"mark": "incorrect", "look_for": ""}),
            "incorrect takes no look_for",
            false,
        ),
        (
            json!({"mark": "incorrect", "withdrawn": true, "right_answer": "x"}),
            "takes a mark back holds a note alone",
            false,
        ),
        (
            json!({"mark": "should_have_looked", "withdrawn": true, "look_for": "x"}),
            "holds a note alone",
            false,
        ),
        (json!({"by_id": "pe-1"}), "its by_id is not", false),
        (json!({"note": 7}), "invalid type", false),
        (json!({"seen_by": "x"}), "unknown field `seen_by`", true),
        (json!({"mark": "unsure"}), "unknown variant `unsure`", true),
    ] {
        let said = refusal(&of(members.clone()));
        assert!(
            said.contains("line 2 of the marks is no mark") && said.contains(why),
            "{members}: {said}"
        );
        assert_eq!(
            said.contains("a newer version of this program"),
            newer,
            "{said}"
        );
    }
    let big = "x".repeat(20_000);
    let out = of(json!({"note": big, "by": big, "withdrawn": false}));
    assert!(out.status.success(), "{out:?}");
    let out = of(json!({"mark": "correct", "withdrawn": true, "note": "no"}));
    assert!(out.status.success(), "{out:?}");
}

/// **A file of the older form is answered as it was**: its lines as spelled,
/// and no member a later form added.
///
/// Perturbation: write an absent member as null, or `elsewhere` where no run
/// is asked, and this fails.
#[test]
fn an_older_file_is_answered_as_it_was() {
    let made: Value =
        serde_json::from_str(&mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &[])).unwrap();
    let sha = made["turn_sha256"].as_str().unwrap();
    let old = format!(
        r#"{{"session":"garden","run":"{SECOND}","turn":"t-1","turn_sha256":"{sha}","mark":"correct","note":"n","by":"Robin","at_wall_ms":5}}"#
    );
    let scratch = Scratch::new();
    let file = scratch.write("marks", &format!("{old}\n"));
    let out = verb(&["marks", &file, FIXTURE]);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains(&format!(r#""mark":{old},"exchange""#)),
        "{text}"
    );
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let keys =
        |line: &Value| -> Vec<String> { line.as_object().unwrap().keys().cloned().collect() };
    assert_eq!(
        keys(&lines[0]),
        ["at", "exchange", "header", "line", "mark", "state"]
    );
    assert_eq!(
        keys(&lines[1]),
        [
            "file",
            "line",
            "marks",
            "refused",
            "replaced",
            "standing",
            "withdrawn"
        ]
    );
}

/// **A mark with an id is that person's under any name**, and one without is
/// its name's: the two are never one person, however a name is spelled.
///
/// Perturbation: judge a person by name where there is an id, or join an id
/// and a name spelled alike, and this fails.
#[test]
fn an_id_is_a_person_under_any_name() {
    let of = |says: &str, by: &str, more: &[&str]| mark(FIXTURE, SECOND, "t-1", says, by, more);
    let id = &["--by-id", ROBIN][..];
    let text = [
        of("correct", "Robin", id),
        of("incorrect", "Rob", id),
        of("incorrect", "Robin Q", &["--by-id", ROBIN, "--withdraw"]),
        of("correct", "Robin", id),
        of("correct", "Robin", &[]),
        of("correct", ROBIN, &[]),
        of("incorrect", "Robin", &["--by-id", "pe-fedcba9876543210"]),
        of("correct", "Robin", &["--withdraw"]),
    ]
    .concat();
    let scratch = Scratch::new();
    let (lines, status) = judged(&[&scratch.write("marks", &text), FIXTURE]);
    assert_eq!(status, Some(0), "{lines:?}");
    assert_eq!(
        states(&lines),
        [
            "replaced",
            "replaced",
            "withdrawn",
            "standing",
            "replaced",
            "standing",
            "standing",
            "withdrawn",
        ]
    );
}

/// **`--run` keeps the answer to one run's marks**: the others are counted and
/// neither judged nor refused, and a line keeps its place in the file. The
/// file is still read whole.
///
/// Perturbation: judge the other run's marks, count them in `marks`, number
/// the lines anew, or pass over a bad line of another run, and this fails.
#[test]
fn an_ask_of_one_run_passes_over_the_others() {
    let scratch = Scratch::new();
    let other = mark(FIXTURE, FIRST, "t-1", "correct", "Robin", &[]);
    let mut stale: Value = serde_json::from_str(&other).unwrap();
    stale["turn_sha256"] = "00".into();
    stale["by"] = "Alex".into();
    let own = mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &[]);
    let file = scratch.write("marks", &format!("{stale}\n{other}{own}"));
    assert_eq!(judged(&[&file, FIXTURE]).1, Some(1));
    let (lines, status) = judged(&[&file, FIXTURE, "--run", SECOND]);
    assert_eq!(status, Some(0), "{lines:?}");
    assert_eq!(states(&lines), ["standing"]);
    assert_eq!(lines[0]["at"], 3);
    assert_eq!(lines[0]["header"]["runs"], json!([SECOND]));
    assert_eq!(lines[0]["header"]["facts"].as_array().unwrap().len(), 1);
    let total = &lines[1];
    assert_eq!(
        [
            &total["marks"],
            &total["standing"],
            &total["refused"],
            &total["elsewhere"]
        ],
        [&json!(1), &json!(1), &json!(0), &json!(2)]
    );
    let (lines, status) = judged(&["--run", FIRST, &file, FIXTURE]);
    assert_eq!(status, Some(1));
    assert_eq!(states(&lines), ["refused", "standing"]);
    assert_eq!(lines[2]["elsewhere"], 1);

    let none = scratch.write("none", "");
    let (lines, _) = judged(&[&none, FIXTURE, "--run", FIRST]);
    assert_eq!(lines[0]["elsewhere"], 0);
    let said = refusal(&verb(&["marks", &file, FIXTURE, "--run", "gone"]));
    assert!(said.contains("the records hold no run gone"), "{said}");
    let bad = scratch.write("bad", &format!("{own}{}", other.replace("correct", "x")));
    let said = refusal(&verb(&["marks", &bad, FIXTURE, "--run", SECOND]));
    assert!(said.contains("line 2 of the marks"), "{said}");
    for usage in [
        &["--run"][..],
        &["--run", "--brief"],
        &["--run", FIRST, "--run", FIRST],
        &["--brief", "--brief"],
        &["--turn", "t-1"],
    ] {
        let mut all = vec!["marks", file.as_str(), FIXTURE];
        all.extend(usage);
        assert!(refusal(&verb(&all)).contains("marks takes"), "{usage:?}");
    }
}

/// **`--brief` leaves the turn out of every line**, and nothing else.
///
/// Perturbation: keep `exchange` on a line, or drop another member, and this
/// fails.
#[test]
fn a_brief_answer_holds_no_turn() {
    let scratch = Scratch::new();
    let text = mark(FIXTURE, FIRST, "t-2", "correct", "Robin", &[])
        + &mark(FIXTURE, SECOND, "t-2", "replay", "Robin", &[]);
    let file = scratch.write("marks", &text);
    let (mut whole, _) = judged(&[&file, FIXTURE]);
    let (brief, status) = judged(&[&file, FIXTURE, "--brief"]);
    assert_eq!(status, Some(0));
    for line in &mut whole[..2] {
        assert!(line.as_object_mut().unwrap().remove("exchange").is_some());
    }
    assert_eq!(whole, brief);
}

/// **Each ground of a refusal has its own fixed word**, so a page tells a run
/// it did not hand over, which is no fault, from a turn that changed.
///
/// Perturbation: give two grounds one word, leave the word out, or keep it on
/// a mark that a later line replaced, and this fails.
#[test]
fn a_refused_mark_says_its_ground_in_a_word() {
    let scratch = Scratch::new();
    let good: Value =
        serde_json::from_str(&mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &[])).unwrap();
    let with = |name: &str, value: Value| {
        let mut line = good.clone();
        line[name] = value;
        line
    };
    let record = std::fs::read_to_string(FIXTURE).unwrap();
    let of_first = |line: &&str| line.contains(SECOND) && line.contains(r#""t-1""#);
    let own: Vec<&str> = record.lines().filter(of_first).collect();
    let less = |lost: &str| -> String {
        let kept = record.lines().filter(|line| *line != lost);
        kept.map(|line| format!("{line}\n")).collect()
    };
    let holed = scratch.write("holed", &less(own[1]));
    let close = record.lines().position(|line| line == own[own.len() - 1]);
    let open: Vec<&str> = record.lines().take(close.unwrap()).collect();
    let open = scratch.write("open", &format!("{}\n", open.join("\n")));
    for (line, record, reason) in [
        (with("run", json!("gone")), FIXTURE, "run_not_held"),
        (with("turn", json!("t-99")), FIXTURE, "turn_not_held"),
        (with("turn_sha256", json!("00")), FIXTURE, "turn_changed"),
        (with("session", json!("other")), FIXTURE, "other_session"),
        (with("withdrawn", json!(true)), FIXTURE, "not_in_force"),
        (good.clone(), holed.as_str(), "not_whole"),
        (good.clone(), open.as_str(), "not_ended"),
    ] {
        let file = scratch.write("marks", &format!("{line}\n"));
        let (lines, status) = judged(&[&file, record]);
        assert_eq!(status, Some(1), "{reason}");
        assert_eq!(lines[0]["reason"], reason);
        assert!(lines[0]["why"].is_string());
    }
    let changed = with("turn_sha256", json!("00"));
    let file = scratch.write("marks", &format!("{changed}\n{good}\n"));
    let (lines, _) = judged(&[&file, FIXTURE]);
    assert_eq!(states(&lines), ["replaced", "standing"]);
    assert!(lines.iter().all(|line| line.get("reason").is_none()));
}

/// **With no record the file speaks alone**: the marks in force are
/// `unchecked` and never `standing`, with every word the person gave, and what
/// the file itself settles is said as ever.
///
/// Perturbation: call such a mark standing, judge it by a record that was not
/// given, or leave it out, and this fails.
#[test]
fn a_file_with_no_record_says_what_is_in_force() {
    let scratch = Scratch::new();
    let own = mark(
        FIXTURE,
        SECOND,
        "t-1",
        "incorrect",
        "Robin",
        &["--note", "n"],
    );
    let mut stale: Value =
        serde_json::from_str(&mark(FIXTURE, FIRST, "t-1", "correct", "Robin", &[])).unwrap();
    stale["turn_sha256"] = "00".into();
    let again = mark(FIXTURE, SECOND, "t-1", "correct", "Robin", &["--note", "m"]);
    let looked = mark(FIXTURE, SECOND, "t-1", "should_have_looked", "Robin", &[]);
    let back = |says: &str| mark(FIXTURE, SECOND, "t-1", says, "Robin", &["--withdraw"]);
    let text = format!(
        "{own}{stale}\n{again}{looked}{}",
        back("should_have_looked")
    );
    let file = scratch.write("marks", &text);
    let (lines, status) = judged(&[&file]);
    assert_eq!(status, Some(0), "{lines:?}");
    assert_eq!(
        states(&lines),
        [
            "replaced",
            "unchecked",
            "unchecked",
            "replaced",
            "withdrawn"
        ]
    );
    assert_eq!(lines[1]["mark"], stale);
    assert_eq!(lines[2]["mark"]["note"], "m");
    assert!(lines.iter().all(|line| line.get("exchange").is_none()));
    assert_eq!(lines[0]["header"]["verb"], "marks");
    assert!(lines[0]["header"].get("records").is_none());
    let total = &lines[5];
    assert_eq!(
        (&total["unchecked"], &total["standing"]),
        (&json!(2), &json!(0))
    );
    let (lines, _) = judged(&[&file, "--run", FIRST]);
    assert_eq!((lines.len(), &lines[1]["elsewhere"]), (2, &json!(4)));
    // A run the file does not name is no fault: it has no marks.
    let (lines, status) = judged(&[&file, "--run", "gone", "--brief"]);
    assert_eq!((lines.len(), status), (1, Some(0)));
    // What the file alone settles is still refused.
    let (lines, status) = judged(&[&scratch.write("odd", &back("replay"))]);
    assert_eq!(
        (&lines[0]["reason"], status),
        (&json!("not_in_force"), Some(1))
    );
    // A record in the place of the marks is no file of marks.
    assert!(refusal(&verb(&["marks", FIXTURE])).contains("line 1 of the marks is no mark"));
    let (lines, _) = judged(&[&file, FIXTURE]);
    assert!(lines.last().unwrap().get("unchecked").is_none());
}

/// **A mark taken back leaves nothing in its place**: Wrong, then Right, then
/// Right taken back, and Wrong does not come back.
///
/// Perturbation: let a withdrawal restore the mark before, and this fails.
#[test]
fn a_mark_taken_back_brings_no_earlier_one_back() {
    let of = |says: &str, more: &[&str]| mark(FIXTURE, SECOND, "t-1", says, "Robin", more);
    let text = of("incorrect", &[]) + &of("correct", &[]) + &of("correct", &["--withdraw"]);
    let scratch = Scratch::new();
    let file = scratch.write("marks", &text);
    for ask in [&[file.as_str()][..], &[file.as_str(), FIXTURE]] {
        let (lines, status) = judged(ask);
        assert_eq!(status, Some(0));
        assert_eq!(states(&lines), ["replaced", "replaced", "withdrawn"]);
    }
}
