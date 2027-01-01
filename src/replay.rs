//! conforms: analysis-a-replay-is-planned-before-it-is-run
//! conforms: analysis-a-context-not-told-is-refused
//!
//! What a replay of one run up to one turn is fed, and whether it can work,
//! per `weaver-analysis-Spec` section 15. The replay itself is WeaverAgent's:
//! this module starts nothing, and says beforehand what that pass would
//! refuse of the record.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::lineage::can_go_back;
use crate::lost::is_loss;
use crate::project::{cut_run, cut_through, distill};
use crate::record::{Event, value_at};
use crate::refusal::Refusal;
use crate::selection::{Election, Mode};

/// The largest answer WeaverAgent's state member gives a replay, its newline
/// among the bytes. **This is the one place it stands**: it is the member's
/// `REPLAY_ANSWER_BOUND`, and moves here when it moves there.
pub const ANSWER_BOUND: usize = 16 * 1024 * 1024;

/// What the answer holds around its events, and between two of them a comma.
const AROUND: usize = r#"{"answer":{"replay":{"events":[]}}}"#.len() + 1;

/// Why a replay cannot work, per `weaver-analysis-web-contract` section 2.8: a
/// fixed word for a page, and the sentence. **What a page can act on is a
/// member and never in the sentence alone.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub reason: &'static str,
    pub why: String,
    /// Every run that holds a part of the prompt and is not among the records.
    pub runs_not_held: Vec<String>,
    /// The last turn whose replay is inside the bound, where one is.
    pub last_turn: Option<String>,
}

impl Refused {
    pub fn of(reason: &'static str, why: String) -> Self {
        Self {
            reason,
            why,
            runs_not_held: Vec::new(),
            last_turn: None,
        }
    }
}

/// A ground that has its word already keeps it.
impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Self {
        Self::of(refusal.reason, refusal.why)
    }
}

/// A ground with no word of its own: something in the record that WeaverAgent's
/// replay refuses.
impl From<String> for Refused {
    fn from(why: String) -> Self {
        Self::of("not_replayable", why)
    }
}

impl From<&str> for Refused {
    fn from(why: &str) -> Self {
        why.to_owned().into()
    }
}

/// The events a replay of `run` through `turn` is fed: the prompt the run
/// opened under where an earlier run holds it, and the run's own events
/// through the turn's close. **Nothing else of another run is among them**,
/// since the replay refuses it.
///
/// **The fault that says state was lost is fed with the turn it follows**: the
/// harness writes it after that turn's close, and a flush in the turn owes no
/// recall by it, so a cut at the close alone would be refused.
pub fn fed<'a>(events: &'a [Event], run: &str, turn: u64) -> Result<Vec<&'a Event>, Refused> {
    can_go_back(events, run)?;
    let through = cut_through(events, run, turn).map_err(|why| why.to_string())?;
    let own: Vec<&Event> = through
        .iter()
        .filter(|event| event.envelope.run == run)
        .collect();
    let mut fed = prompt(events, &own, run)?;
    fed.extend(own);
    let key = format!("t-{turn}");
    let follows = events[through.len()..]
        .iter()
        .filter(|event| event.envelope.run == run)
        .take_while(|event| event.envelope.turn.as_ref().is_none_or(|turn| *turn == key))
        .find(|event| is_loss(&event.envelope.kind, event.payload.as_deref()));
    fed.extend(follows);
    context_known(&fed)?;
    Ok(fed)
}

/// The events a replay of the whole of `run` is fed: its prompt, as [`fed`]
/// finds it, and every event of its own.
pub fn fed_whole<'a>(events: &'a [Event], run: &str) -> Result<Vec<&'a Event>, Refused> {
    can_go_back(events, run)?;
    let through = cut_run(events, run).map_err(|why| why.to_string())?;
    let own: Vec<&Event> = through
        .iter()
        .filter(|event| event.envelope.run == run)
        .collect();
    let mut fed = prompt(events, &own, run)?;
    fed.extend(own);
    context_known(&fed)?;
    Ok(fed)
}

/// The model's context was emptied, and the record does not say what it was
/// shown after that.
pub const CONTEXT_NOT_KNOWN: &str = "context_not_known";

/// The run asked a further model, and WeaverAgent replays no agent that has one.
pub const FURTHER_MODEL: &str = "further_model";

/// A fork that stands open in the run it was taken beside.
#[derive(Debug, Default)]
struct Fork {
    sequence: String,
    /// The run had asked the model before it, so its context held something.
    asked: bool,
    /// A `flush` stands behind its `fork.opened`.
    flushed: bool,
}

