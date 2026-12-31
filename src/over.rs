//! conforms: analysis-a-play-on-lands-over-its-save-point
//!
//! What a run landed over the save point it opened on, up to the close of one
//! turn: the second stream of a play-on, per `weaver-analysis-Spec` section 4
//! as of 2026-12-30 (`weaver-admin-operator-contract` section 8.21.1).
//!
//! **The walk back ends at the save point**, where an ordinary rebuild goes on
//! to an empty store: the agent restores the save point itself, and its lines
//! would land twice. So no file from before it is asked for.
//!
//! **What would come out short is refused.** The agent would play on from less
//! than its run held, and an answer that differs for that would be laid to the
//! changed message.

use serde::Serialize;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::lineage::{Named, named};
use crate::lost::Losses;
use crate::project::{CutRefusal, cut_through};
use crate::record::{Event, value_at};
use crate::refusal::{OTHER, Refusal};
use crate::selection::{Mode, Prepared, recorded};
use crate::turns::{TurnKind, Turns};

/// The run opened on no save point.
pub const NO_SAVE_POINT: &str = "no_save_point";
/// The run's state had lost lines before the cut.
pub const STATE_LOST: &str = "state_lost";
/// The inputs do not hold a run that the way back needs, or not all of it.
pub const RUN_NOT_HELD: &str = "run_not_held";
/// The run's rule names tables whose rows this program does not carry.
pub const TABLES_CARRIED: &str = "tables_carried";

/// The save point under the stream, as the run's `load` names it.
#[derive(Debug, Serialize)]
pub struct Under {
    pub save_point: Box<RawValue>,
    pub run: String,
    pub sequence: u64,
}

/// The turn that a play-on puts another message in: the one after the cut, and
/// the digest of the source's own message there, over its text's UTF-8 bytes.
#[derive(Debug, Serialize)]
pub struct Change {
    pub at: u64,
    /// `null` where the source holds no later turn of a person's: none, or the
    /// agent's own at its shutdown, whose message nobody wrote. Absent where it
    /// holds one whose message does not read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_sha256: Option<Option<String>>,
}

pub fn change(events: &[Event], run: &str, through: u64) -> Change {
    let at = through.saturating_add(1);
    let key = format!("t-{at}");
    let own = || events.iter().filter(|event| event.envelope.run == run);
    let mut turns = Turns::default();
    for event in own() {
        let at = &event.envelope;
        let payload = event.payload.as_deref();
        turns.observe(&at.kind, at.turn.as_deref(), &at.sequence, payload);
    }
    let from_sha256 = if matches!(turns.kind(&key), None | Some(TurnKind::WindDown)) {
        Some(None)
    } else {
        own()
            .filter(|event| event.envelope.turn.as_deref() == Some(key.as_str()))
            .find(|event| event.envelope.kind == "turn.started")
            .and_then(|event| value_at(event.payload.as_deref()?, "request"))
            .and_then(|text| serde_json::from_str::<String>(text.get()).ok())
            .map(|text| Some(format!("{:x}", Sha256::digest(text.as_bytes()))))
    };
    Change { at, from_sha256 }
}

fn no_way(why: String) -> Refusal {
    Refusal::of(OTHER, why)
}

