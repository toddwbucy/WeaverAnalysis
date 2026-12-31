//! conforms: analysis-reconstruction-follows-recorded-election
//! conforms: analysis-the-rules-members-cross
//! conforms: analysis-election-declares-what-follows
//! conforms: analysis-projection-splices-verbatim
//! conforms: analysis-sequence-order-preserved
//! conforms: analysis-preload-cuts-and-renames
//!
//! Both preload modes share the raw selector below. Ordinary reconstruction
//! receives the record's rule from preflight; the diagnostic convenience
//! functions retain this crate's fixed election. Neither path re-encodes a
//! selected payload value, and both carry turnless system payloads whole.

use crate::record::{Event, value_at};
use crate::selection::{Election, Mode};

/// One elected kind and the payload key paths read out of it.
#[derive(Debug, Clone)]
pub struct ElectedKind {
    pub kind: &'static str,
    pub paths: &'static [&'static str],
}

/// The election, composed from what `diagnostic-replay-loop` sections 2 and
/// 3 read: `load` for the tee's election the state claim rests on and for
/// the run's turn-context election, which tells the identity step that a
/// flush under `independent` owes no recall (toddwbucy/WeaverAnalysis#16),
/// `model.request` for each generation's rendered contribution and its
/// identity, `model.measurement` for the recorded token path the
/// certification compares against, the resident edits and a fault's case
/// the walk and the identity step read, and the recall's account. A step added to that document widens
/// this election in the act that adds it.
pub const ELECTION: &[ElectedKind] = &[
    ElectedKind {
        kind: "load",
        paths: &["tee", "turn_context"],
    },
    ElectedKind {
        kind: "model.request",
        paths: &["rendered", "template", "sampling"],
    },
    ElectedKind {
        kind: "model.measurement",
        paths: &[
            "input_tokens",
            "output_tokens",
            "model",
            "weights_hash",
            // The engine that drew them, as of 2026-12-30.
            "engine.backend",
            "engine.build.ggml_version",
            "engine.build.ggml_commit",
        ],
    },
    // **The size of the context that the source ran in**, as of 2026-12-30,
    // since a declaration changed since then would replay it in another.
    ElectedKind {
        kind: "model.output",
        paths: &["capacity"],
    },
    // **What a loop asked for**, as of 2026-12-30, by name alone: one that
    // cleared the context and asked for no recall owes none.
    ElectedKind {
        kind: "loop.ask",
        paths: &["ask"],
    },
    // **The four message kinds with `role` and `content`**, per Spec
    // section 3 as of 2026-09-06 and issue #432: a session standing from a
    // preloaded record rebuilds its prefix and its conversation from these
    // pairs through the `identity` and `recall` asks, and the replay loop
    // reads past them untouched, so one election serves both preloads. A
    // restored message is not among them: it crosses whole by
    // `project_with`'s rule, as the identity does (#697).
    ElectedKind {
        kind: "message.system",
        paths: &["role", "content"],
    },
    ElectedKind {
        kind: "message.user",
        paths: &["role", "content"],
    },
    ElectedKind {
        kind: "message.assistant",
        paths: &["role", "content"],
    },
    ElectedKind {
        kind: "message.tool_result",
        paths: &["role", "content"],
    },
    // **The source's two resident edits, with their counts**, as of
    // 2026-09-26 per `diagnostic-replay-loop` section 2: the walk reproduces
    // each where it fell, so a turn after a flush or an elision draws on the
    // resident the source's did, and the counts are what the reproduction
    // is held to.
    ElectedKind {
        kind: "flush",
        paths: &["resident_before", "resident_after"],
    },
    ElectedKind {
        kind: "elision",
        paths: &["from", "to", "resident_before", "resident_after"],
    },
    // **A fault's case**, so the identity step can refuse a source whose
    // open recorded `identity_prefix_unrecorded`: without it the fault never
    // reaches the holdings at all.
    ElectedKind {
        kind: "fault",
        paths: &["case"],
    },
    // **The recall's account**, identities only and bounded, so the
    // destination carries what the source's post-flush input was drawn from
    // for a reader, and the cross-check the loop document names as owed has
    // its evidence the day it lands.
    ElectedKind {
        kind: "recall",
        paths: &["ask", "returned", "count", "seated"],
    },
    // **A turn's close, its envelope alone** (#79): the replay excuses a
    // flush in the turn a `state_lost` fault follows, and that turn may have
    // asked the model nothing. The fault names no turn, so without the close
    // the replay takes an earlier turn for the one that met the loss.
    ElectedKind {
        kind: "turn.closed",
        paths: &[],
    },
];

