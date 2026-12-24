//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! A turn's stages toward a docs lookup, counted from the trace, per
//! `weaver-analysis-Spec` section 11 as of 2026-12-24, on the planning
//! seat's request of that date: Seen, a query's answer shows a failed tool
//! result; Asked, the loop asked the docs search; Found, the search's
//! answer holds a row.
//!
//! **It reads one kind, `loop.ask`, and of it the asks of `query`**, as
//! `weaver-trace-Spec` section 3 and `weaver-harness-loop-contract` section
//! 2.2 have them at WeaverAgent `daa11927`: the payload's `ask` is the ask's
//! name, a query's `arguments` hold its `name` and `params`, and its `value`
//! is `null`, `{"refused": r}` or `{"columns": [..], "rows": [[..], ..],
//! "more": b}`, whole.
//!
//! **Neither document says which query is the docs search, or how a failed
//! tool result shows in an answer**: a query's name and its result columns
//! are the agent's laid schema's. So the caller names both, [`Asked`], and a
//! stage whose names are not given is not read and has no member.
//!
//! **Used and Flipped are not read.** Each needs the grader's verdict on the
//! turn's task, and the trace names no task on a turn. [`Stages::finish`]
//! takes the one join there will be, a verdict by run and turn, and today's
//! caller passes none.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};
use crate::turns::{TurnKind, Turns};

/// The kind this reader reads.
pub const KIND: &str = "loop.ask";

/// The ask this reader reads.
pub const QUERY: &str = "query";

/// What the caller names, since the trace Spec does not.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Asked {
    /// The name of the docs search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    /// The query whose answer holds tool results, and what in it says a
    /// result failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Results>,
}

/// How a failed tool result shows in a query's answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Results {
    /// The query's name.
    pub query: String,
    /// The result column that says how a tool result ended.
    pub column: String,
    /// The value in that column that says it failed.
    pub value: Value,
}

impl Results {
    /// **The value is read as JSON where it is JSON, and as the string it is
    /// where it is not**, so `0` is the integer, `failed` the string and
    /// `"0"` the string of one digit. A result value is `null`, an integer, a
    /// string or a `json` column's value (the loop contract's section 2.2),
    /// and each is named this way.
    pub fn new(query: &str, column: &str, value: &str) -> Self {
        Self {
            query: query.to_string(),
            column: column.to_string(),
            value: serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string())),
        }
    }
}

/// The reading's first line: what the caller named, so the lines say by
/// which names they were counted.
#[derive(Debug, Serialize)]
pub struct Opening<'a> {
    /// Always `stages`.
    pub line: &'static str,
    #[serde(flatten)]
    pub asked: &'a Asked,
}

/// How the asks of one named query were answered. Every ask is in exactly
/// one of the four forms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Forms {
    /// The query asks that name the query.
    pub asks: usize,
    /// Those whose `value` is an object holding a list at `rows`.
    pub answered: usize,
    /// Those whose `value` is an object holding `refused` and no such list.
    pub refused: usize,
    /// Those whose `value` is `null`: the member did not answer, or the
    /// pass had halted.
    pub unanswered: usize,
    /// Those whose `value` is absent or of no form above: nothing is read
    /// from one.
    pub unread: usize,
}

/// The asks of the query that holds tool results.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ResultsTally {
    #[serde(flatten)]
    pub forms: Forms,
    /// Answers whose `columns` hold no column of the name given, so nothing
    /// in them says whether a result failed.
    pub without_column: usize,
    /// Answers that hold a failed result.
    pub failed: usize,
}

/// The asks of the docs search.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct DocsTally {
    #[serde(flatten)]
    pub forms: Forms,
    /// Answers whose `rows` hold at least one row.
    pub with_rows: usize,
}

impl Forms {
    fn add(&mut self, other: &Forms) {
        self.asks += other.asks;
        self.answered += other.answered;
        self.refused += other.refused;
        self.unanswered += other.unanswered;
        self.unread += other.unread;
    }
}

/// **The grader's verdict on a turn's task, the seam for Used and Flipped.**
/// Neither stage is defined here: what the grader writes is not known to
/// this crate as of 2026-12-24. The verdict names the task it is of, so the
/// turn's line carries the key the join was made by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub task: String,
    pub used: Option<bool>,
    pub flipped: Option<bool>,
}

/// One turn's line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TurnLine {
    /// Always `turn`.
    pub line: &'static str,
    pub run: String,
    pub turn: String,
    /// `wind_down` or `unsettled` where the turn is not a loop's, or not
    /// known to be, per `turns.rs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_kind: Option<TurnKind>,
    /// Present where the caller named how a failed result shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen: Option<bool>,
    /// Present, as `found` is, where the caller named the docs search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<bool>,
    /// The turn's task, where a verdict joined it. Absent today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// Absent today, as `flipped` is: both are the grader's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flipped: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<ResultsTally>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<DocsTally>,
}

