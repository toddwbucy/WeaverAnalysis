//! conforms: analysis-a-game-is-read-from-its-messages
//!
//! One game of HeroBench, read from the messages the agent was sent, per
//! `weaver-analysis-Spec` section 18 as of 2026-12-30: the board as the agent
//! was told it, message by message. **It is the one file here that knows a
//! benchmark**, and nothing else reads it.
//!
//! **What is given is what a message says and nothing beside it.** The verb
//! holds no map, so a tile it does not name is one the agent was not told of.
//! A message is read whole or not at all: one line that is of no form makes it
//! no message of the game. **No reply is read for its action**, since that
//! rule is the driver's and a second copy could come to differ from it. What
//! an action came to is in the message after it.

use std::collections::HashSet;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::branch::{Gathered, branch};
use crate::chat::{self, Exchange};
use crate::input::BreakEntry;
use crate::lineage::RUN_PLAYS_ON;
use crate::refusal::Refusal;
use crate::turns::TurnKind;

/// No message of the run is the game's.
pub const NO_GAME: &str = "no_game";

/// The fixed lines at the end of each message, which say how to reply. Between
/// the second and the third stand two lines of an example, whose words are
/// free. **The digest of the fixed lines is the form's name**: a driver that
/// changes one of them writes another form, which is not read until it is
/// taught here.
const HOW: [&str; 11] = [
    "Reply in exactly two lines. Line 1: your reason, in one sentence. Line 2: the word Action: \
     and then your action, and nothing after it.",
    "A whole reply looks like this:",
    "The actions, of which you take one:",
    "move X Y (you go to the tile X,Y. X and Y are the place itself and not the way there. It \
     must be next to your tile: its x differs from yours by at most 1, and its y too)",
    "gather N (N times, what is on your tile)",
    "craft CODE N",
    "buy CODE N",
    "equip SLOT CODE",
    "unequip SLOT",
    "fight (the monster on your tile)",
    "done (only when the task is done)",
];

/// A name and its number, `["copper", 3]` on the line.
type Counted = (String, i64);
/// A tile and what is on it, nothing where the message says that nothing is.
type Place = (i64, i64, Option<String>);

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Goal {
    /// `craft` or `fight`.
    #[serde(rename = "do")]
    pub act: &'static str,
    pub what: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recipe {
    pub what: String,
    pub needs: Vec<Counted>,
    pub workshop: String,
    pub level: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Resource {
    pub what: String,
    pub skill: String,
    pub level: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub what: String,
    #[serde(rename = "type")]
    pub sort: String,
    pub level: i64,
    pub effects: Vec<Counted>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Monster {
    pub what: String,
    pub health: i64,
    pub attack: Vec<Counted>,
    pub resist: Vec<Counted>,
    pub gives: Vec<String>,
}

/// What a message says of the task. It stands in each message and is the same
/// for as long as the game is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Task {
    pub goal: Goal,
    pub places: Vec<Place>,
    pub recipes: Vec<Recipe>,
    pub gathered: Vec<Resource>,
    pub bought: Vec<String>,
    pub items: Vec<Item>,
    pub monsters: Vec<Monster>,
}

/// What a message says of the character. **An absent member was not told**: the
/// driver leaves out what it wears and how it fights where the task has no
/// fight.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stands {
    pub at: (i64, i64),
    pub health: i64,
    pub bag: Vec<Counted>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worn: Option<Vec<(String, String)>>,
    /// The slots with nothing in them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attack: Option<Vec<Counted>>,
    /// In percent, as `resist` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bonus: Option<Vec<Counted>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resist: Option<Vec<Counted>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub levels: Option<Vec<Counted>>,
}

/// What the message says of the last action.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Last {
    /// `new`, `taken`, `refused`, `lost_fight` or `nothing_done`.
    pub what: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// On `nothing_done`, a fixed word. On `refused`, the game's own words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// How many actions the reply held, where it held more than one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<i64>,
}

/// A line that is being read, a piece at a time from its start. **A copy keeps
/// the place**, so a form that does not fit leaves the line as it was.
#[derive(Clone, Copy)]
struct Rest<'a>(&'a str);

impl<'a> Rest<'a> {
    fn eat(&mut self, piece: &str) -> Option<()> {
        self.0 = self.0.strip_prefix(piece)?;
        Some(())
    }

