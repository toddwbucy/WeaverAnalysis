//! conforms: analysis-a-lost-state-is-said
//!
//! Where an agent's state stopped receiving its run's events, and which turns
//! that reached, per `weaver-analysis-Spec` section 16. **Every reader that
//! says it asks here**, so none can part from another on which turn was short.
//!
//! The harness says it once in a run, by a `fault` of the case `state_lost`.
//! **That line stands where the loss was found and not where it began**, so a
//! turn before it may have been short already: its `first_missing` is the
//! first event that did not cross, and is `null` where nobody can tell.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::value::RawValue;

use crate::record::{Event, value_at};

/// The loss a run's record holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Loss {
    /// The sequence of the fault that says it.
    pub sequence: String,
    /// What was lost, `tee` or `seam`, as the record says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lost: Option<String>,
    /// The sequence of the first event that did not cross. Absent where the
    /// record does not know it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_missing: Option<String>,
    /// The first turn that surely went on with a state that was short.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_turn: Option<String>,
}

/// Whether a turn went on with a state that lacked events of its record. No
/// answer means that nothing says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Short {
    Yes,
    /// The run lost state and the record does not say from where on.
    Unknown,
}

#[derive(Debug)]
struct Turn {
    name: String,
    /// Its last line up to its close, where that is a number.
    last: Option<u64>,
    closed: bool,
}

/// One run's loss and its turns, gathered in landing order.
#[derive(Debug, Default)]
pub struct Losses {
    loss: Option<Loss>,
    turns: Vec<Turn>,
    at: HashMap<String, usize>,
}

fn text(payload: &RawValue, path: &str) -> Option<String> {
    serde_json::from_str(value_at(payload, path)?.get()).ok()
}

fn number(sequence: &str) -> Option<u64> {
    sequence.parse().ok()
}

/// Whether an event is the fault that says state was lost.
pub fn is_loss(kind: &str, payload: Option<&RawValue>) -> bool {
    kind == "fault"
        && payload
            .and_then(|p| text(p, "case"))
            .is_some_and(|case| case == "state_lost")
}

impl Losses {
    /// The run's events, where they are held already.
    pub fn of<'a>(events: impl Iterator<Item = &'a Event>) -> Self {
        let mut held = Self::default();
        for event in events {
            let envelope = &event.envelope;
            held.observe(
                &envelope.kind,
                envelope.turn.as_deref(),
                &envelope.sequence,
                event.payload.as_deref(),
            );
        }
        held
    }

    pub fn observe(
        &mut self,
        kind: &str,
        turn: Option<&str>,
        sequence: &str,
        payload: Option<&RawValue>,
    ) {
        if self.loss.is_none() && is_loss(kind, payload) {
            let account = |path| payload.and_then(|p| text(p, path));
            self.loss = Some(Loss {
                sequence: sequence.to_owned(),
                lost: account("account.lost"),
                first_missing: account("account.first_missing")
                    .filter(|first| number(first).is_some()),
                from_turn: None,
            });
        }
        let Some(turn) = turn else { return };
        let at = *self.at.entry(turn.to_owned()).or_insert_with(|| {
            self.turns.push(Turn {
                name: turn.to_owned(),
                last: None,
                closed: false,
            });
            self.turns.len() - 1
        });
        let held = &mut self.turns[at];
        if !held.closed {
            held.last = number(sequence);
            held.closed = kind == "turn.closed";
        }
    }

    /// **A turn was short where a line of it stands past the first event that
    /// did not cross**, up to its close. Where that event is not known, a turn
    /// that went on past the fault was short, and of one before it nobody can
    /// tell.
    fn judged(&self, turn: &Turn) -> Option<Short> {
        let loss = self.loss.as_ref()?;
        let past = |from: Option<u64>| Some(turn.last? > from?);
        match loss.first_missing.as_deref() {
            Some(first) => match past(number(first)) {
                Some(past) => past.then_some(Short::Yes),
                None => Some(Short::Unknown),
            },
            None if past(number(&loss.sequence)) == Some(true) => Some(Short::Yes),
            None => Some(Short::Unknown),
        }
    }

    pub fn short(&self, turn: &str) -> Option<Short> {
        self.judged(&self.turns[*self.at.get(turn)?])
    }

    /// The loss, with the first turn that was surely short.
    pub fn loss(&self) -> Option<Loss> {
        let mut loss = self.loss.clone()?;
        let short = |turn: &&Turn| self.judged(turn) == Some(Short::Yes);
        loss.from_turn = self.turns.iter().find(short).map(|turn| turn.name.clone());
        Some(loss)
    }
}

impl Loss {
    /// Whether events up to this sequence reach past the loss: they do from
    /// the first that did not cross, and may where that is not known.
    pub fn reached(&self, last: Option<u64>) -> bool {
        match self.first_missing.as_deref().and_then(number) {
            Some(first) => last.is_none_or(|last| last >= first),
            None => true,
        }
    }

    /// What a replay of a turn that was short has to say.
    pub fn of_a_replay(&self) -> String {
        let since = match (&self.first_missing, &self.from_turn) {
            (Some(_), Some(turn)) => format!("was short from turn {turn} on"),
            (Some(_), None) => "was short at the end of the run".to_owned(),
            (None, _) => "lost events, and from where on is not known".to_owned(),
        };
        format!(
            "The agent's state {since}. The replay gives again what the model was shown, and \
             that is not all the record holds."
        )
    }

    /// What a state rebuilt from the record has to say. **It is never the
    /// state that stood.**
    pub fn of_a_rebuild(&self) -> &'static str {
        if self.first_missing.is_some() {
            "The run's own state lost events that cross here, so the state rebuilt from them is \
             fuller than the one that stood."
        } else {
            "The run's own state lost events, and which is not known, so the state rebuilt here \
             may be fuller than the one that stood."
        }
    }
}
