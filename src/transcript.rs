//! conforms: analysis-spec-15-records-are-read
//! conforms: analysis-feed-says-every-break
//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! One run's transcript, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-02: its turn boundaries, its messages and its generations, one
//! JSON line each, in the order the record landed them.
//!
//! **It is the text a front end shows above the series.** Each message
//! crosses with its `role` and `content` as the record spelled them, and each
//! generation with the `emission` its `model.output` carried. A generation
//! line also carries `generation`, its index among the entries `signals`
//! writes for the run, counted the same way: a measurement whose drawn
//! tokens read is an entry, and one whose tokens do not read is not. So the
//! transcript and the series join on the run and that index, with no
//! alignment of tokens to characters, which the record does not carry and
//! this crate does not derive.
//!
//! **Each generation line stands where its `model.output` landed**, and the
//! measurement that closes it fills in its index, its token count and its own
//! sequence as `measured`. A generation whose measurement never landed still
//! shows its text, with no index, since `signals` wrote no entry for it, and
//! a measurement with no output before it in its turn stands where it landed.
//! **An output before a `model.request` or a `load` is none of a measurement
//! after it**, as of 2026-12-30.
//!
//! **A generation line carries what its measurement prefilled and how long
//! each phase took**, as of 2026-12-22: `input_count`, and `prefill_ns` and
//! `decode_ns` as the record spelled them. It also carries the context's
//! resident chain, printed and never judged: `resident` from its output,
//! `resident_before` from the record's last count for the same context, and
//! `residual`, the first less the second and both token counts. Spec section
//! 5 says when no count stands.
//!
//! **The records `state-management-spec-15` adds are read as section 8 of the
//! Spec says**, as of WeaverAgent #810 (2026-12-16). A `turn.path` and a
//! `match` stand where they landed, their members spliced as the record
//! spelled them under `record`, and a `match` carries VB-TIME's figure read
//! from the record alone. A `state.write` or a `state.append` a match names
//! by `causal_parent` stands directly under that match, naming it, and an
//! append no match names stands where it landed. A write no match names is a
//! loop's or an install's and is not this section's. The hold's state table
//! is held: an end with no `held`, a second end, or any record but a `fault`
//! between a `held` and its end refuses, naming the run and the sequence.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::changes;
use crate::feed::Break;
use crate::input::BreakEntry;
use crate::lost::{Losses, Short, is_loss};
use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};
use crate::turns::{TurnKind, Turns};

/// One line of the transcript.
#[derive(Debug, Serialize)]
pub struct Line {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    /// On every line that names a turn that is not a loop's, or not known
    /// to be: `wind_down` or `unsettled`, per `turns.rs`. A line that names
    /// no turn carries none, though it counted for an open bracket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_kind: Option<TurnKind>,
    /// On every line that names a turn whose state lacked events of the
    /// record, or may have, per `lost.rs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_short: Option<Short>,
    /// The envelope's sequence: every line's but a break's, which stands
    /// where no event did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emission: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_utf8: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_count: Option<usize>,
    /// The sequence of the measurement that closed the generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<String>,
    /// How many token identifiers the measurement's `input_tokens` holds:
    /// what the generation prefilled, the turn's delta.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_count: Option<usize>,
    /// The measurement's `timings.prefill_ns`, as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefill_ns: Option<Box<RawValue>>,
    /// The measurement's `timings.decode_ns`, as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decode_ns: Option<Box<RawValue>>,
    /// `model.output`'s `resident`: the context's token count as the
    /// generation closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resident: Option<u64>,
    /// The same context's resident count the record last stated before this
    /// generation: the `resident` of its previous generation, or the
    /// `resident_after` of a `flush` or an `elision` of it, whichever landed
    /// later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resident_before: Option<u64>,
    /// `resident`, less `resident_before`, `input_count` and
    /// `output_count`, printed and never judged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub residual: Option<i64>,
    /// The run of a line from another run: the next run's `load` that names
    /// this run as its `prior_run`, shown where a `held` has no end. On a
    /// `break` line, the run whose file holds the break.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// The envelope's `causal_parent`, on a `match` line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub causal_parent: Option<String>,
    /// The members of a Spec 15 record, each spliced as the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<BTreeMap<String, Box<RawValue>>>,
    /// VB-TIME's figure for one match: the envelope's `monotonic_ns`, less
    /// `started_ns`, less `script_ns` and `translate_ns` where they stand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vb_time_ns: Option<u64>,
    /// On a save or an append, the sequence of the match that names it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub named_by: Option<String>,
    /// On a save or an append a match names: `landed` where the match acted,
    /// `refused` where it failed `save_refused` or `append_refused`. On a
    /// loop's change, what its ask says came of it, per `changes.rs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landing: Option<&'static str>,
    /// The word of the refusal of a loop's change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// On a `break` line, the break as the header's `feeds` carries it.
    #[serde(rename = "break", skip_serializing_if = "Option::is_none")]
    pub said: Option<BreakEntry>,
}

