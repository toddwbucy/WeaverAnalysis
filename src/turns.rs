//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! Which of a serving run's turns the harness ran for itself, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-24.
//!
//! **At a graceful unload the harness runs one turn of its own**, the
//! wind-down, which asks the model where the work stands. It stands on the
//! record as any turn does, and nobody sent it. A reader that counts turns
//! counts it apart.
//!
//! **It is told by the turn's shape and never by its words.** The harness
//! authors one `loop.ask` for each ask a loop makes, and a turn's messages
//! are authored by a decode, which a loop reaches only by asking. So a loop's
//! turn that holds a message holds a `loop.ask`, and the wind-down, which
//! never reaches the loop, holds its message and none. A null
//! `turn.closed.reply` alone does not tell it: a loop that ended its pass
//! with no reply writes the same.
//!
//! **An absence is evidence only where the copy is whole.** The rule reads
//! what a turn does not hold, so the turn's lines must run from its
//! `turn.started` to its `turn.closed` with no sequence missing. The recorder
//! numbers a run's lines one after another, so a line a `gap` took, or one
//! that did not parse, shows as a hole. A turn the record does not settle is
//! [`TurnKind::Unsettled`], and never guessed.
//!
//! **A line the bracket holds is the turn's, whether it names the turn or
//! not.** The harness writes each of a turn's lines with its `turn`, and the
//! rule does not rest on that: a `loop.ask`, a `message.user` or a
//! `model.output` with no `turn` that lands while a bracket is open counts
//! for the open turn. It holds for all three because the rule reads the
//! absence of each: no `loop.ask` is the wind-down's mark, no `message.user`
//! is a loop's, and no `model.output` leaves a null reply unsettled. A line
//! passed over for want of the member would decide a turn against what the
//! record holds. Outside any bracket such a line names no turn, and the
//! run's `loop.ask` is noted wherever one lands.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::record::value_at;

/// Whose turn it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnKind {
    /// A turn the run's loop was asked for.
    Loop,
    /// The unload's own turn.
    WindDown,
    /// A turn the record does not settle: the run's last, where nothing
    /// says which of the two it is, and an earlier one in the wind-down's
    /// shape, which no harness writes.
    Unsettled,
}

/// How many of a run's turns are each kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub looped: usize,
    pub wind_down: usize,
    pub unsettled: usize,
}

/// What a turn's close says of whose turn it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Close {
    /// `clean` with a null `reply`: the wind-down's, or a loop that ended
    /// with no reply.
    NoReply,
    /// `stopped` for a reason a cut or failed wind-down can close with.
    Stopped,
    /// A close no wind-down writes: a reply named, or a reason that is the
    /// loop's, a hold's or the stop directive's.
    Loops,
    /// A close that does not say, one written before the `reply` member
    /// among them.
    Silent,
}

impl Close {
    /// **`close` and `reason` are read as the strings they hold, and not as
    /// their spelling**, as of 2026-12-24: JSON lets a writer escape any
    /// character, so `"\u0075nload"` is `unload`, and a match on the raw
    /// text would give that turn to the loop. No writer known escapes one;
    /// the reading is of the string all the same. **A member that is no
    /// string keeps the reading it had**: such a `close` says nothing, and
    /// such a `reason`, standing beside `stopped`, is none of the
    /// wind-down's three. A `reply` is asked only whether it is `null`,
    /// which has one spelling.
    fn read(payload: Option<&RawValue>) -> Self {
        let raw = |member: &str| payload.and_then(|p| value_at(p, member));
        let said = |value: &RawValue| serde_json::from_str::<String>(value.get()).ok();
        let close = raw("close").and_then(said);
        match (close.as_deref(), raw("reply"), raw("reason")) {
            (Some("clean"), Some(reply), _) if reply.get() == "null" => Self::NoReply,
            (Some("clean"), Some(_), _) => Self::Loops,
            (Some("stopped"), _, Some(reason)) => match said(reason).as_deref() {
                Some("unload" | "refused" | "fault") => Self::Stopped,
                _ => Self::Loops,
            },
            _ => Self::Silent,
        }
    }
}

#[derive(Debug, Default)]
struct Turn {
    /// Its `turn.started` stands, and every line of the run from there on
    /// follows the one before it.
    whole: bool,
    /// It holds a `loop.ask`, or its start names a source, a loop or the
    /// request that opened it, or its close names that request.
    asked: bool,
    /// It holds a `message.user`.
    message: bool,
    /// It holds a `model.output`.
    generated: bool,
    close: Option<Close>,
}

impl Turn {
    /// The shape only the wind-down writes. A stopped close needs `asks`,
    /// that the run holds a `loop.ask` somewhere: a record from before the
    /// kind has none in any turn. A null `reply` needs no such witness, since
    /// the harness has written both members since the same act.
    fn winds_down(&self, asks: bool) -> bool {
        self.whole
            && self.message
            && !self.asked
            && match self.close {
                Some(Close::NoReply) => self.generated,
                Some(Close::Stopped) => asks,
                _ => false,
            }
    }

    /// Whether anything it holds says it is a loop's. The wind-down authors
    /// its message directly after its start, so a whole closed turn with no
    /// message is a loop's too.
    fn is_a_loops(&self) -> bool {
        self.asked
            || self.close == Some(Close::Loops)
            || (self.whole && self.close.is_some() && !self.message)
    }
}

/// One run's turns, gathered on the drain, a few flags each.
#[derive(Debug, Default)]
pub struct Turns {
    turns: Vec<Turn>,
    at: BTreeMap<String, usize>,
    /// The sequence of the run's last line, where it is a number.
    last: Option<u64>,
    /// The turn whose bracket is open.
    open: Option<usize>,
    /// The run holds a `loop.ask`.
    asks: bool,
    /// The run is a replay, which runs no turn of its own.
    replay: bool,
}

