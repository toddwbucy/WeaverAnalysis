//! conforms: analysis-a-replay-is-held-to-its-turn
//!
//! What a replay of a marked turn came to, per `weaver-analysis-Spec` section
//! 17. **A replay's record names neither the run nor the turn it replayed**,
//! so the two are held together by what the model was fed and what it wrote,
//! and a name is taken for no proof.

use serde::Serialize;
use serde_json::Value;

use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};

/// What became of the replay, with the sentence a person reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Followed,
    Differed,
    Stopped,
    NotEnded,
}

impl State {
    fn words(self) -> &'static str {
        match self {
            State::Followed => "The replay followed the record, word for word.",
            State::Differed => "The replay came out differently from the record.",
            State::Stopped => "The replay stopped before its end.",
            State::NotEnded => "The replay's record has no end.",
        }
    }
}

/// How the replay is known to be this turn's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tied {
    /// What stands of the replay holds the record's own tokens.
    ByContent,
    /// No generation of the replay shows whose it is.
    NotShown,
}

/// Where the two part. **The place is the reader's own count, and the rest is
/// the replay's word**, each member absent where it is not known.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Differed {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    /// The generation within the turn, and the token within what went in or
    /// came out of it, each counted from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<usize>,
    /// The resident length at the draw, as a field row is addressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u64>,
    /// The two tokens, where the words parted, each absent where that side had
    /// ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recomputed: Option<u64>,
    /// The layer, where the words agree and the inside of the model did not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<u64>,
}