/// One query name a run's asks named, with how many named it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Named {
    pub name: String,
    pub asks: usize,
}

/// One run's totals, its last line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Total {
    /// Always `total`.
    pub line: &'static str,
    pub run: String,
    /// The distinct turns the run's lines name, each of which has a line.
    pub turns: usize,
    /// The turns each stage is true of, each stage counted by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<ResultsTally>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<DocsTally>,
    /// Every query the run's asks named, in the order each was first asked,
    /// so a caller that does not know the names finds them here.
    pub queries: Vec<Named>,
    /// Query asks in a turn whose `arguments` name no query.
    pub unnamed: usize,
    /// Query asks that name no turn: each is given to no turn and stands in
    /// no other count.
    pub without_turn: usize,
    /// `true` where the run was read from a run's file that is not clean
    /// (section 5), so the counts are of the lines the copy holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unvouched: Option<bool>,
}

/// One run's reading: a line for each turn, then its total.
#[derive(Debug, Clone, PartialEq)]
pub struct RunStages {
    pub turns: Vec<TurnLine>,
    pub total: Total,
}

#[derive(Debug, Default)]
struct Turn {
    turn: String,
    results: ResultsTally,
    docs: DocsTally,
}

#[derive(Debug, Default)]
struct Run {
    run: String,
    turns: Vec<Turn>,
    at: HashMap<String, usize>,
    /// Whose each turn is.
    judge: Turns,
    queries: Vec<Named>,
    named: HashMap<String, usize>,
    unnamed: usize,
    without_turn: usize,
}

// The reader admits a line with no session, as the other serving readers do.
#[derive(Deserialize)]
struct Line {
    sequence: String,
    run: String,
    turn: Option<String>,
    kind: String,
    payload: Option<Box<RawValue>>,
}

/// The reader, gathered on the drain: every run, in the order each first
/// landed.
#[derive(Debug, Default)]
pub struct Stages {
    asked: Asked,
    runs: Vec<Run>,
    at: HashMap<String, usize>,
}

/// A member read as the string it holds, and not as its spelling, as
/// `turns.rs` reads a close: JSON lets a writer escape any character.
fn string_at(payload: &RawValue, path: &str) -> Option<String> {
    serde_json::from_str(value_at(payload, path)?.get()).ok()
}

impl Stages {
    pub fn new(asked: Asked) -> Self {
        Self {
            asked,
            ..Self::default()
        }
    }

