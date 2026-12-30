//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! A turn's stages toward a docs lookup, counted from the trace, per
//! `weaver-analysis-Spec` section 12 as of 2026-12-26, on the planning
//! seat's request of 2026-12-24 and its rulings of that date: Seen, a tool
//! call of the turn failed; Asked, the loop asked the docs search; Found,
//! the search's answer holds a row.
//!
//! **Each stage has one road, and every line says which** ([`Roads`]). Seen
//! is read from `tool.call.completed`, the tool's name from the
//! `tool.call.started` before it. Asked and Found are read from the
//! `loop.ask` of `query` that names the docs search, whose name the caller
//! gives. The shapes are WeaverAgent's at `3d54fb6d`: `ToolOutcome` in
//! `crates/weaver-types/src/wire.rs`, `weaver-gate-runner-contract` section
//! 3 and `weaver-coordinator-loop-contract` section 2.2.
//!
//! **A `false` is written only where the record can say no.** A stage a
//! line of the turn shows is `true`. One no line shows is `false` only where
//! the copy holds the turn whole and every line that may have shown it was
//! read to its end ([`Stages::finish`] holds the rule, once). Otherwise the
//! stage has no member. A turn that is the unload's own, or is not settled,
//! says nothing of any stage and is counted apart, and one that holds a
//! `script` or a `translate` ask says nothing of Asked or Found, since a
//! script may look a thing up by a road this reader does not see.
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

/// The kind Asked and Found are read from.
pub const KIND: &str = "loop.ask";

/// The ask of it they are read from.
pub const QUERY: &str = "query";

/// The asks that may look a thing up by a road this reader does not see.
pub const OTHER_ROADS: [&str; 2] = ["script", "translate"];

/// The kind Seen is read from.
pub const COMPLETED: &str = "tool.call.completed";

/// The kind that names the tool of the call the next completion ends.
pub const STARTED: &str = "tool.call.started";

/// What the caller names.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Asked {
    /// The name of the docs search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
}

/// **The road each stage was read from**, on every line that says a stage. A
/// design that put the docs search on another road would leave Asked `false`
/// here, and this says what that `false` is of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Roads {
    pub seen: &'static str,
    /// Absent, as `found` is, where the caller named no docs search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
}

