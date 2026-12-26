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
/// a library's file, the standard library's, its test package's double, a
/// testing package a library ships, and the runner's program.
const SOLUTION: &str = "solution.py";
const LIBRARY: &str = "ENV/lib/python3.10/site-packages/tablekit/frame.py";
const STDLIB: &str = "PYTHON/lib/python3.10/json/decoder.py";
const DOUBLE: &str = "PYTHON/lib/python3.10/unittest/mock.py";
const TESTING: &str = "ENV/lib/python3.10/site-packages/tablekit/testing/asserts.py";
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

/// The class and the row under one combining order.
fn assert_under(order: &str, line: &Value, class: &str, rule: &str) {
    let sorted = &line[order];
    assert_eq!(
        (sorted["class"].as_str(), sorted["rule"].as_str()),
        (Some(class), Some(rule)),
        "{order}: {line}"
    );
}

/// The class and the row of a task the two orders do not part.
fn assert_sorted(line: &Value, class: &str, rule: &str) {
    assert_under("all", line, class, rule);
    assert_eq!(line["any"], line["all"], "{line}");
}

/// A `class` line's class and its two counts.
fn both(line: &Value) -> (&str, u64, u64) {
    let count = |order: &str| line["tasks"][order].as_u64().unwrap();
    (line["class"].as_str().unwrap(), count("all"), count("any"))
}

/// The whole table, as the Spec states it: each row and its class, in order.
const TABLE: [(&str, &str); 33] = [
    ("timeout", "limit"),
    ("no-reply", "malformed"),
    ("syntax", "malformed"),
    ("killed", "unsorted"),
    ("exit", "unsorted"),
    ("library-assertion", "unsorted"),
    ("assertion", "wrong-logic"),
    ("memory", "limit"),
    ("answer-raised", "wrong-logic"),
    ("os-error", "environment"),
    ("outside-answer", "wrong-logic"),
    ("test-double", "environment"),
    ("double-raised", "wrong-logic"),
    ("import-name", "wrong-library-call"),
    ("none-value", "wrong-logic"),
    ("own-name", "wrong-logic"),
    ("attribute-of-self", "unsorted"),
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
    ("two-failures", "unsorted"),
    ("no-traceback", "unsorted"),
    ("traceback-cut", "unsorted"),
    ("traceback-unread", "unsorted"),
];

