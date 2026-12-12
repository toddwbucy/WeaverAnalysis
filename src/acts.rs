//! conforms: analysis-admin-acts-are-read
//!
//! **The admin acts a record carries, with their times**, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-12: each `admin.act` line
//! the harness wrote, in landing order, and one summary per verb across the
//! record's runs. The kind is `weaver-trace-Spec` section 3's, as WeaverAgent
//! #771 merged it on 2026-12-12: admin composes one record when an act ends,
//! and the harness writes it at a later load, turnless and directly after
//! `load`. So the line's envelope says when the harness wrote it, and the
//! payload's four clocks say when the act ran.
//!
//! **An act's time is its monotonic pair**, `ended_monotonic_ns` less
//! `started_monotonic_ns` in whole milliseconds rounded down, as the trace
//! Spec tells a reader to take it and as the floor's `elapsed_ms` does. The
//! wall clock may step, so its two readings are reported as written and never
//! subtracted.
//!
//! **An act that stands twice is one act.** A load that wrote its records and
//! did not answer `Ready` hands them again, so the same `act` can stand at two
//! places. It is reported once, at its first standing, with `stood` counting
//! the standings. Two standings of one `act` whose records are not the same
//! bytes are refused: the harness writes every record in the floor's one
//! rendering, so a record handed again is spelled again exactly.
//!
//! **An `admin.act` event whose payload is not an act record refuses**,
//! naming its run and sequence: the harness judged every record against the
//! floor before it wrote it, so a malformed one is a defect of the record and
//! not an act to report. A payload that is not a JSON object is refused with
//! it. A line that is not an event at all is skipped, as
//! the drain skips it for every reader (section 2), since without a parsed
//! envelope no kind is known to have been written. A member
//! this reader does not know is passed over, by section 2's reader rule, and
//! no verb list is checked, so a verb admin gains later is read as any other.
//! A record of runs carrying no act answers a total of none.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::record::Event;
use crate::stream::{Reader, Step};

/// The kind this reader reads.
pub const KIND: &str = "admin.act";

/// The members this reader needs of an act record, by the floor's names. The
/// rest of the record (`command`, `uid`, `inputs`, `boot`) is read by no
/// reading here, so a record lacking one is not refused for it.
#[derive(Deserialize)]
struct Payload {
    act: String,
    verb: String,
    #[serde(default)]
    answer: Option<String>,
    #[serde(default)]
    refused: Option<String>,
    #[serde(default)]
    run: Option<String>,
    #[serde(default)]
    save_point: Option<String>,
    started_wall_ms: u64,
    ended_wall_ms: u64,
    started_monotonic_ns: String,
    ended_monotonic_ns: String,
}

/// One act, as the reading reports it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Act {
    /// Always `act`, telling this line from a summary.
    pub line: &'static str,
    pub act: String,
    pub verb: String,
    /// The lifecycle answer's kind, where the act answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    /// The lifecycle refusal's word, where the act refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// The run the act stood or directed, which may be another run than the
    /// one that carries the line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_point: Option<String>,
    /// The run whose `load` carried the act's first standing.
    pub carried_by: String,
    /// That standing's sequence, as the record spelled it.
    pub sequence: String,
    pub started_wall_ms: u64,
    pub ended_wall_ms: u64,
    /// The act's time on the monotonic clock, whole milliseconds rounded
    /// down.
    pub elapsed_ms: u64,
    /// How many times the record holds the act.
    pub stood: usize,
}

/// One verb's acts across the record.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VerbSummary {
    /// Always `verb`.
    pub line: &'static str,
    pub verb: String,
    /// Distinct acts, each counted once however often it stood.
    pub acts: usize,
    pub answered: usize,
    pub refused: usize,
    pub elapsed_ms: Elapsed,
}

/// The least, the most and the sum of a verb's act times, in milliseconds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Elapsed {
    pub min: u64,
    pub max: u64,
    pub total: u64,
}

/// The record's whole count, the reading's last line, present whether or not
/// any act stood.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Total {
    /// Always `total`.
    pub line: &'static str,
    /// Distinct acts.
    pub acts: usize,
    /// Every `admin.act` line, a repeated standing included.
    pub standings: usize,
}

/// The reader, gathered on the drain.
#[derive(Debug, Default)]
pub struct Acts {
    /// Every run drained, in the order each first landed.
    pub runs: Vec<String>,
    landed: std::collections::BTreeSet<String>,
    acts: Vec<Act>,
    /// Each act's first standing: its index in `acts` and its payload as the
    /// record spelled it, which a later standing must equal byte for byte.
    seen: BTreeMap<String, (usize, String)>,
    standings: usize,
}

impl Acts {
    /// The acts in landing order.
    pub fn acts(&self) -> &[Act] {
        &self.acts
    }

