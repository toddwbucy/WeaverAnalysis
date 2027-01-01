//! conforms: analysis-chat-reads-exchange-by-exchange
//! conforms: analysis-turn-digest-is-its-own-lines
//! conforms: analysis-a-context-not-told-is-refused
//!
//! A conversation, one exchange after another over every run given, per
//! `weaver-analysis-Spec` section 13: what the person typed, what the loop
//! asked and was answered, what was put in front of the model, what came
//! back, the times and how the turn ended. `page.rs` writes the same lines
//! as a page for a person.
//!
//! **What the record spelled is spliced, and what it does not say is
//! absent.** A reply the loop wrote itself stands in the record as a digest,
//! so its text is given only where a message of the turn holds it.
//!
//! **A turn's digest is over its own lines**, from its `turn.started` to its
//! `turn.closed` as they landed, so it is the same from a run's file and from
//! a bare record, and stands before the run has ended.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::{Deref, DerefMut};

use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::changes::{self, Came};
use crate::feed::{Break, Kind};
use crate::input::BreakEntry;
use crate::lineage::{Span, overlapping};
use crate::lost::{Loss, Losses, Short, is_loss};
use crate::ran::{self, Ran};
use crate::record::{Event, value_at};
use crate::refusal::Refusal;
use crate::replay::Context;
use crate::shown::{self, After, Row};
use crate::stream::{Reader, Step as Drain};
use crate::turns::{TurnKind, Turns};
use crate::unsure::{Drawn, Unsure};

/// The kinds a line or a step is made of, each with the payload members
/// spliced. A kind that is not here is not shown: `transcript` shows a turn's
/// path, its matches and what they saved.
const SHOWN: &[(&str, &[&str])] = &[
    ("message.system", &["role", "content"]),
    ("message.restored", &["role", "content"]),
    ("message.user", &["role", "content"]),
    ("message.assistant", &["role", "content"]),
    ("message.tool_result", &["role", "content"]),
    ("model.request", &["rendered"]),
    ("model.output", &["emission", "finish"]),
    ("tool.call.started", &["name", "arguments", "exchange"]),
    (
        "tool.call.completed",
        &[
            "outcome", "content", "reason", "detail", "partial", "by", "exchange",
        ],
    ),
    // `omitted` counts the older turns that did not fit in the answer.
    ("recall", &["ask", "returned", "count", "omitted", "seated"]),
    ("flush", &["resident_before", "resident_after"]),
    (
        "elision",
        &["from", "to", "resident_before", "resident_after"],
    ),
    (
        "state.append",
        &["table", "append", "values", "origin", "derived_from"],
    ),
    ("state.change", ROW),
    ("state.remove", ROW),
    ("fault", &["case"]),
    ("refusal", &["seam", "asked", "refusal", "case"]),
    ("score", &["predicate", "passed", "ratio"]),
    ("fork.opened", &["run", "source"]),
    ("fork.closed", &["run", "outcome", "lost"]),
];

/// The members of a changed or a removed row's record.
const ROW: &[&str] = &[
    "table",
    "write",
    "values",
    "before",
    "origin",
    "derived_from",
];

/// The members of a `loop.ask`, each of which may stand as its digest.
const ASK: &[&str] = &[
    "ask",
    "arguments",
    "arguments_sha256",
    "arguments_bytes",
    "value",
    "value_sha256",
    "value_bytes",
    "written",
];

/// One thing that happened, in the order it landed: its kind, its sequence,
/// and the members the record held, each as the record spelled it.
#[derive(Debug, Clone)]
pub struct Step {
    pub kind: String,
    pub sequence: String,
    /// The envelope's `wall_ms`, on a step of a turn. One between the turns
    /// has it on its line.
    pub wall_ms: Option<Box<RawValue>>,
    pub members: Vec<(&'static str, Box<RawValue>)>,
    /// On a `message.user` in a turn that says what was typed: the places in
    /// `content` of the blocks that are neither it nor of the two below.
    pub added: Vec<usize>,
    /// Of the blocks that hold all of it with more around it.
    pub around: Vec<usize>,
    /// Of the blocks that are a part of it.
    pub part: Vec<usize>,
    /// It landed after its turn's close, so the turn's digest does not hold it.
    late: bool,
    /// On a `query` in a turn that brought rows: what the record proves of
    /// each, in their order (`shown.rs`).
    pub rows_shown: Option<Vec<Row>>,
    /// On the record of a loop's change: what its ask says came of it.
    pub came: Option<Came>,
}

impl Serialize for Step {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let mut map = to.serialize_map(None)?;
        map.serialize_entry("kind", &self.kind)?;
        map.serialize_entry("sequence", &self.sequence)?;
        if let Some(wall_ms) = &self.wall_ms {
            map.serialize_entry("wall_ms", wall_ms)?;
        }
        for (name, value) in &self.members {
            map.serialize_entry(name, value)?;
        }
        for (name, places) in [
            ("added", &self.added),
            ("around", &self.around),
            ("part", &self.part),
        ] {
            if !places.is_empty() {
                map.serialize_entry(name, places)?;
            }
        }
        if let Some(rows) = &self.rows_shown {
            map.serialize_entry("rows_shown", rows)?;
        }
        if let Some(came) = &self.came {
            map.serialize_entry("landing", came.landing)?;
            if let Some(refused) = &came.refused {
                map.serialize_entry("refused", refused)?;
            }
        }
        map.end()
    }
}

impl Step {
    fn member(&self, name: &str) -> Option<&RawValue> {
        self.members
            .iter()
            .find(|(held, _)| *held == name)
            .map(|(_, value)| &**value)
    }