impl Roads {
    fn of(asked: &Asked) -> Self {
        let docs = asked
            .docs
            .as_ref()
            .map(|name| format!("{KIND} {QUERY} {name}"));
        Self {
            seen: COMPLETED,
            asked: docs.clone(),
            found: docs,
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

/// How a turn's tool calls ended. Every call is in exactly one of the counts
/// after the first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Calls {
    /// The calls: each completion, and each start no completion is known to
    /// answer.
    pub calls: usize,
    /// `run_python` that exited 0, and `write_file` that wrote its path.
    pub passed: usize,
    /// `run_python` that exited otherwise or was ended by a signal, and any
    /// call killed by the clock or for passing the limit on its memory. **Of
    /// the second it is not told whether the program ended there**: it may
    /// have gone on after a child of it was killed.
    pub failed: usize,
    /// Calls refused: nothing ran.
    pub refused: usize,
    /// Calls the machinery failed. The gate writes one of these for a runner
    /// it lost, whose program may have run part way.
    pub errored: usize,
    /// Calls killed by anything but the clock and the limit on memory.
    pub killed: usize,
    /// Results of a tool no rule here reads, the shell's among them.
    pub other_tool: usize,
    /// Results whose `exit` is no integer, or whose `signal` is neither an
    /// integer nor a string.
    pub other_type: usize,
    /// Completions of no form above, or whose tool is not named.
    pub unread: usize,
    /// Starts no completion is known to answer.
    pub unanswered: usize,
}

impl Calls {
    fn add(&mut self, other: &Calls) {
        self.calls += other.calls;
        self.passed += other.passed;
        self.failed += other.failed;
        self.refused += other.refused;
        self.errored += other.errored;
        self.killed += other.killed;
        self.other_tool += other.other_tool;
        self.other_type += other.other_type;
        self.unread += other.unread;
        self.unanswered += other.unanswered;
    }

    /// **Whether every call says it did not fail**: it passed, or it was
    /// refused and nothing ran. Any other call that did not fail cannot say.
    fn all_say_no(&self) -> bool {
        self.calls == self.passed + self.refused
    }

    /// Count one completion under how it ended, `tool` being the name its
    /// start gave.
    fn complete(&mut self, tool: Option<&str>, payload: Option<&RawValue>) {
        self.calls += 1;
        let at = |member: &str| payload.and_then(|payload| string_at(payload, member));
        let count = match at("outcome").as_deref() {
            Some("refused") => &mut self.refused,
            Some("errored") => &mut self.errored,
            Some("killed") => match at("by").as_deref() {
                Some("clock" | "memory") => &mut self.failed,
                Some(_) => &mut self.killed,
                None => &mut self.unread,
            },
            Some("result") => match (tool, at("content")) {
                (Some(tool), Some(content)) => self.result(tool, &content),
                _ => &mut self.unread,
            },
            _ => &mut self.unread,
        };
        *count += 1;
    }

    /// **The outcome `result` alone is no success**: the program ran to an
    /// end, and its `content` says which. The runner's answers are one JSON
    /// object (`weaver-gate-runner-contract` section 3), so a tool of another
    /// name is not read for one: the shell's content is its output, which may
    /// be any text.
    fn result(&mut self, tool: &str, content: &str) -> &mut usize {
        if !["run_python", "write_file"].contains(&tool) {
            return &mut self.other_tool;
        }
        let Ok(Value::Object(content)) = serde_json::from_str(content) else {
            return &mut self.unread;
        };
        match (tool, content.get("exit"), content.get("signal")) {
            ("run_python", Some(Value::Number(exit)), None) if !exit.is_f64() => {
                if exit.as_u64() == Some(0) {
                    &mut self.passed
                } else {
                    &mut self.failed
                }
            }
            ("run_python", Some(_), None) => &mut self.other_type,
            ("run_python", None, Some(Value::String(_))) => &mut self.failed,
            ("run_python", None, Some(Value::Number(signal))) if !signal.is_f64() => {
                &mut self.failed
            }
            ("run_python", None, Some(_)) => &mut self.other_type,
            ("write_file", None, None) if content.get("path").is_some_and(Value::is_string) => {
                &mut self.passed
            }
            _ => &mut self.unread,
        }
    }
}

/// The asks of the docs search.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct DocsTally {
    #[serde(flatten)]
    pub forms: Forms,
    /// Answers whose `rows` hold at least one row.
    pub with_rows: usize,
    /// Answers with no row that say they were not cut: the search found
    /// nothing. Of the asks, these alone say so.
    pub empty: usize,
    /// Answers whose `more` is `true`.
    pub more: usize,
    /// Those of `more` whose `rows` hold no row: the search matched a row
    /// too large for the answer, and the loop was given none.
    pub more_and_no_row: usize,
    /// Answers that hold no boolean `more`, so whether they were cut is not
    /// said.
    pub more_unsaid: usize,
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
    /// The turn's asks of [`OTHER_ROADS`]. Where one stands, Asked and Found
    /// are not said.
    pub script_or_translate: usize,
    pub roads: Roads,
    /// Present where the record can say: `true` where a call of the turn
    /// failed, and `false` only by the rule of [`Stages::finish`].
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
    pub calls: Calls,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<DocsTally>,
}

/// One query name a run's asks named, with how many named it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Named {
    pub name: String,
    pub asks: usize,
}

/// Of how many of a run's loop turns a stage is said `true`, said `false`,
/// and not said. The three, with the total's `wind_down` and `unsettled`, sum
/// to the run's turns.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Said {
    #[serde(rename = "true")]
    pub yes: usize,
    #[serde(rename = "false")]
    pub no: usize,
    pub unsaid: usize,
}