/// Why a cut refuses before anything is sent, per Spec section 4: the run
/// or the turn is not the record's, named.
#[derive(Debug, Clone, PartialEq)]
pub enum CutRefusal {
    RunNotHeld(String),
    TurnNotHeld {
        run: String,
        turn: u64,
    },
    /// The turn is held and its close is not: a run that died mid-turn, and
    /// a cut inside a generation is what the cut-by-turn rule refuses.
    TurnNotClosed {
        run: String,
        turn: u64,
    },
}

impl std::fmt::Display for CutRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CutRefusal::RunNotHeld(run) => write!(f, "the record holds no run {run:?}"),
            CutRefusal::TurnNotHeld { run, turn } => {
                write!(f, "run {run:?} holds no turn {turn}")
            }
            CutRefusal::TurnNotClosed { run, turn } => {
                write!(f, "run {run:?} holds turn {turn} without its close")
            }
        }
    }
}

/// **The cut**, per Spec section 4 as of 2026-09-04: every event of the
/// record through the named turn's last event in landing order and none
/// after it, which is the turn's close where the record is whole. A run the
/// record does not hold, or a turn that run does not hold, refuses before
/// anything is sent, and a turn is named beside its run because a turn's
/// number recurs across runs.
pub fn cut_through<'a>(
    events: &'a [Event],
    run: &str,
    turn: u64,
) -> Result<&'a [Event], CutRefusal> {
    if !events.iter().any(|event| event.envelope.run == run) {
        return Err(CutRefusal::RunNotHeld(run.to_string()));
    }
    let key = format!("t-{turn}");
    let of_turn = |event: &Event| {
        event.envelope.run == run && event.envelope.turn.as_deref() == Some(key.as_str())
    };
    if !events.iter().any(of_turn) {
        return Err(CutRefusal::TurnNotHeld {
            run: run.to_string(),
            turn,
        });
    }
    // **The cut is the turn's close event**, per Spec section 4: a turn the
    // record holds without its close is a run that died mid-turn, and
    // cutting there would land a generation without its close.
    let close = events
        .iter()
        .rposition(|event| of_turn(event) && event.envelope.kind == "turn.closed")
        .ok_or_else(|| CutRefusal::TurnNotClosed {
            run: run.to_string(),
            turn,
        })?;
    Ok(&events[..=close])
}

/// Every event of the record through the last one of `run`, per Spec section 4
/// as of 2026-12-30: one run picked out of a record that holds many, whole.
pub fn cut_run<'a>(events: &'a [Event], run: &str) -> Result<&'a [Event], CutRefusal> {
    let last = events.iter().rposition(|event| event.envelope.run == run);
    let last = last.ok_or_else(|| CutRefusal::RunNotHeld(run.to_string()))?;
    Ok(&events[..=last])
}

/// The opener's frame: the election whole, with the session it declares
/// being the replayed session's own name, per the contract's section 2.
pub fn render_opener(session: &str) -> String {
    render_opener_for(session, &Election::diagnostic())
}

/// Render the rule actually used by the projection.
pub fn render_opener_for(session: &str, election: &Election) -> String {
    let mut frame = serde_json::json!({"session": session, "election": election}).to_string();
    frame.push('\n');
    frame
}