    /// The text of a message, its text blocks joined.
    fn text(&self) -> Option<String> {
        self.member("content")
            .and_then(blocks)
            .map(|blocks| blocks.into_iter().flatten().collect())
    }
}

/// Each block's text, none for a block of another sort, so a place among
/// these is a place in the content. A content that is one string is one block.
fn blocks(content: &RawValue) -> Option<Vec<Option<String>>> {
    let text = |value: &serde_json::Value| value.as_str().map(str::to_owned);
    match serde_json::from_str(content.get()).ok()? {
        serde_json::Value::Array(blocks) => Some(
            blocks
                .iter()
                .map(|block| block.get("text").and_then(text))
                .collect(),
        ),
        other => text(&other).map(|one| vec![Some(one)]),
    }
}

/// Each block's text as [`blocks`] gives it, but read one by one: a block that
/// does not read is none, and loses no other its place. It says which blocks
/// were typed and is no text to take a digest of.
fn placed(content: &RawValue) -> Vec<Option<String>> {
    match serde_json::from_str::<Vec<&RawValue>>(content.get()) {
        Ok(each) => each
            .iter()
            .map(|block| {
                let block = serde_json::from_str::<serde_json::Value>(block.get()).ok()?;
                block.get("text")?.as_str().map(str::to_owned)
            })
            .collect(),
        Err(_) => vec![serde_json::from_str(content.get()).ok()],
    }
}

/// What the turn's reply was, where its close says.
#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    /// `model` for a decode's text, `loop` for the loop's own, `none` where
    /// the close says there was no reply.
    pub by: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decode: Option<usize>,
    /// The sequence of the `model.output` that is the decode's answer, absent
    /// where the record does not say which.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_sha256: Option<String>,
    /// Absent where the record does not hold it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Present and true where the close holds words for the loop's reply that
    /// are not those of its digest. They are not given.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub text_unmatched: bool,
}

/// A turn's steps, which a brief reading leaves out. **Left out is not empty**:
/// a turn with no step says `[]`, so the member's absence is the ask's.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(transparent)]
pub struct Steps {
    held: Vec<Step>,
    #[serde(skip)]
    left_out: bool,
}

impl Steps {
    fn left_out(&self) -> bool {
        self.left_out
    }
}

impl Deref for Steps {
    type Target = Vec<Step>;

    fn deref(&self) -> &Vec<Step> {
        &self.held
    }
}

impl DerefMut for Steps {
    fn deref_mut(&mut self) -> &mut Vec<Step> {
        &mut self.held
    }
}

/// Why a turn takes no mark or cannot be replayed: a fixed word for a program
/// and a sentence for a person, so a page holds no rule of its own
/// (`weaver-analysis-web-contract` section 2.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Why {
    pub reason: &'static str,
    pub words: &'static str,
}

pub const NOT_ENDED: Why = Why {
    reason: "not_ended",
    words: "This turn has not ended.",
};
const NOT_WHOLE: Why = Why {
    reason: "not_whole",
    words: "Part of this turn is missing from the record.",
};
const NOT_ASKED: Why = Why {
    reason: "not_asked",
    words: "The model was not asked anything here.",
};
const PLAYS_ON: Why = Why {
    reason: crate::lineage::RUN_PLAYS_ON,
    words: "This conversation was cut from another, and it is not yet possible to go back in it.",
};
const RUNS_OVERLAP: Why = Why {
    reason: crate::lineage::RUNS_OVERLAP,
    words: "This conversation began while another was still open, and the record does not say \
            whether it was cut from it, so it is not possible to go back in it.",
};
const CONTEXT_NOT_KNOWN: Why = Why {
    reason: crate::replay::CONTEXT_NOT_KNOWN,
    words: "The agent's working memory was emptied, and the record does not say what the model \
            was shown after that, so it is not possible to go back here.",
};
const FURTHER_MODEL: Why = Why {
    reason: crate::replay::FURTHER_MODEL,
    words: "The agent asked a second model by this point, and it is not yet possible to go back \
            in such a conversation from there.",
};
const NOT_MEASURED: Why = Why {
    reason: "not_measured",
    words: "The record does not say how unsure the model was here.",
};

/// What became of a turn's reply, from the run's `reply.ended` that names the
/// turn, each member as the record spelled it.
#[derive(Debug, Clone, Serialize)]
pub struct ReplyEnd {
    pub sequence: String,
    pub end: Box<RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<Box<RawValue>>,
}