    fn take(&mut self, len: usize) -> &'a str {
        let (taken, rest) = self.0.split_at(len);
        self.0 = rest;
        taken
    }

    fn number(&mut self) -> Option<i64> {
        let digits = self.0.strip_prefix('-').unwrap_or(self.0);
        let count = digits.bytes().take_while(u8::is_ascii_digit).count();
        let len = self.0.len() - digits.len() + count;
        self.take(len).parse().ok()
    }

    /// A name as the game spells one: a small letter, then those, digits and `_`.
    fn code(&mut self) -> Option<String> {
        let of = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_';
        let len = self.0.bytes().take_while(|b| of(b)).count();
        let code = self.take(len);
        code.starts_with(|c: char| c.is_ascii_lowercase())
            .then(|| code.to_owned())
    }

    /// One or more, with the piece between each two. **The piece may also stand
    /// after the last**, as the start of what follows, and is then left there.
    fn many<T>(&mut self, between: &str, one: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let mut held = vec![one(self)?];
        loop {
            let mut next = *self;
            let Some(more) = next.eat(between).and_then(|()| one(&mut next)) else {
                return Some(held);
            };
            held.push(more);
            *self = next;
        }
    }

    fn counted(&mut self) -> Option<Counted> {
        let code = self.code()?;
        self.eat(" ")?;
        Some((code, self.number()?))
    }

    /// Numbers by name, or `none` where each is 0.
    fn numbers(&mut self) -> Option<Vec<Counted>> {
        if self.eat("none").is_some() {
            return Some(Vec::new());
        }
        self.many(", ", Self::counted)
    }

    fn end<T>(self, whole: T) -> Option<T> {
        self.0.is_empty().then_some(whole)
    }
}

/// `You are at ...`, the tile and what is on it with the rest of the line.
fn stands(line: &str) -> Option<(Stands, Option<String>)> {
    let mut rest = Rest(line);
    rest.eat("You are at ")?;
    let x = rest.number()?;
    rest.eat(",")?;
    let at = (x, rest.number()?);
    rest.eat(". ")?;
    let on = if rest.eat("Nothing is on this tile").is_some() {
        None
    } else {
        rest.eat("On this tile: ")?;
        Some(if rest.eat("the Grand Exchange").is_some() {
            "Grand Exchange".to_owned()
        } else if rest.eat("the ").is_some() {
            let craft = rest.code()?;
            rest.eat(" workshop")?;
            format!("{craft} workshop")
        } else {
            rest.code()?
        })
    };
    rest.eat(". Health ")?;
    let health = rest.number()?;
    rest.eat(". You hold: ")?;
    let bag = if rest.0 == "nothing." {
        Vec::new()
    } else {
        rest.many(", ", Rest::counted)?
    };
    rest.eat("nothing.").or_else(|| rest.eat("."))?;
    let stands = Stands {
        at,
        health,
        bag,
        worn: None,
        empty: None,
        attack: None,
        bonus: None,
        resist: None,
        levels: None,
    };
    rest.end((stands, on))
}

type Wears = (Vec<(String, String)>, Vec<String>);

/// What is worn, and the slots that are empty.
fn wears(line: &str) -> Option<Wears> {
    let mut rest = Rest(line);
    rest.eat("You wear: ")?;
    let worn = if rest.0.starts_with("nothing.") {
        rest.eat("nothing")?;
        Vec::new()
    } else {
        rest.many(", ", |rest| {
            let slot = rest.code()?;
            rest.eat(" ")?;
            Some((slot, rest.code()?))
        })?
    };
    let empty = match rest.eat(". Empty: ") {
        Some(()) => rest.many(", ", Rest::code)?,
        None => Vec::new(),
    };
    rest.eat(".")?;
    rest.end((worn, empty))
}

fn fights(line: &str) -> Option<[Vec<Counted>; 3]> {
    let mut rest = Rest(line);
    rest.eat("You attack with ")?;
    let attack = rest.numbers()?;
    rest.eat(". Your damage bonus in percent: ")?;
    let bonus = rest.numbers()?;
    rest.eat(". You resist in percent: ")?;
    let resist = rest.numbers()?;
    rest.eat(".")?;
    rest.end([attack, bonus, resist])
}

fn goal(line: &str) -> Option<Goal> {
    let mut rest = Rest(line);
    rest.eat("Your task: ")?;
    let act = match rest.eat("craft 1 ") {
        Some(()) => "craft",
        None => {
            rest.eat("win a fight against 1 ")?;
            "fight"
        }
    };
    let what = rest.code()?;
    rest.eat(".")?;
    rest.end(Goal { act, what })
}

