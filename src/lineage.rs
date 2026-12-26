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
//! **A diagnostic preload does not come here.** It is the replay's input, and
//! the replay reads the record as recorded.

use serde::Deserialize;

use crate::record::{Event, value_at};

/// The members of `load.lineage` the chain reads, per `weaver-trace-Spec`
/// section 3. The others (`save_point`, `turn`, `named_at_restore`,
/// `built_from`) choose nothing here.
#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Named {
    run: String,
    sequence: u64,
}
crate::record::object_only!(Named);

/// The events on the chain of the selected prefix's last event, in the
/// record's landing order. Refuses, naming its ground, where the chain cannot
/// be followed within this record.
pub fn chain(events: &[Event]) -> Result<Vec<&Event>, String> {
    let last = events.last().ok_or("the record holds no event")?;
    let mut on = vec![false; events.len()];
    let mut run = last.envelope.run.as_str();
    // `None` is the position's own run: every event of it in the prefix,
    // the prefix already ending at the position.
    let mut bound: Option<u64> = None;
    // Where the governing `load` is searched: before the `load` that named
    // this run, so each step stands strictly earlier and the walk ends.
    let mut before = events.len();
    loop {
        let Some(at) = events[..before]
            .iter()
            .position(|event| event.envelope.run == run && event.envelope.kind == "load")
        else {
            let held_later = events
                .iter()
                .any(|event| event.envelope.run == run && event.envelope.kind == "load");
            return Err(if held_later {
                format!(
                    "run {run:?} is named by a lineage its load does not stand before, \
                     so the rebuild's chain cannot be followed"
                )
            } else {
                format!("run {run:?} on the rebuild's chain holds no governing load")
            });
        };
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
                    sequence <= limit
                }
            };
        }
        let load = &events[at];
        let Some(lineage) = load
            .payload
            .as_deref()
            .and_then(|payload| value_at(payload, "lineage"))
        else {
            break;
        };
        let named: Named = serde_json::from_str(lineage.get())
            .map_err(|why| format!("run {run:?} load.lineage is malformed: {why}"))?;
        if !events.iter().any(|event| event.envelope.run == named.run) {
            return Err(format!(
                "run {run:?} names a lineage in run {:?}, which the record does not hold; \
                 the rebuild follows no chain across records",
                named.run
            ));
        }
        run = events
            .iter()
            .find(|event| event.envelope.run == named.run)
            .map(|event| event.envelope.run.as_str())
            .expect("held, checked above");
        bound = Some(named.sequence);
        before = at;
    }
    Ok(events
        .iter()
        .zip(on)
        .filter_map(|(event, on)| on.then_some(event))
        .collect())
}
