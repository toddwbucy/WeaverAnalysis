//! The watches of `failures`, the failure sort, per `weaver-analysis-Spec`
//! section 10 as of 2026-12-24.
//!
//! **Every record here is invented.** The task ids, the paths, the functions
//! and the messages are written for these tests, in the grammar Python
//! prints a traceback in and with Python's own message forms. No line of a
//! real failure text stands in this file.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

/// A directory of the test's own, empty, removed when the test ends, pass
/// or fail.
struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dir(name: &str) -> Scratch {
    let path = std::env::temp_dir().join(format!(
        "weaver-analysis-failures-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    Scratch(path)
}

const HEAD: &str = "Traceback (most recent call last):";
const DURING: &str = "During handling of the above exception, another exception occurred:";
const CAUSE: &str = "The above exception was the direct cause of the following exception:";

/// The paths a traceback names: the one file of the answer and the tests,
/// a library's file, the standard library's, its test package's double, and
/// the runner's two.
const SOLUTION: &str = "solution.py";
const LIBRARY: &str = "ENV/lib/python3.10/site-packages/tablekit/frame.py";
const STDLIB: &str = "PYTHON/lib/python3.10/json/decoder.py";
const DOUBLE: &str = "PYTHON/lib/python3.10/unittest/mock.py";
const RUNNER: &str = "WORK/program.py";

/// One frame as Python prints it: its place, and its source line.
fn frame(path: &str, line: u64, function: &str, source: &str) -> String {
    format!("  File \"{path}\", line {line}, in {function}\n    {source}\n")
}

/// One block: the header, the frames, the exception line.
fn block(frames: &[String], exception: &str) -> String {
    format!("{HEAD}\n{}{exception}\n", frames.concat())
}

/// A test method that calls the answer.
fn test_frame() -> String {
    frame(
        SOLUTION,
        60,
        "test_rows_are_counted",
        "result = task_func(rows)",
    )
}

/// The answer's own frame, at a line above the tests.
fn answer_frame(source: &str) -> String {
    frame(SOLUTION, 12, "task_func", source)
}

/// A library's frame under the answer.
fn library_frame(source: &str) -> String {
    frame(LIBRARY, 301, "build", source)
}

/// The test called the answer, and the answer raised in its own frame.
fn in_answer(source: &str, exception: &str) -> String {
    block(&[test_frame(), answer_frame(source)], exception)
}

/// The test called the answer, the answer called a library, and the library
/// raised.
fn in_library(source: &str, exception: &str) -> String {
    block(
        &[
            test_frame(),
            answer_frame("table = tablekit.build(rows)"),
            library_frame(source),
        ],
        exception,
    )
}

/// The answer had returned, and the test raised on what it gave back.
fn in_test(source: &str, exception: &str) -> String {
    block(
        &[frame(SOLUTION, 61, "test_rows_are_counted", source)],
        exception,
    )
}

/// The runner's own word that a failure was seen: no frame of the one file.
fn runner_word() -> String {
    block(
        &[
            frame(
                RUNNER,
                20,
                "<module>",
                "exec(compile(call, \"<call>\", \"exec\"), module)",
            ),
            "  File \"<call>\", line 18, in <module>\n".to_string(),
        ],
        "AssertionError: a test failed",
    )
}

/// A traceback as the failure text holds it, not cut.
fn traceback(text: &str) -> Value {
    json!({"bytes": text.len(), "cut_bytes": 0, "text": text, "where": "test"})
}

/// A failed task's line, with the members the scoring side writes.
fn record(task: &str, status: &str, texts: &[String]) -> Value {
    json!({
        "task_id": task, "status": status, "returncode": 3, "seconds": 0.5,
        "reply_reason": null,
        "stdout": {"bytes": 0, "cut_bytes": 0, "text": ""},
        "stderr": {"bytes": 0, "cut_bytes": 0, "text": ""},
        "traceback_file_bytes": 0,
        "tracebacks": texts.iter().map(|text| traceback(text)).collect::<Vec<_>>(),
    })
}

/// A task that failed its tests, with these tracebacks.
fn failed(task: &str, texts: &[String]) -> Value {
    record(task, "fail", texts)
}

struct Answer {
    out: Output,
    lines: Vec<Value>,
}

impl Answer {
    fn of(&self, kind: &str) -> Vec<&Value> {
        self.lines.iter().filter(|l| l["line"] == kind).collect()
    }

    fn task(&self, task: &str) -> &Value {
        self.lines
            .iter()
            .find(|l| l["line"] == "task" && l["task_id"] == task)
            .unwrap_or_else(|| panic!("no line for {task}"))
    }

    fn refusal(&self) -> String {
        assert_eq!(self.out.status.code(), Some(1), "a refusal exits 1");
        assert!(self.out.stdout.is_empty(), "a refusal answers nothing");
        let line: Value = serde_json::from_slice(&self.out.stderr).expect("one typed line");
        line["analysis_refusal"].as_str().unwrap().to_string()
    }
}

fn sort_file(path: &Path) -> Answer {
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("failures")
        .arg(path)
        .output()
        .unwrap();
    let lines = String::from_utf8(out.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    Answer { out, lines }
}

fn sort_text(name: &str, text: &str) -> Answer {
    let dir = dir(name);
    let path = dir.join("run.failure_text.jsonl");
    std::fs::write(&path, text).unwrap();
    sort_file(&path)
}

fn sort(name: &str, records: &[Value]) -> Answer {
    let text: String = records.iter().map(|line| format!("{line}\n")).collect();
    let answer = sort_text(name, &text);
    assert!(
        answer.out.status.success(),
        "{}",
        String::from_utf8_lossy(&answer.out.stderr)
    );
    answer
}

fn assert_sorted(line: &Value, class: &str, rule: &str) {
    assert_eq!(
        (line["class"].as_str(), line["rule"].as_str()),
        (Some(class), Some(rule)),
        "{line}"
    );
}

/// The whole table, as the Spec states it: each row and its class, in order.
const TABLE: [(&str, &str); 29] = [
    ("timeout", "limit"),
    ("no-reply", "malformed"),
    ("syntax", "malformed"),
    ("killed", "unsorted"),
    ("exit", "unsorted"),
    ("assertion", "wrong-logic"),
    ("memory", "limit"),
    ("os-error", "environment"),
    ("answer-raised", "wrong-logic"),
    ("outside-answer", "wrong-logic"),
    ("test-double", "environment"),
    ("double-raised", "wrong-logic"),
    ("import-name", "wrong-library-call"),
    ("none-value", "wrong-logic"),
    ("signature", "wrong-library-call"),
    ("attribute-of-module", "wrong-library-call"),
    ("attribute-of-type", "wrong-library-call"),
    ("attribute-of-value", "unsorted"),
    ("attribute-of-object", "wrong-library-call"),
    ("attribute-unread", "unsorted"),
    ("value-type", "wrong-logic"),
    ("argument-type", "unsorted"),
    ("name-undefined", "wrong-logic"),
    ("value-in-library", "wrong-logic"),
    ("value-in-answer", "wrong-logic"),
    ("unread-type", "unsorted"),
    ("no-traceback", "unsorted"),
    ("traceback-cut", "unsorted"),
    ("traceback-unread", "unsorted"),
];

/// **The answer is each task, each class, each row and a total, in that
/// order**, and its counts are the table's: one `rule` line for every row
/// of the Spec's three tables with the class the Spec gives it, a row that
/// sorted nothing among them, and the `total` names the table's date and
/// the file by its sha256 and length.
///
/// Perturbations: give a row another class; leave the rows that sorted
/// nothing out of the answer; count a row's tracebacks as its tasks; name
/// another digest than the file's; name another date than the table's;
/// write the tasks in the order of their names; refuse an empty line. Each
/// fails here. Watched under each.
#[test]
fn the_answer_is_tasks_then_classes_then_rows_then_a_total() {
    use sha2::Digest;
    let records = [
        failed(
            "T/2",
            &[in_test(
                "self.assertEqual(result, 3)",
                "AssertionError: 2 != 3",
            )],
        ),
        failed(
            "T/1",
            &[
                in_answer(
                    "table = tablekit.build(rows, wide=True)",
                    "TypeError: build() got an unexpected keyword argument 'wide'",
                ),
                in_answer(
                    "table = tablekit.build(rows, wide=True)",
                    "TypeError: build() got an unexpected keyword argument 'wide'",
                ),
            ],
        ),
        record("T/3", "timeout", &[]),
    ];
    let dir = dir("shape");
    let path = dir.join("run.failure_text.jsonl");
    let text: String = records.iter().map(|line| format!("{line}\n\n")).collect();
    std::fs::write(&path, &text).unwrap();
    let answer = sort_file(&path);
    assert!(answer.out.status.success());
    assert!(answer.out.stderr.is_empty());

    let kinds: Vec<&str> = answer
        .lines
        .iter()
        .map(|l| l["line"].as_str().unwrap())
        .collect();
    let mut expected = vec!["task"; 3];
    expected.extend(["class"; 6]);
    expected.extend(["rule"; 29]);
    expected.push("total");
    assert_eq!(kinds, expected);

    let tasks: Vec<&str> = answer
        .of("task")
        .iter()
        .map(|l| l["task_id"].as_str().unwrap())
        .collect();
    assert_eq!(tasks, ["T/2", "T/1", "T/3"], "the file's order");

    let classes: Vec<(&str, u64)> = answer
        .of("class")
        .iter()
        .map(|l| (l["class"].as_str().unwrap(), l["tasks"].as_u64().unwrap()))
        .collect();
    assert_eq!(
        classes,
        [
            ("wrong-library-call", 1),
            ("wrong-logic", 1),
            ("malformed", 0),
            ("environment", 0),
            ("limit", 1),
            ("unsorted", 0),
        ]
    );

    let rows: Vec<(&str, &str)> = answer
        .of("rule")
        .iter()
        .map(|l| (l["rule"].as_str().unwrap(), l["class"].as_str().unwrap()))
        .collect();
    assert_eq!(rows, TABLE);
    for line in answer.of("rule") {
        let counts = (line["tasks"].as_u64(), line["tracebacks"].as_u64());
        let expected = match line["rule"].as_str().unwrap() {
            "timeout" => (Some(1), Some(0)),
            "assertion" => (Some(1), Some(1)),
            "signature" => (Some(1), Some(2)),
            _ => (Some(0), Some(0)),
        };
        assert_eq!(counts, expected, "{line}");
    }

    let total = answer.of("total")[0];
    assert_eq!(total["tasks"], 3);
    assert_eq!(total["tracebacks"], 3);
    assert_eq!(total["table"], "2026-12-24");
    let digest: String = sha2::Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(total["input"]["sha256"], digest.as_str());
    assert_eq!(total["input"]["bytes"], text.len());
}

/// **A file holding no task answers its counts alone**, with status 0: a
/// run in which every task passed has no failure to sort, and that is an
/// answer and no refusal.
///
/// Perturbation: refuse a file that holds no task. Fails here. Watched.
#[test]
fn a_file_holding_no_task_answers_its_counts_alone() {
    let answer = sort_text("empty", "\n");
    assert!(answer.out.status.success());
    assert!(answer.of("task").is_empty());
    assert_eq!(answer.lines.len(), 6 + 29 + 1);
    assert_eq!(answer.of("total")[0]["tasks"], 0);
}

/// **A status row sorts by the status alone**: the run's clock, no reply,
/// a file that did not compile under each of its three names, and the two
/// statuses no row reads further. The record's tracebacks are not read: the
/// one each of these records holds would sort another way.
///
/// Perturbations: read the tracebacks under a status row; sort each of the
/// three syntax statuses by its traceback, in turn; sort `killed:` as a
/// limit; read `exit:` only where it stands alone. Each fails here. Watched
/// under each.
#[test]
fn a_status_row_sorts_by_the_status_alone() {
    let other = [in_test(
        "self.assertEqual(result, 3)",
        "AssertionError: 2 != 3",
    )];
    let cases = [
        ("timeout", "limit", "timeout"),
        ("no_reply", "malformed", "no-reply"),
        ("error:SyntaxError", "malformed", "syntax"),
        ("error:IndentationError", "malformed", "syntax"),
        ("error:TabError", "malformed", "syntax"),
        ("killed:SIGKILL", "unsorted", "killed"),
        ("exit:7", "unsorted", "exit"),
    ];
    let records: Vec<Value> = cases
        .iter()
        .enumerate()
        .map(|(i, (status, _, _))| record(&format!("T/{i}"), status, &other))
        .collect();
    let answer = sort("status", &records);
    for (i, (status, class, rule)) in cases.iter().enumerate() {
        let line = answer.task(&format!("T/{i}"));
        assert_sorted(line, class, rule);
        assert_eq!(line["status"], *status);
        assert_eq!(line["combined"], "status");
        for absent in ["type", "raised_in", "in_answer", "tracebacks", "classes"] {
            assert!(line.get(absent).is_none(), "{absent} in {line}");
        }
    }
    assert_eq!(answer.of("total")[0]["tracebacks"], 0);
}

/// **An `error:NAME` that is no syntax error is sorted by its traceback**:
/// the file's own module level is the answer's, so an import the installed
/// library does not hold is a wrong library call, under either of Python's
/// two messages for it, and an `ImportError` in other words is not read.
///
/// Perturbations: read `<module>` of the one file as the test's; sort every
/// `ImportError` as `import-name`. Each fails here. Watched under each.
#[test]
fn a_load_that_failed_is_sorted_by_its_traceback() {
    let load = |source: &str, exception: &str| {
        block(
            &[
                frame(
                    RUNNER,
                    19,
                    "<module>",
                    "exec(compile(source, \"solution.py\", \"exec\"), module)",
                ),
                frame(SOLUTION, 4, "<module>", source),
            ],
            exception,
        )
    };
    let answer = sort(
        "load",
        &[
            record(
                "T/1",
                "error:ImportError",
                &[load(
                    "from tablekit.errors import WideError",
                    "ImportError: cannot import name 'WideError' from 'tablekit.errors' (ENV/lib/python3.10/site-packages/tablekit/errors.py)",
                )],
            ),
            record(
                "T/2",
                "error:ModuleNotFoundError",
                &[load(
                    "import tablekit.wide",
                    "ModuleNotFoundError: No module named 'tablekit.wide'",
                )],
            ),
            record(
                "T/3",
                "error:ImportError",
                &[load(
                    "import tablekit",
                    "ImportError: the build of tablekit is too old",
                )],
            ),
        ],
    );
    let first = answer.task("T/1");
    assert_sorted(first, "wrong-library-call", "import-name");
    assert_eq!(first["type"], "ImportError");
    assert_eq!(first["raised_in"], "answer");
    assert_eq!(first["in_answer"], true);
    assert_eq!(first["combined"], "one");
    assert_sorted(answer.task("T/2"), "wrong-library-call", "import-name");
    assert_sorted(answer.task("T/3"), "unsorted", "unread-type");
}

/// **It refuses what it cannot read, naming the file and the line, and
/// answers nothing**: not the lines before the one refused, and not a line
/// for a record skipped. Each ground is its own.
///
/// Perturbations: write each task as it is sorted; read a line with no
/// `status` as a `fail`; read `tracebacks` absent as none; read `cut_bytes`
/// absent as 0; take a task standing twice; sort a `pass`; count the lines
/// from 0; read a file that is not UTF-8 with its bytes replaced; answer a
/// refusal with status 0. Each fails here. Watched under each.
#[test]
fn it_refuses_what_it_cannot_read_and_answers_nothing() {
    let good = failed(
        "T/1",
        &[in_test(
            "self.assertEqual(result, 3)",
            "AssertionError: 2 != 3",
        )],
    );
    let with = |edit: &dyn Fn(&mut Value)| {
        let mut line = failed("T/2", &[in_test("x = result[0]", "KeyError: 0")]);
        edit(&mut line);
        line.to_string()
    };
    let cases: Vec<(&str, String, &str)> = vec![
        ("no-json", "{not json".to_string(), "line 2: "),
        (
            "no-object",
            "[1, 2]".to_string(),
            "line 2: the line is no object",
        ),
        (
            "no-task",
            with(&|l| {
                l.as_object_mut().unwrap().remove("task_id");
            }),
            "line 2: the line carries no `task_id`",
        ),
        (
            "twice",
            with(&|l| l["task_id"] = json!("T/1")),
            "line 2: task T/1 stands twice",
        ),
        (
            "no-status",
            with(&|l| {
                l.as_object_mut().unwrap().remove("status");
            }),
            "line 2: the line carries no `status`",
        ),
        (
            "status-number",
            with(&|l| l["status"] = json!(3)),
            "line 2: the line's `status` is no string",
        ),
        (
            "pass",
            with(&|l| l["status"] = json!("pass")),
            "line 2: the table has no row for the status \"pass\"",
        ),
        (
            "unknown",
            with(&|l| l["status"] = json!("skipped")),
            "line 2: the table has no row for the status \"skipped\"",
        ),
        (
            "no-tracebacks",
            with(&|l| {
                l.as_object_mut().unwrap().remove("tracebacks");
            }),
            "line 2: the line carries no `tracebacks` list",
        ),
        (
            "tracebacks-object",
            with(&|l| l["tracebacks"] = json!({})),
            "line 2: the line carries no `tracebacks` list",
        ),
        (
            "traceback-string",
            with(&|l| l["tracebacks"][0] = json!("text")),
            "line 2: traceback 1 is no object",
        ),
        (
            "no-text",
            with(&|l| {
                l["tracebacks"][0].as_object_mut().unwrap().remove("text");
            }),
            "line 2: traceback 1 carries no `text` that is a string",
        ),
        (
            "no-cut",
            with(&|l| {
                l["tracebacks"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("cut_bytes");
            }),
            "line 2: traceback 1 carries no `cut_bytes` that is a count",
        ),
    ];
    for (name, second, ground) in cases {
        let answer = sort_text(name, &format!("{good}\n{second}\n"));
        let why = answer.refusal();
        assert!(
            why.contains("run.failure_text.jsonl") && why.contains(ground),
            "{name}: {why}"
        );
    }

    let dir = dir("absent");
    let why = sort_file(&dir.join("no-such-file.jsonl")).refusal();
    assert!(why.contains("no-such-file.jsonl"), "{why}");

    let path = dir.join("latin.jsonl");
    std::fs::write(&path, [0xff, 0xfe, b'\n']).unwrap();
    let why = sort_file(&path).refusal();
    assert!(why.contains("the file is not UTF-8"), "{why}");
}

/// **The verb takes one path**: with none, or with two, it refuses with the
/// usage line, which names it.
///
/// Perturbation: take the first of two paths. Fails here. Watched.
#[test]
fn the_verb_takes_one_path() {
    for arguments in [vec!["failures"], vec!["failures", "a.jsonl", "b.jsonl"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(&arguments)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        let line: Value = serde_json::from_slice(&out.stderr).unwrap();
        let why = line["analysis_refusal"].as_str().unwrap();
        assert!(why.contains("| failures <failure-text>"), "{why}");
    }
}

/// **Each traceback row fits where the Spec says and nowhere before it**:
/// one invented traceback for each row, and beside it the tracebacks a
/// later row would take if the earlier one did not come first. The line
/// carries the exception's type, the raising frame's kind and whether the
/// answer stood on the stack.
///
/// Perturbations, each of which fails here: try `answer-raised` before
/// `os-error`; try `signature` before `outside-answer`; try `value-type`
/// before `test-double`; drop `double-raised`; try `signature` before
/// `none-value`; read `signature` for a `TypeError` alone; read any
/// receiver as an object's; sort an operator form raised in a library as
/// `value-type`; drop the operator forms; sort `LookupError` as a value
/// type; match a type by its last part; read a `raise` in a library's frame
/// as the answer's; and drop, each in turn, `assertion`, `memory`,
/// `os-error`, `outside-answer`, `test-double`, `import-name`, `none-value`,
/// `signature`, `attribute-of-module`, `attribute-of-type` and
/// `name-undefined`, and read `value-in-library` as `value-in-answer`.
/// Watched under each.
#[test]
fn each_traceback_row_fits_where_the_spec_says() {
    let double_raised = block(
        &[
            test_frame(),
            answer_frame("reply = fetch(url)"),
            frame(DOUBLE, 1173, "_execute_mock_call", "raise effect"),
        ],
        "netkit.errors.Unreachable: no route",
    );
    let cases: Vec<(&str, String, &str, &str, &str, &str, bool)> = vec![
        // (name, traceback, class, rule, type, raised_in, in_answer)
        (
            "assertion-in-test",
            in_test("self.assertEqual(result, 3)", "AssertionError: 2 != 3"),
            "wrong-logic",
            "assertion",
            "AssertionError",
            "test",
            false,
        ),
        (
            "assertion-in-library",
            in_library(
                "raise AssertionError(detail)",
                "AssertionError: frames differ",
            ),
            "wrong-logic",
            "assertion",
            "AssertionError",
            "library",
            true,
        ),
        (
            "assertion-bare",
            in_answer("assert rows, rows", "AssertionError"),
            "wrong-logic",
            "assertion",
            "AssertionError",
            "answer",
            true,
        ),
        (
            "memory",
            in_library("cells = [0] * width", "MemoryError"),
            "limit",
            "memory",
            "MemoryError",
            "library",
            true,
        ),
        (
            "os-error-from-the-system",
            in_answer(
                "with open(path) as handle:",
                "FileNotFoundError: [Errno 2] No such file or directory: 'rows.csv'",
            ),
            "environment",
            "os-error",
            "FileNotFoundError",
            "answer",
            true,
        ),
        (
            "os-error-by-the-answers-raise",
            in_answer(
                "raise FileNotFoundError(f\"no rows at {path}\")",
                "FileNotFoundError: no rows at rows.csv",
            ),
            "environment",
            "os-error",
            "FileNotFoundError",
            "answer",
            true,
        ),
        (
            "os-error-in-the-test",
            in_test(
                "os.rmdir(self.folder)",
                "OSError: [Errno 39] Directory not empty: 'rows'",
            ),
            "environment",
            "os-error",
            "OSError",
            "test",
            false,
        ),
        (
            "answer-raised-value",
            in_answer(
                "raise ValueError(\"rows must not be empty\")",
                "ValueError: rows must not be empty",
            ),
            "wrong-logic",
            "answer-raised",
            "ValueError",
            "answer",
            true,
        ),
        (
            "answer-raised-type",
            in_answer(
                "raise TypeError(\"rows must be a list\")",
                "TypeError: rows must be a list",
            ),
            "wrong-logic",
            "answer-raised",
            "TypeError",
            "answer",
            true,
        ),
        (
            "answer-raised-bare",
            in_answer("raise", "netkit.errors.Unreachable: no route"),
            "wrong-logic",
            "answer-raised",
            "netkit.errors.Unreachable",
            "answer",
            true,
        ),
        (
            "raise-in-a-library-is-not-the-answers",
            in_library(
                "raise RuntimeError(\"the table is sealed\")",
                "RuntimeError: the table is sealed",
            ),
            "unsorted",
            "unread-type",
            "RuntimeError",
            "library",
            true,
        ),
        (
            "outside-answer-key",
            in_test("first = result['count']", "KeyError: 'count'"),
            "wrong-logic",
            "outside-answer",
            "KeyError",
            "test",
            false,
        ),
        (
            "outside-answer-signature",
            in_test(
                "result = task_func(rows, wide=True)",
                "TypeError: task_func() got an unexpected keyword argument 'wide'",
            ),
            "wrong-logic",
            "outside-answer",
            "TypeError",
            "test",
            false,
        ),
        (
            "outside-answer-attribute",
            in_test(
                "title = result.get_title()",
                "AttributeError: 'Frame' object has no attribute 'get_title'",
            ),
            "wrong-logic",
            "outside-answer",
            "AttributeError",
            "test",
            false,
        ),
        (
            "test-double",
            in_answer(
                "first = reply.rows[0]",
                "TypeError: 'Mock' object is not subscriptable",
            ),
            "environment",
            "test-double",
            "TypeError",
            "answer",
            true,
        ),
        (
            "test-double-in-library",
            block(
                &[
                    test_frame(),
                    answer_frame("rows = json.loads(reply.text)"),
                    frame(STDLIB, 339, "loads", "raise TypeError(message)"),
                ],
                "TypeError: the rows must be a str or bytes, not MagicMock",
            ),
            "environment",
            "test-double",
            "TypeError",
            "library",
            true,
        ),
        (
            "double-raised",
            double_raised,
            "wrong-logic",
            "double-raised",
            "netkit.errors.Unreachable",
            "test",
            true,
        ),
        (
            "none-value-attribute",
            in_answer(
                "name = found.group(1)",
                "AttributeError: 'NoneType' object has no attribute 'group'",
            ),
            "wrong-logic",
            "none-value",
            "AttributeError",
            "answer",
            true,
        ),
        (
            "none-value-before-signature",
            in_answer(
                "empty = type(found)(rows)",
                "TypeError: NoneType takes no arguments",
            ),
            "wrong-logic",
            "none-value",
            "TypeError",
            "answer",
            true,
        ),
        (
            "signature-keyword",
            in_answer(
                "table = tablekit.build(rows, wide=True)",
                "TypeError: build() got an unexpected keyword argument 'wide'",
            ),
            "wrong-library-call",
            "signature",
            "TypeError",
            "answer",
            true,
        ),
        (
            "signature-count",
            in_answer(
                "table = tablekit.build(rows, 3, 4)",
                "TypeError: build() takes 2 positional arguments but 3 were given",
            ),
            "wrong-library-call",
            "signature",
            "TypeError",
            "answer",
            true,
        ),
        (
            "signature-as-attribute-error",
            in_library(
                "raise AttributeError(message)",
                "AttributeError: Cell.set() got an unexpected keyword argument 'font_size'",
            ),
            "wrong-library-call",
            "signature",
            "AttributeError",
            "library",
            true,
        ),
        (
            "attribute-of-module",
            in_answer(
                "table = tablekit.make_table(rows)",
                "AttributeError: module 'tablekit' has no attribute 'make_table'",
            ),
            "wrong-library-call",
            "attribute-of-module",
            "AttributeError",
            "answer",
            true,
        ),
        (
            "attribute-of-type",
            in_answer(
                "table = tablekit.Frame.from_rows(rows)",
                "AttributeError: type object 'Frame' has no attribute 'from_rows'",
            ),
            "wrong-library-call",
            "attribute-of-type",
            "AttributeError",
            "answer",
            true,
        ),
        (
            "attribute-of-value",
            in_answer(
                "text = raw.encode('utf-8')",
                "AttributeError: 'bytes' object has no attribute 'encode'",
            ),
            "unsorted",
            "attribute-of-value",
            "AttributeError",
            "answer",
            true,
        ),
        (
            "attribute-of-object",
            in_answer(
                "table.append_row(row)",
                "AttributeError: 'Frame' object has no attribute 'append_row'",
            ),
            "wrong-library-call",
            "attribute-of-object",
            "AttributeError",
            "answer",
            true,
        ),
        (
            "attribute-unread",
            in_library(
                "raise AttributeError(message)",
                "AttributeError: Can only use the .cells accessor with a sealed table",
            ),
            "unsorted",
            "attribute-unread",
            "AttributeError",
            "library",
            true,
        ),
        (
            "value-type",
            in_answer(
                "total = count + label",
                "TypeError: unsupported operand type(s) for +: 'int' and 'str'",
            ),
            "wrong-logic",
            "value-type",
            "TypeError",
            "answer",
            true,
        ),
        (
            "operator-form-in-a-library",
            in_library(
                "width = left + right",
                "TypeError: unsupported operand type(s) for +: 'int' and 'str'",
            ),
            "unsorted",
            "argument-type",
            "TypeError",
            "library",
            true,
        ),
        (
            "argument-type-of-a-frameless-callee",
            in_answer(
                "digest = sums.of(text)",
                "TypeError: the text must be bytes before it is summed",
            ),
            "unsorted",
            "argument-type",
            "TypeError",
            "answer",
            true,
        ),
        (
            "argument-type-in-a-library",
            in_library(
                "raise TypeError(message)",
                "TypeError: rows must be a list of lists, 'str' was passed",
            ),
            "unsorted",
            "argument-type",
            "TypeError",
            "library",
            true,
        ),
        (
            "name-undefined",
            in_answer(
                "stamp = datetime.now()",
                "NameError: name 'datetime' is not defined",
            ),
            "wrong-logic",
            "name-undefined",
            "NameError",
            "answer",
            true,
        ),
        (
            "name-unbound",
            in_answer(
                "return table",
                "UnboundLocalError: local variable 'table' referenced before assignment",
            ),
            "wrong-logic",
            "name-undefined",
            "UnboundLocalError",
            "answer",
            true,
        ),
        (
            "value-in-library",
            in_library(
                "raise ValueError(message)",
                "ValueError: the table takes 2 columns and 3 were handed to it",
            ),
            "wrong-logic",
            "value-in-library",
            "ValueError",
            "library",
            true,
        ),
        (
            "value-in-answer",
            in_answer("first = rows[0]", "IndexError: list index out of range"),
            "wrong-logic",
            "value-in-answer",
            "IndexError",
            "answer",
            true,
        ),
        (
            "a-librarys-own-type",
            in_library(
                "raise errors.ValueError(message)",
                "tablekit.errors.ValueError: the table holds no column",
            ),
            "unsorted",
            "unread-type",
            "tablekit.errors.ValueError",
            "library",
            true,
        ),
        (
            "lookup-error-alone",
            in_library("raise LookupError(missing)", "LookupError: "),
            "unsorted",
            "unread-type",
            "LookupError",
            "library",
            true,
        ),
    ];
    let records: Vec<Value> = cases
        .iter()
        .map(|(name, text, ..)| failed(name, std::slice::from_ref(text)))
        .collect();
    let answer = sort("rows", &records);
    for (name, _, class, rule, kind, raised_in, in_answer) in &cases {
        let line = answer.task(name);
        assert_sorted(line, class, rule);
        assert_eq!(line["type"], *kind, "{line}");
        assert_eq!(line["raised_in"], *raised_in, "{line}");
        assert_eq!(line["in_answer"], *in_answer, "{line}");
        assert_eq!(line["combined"], "one");
        assert_eq!(line["tracebacks"], 1);
    }
}

/// **Every signature form and every operator form of the Spec's lists is
/// read**, each in one of Python's own messages: a signature form is a
/// wrong library call wherever the answer stood on the stack, and an
/// operator form in the answer's own frame is wrong logic.
///
/// Perturbations: drop one form from either list, each of the thirty-four
/// in turn. Each fails here. Watched under each.
#[test]
fn every_form_of_the_two_lists_is_read() {
    let signature = [
        "build() got an unexpected keyword argument 'wide'",
        "build() got multiple values for argument 'rows'",
        "build() got multiple values for keyword argument 'rows'",
        "build() missing 1 required positional argument: 'rows'",
        "build() missing 1 required keyword-only argument: 'wide'",
        "build() takes 1 positional argument but 2 were given",
        "build() takes 2 positional arguments but 3 were given",
        "Frame() takes no arguments",
        "build() takes no keyword arguments",
        "build() takes exactly one argument (2 given)",
        "build() takes at most 2 arguments (3 given)",
        "build() takes at least 1 positional argument (0 given)",
        "'wide' is an invalid keyword argument for build()",
        "unbound method Frame.seal() needs an argument",
        "missing a required argument: 'rows'",
        "too many positional arguments",
        "build expected 1 argument, got 2",
        "build expected at most 2 arguments, got 3",
    ];
    let operator = [
        "unsupported operand type(s) for -: 'str' and 'int'",
        "'int' object is not subscriptable",
        "'int' object is not iterable",
        "'list' object is not callable",
        "'list' object is not an iterator",
        "cannot unpack non-iterable int object",
        "object of type 'int' has no len()",
        "'<' not supported between instances of 'str' and 'int'",
        "list indices must be integers or slices, not str",
        "'float' object cannot be interpreted as an integer",
        "can only concatenate str (not \"int\") to str",
        "unhashable type: 'list'",
        "'tuple' object does not support item assignment",
        "'tuple' object does not support item deletion",
        "can't multiply sequence by non-int of type 'float'",
        "bad operand type for unary -: 'str'",
    ];
    let mut records = Vec::new();
    for (i, message) in signature.iter().enumerate() {
        records.push(failed(
            &format!("S/{i}"),
            &[in_answer(
                "table = tablekit.build(rows)",
                &format!("TypeError: {message}"),
            )],
        ));
    }
    for (i, message) in operator.iter().enumerate() {
        records.push(failed(
            &format!("O/{i}"),
            &[in_answer(
                "total = left - right",
                &format!("TypeError: {message}"),
            )],
        ));
    }
    let answer = sort("forms", &records);
    for i in 0..signature.len() {
        assert_sorted(
            answer.task(&format!("S/{i}")),
            "wrong-library-call",
            "signature",
        );
    }
    for i in 0..operator.len() {
        assert_sorted(answer.task(&format!("O/{i}")), "wrong-logic", "value-type");
    }
}

/// **Every type of the three closed lists is read by its row**, and a type
/// beside them is not: each of the operating system's types is
/// `environment` whatever raised it, each value type is wrong logic, and an
/// attribute asked of each of the language's value types is not sorted.
///
/// Perturbations: drop one type from any of the three lists, each of the
/// forty-four in turn. Each fails here. Watched under each.
#[test]
fn every_type_of_the_three_lists_is_read() {
    let os = [
        "OSError",
        "IOError",
        "EnvironmentError",
        "FileNotFoundError",
        "FileExistsError",
        "NotADirectoryError",
        "IsADirectoryError",
        "PermissionError",
        "BlockingIOError",
        "ChildProcessError",
        "ConnectionError",
        "BrokenPipeError",
        "ConnectionAbortedError",
        "ConnectionRefusedError",
        "ConnectionResetError",
        "InterruptedError",
        "ProcessLookupError",
        "TimeoutError",
    ];
    let value = [
        "ValueError",
        "KeyError",
        "IndexError",
        "ZeroDivisionError",
        "OverflowError",
        "ArithmeticError",
        "FloatingPointError",
        "UnicodeError",
        "UnicodeDecodeError",
        "UnicodeEncodeError",
        "UnicodeTranslateError",
        "StopIteration",
        "RecursionError",
    ];
    let builtins = [
        "str",
        "bytes",
        "bytearray",
        "int",
        "float",
        "complex",
        "bool",
        "list",
        "tuple",
        "dict",
        "set",
        "frozenset",
        "range",
    ];
    let mut records = Vec::new();
    for name in builtins {
        records.push(failed(
            &format!("of/{name}"),
            &[in_answer(
                "width = cell.width()",
                &format!("AttributeError: '{name}' object has no attribute 'width'"),
            )],
        ));
    }
    for kind in os.iter().chain(&value) {
        records.push(failed(
            kind,
            &[in_library(
                "return step(rows)",
                &format!("{kind}: the step refused"),
            )],
        ));
    }
    records.push(failed(
        "SystemError",
        &[in_library(
            "return step(rows)",
            "SystemError: the step refused",
        )],
    ));
    let answer = sort("types", &records);
    for kind in os {
        assert_sorted(answer.task(kind), "environment", "os-error");
    }
    for kind in value {
        assert_sorted(answer.task(kind), "wrong-logic", "value-in-library");
    }
    for name in builtins {
        assert_sorted(
            answer.task(&format!("of/{name}")),
            "unsorted",
            "attribute-of-value",
        );
    }
    assert_sorted(answer.task("SystemError"), "unsorted", "unread-type");
}

/// **The block read is the first failure the answer met**: where the block
/// before the one read opens in the answer's frame, the answer caught that
/// exception and raised the next while it handled it, so the earlier block
/// is read. A library that says its own exception again, and a test that
/// does, are read at their last block.
///
/// Perturbations: read the last block always; read the first block always;
/// walk back over a block that opens in a library's frame; read whether the
/// answer stood on the stack from the last block alone. Each fails here.
/// Watched under each.
#[test]
fn the_block_read_is_the_first_failure_the_answer_met() {
    // The answer caught a library's signature error and raised its own.
    let caught = format!(
        "{}\n{DURING}\n\n{}",
        block(
            &[
                answer_frame("table = tablekit.build(rows, wide=True)"),
                library_frame("cells = Cells(wide=wide)"),
            ],
            "TypeError: Cells.__init__() got an unexpected keyword argument 'wide'",
        ),
        in_answer(
            "raise ValueError(f\"could not build: {error}\")",
            "ValueError: could not build: Cells.__init__() got an unexpected keyword argument 'wide'",
        ),
    );
    // A library said its own exception again: both blocks are the library's.
    let library_chain = format!(
        "{}\n{CAUSE}\n\n{}",
        block(
            &[library_frame("return self.index[key]")],
            "KeyError: 'count'"
        ),
        in_library("raise KeyError(key) from error", "KeyError: 'count'"),
    );
    // The test tried again inside its own handler.
    let test_chain = format!(
        "{}\n{DURING}\n\n{}",
        in_test("self.assertEqual(result, 3)", "AssertionError: 2 != 3"),
        in_test("first = result['count']", "KeyError: 'count'"),
    );
    // A library's chain, caught by the answer, which raised its own: the
    // block read is the library's last word, not its first and not the
    // answer's.
    let three = format!(
        "{}\n{CAUSE}\n\n{}\n{DURING}\n\n{}",
        block(
            &[library_frame("return self.index[key]")],
            "KeyError: 'count'"
        ),
        block(
            &[
                answer_frame("column = table.column('count')"),
                library_frame("raise errors.NoColumn(key) from error"),
            ],
            "tablekit.errors.NoColumn: count",
        ),
        in_answer(
            "raise ValueError(\"no such column\")",
            "ValueError: no such column",
        ),
    );
    // The answer raised its own after the test's planted fault.
    let planted = format!(
        "{}\n{DURING}\n\n{}",
        block(
            &[
                answer_frame("reply = fetch(url)"),
                frame(DOUBLE, 1173, "_execute_mock_call", "raise effect"),
            ],
            "netkit.errors.Unreachable: no route",
        ),
        in_answer(
            "raise RuntimeError(f\"fetch failed: {error}\")",
            "RuntimeError: fetch failed: no route",
        ),
    );
    // The block read opens in the answer's frame, and the last block shows
    // no frame of the answer: the answer stood on the stack all the same.
    let earlier = format!(
        "{}\n{DURING}\n\n{}",
        block(
            &[
                answer_frame("table = tablekit.build(rows, wide=True)"),
                library_frame("cells = Cells(wide=wide)"),
            ],
            "TypeError: Cells.__init__() got an unexpected keyword argument 'wide'",
        ),
        block(
            &[
                frame(SOLUTION, 61, "test_rows_are_counted", "table.close()",),
                library_frame("raise RuntimeError(\"the table is sealed\")"),
            ],
            "RuntimeError: the table is sealed",
        ),
    );
    let answer = sort(
        "chains",
        &[
            failed("earlier", &[earlier]),
            failed("caught", &[caught]),
            failed("library", &[library_chain]),
            failed("test", &[test_chain]),
            failed("three", &[three]),
            failed("planted", &[planted]),
        ],
    );
    let caught = answer.task("caught");
    assert_sorted(caught, "wrong-library-call", "signature");
    assert_eq!(caught["type"], "TypeError");
    assert_eq!(caught["raised_in"], "library");
    assert_eq!(caught["in_answer"], true);

    let earlier = answer.task("earlier");
    assert_sorted(earlier, "wrong-library-call", "signature");
    assert_eq!(earlier["in_answer"], true);

    let library = answer.task("library");
    assert_sorted(library, "wrong-logic", "value-in-library");
    assert_eq!(library["in_answer"], true);

    let test = answer.task("test");
    assert_sorted(test, "wrong-logic", "outside-answer");
    assert_eq!(test["type"], "KeyError");

    let three = answer.task("three");
    assert_sorted(three, "unsorted", "unread-type");
    assert_eq!(three["type"], "tablekit.errors.NoColumn");

    let planted = answer.task("planted");
    assert_sorted(planted, "wrong-logic", "double-raised");
    assert_eq!(planted["raised_in"], "test");
    assert_eq!(planted["in_answer"], true);
}

/// **A frame of the one file is the test's by its name, or by standing
/// below a test**: the record's least test line is taken over all of its
/// tracebacks, a helper below it is the test's, and a helper above every
/// failing test is read as the answer's, the limit the Spec states. A
/// comprehension takes the kind of the frame that holds it, and the
/// standard library's test package is the test's.
///
/// Perturbations: read every function that is no test by name as the
/// answer's; take the least test line from the traceback alone; read a
/// comprehension as the answer's always; read the test package as a
/// library; read each of the five test functions named as the answer's, in
/// turn; read a frame of the runner's program as a library's; read a frame
/// of its call as a library's. Each fails here. Watched under each.
#[test]
fn a_frame_of_the_one_file_is_the_tests_by_name_or_by_line() {
    let helper = |line: u64, test_line: u64| {
        block(
            &[
                frame(
                    SOLUTION,
                    test_line,
                    "test_columns",
                    "self.verify_columns(result)",
                ),
                frame(SOLUTION, line, "verify_columns", "names = result['names']"),
            ],
            "KeyError: 'names'",
        )
    };
    let other_test = |line: u64| {
        block(
            &[frame(
                SOLUTION,
                line,
                "test_empty",
                "self.assertEqual(result, [])",
            )],
            "AssertionError: None != []",
        )
    };
    let comprehension = |holder: String, kind: &str| {
        block(
            &[
                holder,
                frame(SOLUTION, 14, kind, "[row[2] for row in rows]"),
            ],
            "IndexError: list index out of range",
        )
    };
    // Each function that is the test's by its name alone: no other frame
    // of its record says where the tests begin.
    const NAMED: [&str; 5] = ["setUp", "tearDown", "setUpClass", "tearDownClass", "check"];
    let mut records: Vec<Value> = NAMED
        .iter()
        .map(|name| {
            failed(
                &format!("named/{name}"),
                &[block(
                    &[frame(SOLUTION, 30, name, "rows = load()['rows']")],
                    "KeyError: 'rows'",
                )],
            )
        })
        .collect();
    records.extend([
        // The helper stands below its test: the test's.
        failed("below", &[helper(80, 60)]),
        // The helper stands above every failing test: read as the answer's.
        failed("above", &[helper(50, 60)]),
        // Above its own test and below another traceback's: the test's.
        failed("between", &[helper(50, 60), other_test(45)]),
        failed(
            "listcomp-in-test",
            &[comprehension(
                frame(
                    SOLUTION,
                    61,
                    "test_columns",
                    "third = [row[2] for row in result]",
                ),
                "<listcomp>",
            )],
        ),
        failed(
            "genexpr-in-answer",
            &[block(
                &[
                    test_frame(),
                    answer_frame("return sum(row[2] for row in rows)"),
                    frame(
                        SOLUTION,
                        12,
                        "<genexpr>",
                        "return sum(row[2] for row in rows)",
                    ),
                ],
                "IndexError: list index out of range",
            )],
        ),
        failed(
            "lambda-under-a-library",
            &[block(
                &[
                    test_frame(),
                    answer_frame("table = tablekit.build(rows, key=lambda row: row[2])"),
                    library_frame("keys = [key(row) for row in rows]"),
                    frame(
                        SOLUTION,
                        12,
                        "<lambda>",
                        "table = tablekit.build(rows, key=lambda row: row[2])",
                    ),
                ],
                "IndexError: list index out of range",
            )],
        ),
        failed(
            "test-package",
            &[block(
                &[
                    frame(
                        SOLUTION,
                        61,
                        "test_columns",
                        "self.assertAlmostEqual(result, 0.5)",
                    ),
                    frame(
                        "PYTHON/lib/python3.10/unittest/case.py",
                        876,
                        "assertAlmostEqual",
                        "diff = abs(first - second)",
                    ),
                ],
                "TypeError: unsupported operand type(s) for -: 'str' and 'float'",
            )],
        ),
        // The shape of a benchmark whose tests are one `check` function,
        // run from the runner's frames.
        failed(
            "check-then-answer",
            &[block(
                &[
                    frame(
                        RUNNER,
                        20,
                        "<module>",
                        "exec(compile(call, \"<call>\", \"exec\"), module)",
                    ),
                    "  File \"<call>\", line 1, in <module>\n".to_string(),
                    frame(SOLUTION, 40, "check", "assert candidate([1, 2]) == 3"),
                    frame(SOLUTION, 5, "add_all", "return math.fsum(values, 0)"),
                ],
                "TypeError: math.fsum() takes exactly one argument (2 given)",
            )],
        ),
        // A frame of the runner's under the test's: no library's.
        failed(
            "runner-frame-last",
            &[block(
                &[
                    frame(SOLUTION, 40, "check", "assert candidate([1, 2]) == 3"),
                    frame(SOLUTION, 5, "add_all", "return report(values)"),
                    frame(RUNNER, 31, "report", "return len(values) + label"),
                ],
                "TypeError: unsupported operand type(s) for +: 'int' and 'str'",
            )],
        ),
        failed(
            "call-frame-last",
            &[block(
                &[
                    frame(SOLUTION, 40, "check", "assert candidate([1, 2]) == 3"),
                    frame(SOLUTION, 5, "add_all", "return report(values)"),
                    "  File \"<call>\", line 3, in report\n".to_string(),
                ],
                "TypeError: unsupported operand type(s) for +: 'int' and 'str'",
            )],
        ),
        failed(
            "check-alone",
            &[block(
                &[
                    frame(
                        RUNNER,
                        20,
                        "<module>",
                        "exec(compile(call, \"<call>\", \"exec\"), module)",
                    ),
                    "  File \"<call>\", line 1, in <module>\n".to_string(),
                    frame(SOLUTION, 40, "check", "assert candidate([1, 2]) == 3"),
                ],
                "AssertionError",
            )],
        ),
    ]);
    let answer = sort("kinds", &records);
    let below = answer.task("below");
    assert_sorted(below, "wrong-logic", "outside-answer");
    assert_eq!(below["raised_in"], "test");
    assert_eq!(below["in_answer"], false);

    let above = answer.task("above");
    assert_sorted(above, "wrong-logic", "value-in-answer");
    assert_eq!(above["raised_in"], "answer");

    let between = answer.task("between");
    assert_eq!(between["classes"], json!({"wrong-logic": 2}));
    assert_sorted(between, "wrong-logic", "outside-answer");

    let listcomp = answer.task("listcomp-in-test");
    assert_sorted(listcomp, "wrong-logic", "outside-answer");
    assert_eq!(listcomp["raised_in"], "test");

    let genexpr = answer.task("genexpr-in-answer");
    assert_sorted(genexpr, "wrong-logic", "value-in-answer");
    assert_eq!(genexpr["raised_in"], "answer");

    let lambda = answer.task("lambda-under-a-library");
    assert_sorted(lambda, "wrong-logic", "value-in-answer");
    assert_eq!(lambda["raised_in"], "answer");

    let package = answer.task("test-package");
    assert_sorted(package, "wrong-logic", "outside-answer");
    assert_eq!(package["raised_in"], "test");
    assert_eq!(package["in_answer"], false);

    let check = answer.task("check-then-answer");
    assert_sorted(check, "wrong-library-call", "signature");
    assert_eq!(check["raised_in"], "answer");
    assert_eq!(check["in_answer"], true);

    for name in NAMED {
        let line = answer.task(&format!("named/{name}"));
        assert_sorted(line, "wrong-logic", "outside-answer");
        assert_eq!(line["raised_in"], "test");
    }

    let runner = answer.task("runner-frame-last");
    assert_sorted(runner, "wrong-logic", "value-type");
    assert_eq!(runner["raised_in"], "runner");

    let call = answer.task("call-frame-last");
    assert_sorted(call, "wrong-logic", "value-type");
    assert_eq!(call["raised_in"], "runner");

    let alone = answer.task("check-alone");
    assert_sorted(alone, "wrong-logic", "assertion");
    assert_eq!(alone["raised_in"], "test");
    assert_eq!(alone["in_answer"], false);
}

/// **The runner's own word sorts nothing**: a traceback with no frame of
/// the one file in its last block is passed over, so it is neither counted
/// nor a class, and a task that holds it alone, or none at all, is
/// `unsorted` by `no-traceback`.
///
/// Perturbations: read every traceback; refuse a task with no traceback
/// read. Each fails here. Watched under each.
#[test]
fn the_runners_own_word_sorts_nothing() {
    let answer = sort(
        "runner",
        &[
            failed(
                "with-a-test",
                &[
                    in_answer(
                        "table = tablekit.build(rows, wide=True)",
                        "TypeError: build() got an unexpected keyword argument 'wide'",
                    ),
                    runner_word(),
                ],
            ),
            failed("runner-alone", &[runner_word()]),
            failed("none", &[]),
        ],
    );
    let with = answer.task("with-a-test");
    assert_sorted(with, "wrong-library-call", "signature");
    assert_eq!(with["combined"], "one");
    assert_eq!(with["tracebacks"], 1);
    assert_eq!(with["classes"], json!({"wrong-library-call": 1}));
    for task in ["runner-alone", "none"] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "no-traceback");
        assert_eq!(line["combined"], "none");
        for absent in ["type", "raised_in", "in_answer", "tracebacks", "classes"] {
            assert!(line.get(absent).is_none(), "{absent} in {line}");
        }
    }
    assert_eq!(answer.of("total")[0]["tracebacks"], 1);
}

/// **The grammar is Python's, and a text outside it is not guessed at.** A
/// message that spans lines is read at its first line, whatever its later
/// lines hold; Python 3.11's marks under a source line are passed over and
/// the source line stays the first; a repeated-line note is passed over; a
/// frame with no function is read; a dotted type is carried whole. A text
/// that opens otherwise, ends before its exception line, or names no type
/// is `traceback-unread`, and a cut text is `traceback-cut` even where
/// what is left parses.
///
/// Perturbations: read the last line of the text as the exception line;
/// take a mark line as the source line; refuse the repeated-line note;
/// refuse a frame with no function; read a text that opens with no header;
/// parse a cut text; end a block at any chain line, the lines around it
/// not asked for; take any line as an exception line. Each fails here.
/// Watched under each.
#[test]
fn the_grammar_is_pythons_and_a_text_outside_it_is_not_guessed_at() {
    let spans_lines = format!(
        "{}\nFirst differing element 0:\n2\n3\n\n{DURING}\nTypeError: not the exception line\n",
        in_test(
            "self.assertEqual(result, [3])",
            "AssertionError: Lists differ: [2] != [3]"
        )
    );
    let marks = format!(
        "{HEAD}\n{}  File \"{SOLUTION}\", line 12, in task_func\n    raise ValueError(\"rows must not be empty\")\n    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\nValueError: rows must not be empty\n",
        test_frame()
    );
    let repeated = format!(
        "{HEAD}\n{}{}  [Previous line repeated 996 more times]\nRecursionError: maximum recursion depth exceeded\n",
        test_frame(),
        frame(SOLUTION, 12, "task_func", "return task_func(rows)")
    );
    let no_function = format!(
        "{HEAD}\n{}{}  File \"<unknown>\", line 1\n    {{'a': 1,\n            ^\nSyntaxError: '{{' was never closed\n",
        test_frame(),
        answer_frame("return ast.literal_eval(text)")
    );
    let cut = in_test("self.assertEqual(result, 3)", "AssertionError: 2 != 3");
    let mut cut_record = failed("cut", std::slice::from_ref(&cut));
    cut_record["tracebacks"][0]["cut_bytes"] = json!(40);
    let answer = sort(
        "grammar",
        &[
            failed("spans-lines", &[spans_lines]),
            failed("marks", &[marks]),
            failed("repeated", &[repeated]),
            failed("no-function", &[no_function]),
            failed(
                "no-header",
                &[format!(
                    "{}ValueError: rows must not be empty\n",
                    answer_frame("raise ValueError()")
                )],
            ),
            failed("no-exception", &[format!("{HEAD}\n{}", test_frame())]),
            failed(
                "no-type",
                &[format!(
                    "{HEAD}\n{}a line that names no type\n",
                    test_frame()
                )],
            ),
            failed("empty", &[String::new()]),
            cut_record,
        ],
    );
    let spans = answer.task("spans-lines");
    assert_sorted(spans, "wrong-logic", "assertion");
    assert_eq!(spans["type"], "AssertionError");

    assert_sorted(answer.task("marks"), "wrong-logic", "answer-raised");

    let repeated = answer.task("repeated");
    assert_sorted(repeated, "wrong-logic", "value-in-answer");
    assert_eq!(repeated["type"], "RecursionError");

    let no_function = answer.task("no-function");
    assert_sorted(no_function, "unsorted", "unread-type");
    assert_eq!(no_function["type"], "SyntaxError");
    assert_eq!(no_function["raised_in"], "library");
    assert_eq!(no_function["in_answer"], true);

    for task in ["no-header", "no-exception", "no-type", "empty"] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "traceback-unread");
        assert_eq!(line["combined"], "one");
        assert_eq!(line["tracebacks"], 1);
        assert!(line.get("type").is_none(), "{line}");
    }
    let cut = answer.task("cut");
    assert_sorted(cut, "unsorted", "traceback-cut");
    assert!(cut.get("type").is_none(), "{cut}");
}

/// **A task with several tracebacks takes one class, by the combining
/// order**: a wrong library call only where every traceback read is one,
/// and otherwise the first of limit, wrong logic, environment and unsorted
/// that any holds. The row is that of the first traceback of the class in
/// the record's order, `combined` says which combining row gave it, and
/// `classes` counts every traceback read, so the other order can be
/// counted from the answer.
///
/// Perturbations: put a wrong library call first in the order; put
/// environment before wrong logic; put unsorted before environment; put
/// wrong logic before a limit; take the row of the last traceback of the
/// class; say `agreed` of every task with several; count a class once
/// however many tracebacks hold it. Each fails here. Watched under each.
#[test]
fn several_tracebacks_take_one_class_by_the_combining_order() {
    let call = || {
        in_answer(
            "table = tablekit.build(rows, wide=True)",
            "TypeError: build() got an unexpected keyword argument 'wide'",
        )
    };
    let call_by_name = || {
        in_answer(
            "table = tablekit.make_table(rows)",
            "AttributeError: module 'tablekit' has no attribute 'make_table'",
        )
    };
    let logic = || in_test("self.assertEqual(result, 3)", "AssertionError: 2 != 3");
    let logic_by_key = || in_answer("first = rows['count']", "KeyError: 'count'");
    let environment = || {
        in_answer(
            "with open(path) as handle:",
            "FileNotFoundError: [Errno 2] No such file or directory: 'rows.csv'",
        )
    };
    let unsorted = || {
        in_library(
            "raise errors.Sealed(name)",
            "tablekit.errors.Sealed: the table is sealed",
        )
    };
    let limit = || in_library("cells = [0] * width", "MemoryError");
    let answer = sort(
        "combined",
        &[
            failed("agreed", &[call_by_name(), call(), call()]),
            failed("call-and-logic", &[call(), call(), logic_by_key(), logic()]),
            failed("call-and-environment", &[call(), environment()]),
            failed("call-and-unsorted", &[call(), unsorted()]),
            failed("unsorted-and-environment", &[unsorted(), environment()]),
            failed("environment-and-logic", &[environment(), logic()]),
            failed("logic-and-limit", &[logic(), limit()]),
            failed(
                "all-five",
                &[call(), unsorted(), environment(), logic(), limit()],
            ),
        ],
    );
    let agreed = answer.task("agreed");
    assert_sorted(agreed, "wrong-library-call", "attribute-of-module");
    assert_eq!(agreed["combined"], "agreed");
    assert_eq!(agreed["tracebacks"], 3);
    assert_eq!(agreed["classes"], json!({"wrong-library-call": 3}));

    let mixed = answer.task("call-and-logic");
    assert_sorted(mixed, "wrong-logic", "value-in-answer");
    assert_eq!(mixed["combined"], "precedence");
    assert_eq!(mixed["type"], "KeyError");
    assert_eq!(mixed["tracebacks"], 4);
    assert_eq!(
        mixed["classes"],
        json!({"wrong-library-call": 2, "wrong-logic": 2})
    );

    for (task, class, rule) in [
        ("call-and-environment", "environment", "os-error"),
        ("call-and-unsorted", "unsorted", "unread-type"),
        ("unsorted-and-environment", "environment", "os-error"),
        ("environment-and-logic", "wrong-logic", "assertion"),
        ("logic-and-limit", "limit", "memory"),
        ("all-five", "limit", "memory"),
    ] {
        let line = answer.task(task);
        assert_sorted(line, class, rule);
        assert_eq!(line["combined"], "precedence", "{line}");
    }
    let classes: Vec<(&str, u64)> = answer
        .of("class")
        .iter()
        .map(|l| (l["class"].as_str().unwrap(), l["tasks"].as_u64().unwrap()))
        .collect();
    assert_eq!(
        classes,
        [
            ("wrong-library-call", 1),
            ("wrong-logic", 2),
            ("malformed", 0),
            ("environment", 2),
            ("limit", 2),
            ("unsorted", 1),
        ]
    );
    let signature = answer
        .of("rule")
        .into_iter()
        .find(|l| l["rule"] == "signature")
        .unwrap();
    assert_eq!(
        (
            signature["tasks"].as_u64(),
            signature["tracebacks"].as_u64()
        ),
        (Some(0), Some(7)),
        "a row counts the tracebacks it sorted beside the tasks that name it"
    );
}

/// **No line carries text of the run, `base` is not sorted, and
/// `reply_reason` is carried**: a marker written into the message, the
/// source line, a path, the function, the standard output, the standard
/// error and `base` is in no line of the answer; a `base` that would sort
/// another way changes no member; and the record's `reply_reason` stands
/// on its line where it is a string and is absent where it is `null`.
///
/// Perturbations: carry the message on the line; carry the raising frame's
/// path; sort `base` where it stands; carry a `null` `reply_reason`. Each
/// fails here. Watched under each.
#[test]
fn no_line_carries_text_of_the_run_and_base_is_not_sorted() {
    const MARKER: &str = "PRIVATE-MARKER";
    let text = block(
        &[
            frame(
                SOLUTION,
                60,
                "test_rows_are_counted",
                &format!("result = task_func('{MARKER}')"),
            ),
            frame(
                SOLUTION,
                12,
                "task_func",
                &format!("table = tablekit.build(rows)  # {MARKER}"),
            ),
            frame(
                &format!("ENV/lib/python3.10/site-packages/{MARKER}/frame.py"),
                301,
                &format!("build_{MARKER}"),
                "cells = Cells(wide=wide)",
            ),
        ],
        &format!("TypeError: Cells.__init__() got an unexpected keyword argument '{MARKER}'"),
    );
    let mut with_base = failed("T/1", std::slice::from_ref(&text));
    with_base["stdout"]["text"] = json!(format!("FAILED test_rows_are_counted {MARKER}"));
    with_base["stderr"]["text"] = json!(MARKER);
    with_base["reply_reason"] = json!("stop_limit");
    with_base["base"] = json!({
        "status": "fail", "returncode": 3, "traceback_file_bytes": 0,
        "stdout": {"bytes": 0, "cut_bytes": 0, "text": MARKER},
        "stderr": {"bytes": 0, "cut_bytes": 0, "text": ""},
        "tracebacks": [traceback(&in_test("self.assertEqual(result, 3)", "AssertionError: 2 != 3"))],
    });
    let mut without = with_base.clone();
    without.as_object_mut().unwrap().remove("base");
    let plain = failed("T/2", &[text]);

    let answer = sort("carried", &[with_base, plain]);
    let out = String::from_utf8(answer.out.stdout.clone()).unwrap();
    assert!(!out.contains(MARKER), "{out}");
    let line = answer.task("T/1");
    assert_sorted(line, "wrong-library-call", "signature");
    assert_eq!(line["tracebacks"], 1);
    assert_eq!(line["reply_reason"], "stop_limit");
    assert!(answer.task("T/2").get("reply_reason").is_none());
    let members: Vec<&str> = line
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut expected = vec![
        "class",
        "classes",
        "combined",
        "in_answer",
        "line",
        "raised_in",
        "reply_reason",
        "rule",
        "status",
        "task_id",
        "tracebacks",
        "type",
    ];
    expected.sort_unstable();
    assert_eq!(members, expected, "the members a task line may carry");

    let alone = sort("carried-without-base", &[without]);
    assert_eq!(alone.task("T/1"), line, "`base` moves no member");
}