/// **The answer is each task, each class, each row and a total, in that
/// order**, and its counts are the table's: one `rule` line for every row
/// of the Spec's tables with the class the Spec gives it, a row that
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
    expected.extend(["rule"; 33]);
    expected.push("total");
    assert_eq!(kinds, expected);

    let tasks: Vec<&str> = answer
        .of("task")
        .iter()
        .map(|l| l["task_id"].as_str().unwrap())
        .collect();
    assert_eq!(tasks, ["T/2", "T/1", "T/3"], "the file's order");

    let classes: Vec<(&str, u64, u64)> = answer.of("class").into_iter().map(both).collect();
    assert_eq!(
        classes,
        [
            ("wrong-library-call", 1, 1),
            ("wrong-logic", 1, 1),
            ("malformed", 0, 0),
            ("environment", 0, 0),
            ("limit", 1, 1),
            ("unsorted", 0, 0),
        ]
    );

    let rows: Vec<(&str, &str)> = answer
        .of("rule")
        .iter()
        .map(|l| (l["rule"].as_str().unwrap(), l["class"].as_str().unwrap()))
        .collect();
    assert_eq!(rows, TABLE);
    for line in answer.of("rule") {
        assert_eq!(line["tasks"]["any"], line["tasks"]["all"], "{line}");
        let counts = (line["tasks"]["all"].as_u64(), line["tracebacks"].as_u64());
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
    assert_eq!(total["table"], "2026-12-26");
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
    assert_eq!(answer.lines.len(), 6 + 33 + 1);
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
/// `ImportError` as `import-name`; drop the second of the two messages.
/// Each fails here. Watched under each.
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
    assert_eq!(first["all"]["type"], "ImportError");
    assert_eq!(first["all"]["raised_in"], "answer");
    assert_eq!(first["all"]["in_answer"], true);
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
/// refusal with status 0; take a `task_id` of `null` as a task of that
/// name; refuse a task named by a number; take a number that is no whole
/// number of 64 bits, written as the float it is read as; refuse a whole
/// number below zero; refuse one above the signed 64 bits. Each fails
/// here. Watched under each. A line that holds half of a surrogate pair is
/// no JSON and refuses the file.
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
            "null-task",
            with(&|l| l["task_id"] = Value::Null),
            "line 2: the line's `task_id` is neither a string nor a number",
        ),
        (
            "task-of-thirty-digits",
            good.to_string()
                .replace("\"T/1\"", "123456789012345678901234567890"),
            "line 2: the line's `task_id` is a number that is no whole number of 64 bits",
        ),
        (
            "task-of-a-fraction",
            with(&|l| l["task_id"] = json!(2.5)),
            "line 2: the line's `task_id` is a number that is no whole number of 64 bits",
        ),
        (
            "task-of-an-exponent",
            good.to_string().replace("\"T/1\"", "2e3"),
            "line 2: the line's `task_id` is a number that is no whole number of 64 bits",
        ),
        (
            "list-task",
            with(&|l| l["task_id"] = json!(["T/2"])),
            "line 2: the line's `task_id` is neither a string nor a number",
        ),
        (
            "half-a-surrogate",
            good.to_string()
                .replace("T/1", "T/2")
                .replace("\"text\":\"\"", "\"text\":\"\\udc80\""),
            "line 2: ",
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

    let numbered = |number: Value| {
        let mut line = record("T/1", "timeout", &[]);
        line["task_id"] = number;
        line
    };
    let answer = sort(
        "numbered",
        &[
            numbered(json!(7)),
            numbered(json!(-7)),
            numbered(json!(u64::MAX)),
        ],
    );
    for task in ["7", "-7", "18446744073709551615"] {
        assert_sorted(answer.task(task), "limit", "timeout");
    }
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
/// Perturbations, each of which fails here: try `os-error` before
/// `answer-raised`; try `signature` before `outside-answer`; try `value-type`
/// before `test-double`; drop `double-raised`; try `signature` before
/// `none-value`; read `signature` for a `TypeError` alone; read any
/// receiver as an object's; sort an operator form raised in a library as
/// `value-type`; drop the operator forms; sort `LookupError` as a value
/// type; match a type by its last part; read a `raise` in a library's frame
/// as the answer's; and drop, each in turn, `assertion`, `memory`,
/// `os-error`, `outside-answer`, `test-double`, `import-name`, `none-value`,
/// `signature`, `attribute-of-module`, `attribute-of-type` and
/// `name-undefined`, and read `value-in-library` as `value-in-answer`;
/// read `none-value` for a `TypeError` alone.
/// For `library-assertion`: drop it; read it where the answer did not stand
/// on the stack; read each of the three testing parts of a path as a
/// library's, in turn. Watched under each.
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
            "assertion-of-a-library-under-the-answer",
            in_library("assert width > 0, width", "AssertionError: 0"),
            "unsorted",
            "library-assertion",
            "AssertionError",
            "library",
            true,
        ),
        (
            "assertion-of-a-library-under-the-test",
            block(
                &[
                    frame(
                        SOLUTION,
                        61,
                        "test_rows_are_counted",
                        "tablekit.seal(result)",
                    ),
                    library_frame("assert table.open, table"),
                ],
                "AssertionError",
            ),
            "wrong-logic",
            "assertion",
            "AssertionError",
            "library",
            false,
        ),
        (
            "assertion-of-a-testing-package",
            block(
                &[
                    frame(
                        SOLUTION,
                        61,
                        "test_rows_are_counted",
                        "tablekit.testing.assert_same(result, wanted)",
                    ),
                    frame(TESTING, 88, "assert_same", "raise AssertionError(detail)"),
                ],
                "AssertionError: tables differ",
            ),
            "wrong-logic",
            "assertion",
            "AssertionError",
            "test",
            false,
        ),
        (
            "assertion-of-a-testing-package-under-the-answer",
            block(
                &[
                    test_frame(),
                    answer_frame("assert_same(table, rows)"),
                    frame(
                        "ENV/lib/python3.10/site-packages/tablekit/_testing/asserts.py",
                        88,
                        "assert_same",
                        "raise AssertionError(detail)",
                    ),
                ],
                "AssertionError: tables differ",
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
            "wrong-logic",
            "answer-raised",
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
        assert_eq!(line["all"]["type"], *kind, "{line}");
        assert_eq!(line["all"]["raised_in"], *raised_in, "{line}");
        assert_eq!(line["all"]["in_answer"], *in_answer, "{line}");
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

/// **The block read is the failure, and the answer's own word about a
/// failure is not**: where the last block is the answer's own `raise` and
/// the block before opens in the answer's frame, the answer caught that
/// exception and said its word, so the earlier block is read. Where the
/// last block is no `raise` of the answer's, the answer went on after what
/// it caught, a fallback, and the last block is read, but for the chain
/// `a_second_failure_does_not_hide_a_wrong_call` holds.
/// A library that says its own exception again, and a test that does, are
/// read at their last block, and so is an answer's `raise` while another
/// frame than its own held the exception.
///
/// Perturbations: read the last block always; read the first block always;
/// let the earlier reading stand whatever the last block's source line
/// is; from a `raise` in any frame; where the last block is the answer's
/// and no `raise`; over a block that opens in a library's frame; over a
/// block that opens in any frame. Each fails here. Watched under each.
#[test]
fn the_block_read_is_the_failure_and_not_the_answers_word_about_it() {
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
    // The answer caught a missing key and fell back on a call the library
    // does not hold: the call is the failure, the key is not.
    let fallback = format!(
        "{}\n{DURING}\n\n{}",
        block(&[answer_frame("return cache[key]")], "KeyError: 'count'"),
        in_answer(
            "return tablekit.fetch_row(key)",
            "AttributeError: module 'tablekit' has no attribute 'fetch_row'",
        ),
    );
    // A missing key handled, and then a plain fault in the handler.
    let guarded = format!(
        "{}\n{DURING}\n\n{}",
        block(&[answer_frame("return cache[key]")], "KeyError: 'count'"),
        in_answer("return rows[7]", "IndexError: list index out of range"),
    );
    // A missing file handled, and then a call the library does not hold.
    let handled_path = format!(
        "{}\n{DURING}\n\n{}",
        block(
            &[answer_frame("handle = open(path)")],
            "FileNotFoundError: [Errno 2] No such file or directory: 'rows.csv'"
        ),
        in_answer(
            "return tablekit.default_rows()",
            "AttributeError: module 'tablekit' has no attribute 'default_rows'",
        ),
    );
    // A library said its own exception again: both blocks are the library's.
    let library_chain = format!(
        "{}\n{CAUSE}\n\n{}",
        block(
            &[library_frame("return self.index[key]")],
            "KeyError: 'count'"
        ),
        in_library(
            "raise ValueError(key) from error",
            "ValueError: no column named count"
        ),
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
    // A library held an exception of its own and called the answer back,
    // which raised: the answer never caught the first.
    let called_back = format!(
        "{}\n{DURING}\n\n{}",
        block(
            &[library_frame("return self.index[key]")],
            "KeyError: 'count'"
        ),
        block(
            &[
                test_frame(),
                answer_frame("table = tablekit.build(rows, on_missing=refuse)"),
                library_frame("return on_missing(key)"),
                frame(
                    SOLUTION,
                    20,
                    "refuse",
                    "raise ValueError(f\"no column {key}\")"
                ),
            ],
            "ValueError: no column count",
        ),
    );
    // The answer caught a missing key and, in its handler, called a library
    // that refused a value by its own `raise`: the library's is the failure.
    let refused_in_handler = format!(
        "{}\n{DURING}\n\n{}",
        block(&[answer_frame("return cache[key]")], "KeyError: 'count'"),
        in_library(
            "raise ValueError(message)",
            "ValueError: the table takes 2 columns and 3 were handed to it",
        ),
    );
    // The test held an exception of its own and called the answer, which
    // raised.
    let test_held = format!(
        "{}\n{DURING}\n\n{}",
        in_test("first = result['count']", "KeyError: 'count'"),
        in_answer(
            "raise ValueError(\"rows must not be empty\")",
            "ValueError: rows must not be empty",
        ),
    );
    let answer = sort(
        "chains",
        &[
            failed("caught", &[caught]),
            failed("fallback", &[fallback]),
            failed("guarded", &[guarded]),
            failed("handled-path", &[handled_path]),
            failed("library", &[library_chain]),
            failed("test", &[test_chain]),
            failed("three", &[three]),
            failed("planted", &[planted]),
            failed("called-back", &[called_back]),
            failed("test-held", &[test_held]),
            failed("refused-in-handler", &[refused_in_handler]),
        ],
    );
    let caught = answer.task("caught");
    assert_sorted(caught, "wrong-library-call", "signature");
    assert_eq!(caught["all"]["type"], "TypeError");
    assert_eq!(caught["all"]["raised_in"], "library");
    assert_eq!(caught["all"]["in_answer"], true);

    let fallback = answer.task("fallback");
    assert_sorted(fallback, "wrong-library-call", "attribute-of-module");
    assert_eq!(fallback["all"]["type"], "AttributeError");

    let guarded = answer.task("guarded");
    assert_sorted(guarded, "wrong-logic", "value-in-answer");
    assert_eq!(guarded["all"]["type"], "IndexError");

    let handled = answer.task("handled-path");
    assert_sorted(handled, "wrong-library-call", "attribute-of-module");

    let library = answer.task("library");
    assert_sorted(library, "wrong-logic", "value-in-library");
    assert_eq!(library["all"]["type"], "ValueError");
    assert_eq!(library["all"]["in_answer"], true);

    let test = answer.task("test");
    assert_sorted(test, "wrong-logic", "outside-answer");
    assert_eq!(test["all"]["type"], "KeyError");

    let three = answer.task("three");
    assert_sorted(three, "unsorted", "unread-type");
    assert_eq!(three["all"]["type"], "tablekit.errors.NoColumn");

    let planted = answer.task("planted");
    assert_sorted(planted, "wrong-logic", "double-raised");
    assert_eq!(planted["all"]["raised_in"], "test");
    assert_eq!(planted["all"]["in_answer"], true);

    let called_back = answer.task("called-back");
    assert_sorted(called_back, "wrong-logic", "answer-raised");
    assert_eq!(called_back["all"]["type"], "ValueError");

    let test_held = answer.task("test-held");
    assert_sorted(test_held, "wrong-logic", "answer-raised");
    assert_eq!(test_held["all"]["type"], "ValueError");

    let refused = answer.task("refused-in-handler");
    assert_sorted(refused, "wrong-logic", "value-in-library");
    assert_eq!(refused["all"]["type"], "ValueError");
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
/// of its call as a library's; read a function at the least test line as
/// below it; read the module level by the frame above it. Each fails here.
/// Watched under each.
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
        // A function that is no test by name, at the least test line
        // itself: not below it, so the answer's.
        failed(
            "at-the-least-test-line",
            &[block(
                &[
                    frame(SOLUTION, 60, "test_columns", "result = widen(rows)"),
                    frame(SOLUTION, 60, "widen", "names = rows['names']"),
                ],
                "KeyError: 'names'",
            )],
        ),
        // The file's module level, run again from under a test: the
        // answer's, whatever stands above it.
        failed(
            "module-level-under-a-test",
            &[block(
                &[
                    frame(SOLUTION, 61, "test_columns", "module = runkit.again(name)"),
                    library_frame("return load(spec)"),
                    frame(SOLUTION, 3, "<module>", "import fastkit"),
                ],
                "ModuleNotFoundError: No module named 'fastkit'",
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
    assert_eq!(below["all"]["raised_in"], "test");
    assert_eq!(below["all"]["in_answer"], false);

    let above = answer.task("above");
    assert_sorted(above, "wrong-logic", "value-in-answer");
    assert_eq!(above["all"]["raised_in"], "answer");

    let between = answer.task("between");
    assert_eq!(between["classes"], json!({"wrong-logic": 2}));
    assert_sorted(between, "wrong-logic", "outside-answer");

    let listcomp = answer.task("listcomp-in-test");
    assert_sorted(listcomp, "wrong-logic", "outside-answer");
    assert_eq!(listcomp["all"]["raised_in"], "test");

    let genexpr = answer.task("genexpr-in-answer");
    assert_sorted(genexpr, "wrong-logic", "value-in-answer");
    assert_eq!(genexpr["all"]["raised_in"], "answer");

    let lambda = answer.task("lambda-under-a-library");
    assert_sorted(lambda, "wrong-logic", "value-in-answer");
    assert_eq!(lambda["all"]["raised_in"], "answer");

    let package = answer.task("test-package");
    assert_sorted(package, "wrong-logic", "outside-answer");
    assert_eq!(package["all"]["raised_in"], "test");
    assert_eq!(package["all"]["in_answer"], false);

    let check = answer.task("check-then-answer");
    assert_sorted(check, "wrong-library-call", "signature");
    assert_eq!(check["all"]["raised_in"], "answer");
    assert_eq!(check["all"]["in_answer"], true);

    for name in NAMED {
        let line = answer.task(&format!("named/{name}"));
        assert_sorted(line, "wrong-logic", "outside-answer");
        assert_eq!(line["all"]["raised_in"], "test");
    }

    let runner = answer.task("runner-frame-last");
    assert_sorted(runner, "wrong-logic", "value-type");
    assert_eq!(runner["all"]["raised_in"], "runner");

    let call = answer.task("call-frame-last");
    assert_sorted(call, "wrong-logic", "value-type");
    assert_eq!(call["all"]["raised_in"], "runner");

    let at_least = answer.task("at-the-least-test-line");
    assert_sorted(at_least, "wrong-logic", "value-in-answer");
    assert_eq!(at_least["all"]["raised_in"], "answer");

    let module = answer.task("module-level-under-a-test");
    assert_sorted(module, "wrong-library-call", "import-name");
    assert_eq!(module["all"]["raised_in"], "answer");
    assert_eq!(module["all"]["in_answer"], true);

    let alone = answer.task("check-alone");
    assert_sorted(alone, "wrong-logic", "assertion");
    assert_eq!(alone["all"]["raised_in"], "test");
    assert_eq!(alone["all"]["in_answer"], false);
}

/// **The runner's own word sorts nothing**: a traceback with no frame of
/// the one file in any block is passed over, so it is neither counted nor
/// a class, and a task that holds it alone, or none at all, is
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
/// that opens otherwise, ends before its exception line, names no type,
/// is one exception line with no header, or holds frames under no header
/// is `traceback-unread`, and a cut text is `traceback-cut` even where
/// what is left parses.
///
/// Perturbations: read the last line of the text as the exception line;
/// take a mark line as the source line; refuse the repeated-line note;
/// refuse a frame with no function; read frames under no header; read a
/// text with no header in any block; parse a cut text; end a block at a
/// chain line with no empty line after it; take any line as an exception
/// line. Each fails here. Watched under each.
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
            failed(
                "exception-line-alone",
                &["ValueError: rows must not be empty\n".to_string()],
            ),
            failed(
                "frames-under-no-header",
                &[format!(
                    "{}KeyError: 'count'\n\n{DURING}\n\n{}",
                    answer_frame("return cache[key]"),
                    in_answer(
                        "raise ValueError(\"rows must not be empty\")",
                        "ValueError: rows must not be empty"
                    )
                )],
            ),
            failed(
                "chain-line-with-no-empty-line-after",
                &[in_answer(
                    "raise ValueError(report)",
                    &format!("ValueError: the log says:\n\n{DURING}\nand then\nKeyError: 'count'"),
                )],
            ),
            cut_record,
        ],
    );
    let spans = answer.task("spans-lines");
    assert_sorted(spans, "wrong-logic", "assertion");
    assert_eq!(spans["all"]["type"], "AssertionError");

    assert_sorted(answer.task("marks"), "wrong-logic", "answer-raised");

    let repeated = answer.task("repeated");
    assert_sorted(repeated, "wrong-logic", "value-in-answer");
    assert_eq!(repeated["all"]["type"], "RecursionError");

    let no_function = answer.task("no-function");
    assert_sorted(no_function, "unsorted", "unread-type");
    assert_eq!(no_function["all"]["type"], "SyntaxError");
    assert_eq!(no_function["all"]["raised_in"], "library");
    assert_eq!(no_function["all"]["in_answer"], true);

    assert_sorted(
        answer.task("chain-line-with-no-empty-line-after"),
        "wrong-logic",
        "answer-raised",
    );
    for task in [
        "no-header",
        "no-exception",
        "no-type",
        "empty",
        "exception-line-alone",
        "frames-under-no-header",
    ] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "traceback-unread");
        assert_eq!(line["combined"], "one");
        assert_eq!(line["tracebacks"], 1);
        assert!(line["all"].get("type").is_none(), "{line}");
    }
    let cut = answer.task("cut");
    assert_sorted(cut, "unsorted", "traceback-cut");
    assert!(cut["all"].get("type").is_none(), "{cut}");
}

/// **A task with several tracebacks takes one class under each of the two
/// combining orders, and the answer gives both**: under `all` a wrong
/// library call only where every traceback read is one, under `any` where
/// any is, and otherwise the first of limit, wrong logic, environment and
/// unsorted that any holds, in both. The row is that of the first traceback
/// of the class in the record's order, `combined` says which combining row
/// gave it, and `classes` counts every traceback read. A `class` line and a
/// `rule` line count the tasks under each.
///
/// Perturbations: put a wrong library call first under `all`; put it last
/// under `any`; count one order's tasks for the other; put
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
    assert_under("all", mixed, "wrong-logic", "value-in-answer");
    assert_under("any", mixed, "wrong-library-call", "signature");
    assert_eq!(mixed["combined"], "precedence");
    assert_eq!(mixed["all"]["type"], "KeyError");
    assert_eq!(mixed["any"]["type"], "TypeError");
    assert_eq!(mixed["tracebacks"], 4);
    assert_eq!(
        mixed["classes"],
        json!({"wrong-library-call": 2, "wrong-logic": 2})
    );

    for (task, class, rule) in [
        ("call-and-environment", "environment", "os-error"),
        ("call-and-unsorted", "unsorted", "unread-type"),
        ("all-five", "limit", "memory"),
    ] {
        let line = answer.task(task);
        assert_under("all", line, class, rule);
        assert_under("any", line, "wrong-library-call", "signature");
        assert_eq!(line["combined"], "precedence", "{line}");
    }
    for (task, class, rule) in [
        ("unsorted-and-environment", "environment", "os-error"),
        ("environment-and-logic", "wrong-logic", "assertion"),
        ("logic-and-limit", "limit", "memory"),
    ] {
        let line = answer.task(task);
        assert_sorted(line, class, rule);
        assert_eq!(line["combined"], "precedence", "{line}");
    }
    let classes: Vec<(&str, u64, u64)> = answer.of("class").into_iter().map(both).collect();
    assert_eq!(
        classes,
        [
            ("wrong-library-call", 1, 5),
            ("wrong-logic", 2, 1),
            ("malformed", 0, 0),
            ("environment", 2, 1),
            ("limit", 2, 1),
            ("unsorted", 1, 0),
        ]
    );
    let signature = answer
        .of("rule")
        .into_iter()
        .find(|l| l["rule"] == "signature")
        .unwrap();
    assert_eq!(
        (
            signature["tasks"]["all"].as_u64(),
            signature["tasks"]["any"].as_u64(),
            signature["tracebacks"].as_u64()
        ),
        (Some(0), Some(4), Some(7)),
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
    let expected = [
        "all",
        "any",
        "classes",
        "combined",
        "line",
        "reply_reason",
        "status",
        "task_id",
        "tracebacks",
    ];
    assert_eq!(members, expected, "the members a task line may carry");
    let sorted: Vec<&str> = line["all"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        sorted,
        ["class", "in_answer", "raised_in", "rule", "type"],
        "the members of a class under one order"
    );

    let alone = sort("carried-without-base", &[without]);
    assert_eq!(alone.task("T/1"), line, "`base` moves no member");
}

/// The frames of a test that called the answer, then these.
fn under_answer(frames: &[String], exception: &str) -> String {
    let mut all = vec![test_frame()];
    all.extend_from_slice(frames);
    block(&all, exception)
}

/// **A message that holds a traceback is not read as blocks, and no
/// traceback that names the file leaves the count.** An answer that raises
/// with a formatted traceback in its message writes the header, and maybe a
/// chain line between empty lines, inside one block. Where a block's end
/// follows the header in a message, the text is unread, counted, and
/// outweighs a wrong library call beside it. Where none follows, the block
/// is read by its own exception line. A text whose last block names no
/// frame of the file, an earlier one naming it, is unread too and is not
/// the runner's word.
///
/// Perturbations: read a block's end after a header in a message as a
/// chain's; pass over, as the runner's word, a traceback whose last block
/// alone names no frame of the file; do not see the header in the
/// exception line's own message; do not see it in a later line; end a
/// block at a chain line with no empty line before it. Each fails here.
/// Watched under each. The messages that hold a header here hold the
/// answer's own frames, so read as a chain they would sort by a row.
#[test]
fn a_message_that_holds_a_traceback_is_not_read_as_blocks() {
    // The answer's own failure, as the answer formatted it into a message.
    let inner = block(&[answer_frame("return cache[key]")], "KeyError: 'count'");
    let inner_chain = format!(
        "{}\n{DURING}\n\n{}",
        block(&[answer_frame("width = int(text)")], "ValueError: no width"),
        inner
    );
    let foreign = block(
        &[library_frame("return self.index[key]")],
        "KeyError: 'count'",
    );
    let raised = answer_frame("raise RuntimeError(traceback.format_exc())");
    // The header on the exception line itself, and a chain inside.
    let header_first = under_answer(
        std::slice::from_ref(&raised),
        &format!("RuntimeError: {inner_chain}"),
    );
    // The header on a later line of the message, and a chain inside.
    let header_later = under_answer(
        std::slice::from_ref(&raised),
        &format!("RuntimeError: the build failed:\n\n{inner_chain}"),
    );
    // The header in the message and no chain after it: one block, read.
    let no_chain = under_answer(
        std::slice::from_ref(&raised),
        &format!("RuntimeError: the build failed:\n{inner}"),
    );
    let no_chain_first = under_answer(
        std::slice::from_ref(&raised),
        &format!("RuntimeError: {inner}"),
    );
    // No header in the message, a chain line between empty lines, and a
    // last block that names no frame of the file: a child's output cut in.
    let child = under_answer(
        std::slice::from_ref(&raised),
        &format!("RuntimeError: the child said:\nValueError: no width\n\n{DURING}\n\n{foreign}"),
    );
    // A chain line with no empty line before it is a line of the message.
    let no_empty_line = under_answer(
        std::slice::from_ref(&raised),
        &format!("RuntimeError: the build failed:\nat the end\n{DURING}\n\n{inner}"),
    );
    let call = in_answer(
        "table = tablekit.make_table(rows)",
        "AttributeError: module 'tablekit' has no attribute 'make_table'",
    );
    let answer = sort(
        "embedded",
        &[
            failed("header-first", std::slice::from_ref(&header_first)),
            failed("header-later", &[header_later]),
            failed("no-chain", &[no_chain]),
            failed("no-chain-first", &[no_chain_first]),
            failed("no-empty-line", &[no_empty_line]),
            failed("child", std::slice::from_ref(&child)),
            failed("beside-a-call", &[call.clone(), header_first]),
            failed("child-beside-a-call", &[call, child, runner_word()]),
        ],
    );
    for task in ["header-first", "header-later", "child"] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "traceback-unread");
        assert_eq!(line["tracebacks"], 1, "{line}");
    }
    for task in ["no-chain", "no-chain-first", "no-empty-line"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-logic", "answer-raised");
        assert_eq!(line["all"]["type"], "RuntimeError");
    }
    for task in ["beside-a-call", "child-beside-a-call"] {
        let line = answer.task(task);
        assert_under("all", line, "unsorted", "traceback-unread");
        assert_under("any", line, "wrong-library-call", "attribute-of-module");
        assert_eq!(line["combined"], "precedence");
        assert_eq!(line["tracebacks"], 2, "{line}");
        assert_eq!(
            line["classes"],
            json!({"unsorted": 1, "wrong-library-call": 1})
        );
    }
}