/// One distillate: the envelope's five members by name and the elected
/// pairs beside them, each value spliced as raw text. Carried as the
/// rendered frame because the value must not pass through a re-encoding on
/// its way to the wire.
#[derive(Debug, Clone)]
pub struct Distillate {
    frame: String,
    carried: Carried,
}

impl Distillate {
    /// The rendered frame, one line, newline-terminated.
    pub fn frame(&self) -> &str {
        &self.frame
    }

    /// What of its event's payload the frame's pairs hold.
    pub fn carried(&self) -> &Carried {
        &self.carried
    }
}

/// What of an event's payload its distillate carried, per
/// `weaver-analysis-Spec` section 2 as of 2026-12-24. **It is taken from the
/// pairs as [`distill`] renders them and from nothing else**, so the account
/// of what a preload dropped (`dropped.rs`) cannot say other than what the
/// stream held: a rule added to the projection moves both or neither.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Carried {
    /// The payload's every member, by the whole-distill rule.
    Whole,
    /// The values at these key paths, each with all beneath it, and nothing
    /// else of the payload. They are the pairs' own keys: an elected path the
    /// payload holds, a keyed `turn.started`'s members, and what the
    /// operator's rules read of the line and its size let through.
    Paths(Vec<String>),
}

/// The projection: every elected event of the record, in the record's
/// landing order, each distilled to its envelope and its elected pairs. No
/// sort and no grouping happens here - the loop's pairing runs in landing
/// order, so a stream that reordered would pair a request with another
/// generation's measurement.
pub fn project(events: &[Event]) -> Vec<Distillate> {
    project_as(events, None)
}

/// The projection landed under another session name, per Spec section 4:
/// every distillate's session member rewritten as it crosses and the run
/// and sequence as recorded, which is what a branch needs because the
/// member bounds every answer to the session its opener declared. `None`
/// keeps the record's own name.
pub fn project_as(events: &[Event], session: Option<&str>) -> Vec<Distillate> {
    project_with(events, session, &Election::diagnostic(), Mode::Diagnostic)
}

/// Both modes use this selector. Unknown elected material remains raw.
pub fn project_with<'a>(
    events: impl IntoIterator<Item = &'a Event>,
    session: Option<&str>,
    election: &Election,
    mode: Mode,
) -> Vec<Distillate> {
    events
        .into_iter()
        .filter_map(|event| distill(event, session, election, mode))
        .collect()
}

/// A preload's stream, and beside it what each event of the record carried
/// into it.
#[derive(Debug, Clone, Default)]
pub struct Projection {
    /// The stream's distillates, in the order they cross.
    pub distillates: Vec<Distillate>,
    /// For each event of the record, its distillate's place.
    of: Vec<Option<usize>>,
}

impl Projection {
    /// What the record's `event`th event carried across, or `None` where it
    /// did not cross.
    pub fn carried(&self, event: usize) -> Option<&Carried> {
        let at = (*self.of.get(event)?)?;
        Some(&self.distillates[at].carried)
    }
}

/// **A preload's stream beside what each event of the record carried into
/// it**: [`project_with`] over `planned`, the events the preflight selected,
/// with each distillate placed at its event among `events`, the record
/// whole. An event the plan left out did not cross: one after a cut, and one
/// off the rebuild's chain.
///
/// **An event is found by where it stands and not by what it says**, since
/// two events of a record may say the same. `planned` borrows from `events`
/// in landing order, as the cut and the chain both keep it, so one walk
/// finds each. An event standing out of that order is looked for from the
/// start, so the order is a cost here and never an answer.
pub fn project_beside<'p>(
    events: &[Event],
    planned: impl IntoIterator<Item = &'p Event>,
    session: Option<&str>,
    election: &Election,
    mode: Mode,
) -> Projection {
    let mut projection = Projection {
        distillates: Vec::new(),
        of: vec![None; events.len()],
    };
    let mut next = 0;
    for event in planned {
        let Some(distillate) = distill(event, session, election, mode) else {
            continue;
        };
        let stands = |held: &Event| std::ptr::eq(held, event);
        let at = events[next..]
            .iter()
            .position(stands)
            .map(|at| next + at)
            .or_else(|| events.iter().position(stands));
        // A plan borrows its events from the record, so each is found. One
        // that is not would be said to have carried nothing while its
        // distillate crossed, so a build that checks stops on it.
        debug_assert!(at.is_some(), "a planned event is one of the record's");
        if let Some(at) = at {
            projection.of[at] = Some(projection.distillates.len());
            next = at + 1;
        }
        projection.distillates.push(distillate);
    }
    projection
}