impl Said {
    fn of(turns: &[TurnLine], stage: impl Fn(&TurnLine) -> Option<bool>) -> Self {
        let mut said = Self::default();
        for turn in turns.iter().filter(|turn| turn.turn_kind.is_none()) {
            match stage(turn) {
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
    /// The turns that are the unload's own, and those the record does not
    /// settle (`turns.rs`). No stage is said of either, and neither stands in
    /// a stage's three counts.
    pub wind_down: usize,
    pub unsettled: usize,
    pub roads: Roads,
    /// Every `loop.ask` line of the run, whatever it asks. Where it is 0
    /// the record may be older than the kind, and Asked and Found have no
    /// member.
    pub loop_asks: usize,
    /// Those whose payload is absent or no object, or whose `ask` is absent
    /// or no string: which ask each is cannot be read, so it stands in no
    /// other count. It is the turns' own counts and those that name no turn.
    pub loop_asks_unread: usize,
    /// The loop turns each stage is said `true` of, said `false` of, and not
    /// said of, each stage counted by itself. Asked and Found are absent
    /// where the run holds no `loop.ask`.
    pub seen: Said,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked: Option<Said>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Said>,
    /// The calls and the docs asks of every turn of the run, whosever turn
    /// it is.
    pub calls: Calls,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<DocsTally>,
    /// Every query the run's asks named, in the order each was first asked,
    /// so a caller that does not know the names finds them here.
    pub queries: Vec<Named>,
    /// Query asks in a turn whose `arguments` name no query.
    pub unnamed: usize,
    /// Query, `script` and `translate` asks that name no turn: each is given
    /// to no turn and stands in no other count. Where one stands, or an ask that cannot be read
    /// names no turn, no turn of the run says `false` of Asked or Found.
    pub without_turn: usize,
    /// `tool.call.started` and `tool.call.completed` lines that name no turn,
    /// each given to none. Where one stands no turn of the run says `false`
    /// of Seen.
    pub tool_lines_without_turn: usize,
    /// Every ask of [`OTHER_ROADS`] a turn of the run holds.
    pub script_or_translate: usize,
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

/// A call started and not completed.
#[derive(Debug)]
struct Open {
    /// The name its start gave, where it gave one.
    tool: Option<String>,
    /// The run's stretch its start stands in, [`Run::stretch`].
    stretch: usize,
}

#[derive(Debug, Default)]
struct Turn {
    turn: String,
    calls: Calls,
    /// The call started and not completed.
    open: Option<Open>,
    docs: DocsTally,
    loop_asks_unread: usize,
    unnamed: usize,
    script_or_translate: usize,
}

impl Turn {
    /// A call started and never completed is counted: how it ended is not on
    /// the record.
    fn close_open(&mut self) {
        if self.open.take().is_some() {
            self.calls.calls += 1;
            self.calls.unanswered += 1;
        }
    }
}

#[derive(Debug, Default)]
struct Run {
    run: String,
    turns: Vec<Turn>,
    at: HashMap<String, usize>,
    /// Whose each turn is.
    judge: Turns,
    /// Which stretch of the run is being read. A new one begins where a line
    /// does not follow the one before it, by the rule of `turns.rs`, and at a
    /// tool line that names no turn. **A completion is a start's only within
    /// one stretch**: across two, another call may have started between them.
    stretch: usize,
    queries: Vec<Named>,
    named: HashMap<String, usize>,
    without_turn: usize,
    tool_lines_without_turn: usize,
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
#[serde(remote = "Self")]
struct Line {
    sequence: String,
    #[allow(dead_code)]
    session: Option<String>,
    run: String,
    turn: Option<String>,
    kind: String,
    payload: Option<Box<RawValue>>,
}
crate::record::object_only!(Line);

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
    /// record holds no stage**: its vocabulary does not name `loop.ask`, and
    /// a replay has no tool call to author (`weaver-diagnostic-Spec` section
    /// 3.2), so every stage would read `false` of a record that cannot hold
    /// the kinds. The caller refuses.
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
        let follows = run
            .judge
            .observe(&line.kind, line.turn.as_deref(), &line.sequence, payload);
        run.stretch += usize::from(!follows);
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
        if line.kind == STARTED || line.kind == COMPLETED {
            // **The harness makes one call at a time**, so a completion ends
            // the call the turn started last, and the start alone names the
            // tool. **A start of an earlier stretch names none**: the lines
            // between may have held its end and another call's start, so it
            // stands as a call whose end is not on the record.
            let Some(turn) = turn else {
                run.tool_lines_without_turn += 1;
                run.stretch += 1;
                return;
            };
            let held = &mut run.turns[turn];
            if line.kind == STARTED {
                held.close_open();
                held.open = Some(Open {
                    tool: payload.and_then(|payload| string_at(payload, "name")),
                    stretch: run.stretch,
                });
            } else {
                if held
                    .open
                    .as_ref()
                    .is_some_and(|open| open.stretch != run.stretch)
                {
                    held.close_open();
                }
                let tool = held.open.take().and_then(|open| open.tool);
                held.calls.complete(tool.as_deref(), payload);
            }
            return;
        }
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
            // One that names no turn is any turn's, as a query's is.
            if OTHER_ROADS.contains(&ask.as_str()) {
                match turn {
                    Some(turn) => run.turns[turn].script_or_translate += 1,
                    None => run.without_turn += 1,
                }
            }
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
            // with no row says the search found nothing only where its
            // `more` is `false`: cut before its first row it was, or may
            // have been, a search that matched.
            if let Some((answer, rows)) = form(value.as_ref(), &mut held.docs.forms) {
                let more = answer.get("more").and_then(Value::as_bool);
                held.docs.with_rows += usize::from(!rows.is_empty());
                held.docs.empty += usize::from(more == Some(false) && rows.is_empty());
                held.docs.more += usize::from(more == Some(true));
                held.docs.more_and_no_row += usize::from(more == Some(true) && rows.is_empty());
                held.docs.more_unsaid += usize::from(more.is_none());
            }
        }
    }

    /// The reading: each run's turns and its total. **`verdict` is where the
    /// grader's verdict joins a turn**, by the run and the turn, for Used and
    /// Flipped: the one place, so a caller that has verdicts changes nothing
    /// else. Today's caller has none and passes a function that answers none.
    pub fn finish(self, verdict: &dyn Fn(&str, &str) -> Option<Verdict>) -> Vec<RunStages> {
        let docs = self.asked.docs.is_some();
        let roads = Roads::of(&self.asked);
        // What `runs` says of each run, by the run's name.
        let said: HashMap<String, (bool, bool, bool)> = self
            .inventory
            .finish()
            .into_iter()
            .map(|entry| (entry.run, (entry.loaded, entry.unloaded, entry.whole)))
            .collect();
        self.runs
            .into_iter()
            .map(|mut run| {
                // **A `false` is written only where the record can say
                // no**, the one rule of section 12. A turn that is not a
                // loop's, or not known to be, says nothing. Of a loop's turn
                // a stage is `true` where a line shows it, and `false` only
                // where all of these hold, and it has no member otherwise:
                //
                // 1. the copy holds the turn whole: the lines a cut turn
                //    lost may have shown it;
                // 2. every line that may have shown it was read to its end.
                //    Seen: every call passed or was refused. Asked: no ask
                //    that cannot be read and no query that names none, in
                //    this turn or, naming no turn, in any. Found: that, and
                //    every docs ask answered no row and said it was not cut;
                // 3. for Asked and Found, the run holds a `loop.ask`: a
                //    record from before the kind holds none in any turn, as
                //    `turns.rs` reads it.
                //
                // **Asked and Found are not said at all beside a `script` or
                // a `translate` ask**, on the planning seat's ruling of
                // 2026-12-24.
                let kind_held = run.loop_asks > 0;
                let apart = run.without_turn > 0 || run.unread_without_turn > 0;
                let calls_apart = run.tool_lines_without_turn > 0;
                run.turns.iter_mut().for_each(Turn::close_open);
                let mut sum_calls = Calls::default();
                let mut sum_docs = DocsTally::default();
                let (mut whole_turns, mut unread, mut unnamed) = (0, run.unread_without_turn, 0);
                let mut script_or_translate = 0;
                let turns: Vec<TurnLine> = run
                    .turns
                    .iter()
                    .map(|held| {
                        sum_calls.add(&held.calls);
                        sum_docs.forms.add(&held.docs.forms);
                        sum_docs.with_rows += held.docs.with_rows;
                        sum_docs.empty += held.docs.empty;
                        sum_docs.more += held.docs.more;
                        sum_docs.more_and_no_row += held.docs.more_and_no_row;
                        sum_docs.more_unsaid += held.docs.more_unsaid;
                        unread += held.loop_asks_unread;
                        unnamed += held.unnamed;
                        script_or_translate += held.script_or_translate;
                        let whole = run.judge.whole(&held.turn);
                        whole_turns += usize::from(whole);
                        let turn_kind = run.judge.apart(Some(&held.turn));
                        let stage = |readable: bool, shown: bool, says_no: bool| {
                            (turn_kind.is_none() && readable && (shown || (whole && says_no)))
                                .then_some(shown)
                        };
                        let asks_road = docs && held.script_or_translate == 0;
                        let asks_read =
                            kind_held && !apart && held.loop_asks_unread == 0 && held.unnamed == 0;
                        let joined = verdict(&run.run, &held.turn);
                        TurnLine {
                            line: "turn",
                            run: run.run.clone(),
                            turn: held.turn.clone(),
                            turn_kind,
                            whole,
                            loop_asks_unread: held.loop_asks_unread,
                            unnamed: held.unnamed,
                            script_or_translate: held.script_or_translate,
                            roads: roads.clone(),
                            seen: stage(
                                true,
                                held.calls.failed > 0,
                                !calls_apart && held.calls.all_say_no(),
                            ),
                            asked: stage(asks_road, held.docs.forms.asks > 0, asks_read),
                            found: stage(
                                asks_road,
                                held.docs.with_rows > 0,
                                asks_read && held.docs.empty == held.docs.forms.asks,
                            ),
                            task: joined.as_ref().map(|joined| joined.task.clone()),
                            used: joined.as_ref().and_then(|joined| joined.used),
                            flipped: joined.as_ref().and_then(|joined| joined.flipped),
                            calls: held.calls,
                            docs: docs.then_some(held.docs),
                        }
                    })
                    .collect();
                let counts = run.judge.counts().unwrap_or_default();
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
                    wind_down: counts.wind_down,
                    unsettled: counts.unsettled,
                    roads: roads.clone(),
                    loop_asks: run.loop_asks,
                    loop_asks_unread: unread,
                    seen: Said::of(&turns, |turn| turn.seen),
                    asked: (docs && kind_held).then(|| Said::of(&turns, |turn| turn.asked)),
                    found: (docs && kind_held).then(|| Said::of(&turns, |turn| turn.found)),
                    calls: sum_calls,
                    docs: docs.then_some(sum_docs),
                    queries: run.queries,
                    unnamed,
                    without_turn: run.without_turn,
                    tool_lines_without_turn: run.tool_lines_without_turn,
                    script_or_translate,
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

    fn asks_session(&self) -> bool {
        false
    }

    fn line(&mut self, line: &str) -> Step {
        let Ok(parsed) = serde_json::from_str::<Line>(line) else {
            return Step::NotRead;
        };
        self.inventory.line(line);
        self.observe(parsed);
        Step::Continue
    }
}