    /// The reading's first line.
    pub fn opening(&self) -> Opening<'_> {
        Opening {
            line: "stages",
            asked: &self.asked,
        }
    }

    /// The runs drained, in the order each first landed.
    pub fn runs(&self) -> Vec<String> {
        self.runs.iter().map(|run| run.run.clone()).collect()
    }

    fn observe(&mut self, line: Line) {
        let at = *self.at.entry(line.run.clone()).or_insert_with(|| {
            self.runs.push(Run {
                run: line.run.clone(),
                ..Run::default()
            });
            self.runs.len() - 1
        });
        let run = &mut self.runs[at];
        let payload = line.payload.as_deref();
        run.judge
            .observe(&line.kind, line.turn.as_deref(), &line.sequence, payload);
        // **Every turn the run's lines name has a line**, as `runs` counts
        // them, whether or not it holds an ask.
        let turn = line.turn.as_ref().map(|turn| {
            *run.at.entry(turn.clone()).or_insert_with(|| {
                run.turns.push(Turn {
                    turn: turn.clone(),
                    ..Turn::default()
                });
                run.turns.len() - 1
            })
        });
        if line.kind != KIND {
            return;
        }
        // **A query ask is a `loop.ask` whose `ask` is the string `query`.**
        // A payload that is no object holds no `ask`, and is said by the line
        // of what the crate does not know (section 2).
        let Some(payload) = payload else { return };
        if string_at(payload, "ask").as_deref() != Some(QUERY) {
            return;
        }
        // **A query ask that names no turn is given to none.** The recorder
        // refuses a `loop.ask` without a turn (`weaver-trace-Spec` section
        // 3), so no writer known wrote it, and the bracket it landed in
        // would be a guess at the turn a stage is counted for. It is
        // counted, so it is not lost.
        let Some(turn) = turn else {
            run.without_turn += 1;
            return;
        };
        let Some(name) = string_at(payload, "arguments.name") else {
            run.unnamed += 1;
            return;
        };
        match run.named.get(&name) {
            Some(at) => run.queries[*at].asks += 1,
            None => {
                run.named.insert(name.clone(), run.queries.len());
                run.queries.push(Named {
                    name: name.clone(),
                    asks: 1,
                });
            }
        }
        let value: Option<Value> =
            value_at(payload, "value").and_then(|value| serde_json::from_str(value.get()).ok());
        let held = &mut run.turns[turn];
        if self.asked.docs.as_deref() == Some(name.as_str()) {
            let rows = form(value.as_ref(), &mut held.docs.forms);
            // **Found: the answer's `rows` hold at least one row.**
            if rows.is_some_and(|(_, rows)| !rows.is_empty()) {
                held.docs.with_rows += 1;
            }
        }
        if let Some(results) = &self.asked.results
            && results.query == name
            && let Some((answer, rows)) = form(value.as_ref(), &mut held.results.forms)
        {
            // **Seen: a row holds the value given in a column of the name
            // given.** A name may repeat among `columns` (the loop
            // contract's section 2.2), and every column of the name is read.
            let columns: Vec<usize> = answer
                .get("columns")
                .and_then(Value::as_array)
                .map(|columns| {
                    columns
                        .iter()
                        .enumerate()
                        .filter(|(_, column)| column.as_str() == Some(results.column.as_str()))
                        .map(|(at, _)| at)
                        .collect()
                })
                .unwrap_or_default();
            if columns.is_empty() {
                held.results.without_column += 1;
            } else if rows.iter().filter_map(Value::as_array).any(|row| {
                columns
                    .iter()
                    .any(|at| row.get(*at) == Some(&results.value))
            }) {
                held.results.failed += 1;
            }
        }
    }

    /// The reading: each run's turns and its total. **`verdict` is where the
    /// grader's verdict joins a turn**, by the run and the turn, for Used and
    /// Flipped: the one place, so a caller that has verdicts changes nothing
    /// else. Today's caller has none and passes a function that answers none.
    pub fn finish(self, verdict: &dyn Fn(&str, &str) -> Option<Verdict>) -> Vec<RunStages> {
        let docs = self.asked.docs.is_some();
        let results = self.asked.results.is_some();
        self.runs
            .into_iter()
            .map(|run| {
                let mut sum_results = ResultsTally::default();
                let mut sum_docs = DocsTally::default();
                let (mut seen, mut asked, mut found) = (0, 0, 0);
                let turns: Vec<TurnLine> = run
                    .turns
                    .iter()
                    .map(|held| {
                        sum_results.forms.add(&held.results.forms);
                        sum_results.without_column += held.results.without_column;
                        sum_results.failed += held.results.failed;
                        sum_docs.forms.add(&held.docs.forms);
                        sum_docs.with_rows += held.docs.with_rows;
                        seen += usize::from(held.results.failed > 0);
                        asked += usize::from(held.docs.forms.asks > 0);
                        found += usize::from(held.docs.with_rows > 0);
                        let joined = verdict(&run.run, &held.turn);
                        TurnLine {
                            line: "turn",
                            run: run.run.clone(),
                            turn: held.turn.clone(),
                            turn_kind: run.judge.apart(Some(&held.turn)),
                            seen: results.then_some(held.results.failed > 0),
                            asked: docs.then_some(held.docs.forms.asks > 0),
                            found: docs.then_some(held.docs.with_rows > 0),
                            task: joined.as_ref().map(|joined| joined.task.clone()),
                            used: joined.as_ref().and_then(|joined| joined.used),
                            flipped: joined.as_ref().and_then(|joined| joined.flipped),
                            results: results.then_some(held.results),
                            docs: docs.then_some(held.docs),
                        }
                    })
                    .collect();
                let total = Total {
                    line: "total",
                    run: run.run,
                    turns: turns.len(),
                    seen: results.then_some(seen),
                    asked: docs.then_some(asked),
                    found: docs.then_some(found),
                    results: results.then_some(sum_results),
                    docs: docs.then_some(sum_docs),
                    queries: run.queries,
                    unnamed: run.unnamed,
                    without_turn: run.without_turn,
                    unvouched: None,
                };
                RunStages { turns, total }
            })
            .collect()
    }
}

/// Count one ask under the form of its `value`, and answer the answer and
/// its rows where it has them. An object holding a list at `rows` is an
/// answer; one holding `refused` and no such list is a refusal; `null` is
/// the member not answering; and anything else is read as nothing: an absent
/// `value`, one in the digest form, one that does not read as a value, and
/// one of another shape.
fn form<'a>(
    value: Option<&'a Value>,
    forms: &mut Forms,
) -> Option<(&'a serde_json::Map<String, Value>, &'a Vec<Value>)> {
    forms.asks += 1;
    match value {
        Some(Value::Null) => forms.unanswered += 1,
        Some(Value::Object(answer)) => {
            if let Some(Value::Array(rows)) = answer.get("rows") {
                forms.answered += 1;
                return Some((answer, rows));
            }
            if answer.contains_key("refused") {
                forms.refused += 1;
            } else {
                forms.unread += 1;
            }
        }
        _ => forms.unread += 1,
    }
    None
}

impl Reader for Stages {
    fn event(&mut self, _event: &Event) -> Step {
        Step::Continue
    }

    fn line(&mut self, line: &str) -> Step {
        if let Ok(parsed) = serde_json::from_str::<Line>(line) {
            self.observe(parsed);
        }
        Step::Continue
    }
}
