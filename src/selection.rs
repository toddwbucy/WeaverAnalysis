//! conforms: analysis-reconstruction-follows-recorded-election
//! conforms: analysis-the-rules-members-cross
//! conforms: analysis-preload-validates-before-opener
//! conforms: analysis-diagnostic-requires-distinct-destination
//!
//! Independent reading of the recorded tee rule, per analysis Spec sections 3-4.
//! No writer type is linked here: the record's snake_case representation is
//! trace Spec section 3's, while the selection semantics are section 11's.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};

use crate::record::{Event, value_at};
use crate::refusal::Refusal;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(remote = "Self")]
pub struct ElectedKind {
    pub kind: String,
    pub paths: Vec<String>,
}
crate::record::object_only!(ElectedKind, serialize);

/// No deserialization defaults: absence is missing evidence, not an election.
/// **`carried` alone may be absent**, in a record from before the operator's
/// rules, and it is then the same as empty: no rule reads a line.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(remote = "Self")]
pub struct Election {
    pub all_kinds: bool,
    pub keys: Vec<ElectedKind>,
    /// What the operator's rules read, each kind with its paths in the order
    /// that a frame's room is spent in. The opener names it where it holds
    /// something.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<ElectedKind>,
}
crate::record::object_only!(Election, serialize);

/// A rule as it selects: `all_kinds`, each elected kind's paths in any order,
/// and each carried kind's in the recorded one.
type Effective<'a> = (
    bool,
    BTreeMap<&'a str, BTreeSet<&'a str>>,
    BTreeMap<&'a str, Vec<&'a str>>,
);

impl Election {
    pub fn diagnostic() -> Self {
        Self {
            all_kinds: false,
            keys: crate::project::ELECTION
                .iter()
                .map(|entry| ElectedKind {
                    kind: entry.kind.to_string(),
                    paths: entry.paths.iter().map(|path| (*path).to_string()).collect(),
                })
                .collect(),
            carried: Vec::new(),
        }
    }

    /// What the operator's rules read of a kind, or `None` where none does.
    pub fn carried_of(&self, kind: &str) -> Option<&[String]> {
        let entry = self.carried.iter().find(|entry| entry.kind == kind)?;
        Some(&entry.paths)
    }

    /// Resolve first-match precedence BEFORE disregarding order and repeated
    /// paths. Sorting or merging duplicate kinds changes the recorded rule.
    /// **The order of a carried kind's paths is kept**: the room of a frame is
    /// spent in it, so another order may leave out another path.
    fn effective(&self) -> Effective<'_> {
        let mut keys = BTreeMap::new();
        for entry in &self.keys {
            keys.entry(entry.kind.as_str())
                .or_insert_with(|| entry.paths.iter().map(String::as_str).collect());
        }
        let mut carried = BTreeMap::new();
        for entry in &self.carried {
            carried.entry(entry.kind.as_str()).or_insert_with(|| {
                let mut paths: Vec<&str> = Vec::new();
                for path in &entry.paths {
                    if !paths.contains(&path.as_str()) {
                        paths.push(path);
                    }
                }
                paths
            });
        }
        (self.all_kinds, keys, carried)
    }

    /// Whether the rule carries a turn's close.
    fn closes(&self) -> bool {
        self.all_kinds
            || self.keys.iter().any(|entry| entry.kind == CLOSED)
            || self.carried_of(CLOSED).is_some()
    }

    /// Whether two runs of one chain were kept under one rule. **One
    /// difference is allowed**, as of 2026-12-29: a `turn.closed` named with
    /// no paths, which an agent that keeps its state's changes on the drive
    /// adds to every rule and an older one did not.
    fn agrees(&self, other: &Self) -> bool {
        let bare = |rule: &Self| {
            let entry = rule.keys.iter().find(|entry| entry.kind == CLOSED);
            entry.is_none_or(|entry| entry.paths.is_empty())
        };
        let but_closed = |rule: &Self| {
            let (all, keys, carried) = rule.effective();
            let carried = carried.into_iter().map(|(kind, paths)| {
                let paths: Vec<String> = paths.into_iter().map(str::to_owned).collect();
                (kind.to_owned(), paths)
            });
            let owned = |(kind, paths): (&str, BTreeSet<&str>)| {
                let paths: BTreeSet<String> = paths.into_iter().map(str::to_owned).collect();
                (kind.to_owned(), paths)
            };
            let keys = keys.into_iter().filter(|(kind, _)| *kind != CLOSED);
            (
                all,
                keys.map(owned).collect::<BTreeMap<_, _>>(),
                carried.collect::<BTreeMap<_, _>>(),
            )
        };
        self.effective() == other.effective()
            || (!self.all_kinds
                && bare(self)
                && bare(other)
                && but_closed(self) == but_closed(other))
    }
}

const CLOSED: &str = "turn.closed";

/// Which preload the command selected, per Spec section 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Ordinary reconstruction: the recorded election over the lineage chain.
    Recorded,
    /// A play-on's second stream: the recorded election over what a run landed
    /// over its save point (`over.rs`).
    OverSavePoint,
    /// The replay's input: this crate's election over the record as recorded.
    Diagnostic,
}

pub struct Prepared<'a> {
    /// What the projection reads: the lineage chain of the selected prefix in
    /// ordinary mode, the selected prefix whole in diagnostic mode.
    pub events: Vec<&'a Event>,
    pub source: &'a str,
    pub destination: &'a str,
    pub election: Election,
    pub mode: Mode,
}

