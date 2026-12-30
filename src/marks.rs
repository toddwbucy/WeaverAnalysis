//! conforms: analysis-a-mark-is-tied-to-its-turn
//!
//! What a person says of a turn, kept in a file of its own beside the record
//! and never in it, per `weaver-analysis-Spec` section 14. A mark names its
//! turn by run and turn and is tied to it by the digest of the turn's own
//! lines, so one whose record changed is refused and never moved.

use std::collections::HashMap;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::chat::{Exchange, Line as Chat, NOT_ENDED};
use crate::refusal::{MARKS_LINE_NOT_KNOWN, Refusal};

/// What a mark says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Says {
    Correct,
    Incorrect,
    ShouldHaveLooked,
    Replay,
}

/// A person's words that a mark may carry: its member, in a line of the file
/// and in `--texts`, and what to call its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Text {
    pub member: &'static str,
    pub words: &'static str,
}

const NOTE: Text = Text {
    member: "note",
    words: "Note",
};
const RIGHT_ANSWER: Text = Text {
    member: "right_answer",
    words: "The right answer",
};
const LOOK_FOR: Text = Text {
    member: "look_for",
    words: "What it should have looked for",
};

/// One row of the table of marks, as a page is told of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kind {
    pub mark: Says,
    /// What its button says.
    pub words: &'static str,
    /// The marks whose place it takes, its own among them.
    pub replaces: Vec<Says>,
    pub texts: &'static [Text],
}

/// The table of marks, in the order a page shows them.
pub fn kinds() -> Vec<Kind> {
    Says::ALL
        .into_iter()
        .map(|mark| Kind {
            mark,
            words: mark.words(),
            replaces: Says::ALL
                .into_iter()
                .filter(|other| other.question() == mark.question())
                .collect(),
            texts: mark.texts(),
        })
        .collect()
}

impl Says {
    pub const ALL: [Says; 4] = [
        Says::Correct,
        Says::Incorrect,
        Says::ShouldHaveLooked,
        Says::Replay,
    ];

    pub const NAMES: &str = "correct, incorrect, should_have_looked or replay";

    pub fn named(name: &str) -> Option<Self> {
        serde_json::from_value(name.into()).ok()
    }

    /// The name a line holds, as serialized.
    pub fn name(self) -> &'static str {
        match self {
            Says::Correct => "correct",
            Says::Incorrect => "incorrect",
            Says::ShouldHaveLooked => "should_have_looked",
            Says::Replay => "replay",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Says::Correct => "Right",
            Says::Incorrect => "Wrong",
            Says::ShouldHaveLooked => "Should have looked",
            Says::Replay => "Replay",
        }
    }

    pub fn texts(self) -> &'static [Text] {
        match self {
            Says::Correct | Says::Replay => &[NOTE],
            Says::Incorrect => &[NOTE, RIGHT_ANSWER],
            Says::ShouldHaveLooked => &[NOTE, LOOK_FOR],
        }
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
    /// What the person says the answer should have been.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right_answer: Option<String>,
    /// What the person says should have been looked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_for: Option<String>,
    /// A name the caller gave.
    pub by: String,
    /// The person, where the caller knows them past their name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_id: Option<String>,
    pub at_wall_ms: u64,
}
crate::record::object_only!(Mark, serialize);

/// Who made a mark. **An id and a name are never one person**, however a name
/// is spelled, and a person with an id is that one under any name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Person<'a> {
    Id(&'a str),
    Name(&'a str),
}

impl Mark {
    fn person(&self) -> Person<'_> {
        match &self.by_id {
            Some(id) => Person::Id(id),
            None => Person::Name(self.by.trim()),
        }
    }

    /// Why a line that reads is still no mark. **Sizes are not judged here**:
    /// a bound binds what is made, and a file made is read.
    fn unfit(&self) -> Option<String> {
        for (text, given) in [
            (RIGHT_ANSWER, &self.right_answer),
            (LOOK_FOR, &self.look_for),
        ] {
            if given.is_none() {
                continue;
            }
            if !self.mark.texts().contains(&text) {
                return Some(format!(
                    "the mark {} takes no {}",
                    self.mark.name(),
                    text.member
                ));
            }
            if self.withdrawn {
                return Some("a line that takes a mark back holds a note alone".into());
            }
        }
        match &self.by_id {
            Some(id) if !is_person_id(id) => Some(format!("its by_id is not {PERSON_ID}")),
            _ => None,
        }
    }
}

/// The form of a `by_id`, for a refusal.
pub const PERSON_ID: &str = "pe- and sixteen of 0-9 a-f";