pub fn over<'a>(
    events: &'a [Event],
    run: &str,
    turn: u64,
) -> Result<(Prepared<'a>, Under), Refusal> {
    // Told before the cut is looked for, and of each run on the way below.
    crate::lineage::not_played_on(events, run)?;
    let prefix = cut_through(events, run, turn).map_err(|why| {
        let reason = match why {
            CutRefusal::RunNotHeld(_) => RUN_NOT_HELD,
            CutRefusal::TurnNotHeld { .. } => "turn_not_held",
            CutRefusal::TurnNotClosed { .. } => "not_ended",
        };
        Refusal::of(reason, why.to_string())
    })?;
    let load_of = |run: &str| {
        prefix
            .iter()
            .position(|event| event.envelope.run == run && event.envelope.kind == "load")
    };
    let first = load_of(run).ok_or_else(|| {
        Refusal::of(
            RUN_NOT_HELD,
            format!("the record holds no load of run {run:?}"),
        )
    })?;
    let (lineage, _) = named(&prefix[first]).map_err(no_way)?;
    let target = lineage.ok_or_else(|| {
        Refusal::of(
            NO_SAVE_POINT,
            format!("run {run:?} opened on no save point, so nothing can be landed over one"),
        )
    })?;
    let save_point = prefix[first]
        .payload
        .as_deref()
        .and_then(|payload| value_at(payload, "lineage.save_point"))
        .ok_or_else(|| no_way(format!("run {run:?} load.lineage names no save_point")))?;

    let mut on = vec![false; prefix.len()];
    let mut at = first;
    // The position's own run ends with the prefix, and any other where the
    // changes that were landed of it end.
    let mut bound: Option<u64> = None;
    // Each run on the way with how far it is held, and each save point that a
    // run on the way landed changes over, which must be on the way too.
    let mut reached: Vec<(String, u64)> = Vec::new();
    let mut under: Vec<(&str, Named)> = Vec::new();
    loop {
        let here = prefix[at].envelope.run.as_str();
        crate::lineage::not_played_on(events, here)?;
        crate::lineage::does_not_say(events, |run| run == here)?;
        let mut last = None;
        for (index, event) in prefix.iter().enumerate() {
            if event.envelope.run != here {
                continue;
            }
            let sequence = event.ordinal().ok_or_else(|| {
                no_way(format!(
                    "run {here:?} holds sequence {:?}, which is not a number",
                    event.envelope.sequence
                ))
            })?;
            last = last.max(Some(sequence));
            on[index] = bound.is_none_or(|bound| sequence <= bound);
        }
        if let Some(bound) = bound.filter(|bound| last < Some(*bound)) {
            return Err(Refusal::of(
                RUN_NOT_HELD,
                format!(
                    "a later load landed what run {here:?} held up to sequence {bound}, and the \
                     record of that run ends before it"
                ),
            ));
        }
        let lost = Losses::of(events.iter().filter(|event| event.envelope.run == here));
        if lost.loss().is_some_and(|loss| loss.reached(bound.or(last))) {
            return Err(Refusal::of(
                STATE_LOST,
                format!("the state of run {here:?} had lost events of this record by then"),
            ));
        }
        carries_no_table(&prefix[at])?;
        if here == target.run {
            break;
        }
        let (lineage, changes) = named(&prefix[at]).map_err(no_way)?;
        let Some(changes) = changes else {
            let same = |named: &Named| named.run == target.run && named.sequence == target.sequence;
            if lineage.as_ref().is_some_and(same) {
                break;
            }
            return Err(no_way(format!(
                "run {here:?} opened on another save point than run {run:?}, so its changes do \
                 not lead back to that one"
            )));
        };
        under.extend(lineage.map(|lineage| (here, lineage)));
        if changes.run == target.run && changes.sequence <= target.sequence {
            return Err(no_way(format!(
                "run {here:?} names changes of run {:?} up to sequence {}, which its save point \
                 holds already",
                changes.run, changes.sequence
            )));
        }
        // Each step stands before the load that named it, so the walk ends.
        at = load_of(&changes.run)
            .filter(|next| *next < at)
            .ok_or_else(|| {
                Refusal::of(
                    RUN_NOT_HELD,
                    format!(
                        "run {here:?} landed changes of run {:?}, whose load the record does not \
                         hold before it",
                        changes.run
                    ),
                )
            })?;
        bound = Some(changes.sequence);
        reached.push((changes.run, changes.sequence));
    }
    reached.push((target.run.clone(), target.sequence));
    leads_to(prefix, reached, &under)?;

    let source = prefix[first].envelope.session.as_str();
    // With the lines that the save point holds, since the rule for the rest
    // stands on that run's `load`.
    let ruled: Vec<&Event> = prefix
        .iter()
        .zip(on)
        .filter_map(|(event, on)| on.then_some(event))
        .collect();
    if source.is_empty() || ruled.iter().any(|event| event.envelope.session != source) {
        return Err(no_way(
            "the runs on the way back must be of one nonempty session".into(),
        ));
    }
    crate::clear::check(prefix, &ruled).map_err(no_way)?;
    let (election, without) = recorded(&ruled).map_err(no_way)?;
    let lands = |event: &&Event| {
        !(event.envelope.run == target.run
            && event.ordinal().is_some_and(|at| at <= target.sequence)
            || event.envelope.kind == "turn.closed"
                && without.contains(event.envelope.run.as_str()))
    };
    let plan = Prepared {
        events: ruled.into_iter().filter(lands).collect(),
        source,
        destination: source,
        election,
        mode: Mode::OverSavePoint,
    };
    let under = Under {
        save_point: save_point.to_owned(),
        run: target.run,
        sequence: target.sequence,
    };
    Ok((plan, under))
}

/// **A save point named on the way must be on the way too**, as in an ordinary
/// rebuild (`lineage`), or a run held what this stream does not say. The state
/// under the stream was itself built from the runs behind it, so one that is
/// not reached yet is looked for there, as far as it takes.
fn leads_to(
    prefix: &[Event],
    mut reached: Vec<(String, u64)>,
    under: &[(&str, Named)],
) -> Result<(), Refusal> {
    let mut before = prefix.len();
    while let Some((by, owed)) = under.iter().find(|(_, owed)| {
        let holds = |(run, held): &(String, u64)| *run == owed.run && *held >= owed.sequence;
        !reached.iter().any(holds)
    }) {
        let behind = &reached.last().expect("the save point is reached").0;
        crate::lineage::not_played_on(prefix, behind)?;
        let load = prefix[..before]
            .iter()
            .position(|event| event.envelope.run == *behind && event.envelope.kind == "load")
            .ok_or_else(|| {
                Refusal::of(
                    RUN_NOT_HELD,
                    format!(
                        "run {by:?} landed changes over a save point of run {:?}, and only the \
                         load of run {behind:?}, which the record does not hold in its place, \
                         could say whether the way leads there",
                        owed.run
                    ),
                )
            })?;
        let (lineage, changes) = named(&prefix[load]).map_err(no_way)?;
        let next = changes.or(lineage).ok_or_else(|| {
            no_way(format!(
                "run {by:?} landed changes over a save point of run {:?} at sequence {}, and the \
                 changes do not lead back to it",
                owed.run, owed.sequence
            ))
        })?;
        reached.push((next.run, next.sequence));
        before = load;
    }
    Ok(())
}

/// `tee.carried` names tables that the operator's rules fill. This program
/// does not read it, so a stream under such a rule would leave their rows out.
fn carries_no_table(load: &Event) -> Result<(), Refusal> {
    let carried = load
        .payload
        .as_deref()
        .and_then(|payload| value_at(payload, "tee.carried"));
    if carried.is_none_or(|value| {
        serde_json::from_str::<Vec<&RawValue>>(value.get()).is_ok_and(|tables| tables.is_empty())
    }) {
        return Ok(());
    }
    Err(Refusal::of(
        TABLES_CARRIED,
        format!(
            "the rule of run {:?} carries rows to tables by `carried`, which this program does \
             not do",
            load.envelope.run
        ),
    ))
}
