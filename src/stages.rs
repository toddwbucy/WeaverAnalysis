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
//! **A `false` is written only where the record can say no.** A stage a
//! line of the turn shows is `true`. One no line shows is `false` only where
//! the run holds a `loop.ask`, the copy holds the turn whole, and every line
//! that may have shown the stage was read to its end ([`Stages::finish`]
//! holds the rule, once). Otherwise the stage has no member: a turn cut off
//! may have lost the ask, a run that holds no `loop.ask` may be older than
//! the kind, as `turns.rs` reads it, and an ask that cannot be read, a
//! query that names none, a value that is unread, an answer without the
//! column named and an answer cut at its bound may each have held what the
//! stage asks for. A diagnostic record refuses, since its vocabulary does
//! not name the kind. Each run's total says of how many turns each stage is
//! `true`, `false` and unsaid, and carries what `runs` says of the run, in
//! its words, read by its own reader.
//!
//! **Used and Flipped are not read.** Each needs the grader's verdict on the
//! turn's task, and the trace names no task on a turn. [`Stages::finish`]
//! takes the one join there will be, a verdict by run and turn, and today's
//! caller passes none.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_json::value::RawValue;

use crate::inventory::Inventory;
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
    /// The value in that column that says it failed. **A `boolean` column's
    /// value is the integer 0 or 1** (the loop contract's section 2.2), so
    /// such a column is named by `0` or `1`: `true` and `false` are JSON's
    /// own and equal no integer.
    pub value: Value,
}

impl Results {
    /// **The value is read as JSON where it is JSON, and as the string it is
    /// where it is not**, so `0` is the integer, `failed` the string and
    /// `"0"` the string of one digit. A result value is `null`, an integer, a
    /// string or a `json` column's value (the loop contract's section 2.2),
    /// and each is named this way.
    ///
    /// **`null` refuses.** A `null` in a column is no value, so it names no
    /// way a result ended, and every row that holds a value would count as
    /// one of another type.
    pub fn new(query: &str, column: &str, value: &str) -> Result<Self, String> {
        let value =
            serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));
        if value.is_null() {
            return Err(
                "--failed-value null names no value: a `null` in a column is no value, so it \
                 says of no result that it failed"
                    .to_string(),
            );
        }
        Ok(Self {
            query: query.to_string(),
            column: column.to_string(),
            value,
        })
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
    /// Rows whose column of the name holds a value, not `null`, of another
    /// type than the value given, an integer and a real number being two:
    /// no such row can match, so a count here beside no `failed` says the
    /// value was given in the wrong type.
    pub other_type: usize,
    /// Answers whose `more` is `true`: the member stopped before a row, so
    /// a failed result may stand in a row the answer does not hold.
    pub more: usize,
}

/// The asks of the docs search.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct DocsTally {
    #[serde(flatten)]
    pub forms: Forms,
    /// Answers whose `rows` hold at least one row.
    pub with_rows: usize,
    /// Answers whose `more` is `true`.
    pub more: usize,
    /// Those of `more` whose `rows` hold no row: the search matched a row
    /// too large for the answer, and the loop was given none. It is not
    /// Found, since Found is what the loop was shown.
    pub more_and_no_row: usize,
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
    /// Whether the copy holds the turn whole, as `Turns::whole` says it:
    /// its `turn.started` stands, its `turn.closed` landed, and no line was
    /// lost while its bracket was the open one.
    pub whole: bool,
    /// The turn's `loop.ask` lines whose ask cannot be read.
    pub loop_asks_unread: usize,
    /// The turn's query asks that name no query.
    pub unnamed: usize,
    /// Present where the caller named how a failed result shows and the
    /// record can say: `true` where a line held shows it, and `false` only
    /// by the rule of [`Stages::finish`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen: Option<bool>,
    /// Present, as `found` is, where the caller named the docs search and
    /// the record can say, by the same rule.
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

/// Of how many of a run's turns a stage is said `true`, said `false`, and
/// not said. The three sum to the run's turns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Said {
    #[serde(rename = "true")]
    pub yes: usize,
    #[serde(rename = "false")]
    pub no: usize,
    pub unsaid: usize,
}

impl Said {
    fn of<'a>(stages: impl Iterator<Item = &'a Option<bool>>) -> Self {
        let mut said = Self::default();
        for stage in stages {
            match stage {
                Some(true) => said.yes += 1,
                Some(false) => said.no += 1,
                None => said.unsaid += 1,
            }
        }
        said
    }
}