/// **Python prints these forms too, and each is read**: a cause that was
/// built and never raised, its exception line alone before the chain line;
/// a worker's traceback inside a message, between two lines of three double
/// quotes, passed over whole; a type that holds `<locals>`; a type in
/// another script than ASCII; a frame whose path holds the words that end
/// a path. An exception group is not read, and a chain line that no header
/// follows is a line of the message.
///
/// Perturbations: refuse a block with no header; read the quoted part of a
/// message as the text's own; refuse `<locals>` in a type; take `<locals>`
/// as a type's first part; refuse a letter outside ASCII where a type's
/// part opens, and after; end a frame's path at the first `", line ` of
/// its line; end a block at a chain line that no header follows. Each
/// fails here. Watched under each.
#[test]
fn python_prints_these_forms_too() {
    let raised = in_answer(
        "raise ValueError(\"no such column\") from KeyError(key)",
        "ValueError: no such column",
    );
    let built_cause = format!("KeyError: 'count'\n\n{CAUSE}\n\n{raised}");
    let bare_cause = format!("KeyError\n\n{CAUSE}\n\n{raised}");
    // A worker's traceback, carried in the message of a cause with no
    // header, and the same exception raised again in the parent.
    let worker = format!(
        "tablekit.pool.RemoteError: \n\"\"\"\n{}\n{DURING}\n\n{}\"\"\"\n\n{CAUSE}\n\n{}",
        block(
            &[frame(SOLUTION, 9, "widen", "return rows[key]")],
            "KeyError: 'count'"
        ),
        block(
            &[frame(
                SOLUTION,
                11,
                "widen",
                "return tablekit.widen_row(rows)"
            )],
            "AttributeError: module 'tablekit' has no attribute 'widen_row'"
        ),
        block(
            &[
                test_frame(),
                answer_frame("return pool.map(widen, rows)"),
                frame(
                    "PYTHON/lib/python3.10/multiprocessing/pool.py",
                    771,
                    "get",
                    "raise self._value"
                ),
            ],
            "AttributeError: module 'tablekit' has no attribute 'widen_row'"
        ),
    );
    let local_type = in_answer(
        "raise BadRows(\"none\")",
        "task_func.<locals>.BadRows: none",
    );
    let local_type_in_library = in_library(
        "raise Sealed(name)",
        "tablekit.frame.build.<locals>.Sealed: the table is sealed",
    );
    let other_script = in_library(
        "raise \u{0424}\u{0430}\u{0439}\u{043b}(name)",
        "tablekit.\u{0424}\u{0430}\u{0439}\u{043b}_1: the table is sealed",
    );
    let quoted_path = block(
        &[
            test_frame(),
            answer_frame("table = tablekit.build(rows)"),
            frame(
                "ENV/lib/rows\", line 3/frame.py",
                301,
                "build",
                "raise ValueError(message)",
            ),
        ],
        "ValueError: the table takes 2 columns and 3 were handed to it",
    );
    let quoted_sentence = in_answer(
        "raise ValueError(report)",
        &format!("ValueError: the log says:\n\n{DURING}\n\n   and then nothing"),
    );
    let quoted_sentence_last = in_answer(
        "raise ValueError(report)",
        &format!("ValueError: the log says:\n\n{DURING}"),
    );
    let group = format!(
        "  + Exception Group {HEAD}\n  |   File \"{SOLUTION}\", line 60, in test_rows_are_counted\n  |     result = task_func(rows)\n  | ExceptionGroup: two rows failed (2 sub-exceptions)\n  +-+---------------- 1 ----------------\n    | ValueError: no width\n    +------------------------------------\n"
    );
    let answer = sort(
        "forms-of-python",
        &[
            failed("built-cause", &[built_cause]),
            failed("bare-cause", &[bare_cause]),
            failed("worker", &[worker]),
            failed("local-type", &[local_type]),
            failed("local-type-in-library", &[local_type_in_library]),
            failed("other-script", &[other_script]),
            failed("quoted-path", &[quoted_path]),
            failed("quoted-sentence", &[quoted_sentence]),
            failed("quoted-sentence-last", &[quoted_sentence_last]),
            failed("group", &[group]),
            failed(
                "locals-first",
                &[in_answer("raise BadRows()", "<locals>.BadRows: none")],
            ),
        ],
    );
    for task in ["built-cause", "bare-cause"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-logic", "answer-raised");
        assert_eq!(line["all"]["type"], "ValueError");
    }
    let worker = answer.task("worker");
    assert_sorted(worker, "wrong-library-call", "attribute-of-module");
    assert_eq!(worker["all"]["raised_in"], "library");
    assert_eq!(worker["all"]["in_answer"], true);
    assert_eq!(worker["tracebacks"], 1);

    let local = answer.task("local-type");
    assert_sorted(local, "wrong-logic", "answer-raised");
    assert_eq!(local["all"]["type"], "task_func.<locals>.BadRows");

    let local = answer.task("local-type-in-library");
    assert_sorted(local, "unsorted", "unread-type");
    assert_eq!(local["all"]["type"], "tablekit.frame.build.<locals>.Sealed");

    let other = answer.task("other-script");
    assert_sorted(other, "unsorted", "unread-type");
    assert_eq!(
        other["all"]["type"],
        "tablekit.\u{0424}\u{0430}\u{0439}\u{043b}_1"
    );

    let quoted = answer.task("quoted-path");
    assert_sorted(quoted, "wrong-logic", "value-in-library");
    assert_eq!(quoted["all"]["raised_in"], "library");

    for task in ["quoted-sentence", "quoted-sentence-last"] {
        assert_sorted(answer.task(task), "wrong-logic", "answer-raised");
    }
    for task in ["group", "locals-first"] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "traceback-unread");
        assert_eq!(line["tracebacks"], 1);
    }
}