pub fn is_person_id(id: &str) -> bool {
    id.strip_prefix("pe-").is_some_and(|rest| {
        rest.len() == 16 && rest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// The bounds on what a mark is made of, in bytes: one text, all that
/// `--texts -` reads, and a name.
pub const TEXT_BOUND: usize = 16 * 1024;
pub const INPUT_BOUND: usize = 256 * 1024;
pub const BY_BOUND: usize = 1024;

/// The words a person gives with a mark.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub note: Option<String>,
    pub right_answer: Option<String>,
    pub look_for: Option<String>,
}

/// A text as a mark holds it: none where it is empty or only white space, and
/// refused past its bound. The refusal never repeats the text.
pub fn text_of(member: &str, text: &str) -> Result<Option<String>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    if text.len() > TEXT_BOUND {
        return Err(format!(
            "{member} is {} bytes, past the {TEXT_BOUND} that one text may be",
            text.len()
        ));
    }
    Ok(Some(text.to_owned()))
}

/// The members of an object in their order, a repeated one among them, which
/// a map would silently keep once.
struct Members(Vec<(String, serde_json::Value)>);

impl<'de> Deserialize<'de> for Members {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Object;
        impl<'de> serde::de::Visitor<'de> for Object {
            type Value = Members;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Members, A::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }
        from.deserialize_map(Object)
    }
}

/// The words of what `--texts -` read, for a mark or for taking one back,
/// which takes a `note` alone. **No refusal repeats what was read**, so none
/// carries the parser's own sentence or a member's name the mark has not.
pub fn words(input: &[u8], mark: Says, withdrawn: bool) -> Result<Words, String> {
    if input.len() > INPUT_BOUND {
        return Err(format!(
            "the standard input of --texts is past {INPUT_BOUND} bytes"
        ));
    }
    let Members(members) = serde_json::from_slice(input)
        .map_err(|_| "the standard input of --texts is not one JSON object".to_owned())?;
    let taken: &[Text] = if withdrawn { &[NOTE] } else { mark.texts() };
    let mut seen: Vec<&str> = Vec::new();
    let mut words = Words::default();
    for (name, value) in &members {
        let Some(text) = taken.iter().find(|text| text.member == name) else {
            let takes: Vec<&str> = taken.iter().map(|text| text.member).collect();
            let of = if withdrawn {
                "a mark taken back".to_owned()
            } else {
                format!("the mark {}", mark.name())
            };
            return Err(format!(
                "--texts holds a member that {of} does not take: it takes {}",
                takes.join(" and ")
            ));
        };
        if seen.contains(&text.member) {
            return Err(format!("--texts holds {} twice", text.member));
        }
        seen.push(text.member);
        let value = value
            .as_str()
            .ok_or_else(|| format!("{} in --texts is no string", text.member))?;
        let given = text_of(text.member, value)?;
        if *text == NOTE {
            words.note = given;
        } else if *text == RIGHT_ANSWER {
            words.right_answer = given;
        } else {
            words.look_for = given;
        }
    }
    Ok(words)
}

/// Why a mark does not hold: a fixed word for a program, which must tell a
/// run that was not given from a turn that changed, and a sentence for a
/// person.
#[derive(Debug)]
pub struct Ground {
    pub reason: &'static str,
    pub why: String,
}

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
    /// It is in force by the file alone, and no record was given to hold it
    /// to.
    Unchecked,
}

/// One mark, judged.
#[derive(Debug, Serialize)]
pub struct Judged {
    pub state: State,
    /// Its line in the file, counted from 1.
    pub at: usize,
    pub mark: Box<RawValue>,
    /// On a mark refused, the fixed word of its ground, beside the sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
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

    /// Why the records do not hold the run, or the turn of it.
    pub fn named(&self, run: &str, turn: Option<&str>) -> Result<(), Ground> {
        match turn {
            Some(turn) => self.turn_of(run, turn).map(drop),
            None => self.session_of(run).map(drop),
        }
    }