/// **Whether a run's record says what its model was shown**, followed line by
/// line, as of 2026-12-31 for `replay-plan`, `preload --diagnostic` and `chat`
/// alike. Two things take it away:
///
/// - **a flush that no recall follows** before the next ask, where the run
///   records recalls and is not `independent`. **Where the record holds the
///   loop's asks, a flush owes a recall only if the loop asked for one after
///   it**, as of 2027-01-01 and as WeaverAgent's replay reads it: one that
///   asked for none put nothing back. An ask stands till its recall, past a
///   second flush too, as there;
/// - **a fork that took the context and says no flush** (`weaver-trace-Spec`
///   section 3). A replay feeds the turns after it onto the context from before
///   it, which is gone. **None is owed** where the fork's `outcome` is
///   `context_kept`, or where the run had asked nothing before it. A run that
///   ended with its fork asks nothing after it, so nothing is judged of it.
///
/// **It knows of a further model too**, as of 2027-01-01. A replay is not fed
/// those lines, so WeaverAgent, which refuses them, would never meet one.
#[derive(Debug, Default)]
pub struct Context {
    independent: bool,
    recalls: bool,
    state_lost: bool,
    /// The turn the record named last, one that asked the model nothing too.
    named: Option<String>,
    asked: bool,
    /// A flush no recall has followed yet, and the first a request met.
    flushed: Option<String>,
    unrecalled: Option<(String, String)>,
    /// The record holds the loop's asks, and they say what a flush owes.
    asks: bool,
    /// The loop asked for a recall after the flush that stands open, and the
    /// first such flush a request met.
    recall_asked: bool,
    unanswered: Option<(String, String)>,
    /// The first line of a further model, by its kind and its sequence.
    further: Option<(String, String)>,
    fork: Option<Fork>,
    /// The fork that emptied the context and said no flush, and the first turn
    /// that asked after it.
    emptied: Option<String>,
    unsaid: Option<(String, String)>,
}

impl Context {
    pub fn observe(
        &mut self,
        kind: &str,
        turn: Option<&str>,
        sequence: &str,
        payload: Option<&RawValue>,
    ) {
        if let Some(turn) = turn {
            self.named = Some(turn.to_owned());
        }
        let word = |path: &str| -> Option<String> {
            serde_json::from_str(value_at(payload?, path)?.get()).ok()
        };
        match kind {
            "load" => {
                self.independent = word("turn_context").is_some_and(|word| word == "independent");
            }
            "model.request" => {
                let turn = turn.unwrap_or_default();
                if let Some(flush) = self.flushed.take() {
                    let owed = (flush, turn.to_owned());
                    if std::mem::take(&mut self.recall_asked) {
                        self.unanswered.get_or_insert_with(|| owed.clone());
                    }
                    self.unrecalled.get_or_insert(owed);
                }
                // One that asks inside an open fork was written by no agent we
                // know, and says as little.
                let open = self
                    .fork
                    .as_ref()
                    .filter(|fork| fork.asked && !fork.flushed);
                let open = open.map(|fork| fork.sequence.clone());
                if let Some(fork) = self.emptied.clone().or(open) {
                    self.unsaid.get_or_insert_with(|| (fork, turn.to_owned()));
                }
                self.asked = true;
            }
            "flush" => {
                if !self.state_lost {
                    self.flushed = Some(sequence.to_owned());
                }
                // A fork that follows with no turn between them has nothing to
                // empty, and may say no flush.
                self.asked = false;
                if let Some(fork) = &mut self.fork {
                    fork.flushed = true;
                }
            }
            "loop.ask" => {
                self.asks = true;
                self.recall_asked |=
                    self.flushed.is_some() && word("ask").is_some_and(|ask| ask == "recall");
            }
            "recall" => {
                self.recalls = true;
                if word("ask.verb").is_some_and(|verb| verb == "recall") {
                    self.flushed = None;
                    self.recall_asked = false;
                }
            }
            "consult.request" | "consult.output" => {
                self.further
                    .get_or_insert_with(|| (kind.to_owned(), sequence.to_owned()));
            }
            "fork.opened" => {
                self.fork = Some(Fork {
                    sequence: sequence.to_owned(),
                    asked: self.asked,
                    flushed: false,
                });
            }
            "fork.closed" => {
                let kept = word("outcome.kind").is_some_and(|word| word == "context_kept");
                let fork = self.fork.take();
                let owed = fork.map_or(self.asked, |fork| fork.asked && !fork.flushed);
                if owed && !kept {
                    self.emptied.get_or_insert_with(|| sequence.to_owned());
                }
            }
            // **A state that was lost answers no recall**, so a flush owes none
            // in the turn the fault follows, nor after it. One in an earlier
            // turn still does, where the turn that met the loss asked nothing
            // too. The replay reads which turn that was off the `turn.closed`
            // that crosses for each.
            "fault" if is_loss(kind, payload) => {
                self.state_lost = true;
                self.flushed = None;
                for owed in [&mut self.unrecalled, &mut self.unanswered] {
                    if owed.as_ref().map(|(_, turn)| turn) == self.named.as_ref() {
                        *owed = None;
                    }
                }
            }
            _ => {}
        }
    }

