//! The watches of `compare-cells`, per `weaver-analysis-Spec` section 11 as
//! of 2026-12-26.
//!
//! **Every scoring line here is written in the test**, to the two shapes the
//! section names, and every task's name is invented. The one real file is
//! `tests/fixtures/s121-config1-scores.jsonl`, WeaverTrain's scorer's output
//! that `tests/bar.rs` holds by its sha256, read here as a cell.
//!
//! **The arithmetic is checked against values computed apart**, in exact
//! fractions and 60-digit decimals from the two formulas alone, by a script
//! that shares no code with the crate. Each table below is that script's.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const S121: &str = include_str!("fixtures/s121-config1-scores.jsonl");
const S121_SHA256: &str = "40a0705b465e09a8ff8e22f4442bda6f498f42a3f39e148702f2ba1603967b5d";

/// A directory of the test's own, removed when the test ends, pass or fail.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "weaver-analysis-cells-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// Write a cell's file and answer its operand, `<cell>=<path>`.
    fn cell(&self, name: &str, text: &str) -> String {
        let path = self.0.join(format!("{name}.jsonl"));
        std::fs::write(&path, text).unwrap();
        format!("{name}={}", path.display())
    }

    fn path(&self, name: &str) -> String {
        self.0.join(format!("{name}.jsonl")).display().to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn verb(arguments: &[&str]) -> Output {
    let mut all = vec!["compare-cells"];
    all.extend(arguments);
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(all)
        .output()
        .unwrap()
}

/// The reading's lines, each parsed.
fn read(arguments: &[&str]) -> Vec<Value> {
    let output = verb(arguments);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty(), "a reading says nothing more");
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The refusal the arguments draw: one typed line, nothing written, status 1.
fn refusal(arguments: &[&str]) -> String {
    let output = verb(arguments);
    assert_eq!(output.status.code(), Some(1), "{arguments:?} was read");
    assert!(output.stdout.is_empty(), "{arguments:?} wrote a line");
    let refusal: Value = serde_json::from_slice(&output.stderr).unwrap();
    refusal["analysis_refusal"].as_str().unwrap().to_string()
}

fn of_line<'a>(lines: &'a [Value], kind: &str) -> Vec<&'a Value> {
    lines.iter().filter(|line| line["line"] == kind).collect()
}

/// Lines of `statuses.jsonl`, each task's `status` and `first_status` alike.
fn statuses(tasks: &[(&str, &str)]) -> String {
    tasks
        .iter()
        .map(|(task, verdict)| {
            format!(
                "{}\n",
                json!({"task_id": task, "status": verdict, "first_status": verdict})
            )
        })
        .collect()
}

/// Scored lines, which hold `status` alone.
fn scored(tasks: &[(&str, &str)]) -> String {
    tasks
        .iter()
        .map(|(task, verdict)| format!("{}\n", json!({"task_id": task, "status": verdict})))
        .collect()
}