fn monster(line: &str) -> Option<Monster> {
    let mut rest = Rest(line);
    let what = rest.code()?;
    rest.eat(": health ")?;
    let health = rest.number()?;
    rest.eat(", attacks with ")?;
    let attack = rest.numbers()?;
    rest.eat(", resists in percent ")?;
    let resist = rest.numbers()?;
    rest.eat(". If you win, it gives ")?;
    let gives = match rest.eat("nothing") {
        Some(()) => Vec::new(),
        None => rest.many(", ", |rest| {
            rest.eat("1 ")?;
            rest.code()
        })?,
    };
    rest.eat(".")?;
    rest.end(Monster {
        what,
        health,
        attack,
        resist,
        gives,
    })
}

fn recipe(line: &str) -> Option<Recipe> {
    let mut rest = Rest(line);
    rest.eat("1 ")?;
    let what = rest.code()?;
    rest.eat(" needs ")?;
    let needs = rest.many(" and ", |rest| {
        let count = rest.number()?;
        rest.eat(" ")?;
        Some((rest.code()?, count))
    })?;
    rest.eat(", made at the ")?;
    let workshop = rest.code()?;
    rest.eat(" workshop, level ")?;
    let level = rest.number()?;
    rest.eat(".")?;
    rest.end(Recipe {
        what,
        needs,
        workshop,
        level,
    })
}

fn resource(line: &str) -> Option<Resource> {
    let mut rest = Rest(line);
    let what = rest.code()?;
    rest.eat(" is gathered, ")?;
    let skill = rest.code()?;
    rest.eat(" level ")?;
    let level = rest.number()?;
    rest.eat(".")?;
    rest.end(Resource { what, skill, level })
}

fn bought(line: &str) -> Option<String> {
    let mut rest = Rest(line);
    let what = rest.code()?;
    rest.eat(" is bought at the Grand Exchange.")?;
    rest.end(what)
}

fn item(line: &str) -> Option<Item> {
    let mut rest = Rest(line);
    let what = rest.code()?;
    rest.eat(" is a ")?;
    let sort = rest.code()?;
    rest.eat(" from level ")?;
    let level = rest.number()?;
    rest.eat(" on, with ")?;
    let effects = rest.many(", ", Rest::counted)?;
    rest.eat(".")?;
    rest.end(Item {
        what,
        sort,
        level,
        effects,
    })
}

fn levels(line: &str) -> Option<Vec<Counted>> {
    let mut rest = Rest(line);
    rest.eat("Your levels: ")?;
    let levels = rest.many(", ", Rest::counted)?;
    rest.eat(".")?;
    rest.end(levels)
}

fn places(line: &str) -> Option<Vec<Place>> {
    let mut rest = Rest(line);
    rest.eat("Places: ")?;
    let places = rest.many(". ", |rest| {
        let what = if rest.eat("Grand Exchange").is_some() {
            "Grand Exchange".to_owned()
        } else {
            let code = rest.code()?;
            match rest.eat(" workshop") {
                Some(()) => format!("{code} workshop"),
                None => code,
            }
        };
        rest.eat(" at ")?;
        let x = rest.number()?;
        rest.eat(",")?;
        Some((x, rest.number()?, Some(what)))
    })?;
    rest.eat(".")?;
    rest.end(places)
}

fn last(line: &str) -> Option<Last> {
    let of = |what, action: Option<&str>, why: Option<&str>| Last {
        what,
        action: action.map(str::to_owned),
        why: why.map(str::to_owned),
        actions: None,
    };
    let nothing = |why| Some(of("nothing_done", None, Some(why)));
    match line {
        "A new game. Nothing is done yet." => return Some(of("new", None, None)),
        "Your last reply held no action after the word Action:, so nothing was done." => {
            return nothing("no_action");
        }
        "Your last reply held the word Action: with no action after it on its line, so nothing \
         was done." => return nothing("no_action_after_the_word"),
        "Your last reply was cut off, so nothing was done." => return nothing("cut_off"),
        "Your last turn ended without its reply, so nothing was done." => {
            return nothing("stopped");
        }
        "You gave no reply, so nothing was done." => return nothing("no_reply"),
        _ => {}
    }
    let mut rest = Rest(line);
    if rest.eat("You asked for more than ").is_some() {
        rest.number()?;
        rest.eat(" at once, so nothing was done.")?;
        return rest.end(nothing("too_many_at_once")?);
    }
    if rest.eat("Your last reply held ").is_some() {
        let actions = rest.number()?;
        rest.eat(" actions, so nothing was done.")?;
        let mut held = nothing("more_than_one_action")?;
        held.actions = Some(actions);
        return rest.end(held);
    }
    rest.eat("You did: ")?;
    // No action holds a stop, and the game's own words may.
    let (action, came) = rest.0.split_once(". ")?;
    let word = action.split(' ').next()?;
    if ![
        "move", "gather", "craft", "buy", "equip", "unequip", "fight",
    ]
    .contains(&word)
    {
        return None;
    }
    match came {
        "It worked." => Some(of("taken", Some(action), None)),
        "You lost the fight and stand at the start again." => {
            Some(of("lost_fight", Some(action), None))
        }
        _ => {
            let why = came.strip_prefix("The game refused it: ")?;
            Some(of("refused", Some(action), Some(why)))
        }
    }
}