/// One turn, read.
#[derive(Debug, Clone, Serialize)]
pub struct Exchange {
    pub run: String,
    pub turn: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_kind: Option<TurnKind>,
    /// The sequences of the turn's `turn.started` and `turn.closed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<String>,
    /// The envelope's `wall_ms` of the two, as the record spelled them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_wall_ms: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_wall_ms: Option<Box<RawValue>>,
    /// Whether the copy holds every line of the turn, start to close.
    pub whole: bool,
    /// The sha256 of those lines, each with its newline, where it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_sha256: Option<String>,
    /// Present exactly where `turn_sha256` is absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_mark: Option<Why>,
    /// Present where the turn itself shows that it cannot be replayed. Its
    /// absence is no promise: `replay-plan` says that one can work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_replay: Option<Why>,
    /// Why no turn of its run can be gone back to.
    #[serde(skip)]
    no_way_back: Option<Why>,
    /// Up to its close the record does not say what the model was shown.
    #[serde(skip)]
    context_lost: Option<Why>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Box<RawValue>>,
    #[serde(rename = "loop", skip_serializing_if = "Option::is_none")]
    pub loop_name: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation: Option<Box<RawValue>>,
    /// Who sent it, by the name that the client's line gave.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<Box<RawValue>>,
    /// What the person typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Steps::left_out")]
    pub steps: Steps,
    /// The number of steps that `--tool` dropped from `steps` (`calls.rs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Box<RawValue>>,
    /// The loop's limit of decodes in one turn, where it asked past it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capped: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    /// What its outputs ran on, one entry for each different setting.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ran_on: Vec<Ran>,
    #[serde(skip)]
    ran: ran::Reading,
    /// The gaps of the run by the line that `ran` read last.
    #[serde(skip)]
    gaps: usize,
    /// Whether the turn put anything to the model: absent where the copy
    /// holds no sign of it and does not hold the turn whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_asked: Option<bool>,
    /// Whether the agent's state lacked events of this record while the turn
    /// ran, per `lost.rs`. Absent where nothing says so.
    /// Absent, the record does not say, which is not that it failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_end: Option<ReplyEnd>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_short: Option<Short>,
    /// How unsure the model was, or why nothing says so, on the one turn it
    /// was asked of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsure: Option<Unsure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_unsure: Option<Why>,
    #[serde(skip)]
    drawn: Vec<Drawn>,
    /// The place in `steps` from which the next generation's output stands.
    #[serde(skip)]
    measured: usize,
    /// Each decode the loop asked for, in order: the place in `steps` of the
    /// last output it drew, or none where it drew none.
    #[serde(skip)]
    decodes: Vec<Option<usize>>,
    /// The place in `steps` from which the next decode's outputs stand.
    #[serde(skip)]
    decoded: usize,
    /// An ask of the turn does not say what it asked, so no decode from there
    /// on can be counted.
    #[serde(skip)]
    uncounted: bool,
    /// The copy holds the turn from its start to the run's last line, and no
    /// close: nothing of it is lost, and it has not ended.
    #[serde(skip)]
    open: bool,
    #[serde(skip)]
    reply: Option<Box<RawValue>>,
    #[serde(skip)]
    reply_text: Option<Box<RawValue>>,
}

/// One text of the prompt a run was opened with.
#[derive(Debug, Clone, Serialize)]
pub struct Prompt {
    pub sha256: String,
    /// Absent where no input holds a message of this digest: a load names the
    /// prompt it seats, and its text stands in the run that seeded the agent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The lines of a run that a reading for one tool dropped.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct LeftOut {
    pub turns: usize,
    pub between: usize,
}

/// One line of the reading.
#[derive(Debug, Serialize)]
#[serde(tag = "line", rename_all = "snake_case")]
pub enum Line {
    /// A run, before its exchanges.
    Run {
        run: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        session: Option<String>,
        /// The run's first event's.
        #[serde(skip_serializing_if = "Option::is_none")]
        wall_ms: Option<Box<RawValue>>,
        /// Absent where the run says of no prompt.
        #[serde(skip_serializing_if = "Option::is_none")]
        prompt: Option<Vec<Prompt>>,
        /// The runs that hold a part of the prompt and are not among the
        /// inputs, where its words are not all held.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        runs_not_held: Vec<String>,
        /// Absent where the record says of no loss.
        #[serde(skip_serializing_if = "Option::is_none")]
        state_lost: Option<Loss>,
        /// The `load`'s own, where the run began with turns of a crashed run
        /// that no save point held.
        #[serde(skip_serializing_if = "Option::is_none")]
        changes: Option<Box<RawValue>>,
        /// The `load`'s own, where the run plays on from a turn of another.
        #[serde(skip_serializing_if = "Option::is_none")]
        built_from: Option<Box<RawValue>>,
        /// The `load`'s own, the run whose model a side run used while that run
        /// stood aside.
        #[serde(skip_serializing_if = "Option::is_none")]
        beside: Option<Box<RawValue>>,
        /// The `load`'s own, the digest of the save point the run opened on:
        /// the one that a play-on from this run needs to be there still.
        #[serde(skip_serializing_if = "Option::is_none")]
        save_point: Option<Box<RawValue>>,
        /// What `--tool` dropped of the run (`calls.rs`).
        #[serde(skip_serializing_if = "Option::is_none")]
        left_out: Option<LeftOut>,
    },
    Exchange(Box<Exchange>),
    /// What landed in no turn.
    Between {
        run: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        wall_ms: Option<Box<RawValue>>,
        step: Step,
    },
    Break {
        run: String,
        #[serde(rename = "break")]
        said: BreakEntry,
    },
}

#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Envelope {
    sequence: String,
    session: Option<String>,
    run: String,
    turn: Option<String>,
    kind: String,
    wall_ms: Option<Box<RawValue>>,
    payload: Option<Box<RawValue>>,
}
crate::record::object_only!(Envelope);

/// The turn whose bracket is open: its line, and its lines so far.
struct Open {
    at: usize,
    hash: Sha256,
}

#[derive(Default)]
struct Run {
    lines: Vec<Line>,
    turns: Turns,
    /// Each turn's exchange, by its place in `lines`.
    at: HashMap<String, usize>,
    open: Option<Open>,
    /// How many times lines were lost so far, before a line of any kind.
    gaps: usize,
    /// The exchange whose `turn.closed` is the run's last line so far.
    closed: Option<usize>,
    /// The digests a `recall` says the open seated.
    seated: Option<Vec<String>>,
    /// The runs that hold the prompt the run opened under, each once.
    opened_under: Option<Vec<String>>,
    losses: Losses,
    changes: Option<Box<RawValue>>,
    built_from: Option<Box<RawValue>>,
    beside: Option<Box<RawValue>>,
    save_point: Option<Box<RawValue>>,
    context: Context,
    session: Option<String>,
    /// The places of its first and its last line among all that were read.
    span: (usize, usize),
}