    /// The turn the record named last.
    pub fn named(&self) -> Option<&str> {
        self.named.as_deref()
    }

    /// Why no replay goes up to here, by its word and in a sentence.
    pub fn refused(&self) -> Option<(&'static str, String)> {
        if let Some((kind, at)) = &self.further {
            let why = format!(
                "the run holds a {kind} at sequence {at}, and an agent that asks a further model \
                 is not replayed yet"
            );
            return Some((FURTHER_MODEL, why));
        }
        self.not_known().map(|why| (CONTEXT_NOT_KNOWN, why))
    }

    /// Why what the model was shown up to here is not known, where it is not.
    fn not_known(&self) -> Option<String> {
        if let Some((fork, turn)) = &self.unsaid {
            return Some(format!(
                "the fork at sequence {fork} took the model's context and no flush says so, and \
                 turn {turn} asked after it, so the record does not say what that turn was shown"
            ));
        }
        let owed = if self.asks {
            &self.unanswered
        } else {
            &self.unrecalled
        };
        let (flush, turn) = owed.as_ref()?;
        (self.recalls && !self.independent).then(|| {
            format!(
                "the context was emptied at sequence {flush} and turn {turn} asked with no \
                 recall between them, so the record does not say what that turn was shown"
            )
        })
    }
}

/// Refuses events of one run of which the record does not say what the model
/// was shown, and those of one that asked a further model.
pub fn context_known(fed: &[&Event]) -> Result<(), Refused> {
    let mut context = Context::default();
    for event in fed {
        let of = &event.envelope;
        let turn = of.turn.as_deref();
        context.observe(&of.kind, turn, &of.sequence, event.payload.as_deref());
    }
    match context.refused() {
        Some((reason, why)) => Err(Refused::of(reason, why)),
        None => Ok(()),
    }
}

fn member(event: &Event, path: &str) -> Option<Value> {
    let value = value_at(event.payload.as_deref()?, path)?;
    serde_json::from_str(value.get()).ok()
}

fn is_prompt(event: &Event) -> bool {
    event.envelope.kind == "message.system" && event.envelope.turn.is_none()
}

/// The prompt's events of other runs, named by the recall the run opened
/// with. **Every run that is not held is named at once**, so one ask more is
/// enough for the prompt.
fn prompt<'a>(
    events: &'a [Event],
    own: &[&'a Event],
    run: &str,
) -> Result<Vec<&'a Event>, Refused> {
    let Some(opened) = opening(own) else {
        return Ok(Vec::new());
    };
    let unknown = |why: String| Refused::of("prompt_not_known", why);
    let returned = member(opened, "returned");
    let mut prompt = Vec::new();
    let mut lacks: Option<Refused> = None;
    for named in returned.iter().filter_map(Value::as_array).flatten() {
        let of = |key: &str| named.get(key).and_then(Value::as_str);
        let (Some(from), Some(sequence)) = (of("run"), of("sequence")) else {
            return Err(unknown(format!(
                "run {run} opened on an event its recall does not name whole"
            )));
        };
        if from == run {
            continue;
        }
        let mut of_run = events
            .iter()
            .filter(|event| event.envelope.run == from)
            .peekable();
        if of_run.peek().is_none() {
            let lacks = lacks.get_or_insert_with(|| {
                Refused::of(
                    "prompt_run_not_held",
                    format!(
                        "run {run} opened under a prompt that run {from} holds at sequence \
                         {sequence}, and the records given do not hold it: give that run's \
                         record too"
                    ),
                )
            });
            if !lacks.runs_not_held.iter().any(|held| held == from) {
                lacks.runs_not_held.push(from.to_owned());
            }
            continue;
        }
        let found = of_run.find(|event| event.envelope.sequence == sequence && is_prompt(event));
        prompt.push(found.ok_or_else(|| {
            unknown(format!(
                "run {run} opened under a prompt that run {from} holds at sequence {sequence}, \
                 and that run's record holds no prompt there"
            ))
        })?);
    }
    lacks.map_or(Ok(prompt), Err)
}