/// **A name of the answer's own is no library's**: a function defined
/// inside the answer's function, which Python names with `<locals>`, and a
/// plain function of the answer's that another traceback of the record
/// entered. It is not the answer's where the line calls the name after a
/// dot on another thing, a library's function inside the answer's own of
/// that name. An attribute asked of `self` in the answer's frame is of the
/// answer's class, and the text does not say whether a library's class
/// stands behind it: `attribute-of-self`, in no class. Where the text does
/// not say whose the name is, the Spec's stated limit, the row is the
/// library's as before: a plain name no frame shows, a `<locals>` under a
/// function no frame shows, a class's constructor, and an attribute asked
/// of any other receiver.
///
/// Perturbations: drop `own-name`; drop each of its forms, in turn: the
/// callee, the callee under `<locals>`, the plain callee; take the callee
/// under a message of no signature form; take any callee with `<locals>`
/// as the answer's; take a dotted callee by its last part; take the
/// functions seen from the one traceback alone; count the test's functions
/// among the answer's; count a `<lambda>` among them; take the callee
/// whatever the line calls it on; take a call on `self` or on `cls` as a
/// call on another thing; take a call on a `self` that is another thing's
/// as the answer's; read a call inside a string or a comment; drop
/// `attribute-of-self`; give it the class of `own-name`; take any
/// attribute raised in the answer's frame as of `self`; take an attribute
/// asked of `self` in a library's frame; match the attribute as a part of
/// a longer name; take `self` as the end of a longer name; take `self`
/// after a dot. Each fails here. Watched under each.
#[test]
fn a_name_of_the_answers_own_is_no_librarys() {
    let miscalled_message = |callee: &str| {
        format!("TypeError: {callee}() takes 1 positional argument but 2 were given")
    };
    let miscalled = |callee: &str| in_answer("table = widen(rows, 2)", &miscalled_message(callee));
    let entered = block(
        &[
            test_frame(),
            answer_frame("table = widen(rows)"),
            frame(SOLUTION, 20, "widen", "return rows[0] + rows[1]"),
        ],
        "IndexError: list index out of range",
    );
    let test_entered = block(
        &[
            frame(SOLUTION, 60, "test_rows_are_counted", "self.verify(result)"),
            frame(SOLUTION, 90, "verify", "self.assertEqual(result, 3)"),
        ],
        "AssertionError: 2 != 3",
    );
    let of_self = |source: &str, attribute: &str| {
        block(
            &[
                test_frame(),
                answer_frame("return ledger.total()"),
                frame(SOLUTION, 30, "total", source),
            ],
            &format!("AttributeError: 'Ledger' object has no attribute '{attribute}'"),
        )
    };
    let answer = sort(
        "own",
        &[
            failed("nested", &[miscalled("task_func.<locals>.widen")]),
            failed(
                "nested-deeper",
                &[miscalled(
                    "Ledger.task_func.<locals>.widen.<locals>.<lambda>",
                )],
            ),
            failed("entered-elsewhere", &[miscalled("widen"), entered.clone()]),
            failed("no-frame-shows-it", &[miscalled("widen")]),
            failed(
                "nested-under-no-frame",
                &[miscalled("cached.<locals>.wrapper")],
            ),
            failed("a-method-by-its-last-part", &[miscalled("Table.task_func")]),
            failed("a-tests-function", &[miscalled("verify"), test_entered]),
            failed(
                "under-no-signature-form",
                &[in_answer(
                    "table = widen(rows, 2)",
                    "TypeError: task_func.<locals>.widen() could not take the rows",
                )],
            ),
            failed(
                "a-lambda-of-no-name",
                &[
                    miscalled("<lambda>"),
                    block(
                        &[
                            test_frame(),
                            answer_frame("return sorted(rows, key=lambda row: row[2])"),
                            frame(
                                SOLUTION,
                                12,
                                "<lambda>",
                                "return sorted(rows, key=lambda row: row[2])",
                            ),
                        ],
                        "IndexError: list index out of range",
                    ),
                ],
            ),
            failed(
                "a-librarys-of-the-same-name",
                &[
                    block(
                        &[
                            test_frame(),
                            answer_frame("table = widen(rows)"),
                            frame(SOLUTION, 20, "widen", "return tablekit.widen(rows, 2)"),
                        ],
                        "TypeError: widen() takes 1 positional argument but 2 were given",
                    ),
                    entered.clone(),
                ],
            ),
            failed(
                "a-method-called-on-another",
                &[in_answer(
                    "table = ledger.self.widen(rows, 2)",
                    &miscalled_message("task_func.<locals>.Ledger.widen"),
                )],
            ),
            failed(
                "a-method-called-on-self",
                &[in_answer(
                    "table = self.widen(rows, 2)",
                    &miscalled_message("task_func.<locals>.Ledger.widen"),
                )],
            ),
            failed(
                "a-method-called-on-cls",
                &[in_answer(
                    "table = cls.widen(rows, 2)",
                    &miscalled_message("task_func.<locals>.Ledger.widen"),
                )],
            ),
            failed(
                "another-named-in-a-string",
                &[in_answer(
                    "table = widen(rows, \"tablekit.widen(rows)\")  # not tablekit.widen(rows)",
                    &miscalled_message("task_func.<locals>.widen"),
                )],
            ),
            failed("of-self", &[of_self("return self.totls", "totls")]),
            failed(
                "of-self-twice-on-the-line",
                &[of_self("return self.totals + self.totls", "totls")],
            ),
            failed("of-another", &[of_self("return ledger.totls", "totls")]),
            failed(
                "of-a-longer-name",
                &[of_self("return self.totls_wide", "totls")],
            ),
            failed("of-myself", &[of_self("return myself.totls", "totls")]),
            failed(
                "of-an-attribute-of-self",
                &[of_self("return self.table.totls", "totls")],
            ),
            failed(
                "of-a-self-of-another",
                &[of_self("return ledger.self.totls", "totls")],
            ),
            failed(
                "of-self-in-a-library",
                &[in_library(
                    "return self.totls",
                    "AttributeError: 'Frame' object has no attribute 'totls'",
                )],
            ),
        ],
    );
    for task in [
        "nested",
        "nested-deeper",
        "entered-elsewhere",
        "a-method-called-on-self",
        "a-method-called-on-cls",
        "another-named-in-a-string",
    ] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-logic", "own-name");
        assert_eq!(line["all"]["raised_in"], "answer");
    }
    for task in ["of-self", "of-self-twice-on-the-line"] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "attribute-of-self");
        assert_eq!(line["all"]["raised_in"], "answer");
    }
    assert_eq!(
        answer.task("a-librarys-of-the-same-name")["classes"],
        json!({"wrong-library-call": 1, "wrong-logic": 1})
    );
    assert_sorted(
        answer.task("a-method-called-on-another"),
        "wrong-library-call",
        "signature",
    );
    for task in [
        "no-frame-shows-it",
        "nested-under-no-frame",
        "a-method-by-its-last-part",
    ] {
        assert_sorted(answer.task(task), "wrong-library-call", "signature");
    }
    assert_sorted(
        answer.task("under-no-signature-form"),
        "unsorted",
        "argument-type",
    );
    for task in ["a-tests-function", "a-lambda-of-no-name"] {
        assert_eq!(
            answer.task(task)["classes"],
            json!({"wrong-library-call": 1, "wrong-logic": 1})
        );
    }
    for task in [
        "of-another",
        "of-a-longer-name",
        "of-myself",
        "of-an-attribute-of-self",
        "of-a-self-of-another",
        "of-self-in-a-library",
    ] {
        assert_sorted(
            answer.task(task),
            "wrong-library-call",
            "attribute-of-object",
        );
    }
}