impl Line {
    fn new(kind: &str, turn: Option<String>, sequence: String) -> Self {
        Self {
            kind: kind.to_string(),
            turn,
            turn_kind: None,
            state_short: None,
            sequence: Some(sequence),
            role: None,
            content: None,
            close: None,
            generation: None,
            emission: None,
            invalid_utf8: None,
            finish: None,
            output_count: None,
            measured: None,
            input_count: None,
            prefill_ns: None,
            decode_ns: None,
            resident: None,
            resident_before: None,
            residual: None,
            run: None,
            causal_parent: None,
            record: None,
            vb_time_ns: None,
            named_by: None,
            landing: None,
            refused: None,
            said: None,
        }
    }
}

// The transcript admits a line with no session, as the other serving
// readers do.
#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Envelope {
    sequence: String,
    run: String,
    turn: Option<String>,
    kind: String,
    #[serde(default)]
    causal_parent: Option<serde_json::Value>,
    #[serde(default)]
    monotonic_ns: Option<serde_json::Value>,
    payload: Option<Box<RawValue>>,
}
crate::record::object_only!(Envelope);

/// The members `weaver-trace-Spec` section 3 writes for each kind of Spec 15
/// that the transcript shows, as of WeaverAgent #810, #814 and #819:
/// `turn.path`'s `untranslated` carries `tag` and `held` carries `by`,
/// `rephrase` is retired, `turn.started` carries `source`, `loop` and
/// `conversation`, and `conversation.set` carries a channel's conversation. A
/// member it does not name is ignored, as section 2 ignores one.
pub(crate) fn members(kind: &str) -> &'static [&'static str] {
    match kind {
        "turn.path" => &[
            "state",
            "english",
            "risky",
            "ste",
            "hold_ms",
            "deadline_ns",
            "deadline_wall_ms",
            "line",
            "uid",
            "cause",
            "by",
            "of_turn",
            "of_sequence",
            "tag",
        ],
        "turn.started" => &["source", "loop", "conversation"],
        "conversation.set" => &["channel", "conversation", "uid"],
        "match" => &[
            "state",
            "side",
            "answer_of",
            "at",
            "text",
            "text_bytes",
            "pair",
            "hop",
            "parent",
            "row",
            "action_kind",
            "action",
            "bound",
            "cause",
            "translation",
            "translate_ns",
            "started_ns",
            "script_ns",
        ],
        "state.write" => &["key", "origin", "derived_from"],
        "state.append" => &["table", "append", "values", "origin", "derived_from"],
        "state.change" | "state.remove" => &[
            "table",
            "write",
            "values",
            "before",
            "origin",
            "derived_from",
        ],
        _ => &[],
    }
}

/// A decimal spelling of a `u64`, as the trace spells a monotonic reading,
/// or a JSON number where the record wrote one.
fn reading(value: &serde_json::Value) -> Option<u64> {
    match value {
        serde_json::Value::String(text) => {
            let value: u64 = text.parse().ok()?;
            (value.to_string() == *text).then_some(value)
        }
        other => other.as_u64(),
    }
}

/// Where a run's hold stands, by its `held` record.
enum Hold {
    /// Held, with no end yet.
    Open,
    /// Ended by the record at this sequence.
    Ended(String),
}

