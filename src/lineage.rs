//! conforms: analysis-rebuild-follows-the-lineage
//!
//! **The rebuild follows the lineage the record names**, per
//! `weaver-analysis-Spec` section 4 and `weaver-state-Spec` section 3 as of
//! WeaverAgent #758 (2026-12-11): an ordinary preload is the driver half of the
//! operator's offline save-point builder, so what it lands is what a restore to
//! the same position holds. The holdings at a position are those the `load`
//! opening its run held, then that run's own events up to the position. A
//! `load` whose `lineage` names a save point held what the record holds at that
//! save point's `run` and `sequence`, found the same way, and a `load` with no
//! `lineage` held nothing, a seed's among them. A run on no load's chain lands
//! nothing, a seed refused before its save point among them.
//!
//! **The named position is bounded by sequence, not found as an event.** A save
//! point's `sequence` is the last distillate it holds, and a record need not
//! carry an event at that number: WeaverAgent's real two-load record names 224
//! and jumps from 9 to 225. So the named run contributes every event whose
//! sequence is at or below it.
//!
//! **A `load` after a crash names the changes it landed over its save point**,
//! as of 2026-12-29 (`weaver-state-Spec` section 3.1): a crashed run made no
//! save point, and its finished turns live on in the next run's state. So
//! where a `load` holds `changes`, the state at it is what the record holds at
//! that run and sequence, with or without a `lineage` beside it, and the walk
//! goes on from that run's own `load`.
//!
//! **A run that plays on from another is none of the agent's own**, as of
//! 2026-12-30: its `load` names the run and the turn it was cut from in
//! `lineage.built_from`, and the agent went on without it. So such a `load`
//! says nothing of what became of the run it names, and a rebuild with no cut
//! ends with the agent's own last run.
//!
//! **A run that began while another was open and does not say what it is** is
//! refused, as of 2026-12-31 (`does_not_say`), for a replay too.
//!
//! **A diagnostic preload follows no chain.** It is the replay's input, and the
//! replay reads the record as recorded.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::record::{Event, value_at};
use crate::refusal::Refusal;

/// The members of `load.lineage` the chain reads, per `weaver-trace-Spec`
/// section 3. The others (`save_point`, `turn`, `named_at_restore`,
/// `built_from`) choose nothing of the state here.
#[derive(Deserialize)]
#[serde(remote = "Self")]
pub(crate) struct Named {
    pub(crate) run: String,
    pub(crate) sequence: u64,
}
crate::record::object_only!(Named);

/// The members of `load.changes`: the run of the last change landed, its
/// sequence, and how many landed, of the whole file. The count chooses
/// nothing, and one that does not read is a malformed member all the same.
#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Changes {
    run: String,
    sequence: u64,
    #[serde(rename = "count")]
    _count: u64,
}
crate::record::object_only!(Changes);

/// What a `load` names as the state it began with: its save point, and the
/// changes it landed over it.
pub(crate) fn named(load: &Event) -> Result<(Option<Named>, Option<Named>), String> {
    fn read<T: serde::de::DeserializeOwned>(load: &Event, name: &str) -> Result<Option<T>, String> {
        load.payload
            .as_deref()
            .and_then(|payload| value_at(payload, name))
            .map(|value| serde_json::from_str(value.get()))
            .transpose()
            .map_err(|why| {
                let run = &load.envelope.run;
                format!("run {run:?} load.{name} is malformed: {why}")
            })
    }
    let changes = read::<Changes>(load, "changes")?.map(|changes| Named {
        run: changes.run,
        sequence: changes.sequence,
    });
    Ok((read(load, "lineage")?, changes))
}

/// Whether a `load` says that its run plays on from a turn of another.
fn plays_on(load: &Event) -> bool {
    let from = |payload| value_at(payload, "lineage.built_from");
    load.envelope.kind == "load"
        && load
            .payload
            .as_deref()
            .and_then(from)
            .is_some_and(|from| from.get() != "null")
}

/// The run asked for plays on from a turn of another.
pub const RUN_PLAYS_ON: &str = "run_plays_on";

/// **No run that plays on from another is gone back into**, neither to replay
/// it nor to play on from a turn of it, as of 2026-12-30. Its record holds only
/// the turns after its cut, so what is made of it lacks the ones it was fed.
/// Every ask that goes back stands on this one check, **and so on a run that
/// may play on and does not say so** ([`does_not_say`]), as of 2026-12-31.
pub fn can_go_back(events: &[Event], run: &str) -> Result<(), Refusal> {
    is_the_agents_own(events, run)?;
    does_not_say(events, |on| on == run)
}