/// **A line is the answer's own `raise` of the exception where it says so**:
/// the word `raise` wherever it stands on the line as code, with the
/// exception's type after it by its last part, with nothing after it, or
/// with a plain name that is not called. A line that only holds the
/// letters is none: a name that begins or ends with them, the word in a
/// string or after a `#`. A `raise` of another name than the exception's
/// did not raise it: the line failed while it built what it meant to
/// raise, and is read by the rows as any other line, a library's
/// signature and a module's missing name among them.
///
/// Perturbations: read a `raise` only where it opens the line; take
/// `raise` before any letter; take `raise` after any letter; read the
/// first `raise` of the line alone; read the word inside a string; end a
/// string at a quote behind a backslash; end a string at the other quote;
/// read the word after a `#`; cut the line at a `#` inside a string; drop
/// the `raise` that stands alone; drop the one before a `;`; drop
/// `raise(`; take any name after `raise` as the exception's; hold the
/// name to the whole type, not its last part; drop the name that is not
/// called; take a called name as one that is not; take a dotted name that
/// is not called. Each fails here. Watched under each.
#[test]
fn a_raise_is_the_answers_own_where_it_names_the_exception() {
    const SAID: &str = "TypeError: rows must be a list";
    let own = [
        "raise TypeError(\"rows must be a list\")",
        "raise(TypeError(\"rows must be a list\"))",
        "if not isinstance(rows, list): raise TypeError(\"rows must be a list\")",
        "else: raise TypeError(\"rows must be a list\")",
        "except KeyError as error: raise TypeError(\"rows must be a list\") from error",
        "except: raise(TypeError(\"rows must be a list\"))",
        "finally: raise TypeError(\"rows must be a list\")",
        "log(rows); raise TypeError(\"rows must be a list\")",
        "raiser(rows); raise TypeError(\"rows must be a list\")",
        "label = \"#\"; raise TypeError(\"rows must be a list\")",
        "label = 'it\\'s'; raise TypeError(\"rows must be a list\") # 'so",
        "label = \"it's\"; raise TypeError(\"rows must be a list\") # \"so",
        "raise builtins.TypeError(\"rows must be a list\")",
        "raise",
        "except KeyError: raise",
        "log(error); raise; done()",
        "raise error",
        "raise error from None",
    ];
    let other = [
        "raiser(rows)",
        "if rows: raiser(rows)",
        "reraise TypeError",
        "label = widen(\"rows: raise TypeError\", rows)",
        "label = widen('it\\'s a raise TypeError', rows)",
        "label = widen(\"it's a\", rows) or \"raise TypeError\"",
        "total = widen(rows)  # raise TypeError later",
        "raise ValueError(widen(rows))",
        "raise make_error(rows)",
        "raise self.error",
        "raised = widen(rows)",
    ];
    let mut records = Vec::new();
    for (i, source) in own.iter().chain(&other).enumerate() {
        records.push(failed(&format!("R/{i}"), &[in_answer(source, SAID)]));
    }
    records.extend([
        failed(
            "of-a-dotted-type",
            &[in_answer(
                "raise errors.BadRows(rows)",
                "tablekit.errors.BadRows: 3 rows",
            )],
        ),
        failed(
            "of-a-type-of-another-last-part",
            &[in_answer(
                "raise errors.BadRow(rows)",
                "tablekit.errors.BadRows: 3 rows",
            )],
        ),
        failed(
            "built-with-too-few",
            &[in_answer(
                "raise json.JSONDecodeError(\"no rows\")",
                "TypeError: JSONDecodeError.__init__() missing 2 required positional arguments: 'doc' and 'pos'",
            )],
        ),
        failed(
            "of-a-name-the-module-lacks",
            &[in_answer(
                "raise tablekit.NoRows(\"no rows\")",
                "AttributeError: module 'tablekit' has no attribute 'NoRows'",
            )],
        ),
    ]);
    let answer = sort("raises", &records);
    for i in 0..own.len() {
        assert_sorted(
            answer.task(&format!("R/{i}")),
            "wrong-logic",
            "answer-raised",
        );
    }
    for i in own.len()..own.len() + other.len() {
        assert_sorted(answer.task(&format!("R/{i}")), "unsorted", "argument-type");
    }
    assert_sorted(
        answer.task("of-a-dotted-type"),
        "wrong-logic",
        "answer-raised",
    );
    assert_sorted(
        answer.task("of-a-type-of-another-last-part"),
        "unsorted",
        "unread-type",
    );
    assert_sorted(
        answer.task("built-with-too-few"),
        "wrong-library-call",
        "signature",
    );
    assert_sorted(
        answer.task("of-a-name-the-module-lacks"),
        "wrong-library-call",
        "attribute-of-module",
    );
}

/// **A test's double is named by a type, and not by the word**: each place
/// Python's own messages name a type is read, a double written by hand
/// under such a name with the standard library's, and the word in a key,
/// in a name a library was asked for, or in a sentence names none.
///
/// Perturbations: take the word anywhere; drop each of the twelve places,
/// in turn: a quoted name before ` object`, after `not `, after
/// `instances of `, after ` and `, after `type `, after `got `, after
/// `: ` in a message of an operand's type, and a bare name at the
/// message's end after `not `, between `non-iterable ` and ` object`,
/// between `instance, ` and ` found`, at the message's start before
/// ` object has no attribute`, and after `<` in a value's own text; take
/// a quoted name after `: ` in any message; take the bare `not <name>`
/// anywhere in a message; take the bare name before ` object has no
/// attribute` anywhere in a message; take the name as the word alone, not
/// the letters around it. Each fails here. Watched under each.
#[test]
fn a_double_is_named_by_a_type_and_not_by_the_word() {
    let named = [
        "TypeError: 'Mock' object is not subscriptable",
        "TypeError: a bytes-like object is required, not 'MagicMock'",
        "TypeError: '<' not supported between instances of 'MagicMock' and 'int'",
        "TypeError: '<' not supported between instances of 'int' and 'NonCallableMock'",
        "TypeError: object of type 'Mock' has no len()",
        "TypeError: expected string or bytes-like object, got 'MagicMock'",
        "TypeError: bad operand type for unary -: 'Mock'",
        "TypeError: unsupported operand type(s) for +: 'Mock' and 'int'",
        "TypeError: the rows must be a str or bytes, not MagicMock",
        "TypeError: cannot unpack non-iterable Mock object",
        "TypeError: sequence item 0: expected str instance, MagicMock found",
        "AttributeError: Mock object has no attribute 'rows'",
        "KeyError: <MagicMock name='rows()' id='42'>",
        "TypeError: argument of type 'Mock' is not iterable",
        "AttributeError: 'MockReply' object has no attribute 'check_status'",
        "AttributeError: 'ReplyMock' object has no attribute 'check_status'",
    ];
    let unnamed = [
        ("KeyError: 'Mockingbird'", "wrong-logic", "value-in-answer"),
        ("KeyError: 'Mock'", "wrong-logic", "value-in-answer"),
        (
            "AttributeError: module 'tablekit' has no attribute 'MockTable'",
            "wrong-library-call",
            "attribute-of-module",
        ),
        (
            "AttributeError: 'Reply' object has no attribute 'MockServer'",
            "wrong-library-call",
            "attribute-of-object",
        ),
        (
            "ValueError: the Mock was not wanted here",
            "wrong-logic",
            "value-in-answer",
        ),
        ("KeyError: 'not Mocked'", "wrong-logic", "value-in-answer"),
        (
            "ValueError: no column named: 'Mock'",
            "wrong-logic",
            "value-in-answer",
        ),
        (
            "ValueError: the reply was not Mock at all",
            "wrong-logic",
            "value-in-answer",
        ),
        (
            "AttributeError: the Mock object has no attribute named so",
            "unsorted",
            "attribute-unread",
        ),
    ];
    let mut records = Vec::new();
    for (i, exception) in named.iter().enumerate() {
        records.push(failed(
            &format!("N/{i}"),
            &[in_answer("first = reply.rows[0]", exception)],
        ));
    }
    for (i, (exception, _, _)) in unnamed.iter().enumerate() {
        records.push(failed(
            &format!("U/{i}"),
            &[in_answer("first = reply.rows[0]", exception)],
        ));
    }
    let answer = sort("doubles", &records);
    for i in 0..named.len() {
        assert_sorted(answer.task(&format!("N/{i}")), "environment", "test-double");
    }
    for (i, (_, class, rule)) in unnamed.iter().enumerate() {
        assert_sorted(answer.task(&format!("U/{i}")), class, rule);
    }
}