/// The closing message, one line: the last action, and whether the task is done.
fn closing(text: &str) -> Option<(Last, bool)> {
    let text = text.strip_suffix(" The game is over, and no action is needed.")?;
    let (said, reached) = match text.strip_suffix(" The task is done.") {
        Some(said) => (said, true),
        None => (text.strip_suffix(" The task is not done.")?, false),
    };
    (!said.contains('\n')).then_some(())?;
    Some((last(said)?, reached))
}

/// One message of the game, read whole.
struct Message {
    last: Last,
    stands: Stands,
    on: Option<String>,
    task: Task,
}

/// The lines before the fixed ones, where the fixed ones are all there and in
/// their order, with the two lines of the example among them.
fn told(text: &str) -> Option<Vec<&str>> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let how = lines.split_off(lines.iter().position(|line| *line == HOW[0])?);
    let fits = how.len() == HOW.len() + 2
        && how[..2] == HOW[..2]
        && how[3].starts_with("Action: ")
        && how[4..] == HOW[2..];
    fits.then_some(lines)
}

/// **Every line is of one of the forms, and each stands in its place.** The
/// driver writes them in one order, so a line that a person added in the words
/// of a form is found by where it stands.
fn message(text: &str) -> Option<Message> {
    let mut lines = told(text)?.into_iter().peekable();
    let last = last(lines.next()?)?;
    let (mut stands, on) = stands(lines.next()?)?;
    if let Some((worn, empty)) = lines.peek().and_then(|line| wears(line)) {
        (stands.worn, stands.empty) = (Some(worn), Some(empty));
        lines.next();
    }
    if let Some([attack, bonus, resist]) = lines.peek().and_then(|line| fights(line)) {
        stands.attack = Some(attack);
        stands.bonus = Some(bonus);
        stands.resist = Some(resist);
        lines.next();
    }
    let mut task = Task {
        goal: goal(lines.next()?)?,
        places: Vec::new(),
        recipes: Vec::new(),
        gathered: Vec::new(),
        bought: Vec::new(),
        items: Vec::new(),
        monsters: Vec::new(),
    };
    while let Some(one) = lines.peek().and_then(|line| monster(line)) {
        task.monsters.push(one);
        lines.next();
    }
    while let Some(line) = lines.peek() {
        if let Some(one) = recipe(line) {
            task.recipes.push(one);
        } else if let Some(one) = resource(line) {
            task.gathered.push(one);
        } else if let Some(one) = bought(line) {
            task.bought.push(one);
        } else if let Some(one) = item(line) {
            task.items.push(one);
        } else {
            break;
        }
        lines.next();
    }
    if let Some(held) = lines.peek().and_then(|line| levels(line)) {
        stands.levels = Some(held);
        lines.next();
    }
    task.places = places(lines.next()?)?;
    lines.next().is_none().then_some(Message {
        last,
        stands,
        on,
        task,
    })
}

