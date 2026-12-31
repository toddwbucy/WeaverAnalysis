//! conforms: analysis-a-capture-is-tied-to-its-source
//!
//! What loaded a replayed run, read from the run itself, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-31. **A replay's record holds
//! no `load`**, and `compare` asks one for the loop and the state member. So the
//! caller gives the record of the run that was replayed, and each capture is
//! tied to it before anything of it is read: by the run and the cut that the
//! capture's `replay.identity` names, and by every token it holds.

use crate::capture::{Capture, Gathering};
use crate::record::{Event, value_at};
use crate::refusal::Refusal;
use crate::result::{Recorded, Replay, Tied, held};
use crate::stream::{Reader, Step};

/// A capture holds no `load`, and no record of its source was given.
pub const SOURCE_NOT_GIVEN: &str = "source_not_given";
/// A capture does not name the run and the cut it replayed.
pub const SOURCE_NOT_NAMED: &str = "source_not_named";
/// The record holds the run, and it is not what the capture replayed.
pub const SOURCE_DIFFERS: &str = "source_differs";

/// What a capture says of the run it replayed, read as its columns are.
/// **Nothing here ends the drain**: a capture that is compared by its own
/// `load` is asked none of it.
#[derive(Default)]
pub struct Replayed {
    /// Whether a source is given to tie it to. Without one its tokens are asked
    /// for by nothing, and are not kept.
    ties: bool,
    replay: Replay,
    /// The first thing of the replay that did not read.
    unread: Option<String>,
    session: Option<String>,
    run: Option<String>,
    through: Option<u64>,
}

impl Reader for Replayed {
    fn event(&mut self, event: &Event) -> Step {
        if event.envelope.kind == "replay.identity" {
            let member = |name| value_at(event.payload.as_deref()?, name);
            let text = |name| serde_json::from_str(member(name)?.get()).ok();
            self.session = text("replayed_session");
            self.run = text("replayed_run");
            self.through =
                member("through").and_then(|through| serde_json::from_str(through.get()).ok());
        }
        if self.ties
            && self.unread.is_none()
            && let Step::Refuse(why) = self.replay.event(event)
        {
            self.unread = Some(why);
        }
        Step::Continue
    }
}

impl Replayed {
    /// To be read with a source given for it, or without.
    pub fn read(ties: bool) -> Self {
        Self {
            ties,
            ..Self::default()
        }
    }

    /// Whether the capture names the run it replayed.
    pub fn names_its_source(&self) -> bool {
        self.run.is_some()
    }

    /// The source this capture names, to be read from its record.
    pub fn source(&self, side: &str) -> Result<Source, Refusal> {
        let (Some(run), Some(through)) = (&self.run, self.through) else {
            let why = format!(
                "the {side} capture does not name the run it replayed and the turn it went \
                 through, so no record can be known to be its source's"
            );
            return Err(Refusal::of(SOURCE_NOT_NAMED, why));
        };
        Ok(Source::of(run, through))
    }
}

/// One capture's source, as its record is drained: what its `load` says, and
/// the tokens of its turns up to the cut.
pub struct Source {
    run: String,
    turn: String,
    through: u64,
    /// The session of the run, where the record holds it.
    session: Option<String>,
    closed: bool,
    load: Gathering<'static>,
    recorded: Recorded,
}

impl Source {
    fn of(run: &str, through: u64) -> Self {
        let turn = format!("t-{through}");
        Self {
            run: run.to_owned(),
            recorded: Recorded::of(run, &turn),
            turn,
            through,
            session: None,
            closed: false,
            load: Gathering::default(),
        }
    }

    /// The run and the cut, for the verdict to name.
    pub fn named(&self) -> serde_json::Value {
        serde_json::json!({"run": self.run, "through": self.through})
    }

    /// What the source's `load` says, once the capture is seen to be this run's.
    pub fn tied(self, side: &str, capture: Replayed) -> Result<Capture<'static>, Refusal> {
        let Self { run, turn, .. } = self;
        let Some(session) = self.session else {
            let why = format!(
                "the {side} capture replayed run {run}, and the source given for it does not hold \
                 that run"
            );
            return Err(Refusal::of("run_not_held", why));
        };
        if !self.closed {
            let why = format!(
                "the {side} capture went through turn {turn} of run {run}, and the source given \
                 for it holds no such turn that closed"
            );
            return Err(Refusal::of("turn_not_held", why));
        }
        let other = |why: &str| {
            let why = format!("the {side} capture is not of the source given for it: {why}");
            Refusal::of(SOURCE_DIFFERS, why)
        };
        if capture.session.as_ref() != Some(&session) {
            return Err(other("they name two sessions"));
        }
        if let Some(why) = capture.unread {
            return Err(other(&why));
        }
        match held(capture.replay, self.recorded) {
            Ok(held) if held.tied == Tied::ByContent => Ok(self.load.capture()),
            Ok(_) => Err(other("it holds no generation that shows whose it is")),
            Err(why) => Err(other(&why)),
        }
    }
}

impl Reader for Source {
    fn event(&mut self, event: &Event) -> Step {
        let envelope = &event.envelope;
        if envelope.run != self.run {
            return Step::Continue;
        }
        self.session.get_or_insert_with(|| envelope.session.clone());
        if envelope.kind == "turn.closed" && envelope.turn.as_ref() == Some(&self.turn) {
            self.closed = true;
        }
        if envelope.kind == "load" {
            self.load.event(event);
        }
        self.recorded.event(event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A capture with no source given keeps no token of its replay**, and
    /// still names the run it replayed. A measurement that does not read shows
    /// whether the tokens were taken up at all.
    ///
    /// Perturbation: gather the replay whether or not a source is given, or
    /// never, and this fails.
    #[test]
    fn a_capture_without_a_source_keeps_no_token() {
        let line = |sequence: u8, kind: &str, payload: serde_json::Value| {
            let line = serde_json::json!({
                "session": "s", "run": "r", "turn": "t-1", "sequence": sequence.to_string(),
                "kind": kind, "payload": payload,
            });
            Event::parse(&line.to_string()).unwrap()
        };
        let lines = [
            line(0, "replay.opened", serde_json::json!({})),
            line(
                1,
                "replay.identity",
                serde_json::json!({"replayed_run": "own", "through": 1}),
            ),
            line(2, "model.measurement", serde_json::json!({})),
        ];
        for ties in [false, true] {
            let mut read = Replayed::read(ties);
            for line in &lines {
                assert!(matches!(read.event(line), Step::Continue));
            }
            assert_eq!(read.unread.is_some(), ties);
            assert!(read.names_its_source());
        }
    }
}