/// The half of [`can_go_back`] that a run's own `load` answers, and what
/// `derive` asks, as of 2026-12-31: a run that says it plays on from another.
pub fn is_the_agents_own(events: &[Event], run: &str) -> Result<(), Refusal> {
    if !played_on(events).contains(&run) {
        return Ok(());
    }
    Err(Refusal::of(
        RUN_PLAYS_ON,
        format!(
            "run {run:?} plays on from a turn of another run, and its record does not hold the \
             turns before that, so it can be neither replayed nor played on from"
        ),
    ))
}

/// **A play-on that does not name what it landed is not rebuilt through**, as
/// of 2026-12-30: the state it began with holds the turns of its source up to
/// the cut, and without `changes` the walk goes from the save point on and
/// would leave them out in silence. One that was cut where its save point
/// stands had nothing to land, and the record shows it.
fn names_what_it_landed(events: &[Event], load: &Event, save_point: &Named) -> Result<(), Refusal> {
    let from = load.payload.as_deref();
    let from = from.and_then(|payload| value_at(payload, "lineage.built_from"));
    let from = from.and_then(|from| serde_json::from_str::<crate::branch::From>(from.get()).ok());
    let at_its_save_point = from.is_some_and(|from| {
        let turn = format!("t-{}", from.through);
        let of = |event: &&Event| {
            event.envelope.run == from.run && event.envelope.turn.as_deref() == Some(&turn)
        };
        let close = events
            .iter()
            .filter(of)
            .rfind(|event| event.envelope.kind == "turn.closed")
            .and_then(Event::ordinal);
        from.run == save_point.run && close.is_some_and(|close| close <= save_point.sequence)
    });
    if at_its_save_point {
        return Ok(());
    }
    Err(Refusal::of(
        RUN_PLAYS_ON,
        format!(
            "run {:?} plays on from a turn of another run, and its load does not name the changes \
             it landed over its save point, so a rebuild through it would lack them",
            load.envelope.run
        ),
    ))
}

/// The runs that play on from another, in the order they stand.
pub fn played_on(events: &[Event]) -> Vec<&str> {
    let mut runs: Vec<&str> = Vec::new();
    for load in events.iter().filter(|event| plays_on(event)) {
        if !runs.contains(&load.envelope.run.as_str()) {
            runs.push(&load.envelope.run);
        }
    }
    runs
}

/// A run began while another was open, and its `load` does not say what it is.
pub const RUNS_OVERLAP: &str = "runs_overlap";

/// **A run that began while another was open, and does not say that it plays on
/// from one, is neither rebuilt through nor replayed**, as of 2026-12-31. It may
/// be a side run whose `load` lacks `lineage.built_from`. Read as the agent's own
/// next run it would put its state in the place of the agent's, and a replay of
/// it would lack the turns it was fed, both in silence. `on` tells which runs the
/// ask stands on: with no cut it is all of them, since which is the agent's last
/// is then this program's to find.
///
/// **It is seen by the order of the lines alone**: the run's first stands
/// between two of the other. Two records given one after the other show nothing
/// of it. A run that says what it is leaves none in doubt, so neither it nor one
/// that began beside it is meant.
pub fn does_not_say(events: &[Event], on: impl Fn(&str) -> bool) -> Result<(), Refusal> {
    let apart = played_on(events);
    let mut spans: Vec<Span> = Vec::new();
    let mut held: HashMap<&str, usize> = HashMap::new();
    for (at, event) in events.iter().enumerate() {
        let run = event.envelope.run.as_str();
        let place = *held.entry(run).or_insert_with(|| {
            spans.push(Span {
                run,
                session: Some(&event.envelope.session),
                first: at,
                last: at,
                says: apart.contains(&run),
            });
            spans.len() - 1
        });
        spans[place].last = at;
    }
    let Some((run, other)) = overlapping(&spans).into_iter().find(|(run, _)| on(run)) else {
        return Ok(());
    };
    Err(Refusal::of(
        RUNS_OVERLAP,
        format!(
            "run {run:?} began while run {other:?} was still open, and its load does not say in \
             `lineage.built_from` whether it plays on from another run, so nothing tells whose \
             state it held"
        ),
    ))
}

