//! conforms: analysis-spec-15-records-are-read
//!
//! **A `state.clear` stands only where a tables-form install authors it**, per
//! `weaver-analysis-Spec` section 8.3 as of WeaverAgent #810 (2026-12-16):
//! `weaver-trace-Spec` sections 3 and 5 put it once in a tables-form `Seeding`
//! run, turnless, directly after the run's `load` and `admin.act` records,
//! and that run's `load` names the save point it restored as `lineage`. An
//! ordinary preload carries the clear whole under every election, so a clear
//! carried from any other place would empty the tables wherever the member
//! stands them. Each check below refuses before any opener, naming the run and
//! the sequence.
//!
//! **A clear names one of two forms, as of WeaverAgent #814 (2026-12-16)**:
//! the tables of `state-management-spec-15` section 8 the laid schema
//! declares, in their order, which is the nine, or `routes` alone where the
//! schema declares none of the eight vocabulary tables. **Either may be followed
//! by `queries`**, as of WeaverAgent's table of that name (2026-12-28), where
//! the schema declares it. No other form stands,
//! since a laid schema declares all eight or none, and always `routes`
//! (`state-management-spec-15` VB-TABLES). The record does not
//! say which the schema declares, its `load` naming only the schema's digest,
//! so this check is the recorder's, on the record alone: these forms, and
//! nothing else. Which form the schema declares is the member's to judge. The
//! eight of #810's text are refused, as the recorder refuses them, and no
//! harness ever wrote them.
//!
//! **The rebuild through the run needs no rule here.** Its `load` names its
//! `lineage`, and `lineage::chain` follows a `load`'s `lineage` as it follows
//! a serving load's.

use crate::record::{Event, value_at};

/// The nine tables of `state-management-spec-15` section 8, in the order
/// `weaver-trace-Spec` section 3 writes them into a clear.
pub const TABLES: [&str; 9] = [
    "vocabulary",
    "gate_input",
    "state_output",
    "model_output",
    "supervisory",
    "risky_words",
    "tools",
    "settings",
    "routes",
];

/// The other form a clear may take: `routes` alone, where the schema declares
/// none of the eight vocabulary tables.
pub const ROUTES_ALONE: [&str; 1] = ["routes"];

/// The table that either form may name after its own, and never before them.
pub const QUERIES: &str = "queries";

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
        let named = match tables.split_last() {
            Some((last, before)) if last == QUERIES => before,
            _ => &tables[..],
        };
        if named != TABLES && named != ROUTES_ALONE {
            return Err(format!(
                "{at}: a state.clear whose tables are {tables:?}, \
                 neither the nine in their order nor routes alone, \
                 with queries last or not at all"
            ));
        }
    }
    Ok(())
}
