//! conforms: analysis-branch-calls-nothing-a-difference
//!
//! Two runs of which the second plays on from a turn of the first, per
//! `weaver-analysis-Spec` section 13 as of 2026-12-30: what a page needs to
//! draw the two beside each other.
//!
//! **Nothing after the changed message is called a difference.** They are two
//! conversations from there on, so no turn is paired with another past the
//! first. What makes them unlike for another reason than the message is said,
//! else a reader lays to the message what the weights did.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::capture::same_laid;
use crate::chat::{Exchange, Line};
use crate::record::{Event, value_at};
use crate::refusal::{OTHER, Refusal};
use crate::runs::{Collector, Generation, Held, Unmatched, declared, same_loop, weights_of};
use crate::stream::{Reader, Step};
use crate::turns::TurnKind;

/// The run asked for plays on from no other.
pub const PLAYS_ON_FROM_NONE: &str = "plays_on_from_none";

/// What the runs say that `chat` does not, gathered in the same reading.
#[derive(Default)]
pub struct Gathered {
    runs: Collector,
    /// Of each run that plays on, the payloads of its two own kinds.
    fed: HashMap<String, Box<RawValue>>,
    changed: HashMap<String, Box<RawValue>>,
}

impl Reader for Gathered {
    fn event(&mut self, event: &Event) -> Step {
        let run = &event.envelope.run;
        let into = match event.envelope.kind.as_str() {
            "replay.fed" => &mut self.fed,
            "replay.changed" => &mut self.changed,
            // What this refuses is a record that `chat` answers for.
            _ => {
                self.runs.event(event);
                self.runs.forget_texts(run);
                return Step::Continue;
            }
        };
        if let Some(payload) = &event.payload {
            into.entry(run.clone()).or_insert_with(|| payload.clone());
        }
        Step::Continue
    }
}

/// Where the second run was cut from the first.
#[derive(Debug, Deserialize, Serialize)]
#[serde(remote = "Self")]
pub struct From {
    pub parent: String,
    pub run: String,
    pub through: u64,
}
crate::record::object_only!(From, serialize);

/// One of the two turns that follow the cut.
#[derive(Debug, Serialize)]
pub struct Next {
    pub turn: String,
    /// Absent where the record holds no typed line of the turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<Box<RawValue>>,
}

#[derive(Debug, Serialize)]
pub struct Changed {
    /// Absent where the first run ended at the cut, but for its shutdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<Next>,
    /// Absent where the second holds no turn of a person's yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second: Option<Next>,
    /// Absent where it cannot be told.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same: Option<bool>,
    /// The second run's own word on what was changed, as recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded: Option<Box<RawValue>>,
}

/// The first line of the answer.
#[derive(Debug, Serialize)]
pub struct Branch {
    pub line: &'static str,
    pub run: String,
    pub from: From,
    /// The turns of the first that both runs stand on.
    pub shared: Vec<String>,
    pub changed: Changed,
    /// What else is not the same in the two.
    pub unlike: Vec<&'static str>,
    /// Of what one of the two does not say enough to tell.
    pub not_known: Vec<&'static str>,
    /// The second run's own word on how it was fed, as recorded, `tools`
    /// among it. Absent, the record does not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fed: Option<Box<RawValue>>,
}

fn exchanges<'a>(lines: &'a [Line], run: &'a str) -> impl Iterator<Item = &'a Exchange> {
    lines.iter().filter_map(move |line| match line {
        Line::Exchange(held) if held.run == run => Some(&**held),
        _ => None,
    })
}

/// The turn as the next one of a person's. **The agent's own turn at a
/// shutdown is none**: nobody typed its line, so the run ended for a reader
/// where it begins.
fn next(exchange: &Exchange) -> Option<Next> {
    (exchange.turn_kind != Some(TurnKind::WindDown)).then(|| Next {
        turn: exchange.turn.clone(),
        request: exchange.request.clone(),
    })
}