/// One run's totals, its last line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Total {
    /// Always `total`.
    pub line: &'static str,
    pub run: String,
    /// What `runs` says of the run, in its words and by its reader: its
    /// `load` landed, its `unload` landed, and the drain holds it from the
    /// one to the other with nothing after.
    pub loaded: bool,
    pub unloaded: bool,
    pub whole: bool,
    /// The distinct turns the run's lines name, each of which has a line.
    pub turns: usize,
    /// Those the copy holds whole: a stage is `false` only of one of these.
    pub whole_turns: usize,
    /// Every `loop.ask` line of the run, whatever it asks. Where it is 0
    /// the record may be older than the kind, and no stage has a member.
    pub loop_asks: usize,
    /// Those whose payload is absent or no object, or whose `ask` is absent
    /// or no string: which ask each is cannot be read, so it stands in no
    /// other count. It is the turns' own counts and those that name no turn.
    pub loop_asks_unread: usize,
    /// The turns each stage is said `true` of, said `false` of, and not
    /// said of, each stage counted by itself, and absent where the run holds
    /// no `loop.ask`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen: Option<Said>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Said>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Said>,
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
    /// no other count. Where one stands, or an ask that cannot be read
    /// names no turn, no turn of the run says `false`.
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
    loop_asks_unread: usize,
    unnamed: usize,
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
    without_turn: usize,
    loop_asks: usize,
    /// The asks that cannot be read and name no turn.
    unread_without_turn: usize,
    /// The run holds a `replay.opened`.
    replay: bool,
}

// The reader admits a line with no session, as the other serving readers do.
// **It takes the lines `runs` takes and no other**, so each run's total can
// carry what `runs` says of it: `session` is held to that end alone.
#[derive(Deserialize)]
struct Line {
    sequence: String,
    #[allow(dead_code)]
    session: Option<String>,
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
    /// The reader of `runs`, given every line this reader takes.
    inventory: Inventory,
}