    /// One summary per verb, in the verbs' sorted order.
    pub fn summaries(&self) -> Vec<VerbSummary> {
        let mut by_verb: BTreeMap<&str, VerbSummary> = BTreeMap::new();
        for act in &self.acts {
            let summary = by_verb
                .entry(act.verb.as_str())
                .or_insert_with(|| VerbSummary {
                    line: "verb",
                    verb: act.verb.clone(),
                    acts: 0,
                    answered: 0,
                    refused: 0,
                    elapsed_ms: Elapsed {
                        min: act.elapsed_ms,
                        max: act.elapsed_ms,
                        total: 0,
                    },
                });
            summary.acts += 1;
            if act.answer.is_some() {
                summary.answered += 1;
            } else {
                summary.refused += 1;
            }
            summary.elapsed_ms.min = summary.elapsed_ms.min.min(act.elapsed_ms);
            summary.elapsed_ms.max = summary.elapsed_ms.max.max(act.elapsed_ms);
            summary.elapsed_ms.total += act.elapsed_ms;
        }
        by_verb.into_values().collect()
    }

    pub fn total(&self) -> Total {
        Total {
            line: "total",
            acts: self.acts.len(),
            standings: self.standings,
        }
    }
}

/// A monotonic reading as the trace spells it: the decimal spelling of a
/// `u64`, no sign and no leading zero but a lone `0`.
fn decimal(text: &str) -> Option<u64> {
    let value: u64 = text.parse().ok()?;
    (value.to_string() == text).then_some(value)
}

fn read(event: &Event) -> Result<(Act, String), String> {
    let envelope = &event.envelope;
    let at = format!("run {} sequence {}", envelope.run, envelope.sequence);
    let payload = event
        .payload
        .as_deref()
        .ok_or_else(|| format!("{at}: an admin.act carries no record"))?;
    // **An act record is an object.** Serde reads a struct from a positional
    // array as well, member by member in declaration order, which would take
    // an array naming no member for a record.
    if !payload.get().trim_start().starts_with('{') {
        return Err(format!(
            "{at}: an admin.act is not an act record: not an object"
        ));
    }
    let record: Payload = serde_json::from_str(payload.get())
        .map_err(|why| format!("{at}: an admin.act is not an act record: {why}"))?;
    if record.act.len() != 16
        || !record
            .act
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!(
            "{at}: an admin.act's act is not 16 lowercase hexadecimal characters"
        ));
    }
    if record.answer.is_some() == record.refused.is_some() {
        return Err(format!(
            "{at}: an admin.act names not exactly one of answer and refused"
        ));
    }
    let (Some(started), Some(ended)) = (
        decimal(&record.started_monotonic_ns),
        decimal(&record.ended_monotonic_ns),
    ) else {
        return Err(format!(
            "{at}: an admin.act's monotonic readings are not decimal integers"
        ));
    };
    let Some(elapsed) = ended.checked_sub(started) else {
        return Err(format!(
            "{at}: an admin.act's monotonic end is before its start"
        ));
    };
    // **A standing is compared as the record spelled it**: the harness writes
    // every act in the floor's one rendering, so a record handed again is the
    // same bytes, and a member this reader does not know is compared without
    // being parsed.
    let value = payload.get().to_string();
    Ok((
        Act {
            line: "act",
            act: record.act,
            verb: record.verb,
            answer: record.answer,
            refused: record.refused,
            run: record.run,
            save_point: record.save_point,
            carried_by: envelope.run.clone(),
            sequence: envelope.sequence.clone(),
            started_wall_ms: record.started_wall_ms,
            ended_wall_ms: record.ended_wall_ms,
            elapsed_ms: elapsed / 1_000_000,
            stood: 1,
        },
        value,
    ))
}

impl Reader for Acts {
    fn event(&mut self, event: &Event) -> Step {
        let run = &event.envelope.run;
        if self.landed.insert(run.clone()) {
            self.runs.push(run.clone());
        }
        if event.envelope.kind != KIND {
            return Step::Continue;
        }
        let (act, value) = match read(event) {
            Ok(read) => read,
            Err(why) => return Step::Refuse(why),
        };
        self.standings += 1;
        if let Some((index, first)) = self.seen.get(&act.act) {
            let earlier = &mut self.acts[*index];
            if *first != value {
                return Step::Refuse(format!(
                    "act {} stands at run {} sequence {} and at run {} sequence {} with different records",
                    act.act, earlier.carried_by, earlier.sequence, act.carried_by, act.sequence
                ));
            }
            earlier.stood += 1;
            return Step::Continue;
        }
        self.seen.insert(act.act.clone(), (self.acts.len(), value));
        self.acts.push(act);
        Step::Continue
    }
}