    fn session_of(&self, run: &str) -> Result<Option<&'a str>, Ground> {
        self.runs.get(run).copied().ok_or_else(|| Ground {
            reason: "run_not_held",
            why: format!("the records hold no run {run}"),
        })
    }

    fn turn_of(&self, run: &str, turn: &str) -> Result<(&'a Exchange, Option<&'a str>), Ground> {
        let session = self.session_of(run)?;
        let held = self.turns.get(&(run, turn)).ok_or_else(|| Ground {
            reason: "turn_not_held",
            why: format!("run {run} holds no turn {turn}"),
        })?;
        Ok((held, session))
    }

    /// The turn, with its run's session and its digest, or why it can hold no
    /// mark.
    pub fn held(
        &self,
        run: &str,
        turn: &str,
    ) -> Result<(&'a Exchange, Option<&'a str>, &'a str), Ground> {
        let (held, session) = self.turn_of(run, turn)?;
        match &held.turn_sha256 {
            Some(sha) => Ok((held, session, sha)),
            None if held.no_mark == Some(NOT_ENDED) => Err(Ground {
                reason: "not_ended",
                why: format!("turn {turn} of run {run} has not ended"),
            }),
            None => Err(Ground {
                reason: "not_whole",
                why: format!(
                    "turn {turn} of run {run} is not whole in the records, or stands there \
                     twice, so no mark can be tied to it"
                ),
            }),
        }
    }

    /// The turn a mark is of, or why the mark is refused.
    fn holds(&self, mark: &Mark) -> Result<&'a Exchange, Ground> {
        let (held, session, sha) = self.held(&mark.run, &mark.turn)?;
        if sha != mark.turn_sha256 {
            return Err(Ground {
                reason: "turn_changed",
                why: format!(
                    "turn {} of run {} is not the one marked: the mark names {} and the records \
                     hold {sha}",
                    mark.turn, mark.run, mark.turn_sha256
                ),
            });
        }
        if mark.session.as_deref() != session {
            let named = |session: Option<&str>| {
                session.map_or("no session".to_owned(), |name| format!("session {name}"))
            };
            return Err(Ground {
                reason: "other_session",
                why: format!(
                    "the mark names {}, and run {} names {}",
                    named(mark.session.as_deref()),
                    mark.run,
                    named(session)
                ),
            });
        }
        Ok(held)
    }
}

/// The marks of a file, each with its line's number and its line, or why the
/// file is refused: **a line that is no mark refuses the whole**, since a
/// judgement passed over in silence is one nobody misses. An empty line is
/// none.
pub fn read(text: &str) -> Result<Vec<(usize, Mark, &str)>, Refusal> {
    let mut marks = Vec::new();
    for (at, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let no_mark = |why: String| format!("line {} of the marks is no mark: {why}", at + 1);
        let mark: Mark = serde_json::from_str(line).map_err(|why| {
            // A line that was cut may name an unknown member before its cut.
            if let Err(damage) = serde_json::from_str::<IgnoredAny>(line) {
                return no_mark(damage.to_string()).into();
            }
            let why = why.to_string();
            // What a later version may add is a member or a mark.
            let newer = ["unknown field ", "unknown variant "];
            if newer.iter().any(|start| why.starts_with(start)) {
                let why = format!("{why}; a newer version of this program may have written it");
                Refusal::of(MARKS_LINE_NOT_KNOWN, no_mark(why))
            } else {
                no_mark(why).into()
            }
        })?;
        if let Some(why) = mark.unfit() {
            return Err(no_mark(why).into());
        }
        if mark.by.trim().is_empty() {
            return Err(format!("line {} of the marks names nobody", at + 1).into());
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
///
/// **With no turns the file speaks alone**: which marks are in force, and
/// nothing of whether a record still holds them.
pub fn judge(marks: &[(usize, Mark, &str)], turns: Option<&Turns>) -> Vec<Judged> {
    let mut judged: Vec<Judged> = Vec::new();
    // The lines still in force for one question, by their place: the one that
    // stands, and any refused before it.
    let mut open: HashMap<(&str, &str, Person, u8), Vec<usize>> = HashMap::new();
    for (place, (at, mark, line)) in marks.iter().enumerate() {
        let question = (
            mark.run.as_str(),
            mark.turn.as_str(),
            mark.person(),
            mark.mark.question(),
        );
        let open = open.entry(question).or_default();
        let held = turns.map(|turns| turns.holds(mark)).transpose();
        let held = held.and_then(|turn| {
            let same = |before: &usize| marks[*before].1.mark == mark.mark;
            if mark.withdrawn && !open.iter().any(same) {
                return Err(Ground {
                    reason: "not_in_force",
                    why: "it takes back a mark that no earlier line has in force".into(),
                });
            }
            Ok(turn)
        });
        let (state, ground, exchange) = match held {
            Ok(turn) => {
                open.retain(|before| {
                    let taken = !mark.withdrawn || marks[*before].1.mark == mark.mark;
                    if taken {
                        let before = &mut judged[*before];
                        before.state = State::Replaced;
                        before.reason = None;
                        before.why = None;
                        before.exchange = None;
                    }
                    !taken
                });
                if mark.withdrawn {
                    (State::Withdrawn, None, None)
                } else {
                    open.push(place);
                    let state = turn.map_or(State::Unchecked, |_| State::Standing);
                    (state, None, turn.map(Exchange::at_its_close))
                }
            }
            Err(ground) => {
                if !mark.withdrawn {
                    open.push(place);
                }
                (State::Refused, Some(ground), None)
            }
        };
        judged.push(Judged {
            state,
            at: *at,
            mark: serde_json::from_str(line.trim()).expect("a mark's line is JSON"),
            reason: ground.as_ref().map(|ground| ground.reason),
            why: ground.map(|ground| ground.why),
            exchange,
        });
    }
    judged
}
