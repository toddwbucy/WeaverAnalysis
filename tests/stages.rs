//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! The watches of `stages`, per `weaver-analysis-Spec` section 11 as of
//! 2026-12-24.
//!
//! **Every record here is built in the test, to the trace Spec**: a
//! `loop.ask` as `weaver-trace-Spec` section 3 has it and a `query` ask's
//! arguments and value as `weaver-harness-loop-contract` section 2.2, row
//! 10, has them, both read at WeaverAgent `daa11927`. No real trace was at
//! hand, and none is read here. The query names, `docs_search` and
//! `tool_results`, and the column `ok` are invented: no document names the
//! agent's.

use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use weaver_analysis::stages::{Asked, Results, Stages, Verdict};
use weaver_analysis::stream::Reader;

const DOCS: &str = "docs_search";
const RESULTS: &str = "tool_results";

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-stages-{}-{}",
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

/// One run's lines, numbered in order from 0, each with its envelope whole.
struct Run {
    run: &'static str,
    lines: Vec<String>,
}

impl Run {
    fn new(run: &'static str) -> Self {
        let mut new = Self {
            run,
            lines: Vec::new(),
        };
        new.raw("", "load", r#"{"composer":{"binary":"w"}}"#);
        new
    }

    /// A line whose payload is written as given.
    fn raw(&mut self, turn: &str, kind: &str, payload: &str) -> &mut Self {
        let turn = match turn {
            "" => String::new(),
            turn => format!(r#""turn":"{turn}","#),
        };
        self.lines.push(format!(
            "{{\"session\":\"s\",\"run\":\"{}\",{turn}\"sequence\":\"{}\",\"kind\":\"{kind}\",\
             \"subsystem\":\"harness\",\"causal_parent\":\"0\",\"wall_ms\":1,\
             \"monotonic_ns\":\"1\",\"payload\":{payload}}}",
            self.run,
            self.lines.len()
        ));
        self
    }

    /// A line with no `payload` member at all.
    fn bare(&mut self, turn: &str, kind: &str) -> &mut Self {
        self.raw(turn, kind, "0");
        let line = self.lines.pop().unwrap();
        let cut = line.strip_suffix(",\"payload\":0}").unwrap();
        self.lines.push(format!("{cut}}}"));
        self
    }

    fn put(&mut self, turn: &str, kind: &str, payload: &Value) -> &mut Self {
        self.raw(turn, kind, &payload.to_string())
    }

    /// A loop's turn holding these asks, closed with a reply.
    fn turn(&mut self, turn: &str, asks: &[Value]) -> &mut Self {
        self.put(turn, "turn.started", &json!({"request": "q"}));
        for ask in asks {
            self.put(turn, "loop.ask", ask);
        }
        self.put(
            turn,
            "turn.closed",
            &json!({"close": "clean", "reply": {"decode": 1}}),
        )
    }

    fn unload(&mut self) -> &mut Self {
        self.raw("", "unload", "{}")
    }

    fn text(&self) -> String {
        self.lines.iter().map(|line| format!("{line}\n")).collect()
    }
}

/// A `query` ask's record: its name and its value.
fn query(name: &str, value: Value) -> Value {
    json!({"ask": "query", "tag": 0, "arguments": {"name": name, "params": {"q": "x"}},
           "value": value})
}

/// An answer: its columns and its rows.
fn answer(columns: &[&str], rows: Value) -> Value {
    json!({"columns": columns, "rows": rows, "more": false})
}

/// An answer the member cut at its bound: `more` is `true`.
fn cut_answer(columns: &[&str], rows: Value) -> Value {
    json!({"columns": columns, "rows": rows, "more": true})
}

/// A line's members, by name.
fn members(line: &Value) -> Vec<String> {
    line.as_object().unwrap().keys().cloned().collect()
}

/// What `runs` says of each run of a record: `loaded`, `unloaded`, `whole`.
fn runs_say(path: &str) -> Vec<(String, Value, Value, Value)> {
    let output = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["runs", path])
        .output()
        .unwrap();
    assert!(output.status.success());
    lines_of(&output)
        .iter()
        .map(|line| {
            (
                line["run"].as_str().unwrap().to_string(),
                line["loaded"].clone(),
                line["unloaded"].clone(),
                line["whole"].clone(),
            )
        })
        .collect()
}

/// A `decode` ask, which is no query.
fn decode() -> Value {
    json!({"ask": "decode", "tag": 1, "arguments": {"delta": []}, "value": {"decode": 1}})
}

const NAMED: [&str; 8] = [
    "--docs",
    DOCS,
    "--results",
    RESULTS,
    "--failed-column",
    "ok",
    "--failed-value",
    "0",
];

fn verb(arguments: &[&str]) -> Output {
    let mut all = vec!["stages"];
    all.extend(arguments);
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(all)
        .output()
        .unwrap()
}

/// The reading's lines for a record, under these flags.
fn read(record: &str, flags: &[&str]) -> Vec<Value> {
    let scratch = Scratch::new();
    let path = scratch.write("record.ndjson", record);
    let mut arguments = vec![path.as_str()];
    arguments.extend(flags);
    let output = verb(&arguments);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    lines_of(&output)
}

fn lines_of(output: &Output) -> Vec<Value> {
    String::from_utf8(output.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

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

/// Seen, Asked and Found, each absent where its names were not given.
type Three = (Option<bool>, Option<bool>, Option<bool>);

/// A turn's three stages, as the line carries them.
fn stages_of(line: &Value) -> Three {
    (
        line["seen"].as_bool(),
        line["asked"].as_bool(),
        line["found"].as_bool(),
    )
}

/// Of how many turns a total says a stage `true`, `false` and not at all.
fn said(total: &Value, stage: &str) -> [u64; 3] {
    ["true", "false", "unsaid"].map(|count| total[stage][count].as_u64().unwrap())
}

/// The counts of a tally, in the order the Spec names them.
fn forms(tally: &Value) -> [u64; 5] {
    ["asks", "answered", "refused", "unanswered", "unread"].map(|m| tally[m].as_u64().unwrap())
}

/// **The three stages are read for each turn and totalled for the run**,
/// each by itself. Turn 1 sees a failed result, asks the docs search and
/// finds nothing. Turn 2 asks and finds a row, having seen no failure. Turn
/// 3 sees a failure and asks nothing. Turn 4 reads results that all passed.
/// Turn 5 holds a decode alone. The first line says by which names the
/// lines were counted and carries the header, and each run's total follows
/// its turns.
///
/// Perturbation: call an answer with no row found; read a failure from any
/// column; call a turn found only where it is seen; leave a turn's count out
/// of the run's sum; leave the names off the first line; name no run in the
/// header. Each fails this. Watched under each.
#[test]
fn the_three_stages_are_read_for_each_turn_and_totalled() {
    let mut run = Run::new("r-1");
    run.turn(
        "t-1",
        &[
            query(RESULTS, answer(&["id", "ok"], json!([[1, 1], [2, 0]]))),
            query(DOCS, answer(&["title", "body"], json!([]))),
            decode(),
        ],
    )
    .turn(
        "t-2",
        &[
            query(DOCS, answer(&["title", "body"], json!([["a", "b"]]))),
            decode(),
        ],
    )
    .turn(
        "t-3",
        &[query(RESULTS, answer(&["id", "ok"], json!([[0, 0]])))],
    )
    .turn(
        "t-4",
        &[query(
            RESULTS,
            answer(&["id", "ok"], json!([[0, 1], [7, 1]])),
        )],
    )
    .turn("t-5", &[decode()])
    .unload();
    let text = run.text();
    let lines = read(&text, &NAMED);
    let kinds: Vec<&str> = lines.iter().map(|l| l["line"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        ["stages", "turn", "turn", "turn", "turn", "turn", "total"]
    );
    let header = &lines[0]["header"];
    assert_eq!(header["verb"], "stages");
    assert_eq!(header["runs"], json!(["r-1"]));
    assert_eq!(header["facts"], json!([{"run": "r-1", "opening": "load"}]));
    assert_eq!(header["feeds"], json!([{"form": "record"}]));
    assert_eq!(
        header["records"],
        json!([{"sha256": format!("{:x}", Sha256::digest(text.as_bytes())), "bytes": text.len()}])
    );
    assert!(lines[1..].iter().all(|line| line.get("header").is_none()));
    assert_eq!(lines[0]["docs"], DOCS);
    assert_eq!(
        lines[0]["results"],
        json!({"query": RESULTS, "column": "ok", "value": 0})
    );

    let turns = of_line(&lines, "turn");
    let read: Vec<(&str, Three)> = turns
        .iter()
        .map(|line| (line["turn"].as_str().unwrap(), stages_of(line)))
        .collect();
    let t = Some(true);
    let f = Some(false);
    assert_eq!(
        read,
        [
            ("t-1", (t, t, f)),
            ("t-2", (f, t, t)),
            ("t-3", (t, f, f)),
            ("t-4", (f, f, f)),
            ("t-5", (f, f, f)),
        ]
    );
    for line in &turns {
        assert_eq!(line["run"], "r-1");
        assert!(
            line.get("turn_kind").is_none(),
            "a loop's turn says nothing"
        );
    }
    assert_eq!(forms(&turns[0]["results"]), [1, 1, 0, 0, 0]);
    assert_eq!(turns[0]["results"]["failed"], 1);
    assert_eq!(forms(&turns[0]["docs"]), [1, 1, 0, 0, 0]);
    assert_eq!(turns[0]["docs"]["with_rows"], 0);
    assert_eq!(turns[1]["docs"]["with_rows"], 1);
    assert_eq!(turns[3]["results"]["failed"], 0);
    assert_eq!(forms(&turns[4]["docs"]), [0, 0, 0, 0, 0]);

    let total = of_line(&lines, "total")[0];
    assert_eq!(total["run"], "r-1");
    assert_eq!(total["turns"], 5);
    assert_eq!(said(total, "seen"), [2, 3, 0]);
    assert_eq!(said(total, "asked"), [2, 3, 0]);
    assert_eq!(said(total, "found"), [1, 4, 0]);
    assert_eq!(forms(&total["results"]), [3, 3, 0, 0, 0]);
    assert_eq!(total["results"]["failed"], 2);
    assert_eq!(total["results"]["without_column"], 0);
    assert_eq!(forms(&total["docs"]), [2, 2, 0, 0, 0]);
    assert_eq!(total["docs"]["with_rows"], 1);
    assert_eq!(
        total["queries"],
        json!([{"name": RESULTS, "asks": 3}, {"name": DOCS, "asks": 2}])
    );
    assert_eq!(total["unnamed"], 0);
    assert_eq!(total["without_turn"], 0);
    assert!(total.get("unvouched").is_none(), "a bare record vouches");
}

/// **A stage whose names are not given is not read, and its members are
/// absent**, never `false`. With no name at all the reading lists every turn
/// and each run's total names every query its asks named, which is where a
/// caller finds the names. With the docs search alone Asked and Found stand
/// and Seen does not, and with the results alone Seen stands.
///
/// Perturbation: write `false` for a stage whose names were not given; leave
/// the query names off the total. Each fails this. Watched under each.
#[test]
fn a_stage_whose_names_are_not_given_has_no_member() {
    let mut run = Run::new("r-1");
    run.turn(
        "t-1",
        &[
            query(RESULTS, answer(&["ok"], json!([[0]]))),
            query(DOCS, answer(&["title"], json!([["a"]]))),
            query("another", Value::Null),
            query(DOCS, answer(&["title"], json!([]))),
        ],
    )
    .unload();
    let text = run.text();

    let lines = read(&text, &[]);
    assert_eq!(members(&lines[0]), ["header", "line"]);
    assert_eq!(
        members(&lines[1]),
        [
            "line",
            "loop_asks_unread",
            "run",
            "turn",
            "unnamed",
            "whole"
        ]
    );
    assert_eq!(
        members(&lines[2]),
        [
            "line",
            "loaded",
            "loop_asks",
            "loop_asks_unread",
            "queries",
            "run",
            "turns",
            "unloaded",
            "unnamed",
            "whole",
            "whole_turns",
            "without_turn"
        ]
    );
    assert_eq!(
        lines[2]["queries"],
        json!([{"name": RESULTS, "asks": 1}, {"name": DOCS, "asks": 2},
               {"name": "another", "asks": 1}])
    );

    let lines = read(&text, &["--docs", DOCS]);
    assert_eq!(members(&lines[0]), ["docs", "header", "line"]);
    assert_eq!(
        members(&lines[1]),
        [
            "asked",
            "docs",
            "found",
            "line",
            "loop_asks_unread",
            "run",
            "turn",
            "unnamed",
            "whole"
        ]
    );
    assert_eq!(stages_of(&lines[1]), (None, Some(true), Some(true)));
    assert_eq!(said(&lines[2], "asked"), [1, 0, 0]);
    assert_eq!(said(&lines[2], "found"), [1, 0, 0]);
    assert!(lines[2].get("seen").is_none() && lines[2].get("results").is_none());

    let lines = read(
        &text,
        &[
            "--failed-value",
            "0",
            "--results",
            RESULTS,
            "--failed-column",
            "ok",
        ],
    );
    assert_eq!(members(&lines[0]), ["header", "line", "results"]);
    assert_eq!(
        members(&lines[1]),
        [
            "line",
            "loop_asks_unread",
            "results",
            "run",
            "seen",
            "turn",
            "unnamed",
            "whole"
        ]
    );
    assert_eq!(stages_of(&lines[1]), (Some(true), None, None));
    assert_eq!(said(&lines[2], "seen"), [1, 0, 0]);
    assert!(lines[2].get("asked").is_none() && lines[2].get("docs").is_none());
}

/// **An ask's form is one of four, by its `value`**: answered, an object
/// holding a list at `rows`; refused, an object holding `refused` and no
/// such list; unanswered, `null`; and unread, anything else: no `value`, the
/// digest form, a value that does not read, a string, a list, an object
/// holding neither member, one whose `rows` is no list and one whose `rows`
/// holds a row that is no list. **Asked is true whatever the form**, Found
/// is true only of an answer that holds a row, and Found has no member where
/// the value is unread.
///
/// Perturbation: count a `null` as an answer; count a refusal as unread;
/// pass an unread ask over uncounted; call a turn asked only where the search
/// answered; take a row that is no list. Each fails this. Watched under each.
#[test]
fn an_ask_is_counted_by_the_form_of_its_value() {
    let ask = |value: &str| -> String {
        format!(r#"{{"ask":"query","tag":0,"arguments":{{"name":"{DOCS}","params":{{}}}}{value}}}"#)
    };
    let cases: [(&str, &str, [u64; 5], bool); 14] = [
        ("t-01", r#","value":null"#, [1, 0, 0, 1, 0], false),
        (
            "t-02",
            r#","value":{"refused":"unknown-query"}"#,
            [1, 0, 1, 0, 0],
            false,
        ),
        (
            "t-03",
            r#","value":{"columns":["a"],"rows":[],"more":false}"#,
            [1, 1, 0, 0, 0],
            false,
        ),
        (
            "t-04",
            r#","value":{"columns":["a"],"rows":[["x"]],"more":false}"#,
            [1, 1, 0, 0, 0],
            true,
        ),
        ("t-05", "", [1, 0, 0, 0, 1], false),
        (
            "t-06",
            r#","value_sha256":"abababab","value_bytes":70000"#,
            [1, 0, 0, 0, 1],
            false,
        ),
        ("t-07", r#","value":"rows""#, [1, 0, 0, 0, 1], false),
        ("t-08", r#","value":[["x"]]"#, [1, 0, 0, 0, 1], false),
        ("t-09", r#","value":{"more":false}"#, [1, 0, 0, 0, 1], false),
        (
            "t-10",
            r#","value":{"rows":{"0":["x"]},"columns":["a"]}"#,
            [1, 0, 0, 0, 1],
            false,
        ),
        (
            "t-11",
            r#","value":{"columns":["a"],"rows":[[1e999]],"more":false}"#,
            [1, 0, 0, 0, 1],
            false,
        ),
        // `rows` decides: an object holding both is an answer.
        (
            "t-12",
            r#","value":{"refused":"bound","rows":[[1]]}"#,
            [1, 1, 0, 0, 0],
            true,
        ),
        // A row that is no list: the value is of no form, with or without
        // a `refused` beside it.
        (
            "t-13",
            r#","value":{"columns":["a"],"rows":[["x"],{"a":1}],"more":false}"#,
            [1, 0, 0, 0, 1],
            false,
        ),
        (
            "t-14",
            r#","value":{"refused":"bound","rows":[5]}"#,
            [1, 0, 0, 0, 1],
            false,
        ),
    ];
    let mut run = Run::new("r-1");
    for (turn, value, _, _) in &cases {
        run.put(turn, "turn.started", &json!({"request": "q"}));
        run.raw(turn, "loop.ask", &ask(value));
        run.put(
            turn,
            "turn.closed",
            &json!({"close": "clean", "reply": null}),
        );
    }
    run.unload();
    let lines = read(&run.text(), &["--docs", DOCS]);
    let turns = of_line(&lines, "turn");
    assert_eq!(turns.len(), cases.len());
    let mut sum = [0u64; 5];
    for (line, (turn, value, expected, found)) in turns.iter().zip(&cases) {
        assert_eq!(line["turn"], *turn);
        assert_eq!(forms(&line["docs"]), *expected, "{turn}: {value}");
        assert_eq!(line["asked"], true, "{turn}: the loop asked");
        // An unread value says nothing of a row, so Found has no member.
        let said = match expected[4] {
            0 => json!(*found),
            _ => Value::Null,
        };
        assert_eq!(line["found"], said, "{turn}: {value}");
        assert_eq!(line["docs"]["with_rows"], u64::from(*found), "{turn}");
        for (at, count) in expected.iter().enumerate() {
            sum[at] += count;
        }
    }
    let total = of_line(&lines, "total")[0];
    assert_eq!(forms(&total["docs"]), sum);
    assert_eq!(sum, [14, 3, 1, 1, 9]);
    assert_eq!(
        sum[1..].iter().sum::<u64>(),
        sum[0],
        "each ask has one form"
    );
    assert_eq!(said(total, "asked"), [14, 0, 0]);
    assert_eq!(said(total, "found"), [2, 3, 9]);
}

/// **Seen reads the column named, for the value named.** A column's name may
/// repeat and every one of the name is read; another column holding the
/// value is not; a row shorter than the columns holds nothing there, and an
/// answer holding a row that is no list is unread. The value is equal as JSON values are: the integer 0 is
/// not the string `"0"`, nor `false`, nor `null`. An answer whose `columns`
/// hold no column of the name is counted as `without_column` and says
/// nothing of Seen, as an answer cut at its bound with no failed row does,
/// and a refusal or a `null` says the loop was shown none.
///
/// Perturbation: read only the first column of the name; compare a value by
/// its spelling; leave `without_column` uncounted; read the value named as a
/// string always. Each fails this. Watched under each.
#[test]
fn seen_reads_the_column_named_for_the_value_named() {
    let (t, f) = (Some(true), Some(false));
    let cases: Vec<(&str, Value, Option<bool>, u64)> = vec![
        ("t-01", answer(&["id", "ok"], json!([[0, 1], [1, 0]])), t, 0),
        // The value stands in another column.
        ("t-02", answer(&["id", "ok"], json!([[0, 1]])), f, 0),
        // The name repeats, and the later column holds it.
        (
            "t-03",
            answer(&["ok", "id", "ok"], json!([[1, 5, 0]])),
            t,
            0,
        ),
        (
            "t-04",
            answer(&["ok", "id", "ok"], json!([[1, 0, 1]])),
            f,
            0,
        ),
        // Values that are not the integer 0.
        (
            "t-05",
            answer(
                &["ok"],
                json!([["0"], [false], [null], [[0]], [{"ok": 0}], [10]]),
            ),
            f,
            0,
        ),
        // A row that is no list: the value is unread, and says nothing.
        (
            "t-06",
            answer(&["id", "ok"], json!([0, [0], {"ok": 0}])),
            None,
            0,
        ),
        // No column of the name: nothing says whether a result failed.
        (
            "t-07",
            answer(&["id", "OK", "ok "], json!([[0, 0, 0]])),
            None,
            1,
        ),
        ("t-08", json!({"rows": [[0]]}), None, 1),
        ("t-09", json!({"columns": "ok", "rows": [[0]]}), None, 1),
        // The member's own answer that the loop was shown nothing.
        ("t-10", json!({"refused": "engine"}), f, 0),
        ("t-11", Value::Null, f, 0),
        // The answer was cut at its bound with no failed row in the part
        // held: a row it does not carry may hold one.
        (
            "t-12",
            json!({"columns": ["ok"], "rows": [[1]], "more": true}),
            None,
            0,
        ),
        // A row that ends before the column holds nothing there.
        ("t-13", answer(&["id", "ok"], json!([[0]])), f, 0),
    ];
    let mut run = Run::new("r-1");
    for (turn, value, _, _) in &cases {
        run.turn(turn, &[query(RESULTS, value.clone())]);
    }
    run.unload();
    let text = run.text();
    let lines = read(&text, &NAMED);
    let turns = of_line(&lines, "turn");
    for (line, (turn, value, seen, without)) in turns.iter().zip(&cases) {
        assert_eq!(line["turn"], *turn);
        assert_eq!(stages_of(line).0, *seen, "{turn}: {value}");
        assert_eq!(line["results"]["failed"], u64::from(*seen == t), "{turn}");
        assert_eq!(
            line["results"]["without_column"], *without,
            "{turn}: {value}"
        );
        assert_eq!(stages_of(line).1, Some(false), "{turn}: no docs search");
    }
    let total = of_line(&lines, "total")[0];
    assert_eq!(said(total, "seen"), [2, 6, 5]);
    assert_eq!(total["results"]["without_column"], 3);
    assert_eq!(forms(&total["results"]), [13, 10, 1, 1, 1]);

    // **`--failed-value` is JSON where it is JSON, and the string it is
    // where it is not.** Each value named finds the one turn that holds it.
    let held: [(&str, Value, &str); 6] = [
        ("t-1", json!(0), "0"),
        ("t-2", json!("0"), "\"0\""),
        ("t-3", json!("failed"), "failed"),
        (
            "t-5",
            json!({"exit": 2, "ok": false}),
            r#"{"ok":false,"exit":2}"#,
        ),
        ("t-6", json!(-1), "-1"),
        ("t-7", json!("not json {"), "not json {"),
    ];
    let mut run = Run::new("r-1");
    for (turn, value, _) in &held {
        run.turn(turn, &[query(RESULTS, answer(&["ok"], json!([[value]])))]);
    }
    run.unload();
    let text = run.text();
    for (turn, value, named) in &held {
        let lines = read(
            &text,
            &[
                "--results",
                RESULTS,
                "--failed-column",
                "ok",
                "--failed-value",
                named,
            ],
        );
        assert_eq!(lines[0]["results"]["value"], *value, "{named}");
        let seen: Vec<&str> = of_line(&lines, "turn")
            .iter()
            .filter(|line| line["seen"] == true)
            .map(|line| line["turn"].as_str().unwrap())
            .collect();
        assert_eq!(seen, [*turn], "{named}");
    }
}

/// **A query ask is told by its `ask`, and its query by its `arguments`'
/// `name`**, each read as the string it holds: an escaped spelling of
/// `query` is the same ask, and an ask of another name that names the docs
/// search in its arguments is no query. A query ask whose arguments name no
/// query, absent, in the digest form, or with a `name` that is no string, is
/// counted as `unnamed`. A payload that is no object holds no ask. Only the
/// query named counts for a stage, and the total names every query asked, in
/// the order each was first asked.
///
/// Perturbation: read `ask` by its spelling; read any ask naming the query;
/// leave an unnamed ask uncounted; count a query of another name for the docs
/// search; order the names by byte; leave the turns' unnamed asks out of the
/// total. Each fails this. Watched under each.
#[test]
fn a_query_ask_is_told_by_its_ask_and_its_name() {
    let rows = r#"{"columns":["a"],"rows":[["x"]],"more":false}"#;
    let mut run = Run::new("r-1");
    run.put("t-1", "turn.started", &json!({"request": "q"}))
        // An escaped spelling of `query`, and of the name.
        .raw(
            "t-1",
            "loop.ask",
            &format!(
                r#"{{"ask":"qu\u0065ry","tag":0,"arguments":{{"name":"docs_s\u0065arch","params":{{}}}},"value":{rows}}}"#
            ),
        )
        .put(
            "t-1",
            "turn.closed",
            &json!({"close": "clean", "reply": null}),
        );
    run.put("t-2", "turn.started", &json!({"request": "q"}));
    for payload in [
        // Asks that are no query.
        format!(r#"{{"ask":"read","tag":0,"arguments":{{"name":"{DOCS}"}},"value":{rows}}}"#),
        format!(r#"{{"ask":["query"],"tag":0,"arguments":{{"name":"{DOCS}"}},"value":{rows}}}"#),
        format!(r#"{{"tag":0,"arguments":{{"name":"{DOCS}"}},"value":{rows}}}"#),
        r#"["query"]"#.to_string(),
        r#""query""#.to_string(),
        // Query asks that name no query.
        format!(r#"{{"ask":"query","tag":0,"value":{rows}}}"#),
        format!(
            r#"{{"ask":"query","tag":0,"arguments_sha256":"cdcdcdcd","arguments_bytes":9,"value":{rows}}}"#
        ),
        format!(r#"{{"ask":"query","tag":0,"arguments":{{"name":7}},"value":{rows}}}"#),
        format!(r#"{{"ask":"query","tag":0,"arguments":["{DOCS}"],"value":{rows}}}"#),
        // Queries of other names.
        format!(r#"{{"ask":"query","tag":0,"arguments":{{"name":"zeta"}},"value":{rows}}}"#),
        format!(r#"{{"ask":"query","tag":0,"arguments":{{"name":"alpha"}},"value":{rows}}}"#),
        format!(r#"{{"ask":"query","tag":0,"arguments":{{"name":"zeta"}},"value":{rows}}}"#),
        format!(r#"{{"ask":"query","tag":0,"arguments":{{"name":"{DOCS} "}},"value":{rows}}}"#),
    ] {
        run.raw("t-2", "loop.ask", &payload);
    }
    run.put(
        "t-2",
        "turn.closed",
        &json!({"close": "clean", "reply": null}),
    )
    // A turn whose every ask reads, each a query of another name.
    .turn(
        "t-3",
        &[
            query("alpha", Value::Null),
            query("docs_search ", Value::Null),
        ],
    )
    .unload();
    let lines = read(&run.text(), &["--docs", DOCS]);
    let turns = of_line(&lines, "turn");
    assert_eq!(stages_of(turns[0]), (None, Some(true), Some(true)));
    assert_eq!(forms(&turns[0]["docs"]), [1, 1, 0, 0, 0]);
    // The second turn holds asks that cannot be read and queries that name
    // none: any may have been the docs search, so it says nothing.
    assert_eq!(stages_of(turns[1]), (None, None, None));
    assert_eq!(forms(&turns[1]["docs"]), [0, 0, 0, 0, 0]);
    assert_eq!(
        (&turns[1]["loop_asks_unread"], &turns[1]["unnamed"]),
        (&json!(4), &json!(4))
    );
    assert_eq!(stages_of(turns[2]), (None, Some(false), Some(false)));
    assert_eq!(forms(&turns[2]["docs"]), [0, 0, 0, 0, 0]);
    let total = of_line(&lines, "total")[0];
    assert_eq!(total["unnamed"], 4);
    assert_eq!(total["loop_asks_unread"], 4);
    assert_eq!(
        total["queries"],
        json!([{"name": DOCS, "asks": 1}, {"name": "zeta", "asks": 2},
               {"name": "alpha", "asks": 2}, {"name": "docs_search ", "asks": 2}])
    );
    assert_eq!(said(total, "asked"), [1, 1, 1]);
}

/// **A query ask that names no turn is given to none**: it is counted on the
/// run's total as `without_turn` and stands in no other count, though it
/// landed while a turn's bracket was open. The recorder writes no such line.
/// Which turn asked it is not said, so no turn of the run says `false`.
///
/// Perturbation: give it to the run's last turn; pass it over uncounted; say
/// `false` of a turn in a run that holds one. Each fails this. Watched under
/// each.
#[test]
fn a_query_ask_that_names_no_turn_is_given_to_none() {
    let mut run = Run::new("r-1");
    run.put("t-1", "turn.started", &json!({"request": "q"}))
        .put("", "loop.ask", &query(DOCS, answer(&["a"], json!([["x"]]))))
        .put(
            "",
            "loop.ask",
            &query(RESULTS, answer(&["ok"], json!([[0]]))),
        )
        .put("", "loop.ask", &decode())
        .put(
            "t-1",
            "turn.closed",
            &json!({"close": "clean", "reply": null}),
        )
        .unload();
    let lines = read(&run.text(), &NAMED);
    let turns = of_line(&lines, "turn");
    assert_eq!(turns.len(), 1);
    // Given to no turn, so no stage is `true`; and which turn asked is not
    // said, so no turn of the run says `false`.
    assert_eq!(stages_of(turns[0]), (None, None, None));
    let total = of_line(&lines, "total")[0];
    assert_eq!(
        total["without_turn"], 2,
        "the two query asks, not the decode"
    );
    assert_eq!(total["queries"], json!([]));
    assert_eq!(forms(&total["docs"]), [0, 0, 0, 0, 0]);
    assert_eq!(
        (said(total, "seen"), said(total, "asked")),
        ([0, 0, 1], [0, 0, 1])
    );
}

/// **Every run the inputs hold is read, each by itself**, in the order each
/// first landed, over one record or several inputs: a turn of one name in
/// two runs is two turns, and each run's total follows its own turns. A line
/// that is no event is passed over, and a line with no `session` is read. A
/// record that holds no run refuses.
///
/// Perturbation: read every run as one; stop at the second run; ask a
/// `session` of a line; write a reading where no run stands. Each fails this.
/// Watched under each.
#[test]
fn every_run_is_read_by_itself() {
    let mut first = Run::new("r-1");
    first
        .turn("t-1", &[query(DOCS, answer(&["a"], json!([["x"]])))])
        .turn("t-2", &[decode()])
        .unload();
    let mut second = Run::new("r-2");
    second
        .turn("t-1", &[query(RESULTS, answer(&["ok"], json!([[0]])))])
        .unload();
    // The second run's lines carry no `session`, and a line that is no
    // event stands among them.
    let second_text = second.text().replace(r#""session":"s","#, "")
        + "not a line of the record\n"
        + r#"{"run":"r-2","sequence":77,"kind":"loop.ask","turn":"t-9","payload":{}}"#
        + "\n";
    assert!(!second_text.contains("session"));
    let expect = |lines: &[Value]| {
        let read: Vec<(&str, &str, Option<&str>)> = lines[1..]
            .iter()
            .map(|line| {
                (
                    line["line"].as_str().unwrap(),
                    line["run"].as_str().unwrap(),
                    line["turn"].as_str(),
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                ("turn", "r-1", Some("t-1")),
                ("turn", "r-1", Some("t-2")),
                ("total", "r-1", None),
                ("turn", "r-2", Some("t-1")),
                ("total", "r-2", None),
            ]
        );
        assert_eq!(lines[0]["header"]["runs"], json!(["r-1", "r-2"]));
        assert_eq!(stages_of(&lines[1]), (Some(false), Some(true), Some(true)));
        assert_eq!(stages_of(&lines[4]), (Some(true), Some(false), Some(false)));
        let totals = of_line(lines, "total");
        assert_eq!(
            (totals[0]["turns"].as_u64(), totals[1]["turns"].as_u64()),
            (Some(2), Some(1))
        );
        assert_eq!(
            (said(totals[0], "asked"), said(totals[1], "asked")),
            ([1, 1, 0], [0, 1, 0])
        );
        assert_eq!(
            (said(totals[0], "seen"), said(totals[1], "seen")),
            ([0, 2, 0], [1, 0, 0])
        );
        assert_eq!(totals[0]["queries"], json!([{"name": DOCS, "asks": 1}]));
        assert_eq!(totals[1]["queries"], json!([{"name": RESULTS, "asks": 1}]));
    };
    // One record holding both runs.
    expect(&read(&(first.text() + &second_text), &NAMED));
    // Two inputs, one run each.
    let scratch = Scratch::new();
    let a = scratch.write("first.ndjson", &first.text());
    let b = scratch.write("second.ndjson", &second_text);
    let mut arguments = vec![a.as_str(), b.as_str()];
    arguments.extend(NAMED);
    let output = verb(&arguments);
    assert!(output.status.success());
    let lines = lines_of(&output);
    assert_eq!(lines[0]["header"]["records"].as_array().unwrap().len(), 2);
    expect(&lines);
    // The standard input, a bare record.
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["stages", "-", "--docs", DOCS])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(first.text().as_bytes())
            .unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        said(of_line(&lines_of(&output), "total")[0], "asked"),
        [1, 1, 0]
    );

    // No run: a record whose one line no reader reads, and a run's file
    // that holds no event.
    let none = scratch.write(
        "none.ndjson",
        "{\"run\":\"r\",\"sequence\":1,\"kind\":\"load\"}\n",
    );
    assert_eq!(
        refusal(&[&none]),
        format!("the input {none} holds no line of either form, a feed line or a record's event")
    );
    let feed_only = scratch.write("feed.ndjson", &feed(&[], true, None));
    assert_eq!(refusal(&[&feed_only]), "the record holds no run");
}

/// **A turn that is not a loop's says so**, by the turn rule of section 5:
/// the unload's own turn carries `turn_kind` `wind_down`. It holds no ask,
/// so every stage of it is false, and it is in the run's count of turns. A
/// turn that holds no ask and is the loop's carries none.
///
/// Perturbation: leave `turn_kind` off the line; mark every turn that holds
/// no ask. Each fails this. Watched under each.
#[test]
fn a_turn_that_is_not_a_loops_says_so() {
    let mut run = Run::new("r-1");
    run.turn("t-1", &[query(DOCS, answer(&["a"], json!([["x"]])))])
        .turn("t-2", &[]);
    // The harness's own turn: a message and a generation, asked by no loop,
    // closed clean with no reply.
    run.put("t-3", "turn.started", &json!({"request": "where"}))
        .put(
            "t-3",
            "message.user",
            &json!({"role": "user", "content": []}),
        )
        .put(
            "t-3",
            "model.output",
            &json!({"emission": "a", "finish": "completed", "resident": 9, "capacity": 64}),
        )
        .put(
            "t-3",
            "turn.closed",
            &json!({"close": "clean", "reply": null}),
        )
        .unload();
    let lines = read(&run.text(), &["--docs", DOCS]);
    let turns = of_line(&lines, "turn");
    assert_eq!(turns.len(), 3);
    assert!(turns[0].get("turn_kind").is_none());
    assert!(
        turns[1].get("turn_kind").is_none(),
        "a loop's turn with no ask"
    );
    assert_eq!(turns[2]["turn_kind"], "wind_down");
    assert_eq!(stages_of(turns[2]), (None, Some(false), Some(false)));
    let total = of_line(&lines, "total")[0];
    assert_eq!(total["turns"], 3);
    assert_eq!(said(total, "asked"), [1, 2, 0]);
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// A run's file as Weaver Web's store holds one, as `tests/breaks.rs` builds
/// them: its `run` line, each event as a feed line chained to the line
/// before it, a `gap` after the event at `gap`, and its `end` where asked.
fn feed(events: &[String], end: bool, gap: Option<usize>) -> String {
    let mut bodies = vec![(
        "run",
        r#"{"started":"2026-12-24T12:00:00Z","on_full":"mark_gap","buffer":33554432}"#.to_string(),
    )];
    for (at, event) in events.iter().enumerate() {
        bodies.push(("event", event.clone()));
        if gap == Some(at) {
            bodies.push(("gap", r#"{"lines":1,"bytes":4}"#.to_string()));
        }
    }
    if end {
        bodies.push(("end", r#"{"reason":"closed"}"#.to_string()));
    }
    let mut prev = sha(b"line 1");
    let mut text = String::new();
    for (n, (name, body)) in bodies.iter().enumerate() {
        let line = format!(r#"{{"n":{},"prev":"{prev}","{name}":{body}}}"#, n + 2);
        prev = sha(line.as_bytes());
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// **A run read from a run's file that is not clean says so on its total**,
/// `unvouched` `true`, **and is not whole**, as `runs` says of it: a file
/// that holds a `gap`, whose lost line may have been an ask, and a file
/// without its `end`. The run is read as it stands and the break is in the
/// header's `feeds`. A clean file's run carries no such member, is whole and
/// reads as its bare record does.
///
/// Perturbation: say nothing of a run whose file is not clean; say it of
/// every run; call a run whole whose file is not clean. Each fails this.
/// Watched under each.
#[test]
fn a_run_whose_file_is_not_clean_is_unvouched() {
    let mut run = Run::new("r-1");
    run.turn("t-1", &[query(DOCS, answer(&["a"], json!([["x"]])))])
        .turn("t-2", &[query(DOCS, answer(&["a"], json!([])))])
        .unload();
    let bare = read(&run.text(), &["--docs", DOCS]);
    let own = |lines: &[Value]| -> Vec<Value> {
        lines[1..]
            .iter()
            .cloned()
            .map(|mut line| {
                let line_is_total = line["line"] == "total";
                let held = line.as_object_mut().unwrap();
                held.remove("unvouched");
                if line_is_total {
                    held.remove("whole");
                }
                line
            })
            .collect()
    };

    let clean = read(&feed(&run.lines, true, None), &["--docs", DOCS]);
    assert_eq!(clean[0]["header"]["feeds"][0]["form"], "feed");
    assert_eq!(clean[0]["header"]["feeds"][0]["breaks"], json!([]));
    assert_eq!(
        clean[1..],
        bare[1..],
        "a clean file reads as its bare record"
    );
    assert!(of_line(&clean, "total")[0].get("unvouched").is_none());
    assert_eq!(of_line(&clean, "total")[0]["whole"], true);

    let gapped = read(&feed(&run.lines, true, Some(2)), &["--docs", DOCS]);
    assert_eq!(gapped[0]["header"]["feeds"][0]["breaks"][0]["kind"], "gap");
    assert_eq!(of_line(&gapped, "total")[0]["unvouched"], true);
    assert_eq!(of_line(&gapped, "total")[0]["whole"], false);
    assert_eq!(of_line(&gapped, "total")[0]["unloaded"], true);
    assert_eq!(own(&gapped), own(&bare), "the run is read as it stands");

    let open = read(&feed(&run.lines, false, None), &["--docs", DOCS]);
    assert!(open[0]["header"]["feeds"][0].get("end_reason").is_none());
    assert_eq!(of_line(&open, "total")[0]["unvouched"], true);
    assert_eq!(of_line(&open, "total")[0]["whole"], false);
}

/// **Used and Flipped join a turn at one place**, `Stages::finish`: a
/// verdict by the run and the turn, naming the turn's task. A turn a verdict
/// joins carries `task`, `used` and `flipped`, and a turn none joins carries
/// none of the three. The verb has no verdict, so no line it writes carries
/// one.
///
/// Perturbation: drop the verdict in `finish`; join every turn by the first
/// verdict; write `used` as `false` where no verdict joined. Each fails this.
/// Watched under each.
#[test]
fn a_verdict_joins_a_turn_at_one_place() {
    let mut run = Run::new("r-1");
    run.turn("t-1", &[query(DOCS, answer(&["a"], json!([["x"]])))])
        .turn("t-2", &[decode()])
        .turn("t-3", &[decode()])
        .unload();
    let text = run.text();
    let drained = || {
        let mut stages = Stages::new(Asked {
            docs: Some(DOCS.to_string()),
            results: Some(Results::new(RESULTS, "ok", "0").unwrap()),
        });
        for line in text.lines() {
            stages.line(line);
        }
        stages
    };
    let joined = drained().finish(&|run, turn| match (run, turn) {
        ("r-1", "t-1") => Some(Verdict {
            task: "inv/1".to_string(),
            used: Some(true),
            flipped: Some(false),
        }),
        ("r-1", "t-3") => Some(Verdict {
            task: "inv/3".to_string(),
            used: None,
            flipped: Some(true),
        }),
        _ => None,
    });
    assert_eq!(joined.len(), 1);
    let turns: Vec<Value> = joined[0]
        .turns
        .iter()
        .map(|turn| serde_json::to_value(turn).unwrap())
        .collect();
    assert_eq!(turns[0]["task"], "inv/1");
    assert_eq!(turns[0]["used"], true);
    assert_eq!(turns[0]["flipped"], false);
    assert_eq!(
        turns[0]["found"], true,
        "the trace's stages stand beside them"
    );
    for member in ["task", "used", "flipped"] {
        assert!(
            turns[1].get(member).is_none(),
            "no verdict joined: {member}"
        );
    }
    assert_eq!(turns[2]["task"], "inv/3");
    assert!(
        turns[2].get("used").is_none(),
        "the verdict said nothing of it"
    );
    assert_eq!(turns[2]["flipped"], true);

    // The verb joins none, and its lines are the reader's with no verdict.
    let lines = read(&text, &NAMED);
    let none = drained().finish(&|_, _| None);
    for (line, turn) in of_line(&lines, "turn").iter().zip(&none[0].turns) {
        assert_eq!(**line, serde_json::to_value(turn).unwrap());
        for member in ["task", "used", "flipped"] {
            assert!(line.get(member).is_none(), "{member}");
        }
    }
    assert_eq!(
        *of_line(&lines, "total")[0],
        serde_json::to_value(&none[0].total).unwrap()
    );
}

/// **The flags are the names, each at most once, and the three of a failed
/// result together.** A flag with no value, a flag given twice, one or two
/// of the three, a flag not known and no record refuse with the usage, and
/// an input that is not there refuses by its name.
///
/// Perturbation: read Seen with a column and no value; take the later of a
/// flag given twice. Each fails this. Watched under each.
#[test]
fn the_flags_are_the_names() {
    let usage = "stages takes <record>... [--docs <query>] \
                 [--results <query> --failed-column <column> --failed-value <value>], \
                 the last three together, the value read as JSON where it is JSON \
                 (a boolean column holds 0 or 1, and is named so)";
    let scratch = Scratch::new();
    let mut run = Run::new("r-1");
    run.turn("t-1", &[decode()]).unload();
    let path = scratch.write("record.ndjson", &run.text());
    let path = path.as_str();
    for arguments in [
        vec![],
        vec!["--docs", DOCS],
        vec![path, "--docs"],
        vec![path, "--docs", "a", "--docs", "b"],
        vec![path, "--results", RESULTS],
        vec![path, "--results", RESULTS, "--failed-column", "ok"],
        vec![path, "--failed-column", "ok", "--failed-value", "0"],
        vec![path, "--results", RESULTS, "--failed-value", "0"],
        vec![path, "--failed-value", "0"],
        vec![
            path,
            "--results",
            RESULTS,
            "--failed-column",
            "ok",
            "--failed-value",
            "0",
            "--failed-value",
            "1",
        ],
        vec![path, "--run", "r-1"],
    ] {
        assert_eq!(refusal(&arguments), usage, "{arguments:?}");
    }
    let absent = scratch.0.join("absent.ndjson");
    assert!(refusal(&[absent.to_str().unwrap()]).contains("absent.ndjson"));
    assert!(verb(&[path]).status.success());
}

/// **A `false` is written only of a turn the copy holds whole.** A turn is
/// whole where its `turn.started` stands, its `turn.closed` landed and no
/// line was lost while its bracket was open, and its line says which it is. A stage
/// a line held shows is `true` either way. A stage no line held shows is
/// `false` of a whole turn and has no member of one that is not: the record
/// cut off before the close, a line lost inside the turn, and a drain begun
/// after the start may each have taken the ask. **The total carries what
/// `runs` says of the run**, `loaded`, `unloaded` and `whole`, and how many
/// of its turns are whole. An input given twice leaves no turn whole.
///
/// Perturbation: call every turn whole; call a turn whole that has no close;
/// call a turn whole that lost a line; write `false` of a turn that is not
/// whole; write nothing of a turn that is not whole; count every turn as
/// whole; call a run whole where it is loaded. Each fails this. Watched under
/// each.
#[test]
fn a_no_is_written_only_of_a_turn_the_copy_holds_whole() {
    let scratch = Scratch::new();
    let t = Some(true);
    let f = Some(false);
    let against_runs = |name: &str, text: &str| -> Vec<Value> {
        let path = scratch.write(name, text);
        let mut arguments = vec![path.as_str()];
        arguments.extend(NAMED);
        let output = verb(&arguments);
        assert!(output.status.success());
        let lines = lines_of(&output);
        let said: Vec<(String, Value, Value, Value)> = of_line(&lines, "total")
            .iter()
            .map(|total| {
                (
                    total["run"].as_str().unwrap().to_string(),
                    total["loaded"].clone(),
                    total["unloaded"].clone(),
                    total["whole"].clone(),
                )
            })
            .collect();
        assert_eq!(
            said,
            runs_say(&path),
            "{name}: the total says what `runs` says"
        );
        lines
    };
    let whole_run = || {
        let mut run = Run::new("r-1");
        run.turn("t-1", &[query(DOCS, answer(&["a"], json!([["x"]])))])
            .turn(
                "t-2",
                &[
                    decode(),
                    query(RESULTS, answer(&["ok"], json!([[0]]))),
                    decode(),
                ],
            )
            .unload();
        run
    };

    // The run whole: every turn whole, and each stage not shown is `false`.
    let lines = against_runs("whole.ndjson", &whole_run().text());
    let turns = of_line(&lines, "turn");
    assert_eq!(
        (&turns[0]["whole"], &turns[1]["whole"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(stages_of(turns[0]), (f, t, t));
    assert_eq!(stages_of(turns[1]), (t, f, f));
    let total = of_line(&lines, "total")[0];
    assert_eq!(
        (&total["loaded"], &total["unloaded"], &total["whole"]),
        (&json!(true), &json!(true), &json!(true))
    );
    assert_eq!(
        (&total["turns"], &total["whole_turns"]),
        (&json!(2), &json!(2))
    );

    // The record cut off inside the second turn, after its failed result.
    let run = whole_run();
    let cut: String = run.lines[..run.lines.len() - 3]
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(cut.ends_with("\"rows\":[[0]]}}}\n") && !cut.contains("unload"));
    let lines = against_runs("cut.ndjson", &cut);
    let turns = of_line(&lines, "turn");
    assert_eq!(
        (&turns[0]["whole"], &turns[1]["whole"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(stages_of(turns[0]), (f, t, t));
    assert_eq!(stages_of(turns[1]), (t, None, None), "shown, and not said");
    assert_eq!(
        members(turns[1]),
        [
            "docs",
            "line",
            "loop_asks_unread",
            "results",
            "run",
            "seen",
            "turn",
            "unnamed",
            "whole"
        ]
    );
    let total = of_line(&lines, "total")[0];
    assert_eq!(
        (&total["loaded"], &total["unloaded"], &total["whole"]),
        (&json!(true), &json!(false), &json!(false))
    );
    assert_eq!(
        (&total["turns"], &total["whole_turns"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(
        (
            said(total, "seen"),
            said(total, "asked"),
            said(total, "found")
        ),
        ([1, 1, 0], [1, 0, 1], [1, 0, 1]),
        "true, false and unsaid, which sum to the turns"
    );

    // A line lost inside the second turn, its first decode: the turn is
    // closed and is not whole.
    let run = whole_run();
    let holed: String = run
        .lines
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != 5)
        .map(|(_, line)| format!("{line}\n"))
        .collect();
    assert_eq!(holed.matches("\"ask\":\"decode\"").count(), 1);
    let lines = against_runs("holed.ndjson", &holed);
    let turns = of_line(&lines, "turn");
    assert_eq!(
        (&turns[0]["whole"], &turns[1]["whole"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(stages_of(turns[1]), (t, None, None));
    assert_eq!(of_line(&lines, "total")[0]["whole_turns"], 1);

    // A drain begun after the second turn's start.
    let run = whole_run();
    let late: String = run.lines[5..]
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
    let lines = against_runs("late.ndjson", &late);
    let turns = of_line(&lines, "turn");
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0]["whole"], false);
    assert_eq!(stages_of(turns[0]), (t, None, None));
    let total = of_line(&lines, "total")[0];
    assert_eq!(
        (&total["loaded"], &total["unloaded"], &total["whole"]),
        (&json!(false), &json!(true), &json!(false))
    );

    // One input given twice: each turn's start stands twice, so no turn is
    // whole, and the run is not.
    let path = scratch.write("twice.ndjson", &whole_run().text());
    let mut arguments = vec![path.as_str(), path.as_str()];
    arguments.extend(NAMED);
    let lines = lines_of(&verb(&arguments));
    assert!(
        of_line(&lines, "turn")
            .iter()
            .all(|turn| turn["whole"] == false)
    );
    let total = of_line(&lines, "total")[0];
    assert_eq!(
        (&total["whole"], &total["whole_turns"]),
        (&json!(false), &json!(0))
    );
}

/// **A diagnostic record refuses.** Its vocabulary does not name `loop.ask`
/// (`weaver-diagnostic-Spec` section 3.2), so every stage read from one
/// would be a `false` of a record that cannot hold the kind. The refusal
/// names the run and the ground, with or without the names, and a replay
/// among serving runs refuses the reading too.
///
/// Perturbation: read a diagnostic record as a serving one; refuse only
/// where the replay is the first run; refuse only a replay that holds an
/// ask. Each fails this. Watched under each.
#[test]
fn a_diagnostic_record_refuses() {
    let ground = |run: &str| {
        format!(
            "the run {run} is a replay: a diagnostic record's vocabulary does not name \
             `loop.ask`, so no stage can be read from it"
        )
    };
    // The crate's own certified diagnostic record.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/diagnostic-certified.ndjson"
    );
    let first: Value = serde_json::from_str(
        std::fs::read_to_string(fixture)
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(first["kind"], "replay.opened");
    let run = first["run"].as_str().unwrap();
    assert_eq!(refusal(&[fixture]), ground(run));
    let mut arguments = vec![fixture];
    arguments.extend(NAMED);
    assert_eq!(refusal(&arguments), ground(run));

    // A serving run, then a replay.
    let mut serving = Run::new("r-1");
    serving
        .turn("t-1", &[query(DOCS, answer(&["a"], json!([["x"]])))])
        .unload();
    let mut replay = Run {
        run: "r-2",
        lines: Vec::new(),
    };
    replay
        .put("", "replay.opened", &json!({"source_run": "r-0"}))
        .turn("t-1", &[])
        .put("", "replay.closed", &json!({"outcome": "certified"}));
    let scratch = Scratch::new();
    let path = scratch.write("both.ndjson", &(serving.text() + &replay.text()));
    assert_eq!(refusal(&[&path, "--docs", DOCS]), ground("r-2"));
}

/// **A serving run that holds no `loop.ask` says nothing of a stage.** A
/// record from before the kind holds none in any turn, as the turn rule of
/// section 5 reads it, so no ask is not evidence that no loop asked: the
/// stage members are absent from each turn's line and from the total, whose
/// `loop_asks` is 0. **A run that holds the kind anywhere says `false` of a
/// turn that holds none**: an ask of another name and one that names no
/// turn each show that the record writes it. One whose ask cannot be read
/// shows it too, and by the rule of what cannot be read its turn says
/// nothing, on a total that counts the stages.
/// Each run is read by itself. WeaverAgent's real two-load record is such a
/// record, and reads so.
///
/// Perturbation: say `false` in a run that holds no `loop.ask`; count a
/// stage on such a run's total; take only a query for the kind; take only
/// an ask in a turn for the kind; say `false` beside an ask that cannot be
/// read and names no turn. Each fails this. Watched under each.
#[test]
fn a_run_that_holds_no_loop_ask_says_nothing_of_a_stage() {
    let mut none = Run::new("r-1");
    none.turn("t-1", &[]).turn("t-2", &[]).unload();
    let mut decoded = Run::new("r-2");
    decoded.turn("t-1", &[]).turn("t-2", &[decode()]).unload();
    let mut turnless = Run::new("r-3");
    turnless
        .turn("t-1", &[])
        .put("", "loop.ask", &decode())
        .unload();
    let mut unread = Run::new("r-4");
    unread.turn("t-1", &[]).bare("", "loop.ask").unload();
    let text = none.text() + &decoded.text() + &turnless.text() + &unread.text();
    let lines = read(&text, &NAMED);
    let turns = of_line(&lines, "turn");
    let totals = of_line(&lines, "total");
    assert_eq!((turns.len(), totals.len()), (6, 4));

    for turn in &turns[..2] {
        assert_eq!(turn["run"], "r-1");
        assert_eq!(
            members(turn),
            [
                "docs",
                "line",
                "loop_asks_unread",
                "results",
                "run",
                "turn",
                "unnamed",
                "whole"
            ],
            "no stage has a member"
        );
        assert_eq!(turn["whole"], true);
        assert_eq!(forms(&turn["docs"]), [0, 0, 0, 0, 0]);
    }
    assert_eq!(totals[0]["loop_asks"], 0);
    for stage in ["seen", "asked", "found"] {
        assert!(totals[0].get(stage).is_none(), "{stage}");
    }
    assert_eq!(forms(&totals[0]["results"]), [0, 0, 0, 0, 0]);
    assert_eq!(totals[0]["whole"], true);

    let no = (Some(false), Some(false), Some(false));
    for (turn, run) in turns[2..5].iter().zip(["r-2", "r-2", "r-3"]) {
        assert_eq!(turn["run"], run);
        assert_eq!(stages_of(turn), no, "{run} holds the kind");
    }
    // The fourth run holds the kind too, so its total counts the stages.
    // Its one ask cannot be read and names no turn, so its turn says nothing.
    assert_eq!(turns[5]["run"], "r-4");
    assert_eq!(stages_of(turns[5]), (None, None, None));
    for (total, turns, unread, counts) in [
        (totals[1], 2, 0, [0, 2, 0]),
        (totals[2], 1, 0, [0, 1, 0]),
        (totals[3], 1, 1, [0, 0, 1]),
    ] {
        assert_eq!(total["turns"], turns);
        assert_eq!(total["loop_asks"], 1);
        assert_eq!(total["loop_asks_unread"], unread);
        for stage in ["seen", "asked", "found"] {
            assert_eq!(said(total, stage), counts, "{stage}");
        }
    }

    // WeaverAgent's real two-load record, which `tests/runs.rs` holds by its
    // sha256, is from before the kind: both runs are whole, each turn is
    // whole, and no line says a stage.
    let real = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/two-loads.ndjson"
    );
    let mut arguments = vec![real];
    arguments.extend(NAMED);
    let output = verb(&arguments);
    assert!(output.status.success());
    let lines = lines_of(&output);
    let (turns, totals) = (of_line(&lines, "turn"), of_line(&lines, "total"));
    assert_eq!((turns.len(), totals.len()), (2, 2));
    for line in turns.iter().chain(&totals) {
        assert_eq!(line["whole"], true);
        for stage in ["seen", "asked", "found"] {
            assert!(line.get(stage).is_none(), "{stage}");
        }
    }
    assert!(totals.iter().all(|total| total["loop_asks"] == 0));
}

/// **A value of another JSON type than the one given matches nothing, and
/// the rows that hold one are counted.** A `boolean` column's value is the
/// integer 0 or 1 (the loop contract's section 2.2), so `false` given for
/// one never matches: Seen is false, and `other_type` counts every row whose
/// column holds a value that is no boolean, so the mismatch shows. A `null`
/// is no value and is not counted. A row is counted once, however many
/// columns of the name it holds, and the count is summed on the total. A row
/// that matches by one column is counted too where another column of the
/// name holds another type. **An integer and a real number are two types**,
/// so `0.0` given against integers shows as rows of another type. **`null`
/// given refuses**, since it names no value.
///
/// Perturbation: count a `null`; count a value that differs and is of the
/// type given; count each column and not each row; leave a turn's count out
/// of the total; map `false` to 0; take an integer and a real number for one
/// type; take `null` for a value. Each fails this. Watched under each.
#[test]
fn a_value_of_another_type_is_counted_and_matches_nothing() {
    let mut run = Run::new("r-1");
    run.turn(
        "t-1",
        &[query(
            RESULTS,
            answer(
                &["id", "ok"],
                json!([[1, 0], [2, 1], [3, null], [4, "0"], [true, 7]]),
            ),
        )],
    )
    .turn(
        "t-2",
        &[
            query(
                RESULTS,
                answer(&["ok", "ok"], json!([["x", "y"], [0, "x"], [1, 1]])),
            ),
            query(RESULTS, answer(&["ok"], json!([[false], [null]]))),
        ],
    )
    // Real numbers, which no integer equals.
    .turn(
        "t-3",
        &[query(RESULTS, answer(&["ok"], json!([[0.0], [0.5]])))],
    )
    .unload();
    let text = run.text();
    let with = |value: &str| -> Vec<Value> {
        read(
            &text,
            &[
                "--results",
                RESULTS,
                "--failed-column",
                "ok",
                "--failed-value",
                value,
            ],
        )
    };
    let counts = |lines: &[Value]| -> Vec<(Option<bool>, u64, u64)> {
        lines[1..]
            .iter()
            .map(|line| {
                (
                    line["seen"].as_bool(),
                    line["results"]["failed"].as_u64().unwrap(),
                    line["results"]["other_type"].as_u64().unwrap(),
                )
            })
            .collect()
    };

    // `false`: the integers and the strings are of another type, the `null`
    // is not counted, and the one boolean matches.
    let lines = with("false");
    assert_eq!(lines[0]["results"]["value"], false);
    assert_eq!(
        counts(&lines),
        [
            (Some(false), 0, 4),
            (Some(true), 1, 3),
            (Some(false), 0, 2),
            (None, 1, 9)
        ]
    );
    assert_eq!(said(&lines[4], "seen"), [1, 2, 0]);

    // `0`: the integer the column holds. The strings and the boolean are of
    // another type.
    let lines = with("0");
    assert_eq!(lines[0]["results"]["value"], 0);
    assert_eq!(
        counts(&lines),
        [
            (Some(true), 1, 1),
            (Some(true), 1, 3),
            (Some(false), 0, 2),
            (None, 2, 6)
        ]
    );
    assert_eq!(said(&lines[4], "seen"), [2, 1, 0]);

    // A string given: every integer is of another type.
    let lines = with("x");
    assert_eq!(
        counts(&lines),
        [
            (Some(false), 0, 3),
            (Some(true), 1, 3),
            (Some(false), 0, 2),
            (None, 1, 8)
        ]
    );

    // **A real number given against a column of integers is of another
    // type**: `0.0` equals no integer 0, and every row that holds an integer
    // is counted. It equals the real 0.0 the third turn holds.
    let lines = with("0.0");
    assert_eq!(lines[0]["results"]["value"], 0.0);
    assert_eq!(
        counts(&lines),
        [
            (Some(false), 0, 4),
            (Some(false), 0, 4),
            (Some(true), 1, 0),
            (None, 1, 8)
        ]
    );

    // **`null` refuses**: it names no value, and every row that holds one
    // would count as of another type.
    let scratch = Scratch::new();
    let path = scratch.write("record.ndjson", &text);
    let mut arguments = vec![path.as_str(), "--results", RESULTS];
    arguments.extend(["--failed-column", "ok", "--failed-value", "null"]);
    assert_eq!(
        refusal(&arguments),
        "--failed-value null names no value: a `null` in a column is no value, so it says of \
         no result that it failed"
    );
}

/// **An answer the member cut at its bound is counted, by its role.** `more`
/// is `true` where the member stopped before a row that would pass the
/// bound (the loop contract's section 2.2), and a first row past it answers
/// no row at all. **Such a docs answer is Asked and not Found**: the search
/// matched a row, and the loop was shown none. It is counted apart,
/// `more_and_no_row`. A results answer cut there may hold a failed result in
/// a row it does not carry, and `more` says how many were cut: **where the
/// part held shows no failed row, Seen has no member.** A `more` that is not
/// `true` is not counted.
///
/// Perturbation: call an answer with no row and `more` found; count every
/// answer that holds `more`; count every cut answer as holding no row; leave
/// the results' count out; leave a turn's counts out of the total; say
/// `false` of Seen where a results answer was cut. Each fails this. Watched
/// under each.
#[test]
fn an_answer_cut_at_its_bound_is_counted() {
    let mut run = Run::new("r-1");
    run.turn(
        "t-1",
        &[
            query(DOCS, cut_answer(&["title"], json!([]))),
            query(RESULTS, cut_answer(&["ok"], json!([]))),
        ],
    )
    .turn(
        "t-2",
        &[
            query(DOCS, cut_answer(&["title"], json!([["a"]]))),
            query(DOCS, answer(&["title"], json!([]))),
            query(DOCS, json!({"columns": ["title"], "rows": [], "more": 1})),
            query(DOCS, json!({"columns": ["title"], "rows": []})),
            query(RESULTS, cut_answer(&["ok"], json!([[0]]))),
            query(RESULTS, answer(&["ok"], json!([[1]]))),
            query(
                RESULTS,
                json!({"columns": ["ok"], "rows": [], "more": "true"}),
            ),
        ],
    )
    .turn("t-3", &[query(DOCS, cut_answer(&["title"], json!([])))])
    .turn("t-4", &[query(RESULTS, cut_answer(&["ok"], json!([[1]])))])
    .unload();
    let lines = read(&run.text(), &NAMED);
    let turns = of_line(&lines, "turn");
    let cut = |line: &Value| -> [u64; 4] {
        [
            line["docs"]["with_rows"].as_u64().unwrap(),
            line["docs"]["more"].as_u64().unwrap(),
            line["docs"]["more_and_no_row"].as_u64().unwrap(),
            line["results"]["more"].as_u64().unwrap(),
        ]
    };
    // A results answer cut with no failed row in the part held says
    // nothing of Seen; the docs answer cut before its first row says `false`
    // of Found.
    assert_eq!(stages_of(turns[0]), (None, Some(true), Some(false)));
    assert_eq!(cut(turns[0]), [0, 1, 1, 1]);
    assert_eq!(stages_of(turns[1]), (Some(true), Some(true), Some(true)));
    assert_eq!(cut(turns[1]), [1, 1, 0, 1]);
    assert_eq!(forms(&turns[1]["docs"]), [4, 4, 0, 0, 0]);
    assert_eq!(stages_of(turns[2]), (Some(false), Some(true), Some(false)));
    assert_eq!(cut(turns[2]), [0, 1, 1, 0]);
    assert_eq!(stages_of(turns[3]), (None, Some(false), Some(false)));
    assert_eq!(cut(turns[3]), [0, 0, 0, 1]);
    let total = of_line(&lines, "total")[0];
    assert_eq!(cut(total), [1, 3, 2, 3]);
    assert_eq!(said(total, "seen"), [1, 1, 2]);
    assert_eq!(said(total, "asked"), [3, 1, 0]);
    assert_eq!(said(total, "found"), [1, 3, 0]);
}

/// **A `loop.ask` whose ask cannot be read is counted.** Its payload is
/// absent, `null` or no object, or its `ask` is absent or no string: which
/// ask it was is not on the line, and it may have been a query. The total's
/// `loop_asks` counts every `loop.ask` line of the run and
/// `loop_asks_unread` these, in a turn or in none, so none is passed over
/// in silence. One that names no turn and cannot be read is counted here
/// and not as a query without a turn.
///
/// Perturbation: pass an ask that cannot be read over uncounted; count only
/// a payload that is absent; count only the asks that read; count an ask
/// that cannot be read as a query without a turn; leave a turn's own count
/// off its line; leave the turns' counts out of the total. Each fails this.
/// Watched under each.
#[test]
fn a_loop_ask_whose_ask_cannot_be_read_is_counted() {
    let mut run = Run::new("r-1");
    run.put("t-1", "turn.started", &json!({"request": "q"}))
        .bare("t-1", "loop.ask")
        .raw("t-1", "loop.ask", "null")
        .raw("t-1", "loop.ask", "\"query\"")
        .raw("t-1", "loop.ask", "7")
        .raw("t-1", "loop.ask", "{}")
        .raw(
            "t-1",
            "loop.ask",
            r#"{"ask":5,"arguments":{"name":"docs_search"}}"#,
        )
        .raw("t-1", "loop.ask", r#"{"ask":null}"#)
        .put("t-1", "loop.ask", &decode())
        .put("t-1", "loop.ask", &query(DOCS, Value::Null))
        .put(
            "t-1",
            "turn.closed",
            &json!({"close": "clean", "reply": {"decode": 1}}),
        )
        .bare("", "loop.ask")
        .put("", "loop.ask", &query(DOCS, Value::Null))
        .unload();
    let lines = read(&run.text(), &NAMED);
    let total = of_line(&lines, "total")[0];
    assert_eq!(total["loop_asks"], 11);
    assert_eq!(total["loop_asks_unread"], 8);
    assert_eq!(total["without_turn"], 1);
    assert_eq!(total["unnamed"], 0);
    assert_eq!(total["queries"], json!([{"name": DOCS, "asks": 1}]));
    let turn = of_line(&lines, "turn")[0];
    assert_eq!(turn["loop_asks_unread"], 7, "the turn's own");
    assert_eq!(turn["unnamed"], 0);
    // An ask that cannot be read may have shown any stage: the one the
    // docs ask shows is `true`, and the others are not said.
    assert_eq!(stages_of(turn), (None, Some(true), None));
    assert_eq!(forms(&turn["docs"]), [1, 0, 0, 1, 0]);
}

/// **A total counts turns, and a tally counts answers.** A turn that holds
/// two docs answers with rows is one turn found, and one that holds two
/// failed results is one turn seen. An answer that holds three rows is one
/// answer with rows. An answer whose `columns` lack the column named is
/// counted so whether or not it holds a row.
///
/// Perturbation: sum Found over answers; sum Seen over answers; sum Asked
/// over asks; count an answer's rows; pass an answer with no row over where
/// it lacks the column; leave a turn's count of those out of the total. Each
/// fails this. Watched under each.
#[test]
fn a_total_counts_turns_and_a_tally_counts_answers() {
    let mut run = Run::new("r-1");
    run.turn(
        "t-1",
        &[
            query(DOCS, answer(&["title"], json!([["a"], ["b"], ["c"]]))),
            query(DOCS, answer(&["title"], json!([["d"]]))),
            query(RESULTS, answer(&["ok"], json!([[0], [0]]))),
            query(RESULTS, answer(&["ok"], json!([[0]]))),
            query(RESULTS, answer(&["id"], json!([]))),
        ],
    )
    .turn(
        "t-2",
        &[
            query(DOCS, answer(&["title"], json!([["e"], ["f"]]))),
            query(RESULTS, answer(&["ok"], json!([[1], [0]]))),
            query(RESULTS, answer(&["id"], json!([[0]]))),
        ],
    )
    .unload();
    let lines = read(&run.text(), &NAMED);
    let turns = of_line(&lines, "turn");
    assert_eq!(turns[0]["docs"]["with_rows"], 2);
    assert_eq!(turns[0]["results"]["failed"], 2);
    assert_eq!(
        turns[0]["results"]["without_column"], 1,
        "no row, no column"
    );
    assert_eq!(turns[1]["results"]["without_column"], 1);
    let total = of_line(&lines, "total")[0];
    assert_eq!(total["turns"], 2);
    assert_eq!(
        (
            said(total, "seen"),
            said(total, "asked"),
            said(total, "found")
        ),
        ([2, 0, 0], [2, 0, 0], [2, 0, 0]),
        "turns, not answers"
    );
    assert_eq!(forms(&total["docs"]), [3, 3, 0, 0, 0]);
    assert_eq!(total["docs"]["with_rows"], 3);
    assert_eq!(total["results"]["failed"], 3);
    assert_eq!(total["results"]["without_column"], 2);
}

/// **A stage is `false` only where every line that may have shown it was
/// read to its end**, the one rule of section 11. In a whole turn of a run
/// that holds the kind:
/// - an ask that cannot be read and a query that names none say nothing of
///   any stage, since either may have been the stage's own;
/// - a docs ask whose value is unread says nothing of Found, and Asked is
///   `true` of it;
/// - a results ask whose value is unread, a results answer without the
///   column named and a results answer cut at its bound say nothing of Seen;
/// - a refusal and a `null` are read to their end: the loop was shown
///   nothing, and the stage is `false`.
///
/// A stage another line of the turn shows is `true` all the same. One
/// mistyped column name leaves every turn unsaid, and none "not seen". The
/// turn's line counts its own asks that cannot be read and its own queries
/// that name none.
///
/// Perturbation: say `false` beside an ask that cannot be read; beside a
/// query that names none; beside an unread docs value; beside an unread
/// results value; beside an answer without the column; beside a cut results
/// answer; say nothing of a stage a line shows; say nothing beside a refusal.
/// Each fails this. Watched under each.
#[test]
fn a_stage_is_false_only_where_every_line_was_read() {
    let failed = || query(RESULTS, answer(&["ok"], json!([[0]])));
    let passed = || query(RESULTS, answer(&["ok"], json!([[1]])));
    let hit = || query(DOCS, answer(&["title"], json!([["a"]])));
    let unread_ask = || json!({"tag": 3, "arguments": {"name": DOCS}});
    let unnamed = || json!({"ask": "query", "tag": 4, "arguments": {}, "value": null});
    let t = Some(true);
    let f = Some(false);
    let cases: Vec<(&str, Vec<Value>, Three)> = vec![
        // Every line read: each stage not shown is `false`.
        ("t-01", vec![decode()], (f, f, f)),
        (
            "t-02",
            vec![passed(), query(DOCS, answer(&["title"], json!([])))],
            (f, t, f),
        ),
        // The member's own answer that it showed the loop nothing.
        (
            "t-03",
            vec![
                query(RESULTS, json!({"refused": "engine"})),
                query(DOCS, Value::Null),
            ],
            (f, t, f),
        ),
        // An ask that cannot be read, and a query that names none.
        ("t-04", vec![unread_ask()], (None, None, None)),
        ("t-05", vec![unnamed()], (None, None, None)),
        // An unread value, of each role.
        ("t-06", vec![query(DOCS, json!("x"))], (f, t, None)),
        ("t-07", vec![query(RESULTS, json!("x"))], (None, f, f)),
        // No column of the name: a mistyped name, or another query's.
        (
            "t-08",
            vec![query(RESULTS, answer(&["okk"], json!([[0]])))],
            (None, f, f),
        ),
        // A results answer cut at its bound, no failed row in the part held.
        (
            "t-09",
            vec![query(RESULTS, cut_answer(&["ok"], json!([[1]])))],
            (None, f, f),
        ),
        // Another line of the turn shows the stage: it is `true`.
        ("t-10", vec![unread_ask(), failed(), hit()], (t, t, t)),
        ("t-11", vec![unnamed(), hit()], (None, t, t)),
        ("t-12", vec![query(DOCS, json!("x")), hit()], (f, t, t)),
        (
            "t-13",
            vec![
                query(RESULTS, json!("x")),
                query(RESULTS, answer(&["okk"], json!([[0]]))),
                query(RESULTS, cut_answer(&["ok"], json!([[1]]))),
                failed(),
            ],
            (t, f, f),
        ),
    ];
    let mut run = Run::new("r-1");
    for (turn, asks, _) in &cases {
        run.turn(turn, asks);
    }
    run.unload();
    let lines = read(&run.text(), &NAMED);
    let turns = of_line(&lines, "turn");
    assert_eq!(turns.len(), cases.len());
    for (line, (turn, _, stages)) in turns.iter().zip(&cases) {
        assert_eq!(line["turn"], *turn);
        assert_eq!(line["whole"], true, "{turn}");
        assert_eq!(stages_of(line), *stages, "{turn}");
    }
    let own = |turn: usize| -> (u64, u64) {
        (
            turns[turn]["loop_asks_unread"].as_u64().unwrap(),
            turns[turn]["unnamed"].as_u64().unwrap(),
        )
    };
    assert_eq!((own(0), own(3), own(4)), ((0, 0), (1, 0), (0, 1)));
    assert_eq!((own(9), own(10)), ((1, 0), (0, 1)));
    let total = of_line(&lines, "total")[0];
    assert_eq!(total["whole"], true);
    assert_eq!(
        (&total["turns"], &total["whole_turns"]),
        (&json!(13), &json!(13))
    );
    assert_eq!(
        (&total["loop_asks_unread"], &total["unnamed"]),
        (&json!(2), &json!(2))
    );
    assert_eq!(said(total, "seen"), [2, 5, 6]);
    assert_eq!(said(total, "asked"), [6, 5, 2]);
    assert_eq!(said(total, "found"), [3, 7, 3]);

    // One mistyped column name: no turn that read results says "not seen".
    let mut run = Run::new("r-1");
    run.turn("t-1", &[failed()])
        .turn("t-2", &[passed()])
        .turn("t-3", &[decode()])
        .unload();
    let lines = read(
        &run.text(),
        &[
            "--results",
            RESULTS,
            "--failed-column",
            "okk",
            "--failed-value",
            "0",
        ],
    );
    let seen: Vec<Option<bool>> = of_line(&lines, "turn")
        .iter()
        .map(|line| stages_of(line).0)
        .collect();
    assert_eq!(seen, [None, None, f]);
    let total = of_line(&lines, "total")[0];
    assert_eq!(said(total, "seen"), [0, 1, 2]);
    assert_eq!(total["results"]["without_column"], 2);
}

/// **A run's total says of how many turns each stage is `true`, `false` and
/// not said**, and the three sum to its turns. So a count of `true` is read
/// against the turns that said anything, and never against the whole turns:
/// a turn that is not whole may say `true`, and a whole turn may say
/// nothing.
///
/// Perturbation: count a stage not said as `false`; count the `true` alone;
/// write one stage's counts for another. Each fails this. Watched under each.
#[test]
fn a_total_says_of_how_many_turns_each_stage_is_true_false_and_unsaid() {
    let mut run = Run::new("r-1");
    run.turn("t-1", &[query(DOCS, Value::Null)])
        .turn("t-2", &[decode()])
        .turn("t-3", &[query(RESULTS, answer(&["okk"], json!([[0]])))])
        // The record ends inside the fourth turn, after its docs ask.
        .put("t-4", "turn.started", &json!({"request": "q"}))
        .put(
            "t-4",
            "loop.ask",
            &query(DOCS, answer(&["title"], json!([["a"]]))),
        );
    let lines = read(&run.text(), &NAMED);
    let turns = of_line(&lines, "turn");
    let t = Some(true);
    let f = Some(false);
    let read: Vec<Three> = turns.iter().map(|line| stages_of(line)).collect();
    assert_eq!(read, [(f, t, f), (f, f, f), (None, f, f), (None, t, t)]);
    let total = of_line(&lines, "total")[0];
    assert_eq!(
        (&total["turns"], &total["whole_turns"]),
        (&json!(4), &json!(3))
    );
    assert_eq!(said(total, "seen"), [0, 2, 2]);
    assert_eq!(said(total, "asked"), [2, 2, 0]);
    assert_eq!(said(total, "found"), [1, 3, 0]);
    for stage in ["seen", "asked", "found"] {
        assert_eq!(said(total, stage).iter().sum::<u64>(), 4, "{stage}");
        assert_eq!(
            members(&total[stage]),
            ["false", "true", "unsaid"],
            "{stage}"
        );
    }
}