/// Complete semantic preflight before the composition root can dial. **A cut
/// names a run, and a turn of it or none**, which is the run whole. It
/// bounds session and rule evidence; diagnostic mode does not manufacture a
/// missing source rule, but carries that absence onward for certification.
pub fn preflight<'a>(
    events: &'a [Event],
    diagnostic: bool,
    destination: Option<&'a str>,
    cut: Option<(&str, Option<u64>)>,
) -> Result<Prepared<'a>, Refusal> {
    let record = events;
    // **A diagnostic cut is what a replay of that turn is fed**, per Spec
    // section 15: one run, and the prompt it opened under.
    let (events, replayed) = match cut {
        Some((run, turn)) if diagnostic => {
            let fed = match turn {
                // A turn with no `model.request` holds nothing to replay.
                Some(turn) => crate::replay::fed(events, run, turn).and_then(|fed| {
                    crate::replay::asked(&fed, &format!("t-{turn}"))?;
                    Ok(fed)
                }),
                None => crate::replay::fed_whole(events, run),
            };
            (
                events,
                Some(fed.map_err(|refused| Refusal::of(refused.reason, refused.why))?),
            )
        }
        Some((run, turn)) => {
            let prefix = match turn {
                Some(turn) => crate::project::cut_through(events, run, turn),
                None => crate::project::cut_run(events, run),
            };
            (prefix.map_err(|why| why.to_string())?, None)
        }
        None => {
            // A diagnostic preload with no cut is fed every run it is given.
            if diagnostic {
                if let Some(run) = crate::lineage::played_on(events).first() {
                    crate::lineage::can_go_back(events, run)?;
                }
                crate::lineage::does_not_say(events, |_| true)?;
                // Each run by itself, since each had a context of its own.
                let mut runs: Vec<Vec<&Event>> = Vec::new();
                let mut place: HashMap<&str, usize> = HashMap::new();
                for event in events {
                    let at = *place.entry(&event.envelope.run).or_insert(runs.len());
                    if at == runs.len() {
                        runs.push(Vec::new());
                    }
                    runs[at].push(event);
                }
                for own in &runs {
                    crate::replay::context_known(own)
                        .map_err(|refused| Refusal::of(refused.reason, refused.why))?;
                }
            }
            (events, None)
        }
    };
    let selected = replayed.unwrap_or_else(|| events.iter().collect());
    let source = selected
        .first()
        .ok_or_else(|| "the record holds no event".to_owned())?
        .envelope
        .session
        .as_str();
    if source.is_empty()
        || selected
            .iter()
            .any(|event| event.envelope.session != source)
    {
        return Err("the selected prefix must hold one nonempty source session"
            .to_owned()
            .into());
    }
    if destination == Some("") {
        return Err("the destination must be nonempty".to_owned().into());
    }
    if (diagnostic || cut.is_some()) && (destination.is_none() || destination == Some(source)) {
        return Err(
            "diagnostic projection and a cut require --as distinct from the source session"
                .to_owned()
                .into(),
        );
    }
    // **Ordinary mode rebuilds along the lineage**, per section 4 as of
    // 2026-12-11: the chain is taken before the rule, so the rule is read over
    // what lands and a run off the chain neither lands nor refuses.
    let (events, election, mode) = if diagnostic {
        (selected, Election::diagnostic(), Mode::Diagnostic)
    } else {
        // A cut names its run. Without one the rebuild is of the agent.
        let events = match cut {
            Some(_) => events,
            None => {
                crate::lineage::does_not_say(record, |_| true)?;
                crate::lineage::own(events)
            }
        };
        let chain = crate::lineage::chain(events)?;
        // Asked of the whole record, since the cut may end before the other
        // run goes on.
        let on = |run: &str| chain.iter().any(|event| event.envelope.run == run);
        crate::lineage::does_not_say(record, on)?;
        crate::clear::check(events, &chain)?;
        let (election, without) = recorded(&chain)?;
        // A run whose own rule carried no close had none in its state.
        let chain = chain
            .into_iter()
            .filter(|event| {
                event.envelope.kind != CLOSED || !without.contains(event.envelope.run.as_str())
            })
            .collect();
        (chain, election, Mode::Recorded)
    };
    Ok(Prepared {
        events,
        source,
        destination: destination.unwrap_or(source),
        election,
        mode,
    })
}

/// The one rule of the chain's runs, and those of them whose own rule carried
/// no close of a turn.
pub(crate) fn recorded<'a>(events: &[&'a Event]) -> Result<(Election, BTreeSet<&'a str>), String> {
    let mut runs: BTreeMap<&str, Election> = BTreeMap::new();
    let mut held: Option<Election> = None;
    for event in events {
        let run = event.envelope.run.as_str();
        if event.envelope.kind == "load" {
            let rule = event
                .payload
                .as_deref()
                .and_then(|payload| value_at(payload, "tee"))
                .ok_or_else(|| format!("run {run:?} load lacks tee election evidence"))?;
            let rule: Election = serde_json::from_str(rule.get())
                .map_err(|why| format!("run {run:?} load.tee is malformed: {why}"))?;
            if let Some(previous) = runs.get(run)
                && previous.effective() != rule.effective()
            {
                return Err(format!(
                    "run {run:?} has conflicting duplicate load.tee evidence"
                ));
            }
            if let Some(previous) = &held
                && !previous.agrees(&rule)
            {
                return Err(format!(
                    "run {run:?} has a different effective election in the selected prefix"
                ));
            }
            if held
                .as_ref()
                .is_none_or(|held| rule.closes() && !held.closes())
            {
                held = Some(rule.clone());
            }
            runs.insert(run, rule);
        } else if !runs.contains_key(run) {
            return Err(format!("run {run:?} event precedes its governing load.tee"));
        }
    }
    let held = held.ok_or("the selected prefix lacks load.tee election evidence")?;
    let without = runs.iter().filter(|(_, rule)| !rule.closes());
    Ok((held, without.map(|(run, _)| *run).collect()))
}