/// **An answer's helper named as a test is the answer's**: a function
/// named `check` or `test_port` that the answer's frame calls is no test,
/// is read by its line as any other, and does not lower the record's least
/// test line. A test's own method of such a name, called from the test, is
/// the test's still.
///
/// Perturbations: take every function of such a name as the test's; take
/// the least test line from every function of such a name; let a function
/// of a `<` name, or the module level, end the name rule. Each fails here.
/// Watched under each.
#[test]
fn an_answers_helper_named_as_a_test_is_the_answers() {
    let helper = |name: &str| {
        block(
            &[
                test_frame(),
                answer_frame("return check(port)"),
                frame(SOLUTION, 5, name, "return netkit.probe_port(port)"),
            ],
            "AttributeError: module 'netkit' has no attribute 'probe_port'",
        )
    };
    let tests_own = block(
        &[
            frame(SOLUTION, 60, "test_rows_are_counted", "self.check(result)"),
            frame(SOLUTION, 40, "check", "first = result['count']"),
        ],
        "KeyError: 'count'",
    );
    let through_a_lambda = block(
        &[
            frame(
                SOLUTION,
                60,
                "test_rows_are_counted",
                "each(rows, lambda row: self.check(row))",
            ),
            frame(
                SOLUTION,
                60,
                "<lambda>",
                "each(rows, lambda row: self.check(row))",
            ),
            frame(SOLUTION, 40, "check", "first = row['count']"),
        ],
        "KeyError: 'count'",
    );
    let from_the_module = block(
        &[
            frame(SOLUTION, 99, "<module>", "check(task_func)"),
            frame(SOLUTION, 40, "check", "first = result['count']"),
        ],
        "KeyError: 'count'",
    );
    // The answer's helper of such a name calls on: were its line the least
    // test line, the function it calls would be read as the test's.
    let calls_on = block(
        &[
            test_frame(),
            answer_frame("return check(port)"),
            frame(SOLUTION, 5, "check", "return probe(port)"),
            frame(SOLUTION, 8, "probe", "return netkit.probe_port(port)"),
        ],
        "AttributeError: module 'netkit' has no attribute 'probe_port'",
    );
    let answer = sort(
        "named-helpers",
        &[
            failed("check", &[helper("check")]),
            failed("test-port", &[helper("test_port")]),
            failed("set-up", &[helper("setUp")]),
            failed("tests-own", &[tests_own]),
            failed("through-a-lambda", &[through_a_lambda]),
            failed("from-the-module", &[from_the_module]),
            failed("calls-on", &[calls_on]),
        ],
    );
    for task in ["check", "test-port", "set-up", "calls-on"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-library-call", "attribute-of-module");
        assert_eq!(line["all"]["raised_in"], "answer");
        assert_eq!(line["all"]["in_answer"], true);
    }
    for task in ["tests-own", "through-a-lambda"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-logic", "outside-answer");
        assert_eq!(line["all"]["raised_in"], "test");
        assert_eq!(line["all"]["in_answer"], false);
    }
    let module = answer.task("from-the-module");
    assert_sorted(module, "wrong-logic", "double-raised");
    assert_eq!(module["all"]["raised_in"], "test");
}

/// A chain: each block after the first under the line that joins it.
fn chain(first: &str, later: &[(&str, &str)]) -> String {
    later.iter().fold(first.to_string(), |text, (mark, block)| {
        format!("{text}\n{mark}\n\n{block}")
    })
}

/// **A second failure does not hide a wrong call.** The answer caught a
/// call its library does not hold, and then: its own word about it, a
/// `raise` wherever it stands on the line or a `SystemExit` from whatever
/// frame, leaves the wrong call the failure, and a `raise` of `IOError` or
/// `EnvironmentError` is a `raise` of the `OSError` Python prints for it;
/// a fault of another class in
/// the handler or the `finally` is a second failure the text does not
/// weigh against the first, `two-failures`, in no class, under the later
/// block's type; a second wrong call is read as the wrong call it is. A
/// chain whose earlier block is no wrong call is read at its last block as
/// before, and so is one the test caught.
///
/// Perturbations: drop `two-failures`; give it where the block before is
/// of any class; give it where the later block is a wrong call too; give
/// it where the block before opens in a test's frame; name the earlier
/// block's type on its line; drop `SystemExit` from the answer's word;
/// take `SystemExit` only from the answer's own frame; read the block
/// before the answer's word by itself, not the chain to it; read the
/// later block wherever the chain before it is `two-failures`; take a
/// chain that is `unsorted` by any row as `two-failures`; drop each of the
/// two older names of `OSError`, in turn; take an older name of `OSError`
/// for any type. Each fails here. Watched under each.
#[test]
fn a_second_failure_does_not_hide_a_wrong_call() {
    const LACKS: &str = "AttributeError: module 'tablekit' has no attribute 'fetch_row'";
    const UNBOUND: &str = "UnboundLocalError: local variable 'handle' referenced before assignment";
    let wrong_call = block(&[answer_frame("row = tablekit.fetch_row(key)")], LACKS);
    let word = in_answer("raise RuntimeError(\"no rows\")", "RuntimeError: no rows");
    let unbound = in_answer("handle.close()", UNBOUND);
    // The same two as the answer caught them in its turn: a block of a
    // chain that is not the last opens in the frame that caught it.
    let word_caught = block(
        &[answer_frame("raise RuntimeError(\"no rows\")")],
        "RuntimeError: no rows",
    );
    let unbound_caught = block(&[answer_frame("handle.close()")], UNBOUND);
    let after = |later: String| chain(&wrong_call, &[(DURING, &later)]);
    let answer = sort(
        "second",
        &[
            failed("exit", &[after(in_answer("sys.exit(1)", "SystemExit: 1"))]),
            failed(
                "exit-through-a-library",
                &[after(block(
                    &[
                        test_frame(),
                        answer_frame("exit(1)"),
                        frame(
                            "PYTHON/lib/python3.10/_sitebuiltins.py",
                            26,
                            "__call__",
                            "raise SystemExit(code)",
                        ),
                    ],
                    "SystemExit: 1",
                ))],
            ),
            failed(
                "raise-later-on-the-line",
                &[after(in_answer(
                    "log(error); raise RuntimeError(\"no rows\")",
                    "RuntimeError: no rows",
                ))],
            ),
            failed(
                "word-by-an-older-name",
                &[after(in_answer(
                    "raise IOError(f\"no rows: {error}\")",
                    "OSError: no rows: module 'tablekit' has no attribute 'fetch_row'",
                ))],
            ),
            failed(
                "word-by-the-other-older-name",
                &[after(in_answer(
                    "raise EnvironmentError(\"no rows\")",
                    "OSError: no rows",
                ))],
            ),
            failed(
                "older-name-of-another-type",
                &[after(in_answer(
                    "raise IOError(widen(rows))",
                    "ValueError: the table takes 2 columns and 3 were handed to it",
                ))],
            ),
            failed("unbound-in-finally", &[after(unbound.clone())]),
            failed(
                "handler-adds-text",
                &[after(in_answer(
                    "return \"Error: \" + error",
                    "TypeError: can only concatenate str (not \"AttributeError\") to str",
                ))],
            ),
            failed(
                "handler-asserts",
                &[after(in_answer(
                    "assert False, f\"failed: {error}\"",
                    "AssertionError: failed: module 'tablekit' has no attribute 'fetch_row'",
                ))],
            ),
            failed(
                "handler-fails-in-a-library",
                &[after(in_library(
                    "raise ValueError(message)",
                    "ValueError: the table takes 2 columns and 3 were handed to it",
                ))],
            ),
            failed(
                "handler-finds-no-file",
                &[after(in_answer(
                    "handle = open(path)",
                    "FileNotFoundError: [Errno 2] No such file or directory: 'rows.csv'",
                ))],
            ),
            failed(
                "second-wrong-call",
                &[after(in_answer(
                    "table = tablekit.build(rows, wide=True)",
                    "TypeError: build() got an unexpected keyword argument 'wide'",
                ))],
            ),
            failed(
                "word-then-second",
                &[chain(
                    &wrong_call,
                    &[(DURING, &word_caught), (DURING, &unbound)],
                )],
            ),
            failed(
                "word-upon-word",
                &[chain(
                    &wrong_call,
                    &[
                        (DURING, &word_caught),
                        (
                            CAUSE,
                            &in_answer(
                                "raise ValueError(\"could not build\") from error",
                                "ValueError: could not build",
                            ),
                        ),
                    ],
                )],
            ),
            failed(
                "second-then-word",
                &[chain(
                    &wrong_call,
                    &[(DURING, &unbound_caught), (DURING, &word)],
                )],
            ),
            failed(
                "second-then-a-plain-fault",
                &[chain(
                    &wrong_call,
                    &[
                        (DURING, &unbound_caught),
                        (
                            DURING,
                            &in_answer("return rows[7]", "IndexError: list index out of range"),
                        ),
                    ],
                )],
            ),
            failed(
                "plain-then-plain",
                &[chain(
                    &block(&[answer_frame("return cache[key]")], "KeyError: 'count'"),
                    &[(DURING, &unbound)],
                )],
            ),
            failed(
                "unsorted-then-plain",
                &[chain(
                    &block(
                        &[answer_frame("width = int(rows)")],
                        "TypeError: int() argument must be a string, a bytes-like object or a real number, not 'list'",
                    ),
                    &[(DURING, &unbound)],
                )],
            ),
            failed(
                "the-test-caught-it",
                &[chain(
                    &block(
                        &[
                            frame(
                                SOLUTION,
                                60,
                                "test_rows_are_counted",
                                "result = task_func(rows)",
                            ),
                            answer_frame("row = tablekit.fetch_row(key)"),
                        ],
                        LACKS,
                    ),
                    &[(
                        DURING,
                        &in_test(
                            "self.fail(f\"the answer raised: {error}\")",
                            "AssertionError: the answer raised",
                        ),
                    )],
                )],
            ),
        ],
    );
    for task in [
        "exit",
        "exit-through-a-library",
        "raise-later-on-the-line",
        "word-upon-word",
        "word-by-an-older-name",
        "word-by-the-other-older-name",
    ] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-library-call", "attribute-of-module");
        assert_eq!(line["all"]["type"], "AttributeError", "{line}");
        assert_eq!(line["all"]["raised_in"], "answer", "{line}");
    }
    for (task, kind, raised_in) in [
        ("unbound-in-finally", "UnboundLocalError", "answer"),
        ("handler-adds-text", "TypeError", "answer"),
        ("handler-asserts", "AssertionError", "answer"),
        ("handler-fails-in-a-library", "ValueError", "library"),
        ("handler-finds-no-file", "FileNotFoundError", "answer"),
        ("older-name-of-another-type", "ValueError", "answer"),
        ("word-then-second", "UnboundLocalError", "answer"),
        ("second-then-word", "UnboundLocalError", "answer"),
        ("second-then-a-plain-fault", "IndexError", "answer"),
    ] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "two-failures");
        assert_eq!(line["all"]["type"], kind, "{line}");
        assert_eq!(line["all"]["raised_in"], raised_in, "{line}");
        assert_eq!(line["all"]["in_answer"], true, "{line}");
        assert_eq!(line["classes"], json!({"unsorted": 1}), "{line}");
    }
    let second = answer.task("second-wrong-call");
    assert_sorted(second, "wrong-library-call", "signature");
    assert_eq!(second["all"]["type"], "TypeError");

    for task in ["plain-then-plain", "unsorted-then-plain"] {
        let plain = answer.task(task);
        assert_sorted(plain, "wrong-logic", "name-undefined");
        assert_eq!(plain["all"]["type"], "UnboundLocalError");
    }

    let caught = answer.task("the-test-caught-it");
    assert_sorted(caught, "wrong-logic", "assertion");
    assert_eq!(caught["all"]["in_answer"], false);
}