/// Where a run's lines stand in the record, its first and its last.
pub(crate) struct Span<'a> {
    pub(crate) run: &'a str,
    pub(crate) session: Option<&'a str>,
    pub(crate) first: usize,
    pub(crate) last: usize,
    /// Its `load` says that it plays on from another.
    pub(crate) says: bool,
}

/// Each run that began while another of its session was open, with that other,
/// where neither says that it plays on. The spans stand in the order the runs
/// began. **`chat` asks it here too**, so that it and a refusal say the same.
pub(crate) fn overlapping<'a>(spans: &[Span<'a>]) -> Vec<(&'a str, &'a str)> {
    // Of each session's runs begun so far, the one written to the longest.
    let mut open: HashMap<Option<&str>, &Span<'a>> = HashMap::new();
    let mut found = Vec::new();
    for span in spans.iter().filter(|span| !span.says) {
        let longest = open.entry(span.session).or_insert(span);
        if longest.last > span.first && longest.run != span.run {
            found.push((span.run, longest.run));
        }
        if span.last > longest.last {
            *longest = span;
        }
    }
    found
}

/// The record through the last event of the agent's own runs, or whole where it
/// holds none of them.
pub fn own(events: &[Event]) -> &[Event] {
    let apart = played_on(events);
    let last = events
        .iter()
        .rposition(|event| !apart.contains(&event.envelope.run.as_str()));
    last.map_or(events, |last| &events[..=last])
}

/// Whether a `load` that stands after all of `run` names it, so the run is
/// over though its file holds no `end`: a machine that went down wrote none.
pub fn is_over(events: &[Event], run: &str) -> bool {
    let Some(last) = events.iter().rposition(|event| event.envelope.run == run) else {
        return false;
    };
    events[last..]
        .iter()
        .filter(|event| event.envelope.kind == "load" && !plays_on(event))
        .filter_map(|load| named(load).ok())
        .any(|(lineage, changes)| [lineage, changes].iter().flatten().any(|by| by.run == run))
}

/// Whether a `load` that stands after all of `run` says, in its `reset`, that
/// `run` ended with no clean unload (`weaver-trace-Spec` section 3). So it is
/// over though nothing of it was taken over: it left no finished turn, or lost
/// them. **No clock is asked**: admin names the run from a mark of its own.
pub fn is_reset(events: &[Event], run: &str) -> bool {
    let last = events.iter().rposition(|event| event.envelope.run == run);
    events[last.unwrap_or(events.len())..]
        .iter()
        .filter_map(prior_run)
        .any(|prior| prior == run)
}

/// The run that a `load` names in its `reset`.
fn prior_run(load: &Event) -> Option<String> {
    if load.envelope.kind != "load" || plays_on(load) {
        return None;
    }
    let prior = value_at(load.payload.as_deref()?, "reset.prior_run")?;
    serde_json::from_str(prior.get()).ok()
}

/// The first `load` after all of `run` whose `reset` names a run that the
/// record does not hold, as its own run and the one it names. **After a crash a
/// `load` can fail before the next good one**, and the good one's `reset` then
/// names the failed run, whose own `load` names the one before it. So the names
/// go back step by step, and a run left out breaks the way to `run`.
pub fn not_held_after<'a>(events: &'a [Event], run: &str) -> Option<(&'a str, String)> {
    let last = events.iter().rposition(|event| event.envelope.run == run)?;
    events[last + 1..].iter().find_map(|load| {
        let prior = prior_run(load)?;
        let held = events.iter().any(|event| event.envelope.run == prior);
        (!held).then_some((load.envelope.run.as_str(), prior))
    })
}

/// A finished turn of a crashed run that no later `load` names, so the agent
/// went on without it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LostTurn {
    pub run: String,
    pub turn: String,
    /// Its close's.
    pub sequence: String,
}

/// The finished turns of `run` past what every later `load` names of it.
pub fn lost_turns(events: &[Event], run: &str) -> Vec<LostTurn> {
    let last = events.iter().rposition(|event| event.envelope.run == run);
    let kept = events[last.unwrap_or(events.len())..]
        .iter()
        .filter(|event| event.envelope.kind == "load" && !plays_on(event))
        .filter_map(|load| named(load).ok())
        .flat_map(|(lineage, changes)| [lineage, changes])
        .flatten()
        .filter(|by| by.run == run)
        .map(|by| by.sequence)
        .max();
    let closes = events
        .iter()
        .filter(|event| event.envelope.run == run && event.envelope.kind == "turn.closed")
        .filter(|event| event.ordinal() > kept);
    closes
        .filter_map(|event| {
            Some(LostTurn {
                run: run.to_owned(),
                turn: event.envelope.turn.clone()?,
                sequence: event.envelope.sequence.clone(),
            })
        })
        .collect()
}