/// The conversation, gathered on the drain.
#[derive(Default)]
pub struct Chat {
    order: Vec<String>,
    runs: BTreeMap<String, Run>,
    /// The breaks told before their run's first event, by the run.
    early: BTreeMap<String, Vec<BreakEntry>>,
    /// A run that is a replay, whose turns are another run's.
    pub replay: Option<String>,
    /// The one run and turn asked how unsure the model was in it.
    pub unsure_of: Option<(String, String)>,
    /// How many lines were read, of all runs.
    read: usize,
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// The text a payload holds at a path, however the record spells it.
fn text_at(payload: &RawValue, path: &str) -> Option<String> {
    serde_json::from_str(value_at(payload, path)?.get()).ok()
}

/// What a `state_answer_past_bound` says of the answer that did not fit: the
/// ask, its size and the most that fits, each as the record spelled it. No
/// other fault's `account` is shown.
fn past_bound(payload: &RawValue) -> Option<Box<RawValue>> {
    let case = value_at(payload, "case")?;
    if !is_word(case, "state_answer_past_bound") {
        return None;
    }
    let account = value_at(payload, "account")?;
    let held: BTreeMap<&str, &RawValue> = ["ask", "bytes", "bound"]
        .into_iter()
        .filter_map(|name| Some((name, value_at(account, name)?)))
        .collect();
    if held.is_empty() {
        return None;
    }
    serde_json::value::to_raw_value(&held).ok()
}

/// The runs that a recall of the prompt names, each once. Of an entry its
/// `run` alone is read, so nothing else in it can hide the run.
fn prompt_runs(returned: Option<&RawValue>) -> Vec<String> {
    let named = returned.and_then(|named| serde_json::from_str::<Vec<&RawValue>>(named.get()).ok());
    let mut runs: Vec<String> = Vec::new();
    for run in named.iter().flatten().filter_map(|of| text_at(of, "run")) {
        if !runs.contains(&run) {
            runs.push(run);
        }
    }
    runs
}

/// The words of a text in letters of one case, without the marks at their
/// ends, so a line a loop spelled anew is still the line that was typed.
fn plain(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether a value is this word, however the record spells it.
fn is_word(value: &RawValue, word: &str) -> bool {
    serde_json::from_str::<String>(value.get()).is_ok_and(|held| held == word)
}

/// The limit a decode's value names where the loop asked past it:
/// `{"capped": n}`, and no other member.
fn cap(value: &RawValue) -> Option<u64> {
    let held: BTreeMap<String, u64> = serde_json::from_str(value.get()).ok()?;
    held.get("capped").copied().filter(|_| held.len() == 1)
}

/// Whether the one text's words hold the other's, together and in order.
fn holds(all: &[String], some: &[String]) -> bool {
    !some.is_empty() && all.windows(some.len()).any(|words| words == some)
}

impl Run {
    fn exchange(&mut self, at: usize) -> &mut Exchange {
        match &mut self.lines[at] {
            Line::Exchange(exchange) => exchange,
            _ => unreachable!("a turn's place holds its exchange"),
        }
    }

    fn observe(&mut self, line: Envelope, raw: &str) {
        let payload = line.payload.as_deref();
        let turn = line.turn.as_deref();
        let follows = self
            .turns
            .observe(&line.kind, turn, &line.sequence, payload);
        self.losses
            .observe(&line.kind, turn, &line.sequence, payload);
        let spliced = |key: &str| {
            payload
                .and_then(|p| value_at(p, key))
                .map(RawValue::to_owned)
        };
        if line.kind == "load" {
            let held = |key| spliced(key).filter(|value| value.get() != "null");
            self.changes = self.changes.take().or_else(|| held("changes"));
            let from = "lineage.built_from";
            self.built_from = self.built_from.take().or_else(|| held(from));
            self.beside = self.beside.take().or_else(|| held("beside"));
            let under = "lineage.save_point";
            self.save_point = self.save_point.take().or_else(|| held(under));
            for line in &mut self.lines {
                if let Line::Exchange(held) = line {
                    held.measured = held.steps.len();
                    held.decoded = held.steps.len();
                    held.ran.broken();
                }
            }
        }
        if line.kind == "recall"
            && self.opened_under.is_none()
            && payload.and_then(|p| text_at(p, "ask.verb")).as_deref() == Some("identity")
        {
            self.opened_under = Some(prompt_runs(spliced("returned").as_deref()));
        }
        self.closed = None;
        self.gaps += usize::from(!follows);
        if !follows || line.kind == "turn.started" {
            self.open = None;
        }
        let at = match turn {
            Some(turn) => Some(match self.at.get(turn) {
                Some(at) => *at,
                None => {
                    self.at.insert(turn.to_owned(), self.lines.len());
                    self.lines.push(Line::Exchange(Box::new(Exchange {
                        run: line.run.clone(),
                        turn: turn.to_owned(),
                        turn_kind: None,
                        started: None,
                        closed: None,
                        started_wall_ms: None,
                        closed_wall_ms: None,
                        whole: false,
                        turn_sha256: None,
                        no_mark: None,
                        no_replay: None,
                        no_way_back: None,
                        context_lost: None,
                        source: None,
                        loop_name: None,
                        conversation: None,
                        person: None,
                        request: None,
                        steps: Steps::default(),
                        left_out: None,
                        close: None,
                        reason: None,
                        capped: None,
                        answer: None,
                        ran_on: Vec::new(),
                        ran: ran::Reading::default(),
                        gaps: 0,
                        model_asked: None,
                        reply_end: None,
                        state_short: None,
                        unsure: None,
                        no_unsure: None,
                        drawn: Vec::new(),
                        measured: 0,
                        decodes: Vec::new(),
                        decoded: 0,
                        uncounted: false,
                        open: false,
                        reply: None,
                        reply_text: None,
                    })));
                    self.lines.len() - 1
                }
            }),
            None => self.open.as_ref().map(|open| open.at),
        };
        let named = self.context.named().and_then(|turn| self.at.get(turn));
        let loss = is_loss(&line.kind, payload);
        let lost = named.copied().filter(|_| loss);
        self.context
            .observe(&line.kind, turn, &line.sequence, payload);
        // What a replay up to a turn is fed ends at its close, but for the loss
        // that follows it (`replay::fed`).
        let unknown = self.context.refused().map(|(reason, _)| match reason {
            crate::replay::FURTHER_MODEL => FURTHER_MODEL,
            _ => CONTEXT_NOT_KNOWN,
        });
        if let Some(at) = lost {
            self.exchange(at).context_lost = unknown;
        } else if let Some(held) = at.map(|at| self.exchange(at))
            && held.closed.is_none()
        {
            held.context_lost = unknown;
        }
        if line.kind == "turn.started"
            && let Some(at) = at
        {
            self.open = Some(Open {
                at,
                hash: Sha256::new(),
            });
        }
        if let Some(open) = &mut self.open {
            open.hash.update(raw.trim_end_matches(['\r', '\n']));
            open.hash.update(b"\n");
        }
        match (line.kind.as_str(), at) {
            ("turn.started", Some(at)) => {
                let held = self.exchange(at);
                held.started = Some(line.sequence);
                held.started_wall_ms = line.wall_ms;
                held.source = spliced("source");
                held.loop_name = spliced("loop");
                held.conversation = spliced("conversation");
                held.person = spliced("person");
                held.request = spliced("request");
                return;
            }
            ("turn.closed", _) => {
                let open = self.open.take();
                let Some(at) = at else { return };
                self.closed = Some(at);
                let held = self.exchange(at);
                held.closed = Some(line.sequence);
                held.closed_wall_ms = line.wall_ms;
                held.close = spliced("close");
                held.reason = spliced("reason");
                held.reply = spliced("reply");
                held.reply_text = spliced("reply_text");
                held.turn_sha256 = open
                    .filter(|open| open.at == at)
                    .map(|open| format!("{:x}", open.hash.finalize()));
                return;
            }
            // It stands after the close and names its turn in its payload. A
            // reply has at most one, so a second says nothing.
            ("reply.ended", _) => {
                let turn = spliced("turn");
                let turn = turn.and_then(|turn| serde_json::from_str::<String>(turn.get()).ok());
                let at = turn.and_then(|turn| self.at.get(&turn).copied());
                if let Some((at, end)) = at.zip(spliced("end")) {
                    self.exchange(at).reply_end.get_or_insert(ReplyEnd {
                        sequence: line.sequence,
                        end,
                        report: spliced("report"),
                    });
                }
                return;
            }
            ("recall", None) if self.seated.is_none() => {
                self.seated = spliced("seated").and_then(|v| serde_json::from_str(v.get()).ok());
            }
            _ => {}
        }
        let members = match line.kind.as_str() {
            // A decode's ask says again what its output and its message say,
            // but for one past the loop's limit: nothing ran for it, and the
            // turn keeps the limit it names. One past the close is not in the
            // turn's digest, so nothing of the turn rests on it.
            "loop.ask" => {
                let came = changes::came(payload, &line.run);
                let ask = spliced("ask").and_then(|ask| serde_json::from_str(ask.get()).ok());
                let ask: Option<String> = ask;
                let held = at.map(|at| self.exchange(at));
                let held = held.filter(|held| held.closed.is_none());
                if ask.as_deref() == Some("decode") {
                    if let Some(held) = held {
                        match spliced("value").and_then(|value| cap(&value)) {
                            Some(cap) => held.capped = held.capped.or(Some(cap)),
                            None => held.decode(),
                        }
                    }
                    return;
                }
                if let Some(held) = held {
                    held.uncounted |= ask.is_none();
                    if let Some(came) = came {
                        held.changed(came);
                    }
                }
                ASK
            }
            kind => {
                let gaps = self.gaps;
                // One past the close is not in the turn's digest.
                if let Some(held) = at.map(|at| self.exchange(at))
                    && held.closed.is_none()
                {
                    if held.gaps != gaps {
                        held.gaps = gaps;
                        held.ran.broken();
                    }
                    held.ran.read(kind, &line.sequence, line.payload.as_deref());
                }
                match SHOWN.iter().find(|(shown, _)| *shown == kind) {
                    Some((_, members)) => members,
                    None => return,
                }
            }
        };
        let past_bound = payload
            .filter(|_| line.kind == "fault")
            .and_then(past_bound);
        let mut step = Step {
            kind: line.kind,
            sequence: line.sequence,
            wall_ms: None,
            members: members
                .iter()
                .filter_map(|name| Some((*name, spliced(name)?)))
                .chain(past_bound.map(|account| ("account", account)))
                .collect(),
            added: Vec::new(),
            around: Vec::new(),
            part: Vec::new(),
            late: false,
            rows_shown: None,
            came: None,
        };
        let Some(at) = at else {
            self.lines.push(Line::Between {
                run: line.run,
                wall_ms: line.wall_ms,
                step,
            });
            return;
        };
        step.wall_ms = line.wall_ms;
        let held = self.exchange(at);
        step.late = held.closed.is_some();
        // An output that was not measured by then is closed by nothing after.
        if step.kind == "model.request" {
            held.measured = held.steps.len();
        }
        if step.kind == "message.user" {
            let typed = held.request.as_ref();
            let typed = typed.and_then(|v| serde_json::from_str::<String>(v.get()).ok());
            let blocks = step.member("content").map(placed);
            if let Some((typed, blocks)) = typed.zip(blocks) {
                let words = plain(&typed);
                for (place, block) in blocks.iter().enumerate() {
                    // A block of another sort than text is no typed line.
                    let text = block.as_deref().unwrap_or("?").trim();
                    let own = plain(text);
                    let same = text == typed.trim() || (own == words && !own.is_empty());
                    if text.is_empty() || (same && block.is_some()) {
                        continue;
                    }
                    let places = if block.is_some() && holds(&own, &words) {
                        &mut step.around
                    } else if block.is_some() && holds(&words, &own) {
                        &mut step.part
                    } else {
                        &mut step.added
                    };
                    places.push(place);
                }
            }
        }
        held.steps.push(step);
    }
}

impl Exchange {
    /// A generation's measurement, for the output before it. One past the
    /// close is not in the turn's digest and is not read.
    fn measure(&mut self, payload: Option<&RawValue>) {
        if self.closed.is_some() {
            return;
        }
        let output = self.steps[self.measured..]
            .iter()
            .rfind(|step| step.kind == "model.output");
        let text = output
            .and_then(|step| step.member("emission"))
            .and_then(|text| serde_json::from_str::<String>(text.get()).ok());
        let output = output.map(|step| step.sequence.clone());
        self.measured = self.steps.len();
        self.drawn.push(Drawn::of(payload, output, text.as_deref()));
    }

    /// An ask says what came of a change of this turn.
    fn changed(&mut self, came: Came) {
        let own = |step: &&mut Step| {
            changes::KINDS.contains(&step.kind.as_str()) && step.sequence == came.sequence
        };
        if let Some(step) = self.steps.iter_mut().rfind(own) {
            step.came = Some(came);
        }
    }

    /// A decode the loop asked for has answered. **Its ask stands after all it
    /// drew**, one output for each round of its tools, and what it gave the
    /// loop is the last. **One that a request follows is not the last**: the
    /// output of that request is not held.
    fn decode(&mut self) {
        if self.uncounted {
            return;
        }
        let output = self.steps[self.decoded..]
            .iter()
            .rposition(|step| ["model.output", "model.request"].contains(&step.kind.as_str()))
            .map(|at| self.decoded + at)
            .filter(|at| self.steps[*at].kind == "model.output");
        self.decodes.push(output);
        self.decoded = self.steps.len();
    }

    /// The turn less what named it after its close, which is what its digest
    /// is of.
    pub fn at_its_close(&self) -> Self {
        let mut held = self.clone();
        held.steps.retain(|step| !step.late);
        held.reply_end = None;
        // What the record proves of a search is judged again on what is left,
        // since a request after the close may have shown its rows.
        held.judge();
        held
    }

    /// What the turn's own lines prove of what the model was shown.
    ///
    /// **A request is recorded when its decode has answered**, so a decode
    /// that failed leaves none. That the model was not asked is said only of a
    /// whole turn that closed clean and holds no fault and no refusal.
    fn judge(&mut self) {
        let is = |step: &Step, kinds: &[&str]| kinds.contains(&step.kind.as_str());
        let failed = |step: &Step| is(step, &["fault", "refusal"]);
        let clean = self.close.as_ref().is_some_and(|v| is_word(v, "clean"));
        let sound = self.whole && clean && !self.steps.iter().any(failed);
        let asked = |step: &Step| is(step, &["model.request", "model.output"]);
        self.model_asked = match self.steps.iter().any(asked) {
            true => Some(true),
            false => sound.then_some(false),
        };
        self.unfit();
        self.ran_on = self.ran.told();
        for at in 0..self.steps.len() {
            let step = &self.steps[at];
            if step.member("ask").is_none_or(|ask| !is_word(ask, "query")) {
                continue;
            }
            let member = |name| step.member("value").and_then(|value| value_at(value, name));
            let rows =
                member("rows").map(|rows| serde_json::from_str::<Vec<&RawValue>>(rows.get()));
            let Some(Ok(rows)) = rows else { continue };
            if rows.is_empty() {
                continue;
            }
            let columns = member("columns").and_then(|v| serde_json::from_str(v.get()).ok());
            let columns: Vec<String> = columns.unwrap_or_default();
            let later = &self.steps[at + 1..];
            let requests: Vec<(String, Option<String>)> = later
                .iter()
                .filter(|step| step.kind == "model.request")
                .map(|step| {
                    let rendered = step.member("rendered");
                    let text = rendered.and_then(|v| serde_json::from_str(v.get()).ok());
                    (step.sequence.clone(), text)
                })
                .collect();
            let outputs = later.iter().filter(|step| step.kind == "model.output");
            let after = After {
                settled: sound && outputs.count() <= requests.len(),
                requests,
            };
            let judged = shown::rows(&rows, &columns, &after);
            self.steps[at].rows_shown = Some(judged);
        }
    }

    /// Why the turn takes no mark, and why it cannot be replayed. **Said of
    /// the turn as it now stands**, so it is called by `judge`, which every
    /// exchange written goes through once its digest and `model_asked` are
    /// final.
    fn unfit(&mut self) {
        self.no_mark = match (&self.turn_sha256, self.open) {
            (Some(_), _) => None,
            (None, true) => Some(NOT_ENDED),
            (None, false) => Some(NOT_WHOLE),
        };
        let unasked = (self.model_asked == Some(false)).then_some(NOT_ASKED);
        let ground = self.no_mark.or(self.no_way_back);
        self.no_replay = ground.or(self.context_lost).or(unasked);
    }

    /// What the close says the reply was, with its text where the turn holds
    /// it. **A decode is counted among those the loop asked for** and not among
    /// the turn's outputs, so its text is given only where the turn is whole
    /// and holds its ask.
    fn answered(&self) -> Option<Answer> {
        let reply = self.reply.as_deref()?;
        let mut answer = Answer {
            by: "none",
            decode: None,
            output: None,
            text_sha256: None,
            text: None,
            text_unmatched: false,
        };
        if reply.get() == "null" {
            return Some(answer);
        }
        if let Some(n) = value_at(reply, "decode").and_then(|v| v.get().parse::<usize>().ok()) {
            answer.by = "model";
            answer.decode = Some(n);
            let output = n.checked_sub(1).and_then(|n| *self.decodes.get(n)?);
            let output = output.filter(|_| self.whole);
            answer.output = output.map(|at| self.steps[at].sequence.clone());
            answer.text = output.and_then(|at| {
                let after = self.steps[at + 1..]
                    .iter()
                    .take_while(|step| {
                        !["model.output", "model.request"].contains(&step.kind.as_str())
                            && !step.late
                    })
                    .find(|step| step.kind == "message.assistant")
                    .and_then(Step::text)
                    .filter(|text| !text.is_empty());
                after
                    .or_else(|| serde_json::from_str(self.steps[at].member("emission")?.get()).ok())
            });
            return Some(answer);
        }
        let sha: String = serde_json::from_str(value_at(reply, "text_sha256")?.get()).ok()?;
        answer.by = "loop";
        // **The words are the digest's or they are not given**, whether the
        // close holds them or a message of the turn does.
        let own = |text: &String| digest(text) == sha;
        let closed = self.reply_text.as_deref();
        let held = closed.and_then(|text| serde_json::from_str(text.get()).ok());
        let held = held.filter(own);
        answer.text_unmatched = closed.is_some() && held.is_none();
        answer.text = held.or_else(|| {
            self.steps
                .iter()
                .filter(|step| step.kind.starts_with("message.") && !step.late)
                .filter_map(Step::text)
                .find(own)
        });
        answer.text_sha256 = Some(sha);
        Some(answer)
    }
}

impl Line {
    pub(crate) fn run(&self) -> &str {
        match self {
            Line::Run { run, .. } | Line::Between { run, .. } | Line::Break { run, .. } => run,
            Line::Exchange(held) => &held.run,
        }
    }

    /// The line as a list wants it: an exchange without its steps and without
    /// its answer's text. Every other line stands.
    pub fn brief(&mut self) {
        if let Line::Exchange(held) = self {
            held.steps.left_out = true;
            held.ran_on = Vec::new();
            if let Some(answer) = &mut held.answer {
                answer.text = None;
            }
        }
    }
}

/// The lines of one run, or with a turn its `run` line and that one exchange,
/// or why the records hold no such thing. **It takes lines already finished**,
/// so what only the other runs hold, as a prompt's words, is still said.
pub fn only(mut lines: Vec<Line>, run: &str, turn: Option<&str>) -> Result<Vec<Line>, Refusal> {
    lines.retain(|line| line.run() == run);
    if lines.is_empty() {
        return Err(Refusal::of(
            "run_not_held",
            format!("the records hold no run {run}"),
        ));
    }
    if let Some(turn) = turn {
        let asked = |line: &Line| matches!(line, Line::Exchange(held) if held.turn == turn);
        if !lines.iter().any(asked) {
            return Err(Refusal::of(
                "turn_not_held",
                format!("run {run} holds no turn {turn}"),
            ));
        }
        lines.retain(|line| matches!(line, Line::Run { .. }) || asked(line));
    }
    Ok(lines)
}

impl Chat {
    /// The runs, in the order each first landed.
    pub fn runs(&self) -> &[String] {
        &self.order
    }

    fn span<'a>(&'a self, name: &'a str) -> Span<'a> {
        let run = &self.runs[name];
        Span {
            run: name,
            session: run.session.as_deref(),
            first: run.span.0,
            last: run.span.1,
            says: run.built_from.is_some(),
        }
    }

    /// The lines, run after run: each closed with what only its end tells.
    pub fn finish(mut self) -> Vec<Line> {
        // Every prompt text the inputs hold, by its digest, so a run that
        // names one by digest alone is read with its words.
        let mut texts: HashMap<String, String> = HashMap::new();
        for line in self.runs.values().flat_map(|run| &run.lines) {
            let steps = match line {
                Line::Exchange(exchange) => exchange.steps.as_slice(),
                Line::Between { step, .. } => std::slice::from_ref(step),
                _ => continue,
            };
            for step in steps.iter().filter(|step| step.kind == "message.system") {
                if let Some(text) = step.text() {
                    texts.insert(digest(&text), text);
                }
            }
        }
        let spans: Vec<Span> = self.order.iter().map(|name| self.span(name)).collect();
        let overlap = overlapping(&spans).into_iter();
        let overlap: HashSet<String> = overlap.map(|(run, _)| run.to_owned()).collect();
        let mut lines = Vec::new();
        for name in &self.order {
            let mut run = self.runs.remove(name).expect("an ordered run is held");
            let own: Vec<String> = run
                .lines
                .iter()
                .filter_map(|line| match line {
                    Line::Between { step, .. } if step.kind == "message.system" => {
                        step.text().map(|text| digest(&text))
                    }
                    _ => None,
                })
                .collect();
            // A run that names its prompt by digest and finds every text needs
            // no other, though another holds them too.
            let words_held =
                |seated: &Vec<String>| seated.iter().all(|sha| texts.contains_key(sha));
            let mut lacks = run.opened_under.take().unwrap_or_default();
            if run.seated.as_ref().is_some_and(words_held) {
                lacks.clear();
            }
            lacks.retain(|run| !self.order.contains(run));
            let seated = run.seated.take().or((!own.is_empty()).then_some(own));
            let open = run.open.as_ref().map(|open| open.at);
            for (at, line) in run.lines.iter_mut().enumerate() {
                match line {
                    Line::Run {
                        prompt,
                        runs_not_held,
                        state_lost,
                        changes,
                        built_from,
                        beside,
                        save_point,
                        ..
                    } => {
                        *beside = run.beside.take();
                        *save_point = run.save_point.take();
                        *runs_not_held = std::mem::take(&mut lacks);
                        *changes = run.changes.take();
                        *built_from = run.built_from.clone();
                        *state_lost = run.losses.loss();
                        *prompt = seated.as_ref().map(|seated| {
                            let of = |sha: &String| Prompt {
                                sha256: sha.clone(),
                                text: texts.get(sha).cloned(),
                            };
                            seated.iter().map(of).collect()
                        });
                    }
                    Line::Exchange(held) => {
                        held.turn_kind = run.turns.apart(Some(&held.turn));
                        held.state_short = run.losses.short(&held.turn);
                        held.whole = held.turn_sha256.is_some() && run.turns.whole(&held.turn);
                        if !held.whole {
                            held.turn_sha256 = None;
                        }
                        held.open = open == Some(at);
                        held.no_way_back = match &run.built_from {
                            Some(_) => Some(PLAYS_ON),
                            None => overlap.contains(name).then_some(RUNS_OVERLAP),
                        };
                        held.answer = held.answered();
                        held.judge();
                        let asked = self.unsure_of.as_ref();
                        if asked.is_some_and(|(run, turn)| *run == held.run && *turn == held.turn) {
                            held.unsure = Unsure::of(std::mem::take(&mut held.drawn));
                            held.no_unsure = match (&held.unsure, held.model_asked) {
                                (Some(_), _) => None,
                                (None, Some(false)) => Some(NOT_ASKED),
                                (None, _) => Some(NOT_MEASURED),
                            };
                        }
                    }
                    _ => {}
                }
            }
            lines.append(&mut run.lines);
        }
        lines
    }
}

impl Reader for Chat {
    fn event(&mut self, _event: &Event) -> Drain {
        Drain::Continue
    }

    fn line(&mut self, raw: &str) -> Drain {
        let Ok(line) = serde_json::from_str::<Envelope>(raw) else {
            return Drain::NotRead;
        };
        if line.kind == "replay.opened" {
            self.replay.get_or_insert_with(|| line.run.clone());
        }
        self.read += 1;
        let read = self.read;
        let run = self.runs.entry(line.run.clone()).or_insert_with(|| {
            self.order.push(line.run.clone());
            let opened = Line::Run {
                run: line.run.clone(),
                session: line.session.clone(),
                wall_ms: line.wall_ms.clone(),
                prompt: None,
                runs_not_held: Vec::new(),
                state_lost: None,
                changes: None,
                built_from: None,
                beside: None,
                save_point: None,
                left_out: None,
            };
            let mut lines = vec![opened];
            for said in self.early.remove(&line.run).into_iter().flatten() {
                lines.push(Line::Break {
                    run: line.run.clone(),
                    said,
                });
            }
            Run {
                lines,
                session: line.session.clone(),
                span: (read, read),
                ..Run::default()
            }
        });
        run.span.1 = read;
        let measured = self.unsure_of.as_ref().is_some_and(|(run, turn)| {
            line.kind == "model.measurement" && *run == line.run && line.turn.as_ref() == Some(turn)
        });
        let payload = measured.then(|| line.payload.clone());
        run.observe(line, raw);
        if let (Some(payload), Some((_, turn))) = (payload, &self.unsure_of) {
            let at = run.at[turn];
            run.exchange(at).measure(payload.as_deref());
        }
        Drain::Continue
    }

    fn asks_session(&self) -> bool {
        false
    }

    /// A break ends the reach of an open turn's digest: its lines may not be
    /// the ones that were sent. **A line that does not follow the one before
    /// it says that one may be altered**, so where the last event was a
    /// turn's close the turn loses the digest it was given there.
    fn said(&mut self, name: Option<&str>, said: &Break) -> Drain {
        let Some(name) = name else {
            return Drain::Continue;
        };
        let Some(run) = self.runs.get_mut(name) else {
            let early = self.early.entry(name.to_owned()).or_default();
            early.push(BreakEntry::of(said));
            return Drain::Continue;
        };
        run.open = None;
        if matches!(said.kind, Kind::Chain)
            && let Some(at) = run.closed
        {
            run.exchange(at).turn_sha256 = None;
        }
        run.lines.push(Line::Break {
            run: name.to_owned(),
            said: BreakEntry::of(said),
        });
        Drain::Continue
    }
}