/// A generation's output line, open until a measurement in its turn closes it.
struct Open {
    turn: Option<String>,
    at: usize,
    /// Each `flush` or `elision` that landed after the output, held until
    /// the generation closes: the generation's count before it is the one
    /// stated before its output, and the cut's count stands after it.
    cuts: Vec<Cut>,
}

/// A context, by its scale: `None` for the one context of a load that
/// names no scale, and otherwise the scale's key.
type Key = Option<String>;

/// A cut's context and the count it confirms, where it confirms one. A cut
/// that names no scale cuts the load's context, `None` here (SCL-4 of
/// 2026-12-15: a base-only load's cut carries a `null` scale, and one from
/// before the amendment or from a diagnostic run carries none).
type Cut = (Option<Key>, Option<u64>);

/// The key of a named scale, as the harness keys one: the f32 the number
/// narrows to, by its bits, `-0` being `0` (SCL-3: two numbers that narrow
/// to one f32 name one context). `None` where the record names no scale.
fn scale(scale: Option<&RawValue>) -> Option<Key> {
    let scale = scale.filter(|v| v.get() != "null")?;
    Some(Some(match serde_json::from_str::<f64>(scale.get()) {
        Ok(value) => {
            let value = value as f32;
            let value = if value == 0.0 { 0.0f32 } else { value };
            format!("{:08x}", value.to_bits())
        }
        Err(_) => scale.get().to_string(),
    }))
}

/// The transcript of one run, gathered on the drain.
pub struct Transcript {
    /// The run asked for, or none, in which case the record's one run.
    asked: Option<String>,
    pub run: Option<String>,
    pub lines: Vec<Line>,
    open: Option<Open>,
    entries: usize,
    /// Each context's resident count as the record last stated it, with
    /// the order it was stated in: `None` where the record's last statement
    /// left no count standing, kept so a held cut from before it is not
    /// placed over it. A context the record has said nothing of is absent.
    residents: HashMap<Key, (Option<u64>, u64)>,
    /// The load's context, once the record names it: by the load's
    /// `model.context`, or by a measurement that names no scale.
    load: Option<Key>,
    /// A cut of the load's context while the record has not named it, with
    /// its order.
    unplaced: Option<(Option<u64>, u64)>,
    /// The order of the last count stated.
    stated: u64,
    /// A second run met where none was asked for.
    pub second: Option<String>,
    /// Whether any line of the run was drained, so a run the record holds
    /// with nothing to show is told from a run it does not hold.
    pub seen: bool,
    /// Each turn's hold, by its turn.
    holds: HashMap<String, Hold>,
    /// The turn and sequence of the run's `held` with no end yet.
    open_hold: Option<(String, String)>,
    /// The number that the run's next event has where none is lost, and nothing
    /// after one that is no number; and whether a break stood since the last.
    next: Option<u64>,
    broke: bool,
    /// The turns that began after an event of the run was lost, where one was.
    began: Option<HashSet<String>>,
    /// Each `state.write` and `state.append` line, by its sequence, with
    /// whether it is a write.
    landings: HashMap<String, (usize, bool)>,
    /// Each landing line a match names, to that match's line.
    named: HashMap<usize, usize>,
    /// The run's turns, by whose each is.
    turns: Turns,
    losses: Losses,
}

impl Transcript {
    pub fn new(asked: Option<String>) -> Self {
        Self {
            run: asked.clone(),
            asked,
            lines: Vec::new(),
            open: None,
            entries: 0,
            residents: HashMap::new(),
            load: None,
            unplaced: None,
            stated: 0,
            second: None,
            seen: false,
            holds: HashMap::new(),
            open_hold: None,
            next: Some(0),
            broke: false,
            began: None,
            landings: HashMap::new(),
            named: HashMap::new(),
            turns: Turns::default(),
            losses: Losses::default(),
        }
    }

