//! conforms: analysis-a-mark-is-tied-to-its-turn
//!
//! What a person says of a turn, kept in a file of its own beside the record
//! and never in it, per `weaver-analysis-Spec` section 14. A mark names its
//! turn by run and turn and is tied to it by the digest of the turn's own
//! lines, so one whose record changed is refused and never moved.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::chat::{Exchange, Line as Chat};

/// What a mark says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Says {
    Correct,
    Incorrect,
    ShouldHaveLooked,
    Replay,
}

impl Says {
    pub const NAMES: &str = "correct, incorrect, should_have_looked or replay";

    pub fn named(name: &str) -> Option<Self> {
        serde_json::from_value(name.into()).ok()
    }

    /// The question it answers: one person's later answer to one question of
    /// a turn takes the place of the earlier. A turn is not both correct and
    /// incorrect, and either may stand beside the other two.
    fn question(self) -> u8 {
        match self {
            Says::Correct | Says::Incorrect => 0,
            Says::ShouldHaveLooked => 1,
            Says::Replay => 2,
        }
    }
}

/// One line of a file of marks. **A member it does not know refuses it**: a
/// `withdrawn` spelled wrong would else leave in force what a person took
/// back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct Mark {
    /// Absent where the record names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    pub run: String,
    pub turn: String,
    pub turn_sha256: String,
    pub mark: Says,
    /// Present and true where the mark is taken back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withdrawn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// A name the caller gave.
    pub by: String,
    pub at_wall_ms: u64,
}
crate::record::object_only!(Mark, serialize);

/// What became of a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// It holds of the turn the records hold.
    Standing,
    /// It cannot be held to a turn of the records, and `why` says so.
    Refused,
    /// A later line of the same person that holds answers the same question,
    /// or takes this one back.
    Replaced,
    /// It took a mark back.
    Withdrawn,
}

/// One mark, judged.
#[derive(Debug, Serialize)]
pub struct Judged {
    pub state: State,
    /// Its line in the file, counted from 1.
    pub at: usize,
    pub mark: Box<RawValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// The turn as it stood at its close, on a mark that stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exchange: Option<Exchange>,
}

/// The turns of the records, to hold a mark to.
pub struct Turns<'a> {
    /// Each run with its session.
    runs: HashMap<&'a str, Option<&'a str>>,
    turns: HashMap<(&'a str, &'a str), &'a Exchange>,
}

impl<'a> Turns<'a> {
    pub fn of(lines: &'a [Chat]) -> Self {
        let mut held = Self {
            runs: HashMap::new(),
            turns: HashMap::new(),
        };
        for line in lines {
            match line {
                Chat::Run { run, session, .. } => {
                    held.runs.insert(run, session.as_deref());
                }
                Chat::Exchange(turn) => {
                    held.turns.insert((&turn.run, &turn.turn), turn);
                }
                _ => {}
            }
        }
        held
    }

    /// The turn, with its run's session and its digest, or why it can hold no
    /// mark.
    pub fn held(
        &self,
        run: &str,
        turn: &str,
    ) -> Result<(&'a Exchange, Option<&'a str>, &'a str), String> {
        let session = self
            .runs
            .get(run)
            .ok_or_else(|| format!("the records hold no run {run}"))?;
        let held = self
            .turns
            .get(&(run, turn))
            .ok_or_else(|| format!("run {run} holds no turn {turn}"))?;
        match &held.turn_sha256 {
            Some(sha) => Ok((held, *session, sha)),
            None if held.closed.is_none() => Err(format!("turn {turn} of run {run} has not ended")),
            None => Err(format!(
                "turn {turn} of run {run} is not whole in the records, or stands there twice, so \
                 no mark can be tied to it"
            )),
        }
    }

    /// The turn a mark is of, or why the mark is refused.
    fn holds(&self, mark: &Mark) -> Result<&'a Exchange, String> {
        let (held, session, sha) = self.held(&mark.run, &mark.turn)?;
        if sha != mark.turn_sha256 {
            return Err(format!(
                "turn {} of run {} is not the one marked: the mark names {} and the records \
                 hold {sha}",
                mark.turn, mark.run, mark.turn_sha256
            ));
        }
        if mark.session.as_deref() != session {
            let named = |session: Option<&str>| {
                session.map_or("no session".to_owned(), |name| format!("session {name}"))
            };
            return Err(format!(
                "the mark names {}, and run {} names {}",
                named(mark.session.as_deref()),
                mark.run,
                named(session)
            ));
        }
        Ok(held)
    }
}

/// The marks of a file, each with its line's number and its line, or why the
/// file is refused: **a line that is no mark refuses the whole**, since a
/// judgement passed over in silence is one nobody misses. An empty line is
/// none.
pub fn read(text: &str) -> Result<Vec<(usize, Mark, &str)>, String> {
    let mut marks = Vec::new();
    for (at, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mark: Mark = serde_json::from_str(line)
            .map_err(|why| format!("line {} of the marks is no mark: {why}", at + 1))?;
        if mark.by.trim().is_empty() {
            return Err(format!("line {} of the marks names nobody", at + 1));
        }
        marks.push((at + 1, mark, line));
    }
    Ok(marks)
}

/// Every mark with what became of it, in the file's order. **The file's order
/// is the order the marks were made in**, and no clock's.
///
/// **Only a line that holds of the records changes an earlier one**, so one
/// that is refused takes nothing back and takes no other's place.
pub fn judge(marks: &[(usize, Mark, &str)], turns: &Turns) -> Vec<Judged> {
    let mut judged: Vec<Judged> = Vec::new();
    // The lines still in force for one question, by their place: the one that
    // stands, and any refused before it.
    let mut open: HashMap<(&str, &str, &str, u8), Vec<usize>> = HashMap::new();
    for (place, (at, mark, line)) in marks.iter().enumerate() {
        let question = (
            mark.run.as_str(),
            mark.turn.as_str(),
            mark.by.trim(),
            mark.mark.question(),
        );
        let open = open.entry(question).or_default();
        let held = turns.holds(mark).and_then(|turn| {
            let same = |before: &usize| marks[*before].1.mark == mark.mark;
            if mark.withdrawn && !open.iter().any(same) {
                return Err("it takes back a mark that no earlier line has in force".into());
            }
            Ok(turn)
        });
        let (state, why, exchange) = match held {
            Ok(turn) => {
                open.retain(|before| {
                    let taken = !mark.withdrawn || marks[*before].1.mark == mark.mark;
                    if taken {
                        let before = &mut judged[*before];
                        before.state = State::Replaced;
                        before.why = None;
                        before.exchange = None;
                    }
                    !taken
                });
                if mark.withdrawn {
                    (State::Withdrawn, None, None)
                } else {
                    open.push(place);
                    (State::Standing, None, Some(turn.at_its_close()))
                }
            }
            Err(why) => {
                if !mark.withdrawn {
                    open.push(place);
                }
                (State::Refused, Some(why), None)
            }
        };
        judged.push(Judged {
            state,
            at: *at,
            mark: serde_json::from_str(line.trim()).expect("a mark's line is JSON"),
            why,
            exchange,
        });
    }
    judged
}