/// **A message that a person changed for a play-on**, read against the one that
/// stood there: every line of the state stands as it stood and in its order,
/// and what is beside them is given apart, **also where it has the words of a
/// fact**. The driver plays on with no other, so one that differs in a fact is
/// not read.
fn beside(read: Message, old: &str, new: &str) -> Option<(Message, Vec<String>)> {
    let mut facts = told(old)?.into_iter().peekable();
    // The lines after the facts, the example's two among them.
    let mut how: Vec<&str> = old.split('\n').skip(facts.len()).collect();
    let mut added: Vec<&str> = new.split('\n').collect();
    added.retain(|line| facts.next_if_eq(line).is_none());
    // **Each of them is taken once**, so one that a person wrote a second time
    // is theirs. From the end, since the block stands there.
    added.reverse();
    added.retain(|line| match how.iter().rposition(|held| held == line) {
        Some(at) => {
            how.remove(at);
            false
        }
        None => true,
    });
    added.reverse();
    let stands = HOW
        .iter()
        .all(|line| new.split('\n').any(|held| held == *line));
    let added = added.into_iter().map(str::to_owned).collect();
    (facts.next().is_none() && stands).then_some((read, added))
}

/// Where a line stands in the record: `run` and `turn` as `chat` spells them.
/// Of what landed in no turn there is no `turn`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct At {
    pub run: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
}