/// **A helper named as a test that catches its own exception is read as
/// the block after it reads it.** An earlier block of a chain opens in the
/// frame that caught, with nothing above it, so the answer's own `check`
/// would open one as a test by its name, be read as outside the answer,
/// and lower the record's least test line under the answer's own
/// functions. The later block shows who called it: where it is not the
/// test's by name there, it is not in the earlier block either. A test's
/// own method of such a name that catches is the test's still, and a
/// block whose function the later block does not hold is read by itself.
///
/// Perturbations: read every block's names by itself; take the least test
/// line from blocks read so; carry the later block's reading wherever it
/// holds the function, the test's own too; read a function the later
/// block does not hold as no test by name; take the first frame of the
/// function in the later block, not the last; carry the reading to a
/// block the module level opens; carry it to a block another file's frame
/// opens. Each fails here. Watched under each.
#[test]
fn a_helper_named_as_a_test_that_catches_its_own_exception_is_the_answers() {
    const LACKS: &str = "AttributeError: module 'netkit' has no attribute 'probe_port'";
    let caught_in_check = block(
        &[frame(
            SOLUTION,
            5,
            "check",
            "return netkit.probe_port(port)",
        )],
        LACKS,
    );
    let under_task = |source: &str, exception: &str| {
        block(
            &[
                test_frame(),
                answer_frame("return check(port)"),
                frame(SOLUTION, 7, "check", source),
            ],
            exception,
        )
    };
    let said_again = chain(
        &caught_in_check,
        &[(
            CAUSE,
            &under_task(
                "raise ValueError(\"bad port\") from error",
                "ValueError: bad port",
            ),
        )],
    );
    let fell_back = chain(
        &caught_in_check,
        &[(
            DURING,
            &under_task(
                "return netkit.scan_port(port)",
                "AttributeError: module 'netkit' has no attribute 'scan_port'",
            ),
        )],
    );
    // The test's own `check` caught a call the library does not hold and
    // failed the test by its own word.
    let tests_own = chain(
        &block(
            &[frame(
                SOLUTION,
                40,
                "check",
                "first = tablekit.first_of(result)",
            )],
            "AttributeError: module 'tablekit' has no attribute 'first_of'",
        ),
        &[(
            DURING,
            &block(
                &[
                    frame(SOLUTION, 60, "test_rows_are_counted", "self.check(result)"),
                    frame(SOLUTION, 42, "check", "raise AssertionError(\"no count\")"),
                ],
                "AssertionError: no count",
            ),
        )],
    );
    // An exception kept and named as the cause of a later one, raised
    // where the function that caught it no longer runs.
    let kept = chain(
        &block(
            &[frame(
                SOLUTION,
                40,
                "check",
                "first = tablekit.first_of(result)",
            )],
            "AttributeError: module 'tablekit' has no attribute 'first_of'",
        ),
        &[(
            CAUSE,
            &in_test(
                "raise AssertionError(\"no count\") from kept",
                "AssertionError: no count",
            ),
        )],
    );
    // A test's `check` calls the answer, whose own `check` catches.
    let both = chain(
        &caught_in_check,
        &[(
            CAUSE,
            &block(
                &[
                    frame(SOLUTION, 60, "test_rows_are_counted", "self.check(result)"),
                    frame(SOLUTION, 40, "check", "return task_func(result)"),
                    answer_frame("return check(port)"),
                    frame(
                        SOLUTION,
                        5,
                        "check",
                        "raise ValueError(\"bad port\") from error",
                    ),
                ],
                "ValueError: bad port",
            ),
        )],
    );
    // The module level caught what the benchmark's own `check` raised, and
    // ended the run: `check` is entered from the module level as a test.
    let module_level = chain(
        &block(
            &[
                frame(SOLUTION, 99, "<module>", "check(task_func)"),
                frame(SOLUTION, 40, "check", "first = tablekit.first_of(result)"),
            ],
            "AttributeError: module 'tablekit' has no attribute 'first_of'",
        ),
        &[(
            DURING,
            &block(
                &[frame(SOLUTION, 101, "<module>", "raise SystemExit(1)")],
                "SystemExit: 1",
            ),
        )],
    );
    let answer = sort(
        "named-chains",
        &[
            failed("said-again", &[said_again]),
            failed("fell-back", &[fell_back]),
            failed("tests-own", &[tests_own]),
            failed("kept", &[kept]),
            failed("both", &[both]),
            failed("module-level", &[module_level]),
        ],
    );
    let module_level = answer.task("module-level");
    assert_sorted(module_level, "wrong-logic", "double-raised");
    assert_eq!(module_level["all"]["type"], "AttributeError");
    assert_eq!(module_level["all"]["raised_in"], "test");

    // A block that another file's frame opens is read by itself, whatever
    // function of the answer's shares that frame's name: the test
    // package's `run` caught what `setUp` raised, and the answer has a
    // `run` of its own. `setUp` stays the test's, so the least test line
    // is its line and the helper below it is the test's.
    const CASE: &str = "PYTHON/lib/python3.10/unittest/case.py";
    let opened_elsewhere = chain(
        &block(
            &[
                frame(CASE, 591, "run", "self._callSetUp()"),
                frame(SOLUTION, 55, "setUp", "self.rows = tablekit.load_rows()"),
            ],
            "AttributeError: module 'tablekit' has no attribute 'load_rows'",
        ),
        &[(
            DURING,
            &block(
                &[
                    frame(CASE, 593, "run", "self._callTestMethod(testMethod)"),
                    frame(
                        SOLUTION,
                        70,
                        "test_rows_are_counted",
                        "self.verify(run(rows))",
                    ),
                    frame(SOLUTION, 12, "run", "return rows[7]"),
                ],
                "IndexError: list index out of range",
            ),
        )],
    );
    let below_set_up = block(
        &[
            frame(SOLUTION, 70, "test_rows_are_counted", "self.verify(result)"),
            frame(SOLUTION, 58, "verify", "first = result['count']"),
        ],
        "KeyError: 'count'",
    );
    let elsewhere = sort(
        "opened-elsewhere",
        &[failed("T/1", &[opened_elsewhere, below_set_up])],
    );
    let outside = elsewhere
        .of("rule")
        .into_iter()
        .find(|line| line["rule"] == "outside-answer")
        .unwrap();
    assert_eq!(outside["tracebacks"], 1, "{outside}");
    for task in ["said-again", "fell-back", "both"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-library-call", "attribute-of-module");
        assert_eq!(line["all"]["type"], "AttributeError", "{line}");
        assert_eq!(line["all"]["raised_in"], "answer", "{line}");
        assert_eq!(line["all"]["in_answer"], true, "{line}");
    }
    for task in ["tests-own", "kept"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-logic", "assertion");
        assert_eq!(line["all"]["raised_in"], "test", "{line}");
        assert_eq!(line["all"]["in_answer"], false, "{line}");
    }
}