/// The events on the chain of the selected prefix's last event, in the
/// record's landing order. Refuses, naming its ground, where the chain cannot
/// be followed within this record.
pub fn chain(events: &[Event]) -> Result<Vec<&Event>, Refusal> {
    let last = events
        .last()
        .ok_or_else(|| "the record holds no event".to_owned())?;
    let mut on = vec![false; events.len()];
    let mut run = last.envelope.run.as_str();
    // `None` is the position's own run: every event of it in the prefix,
    // the prefix already ending at the position.
    let mut bound: Option<u64> = None;
    // Where the governing `load` is searched: before the `load` that named
    // this run, so each step stands strictly earlier and the walk ends.
    let mut before = events.len();
    // Each run on the way with its bound, and each save point that a crash's
    // changes were landed over, which the way must reach.
    let mut reached: Vec<(&str, u64)> = Vec::new();
    let mut under: Vec<(&str, Named)> = Vec::new();
    loop {
        let Some(at) = events[..before]
            .iter()
            .position(|event| event.envelope.run == run && event.envelope.kind == "load")
        else {
            let held_later = events
                .iter()
                .any(|event| event.envelope.run == run && event.envelope.kind == "load");
            let why = if held_later {
                format!(
                    "run {run:?} is named by a load that its own load does not stand before, \
                     so the rebuild's chain cannot be followed"
                )
            } else {
                format!("run {run:?} on the rebuild's chain holds no governing load")
            };
            return Err(why.into());
        };
        let mut ends = 0;
        for (index, event) in events.iter().enumerate() {
            if event.envelope.run != run {
                continue;
            }
            on[index] = match bound {
                None => true,
                Some(limit) => {
                    let sequence = event.ordinal().ok_or_else(|| {
                        format!(
                            "run {run:?} holds sequence {:?}, which is not a number, \
                             so the rebuild cannot bound it",
                            event.envelope.sequence
                        )
                    })?;
                    ends = ends.max(sequence);
                    sequence <= limit
                }
            };
        }
        if let Some(limit) = bound {
            // The agent's own drive may hold more than the record received,
            // and a state built from the shorter one would be wrong in
            // silence.
            if ends < limit {
                return Err(format!(
                    "a later load took over what run {run:?} held at sequence {limit}, and the \
                     record of that run ends at {ends}, so the state cannot be rebuilt from it"
                )
                .into());
            }
            reached.push((run, limit));
        }
        let load = &events[at];
        let (lineage, changes) = named(load)?;
        let (member, named) = match (lineage, changes) {
            (None, None) => break,
            (Some(lineage), None) => ("a lineage", lineage),
            (lineage, Some(changes)) => {
                under.extend(lineage.map(|lineage| (run, lineage)));
                ("changes", changes)
            }
        };
        if !events.iter().any(|event| event.envelope.run == named.run) {
            return Err(format!(
                "run {run:?} names {member} in run {:?}, which the record does not hold; \
                 the rebuild follows no chain across records",
                named.run
            )
            .into());
        }
        if member == "a lineage" && plays_on(load) {
            names_what_it_landed(events, load, &named)?;
        }
        run = events
            .iter()
            .find(|event| event.envelope.run == named.run)
            .map(|event| event.envelope.run.as_str())
            .expect("held, checked above");
        bound = Some(named.sequence);
        before = at;
    }
    for (by, save_point) in under {
        let on_the_way =
            |(run, bound): &(&str, u64)| *run == save_point.run && *bound >= save_point.sequence;
        if !reached.iter().any(on_the_way) {
            return Err(format!(
                "run {by:?} landed changes over a save point of run {:?} at sequence {}, and \
                 the changes do not lead back to it",
                save_point.run, save_point.sequence
            )
            .into());
        }
    }
    Ok(events
        .iter()
        .zip(on)
        .filter_map(|(event, on)| on.then_some(event))
        .collect())
}
