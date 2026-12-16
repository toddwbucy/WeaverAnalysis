//! conforms: analysis-spec-15-records-are-read
//!
//! **A `state.clear` stands only where a tables-form install authors it**, per
//! `weaver-analysis-Spec` section 8.3 as of WeaverAgent #810 (2026-12-16):
//! `weaver-trace-Spec` sections 3 and 5 put it once in a tables-form `Seeding`
//! run, turnless, directly after the run's `load` and `admin.act` records,
//! naming the eight tables in a fixed order, and that run's `load` names the
//! save point it restored as `lineage`. An ordinary preload carries the clear
//! whole under every election, so a clear carried from any other place would
//! empty the eight tables wherever the member stands them. Each check below
//! refuses before any opener, naming the run and the sequence.
//!
//! **The rebuild through the run needs no rule here.** Its `load` names its
//! `lineage`, and `lineage::chain` follows a `load`'s `lineage` as it follows
//! a serving load's.

use crate::record::{Event, value_at};

/// The eight tables of `state-management-spec-15` section 8, in the order
/// `weaver-trace-Spec` section 3 writes them into a clear.
pub const TABLES: [&str; 8] = [
    "vocabulary",
    "gate_input",
    "state_output",
    "model_output",
    "supervisory",
    "risky_words",
    "tools",
    "settings",
];

/// Refuses the first `state.clear` on `chain` that a tables-form install could
/// not have authored. `chain` is what the rebuild lands, in the record's
/// landing order, so a run off the chain neither lands nor refuses. **A clear
/// on the chain is judged against its whole run in `record`**, the selected
/// prefix, not against the chain alone: a later load's lineage bounds the run
/// at its save point, and a record a tables-form install could not have
/// written past that bound is still not one.
pub fn check(record: &[Event], chain: &[&Event]) -> Result<(), String> {
    for clear in chain {
        if clear.envelope.kind != "state.clear" {
            continue;
        }
        let run = clear.envelope.run.as_str();
        let at = format!("run {run:?} sequence {}", clear.envelope.sequence);
        if clear.envelope.turn.is_some() {
            return Err(format!("{at}: a state.clear stands in a turn"));
        }
        let index = record
            .iter()
            .position(|event| std::ptr::eq(event, *clear))
            .expect("the chain is drawn from the record");
        let events: Vec<&Event> = record
            .iter()
            .filter(|event| event.envelope.run == run)
            .collect();
        let before = record[..index]
            .iter()
            .filter(|event| event.envelope.run == run);
        let mut load = None;
        for event in before {
            match event.envelope.kind.as_str() {
                "load" => load = Some(event),
                "admin.act" => {}
                "state.clear" => {
                    return Err(format!(
                        "{at}: a second state.clear in the run, after sequence {}",
                        event.envelope.sequence
                    ));
                }
                other => {
                    return Err(format!(
                        "{at}: a state.clear stands after the run's {other} at sequence {}, \
                         not directly after its load and admin.act records",
                        event.envelope.sequence
                    ));
                }
            }
        }
        if let Some(second) = record[index + 1..]
            .iter()
            .find(|event| event.envelope.run == run && event.envelope.kind == "state.clear")
        {
            return Err(format!(
                "{at}: a second state.clear in the run, at sequence {}",
                second.envelope.sequence
            ));
        }
        let Some(load) = load else {
            return Err(format!("{at}: a state.clear stands before its run's load"));
        };
        if load
            .payload
            .as_deref()
            .and_then(|payload| value_at(payload, "lineage"))
            .is_none_or(|lineage| lineage.get() == "null")
        {
            return Err(format!(
                "{at}: a state.clear in a run whose load names no lineage, \
                 so the run is no tables-form install"
            ));
        }
        if let Some(turned) = events.iter().find(|event| event.envelope.turn.is_some()) {
            return Err(format!(
                "{at}: a state.clear in a run that opens a turn, at sequence {}",
                turned.envelope.sequence
            ));
        }
        let tables = clear
            .payload
            .as_deref()
            .filter(|payload| payload.get().trim_start().starts_with('{'))
            .and_then(|payload| value_at(payload, "tables"))
            .and_then(|tables| serde_json::from_str::<Vec<String>>(tables.get()).ok())
            .ok_or_else(|| format!("{at}: a state.clear whose payload holds no list of tables"))?;
        if tables != TABLES {
            return Err(format!(
                "{at}: a state.clear whose tables are {tables:?}, not the eight in their order"
            ));
        }
    }
    Ok(())
}