/// **A testing package the answer calls is a library**: a frame of one
/// directly under the answer's frame, and each frame of one under that,
/// is a library's, so a keyword its helper does not take is a wrong
/// library call. Under a test's frame it is the test's as before; under a
/// library's other frame it is the test's too, the Spec's stated limit;
/// and the standard library's test package is the test's wherever it
/// stands. An `AssertionError` out of one is a check that failed, whoever
/// called it, and no `library-assertion`.
///
/// Perturbations: read a testing package as the test's always; read it as
/// a library's always; read only the frame directly under the answer's as
/// a library's; read one under any library's frame as a library's; read
/// the standard library's test package under the answer as a library's;
/// drop each of the two path parts, in turn; read an `AssertionError` out
/// of one under the answer as `library-assertion`. Each fails here.
/// Watched under each.
#[test]
fn a_testing_package_the_answer_calls_is_a_librarys() {
    const INNER: &str = "ENV/lib/python3.10/site-packages/tablekit/_testing/compare.py";
    const KEYWORD: &str = "TypeError: compare() got an unexpected keyword argument 'wide'";
    let helper = frame(
        TESTING,
        88,
        "assert_same",
        "compare(left, right, wide=wide)",
    );
    let called = answer_frame("tablekit.testing.assert_same(table, rows, wide=True)");
    let answer = sort(
        "testing",
        &[
            failed(
                "under-the-answer",
                &[block(
                    &[test_frame(), called.clone(), helper.clone()],
                    KEYWORD,
                )],
            ),
            failed(
                "under-the-answer-in-the-other-part",
                &[block(
                    &[
                        test_frame(),
                        called.clone(),
                        frame(INNER, 12, "compare", "return same(left, right, wide=wide)"),
                    ],
                    KEYWORD,
                )],
            ),
            failed(
                "deeper-under-the-answer",
                &[block(
                    &[
                        test_frame(),
                        called.clone(),
                        frame(TESTING, 88, "assert_same", "return compare(left, right)"),
                        frame(INNER, 12, "compare", "return left.cells == right.cells"),
                    ],
                    "AttributeError: 'Rows' object has no attribute 'cells'",
                )],
            ),
            failed(
                "under-a-test",
                &[block(
                    &[
                        frame(
                            SOLUTION,
                            61,
                            "test_rows_are_counted",
                            "tablekit.testing.assert_same(result, wanted, wide=True)",
                        ),
                        helper.clone(),
                    ],
                    KEYWORD,
                )],
            ),
            failed(
                "under-a-library",
                &[block(
                    &[
                        test_frame(),
                        answer_frame("table = tablekit.build(rows)"),
                        library_frame("assert_same(rows, wanted, wide=True)"),
                        helper.clone(),
                    ],
                    KEYWORD,
                )],
            ),
            failed(
                "the-test-package-under-the-answer",
                &[block(
                    &[
                        test_frame(),
                        answer_frame("case.assertEqual(table, rows, wide=True)"),
                        frame(
                            "PYTHON/lib/python3.10/unittest/case.py",
                            845,
                            "assertEqual",
                            "assertion_func(first, second, wide=wide)",
                        ),
                    ],
                    KEYWORD,
                )],
            ),
        ],
    );
    for task in ["under-the-answer", "under-the-answer-in-the-other-part"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-library-call", "signature");
        assert_eq!(line["all"]["raised_in"], "library", "{line}");
        assert_eq!(line["all"]["in_answer"], true, "{line}");
    }
    let deeper = answer.task("deeper-under-the-answer");
    assert_sorted(deeper, "wrong-library-call", "attribute-of-object");
    assert_eq!(deeper["all"]["raised_in"], "library");

    let under_a_test = answer.task("under-a-test");
    assert_sorted(under_a_test, "wrong-logic", "outside-answer");
    assert_eq!(under_a_test["all"]["raised_in"], "test");

    for task in ["under-a-library", "the-test-package-under-the-answer"] {
        let line = answer.task(task);
        assert_sorted(line, "wrong-logic", "double-raised");
        assert_eq!(line["all"]["raised_in"], "test", "{line}");
        assert_eq!(line["all"]["in_answer"], true, "{line}");
    }
}

/// **A text that ends inside a quoted part of a message is not read**: one
/// line of three double quotes is a message's own, what follows it was
/// passed over, and it may have been the blocks of the failure. A part
/// that closes is passed over and the block read, as before.
///
/// Perturbation: read a text that ends inside a quoted part. Fails here.
/// Watched.
#[test]
fn a_text_that_ends_inside_a_quoted_part_is_unread() {
    let raised = |message: &str| {
        in_answer(
            "raise RuntimeError(report)",
            &format!("RuntimeError: the worker said:\n{message}"),
        )
    };
    let answer = sort(
        "quoted",
        &[
            failed("closed", &[raised("\"\"\"\nrows were bad\n\"\"\"")]),
            failed("open", &[raised("\"\"\"\nrows were bad")]),
            failed(
                "open-after-one-closed",
                &[raised("\"\"\"\nrows were bad\n\"\"\"\nand then\n\"\"\"")],
            ),
        ],
    );
    assert_sorted(answer.task("closed"), "wrong-logic", "answer-raised");
    for task in ["open", "open-after-one-closed"] {
        let line = answer.task(task);
        assert_sorted(line, "unsorted", "traceback-unread");
        assert!(line["all"].get("type").is_none(), "{line}");
    }
}

/// **An operating system's error the answer raises itself is its logic,
/// and one a call raised is the world's**, on the Planner's ruling of
/// 2026-12-24. The answer's own `raise` with nothing before it is
/// `answer-raised`, and so is one with `from None`, whose text shows no
/// call before it. Where the answer caught what a call raised and raised
/// its own over it, the call's block is the one read: the system's refusal
/// stays `os-error`, and a key of the answer's own that was missing is
/// `value-in-answer`. An error a library raised is `os-error` too.
///
/// Perturbations: try `os-error` before `answer-raised` and the first three
/// fail; read the last block of a chain always and the two chains fail;
/// read a `raise` in a library's frame as the answer's and the last fails.
/// Each watched.
#[test]
fn an_os_error_the_answer_raises_is_its_logic() {
    let own = "raise FileNotFoundError(path)";
    let refused = "FileNotFoundError: rows.csv";
    let over = |source: &str, first: &str| {
        chain(
            &block(&[answer_frame(source)], first),
            &[(DURING, &in_answer(own, refused))],
        )
    };
    let answer = sort(
        "os-raised",
        &[
            failed("alone", &[in_answer(own, refused)]),
            failed(
                "after-a-colon",
                &[in_answer(
                    "if not found: raise IOError(path)",
                    "OSError: rows.csv",
                )],
            ),
            failed(
                "from-none",
                &[in_answer(
                    "raise PermissionError(path) from None",
                    "PermissionError: rows.csv",
                )],
            ),
            failed(
                "over-the-system",
                &[over(
                    "with open(path) as handle:",
                    "FileNotFoundError: [Errno 2] No such file or directory: 'rows.csv'",
                )],
            ),
            failed(
                "over-a-key",
                &[over("path = places['rows']", "KeyError: 'rows'")],
            ),
            failed(
                "by-a-library",
                &[in_library("raise FileNotFoundError(path)", refused)],
            ),
        ],
    );
    for task in ["alone", "after-a-colon", "from-none"] {
        assert_sorted(answer.task(task), "wrong-logic", "answer-raised");
    }
    for task in ["over-the-system", "by-a-library"] {
        assert_sorted(answer.task(task), "environment", "os-error");
    }
    assert_sorted(answer.task("over-a-key"), "wrong-logic", "value-in-answer");
}

/// **A source line is read as Python reads it**: a quote inside a string of
/// three quotes is its text, space before a `(` or beside a `.` says nothing,
/// and a word in a string or a comment is no code, while an f-string's field
/// is.
///
/// Perturbations: close a string of three quotes on one; keep the space
/// before a `(`, or beside a `.`; take a tab for no space; read `self` from
/// the line as it stands; empty an f-string's fields with it; read a doubled
/// brace as a field; read any string's braces as fields; end a field at the
/// first brace inside it that closes. Each fails this.
/// Watched under each.
#[test]
fn a_source_line_is_read_as_python_reads_it() {
    let missing = "TypeError: len() takes exactly one argument (0 given)";
    let attribute = "AttributeError: 'Frame' object has no attribute 'totls'";
    let signature = ("wrong-library-call", "signature");
    let raised = ("wrong-logic", "answer-raised");
    let of_self = ("unsorted", "attribute-of-self");
    let of_object = ("wrong-library-call", "attribute-of-object");
    let cases = [
        // A quote inside a string of three.
        (
            r#"label = """a " raise TypeError " b"""; len()"#,
            missing,
            signature,
        ),
        (
            r"label = '''a ' raise TypeError ' b'''; len()",
            missing,
            signature,
        ),
        (
            r#"label = """a"""; raise TypeError(label)"#,
            missing,
            raised,
        ),
        (r#"label = ""; raise TypeError(label)"#, missing, raised),
        // A name called with a space before its bracket, and one not called.
        ("raise len ()", missing, signature),
        ("raise len\t()", missing, signature),
        ("raise\tlen()", missing, signature),
        ("raise\terror", missing, raised),
        ("raise error", missing, raised),
        ("raise errors . TypeError (text)", missing, raised),
        // `self` in a comment, in a string and as code.
        ("return other.totls  # self.totls", attribute, of_object),
        (r#"return other.totls + "self.totls""#, attribute, of_object),
        (
            r#"return other.totls + "{self.totls}""#,
            attribute,
            of_object,
        ),
        (
            r#"return other.totls + f"{{self.totls}}""#,
            attribute,
            of_object,
        ),
        (
            r#"return other.totls + f"self.totls {x}""#,
            attribute,
            of_object,
        ),
        (
            r#"return other.totls + f"{x['self.totls']}""#,
            attribute,
            of_object,
        ),
        ("return self.totls", attribute, of_self),
        (r#"return f"{join({1}, self.totls)}""#, attribute, of_self),
        ("return self . totls", attribute, of_self),
        (r#"return f"sum {self.totls:>{width}}""#, attribute, of_self),
        (r#"return rf"""a " {self.totls}""""#, attribute, of_self),
        (r#"return f"{x['a']} {self.totls}""#, attribute, of_self),
    ];
    let records: Vec<Value> = cases
        .iter()
        .enumerate()
        .map(|(at, (source, exception, _))| {
            failed(&format!("t-{at}"), &[in_answer(source, exception)])
        })
        .collect();
    let answer = sort("as-python", &records);
    for (at, (_, _, (class, rule))) in cases.iter().enumerate() {
        assert_sorted(answer.task(&format!("t-{at}")), class, rule);
    }

    // A call of another thing's, with a space: the callee is not the
    // answer's own function of that name.
    let message = "TypeError: widen() takes 1 positional argument but 2 were given";
    let within = |source: &str| under_answer(&[frame(SOLUTION, 7, "widen", source)], message);
    let sources = [
        ("return tablekit.widen (rows, 2)", signature),
        ("return tablekit . widen(rows, 2)", signature),
        ("return self.widen (rows, 2)", ("wrong-logic", "own-name")),
        ("return widen (rows, 2)", ("wrong-logic", "own-name")),
    ];
    let records: Vec<Value> = sources
        .iter()
        .enumerate()
        .map(|(at, (source, _))| failed(&format!("t-{at}"), &[within(source)]))
        .collect();
    let answer = sort("as-python-calls", &records);
    for (at, (_, (class, rule))) in sources.iter().enumerate() {
        assert_sorted(answer.task(&format!("t-{at}")), class, rule);
    }
}
