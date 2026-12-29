//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! The runs a record holds, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-02: one entry per run, in the order each run first landed, each
//! member read from the record and absent where the record lacks it.
//!
//! **It is the index every per-run reading selects from**, and the front
//! end's picker: which runs a copy holds, which loop composed each, whether
//! each is whole, and its digest when it is. It refuses nothing a record can
//! hold, because a record of several runs, a partial run, or a run written
//! before a member existed are each a record a reader must be able to list.
//!
//! **Whole means the drain holds the run from its `load` to its `unload`**:
//! its first line is its `load`, its `unload` landed, and nothing of it came
//! after. The digest is sha256 over the run's own lines as drained, each with
//! its newline, the rule the `signals` summary's digest follows, and it is
//! present only for a whole run.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::lost::{Loss, Losses};
use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};
use crate::turns::Turns;

/// One run as the index reports it.
#[derive(Debug, Default, Serialize)]
pub struct Entry {
    pub run: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The `load` event's `composer`, as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composer: Option<Box<RawValue>>,
    /// The `load` event's `declaration` digest, as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaration: Option<Box<RawValue>>,
    /// The `load` event's `lineage`, present where the run stood from a save
    /// point, as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lineage: Option<Box<RawValue>>,
    /// The `load` event's `changes`, present where the run began with turns of
    /// a crashed run, as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changes: Option<Box<RawValue>>,
    pub loaded: bool,
    pub unloaded: bool,
    pub whole: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// The distinct turns the run's lines name.
    pub turns: usize,
    /// The three kinds `turns` is made of, per `turns.rs`: the loop's, the
    /// unload's own wind-down, and those the record does not settle, which
    /// are the last turn where it does not say which it is and an earlier
    /// turn in the wind-down's shape. They sum to `turns`, and are absent
    /// for a replay.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loop_turns: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind_down_turns: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsettled_turns: Option<usize>,
    /// The measured generations: each `model.measurement` whose drawn tokens
    /// read, which is each entry `signals` writes for this run.
    pub generations: usize,
    /// Where the run's state stopped receiving its events, per `lost.rs`,
    /// absent where the record says of no loss.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_lost: Option<Loss>,
    #[serde(skip)]
    held: Held,
}

#[derive(Debug, Default)]
struct Held {
    lines: usize,
    first_was_load: bool,
    after_unload: bool,
    hash: Sha256,
    turns: Turns,
    losses: Losses,
}

// The index admits a line with no session, as the signals reader does: a
// record written before the envelope carried one is still a record of runs.
#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Line {
    sequence: String,
    session: Option<String>,
    run: String,
    turn: Option<String>,
    kind: String,
    payload: Option<Box<RawValue>>,
}
crate::record::object_only!(Line);

/// The index, gathered on the drain.
#[derive(Debug, Default)]
pub struct Inventory {
    pub runs: Vec<Entry>,
    at: BTreeMap<String, usize>,
}

impl Inventory {
    fn observe(&mut self, line: Line, raw: &str) {
        let at = *self.at.entry(line.run.clone()).or_insert_with(|| {
            self.runs.push(Entry {
                run: line.run.clone(),
                ..Entry::default()
            });
            self.runs.len() - 1
        });
        let entry = &mut self.runs[at];
        let held = &mut entry.held;
        if held.lines == 0 {
            held.first_was_load = line.kind == "load";
        }
        held.lines += 1;
        held.hash.update(raw.as_bytes());
        if entry.unloaded {
            held.after_unload = true;
        }
        if entry.session.is_none() {
            entry.session = line.session;
        }
        let payload = line.payload.as_deref();
        held.turns
            .observe(&line.kind, line.turn.as_deref(), &line.sequence, payload);
        held.losses
            .observe(&line.kind, line.turn.as_deref(), &line.sequence, payload);
        let spliced = |key: &str| {
            payload
                .and_then(|p| value_at(p, key))
                .filter(|v| v.get() != "null")
                .map(RawValue::to_owned)
        };
        match line.kind.as_str() {
            "load" if !entry.loaded => {
                entry.loaded = true;
                entry.composer = spliced("composer");
                entry.declaration = spliced("declaration");
                entry.lineage = spliced("lineage");
                entry.changes = spliced("changes");
            }
            "unload" => entry.unloaded = true,
            "model.measurement" => {
                let reads = payload
                    .and_then(|p| value_at(p, "output_tokens"))
                    .is_some_and(|v| serde_json::from_str::<Vec<u32>>(v.get()).is_ok());
                if reads {
                    entry.generations += 1;
                }
            }
            _ => {}
        }
    }

    /// The entries, each closed: its turn count, whether it is whole, and its
    /// digest where it is.
    pub fn finish(mut self) -> Vec<Entry> {
        for entry in &mut self.runs {
            let held = std::mem::take(&mut entry.held);
            entry.turns = held.turns.count();
            entry.state_lost = held.losses.loss();
            let counts = held.turns.counts();
            entry.loop_turns = counts.map(|c| c.looped);
            entry.wind_down_turns = counts.map(|c| c.wind_down);
            entry.unsettled_turns = counts.map(|c| c.unsettled);
            entry.whole =
                held.first_was_load && entry.loaded && entry.unloaded && !held.after_unload;
            if entry.whole {
                entry.digest = Some(format!("{:x}", held.hash.finalize()));
            }
        }
        self.runs
    }
}

impl Reader for Inventory {
    fn event(&mut self, _event: &Event) -> Step {
        Step::Continue
    }

    fn line(&mut self, line: &str) -> Step {
        let Ok(parsed) = serde_json::from_str::<Line>(line) else {
            return Step::NotRead;
        };
        self.observe(parsed, line);
        Step::Continue
    }

    fn asks_session(&self) -> bool {
        false
    }
}