/// One event distilled, or `None` where it does not cross.
pub fn distill(
    event: &Event,
    session: Option<&str>,
    election: &Election,
    mode: Mode,
) -> Option<Distillate> {
    // **A save point never crosses**, whatever the election, as the tee's
    // `distill` refuses it before the election is consulted, per
    // `weaver-trace-Spec` section 11: it is provenance about holdings,
    // authored after them, and a rebuild that landed it would hold what no
    // restore holds. **Nor does an admin act**, by the same refusal and
    // the same section as of WeaverAgent #771 (2026-12-12): it is admin's
    // record of the agent, which the agent's loop must never read back
    // through a holding.
    if event.envelope.kind == "save_point" || event.envelope.kind == "admin.act" {
        return None;
    }
    let mut selected = std::collections::BTreeMap::new();
    let mut whole = false;
    // **A line of a carried kind crosses under every election**, since an
    // operator's rule runs on each line of its kind (`weaver-trace-Spec`
    // section 11), as of 2026-12-31.
    let read_by_rules = election.carried_of(&event.envelope.kind);
    // **A `turn.path` and a `match` cross as their envelopes only**, a path
    // that a rule names among them (below).
    let envelope_only = matches!(event.envelope.kind.as_str(), "turn.path" | "match");
    // The tee's whole-distill rule, mirrored for a preload: the seated
    // identity and a branch's restored conversation cross whole under
    // every election, per `weaver-trace-Spec` section 11 (#697). **So does
    // a `state.write` in an ordinary reconstruction**, by the same section
    // as of the loop contract's version 3: a value a loop or a seed put
    // into state is the holding a rebuild exists to land. A diagnostic
    // preload keeps its own election, the replay reading no holding of it.
    // **A `state.clear` and a `state.append` cross whole too**, by the
    // same section as of WeaverAgent #810 (2026-12-16) and Spec section
    // 8.3 and 8.5: each is a change of state, and the store's event rows
    // hold it whatever the operator elected, as they hold a write. **So
    // does a `state.change` and a `state.remove`**, by the same section as of
    // WeaverAgent #953 and Spec section 8.9: were a removal left out, what the
    // store holds would bring the row back. **So does a `conversation.set`**,
    // by the same section as of WeaverAgent #819 (2026-12-16) and Spec
    // section 8.8: a channel's current conversation is on the record, and a
    // rebuild needs no restore to find it.
    if (event.envelope.kind == "message.system" && event.envelope.turn.is_none())
        || event.envelope.kind == "message.restored"
        || (mode != Mode::Diagnostic
            && matches!(
                event.envelope.kind.as_str(),
                "state.write"
                    | "state.clear"
                    | "state.append"
                    | "state.change"
                    | "state.remove"
                    | "conversation.set"
            ))
    {
        if let Some(payload) = &event.payload {
            let Ok(members) = serde_json::from_str::<
                std::collections::BTreeMap<String, &serde_json::value::RawValue>,
            >(payload.get()) else {
                return None;
            };
            selected = members;
        }
        whole = true;
    } else {
        let entry = election.keys.iter().find(|e| e.kind == event.envelope.kind);
        // **A `turn.started` holding any of `source`, `loop` and
        // `conversation` crosses with them under every election**, per
        // `weaver-trace-Spec` section 11 as of WeaverAgent #819, B3's tee
        // (#826) and Spec section 8.8: the tee adds the three as pairs
        // before the election, wherever they stand, and keys the start on
        // any of them, a `null` included. A start holding none of them
        // crosses by the election alone, as it does in the tee. The member
        // lands the store's `turn` row from the pairs, and `conversation`
        // is the marker for that row (`weaver-state-Spec` section 3), not
        // for this floor.
        let keyed = mode != Mode::Diagnostic
            && event.envelope.kind == "turn.started"
            && event.payload.as_deref().is_some_and(|p| {
                ["source", "loop", "conversation"]
                    .iter()
                    .any(|member| value_at(p, member).is_some())
            });
        if !election.all_kinds && entry.is_none() && !keyed && read_by_rules.is_none() {
            return None;
        }
        if keyed && let Some(payload) = &event.payload {
            for member in ["source", "loop", "conversation"] {
                if let Some(value) = value_at(payload, member) {
                    selected.insert(member.to_string(), value);
                }
            }
        }
        // **A `turn.path` and a `match` cross by the election as their
        // envelopes only**, per `weaver-trace-Spec` sections 3 and 11 as of
        // WeaverAgent #810 and Spec sections 8.1 and 8.2: the election
        // decides whether the envelope crosses, and no election carries a
        // member of their payloads, paths named for the kind included. A
        // `held` record carries the person's English, and state takes the
        // world's text only through an action's save or append.
        if let (Some(entry), Some(payload), false) = (entry, &event.payload, envelope_only) {
            for path in &entry.paths {
                if let Some(value) = value_at(payload, path) {
                    selected.insert(path.clone(), value);
                }
            }
        }
    }
    let pairs = serde_json::to_string(&selected).expect("raw pairs render");
    let mut envelope = format!(
        "{{\"session\":{},\"run\":{},",
        serde_json::json!(session.unwrap_or(event.envelope.session.as_str())),
        serde_json::json!(event.envelope.run),
    );
    if let Some(turn) = &event.envelope.turn {
        envelope.push_str(&format!("\"turn\":{},", serde_json::json!(turn)));
    }
    envelope.push_str(&format!(
        "\"kind\":{},\"sequence\":{}",
        serde_json::json!(event.envelope.kind),
        serde_json::json!(event.envelope.sequence),
    ));
    let mut frame = format!("{{\"envelope\":{envelope}}},\"pairs\":{pairs}}}\n");
    let mut by_rules = Vec::new();
    if let (Some(paths), Some(payload), false) = (read_by_rules, &event.payload, envelope_only) {
        // **The frame is measured under the record's own session**, as the
        // tee measured it: a rebuild under another name leaves out the same.
        let recorded = &event.envelope.session;
        let own = frame.len() + spelled(recorded) - spelled(session.unwrap_or(recorded));
        by_rules = carry(&mut frame, own, paths, payload, &selected);
    }
    // **What crossed is read off the pairs just rendered**: a payload taken
    // whole above, else the keys `selected` holds, which are the paths whose
    // values were spliced. Nothing here consults the election again.
    let carried = if whole {
        Carried::Whole
    } else {
        Carried::Paths(selected.into_keys().chain(by_rules).collect())
    };
    Some(Distillate { frame, carried })
}