/// The branch line, and the lines of the two runs, the first's before the
/// second's.
pub fn branch(
    lines: Vec<Line>,
    mut gathered: Gathered,
    run: &str,
) -> Result<(Branch, Vec<Line>), Refusal> {
    let not_held = |run: &str| {
        let why = format!("the records hold no run {run}");
        Refusal::of("run_not_held", why)
    };
    let opened = |run: &str| {
        lines.iter().find_map(|line| match line {
            Line::Run {
                run: held,
                session,
                built_from,
                ..
            } if held == run => Some((session, built_from)),
            _ => None,
        })
    };
    let (_, built_from) = opened(run).ok_or_else(|| not_held(run))?;
    let built_from = built_from.as_ref().ok_or_else(|| {
        let why = format!("the load of run {run} does not say that it plays on from another");
        Refusal::of(PLAYS_ON_FROM_NONE, why)
    })?;
    let from: From = serde_json::from_str(built_from.get()).map_err(|why| {
        let why = format!("run {run} load.lineage.built_from is malformed: {why}");
        Refusal::of(OTHER, why)
    })?;
    if from.run == run {
        let why = format!("run {run} says that it plays on from itself");
        return Err(Refusal::of(OTHER, why));
    }
    let (session, _) = opened(&from.run).ok_or_else(|| not_held(&from.run))?;
    if session.as_ref() != Some(&from.parent) {
        let why = format!(
            "run {run} plays on from session {}, and run {} is of another",
            from.parent, from.run
        );
        return Err(Refusal::of("other_session", why));
    }

    let last = format!("t-{}", from.through);
    let first: Vec<&Exchange> = exchanges(&lines, &from.run).collect();
    let cut = first
        .iter()
        .position(|held| held.turn == last)
        .ok_or_else(|| {
            let why = format!("run {} holds no turn {last}", from.run);
            Refusal::of("turn_not_held", why)
        })?;
    let shared = first[..=cut].iter().map(|held| held.turn.clone()).collect();
    let old = first.get(cut + 1).and_then(|held| next(held));
    let new = exchanges(&lines, run).next().and_then(next);
    let recorded = gathered.changed.remove(run);
    let changed = Changed {
        same: same(old.as_ref(), new.as_ref(), recorded.as_deref()),
        first: old,
        second: new,
        recorded,
    };
    let (mut unlike, mut not_known) = (Vec::new(), Vec::new());
    let held = |run: &str| gathered.runs.runs.iter().find(|held| held.run == run);
    if let (Some(one), Some(other)) = (held(&from.run), held(run)) {
        // The collector refused such a `load`, and what it holds is of two.
        let told = !one.misplaced && !other.misplaced;
        // The first's own turn after the cut, or where it has none its last.
        let turn = changed.first.as_ref().map_or(&last, |next| &next.turn);
        for (what, alike) in [
            ("weights", weights(one, other)),
            ("sampling", sampling(one, turn, other)),
            ("loop", loops(one, other)),
        ] {
            match alike.filter(|_| told) {
                Some(true) => {}
                Some(false) => unlike.push(what),
                None => not_known.push(what),
            }
        }
    }
    let branch = Branch {
        line: "branch",
        run: run.to_owned(),
        shared,
        changed,
        unlike,
        not_known,
        fed: gathered.fed.remove(run),
        from,
    };
    let (mut both, mut second) = (Vec::new(), Vec::new());
    for line in lines {
        if line.run() == branch.from.run {
            both.push(line);
        } else if line.run() == run {
            second.push(line);
        }
    }
    both.append(&mut second);
    Ok((branch, both))
}

/// Whether the message was the same. **The run's own two digests decide where
/// it holds them**, and else the two lines as typed.
fn same(old: Option<&Next>, new: Option<&Next>, recorded: Option<&RawValue>) -> Option<bool> {
    let digest = |name| {
        let text = value_at(recorded?, name)?;
        serde_json::from_str::<String>(text.get()).ok()
    };
    if let (Some(from), Some(to)) = (digest("from_sha256"), digest("to_sha256")) {
        return Some(from == to);
    }
    let typed =
        |next: Option<&Next>| serde_json::from_str::<String>(next?.request.as_ref()?.get()).ok();
    Some(typed(old)? == typed(new)?)
}

fn weights(one: &Held, other: &Held) -> Option<bool> {
    Some(weights_of(one).ok()? == weights_of(other).ok()?)
}

/// The declared sampling of the first's turn against that of the second's
/// first ask.
fn sampling(one: &Held, turn: &str, other: &Held) -> Option<bool> {
    let of = |generation: &Generation| generation.turn.as_deref() == Some(turn);
    let one = one.generations.iter().find(|generation| of(generation))?;
    let other = other.generations.first()?;
    let (one, other) = (one.sampling.as_ref()?, other.sampling.as_ref()?);
    Some(declared(one) == declared(other))
}

/// Whether one loop composed both. A path alone names no bytes, and neither
/// does a load without its composer.
fn loops(one: &Held, other: &Held) -> Option<bool> {
    let named = |held: &Held| held.composer.is_some() && held.not_read.is_none();
    if !named(one) || !named(other) {
        return None;
    }
    let (laid, others) = (one.laid.loops("").ok()?, other.laid.loops("").ok()?);
    // One that names none may be older than the member.
    if laid.is_empty() != others.is_empty() {
        return None;
    }
    let composed = match same_loop(one, other) {
        Ok(()) => true,
        Err(Unmatched::Differ(_)) => false,
        Err(Unmatched::NotNamed(_)) => return None,
    };
    Some(composed && same_laid(laid, others, "run").is_ok())
}