    /// The lines as the transcript writes them: each save or append a match
    /// names directly under that match, an append no match names where it
    /// landed, and a write no match names left out. **Each line of a turn
    /// that is not a loop's says so**, which only the run's end settles.
    pub fn finish(&mut self) {
        for line in &mut self.lines {
            line.turn_kind = self.turns.apart(line.turn.as_deref());
            let turn = line.turn.as_deref();
            line.state_short = turn.and_then(|turn| self.losses.short(turn));
        }
        let mut under: HashMap<usize, usize> = HashMap::new();
        for (&landed, &by) in &self.named {
            under.insert(by, landed);
        }
        let mut lines: Vec<Option<Line>> = std::mem::take(&mut self.lines)
            .into_iter()
            .map(Some)
            .collect();
        let mut out = Vec::with_capacity(lines.len());
        for index in 0..lines.len() {
            // By its own kind and not by its sequence, which a line that
            // stands twice shares with its copy (#176).
            let write = |line: &Line| line.kind == "state.write";
            if self.named.contains_key(&index) || lines[index].as_ref().is_some_and(write) {
                continue;
            }
            if let Some(line) = lines[index].take() {
                out.push(line);
            }
            if let Some(&landed) = under.get(&index)
                && let Some(line) = lines[landed].take()
            {
                out.push(line);
            }
        }
        self.lines = out;
    }