fn sha(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// **The reading is the cells, the table, each pair and each cell**, in that
/// order. The table stands in the order each task first stands: the first
/// cell's file order, in which task 10 follows task 2, then the task only the
/// second cell holds. A pair is over the tasks both cells hold, its four
/// counts summing to them, and the tasks one cell lacks are named and stand
/// in no count. `gained` is a fail in the first cell and a pass in the
/// second. Each cell's rate is over its own tasks. The header names each file
/// by its sha256 and its length, in the cells' order.
///
/// Perturbation: sort the table by the task's name; count a task one cell
/// lacks as a fail in both; swap the two cells of a pair; leave the files off
/// the header. Each fails this. Watched under each.
#[test]
fn the_table_each_pair_and_each_cell_are_written() {
    let scratch = Scratch::new("table");
    let first = statuses(&[
        ("inv/1", "pass"),
        ("inv/2", "fail"),
        ("inv/10", "error:ValueError"),
        ("inv/3", "timeout"),
        ("inv/5", "pass"),
        ("inv/6", "fail"),
    ]);
    let second = statuses(&[
        ("inv/2", "pass"),
        ("inv/1", "pass"),
        ("inv/10", "pass"),
        ("inv/4", "fail"),
        ("inv/5", "fail"),
        ("inv/6", "fail"),
    ]);
    let lines = read(&[
        &scratch.cell("alone", &first),
        &scratch.cell("with", &second),
    ]);
    let kinds: Vec<&str> = lines.iter().map(|l| l["line"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        [
            "cells", "task", "task", "task", "task", "task", "task", "task", "pair", "cell", "cell"
        ]
    );
    let header = &lines[0]["header"];
    assert_eq!(header["verb"], "compare-cells");
    assert_eq!(
        header["records"],
        json!([
            {"sha256": sha(&first), "bytes": first.len()},
            {"sha256": sha(&second), "bytes": second.len()},
        ])
    );
    for absent in ["feeds", "runs", "facts"] {
        assert!(header.get(absent).is_none(), "no trace was read: {absent}");
    }
    assert!(lines[1..].iter().all(|line| line.get("header").is_none()));
    assert_eq!(lines[0]["cells"], json!(["alone", "with"]));
    assert_eq!(lines[0]["pairs"], json!([["alone", "with"]]));

    let table: Vec<(&str, &Value, &Value)> = of_line(&lines, "task")
        .iter()
        .map(|l| (l["task"].as_str().unwrap(), &l["verdicts"], &l["passed"]))
        .collect();
    let expected = [
        ("inv/1", json!(["pass", "pass"]), json!([true, true])),
        ("inv/2", json!(["fail", "pass"]), json!([false, true])),
        (
            "inv/10",
            json!(["error:ValueError", "pass"]),
            json!([false, true]),
        ),
        ("inv/3", json!(["timeout", null]), json!([false, null])),
        ("inv/5", json!(["pass", "fail"]), json!([true, false])),
        ("inv/6", json!(["fail", "fail"]), json!([false, false])),
        ("inv/4", json!([null, "fail"]), json!([null, false])),
    ];
    assert_eq!(table.len(), expected.len());
    for ((task, verdicts, passed), (want, want_verdicts, want_passed)) in
        table.iter().zip(&expected)
    {
        assert_eq!(task, want);
        assert_eq!(*verdicts, want_verdicts, "{task}");
        assert_eq!(*passed, want_passed, "{task}");
    }

    let pair = of_line(&lines, "pair")[0];
    assert_eq!(
        (pair["first"].as_str(), pair["second"].as_str()),
        (Some("alone"), Some("with"))
    );
    assert_eq!(pair["tasks"], 5);
    assert_eq!(pair["both_pass"], 1);
    assert_eq!(pair["both_fail"], 1);
    assert_eq!(pair["gained"], 2);
    assert_eq!(pair["lost"], 1);
    assert_eq!(pair["gains"], json!(["inv/2", "inv/10"]));
    assert_eq!(pair["losses"], json!(["inv/5"]));
    assert_eq!(pair["only_first"], json!(["inv/3"]));
    assert_eq!(pair["only_second"], json!(["inv/4"]));
    // Two gained and one lost: p = 2 * (C(3,0) + C(3,1)) / 2^3, at most 1.
    assert_eq!(pair["p"], 1.0);

    let cells = of_line(&lines, "cell");
    assert_eq!(cells[0]["cell"], "alone");
    assert_eq!(cells[0]["tasks"], 6);
    assert_eq!(cells[0]["passed"], 2);
    assert_eq!(cells[0]["rate"], 2.0 / 6.0);
    assert_eq!(
        cells[0]["verdicts"],
        json!({"error": 1, "fail": 2, "pass": 2, "timeout": 1})
    );
    assert_eq!(cells[1]["cell"], "with");
    assert_eq!(cells[1]["tasks"], 6);
    assert_eq!(cells[1]["passed"], 3);
    assert_eq!(cells[1]["rate"], 0.5);
    assert_eq!(cells[1]["verdicts"], json!({"fail": 3, "pass": 3}));
}

/// **A cell's verdict is the line's `first_status` where it holds one, and
/// its `status` where it holds none.** A line of `statuses.jsonl` whose
/// second run passed and whose scoring failed is a fail, and is named as a
/// task whose rerun differs. A scored line is read by its `status`. Each
/// cell says how many verdicts it read from each member, and a member the
/// verb does not name is passed over.
///
/// Perturbation: read `status` before `first_status`; name no task whose
/// rerun differs; name one whose two members agree. Each fails this. Watched
/// under each.
#[test]
fn the_verdict_is_the_scorings() {
    let scratch = Scratch::new("verdict");
    let statuses: String = [
        json!({"task_id": "inv/1", "status": "pass", "first_status": "fail"}),
        json!({"task_id": "inv/2", "status": "fail", "first_status": "pass",
               "base_status": "fail", "first_base_status": "fail"}),
        json!({"task_id": "inv/3", "status": "pass", "first_status": "pass", "more": [1]}),
        json!({"task_id": "inv/4", "first_status": "timeout"}),
    ]
    .iter()
    .map(|line| format!("{line}\n"))
    .collect();
    let scores = scored(&[("inv/1", "fail"), ("inv/2", "pass"), ("inv/3", "fail")]);
    let lines = read(&[
        &scratch.cell("rerun", &statuses),
        &scratch.cell("scored", &scores),
    ]);
    let cells = of_line(&lines, "cell");
    assert_eq!(cells[0]["passed"], 2, "inv/2 and inv/3 by `first_status`");
    assert_eq!(cells[0]["read"], json!({"first_status": 4}));
    assert_eq!(cells[0]["rerun_differs"], json!(["inv/1", "inv/2"]));
    assert_eq!(cells[1]["passed"], 1);
    assert_eq!(cells[1]["read"], json!({"status": 3}));
    assert_eq!(cells[1]["rerun_differs"], json!([]));
    let table = of_line(&lines, "task");
    assert_eq!(table[0]["verdicts"], json!(["fail", "fail"]));
    assert_eq!(table[1]["verdicts"], json!(["pass", "pass"]));
    assert_eq!(table[3]["verdicts"], json!(["timeout", null]));
    let pair = of_line(&lines, "pair")[0];
    assert_eq!(
        (pair["gained"].as_u64(), pair["lost"].as_u64()),
        (Some(0), Some(1))
    );
    assert_eq!(pair["losses"], json!(["inv/3"]));
}

/// **Only `pass` passes, and every other verdict known is a fail in the
/// test**, counted under its kind: `fail`, `timeout`, `no_reply`,
/// `error:NAME`, `killed:SIGNAL` and `exit:CODE`. **A verdict of another
/// spelling refuses**, naming the file, the line, the member and the
/// spelling: it may be a pass spelled another way.
///
/// Perturbation: take any verdict but `fail` as a pass; count a spelling not
/// known as a fail; take a named kind with nothing after its `:`. Each fails
/// this. Watched under each.
#[test]
fn only_pass_passes_and_a_spelling_not_known_refuses() {
    let scratch = Scratch::new("known");
    let every = [
        ("inv/1", "pass"),
        ("inv/2", "fail"),
        ("inv/3", "timeout"),
        ("inv/4", "no_reply"),
        ("inv/5", "error:KeyError"),
        ("inv/6", "error:SyntaxError"),
        ("inv/7", "killed:SIGKILL"),
        ("inv/8", "exit:3"),
    ];
    let all_pass: Vec<(&str, &str)> = every.iter().map(|(task, _)| (*task, "pass")).collect();
    let lines = read(&[
        &scratch.cell("every", &scored(&every)),
        &scratch.cell("passes", &scored(&all_pass)),
    ]);
    let cells = of_line(&lines, "cell");
    assert_eq!(cells[0]["passed"], 1);
    assert_eq!(
        cells[0]["verdicts"],
        json!({"error": 2, "exit": 1, "fail": 1, "killed": 1, "no_reply": 1, "pass": 1,
               "timeout": 1})
    );
    let pair = of_line(&lines, "pair")[0];
    assert_eq!(pair["gained"], 7, "each verdict but `pass` is a fail");
    assert_eq!(pair["both_pass"], 1);
    for task in of_line(&lines, "task") {
        let verdict = task["verdicts"][0].as_str().unwrap();
        assert_eq!(task["passed"][0], verdict == "pass", "{verdict}");
    }

    for spelling in [
        "passed", "PASS", "Pass", "skipped", "error:", "error: ", "pass ", "exit:", "error",
        " pass", "",
    ] {
        let text = scored(&[("inv/1", "pass"), ("inv/2", spelling)]);
        let path = scratch.path("odd");
        let why = refusal(&[&scratch.cell("odd", &text), &scratch.cell("b", &text)]);
        assert_eq!(
            why,
            format!("{path} line 2: `status` {spelling:?} is no verdict this crate knows")
        );
    }
    let text = statuses(&[("inv/1", "excluded")]);
    let path = scratch.path("first");
    assert_eq!(
        refusal(&[&scratch.cell("first", &text), &scratch.cell("b", &text)]),
        format!("{path} line 1: `first_status` \"excluded\" is no verdict this crate knows")
    );
}

/// **A file that is no cell refuses, naming the file and the line**: a file
/// that is absent or not UTF-8, a line that is no JSON or no object, a line
/// with no `task_id` or one that is no string, a line with no verdict member
/// or one that is no string, a task twice, and a cell that holds no task,
/// its file empty or all blank lines. The second cell is checked as the
/// first is. A blank line between two lines is passed over and still counted
/// as a line.
///
/// Perturbation: read a `task_id` that is a number by its spelling; take a
/// task that stands twice; read an empty file as a cell of no tasks; count a
/// file's lines from 0. Each fails this. Watched under each.
#[test]
fn a_file_that_is_no_cell_refuses() {
    let scratch = Scratch::new("refusals");
    let good = scratch.cell("good", &scored(&[("inv/1", "pass")]));
    let bad = scratch.path("bad");
    let ok = r#"{"task_id":"inv/1","status":"pass"}"#;
    let cases: Vec<(String, String)> = vec![
        (
            format!("{ok}\n\nnot json\n"),
            format!("{bad} line 3: expected ident at line 1 column 2"),
        ),
        (
            format!("{ok}\n[1,2]\n"),
            format!("{bad} line 2: the line is no object"),
        ),
        (
            format!("{ok}\n{{\"status\":\"pass\"}}\n"),
            format!("{bad} line 2: the line carries no `task_id`"),
        ),
        (
            "{\"task_id\":7,\"status\":\"pass\"}\n".to_string(),
            format!("{bad} line 1: `task_id` is no string: 7"),
        ),
        (
            "{\"task_id\":\"inv/1\"}\n".to_string(),
            format!("{bad} line 1: the line carries no `first_status` and no `status`"),
        ),
        (
            "{\"task_id\":\"inv/1\",\"status\":true}\n".to_string(),
            format!("{bad} line 1: `status` is no string: true"),
        ),
        (
            "{\"task_id\":\"inv/1\",\"status\":\"pass\",\"first_status\":null}\n".to_string(),
            format!("{bad} line 1: `first_status` is no string: null"),
        ),
        (
            format!("{ok}\n{{\"task_id\":\"inv/2\",\"status\":\"fail\"}}\n{ok}\n"),
            format!("{bad} line 3: task inv/1 stands twice"),
        ),
        (String::new(), format!("{bad}: the cell bad holds no task")),
        (
            "\n  \n".to_string(),
            format!("{bad}: the cell bad holds no task"),
        ),
    ];
    for (text, expected) in &cases {
        let operand = scratch.cell("bad", text);
        assert_eq!(&refusal(&[&operand, &good]), expected, "the first cell");
        assert_eq!(&refusal(&[&good, &operand]), expected, "the second cell");
    }
    // A file whose bytes are not UTF-8.
    std::fs::write(&bad, [b'{', 0xff, b'}', b'\n']).unwrap();
    let operand = format!("bad={bad}");
    assert_eq!(
        refusal(&[&good, &operand]),
        format!("{bad}: the file is not UTF-8")
    );
    // A file that is not there.
    std::fs::remove_file(&bad).unwrap();
    assert!(
        refusal(&[&good, &operand]).starts_with(&format!("{bad}: No such file")),
        "the file is named"
    );
}

/// **The operands name the cells, and no name is fixed**: any name that is
/// not empty and holds no comma, before the first `=`, so a path may hold
/// one. One cell alone, an operand that names no cell or no file, a name
/// given twice and a flag not known refuse, before any file is read. One
/// file may stand under two names, and then no pair is discordant.
///
/// Perturbation: split an operand at its last `=`; take one cell; let a name
/// stand twice; take an operand that begins with `--` as a cell. Each fails
/// this. Watched under each.
#[test]
fn the_operands_name_the_cells() {
    let scratch = Scratch::new("operands");
    let text = scored(&[("inv/1", "pass"), ("inv/2", "fail")]);
    let a = scratch.cell("a", &text);
    let path = scratch.path("a");
    let usage = "compare-cells takes <cell>=<scores> <cell>=<scores>... \
                 [--pair <first>,<second>]..., a cell's name holding no comma and not \
                 beginning with --";
    let no_file = "none=/nonexistent/weaver-analysis-cells";
    for arguments in [
        vec![],
        vec![a.as_str()],
        vec![a.as_str(), path.as_str()],
        vec![a.as_str(), "=x"],
        vec![a.as_str(), "b="],
        vec![a.as_str(), "b,c=x"],
        vec![a.as_str(), no_file, "--other"],
        // A flag misspelled is no cell, though it holds an `=` and a path.
        vec![a.as_str(), no_file, "--pair=a,none"],
        vec![a.as_str(), no_file, "--pairs=x"],
        vec![a.as_str(), no_file, "--=x"],
        vec![a.as_str(), no_file, "--pair"],
        vec![a.as_str(), no_file, "--pair", "a"],
        vec![a.as_str(), no_file, "--pair", "a,"],
        vec![a.as_str(), no_file, "--pair", ",none"],
        vec![a.as_str(), no_file, "--pair", "a,none,a"],
    ] {
        assert_eq!(refusal(&arguments), usage, "{arguments:?}");
    }
    assert_eq!(
        refusal(&[&a, no_file, &format!("a={path}")]),
        "the cell a is given twice"
    );
    // Any names, the caller's: one file under two of them, and a path that
    // holds an `=`.
    let odd = scratch.0.join("k=v.jsonl");
    std::fs::write(&odd, &text).unwrap();
    let lines = read(&[
        &format!("tools alone={path}"),
        &format!("retry+docs={}", odd.display()),
    ]);
    assert_eq!(lines[0]["cells"], json!(["tools alone", "retry+docs"]));
    let pair = of_line(&lines, "pair")[0];
    assert_eq!(pair["tasks"], 2);
    assert_eq!(
        (pair["gained"].as_u64(), pair["lost"].as_u64()),
        (Some(0), Some(0))
    );
    assert_eq!(pair["p"], 1.0);
}

/// **Without `--pair` every pair of two cells is tested**, in the order the
/// cells were given, the earlier cell first. **`--pair` names the pairs
/// tested**, each in the direction named and in the order given. A pair that
/// names a cell not given, one cell twice, or a pair already named refuses,
/// before any file is read.
///
/// Perturbation: test only the first pair where none is named; test a named
/// pair with the earlier cell first; let a pair stand twice. Each fails
/// this. Watched under each.
#[test]
fn the_pairs_are_every_pair_or_those_named() {
    let scratch = Scratch::new("pairs");
    let a = scratch.cell("a", &scored(&[("inv/1", "fail"), ("inv/2", "fail")]));
    let b = scratch.cell("b", &scored(&[("inv/1", "pass"), ("inv/2", "fail")]));
    let c = scratch.cell("c", &scored(&[("inv/1", "pass"), ("inv/2", "pass")]));
    let named = |lines: &[Value]| -> Vec<(String, u64, u64)> {
        of_line(lines, "pair")
            .iter()
            .map(|pair| {
                (
                    format!(
                        "{},{}",
                        pair["first"].as_str().unwrap(),
                        pair["second"].as_str().unwrap()
                    ),
                    pair["gained"].as_u64().unwrap(),
                    pair["lost"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    let lines = read(&[&a, &b, &c]);
    assert_eq!(
        lines[0]["pairs"],
        json!([["a", "b"], ["a", "c"], ["b", "c"]])
    );
    assert_eq!(
        named(&lines),
        [
            ("a,b".to_string(), 1, 0),
            ("a,c".to_string(), 2, 0),
            ("b,c".to_string(), 1, 0)
        ]
    );
    assert_eq!(of_line(&lines, "cell").len(), 3, "every cell has its line");

    let lines = read(&[&a, &b, "--pair", "c,a", &c, "--pair", "a,b"]);
    assert_eq!(lines[0]["pairs"], json!([["c", "a"], ["a", "b"]]));
    assert_eq!(
        named(&lines),
        [("c,a".to_string(), 0, 2), ("a,b".to_string(), 1, 0)]
    );
    assert_eq!(of_line(&lines, "cell").len(), 3);
    assert_eq!(
        of_line(&lines, "task")[0]["verdicts"],
        json!(["fail", "pass", "pass"])
    );

    // The files are not read: neither is there.
    let (x, y) = ("x=/nonexistent/weaver-x", "y=/nonexistent/weaver-y");
    assert_eq!(
        refusal(&[x, y, "--pair", "x,z"]),
        "--pair names the cell z, which is not given"
    );
    assert_eq!(
        refusal(&[x, y, "--pair", "y,y"]),
        "--pair names the cell y twice"
    );
    assert_eq!(
        refusal(&[x, y, "--pair", "x,y", "--pair", "x,y"]),
        "--pair x,y is given twice"
    );
    // The reverse is another test, and it reaches the files.
    assert!(
        refusal(&[x, y, "--pair", "x,y", "--pair", "y,x"]).starts_with("/nonexistent/weaver-x")
    );
}

/// Two cells over `gained + lost + both_pass + both_fail` invented tasks,
/// with those four counts.
fn table_of(gained: usize, lost: usize, both_pass: usize, both_fail: usize) -> (String, String) {
    let mut first = Vec::new();
    let mut second = Vec::new();
    let mut put = |count: usize, a: &'static str, b: &'static str| {
        for _ in 0..count {
            let task = format!("inv/{}", first.len());
            first.push((task.clone(), a));
            second.push((task, b));
        }
    };
    put(both_pass, "pass", "pass");
    put(gained, "fail", "pass");
    put(both_fail, "timeout", "error:ValueError");
    put(lost, "pass", "fail");
    let text = |tasks: &[(String, &str)]| -> String {
        tasks
            .iter()
            .map(|(task, verdict)| format!("{}\n", json!({"task_id": task, "status": verdict})))
            .collect()
    };
    (text(&first), text(&second))
}

/// **The exact two-sided sign test is the bar judge's**, on `gained` against
/// `lost`, and the tasks that agree do not move it. Each p is the value
/// computed apart in exact fractions: min(1, 2 * sum of C(n, i) for i up to
/// the smaller count, over 2^n). The edges stand among them: no discordant
/// pair, every discordant pair a gain, every one a loss, and one task.
///
/// Perturbation: test `gained` against the tasks that fail in both cells;
/// take the tail at the larger count; leave out the factor of two; answer 0
/// where no pair is discordant. Each fails this. Watched under each.
#[test]
fn the_exact_test_matches_values_computed_apart() {
    let scratch = Scratch::new("exact");
    // (gained, lost, both_pass, both_fail, p)
    let table: [(usize, usize, usize, usize, f64); 15] = [
        (0, 0, 4, 3, 1.0),
        (0, 0, 1, 0, 1.0),
        (0, 0, 0, 1, 1.0),
        (1, 0, 0, 0, 1.0),
        (6, 0, 2, 5, 1.0 / 32.0),
        (0, 6, 9, 0, 1.0 / 32.0),
        (5, 0, 0, 7, 1.0 / 16.0),
        (3, 1, 2, 2, 5.0 / 8.0),
        (1, 3, 0, 0, 5.0 / 8.0),
        (2, 2, 1, 6, 1.0),
        (7, 2, 3, 1, 23.0 / 128.0),
        (10, 3, 0, 4, 189.0 / 2048.0),
        (8, 1, 5, 5, 5.0 / 128.0),
        (15, 4, 2, 0, 1259.0 / 65536.0),
        (40, 21, 30, 9, 0.020414713799634897),
    ];
    for (gained, lost, both_pass, both_fail, p) in table {
        let (first, second) = table_of(gained, lost, both_pass, both_fail);
        let lines = read(&[&scratch.cell("a", &first), &scratch.cell("b", &second)]);
        let pair = of_line(&lines, "pair")[0];
        let at = format!("{gained} gained, {lost} lost");
        assert_eq!(pair["gained"], gained, "{at}");
        assert_eq!(pair["lost"], lost, "{at}");
        assert_eq!(pair["both_pass"], both_pass, "{at}");
        assert_eq!(pair["both_fail"], both_fail, "{at}");
        assert_eq!(pair["tasks"], gained + lost + both_pass + both_fail, "{at}");
        let read = pair["p"].as_f64().unwrap();
        assert!((read - p).abs() <= 1e-12, "{at}: {read} against {p}");
        assert!(read <= 1.0, "{at}");
        let log10 = pair["log10_p"].as_f64().unwrap();
        assert!((log10 - p.log10()).abs() <= 1e-12, "{at}: {log10}");
    }
    // 1,200 gains and no loss: no f64 holds the p, and its logarithm stands,
    // 1 - 1200 powers of two.
    let (first, second) = table_of(1200, 0, 0, 0);
    let lines = read(&[&scratch.cell("a", &first), &scratch.cell("b", &second)]);
    let pair = of_line(&lines, "pair")[0];
    assert_eq!(pair["p"], 0.0);
    let log10 = pair["log10_p"].as_f64().unwrap();
    assert!((log10 + 360.934_964_801_113_45).abs() <= 1e-10, "{log10}");
    // No discordant pair is exactly 1, and not a p near it.
    let (first, second) = table_of(0, 0, 3, 3);
    let lines = read(&[&scratch.cell("a", &first), &scratch.cell("b", &second)]);
    assert_eq!(of_line(&lines, "pair")[0]["p"], 1.0);
}

/// **A cell's interval is the Wilson score interval at 95 percent**, each
/// end the value computed apart in 60-digit decimals from the formula, with
/// z = 1.959963984540054. **An end that is exact is written exact**: the low
/// end is 0 where no task passed and the high end 1 where every task did,
/// at counts where f64 alone gives 5.6e-17 and 0.9999999999999999. The edges
/// stand among them: no pass, every task a pass, and one task. The verb
/// writes the same two ends.
///
/// Perturbation: take z as 1.96; leave z^2/2n out of the centre; leave
/// z^2/4n^2 out from under the root; write the low end, or the high end, as
/// f64 gives it; swap the ends. Each fails this. Watched under each.
#[test]
fn the_wilson_interval_matches_values_computed_apart() {
    // (passed, tasks, low, high)
    let table: [(u64, u64, f64, f64); 16] = [
        (0, 1, 0.0, 0.793_450_685_622_762_6),
        (1, 1, 0.206_549_314_377_237_43, 1.0),
        (0, 3, 0.0, 0.561_497_031_755_045_4),
        (3, 3, 0.438_502_968_244_954_6, 1.0),
        (0, 5, 0.0, 0.434_482_464_783_174_76),
        (5, 5, 0.565_517_535_216_825_2, 1.0),
        (0, 10, 0.0, 0.277_532_799_862_889_2),
        (10, 10, 0.722_467_200_137_110_8, 1.0),
        (1, 2, 0.094_531_205_734_230_73, 0.905_468_794_265_769_3),
        (3, 4, 0.300_641_842_582_401_9, 0.954_412_739_190_299_4),
        (2, 5, 0.117_620_774_232_647_91, 0.769_275_718_723_987),
        (7, 10, 0.396_778_147_461_145_35, 0.892_208_732_593_699),
        (143, 163, 0.818_076_955_868_025_2, 0.919_149_875_336_975_8),
        (500, 1000, 0.469_069_600_368_104_2, 0.530_930_399_631_895_8),
        (
            1,
            1000,
            0.000_176_546_370_626_078_04,
            0.005_642_558_597_957_935,
        ),
        (0, 163, 0.0, 0.023_024_605_801_502_684),
    ];
    for (passed, tasks, low, high) in table {
        let (read_low, read_high) = weaver_analysis::cells::wilson(passed, tasks).unwrap();
        let at = format!("{passed} of {tasks}");
        assert!(
            (read_low - low).abs() <= 1e-12,
            "{at}: {read_low} against {low}"
        );
        assert!(
            (read_high - high).abs() <= 1e-12,
            "{at}: {read_high} against {high}"
        );
        assert!(
            0.0 <= read_low && read_low < read_high && read_high <= 1.0,
            "{at}"
        );
        if passed == 0 {
            assert_eq!(read_low, 0.0, "{at}: the exact end");
        }
        if passed == tasks {
            assert_eq!(read_high, 1.0, "{at}: the exact end");
        }
    }
    assert_eq!(
        weaver_analysis::cells::wilson(0, 0),
        None,
        "no count, no interval"
    );
    assert_eq!(weaver_analysis::cells::wilson(2, 1), None);

    // The verb writes the function's two ends, low first.
    let scratch = Scratch::new("wilson");
    let (first, second) = table_of(0, 3, 7, 0);
    let lines = read(&[&scratch.cell("a", &first), &scratch.cell("b", &second)]);
    let cells = of_line(&lines, "cell");
    assert_eq!(
        (cells[0]["passed"].as_u64(), cells[0]["tasks"].as_u64()),
        (Some(10), Some(10))
    );
    assert_eq!(cells[0]["rate"], 1.0);
    let ends = |cell: &Value| {
        (
            cell["wilson_95"][0].as_f64().unwrap(),
            cell["wilson_95"][1].as_f64().unwrap(),
        )
    };
    assert_eq!(
        ends(cells[0]),
        weaver_analysis::cells::wilson(10, 10).unwrap()
    );
    assert_eq!(ends(cells[0]).1, 1.0);
    assert_eq!(cells[1]["rate"], 0.7);
    assert_eq!(
        ends(cells[1]),
        weaver_analysis::cells::wilson(7, 10).unwrap()
    );
    assert!((ends(cells[1]).0 - 0.396_778_147_461_145_35).abs() <= 1e-12);
    assert_eq!(cells[0]["wilson_95"].as_array().unwrap().len(), 2);
}

/// **A real scored file reads as a cell**: `s121`'s configuration 1, the
/// file `tests/bar.rs` holds by its sha256, against itself under two names.
/// Its 163 tasks are read by `status`, 143 pass, no pair is discordant, and
/// its interval is the value computed apart. The header names the file by
/// the sha256 it is pinned by.
///
/// Perturbation: ask a `first_status` of every line, and this fails.
/// Watched.
#[test]
fn a_real_scored_file_reads_as_a_cell() {
    assert_eq!(sha(S121), S121_SHA256);
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/s121-config1-scores.jsonl");
    // The same tasks in the reverse order: a pair is made by the task's
    // name, whatever its place.
    let scratch = Scratch::new("real");
    let reversed: String = S121.lines().rev().map(|line| format!("{line}\n")).collect();
    let lines = read(&[
        &format!("s121={}", path.display()),
        &scratch.cell("again", &reversed),
    ]);
    assert_eq!(lines[0]["header"]["records"][0]["sha256"], S121_SHA256);
    assert_eq!(lines[0]["header"]["records"][0]["bytes"], S121.len());
    assert_eq!(of_line(&lines, "task").len(), 163);
    let pair = of_line(&lines, "pair")[0];
    assert_eq!(pair["tasks"], 163);
    assert_eq!(pair["both_pass"], 143);
    assert_eq!(pair["both_fail"], 20);
    assert_eq!(
        (pair["gained"].as_u64(), pair["lost"].as_u64()),
        (Some(0), Some(0))
    );
    assert_eq!(pair["p"], 1.0);
    assert_eq!(pair["only_first"], json!([]));
    for cell in of_line(&lines, "cell") {
        assert_eq!(cell["tasks"], 163);
        assert_eq!(cell["passed"], 143);
        assert_eq!(cell["read"], json!({"status": 163}));
        assert_eq!(
            cell["verdicts"],
            json!({"error": 2, "fail": 18, "pass": 143})
        );
        let low = cell["wilson_95"][0].as_f64().unwrap();
        let high = cell["wilson_95"][1].as_f64().unwrap();
        assert!((low - 0.818_076_955_868_025_2).abs() <= 1e-12, "{low}");
        assert!((high - 0.919_149_875_336_975_8).abs() <= 1e-12, "{high}");
    }
}

/// **Two cells that hold no task in common are not compared, and no reading
/// says they were.** A pair the caller named refuses, naming the pair and
/// how many tasks stand in each cell alone. A pair taken because none was
/// named carries a `null` p beside its counts, where another pair of the
/// reading holds a task in common. A reading in which no pair does refuses.
/// A p of 1 stands only where the pair holds a task and none is discordant,
/// one task being enough.
///
/// Perturbation: test a pair over no task; let a named pair over no task
/// through; refuse a pair that was not named as a named one is; write a
/// reading in which no pair holds a task; refuse where any pair holds none.
/// Each fails this. Watched under each.
#[test]
fn two_cells_with_no_task_in_common_are_not_compared() {
    let scratch = Scratch::new("apart");
    let a = scratch.cell("a", &scored(&[("inv/1", "pass"), ("inv/2", "fail")]));
    let b = scratch.cell("b", &scored(&[("inv/1", "fail"), ("inv/2", "fail")]));
    // Another benchmark's file, or the same tasks under other names.
    let c = scratch.cell(
        "c",
        &scored(&[
            ("other-1", "pass"),
            ("other-2", "fail"),
            ("other-3", "pass"),
        ]),
    );

    // Two cells, no pair named: the one pair holds no task.
    assert_eq!(
        refusal(&[&a, &c]),
        "no two of the cells hold a task in common, so no pair is compared"
    );
    // The pair named.
    assert_eq!(
        refusal(&[&a, &c, "--pair", "a,c"]),
        "--pair a,c: the two cells hold no task in common (2 tasks stand in the first alone \
         and 3 in the second alone)"
    );
    assert_eq!(
        refusal(&[&a, &b, &c, "--pair", "a,b", "--pair", "c,b"]),
        "--pair c,b: the two cells hold no task in common (3 tasks stand in the first alone \
         and 2 in the second alone)"
    );

    // Three cells, no pair named: one pair holds tasks and is tested, and
    // each of the two that hold none says `null`, with its counts.
    let lines = read(&[&a, &b, &c]);
    let pairs = of_line(&lines, "pair");
    assert_eq!(pairs.len(), 3);
    assert_eq!(
        (&pairs[0]["first"], &pairs[0]["second"]),
        (&json!("a"), &json!("b"))
    );
    assert_eq!(pairs[0]["tasks"], 2);
    assert_eq!(pairs[0]["p"], 1.0, "one loss of two tasks");
    for (pair, first) in [(pairs[1], "a"), (pairs[2], "b")] {
        assert_eq!(
            (&pair["first"], &pair["second"]),
            (&json!(first), &json!("c"))
        );
        assert!(
            ["p", "log10_p", "first_rate", "second_rate"]
                .iter()
                .all(|member| {
                    pair.as_object().unwrap().contains_key(*member) && pair[member].is_null()
                }),
            "{pair}"
        );
        for count in ["tasks", "both_pass", "both_fail", "gained", "lost"] {
            assert_eq!(pair[count], 0, "{count}");
        }
        assert_eq!(pair["only_first"], json!(["inv/1", "inv/2"]));
        assert_eq!(
            pair["only_second"],
            json!(["other-1", "other-2", "other-3"])
        );
    }
    // The pair that holds tasks, named alone, is tested as before.
    let lines = read(&[&a, &b, &c, "--pair", "a,b"]);
    assert_eq!(of_line(&lines, "pair").len(), 1);
    assert_eq!(of_line(&lines, "pair")[0]["lost"], 1);

    // One task in common is a pair: no discordant task there, and p is 1.
    let d = scratch.cell("d", &scored(&[("inv/2", "fail"), ("other-9", "pass")]));
    let lines = read(&[&a, &d, "--pair", "a,d"]);
    let pair = of_line(&lines, "pair")[0];
    assert_eq!(pair["tasks"], 1);
    assert_eq!((&pair["gained"], &pair["lost"]), (&json!(0), &json!(0)));
    assert_eq!(pair["p"], 1.0);
}

/// **A pair's two rates are over the tasks its test is over**, those both
/// cells hold, and a cell's own rate is over its own tasks. Where the two
/// stand over different tasks **the cell's line names the cells whose tasks
/// are not its own**. Cells that hold the same tasks, in whatever order,
/// carry no such member.
///
/// Perturbation: write the cells' own rates on the pair; swap the two; read
/// a cell with as many tasks as another as holding the same; compare the
/// tasks in their order; leave the member off. Each fails this. Watched under
/// each.
#[test]
fn a_pair_s_rates_are_over_the_tasks_it_is_tested_on() {
    let scratch = Scratch::new("rates");
    let a = scratch.cell(
        "a",
        &scored(&[
            ("inv/1", "pass"),
            ("inv/2", "fail"),
            ("inv/3", "pass"),
            ("inv/4", "pass"),
            ("inv/5", "pass"),
        ]),
    );
    let b = scratch.cell(
        "b",
        &scored(&[
            ("inv/4", "fail"),
            ("inv/3", "fail"),
            ("inv/2", "fail"),
            ("inv/1", "pass"),
        ]),
    );
    // As many tasks as `b`, and one of them another.
    let c = scratch.cell(
        "c",
        &scored(&[
            ("inv/1", "pass"),
            ("inv/2", "pass"),
            ("inv/3", "pass"),
            ("inv/9", "fail"),
        ]),
    );
    // The tasks of `b` in another order.
    let d = scratch.cell(
        "d",
        &scored(&[
            ("inv/1", "pass"),
            ("inv/2", "pass"),
            ("inv/3", "fail"),
            ("inv/4", "fail"),
        ]),
    );
    let lines = read(&[&a, &b, &c, &d, "--pair", "a,b", "--pair", "b,a"]);
    let pairs = of_line(&lines, "pair");
    assert_eq!(pairs[0]["tasks"], 4);
    assert_eq!(
        (&pairs[0]["first_rate"], &pairs[0]["second_rate"]),
        (&json!(0.75), &json!(0.25))
    );
    assert_eq!(
        (&pairs[1]["first_rate"], &pairs[1]["second_rate"]),
        (&json!(0.25), &json!(0.75))
    );
    let cells = of_line(&lines, "cell");
    assert_eq!(cells[0]["rate"], 0.8, "over its own five");
    let differ: Vec<&Value> = cells
        .iter()
        .map(|cell| &cell["tasks_differ_from"])
        .collect();
    assert_eq!(
        differ,
        [
            &json!(["b", "c", "d"]),
            &json!(["a", "c"]),
            &json!(["a", "b", "d"]),
            &json!(["a", "c"])
        ]
    );
    let lines = read(&[&b, &d]);
    for cell in of_line(&lines, "cell") {
        assert!(cell.get("tasks_differ_from").is_none(), "{cell}");
    }
}