impl Turns {
    /// One line of the run, in landing order. **The answer is whether it
    /// follows the line before it**, for a reader that holds a state of its
    /// own from one line to a later one: past a missing line such a state may
    /// be of something that was lost.
    pub fn observe(
        &mut self,
        kind: &str,
        turn: Option<&str>,
        sequence: &str,
        payload: Option<&RawValue>,
    ) -> bool {
        self.replay |= kind == "replay.opened";
        let sequence: Option<u64> = sequence.parse().ok();
        let follows = match (self.last, sequence) {
            (Some(last), Some(sequence)) => last.checked_add(1) == Some(sequence),
            _ => false,
        };
        self.last = sequence;
        if !follows && let Some(open) = self.open {
            self.turns[open].whole = false;
        }
        // The run holds a `loop.ask` wherever it stands, in a turn or not:
        // the witness a stopped close asks for is that the record writes the
        // kind at all.
        self.asks |= kind == "loop.ask";
        let (at, new) = match (turn, self.open) {
            (Some(turn), _) => match self.at.get(turn) {
                Some(at) => (*at, false),
                None => {
                    self.at.insert(turn.to_string(), self.turns.len());
                    self.turns.push(Turn::default());
                    (self.turns.len() - 1, true)
                }
            },
            // **A line that names no turn and lands in an open bracket is the
            // open turn's**, for the three kinds whose absence the rule
            // reads, **while the bracket is whole**: past a missing line the
            // turn's own close may be what was lost, and a later line would
            // be given to a turn it is no part of.
            (None, Some(open))
                if matches!(kind, "loop.ask" | "message.user" | "model.output")
                    && self.turns[open].whole =>
            {
                (open, false)
            }
            // **A start or a close that names no turn opens no bracket and
            // ends the open one's reach**: which turn it marks is not said,
            // so no later line is given to the bracket that stood. The turn
            // it ended keeps no close of its own.
            (None, _) => {
                if matches!(kind, "turn.started" | "turn.closed") {
                    self.open = None;
                }
                return follows;
            }
        };
        let held = &mut self.turns[at];
        // **What a turn's start or close names of the request proves that one
        // opened it**, and its absence proves nothing: an older record names
        // none of them.
        let names = |members: &[&str]| {
            let said = |member: &&str| payload.and_then(|p| value_at(p, member));
            let mut said = members.iter().filter_map(said);
            said.any(|value| value.get() != "null")
        };
        match kind {
            "turn.started" => {
                held.whole = new && sequence.is_some();
                held.asked |= names(&["source", "loop", "exchange"]);
                self.open = Some(at);
            }
            "turn.closed" => {
                held.asked |= names(&["exchange"]);
                held.close = Some(Close::read(payload));
                self.open = None;
            }
            "loop.ask" => held.asked = true,
            "message.user" => held.message = true,
            "model.output" => held.generated = true,
            _ => {}
        }
        follows
    }

    fn judged(&self, at: usize) -> TurnKind {
        let turn = &self.turns[at];
        // **The wind-down is the run's last turn**: the harness lowers the
        // gate after it, and a leave tried again runs no second one. So a
        // turn another follows is a loop's, and one that has the wind-down's
        // shape and is followed all the same is not settled.
        let last = at + 1 == self.turns.len();
        match (turn.winds_down(self.asks), last) {
            (true, true) => TurnKind::WindDown,
            (true, false) => TurnKind::Unsettled,
            (false, true) if !turn.is_a_loops() => TurnKind::Unsettled,
            _ => TurnKind::Loop,
        }
    }

    /// The kind of a turn, where the run is a serving run and holds it.
    pub fn kind(&self, turn: &str) -> Option<TurnKind> {
        (!self.replay)
            .then(|| self.at.get(turn).map(|at| self.judged(*at)))
            .flatten()
    }

    /// The kind where it is not a loop's, which is what a reading's own
    /// lines carry.
    pub fn apart(&self, turn: Option<&str>) -> Option<TurnKind> {
        self.kind(turn?).filter(|kind| *kind != TurnKind::Loop)
    }

    /// Whether the copy holds a turn whole: its `turn.started` is the first
    /// line that names it, its `turn.closed` landed, and no line of the run
    /// failed to follow the one before it while the turn's bracket was the
    /// open one. It is the ground on which the rule above reads an absence,
    /// given to a reader that reads one of its own. **A line lost is laid to
    /// the open bracket alone**, the turn last started, until a close lands:
    /// of two turns open at once only the later is checked. The harness runs
    /// one turn at a time, so no writer known leaves two open.
    pub fn whole(&self, turn: &str) -> bool {
        self.at.get(turn).is_some_and(|at| {
            let turn = &self.turns[*at];
            turn.whole && turn.close.is_some()
        })
    }

    /// The distinct turns the run's lines name.
    pub fn count(&self) -> usize {
        self.turns.len()
    }

    /// The turns of each kind, which sum to [`Turns::count`], or `None` for
    /// a replay, whose turns are another run's.
    pub fn counts(&self) -> Option<Counts> {
        if self.replay {
            return None;
        }
        let mut counts = Counts::default();
        for at in 0..self.turns.len() {
            match self.judged(at) {
                TurnKind::Loop => counts.looped += 1,
                TurnKind::WindDown => counts.wind_down += 1,
                TurnKind::Unsettled => counts.unsettled += 1,
            }
        }
        Some(counts)
    }
}