    fn observe(&mut self, envelope: Envelope) -> Step {
        // **A `held` with no end is shown as it stands**, and the next run's
        // `load`, whose `reset` names the died run as `prior_run`, is shown
        // beside it, per Spec section 8.1: a reader of the trace alone has no
        // other account of the end.
        if let (Some(asked), Some(_)) = (&self.asked, &self.open_hold)
            && *asked != envelope.run
            && envelope.kind == "load"
            && let Some(reset) = envelope
                .payload
                .as_deref()
                .and_then(|p| value_at(p, "reset"))
            // The run the `reset` names is read as the string it holds, as
            // of 2026-12-24 (this repository's issue #54), and not matched as raw text against
            // one spelling of the run asked for: a name a writer escaped is
            // the same name.
            && value_at(reset, "prior_run")
                .and_then(|v| serde_json::from_str::<String>(v.get()).ok())
                .as_deref()
                == Some(asked.as_str())
        {
            let mut line = Line::new("load", None, envelope.sequence);
            line.run = Some(envelope.run);
            let mut record = BTreeMap::from([("reset".to_string(), reset.to_owned())]);
            // What of the died run lives on, where the `load` says so.
            let changes = envelope.payload.as_deref();
            if let Some(changes) = changes.and_then(|p| value_at(p, "changes")) {
                record.insert("changes".to_string(), changes.to_owned());
            }
            line.record = Some(record);
            self.lines.push(line);
            return Step::Continue;
        }
        match (&self.asked, &self.run) {
            (Some(asked), _) if *asked != envelope.run => return Step::Continue,
            (None, None) => self.run = Some(envelope.run.clone()),
            (None, Some(run)) if *run != envelope.run => {
                self.second = Some(envelope.run);
                return Step::Done;
            }
            _ => {}
        }
        self.seen = true;
        if let Err(why) = self.hold(&envelope) {
            return Step::Refuse(format!(
                "run {} sequence {}: {why}",
                envelope.run, envelope.sequence
            ));
        }
        let payload = envelope.payload.as_deref();
        self.turns.observe(
            &envelope.kind,
            envelope.turn.as_deref(),
            &envelope.sequence,
            payload,
        );
        self.losses.observe(
            &envelope.kind,
            envelope.turn.as_deref(),
            &envelope.sequence,
            payload,
        );
        let spliced = |key: &str| {
            payload
                .and_then(|p| value_at(p, key))
                .filter(|v| v.get() != "null")
                .map(RawValue::to_owned)
        };
        let kind = envelope.kind.as_str();
        match kind {
            // **A loss of state is a line of its own**, per Spec section 16,
            // where the harness found it. No other fault is shown here.
            _ if is_loss(kind, payload) => {
                let account = ["lost", "first_missing"].iter().filter_map(|member| {
                    let value = value_at(payload?, &format!("account.{member}"))?;
                    Some(((*member).to_string(), value.to_owned()))
                });
                let mut line = Line::new("state_lost", None, envelope.sequence);
                line.record = Some(account.collect());
                line.turn = envelope.turn;
                self.lines.push(line);
            }
            // **A turn's start carries its `source` and `loop`** from the loop
            // contract's version 6 (WeaverAgent #814), and its `conversation`,
            // a `null` included, from #819, under `record`. A turn that names
            // none of them, every older record's, reads as before, with no
            // `record`.
            "turn.started" => {
                let record: BTreeMap<String, Box<RawValue>> = members(kind)
                    .iter()
                    .filter_map(|member| {
                        payload
                            .and_then(|p| value_at(p, member))
                            .map(|v| ((*member).to_string(), v.to_owned()))
                    })
                    .collect();
                let mut line = Line::new(kind, envelope.turn, envelope.sequence);
                line.record = (!record.is_empty()).then_some(record);
                self.lines.push(line);
            }
            "turn.closed" => {
                let mut line = Line::new(kind, envelope.turn, envelope.sequence);
                line.close = spliced("close");
                self.lines.push(line);
            }
            _ if kind.starts_with("message.") => {
                let mut line = Line::new(kind, envelope.turn, envelope.sequence);
                line.role = spliced("role");
                line.content = spliced("content");
                self.lines.push(line);
            }
            // **The resident chain is the record's own counts**, per Spec
            // section 5 as of 2026-12-22: a run's `load` opens it empty, and a
            // `flush` or an `elision` sets its context's count to the
            // `resident_after` it confirms.
            // An output open across it stays unclosed: a measurement after
            // the load pairs with no output from before it.
            "load" => {
                self.forget();
                self.load = None;
                self.open = None;
            }
            // The load's context is the one whose `model.context` carries no
            // `prefix` (`weaver-trace-Spec` section 3), a `null` one included.
            "model.context" if spliced("prefix").is_none() => {
                let named = scale(payload.and_then(|p| value_at(p, "scale"))).flatten();
                self.place(named);
            }
            "flush" | "elision" => {
                let cut = (
                    scale(payload.and_then(|p| value_at(p, "scale"))),
                    payload
                        .and_then(|p| value_at(p, "resident_after"))
                        .and_then(|v| serde_json::from_str::<u64>(v.get()).ok()),
                );
                match &mut self.open {
                    Some(open) => open.cuts.push(cut),
                    None => self.cut(cut),
                }
            }
            // What the model is asked next is no part of an output before it.
            "model.request" => self.leave(),
            "model.output" => {
                self.leave();
                let mut line = Line::new("generation", envelope.turn.clone(), envelope.sequence);
                line.emission = spliced("emission");
                line.invalid_utf8 = spliced("invalid_utf8");
                line.finish = spliced("finish");
                line.resident = payload
                    .and_then(|p| value_at(p, "resident"))
                    .and_then(|v| serde_json::from_str(v.get()).ok());
                self.open = Some(Open {
                    turn: envelope.turn,
                    at: self.lines.len(),
                    cuts: Vec::new(),
                });
                self.lines.push(line);
            }
            "model.measurement" => {
                let mut cuts = Vec::new();
                let at = match self.open.take() {
                    Some(open) if open.turn == envelope.turn => {
                        cuts = open.cuts;
                        open.at
                    }
                    unclosed => {
                        if let Some(open) = unclosed {
                            self.forget();
                            open.cuts.into_iter().for_each(|cut| self.cut(cut));
                        }
                        let line =
                            Line::new("generation", envelope.turn, envelope.sequence.clone());
                        self.lines.push(line);
                        self.lines.len() - 1
                    }
                };
                // The context is the one the measurement's `adapter` names by
                // its scale. One that names none, a `null` adapter included,
                // ran on a load of one context, which is the load's.
                let named = scale(payload.and_then(|p| value_at(p, "adapter.scale")));
                let context = match named {
                    Some(key) => key,
                    None => {
                        self.place(None);
                        self.load.clone().flatten()
                    }
                };
                let before = self.before(&context);
                let line = &mut self.lines[at];
                line.measured = Some(envelope.sequence);
                let tokens = payload
                    .and_then(|p| value_at(p, "output_tokens"))
                    .and_then(|v| serde_json::from_str::<Vec<u32>>(v.get()).ok());
                if let Some(tokens) = tokens {
                    line.generation = Some(self.entries);
                    line.output_count = Some(tokens.len());
                    self.entries += 1;
                }
                line.input_count = payload
                    .and_then(|p| value_at(p, "input_tokens"))
                    .and_then(|v| serde_json::from_str::<Vec<u32>>(v.get()).ok())
                    .map(|tokens| tokens.len());
                line.prefill_ns = spliced("timings.prefill_ns");
                line.decode_ns = spliced("timings.decode_ns");
                line.resident_before = before;
                line.residual = match (
                    line.resident,
                    line.resident_before,
                    line.input_count,
                    line.output_count,
                ) {
                    (Some(resident), Some(before), Some(input), Some(output)) => i64::try_from(
                        i128::from(resident) - i128::from(before) - input as i128 - output as i128,
                    )
                    .ok(),
                    _ => None,
                };
                let resident = line.resident;
                self.cut((Some(context), resident));
                cuts.into_iter().for_each(|cut| self.cut(cut));
            }
            "loop.ask" => {
                if let Some(came) = changes::came(payload, &envelope.run)
                    && let Some(&(at, false)) = self.landings.get(&came.sequence)
                    && (envelope.turn.is_none() || self.lines[at].turn == envelope.turn)
                {
                    self.lines[at].landing = Some(came.landing);
                    self.lines[at].refused = came.refused;
                }
            }
            "turn.path" | "match" | "state.write" | "state.append" | "state.change"
            | "state.remove" | "conversation.set" => {
                // Each member as the record spelled it, a `null` included: the
                // record wrote it, so the line shows it.
                let record: BTreeMap<String, Box<RawValue>> = members(kind)
                    .iter()
                    .filter_map(|member| {
                        payload
                            .and_then(|p| value_at(p, member))
                            .map(|v| ((*member).to_string(), v.to_owned()))
                    })
                    .collect();
                let mut line = Line::new(kind, envelope.turn, envelope.sequence.clone());
                if kind == "match" {
                    // A sequence is a decimal string; any other spelling names
                    // no record, and the line reads as it stands.
                    line.causal_parent = envelope
                        .causal_parent
                        .as_ref()
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string);
                    line.vb_time_ns = vb_time(envelope.monotonic_ns.as_ref(), &record);
                    if let Some(parent) = &line.causal_parent
                        && let Some(&(landed, _)) = self.landings.get(parent)
                    {
                        // **`state` and `cause` are read as the strings they
                        // hold, and not as their spelling**, as of
                        // 2026-12-24 (this repository's issue #54), as `Close::read` reads a
                        // close: JSON lets a writer escape any character, so
                        // `"\u0061cted"` is `acted`, and a match on the raw
                        // text lost that landing with no word. A member that
                        // is no string matches nothing, as before.
                        let said = |member: &str| {
                            record
                                .get(member)
                                .and_then(|v| serde_json::from_str::<String>(v.get()).ok())
                        };
                        let (state, cause) = (said("state"), said("cause"));
                        let landing = match (state.as_deref(), cause.as_deref()) {
                            (Some("acted"), _) => Some("landed"),
                            (Some("failed"), Some("save_refused" | "append_refused")) => {
                                Some("refused")
                            }
                            _ => None,
                        };
                        // **Only an acted or a refused save or append is the
                        // match's landing** (Spec section 8.2). A match that
                        // names a write by `causal_parent` and ended otherwise
                        // moves nothing, so a loop's write stays out.
                        if let Some(landing) = landing {
                            let named = &mut self.lines[landed];
                            named.named_by = Some(envelope.sequence.clone());
                            named.landing = Some(landing);
                            self.named.insert(landed, self.lines.len());
                        }
                    }
                }
                line.record = Some(record);
                if kind.starts_with("state.") {
                    self.landings
                        .insert(envelope.sequence, (self.lines.len(), kind == "state.write"));
                }
                self.lines.push(line);
            }
            _ => {}
        }
        Step::Continue
    }

    /// Set a context's count where the record states one, and leave none
    /// standing where it does not. A cut of the load's context before the
    /// record names it is held unplaced.
    fn cut(&mut self, (context, count): Cut) {
        self.stated += 1;
        let context = match (context, &self.load) {
            (Some(key), _) => key,
            (None, Some(load)) => load.clone(),
            (None, None) => {
                self.unplaced = Some((count, self.stated));
                return;
            }
        };
        self.set(context, count, self.stated);
    }

    fn set(&mut self, context: Key, count: Option<u64>, order: u64) {
        self.residents.insert(context, (count, order));
    }

    /// The record names the load's context: an unplaced cut stands there
    /// where it landed after that context's last statement, one that left
    /// no count standing included.
    fn place(&mut self, load: Key) {
        if self.load.is_some() {
            return;
        }
        if let Some((count, order)) = self.unplaced.take()
            && self.residents.get(&load).is_none_or(|(_, at)| *at < order)
        {
            self.set(load.clone(), count, order);
        }
        self.load = Some(load);
    }

    /// A context's count before a generation. None stands where a cut of
    /// the load's context, which the record has not named, landed after the
    /// context's last count: the cut may have been this context's.
    fn before(&self, context: &Key) -> Option<u64> {
        let held = self.residents.get(context);
        if let Some((_, order)) = self.unplaced
            && held.is_none_or(|(_, at)| *at < order)
        {
            return None;
        }
        held.and_then(|(count, _)| *count)
    }

    /// An output that no measurement closed stays as it is. It changed some
    /// context's count by an amount the record does not state, and its context
    /// is the measurement's to name, so no count stands after it but one that a
    /// cut stated since.
    fn leave(&mut self) {
        if let Some(open) = self.open.take() {
            self.forget();
            open.cuts.into_iter().for_each(|cut| self.cut(cut));
        }
    }

    /// No count stands in any context.
    fn forget(&mut self) {
        self.residents.clear();
        self.unplaced = None;
    }

    /// Whether an event of the run was lost before this one: **a break stands
    /// there, and the numbers of the events have a hole there**. The agent
    /// numbers them with none (`weaver-trace-Spec` section 5), so a break with no
    /// hole took something else, and a hole with no break is the record's own.
    /// **A hole is a number past the next one.** A number that is no number, that
    /// stands already or that goes back leaves none, and the record is at fault.
    fn lost(&mut self, envelope: &Envelope) -> bool {
        let here = envelope.sequence.parse::<u64>().ok();
        let hole = matches!((here, self.next), (Some(here), Some(next)) if here > next);
        let after = here.and_then(|here| here.checked_add(1));
        self.next = after.map(|after| self.next.map_or(after, |next| after.max(next)));
        std::mem::take(&mut self.broke) && hole
    }

    /// The hold's state table, per Spec section 8.1 and
    /// `weaver-admin-operator-contract` section 8.17: what the record cannot
    /// hold refuses.
    ///
    /// **A `turn.path`'s `state` is read as the string it holds, and not as
    /// its spelling**, as of 2026-12-24 (this repository's issue #54): `"h\u0065ld"` is `held`.
    /// Until that date the raw text was matched, so a hold spelled with an
    /// escape was not held and nothing after it was refused. A `state` that
    /// is no string is no state of a hold, as before.
    ///
    /// **Where the file shows that an event was lost, the table reads on**, as
    /// of 2026-12-31 ([`Transcript::lost`]): the `held` or the end that is
    /// wanting may be the one. A turn that began after it is whole again.
    fn hold(&mut self, envelope: &Envelope) -> Result<(), String> {
        if self.lost(envelope) {
            self.holds.clear();
            self.open_hold = None;
            self.began = Some(HashSet::new());
        }
        if envelope.kind == "turn.started"
            && let (Some(began), Some(turn)) = (&mut self.began, &envelope.turn)
        {
            began.insert(turn.clone());
        }
        let state = (envelope.kind == "turn.path")
            .then_some(envelope.payload.as_deref())
            .flatten()
            .and_then(|p| value_at(p, "state"))
            .and_then(|v| serde_json::from_str::<String>(v.get()).ok());
        let end = matches!(state.as_deref(), Some("released" | "refused"));
        if let Some((turn, held)) = &self.open_hold {
            let ends_it = end && envelope.turn.as_deref() == Some(turn.as_str());
            // **A `conversation.set` may stand inside a hold** too, as of
            // WeaverAgent #819 and Spec section 8.8: the admin-coordinator
            // contract's section 3 has the harness author one when it takes a
            // change "at rest or a turn in flight", and a held turn is in
            // flight. It is the channel's, not the held turn's own, and the
            // kind is turnless, so one that names a turn is refused.
            let conversation = envelope.kind == "conversation.set" && envelope.turn.is_none();
            if !ends_it && envelope.kind != "fault" && !conversation {
                return Err(format!(
                    "a {} record stands between the held at sequence {held} and its end, \
                     where only a fault or a turnless conversation.set may stand",
                    envelope.kind
                ));
            }
        }
        if state.as_deref() == Some("held") {
            if let Some(turn) = &envelope.turn {
                self.holds.insert(turn.clone(), Hold::Open);
                self.open_hold = Some((turn.clone(), envelope.sequence.clone()));
            }
        } else if end {
            let hold = envelope.turn.as_ref().and_then(|turn| self.holds.get(turn));
            // Its `held` may be what was lost, where its turn had begun by then.
            let begun = |turn: &&String| {
                let began = self.began.as_ref();
                began.is_some_and(|began| !began.contains(*turn))
            };
            match hold {
                None if envelope.turn.as_ref().is_some_and(|turn| begun(&turn)) => {
                    let turn = envelope.turn.clone().expect("an end in a turn");
                    self.holds
                        .insert(turn, Hold::Ended(envelope.sequence.clone()));
                }
                Some(Hold::Open) => {
                    let turn = envelope.turn.clone().expect("held in a turn");
                    self.holds
                        .insert(turn, Hold::Ended(envelope.sequence.clone()));
                    self.open_hold = None;
                }
                Some(Hold::Ended(first)) => {
                    return Err(format!(
                        "a second end of the hold its turn ended at sequence {first}"
                    ));
                }
                None => {
                    return Err(
                        "a released or refused with no held before it for its run and turn"
                            .to_string(),
                    );
                }
            }
        }
        Ok(())
    }
}