/// A tile that the agent was told of, `[x, y, what, how]` on the line.
type Seen = (i64, i64, Option<String>, &'static str);

/// One line of the reading.
#[derive(Debug, Serialize)]
#[serde(tag = "line", rename_all = "snake_case")]
pub enum Line {
    Game {
        #[serde(flatten)]
        at: At,
        form: String,
        #[serde(flatten)]
        task: Task,
    },
    State {
        #[serde(flatten)]
        at: At,
        /// Whether the turn has its answer. Absent where the record does not say.
        #[serde(skip_serializing_if = "Option::is_none")]
        answered: Option<bool>,
        /// The reply is there, and no message yet says what came of it.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        waits: bool,
        last: Last,
        #[serde(flatten)]
        stands: Box<Stands>,
        /// The tiles that no answered turn before this one was told of.
        seen: Vec<Seen>,
        /// The lines that a person put into the message.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        beside: Vec<String>,
    },
    /// The agent's context was emptied.
    Flush {
        #[serde(flatten)]
        at: At,
    },
    /// A turn whose message is none of the game's, or is not in the record.
    Other {
        #[serde(flatten)]
        at: At,
    },
    End {
        #[serde(flatten)]
        at: At,
        reached: bool,
        last: Last,
    },
    /// The copy lost lines here, so a message may be missing.
    Break {
        #[serde(flatten)]
        at: At,
        #[serde(rename = "break")]
        said: BreakEntry,
    },
}

/// The game, line by line.
#[derive(Default)]
struct Game {
    lines: Vec<Line>,
    task: Option<Task>,
    /// What an answered turn was told of.
    known: HashSet<Place>,
}

impl Game {
    fn turn(&mut self, held: &Exchange, old: Option<&str>) {
        if held.turn_kind == Some(TurnKind::WindDown) {
            return;
        }
        let at = At {
            run: held.run.clone(),
            turn: Some(held.turn.clone()),
        };
        let flushed = held
            .steps
            .iter()
            .filter(|step| step.kind == "flush")
            .count();
        // One before the message took nothing of it away.
        let seated = held.steps.iter().take_while(|s| s.kind != "message.user");
        let before = seated.filter(|step| step.kind == "flush").count();
        let user = held.steps.iter().any(|step| step.kind == "message.user");
        let before = if user { before } else { 0 };
        self.flushes(&at, before);
        self.message(held, at.clone(), old);
        self.flushes(&at, flushed - before);
    }

    fn flushes(&mut self, at: &At, count: usize) {
        for _ in 0..count {
            self.lines.push(Line::Flush { at: at.clone() });
        }
    }

    fn message(&mut self, held: &Exchange, at: At, old: Option<&str>) {
        let text = held.request.as_deref();
        let text: Option<String> = text.and_then(|text| serde_json::from_str(text.get()).ok());
        let Some(text) = text else {
            return self.lines.push(Line::Other { at });
        };
        let old = old.and_then(|old| Some((message(old)?, old)));
        // A closing message in the place of a state has none of its facts, so
        // it is a person's and ends no game.
        if old.is_none()
            && let Some((last, reached)) = closing(&text)
        {
            return self.lines.push(Line::End { at, reached, last });
        }
        let read = match old {
            Some((read, old)) => beside(read, old, &text),
            None => message(&text).map(|read| (read, Vec::new())),
        };
        let Some((read, beside)) = read else {
            return self.lines.push(Line::Other { at });
        };
        if self.task.as_ref() != Some(&read.task) {
            self.lines.push(Line::Game {
                at: at.clone(),
                form: format!("{:x}", Sha256::digest(HOW.join("\n"))),
                task: read.task.clone(),
            });
        }
        let answered = held.answer.as_ref().map(|answer| answer.by != "none");
        let here = (read.stands.at.0, read.stands.at.1, read.on);
        let named = read.task.places.iter().map(|place| (place, "named"));
        let mut seen: Vec<Seen> = Vec::new();
        for (place, how) in named.chain([(&here, "stood")]) {
            let (x, y, what) = place.clone();
            let again = seen.iter().any(|(a, b, c, _)| (*a, *b, c) == (x, y, &what));
            if !again && !self.known.contains(place) {
                seen.push((x, y, what, how));
            }
        }
        if answered == Some(true) {
            let told = seen.iter().map(|(x, y, what, _)| (*x, *y, what.clone()));
            self.known.extend(told);
        }
        self.task = Some(read.task);
        self.lines.push(Line::State {
            at,
            answered,
            waits: false,
            last: read.last,
            stands: Box::new(read.stands),
            seen,
            beside,
        });
    }

    fn line(&mut self, line: chat::Line, old: Option<&str>) {
        match line {
            chat::Line::Exchange(held) => self.turn(&held, old),
            chat::Line::Between { run, step, .. } if step.kind == "flush" => {
                self.lines.push(Line::Flush {
                    at: At { run, turn: None },
                });
            }
            chat::Line::Break { run, said } => self.lines.push(Line::Break {
                at: At { run, turn: None },
                said,
            }),
            _ => {}
        }
    }
}

/// What was read, and the runs it was read of.
pub struct Read {
    pub lines: Vec<Line>,
    pub runs: Vec<String>,
}

/// **The game of one run.** One that plays on from a turn of another holds the
/// messages after its cut alone, so those before it come from the other, and
/// both runs are given.
pub fn read(lines: Vec<chat::Line>, gathered: Gathered, run: &str) -> Result<Read, Refusal> {
    let from = |run: &str| {
        lines.iter().find_map(|line| match line {
            chat::Line::Run {
                run: held,
                built_from,
                ..
            } if held == run => Some(built_from.is_some()),
            _ => None,
        })
    };
    let mut game = Game::default();
    let mut runs = vec![run.to_owned()];
    match from(run) {
        None => {
            let why = format!("the records hold no run {run}");
            return Err(Refusal::of("run_not_held", why));
        }
        Some(false) => {
            for line in lines.into_iter().filter(|line| line.run() == run) {
                game.line(line, None);
            }
        }
        Some(true) => {
            let (cut, both) = branch(lines, gathered, run)?;
            runs.insert(0, cut.from.run.clone());
            let again = both.iter().any(|line| {
                matches!(line, chat::Line::Run { run, built_from: Some(_), .. }
                    if *run == cut.from.run)
            });
            if again {
                let why = format!(
                    "run {run} plays on from run {}, which plays on from another itself",
                    cut.from.run
                );
                return Err(Refusal::of(RUN_PLAYS_ON, why));
            }
            let request = |next: Option<&crate::branch::Next>| {
                serde_json::from_str::<String>(next?.request.as_ref()?.get()).ok()
            };
            let old = request(cut.changed.first.as_ref());
            let new = cut.changed.second.as_ref().map(|next| next.turn.clone());
            let (mut shared, last) = (true, cut.shared.last());
            for line in both {
                if line.run() == run {
                    let changed = matches!(&line, chat::Line::Exchange(held)
                        if new.as_ref() == Some(&held.turn));
                    game.line(line, old.as_deref().filter(|_| changed));
                } else if shared {
                    shared = !matches!(&line, chat::Line::Exchange(held)
                        if last == Some(&held.turn));
                    game.line(line, None);
                }
            }
        }
    }
    let mut lines = game.lines;
    let Some(first) = lines.iter().position(|l| matches!(l, Line::Game { .. })) else {
        let why = format!("no message of run {run} is one of a game that this program can read");
        return Err(Refusal::of(NO_GAME, why));
    };
    lines[..=first].rotate_right(1);
    let newest = lines.iter_mut().rev().find_map(|line| match line {
        Line::State {
            answered, waits, ..
        } => Some(Some((*answered, waits))),
        Line::End { .. } => Some(None),
        _ => None,
    });
    if let Some(Some((answered, waits))) = newest {
        *waits = answered == Some(true);
    }
    Ok(Read { lines, runs })
}