/// The replay's result, held to the run it replayed.
#[derive(Debug, Clone, Serialize)]
pub struct Held {
    pub state: State,
    pub words: &'static str,
    pub tied: Tied,
    pub replay_run: String,
    pub replay_session: String,
    pub reader_elected: bool,
    /// The generations of the replay, of how many the record holds up to the
    /// turn's close.
    pub generations: usize,
    pub of: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub differed: Option<Differed>,
    /// Why it stopped, the replay's own word and what stood beside it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// One generation as its measurement tells it.
#[derive(Debug, PartialEq)]
struct Generation {
    turn: String,
    model: String,
    weights: String,
    input: Vec<u64>,
    output: Vec<u64>,
}

fn generation(event: &Event) -> Result<Generation, String> {
    fn read<T: serde::de::DeserializeOwned>(event: &Event, name: &str) -> Result<T, String> {
        event
            .payload
            .as_deref()
            .and_then(|payload| value_at(payload, name))
            .and_then(|value| serde_json::from_str(value.get()).ok())
            .ok_or_else(|| {
                format!(
                    "the model.measurement at sequence {} of run {} holds no {name} that reads, \
                     so the two cannot be held to each other",
                    event.envelope.sequence, event.envelope.run
                )
            })
    }
    Ok(Generation {
        turn: event.envelope.turn.clone().ok_or_else(|| {
            format!(
                "the model.measurement at sequence {} of run {} names no turn",
                event.envelope.sequence, event.envelope.run
            )
        })?,
        model: read(event, "model")?,
        weights: read(event, "weights_hash")?,
        input: read(event, "input_tokens")?,
        output: read(event, "output_tokens")?,
    })
}

/// The generations of one run up to a turn's close, gathered as the record is
/// drained. **A record with the inside of a model in it is far larger than
/// what is held of it here.**
#[derive(Debug)]
pub struct Recorded {
    run: String,
    turn: String,
    closed: bool,
    generations: Vec<Generation>,
    /// The first of them that does not read. It is said by [`held`], since
    /// this reader stands beside another whose refusals come first.
    unread: Option<String>,
}

impl Recorded {
    pub fn of(run: &str, turn: &str) -> Self {
        Self {
            run: run.to_owned(),
            turn: turn.to_owned(),
            closed: false,
            generations: Vec::new(),
            unread: None,
        }
    }
}

impl Reader for Recorded {
    fn event(&mut self, event: &Event) -> Step {
        let envelope = &event.envelope;
        if self.closed || envelope.run != self.run {
            return Step::Continue;
        }
        if envelope.kind == "turn.closed" {
            self.closed = envelope.turn.as_ref() == Some(&self.turn);
        }
        if let Step::Refuse(why) = measured(event, &mut self.generations) {
            self.unread.get_or_insert(why);
        }
        Step::Continue
    }
}

/// A replay's record: its one bracket and its generations.
#[derive(Debug, Default)]
pub struct Replay {
    open: Option<Open>,
    /// What the close said, `None` inside where nothing of it reads.
    close: Option<Option<Value>>,
    generations: Vec<Generation>,
}

#[derive(Debug)]
struct Open {
    run: String,
    session: String,
    reader_elected: bool,
}

impl Reader for Replay {
    fn event(&mut self, event: &Event) -> Step {
        let member = |name| {
            let value = value_at(event.payload.as_deref()?, name)?;
            serde_json::from_str::<Value>(value.get()).ok()
        };
        let envelope = &event.envelope;
        if envelope.kind == "replay.opened" {
            if self.open.is_some() {
                return Step::Refuse("the first input holds more than one replay".into());
            }
            self.open = Some(Open {
                run: envelope.run.clone(),
                session: envelope.session.clone(),
                reader_elected: member("reader_elected") == Some(Value::Bool(true)),
            });
        }
        if self
            .open
            .as_ref()
            .is_none_or(|open| open.run != envelope.run)
        {
            return Step::Continue;
        }
        if envelope.kind == "replay.closed" && self.close.is_none() {
            self.close = Some(member("outcome"));
        }
        measured(event, &mut self.generations)
    }
}

fn measured(event: &Event, into: &mut Vec<Generation>) -> Step {
    if event.envelope.kind == "model.measurement" {
        match generation(event) {
            Ok(one) => into.push(one),
            Err(why) => return Step::Refuse(why),
        }
    }
    Step::Continue
}

/// Where two lists part: the first place they differ, or the end of the
/// shorter.
fn parts(recorded: &[u64], replayed: &[u64]) -> Option<usize> {
    let first = recorded.iter().zip(replayed).position(|(a, b)| a != b);
    first.or_else(|| (recorded.len() != replayed.len()).then(|| recorded.len().min(replayed.len())))
}

/// The replay held to the turn it is asked of, or why it is not that turn's.
/// The record holds the run whole through the turn's close, which the caller
/// has seen to.
pub fn held(replay: Replay, recorded: Recorded) -> Result<Held, String> {
    let open = replay
        .open
        .ok_or("the first input is not a replay's record")?;
    let outcome = match replay.close {
        Some(None) => {
            return Err("the replay closed and its record states no outcome that reads".into());
        }
        Some(outcome) => outcome,
        None => None,
    };
    if let Some(why) = recorded.unread {
        return Err(why);
    }
    let replayed = replay.generations;
    let Recorded {
        run,
        turn,
        generations: recorded,
        ..
    } = recorded;
    if recorded.last().is_none_or(|last| last.turn != turn) {
        return Err(format!(
            "turn {turn} asked the model for nothing, so no replay ends with it"
        ));
    }
    let kind = outcome.as_ref().map(|outcome| outcome["kind"].as_str());
    let state = match kind {
        None => State::NotEnded,
        Some(Some("certified")) => State::Followed,
        Some(Some("diverged")) => State::Differed,
        Some(Some("abandoned")) => State::Stopped,
        Some(_) => {
            return Err(
                "the replay closed with an outcome that this version does not know: a newer one \
                 may read it"
                    .into(),
            );
        }
    };
    let part_of = |name: &str| outcome.as_ref().map(|outcome| &outcome[name]);
    let said = part_of("divergence").filter(|_| state == State::Differed);
    let number = |name: &str| said.and_then(|said| said[name].as_u64());
    let mut differed = said.map(|_| Differed {
        position: number("position"),
        recorded: number("recorded"),
        recomputed: number("recomputed"),
        layer: number("layer"),
        ..Differed::default()
    });

    let short = state == State::Followed && replayed.len() < recorded.len();
    if short || replayed.len() > recorded.len() {
        return Err(format!(
            "this is not a replay of run {run} up to turn {turn}: it holds {} generations and \
             the run holds {} up to there",
            replayed.len(),
            recorded.len()
        ));
    }
    let other = |at: usize, of: &str, what: &str| {
        format!(
            "this is not a replay of run {run} up to turn {turn}: they differ in {what}, at \
             generation {at} of turn {of}"
        )
    };
    let refused_identity = part_of("reason")
        .is_some_and(|reason| state == State::Stopped && reason["kind"] == "identity_refused");
    let (mut within, mut before) = (0, None);
    // How many generations showed that the two belong together.
    let mut shown = 0;
    for (at, (was, came)) in recorded.iter().zip(&replayed).enumerate() {
        within = if before == Some(&was.turn) {
            within + 1
        } else {
            0
        };
        before = Some(&was.turn);
        let last = at + 1 == replayed.len();
        // **A replay may refuse what it finds after a generation**, as other
        // weights than the record's, and compares no token of it then.
        if last && refused_identity && was != came {
            break;
        }
        shown += 1;
        for (what, same) in [
            ("the turn's name", was.turn == came.turn),
            ("the model", was.model == came.model),
            ("the weights", was.weights == came.weights),
        ] {
            if !same {
                return Err(other(within, &was.turn, what));
            }
        }
        for (part, was_part, came_part) in [
            ("input", &was.input, &came.input),
            ("output", &was.output, &came.output),
        ] {
            let Some(token) = parts(was_part, came_part) else {
                continue;
            };
            let (a, b) = (was_part.get(token).copied(), came_part.get(token).copied());
            // A replay that was cut off may hold the beginning of its last
            // answer, and one that differed parts where its close says. **The
            // close writes 0 for a token that one side does not have**.
            let cut = state == State::NotEnded && last && b.is_none();
            let closed = [a, b].map(|token| Some(token.unwrap_or(0)));
            let as_said = last
                && differed
                    .as_ref()
                    .is_some_and(|said| [said.recorded, said.recomputed] == closed);
            if as_said && let Some(said) = &mut differed {
                said.turn = Some(was.turn.clone());
                said.generation = Some(within);
                said.part = Some(part);
                said.token = Some(token);
                (said.recorded, said.recomputed) = (a, b);
                break;
            }
            if !cut {
                return Err(other(within, &was.turn, &format!("the {part}")));
            }
        }
    }
    // The replay writes a generation's tokens before it compares them, so a
    // close that names two tokens stands over a record that holds them.
    let in_words = said.is_some_and(|said| said["kind"] == "token_path");
    if in_words && differed.as_ref().is_some_and(|said| said.token.is_none()) {
        return Err(
            "the replay closed as differing in a token, and every token it holds is the \
             record's: its record contradicts itself or lacks a part"
                .into(),
        );
    }

    let reason = part_of("reason").filter(|_| state == State::Stopped);
    let mut beside = reason.and_then(Value::as_object).cloned();
    if let Some(beside) = &mut beside {
        beside.remove("kind");
    }
    Ok(Held {
        state,
        words: state.words(),
        tied: if shown == 0 {
            Tied::NotShown
        } else {
            Tied::ByContent
        },
        replay_run: open.run,
        replay_session: open.session,
        reader_elected: open.reader_elected,
        generations: replayed.len(),
        of: recorded.len(),
        differed,
        reason: reason
            .and_then(|reason| reason["kind"].as_str())
            .map(str::to_owned),
        why: beside
            .filter(|beside| !beside.is_empty())
            .map(|beside| match beside.get("detail") {
                Some(Value::String(detail)) => detail.clone(),
                _ => Value::Object(beside).to_string(),
            }),
    })
}