/// The bounds on what the operator's rules add to a frame, each the number of
/// `weaver-trace-Spec` section 11, in bytes: one value as the record spells
/// it, the carried pairs together, the whole frame with its newline and the
/// names of all it may leave out, and the frame past which nothing is added.
const PAIR_BOUND: usize = 61_440;
const PAIRS_BOUND: usize = 131_072;
const FRAME_BOUND: usize = 204_800;
const ELECTED_BOUND: usize = 196_608;
/// What `,"carried":{}` and `,"elided":[]` take beside their entries.
const MEMBERS: usize = 13 + 12;

/// **What the operator's rules read of a line, beside its pairs**, as the tee
/// adds it, per `weaver-analysis-Spec` section 3 as of 2026-12-31: each path
/// that the payload holds and the pairs do not, in the rule's order, in
/// `carried`, or by its name in `elided` where its size or the room of the
/// frame leaves it out. `own` is the frame's length as the record's agent had
/// it. The paths that crossed are given back.
fn carry(
    frame: &mut String,
    own: usize,
    paths: &[String],
    payload: &serde_json::value::RawValue,
    pairs: &std::collections::BTreeMap<String, &serde_json::value::RawValue>,
) -> Vec<String> {
    if own > ELECTED_BOUND {
        return Vec::new();
    }
    let mut read: Vec<(&str, &str)> = Vec::new();
    for path in paths {
        if pairs.contains_key(path) || read.iter().any(|(held, _)| held == path) {
            continue;
        }
        if let Some(value) = value_at(payload, path) {
            read.push((path, value.get()));
        }
    }
    // The names are paid for first, so naming one never passes the bound.
    let names: usize = read.iter().map(|(path, _)| spelled(path) + 1).sum();
    let mut room = FRAME_BOUND
        .saturating_sub(own + MEMBERS + names)
        .min(PAIRS_BOUND);
    let mut carried = std::collections::BTreeMap::new();
    let mut elided = Vec::new();
    for (path, value) in read {
        // Its key, the colon, the value and one comma.
        let size = spelled(path) + 1 + value.len() + 1;
        if value.len() > PAIR_BOUND || size > room {
            elided.push(path);
            continue;
        }
        room -= size;
        carried.insert(path, value);
    }

    frame.truncate(frame.len() - "}\n".len());
    if !carried.is_empty() {
        let pairs: Vec<String> = carried
            .iter()
            .map(|(path, value)| format!("{}:{value}", serde_json::json!(path)))
            .collect();
        frame.push_str(&format!(",\"carried\":{{{}}}", pairs.join(",")));
    }
    if !elided.is_empty() {
        frame.push_str(&format!(",\"elided\":{}", serde_json::json!(elided)));
    }
    frame.push_str("}\n");
    carried.into_keys().map(str::to_owned).collect()
}