/// VB-TIME's figure for one match, read from the record alone, per Spec
/// section 8.2 and `weaver-trace-Spec` section 3: the envelope's
/// `monotonic_ns`, less `started_ns`, less `script_ns` and `translate_ns`
/// where they stand. Absent where a reading is missing or not a number, or
/// where the difference would fall below zero: the reading reports the
/// figure and derives none from the wall clock.
fn vb_time(
    monotonic: Option<&serde_json::Value>,
    record: &BTreeMap<String, Box<RawValue>>,
) -> Option<u64> {
    let value = |member: &str| {
        record
            .get(member)
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw.get()).ok())
    };
    let mut figure = reading(monotonic?)?.checked_sub(reading(&value("started_ns")?)?)?;
    for member in ["script_ns", "translate_ns"] {
        if let Some(spent) = value(member) {
            figure = figure.checked_sub(reading(&spent)?)?;
        }
    }
    Some(figure)
}

impl Reader for Transcript {
    fn event(&mut self, _event: &Event) -> Step {
        Step::Continue
    }

    fn line(&mut self, line: &str) -> Step {
        match serde_json::from_str::<Envelope>(line) {
            Ok(envelope) => self.observe(envelope),
            Err(_) => Step::NotRead,
        }
    }

    fn asks_session(&self) -> bool {
        false
    }

    /// **A break in the run's file is a line of its own at its place**, per
    /// `weaver-analysis-Spec` section 5 as of 2026-12-21, carrying the run
    /// and the break, and no turn is joined across it: an output before it
    /// is closed by no measurement after it. A break in another run's file,
    /// or in a file whose events named no run, is not this run's.
    fn said(&mut self, run: Option<&str>, said: &Break) -> Step {
        let Some(run) = run else {
            return Step::Continue;
        };
        match (&self.asked, &self.run) {
            (Some(asked), _) if asked != run => return Step::Continue,
            (None, Some(ours)) if ours != run => return Step::Continue,
            (None, None) => self.run = Some(run.to_owned()),
            _ => {}
        }
        self.open = None;
        self.broke = true;
        self.forget();
        let mut line = Line::new("break", None, String::new());
        line.sequence = None;
        line.run = Some(run.to_owned());
        line.said = Some(BreakEntry::of(said));
        self.lines.push(line);
        Step::Continue
    }
}