/// The name of a value's type: JSON's six, with a number told as an integer
/// or a real number. **An integer never equals a real number** (the loop
/// contract's section 2.2 compares so, and JSON values here do), so `0.0`
/// given against a column of integers is a value of another type.
fn type_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(number) if number.is_f64() => "real",
        Value::Number(_) => "integer",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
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

    /// The first run drained that is a replay, where one is. **A diagnostic
    /// record holds no stage**: its vocabulary does not name `loop.ask`
    /// (`weaver-diagnostic-Spec` section 3.2), so every stage would read
    /// `false` of a record that cannot hold the kind. The caller refuses.
    pub fn replay(&self) -> Option<&str> {
        self.runs
            .iter()
            .find(|run| run.replay)
            .map(|run| run.run.as_str())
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
        run.replay |= line.kind == "replay.opened";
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
        run.loop_asks += 1;
        // **A query ask is a `loop.ask` whose `ask` is the string `query`.**
        // **A `loop.ask` whose ask cannot be read is counted**: its payload
        // is absent or no object, or its `ask` is absent or no string. It
        // may have been a query, so it is not passed over in silence.
        let ask = payload.and_then(|payload| string_at(payload, "ask"));
        let (Some(payload), Some(ask)) = (payload, ask) else {
            match turn {
                Some(turn) => run.turns[turn].loop_asks_unread += 1,
                None => run.unread_without_turn += 1,
            }
            return;
        };
        if ask != QUERY {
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
            run.turns[turn].unnamed += 1;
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
            // **Found: the answer's `rows` hold at least one row.** An answer
            // with no row and `more` `true` is not Found: the search matched
            // a row past the answer's bound and the loop was shown none. It
            // is counted, so the reader sees it.
            if let Some((answer, rows)) = form(value.as_ref(), &mut held.docs.forms) {
                let more = answer.get("more") == Some(&Value::Bool(true));
                held.docs.with_rows += usize::from(!rows.is_empty());
                held.docs.more += usize::from(more);
                held.docs.more_and_no_row += usize::from(more && rows.is_empty());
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
            held.results.more += usize::from(answer.get("more") == Some(&Value::Bool(true)));
            if columns.is_empty() {
                held.results.without_column += 1;
            } else {
                // **A value of another JSON type than the one given matches
                // nothing, and the rows that hold one are counted**, so a
                // `boolean` column asked for `false` shows as rows of
                // another type and not as no failure. A `null` is no value
                // and is not counted.
                let given = type_of(&results.value);
                let mut failed = false;
                for row in rows.iter().filter_map(Value::as_array) {
                    let held_at = || columns.iter().filter_map(|at| row.get(*at));
                    failed |= held_at().any(|held| held == &results.value);
                    held.results.other_type += usize::from(
                        held_at().any(|held| !held.is_null() && type_of(held) != given),
                    );
                }
                held.results.failed += usize::from(failed);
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
        // What `runs` says of each run, by the run's name.
        let said: HashMap<String, (bool, bool, bool)> = self
            .inventory
            .finish()
            .into_iter()
            .map(|entry| (entry.run, (entry.loaded, entry.unloaded, entry.whole)))
            .collect();
        self.runs
            .into_iter()
            .map(|run| {
                // **A `false` is written only where the record can say
                // no**, the one rule of section 11. A stage is `true` where
                // a line of the turn shows it. It is `false` only where all
                // of these hold, and has no member otherwise:
                //
                // 1. the run holds a `loop.ask`: a record from before the
                //    kind holds none in any turn, as `turns.rs` reads it;
                // 2. the copy holds the turn whole: the lines a cut turn
                //    lost may have held the ask;
                // 3. every line that may have shown the stage was read to
                //    its end. An ask that cannot be read and a query that
                //    names none may have been the stage's own, in this turn
                //    or, naming no turn, in any. A value that is unread may
                //    have held a row. An answer without the column named
                //    says nothing of a failed result, and one cut at its
                //    bound may hold one in a row it does not carry.
                //
                // A docs answer with no row and `more` is read to its end:
                // the loop was shown no row, and that is Found's `false`.
                let kind_held = run.loop_asks > 0;
                let apart = run.without_turn > 0 || run.unread_without_turn > 0;
                let mut sum_results = ResultsTally::default();
                let mut sum_docs = DocsTally::default();
                let (mut whole_turns, mut unread, mut unnamed) = (0, run.unread_without_turn, 0);
                let turns: Vec<TurnLine> = run
                    .turns
                    .iter()
                    .map(|held| {
                        sum_results.forms.add(&held.results.forms);
                        sum_results.without_column += held.results.without_column;
                        sum_results.failed += held.results.failed;
                        sum_results.other_type += held.results.other_type;
                        sum_results.more += held.results.more;
                        sum_docs.forms.add(&held.docs.forms);
                        sum_docs.with_rows += held.docs.with_rows;
                        sum_docs.more += held.docs.more;
                        sum_docs.more_and_no_row += held.docs.more_and_no_row;
                        unread += held.loop_asks_unread;
                        unnamed += held.unnamed;
                        let whole = run.judge.whole(&held.turn);
                        whole_turns += usize::from(whole);
                        // What a line of the turn could not be read to say,
                        // of any stage and then of each.
                        let any = apart || held.loop_asks_unread > 0 || held.unnamed > 0;
                        let seen_unread = held.results.forms.unread > 0
                            || held.results.without_column > 0
                            || held.results.more > 0;
                        let found_unread = held.docs.forms.unread > 0;
                        let stage = |named: bool, shown: bool, unread: bool| {
                            (named && (shown || (kind_held && whole && !any && !unread)))
                                .then_some(shown)
                        };
                        let joined = verdict(&run.run, &held.turn);
                        TurnLine {
                            line: "turn",
                            run: run.run.clone(),
                            turn: held.turn.clone(),
                            turn_kind: run.judge.apart(Some(&held.turn)),
                            whole,
                            loop_asks_unread: held.loop_asks_unread,
                            unnamed: held.unnamed,
                            seen: stage(results, held.results.failed > 0, seen_unread),
                            asked: stage(docs, held.docs.forms.asks > 0, false),
                            found: stage(docs, held.docs.with_rows > 0, found_unread),
                            task: joined.as_ref().map(|joined| joined.task.clone()),
                            used: joined.as_ref().and_then(|joined| joined.used),
                            flipped: joined.as_ref().and_then(|joined| joined.flipped),
                            results: results.then_some(held.results),
                            docs: docs.then_some(held.docs),
                        }
                    })
                    .collect();
                let (loaded, unloaded, whole) =
                    said.get(&run.run).copied().unwrap_or((false, false, false));
                let total = Total {
                    line: "total",
                    run: run.run,
                    loaded,
                    unloaded,
                    whole,
                    turns: turns.len(),
                    whole_turns,
                    loop_asks: run.loop_asks,
                    loop_asks_unread: unread,
                    seen: (results && kind_held)
                        .then(|| Said::of(turns.iter().map(|turn| &turn.seen))),
                    asked: (docs && kind_held)
                        .then(|| Said::of(turns.iter().map(|turn| &turn.asked))),
                    found: (docs && kind_held)
                        .then(|| Said::of(turns.iter().map(|turn| &turn.found))),
                    results: results.then_some(sum_results),
                    docs: docs.then_some(sum_docs),
                    queries: run.queries,
                    unnamed,
                    without_turn: run.without_turn,
                    unvouched: None,
                };
                RunStages { turns, total }
            })
            .collect()
    }
}

/// Count one ask under the form of its `value`, and answer the answer and
/// its rows where it has them. An object holding a list of lists at `rows`
/// is an answer; one holding `refused` and no list there is a refusal;
/// `null` is the member not answering; and anything else is read as nothing:
/// an absent `value`, one in the digest form, one that does not read as a
/// value, one whose `rows` holds a row that is no list, and one of another
/// shape.
fn form<'a>(
    value: Option<&'a Value>,
    forms: &mut Forms,
) -> Option<(&'a serde_json::Map<String, Value>, &'a Vec<Value>)> {
    forms.asks += 1;
    match value {
        Some(Value::Null) => forms.unanswered += 1,
        Some(Value::Object(answer)) => match answer.get("rows") {
            Some(Value::Array(rows)) if rows.iter().all(Value::is_array) => {
                forms.answered += 1;
                return Some((answer, rows));
            }
            Some(Value::Array(_)) => forms.unread += 1,
            _ if answer.contains_key("refused") => forms.refused += 1,
            _ => forms.unread += 1,
        },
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
            self.inventory.line(line);
            self.observe(parsed);
        }
        Step::Continue
    }
}