/// How many bytes a text takes as a JSON string, its quotes included.
fn spelled(text: &str) -> usize {
    serde_json::json!(text).to_string().len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::parse_record;

    fn record() -> String {
        concat!(
            r#"{"session":"s-1","run":"r-a","sequence":"0","kind":"load","payload":{"tee":{}}}"#, "\n",
            r#"{"session":"s-1","run":"r-a","sequence":"1","kind":"message.system","payload":{"role":"system","content":[{"type":"text","text":"You are Karl."}]}}"#, "\n",
            r#"{"session":"s-1","run":"r-a","turn":"t-1","sequence":"2","kind":"message.user","payload":{"role":"user","content":[{"type":"text","text":"hi"}]}}"#, "\n",
            r#"{"session":"s-1","run":"r-a","turn":"t-1","sequence":"3","kind":"turn.closed","payload":{}}"#, "\n",
            r#"{"session":"s-1","run":"r-a","turn":"t-2","sequence":"4","kind":"message.user","payload":{"role":"user","content":[{"type":"text","text":"more"}]}}"#, "\n",
            r#"{"session":"s-1","run":"r-a","turn":"t-2","sequence":"5","kind":"turn.closed","payload":{}}"#, "\n",
            r#"{"session":"s-1","run":"r-b","sequence":"6","kind":"load","payload":{"tee":{}}}"#, "\n",
            r#"{"session":"s-1","run":"r-b","turn":"t-1","sequence":"7","kind":"turn.closed","payload":{}}"#, "\n",
            r#"{"session":"s-1","run":"r-b","turn":"t-2","sequence":"8","kind":"message.user","payload":{"role":"user","content":[{"type":"text","text":"cut off"}]}}"#, "\n",
        )
        .to_string()
    }

    /// **A branch's restored conversation crosses a preload whole**, as the
    /// identity does, under an election that names nothing of it (#697): a
    /// restore from a preloaded branch rebuilds the inherited exchange from
    /// these pairs, so no election may thin them. The diagnostic election
    /// names the four message kinds and not this one, which is what makes the
    /// rule and not an entry the instrument here.
    ///
    /// Perturbation: drop `message.restored` from `project_with`'s whole-line
    /// rule and the frame crosses with no pairs.
    #[test]
    fn a_restored_message_crosses_a_preload_whole() {
        let record = concat!(
            r#"{"session":"s-1","run":"r-a","sequence":"1","kind":"message.restored","#,
            r#""payload":{"role":"user","content":[{"type":"text","text":"inherited"}]}}"#,
            "\n",
        );
        let frames = project_with(
            &parse_record(record),
            None,
            &crate::selection::Election::diagnostic(),
            Mode::Diagnostic,
        );
        assert_eq!(frames.len(), 1, "the restored row crosses");
        assert!(
            frames[0].frame.contains(
                r#""pairs":{"content":[{"type":"text","text":"inherited"}],"role":"user"}"#
            ),
            "whole, role and content: {}",
            frames[0].frame
        );
    }

    /// **The stream beside its account is the projection's own stream, and
    /// each event keeps its own account**: the distillates are those of
    /// [`project_with`], an event the plan left out carried nothing though
    /// its twin, saying the same, crossed, and an event that crossed whole
    /// says so. A plan handed out of landing order still places each.
    ///
    /// Perturbations: find an event by its kind and sequence and the twin
    /// left out is said to have crossed; drop the search from the start and
    /// the plan out of order loses a place; say `Paths` of a payload taken
    /// whole and the last assertion fails. Each watched.
    #[test]
    fn each_event_carried_what_its_own_distillate_holds() {
        let flush = r#"{"session":"s-1","run":"r-a","sequence":"2","kind":"flush","payload":{"resident_before":3,"resident_after":0,"new":1}}"#;
        let text = [
            r#"{"session":"s-1","run":"r-a","sequence":"0","kind":"load","payload":{"tee":{}}}"#,
            r#"{"session":"s-1","run":"r-a","sequence":"1","kind":"message.system","payload":{"role":"system","new":1}}"#,
            flush,
            flush,
            r#"{"session":"s-1","run":"r-a","sequence":"3","kind":"save_point","payload":{}}"#,
        ]
        .join("\n");
        let events = parse_record(&text);
        let election = Election::diagnostic();
        let beside = |planned: Vec<&Event>| {
            project_beside(&events, planned, None, &election, Mode::Diagnostic)
        };
        let frames = |distillates: &[Distillate]| -> Vec<String> {
            distillates.iter().map(|d| d.frame.clone()).collect()
        };
        let paths = |paths: &[&str]| Carried::Paths(paths.iter().map(|p| p.to_string()).collect());

        // The plan leaves out the first of the two flushes.
        let planned = vec![&events[0], &events[1], &events[3], &events[4]];
        let projection = beside(planned.clone());
        assert_eq!(
            frames(&projection.distillates),
            frames(&project_with(planned, None, &election, Mode::Diagnostic)),
        );
        assert_eq!(projection.carried(0), Some(&paths(&["tee"])));
        assert_eq!(projection.carried(1), Some(&Carried::Whole));
        assert_eq!(projection.carried(2), None, "left out of the plan");
        assert_eq!(
            projection.carried(3),
            Some(&paths(&["resident_after", "resident_before"]))
        );
        assert_eq!(projection.carried(4), None, "a save point never crosses");
        assert_eq!(projection.carried(5), None, "no such event");

        let projection = beside(vec![&events[3], &events[1], &events[0]]);
        assert_eq!(projection.distillates.len(), 3);
        assert!(
            projection.distillates[0]
                .frame
                .contains(r#""kind":"flush""#)
        );
        assert_eq!(projection.carried(0), Some(&paths(&["tee"])));
        assert_eq!(projection.carried(1), Some(&Carried::Whole));
        assert_eq!(projection.carried(2), None);
        assert!(projection.carried(3).is_some());
    }

    /// **A planned event the record does not hold stops a build that
    /// checks**: a plan borrows its events from the record, and one that did
    /// not would cross with no event to stand beside, so the account would
    /// say less than the stream held.
    ///
    /// Perturbation: drop the assertion and this fails, the projection
    /// returned. Watched.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a planned event is one of the record's")]
    fn a_planned_event_the_record_does_not_hold_stops_a_checked_build() {
        let events = parse_record(&record());
        let others = parse_record(&record());
        let election = Election::diagnostic();
        project_beside(&events, [&others[0]], None, &election, Mode::Diagnostic);
    }

    /// **The cut is the named turn's last event in landing order**, per
    /// Spec section 4: everything through it crosses and nothing after, a
    /// run or turn the record does not hold refuses naming it.
    ///
    /// Perturbation: return the whole record from `cut_through` and the
    /// count assertion fails, events past the turn crossing. Watched under
    /// exactly that change.
    #[test]
    fn the_cut_projects_through_the_turns_last_event_and_none_after() {
        let text = record();
        let events = parse_record(&text);
        let through = cut_through(&events, "r-a", 1).expect("the cut exists");
        assert_eq!(through.len(), 4, "the load, the prefix, and turn one whole");
        assert_eq!(
            through.last().unwrap().envelope.sequence,
            "3",
            "turn one's close"
        );
        assert_eq!(
            cut_through(&events, "r-zz", 1).err(),
            Some(CutRefusal::RunNotHeld("r-zz".into()))
        );
        assert_eq!(
            cut_through(&events, "r-a", 9).err(),
            Some(CutRefusal::TurnNotHeld {
                run: "r-a".into(),
                turn: 9
            })
        );
        // A turn held without its close refuses distinctly: a run that
        // died mid-turn is a cut inside a generation.
        assert_eq!(
            cut_through(&events, "r-b", 2).err(),
            Some(CutRefusal::TurnNotClosed {
                run: "r-b".into(),
                turn: 2
            })
        );
    }

    /// **The rename touches the envelope's session alone**, per Spec
    /// section 4: every distillate carries the new name with its run and
    /// sequence as recorded, and no name is given, the record's stands.
    ///
    /// Perturbation: drop the rewrite in `project_as` and the first
    /// assertion fails, a distillate keeping the record's name under an
    /// opener that declared another. Watched under exactly that change.
    #[test]
    fn the_rename_rewrites_the_session_and_nothing_else() {
        let text = record();
        let events = parse_record(&text);
        let renamed = project_as(&events, Some("s-2"));
        assert!(!renamed.is_empty());
        for distillate in &renamed {
            assert!(
                distillate.frame.contains("\"session\":\"s-2\""),
                "{}",
                distillate.frame
            );
            assert!(
                !distillate.frame.contains("s-1"),
                "the record's name is gone"
            );
        }
        assert!(
            renamed[0].frame.contains("\"run\":\"r-a\""),
            "the run is as recorded"
        );
        let kept = project(&events);
        assert!(
            kept[0].frame.contains("\"session\":\"s-1\""),
            "no name given, the record's stands"
        );
    }

    /// **The election names the four message kinds with role and content**,
    /// per Spec section 3 as of 2026-09-06, so a restoring open has the
    /// pairs it rebuilds from.
    ///
    /// Perturbation: drop a message kind from `ELECTION` and its distillate
    /// carries no pairs, the assertion on `content` failing. Watched under
    /// exactly that removal.
    #[test]
    fn the_election_carries_the_conversation_for_the_open() {
        let text = record();
        let events = parse_record(&text);
        let out = project(&events);
        let user = out
            .iter()
            .find(|d| d.frame.contains("\"kind\":\"message.user\""))
            .expect("the user message crosses");
        assert!(user.frame.contains("\"role\":\"user\""));
        assert!(
            user.frame.contains("\"content\":["),
            "the content crosses spliced"
        );
        let system = out
            .iter()
            .find(|d| d.frame.contains("\"kind\":\"message.system\""))
            .expect("the prefix crosses");
        assert!(system.frame.contains("You are Karl."));
    }
}