/// The recall of the prompt the run opened under.
fn opening<'a>(own: &[&'a Event]) -> Option<&'a Event> {
    own.iter().copied().find(|event| {
        event.envelope.kind == "recall"
            && member(event, "ask.verb").is_some_and(|verb| verb == "identity")
    })
}

/// Whether the model was asked something in `turn`, the last of [`fed`]'s
/// events. **Its other lines do not count**: a look into the tables crosses, and
/// so does the message of an ask that was refused, and a replay ends before both.
pub fn asked(fed: &[&Event], turn: &str) -> Result<(), Refused> {
    let ask = |event: &&Event| {
        event.envelope.kind == "model.request" && event.envelope.turn.as_deref() == Some(turn)
    };
    if fed.iter().any(ask) {
        return Ok(());
    }
    Err(Refused::of(
        "not_asked",
        format!("turn {turn} asked the model for nothing, so there is nothing of it to replay"),
    ))
}

/// What a replay that can work holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fits {
    /// The turns it generates again, and their generations.
    pub turns: usize,
    pub generations: usize,
    /// The size of the answer the replay is fed by.
    pub bytes: usize,
}

/// Whether a replay of [`fed`]'s events under the name `destination` can
/// work, or the first reason it cannot. `bound` is [`ANSWER_BOUND`] but in a
/// test.
pub fn fits(fed: &[&Event], turn: &str, destination: &str, bound: usize) -> Result<Fits, Refused> {
    seated(fed).map_err(|why| Refused::of("prompt_not_known", why))?;
    let paired = pairs(fed)?;
    asked(fed, turn)?;
    let bytes = size(fed, &paired, turn, destination, bound)?;
    Ok(Fits {
        turns: paired.len(),
        generations: paired.values().sum(),
        bytes,
    })
}

/// The prompt held is the one the run says it opened under, by the digests
/// its recall names, read as WeaverAgent's replay reads them: **the prompt
/// held is that of the last run fed that holds one**, which is the one its
/// open seats. A recall that names no digest vouches for no prompt of another
/// run.
fn seated(fed: &[&Event]) -> Result<(), String> {
    let prompts = || fed.iter().filter(|event| is_prompt(event));
    let from = prompts().next_back().map(|event| &event.envelope.run);
    let named = opening(fed)
        .and_then(|recall| member(recall, "seated"))
        .and_then(|named| serde_json::from_value::<Vec<String>>(named).ok());
    let Some(named) = named else {
        let own = fed.last().map(|event| &event.envelope.run);
        return match from {
            Some(from) if Some(from) != own => Err(format!(
                "the run opened under a prompt that run {from} holds, and its record does not \
                 say by digest which, so the replay takes none of another run"
            )),
            _ => Ok(()),
        };
    };
    let held: Vec<String> = prompts()
        .filter(|event| Some(&event.envelope.run) == from)
        .map(|event| {
            let mut sha = Sha256::new();
            let content = member(event, "content");
            for block in content.iter().filter_map(Value::as_array).flatten() {
                if block["type"] == "text" {
                    sha.update(block["text"].as_str().unwrap_or_default());
                }
            }
            format!("{:x}", sha.finalize())
        })
        .collect();
    if named == held {
        Ok(())
    } else {
        Err("the prompt the records hold is not the one the run says it opened under".into())
    }
}

/// Whether a value is of the type WeaverAgent reads it as.
type Reads = fn(&Value) -> bool;

/// The members of a recorded `sampling` the replay feeds again, each with
/// whether it is of the type WeaverAgent reads it as.
const SAMPLING: [(&str, Reads); 6] = [
    ("temperature", Value::is_number),
    ("top_k", is_u32),
    ("top_p", Value::is_number),
    ("repetition_penalty", Value::is_number),
    ("repetition_window", is_u32),
    ("seed", Value::is_u64),
];

fn is_u32(value: &Value) -> bool {
    value.as_u64().is_some_and(|n| u32::try_from(n).is_ok())
}

fn is_tokens(value: &Value) -> bool {
    value.as_array().is_some_and(|all| all.iter().all(is_u32))
}

/// How many generations each turn holds, or the first thing in the run that
/// the replay's own grouping refuses (`replay.rs` of WeaverAgent's harness).
fn pairs(fed: &[&Event]) -> Result<BTreeMap<String, usize>, Refused> {
    let mut paired: BTreeMap<String, usize> = BTreeMap::new();
    let mut last: Option<&str> = None;
    // Every turn that asked, and those whose request has met no measurement
    // yet.
    let mut begun: BTreeSet<&str> = BTreeSet::new();
    let mut asked: BTreeSet<&str> = BTreeSet::new();
    for event in fed {
        let kind = event.envelope.kind.as_str();
        let turn = event.envelope.turn.as_deref();
        let needs = |paths: &[&str], fits: Reads| {
            let lacks = |path: &&&str| !member(event, path).is_some_and(|value| fits(&value));
            match paths.iter().find(lacks) {
                Some(path) => Err(format!(
                    "the {kind} at sequence {} holds no {path} that a replay can read",
                    event.envelope.sequence
                )),
                None => Ok(()),
            }
        };
        match kind {
            "model.request" => {
                let turn = turn.ok_or("a model.request names no turn")?;
                if asked.contains(turn) {
                    return Err(
                        format!("turn {turn} asks before its earlier ask was measured").into(),
                    );
                }
                if last != Some(turn) && begun.contains(turn) {
                    return Err(format!("turn {turn} goes on after another turn began").into());
                }
                needs(&["rendered", "template"], Value::is_string)?;
                // The replay reads the block whole before it reads the six.
                needs(&["sampling"], Value::is_object)?;
                for (name, fits) in SAMPLING {
                    needs(&[&format!("sampling.{name}")], fits)?;
                }
                last = Some(turn);
                begun.insert(turn);
                asked.insert(turn);
            }
            "model.measurement" => {
                let turn = turn.ok_or("a model.measurement names no turn")?;
                if !asked.remove(turn) {
                    return Err(format!("turn {turn} is measured with no ask before it").into());
                }
                needs(&["input_tokens"], is_tokens)?;
                // **An empty list is a generation that drew nothing**, which
                // the replay feeds again as it ran, with no draw.
                needs(&["output_tokens"], is_tokens)?;
                needs(&["model", "weights_hash"], Value::is_string)?;
                *paired.entry(turn.to_string()).or_default() += 1;
            }
            "flush" | "elision" => {
                if let Some(turn) = asked.first() {
                    return Err(format!("a {kind} falls inside a generation of turn {turn}").into());
                }
                if last != turn && turn.is_some_and(|turn| begun.contains(turn)) {
                    return Err(format!("a {kind} names a turn after another turn began").into());
                }
                needs(&["resident_before", "resident_after"], Value::is_u64)?;
                if kind == "elision" {
                    needs(&["from", "to"], Value::is_u64)?;
                }
            }
            "fault"
                if member(event, "case")
                    .is_some_and(|case| case == "identity_prefix_unrecorded") =>
            {
                return Err(Refused::of(
                    "prompt_not_known",
                    "the run did not record the prompt it opened under".into(),
                ));
            }
            _ => {}
        }
    }
    if let Some(turn) = asked.first() {
        return Err(format!("turn {turn} asks and was never measured").into());
    }
    Ok(paired)
}

/// The size of the answer, or the refusal of one past the bound, naming the
/// last turn that asked the model and whose own answer is inside it.
fn size(
    fed: &[&Event],
    paired: &BTreeMap<String, usize>,
    turn: &str,
    destination: &str,
    bound: usize,
) -> Result<usize, Refused> {
    let election = Election::diagnostic();
    let mut bytes = AROUND;
    let mut events = 0;
    let mut last: Option<&str> = None;
    for event in fed {
        // A distillate is one event of the answer and the newline that ends
        // it, and in the answer a comma stands before every event but one.
        if let Some(one) = distill(event, Some(destination), &election, Mode::Diagnostic) {
            bytes += one.frame().len() - usize::from(events == 0);
            events += 1;
        }
        let closed = event.envelope.turn.as_deref();
        if event.envelope.kind == "turn.closed"
            && bytes <= bound
            && closed.is_some_and(|turn| paired.contains_key(turn))
        {
            last = closed;
        }
    }
    if bytes <= bound {
        return Ok(bytes);
    }
    let instead = match last {
        Some(last) => format!("the last turn that can be replayed to is {last}"),
        None => "no turn of the run can be replayed to".into(),
    };
    let why = format!(
        "a replay to turn {turn} is fed by an answer of {bytes} bytes, past the {bound} that \
         WeaverAgent gives: {instead}"
    );
    Err(Refused {
        last_turn: last.map(str::to_owned),
        ..Refused::of("too_long", why)
    })
}
