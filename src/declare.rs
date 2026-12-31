//! conforms: analysis-declaration-derives-from-the-record
//!
//! The declaration derived from the record, per `weaver-analysis-Spec`
//! section 3's third projection and the charter's section 3 as amended on
//! issue #394: every fact of the source run comes from the record, so the
//! diagnostic run is correct to the run and never to the analyst's memory.
//! Three members are the analyst's inputs - device placement, the readers'
//! elections, and destination - and one, the tool set, takes the fixed
//! spelling the Spec names for a member the record does not carry and a run
//! under this binding never reads. No `trace-sink` table is written: the
//! agent's trace streams out of its admin service to Weaver Web, and the
//! declaration grammar dropped the table (WeaverAgent act S).

use serde_json::value::RawValue;

use crate::record::{Event, value_at};

/// The analyst's three inputs, the charter's exceptions each for its own
/// reason: the record deliberately names no silicon, the readers are the
/// analyst's question, and the destination names the diagnostic session
/// separately from the source evidence.
#[derive(Debug, Clone)]
pub struct AnalystInputs {
    pub destination: String,
    pub devices: Vec<u32>,
    pub readout: bool,
    pub field_depth: Option<u32>,
    pub surprisal: bool,
}

/// Why a derivation refused, naming the member: disagreement is a question
/// for the operator and never a pick, and absence refuses rather than
/// defaulting - completeness is claim-relative and the claim is the whole
/// declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum DeriveRefusal {
    MemberAbsent {
        member: &'static str,
    },
    MemberDisagrees {
        member: &'static str,
        held: String,
        met: String,
    },
    /// A member the record carries and the declaration cannot: a `null`,
    /// which TOML has no spelling for, or a number outside the range the
    /// declaration's integer holds, a seed past `i64::MAX` among them, per
    /// `determinism-matrix-Spec` section 4's declared-seed domain.
    MemberUncarried {
        member: &'static str,
        met: String,
    },
}

/// One value across the record or a refusal naming the member.
fn one_value(
    events: &[&Event],
    kind: &str,
    path: &str,
    member: &'static str,
) -> Result<String, DeriveRefusal> {
    let mut held: Option<String> = None;
    for event in events.iter().filter(|e| e.envelope.kind == kind) {
        let Some(payload) = &event.payload else {
            continue;
        };
        let Some(value) = value_at(payload, path) else {
            continue;
        };
        let met = value.get().to_string();
        match &held {
            None => held = Some(met),
            Some(prior) if *prior == met => {}
            Some(prior) => {
                return Err(DeriveRefusal::MemberDisagrees {
                    member,
                    held: prior.clone(),
                    met,
                });
            }
        }
    }
    held.ok_or(DeriveRefusal::MemberAbsent { member })
}

/// The members [`derive`] reads, by the kind that holds them.
const READ: &[(&str, &[&str])] = &[
    ("model.measurement", &["model"]),
    ("model.request", &["sampling.seed", "stop.max_tokens"]),
    ("model.output", &["capacity"]),
    // Whether the run plays on from another, which no replay goes back into.
    ("load", &["lineage.built_from"]),
];

/// The events that decide a derivation, gathered from a drain: **of each run
/// the first event, and the first to hold each value that is read**, with that
/// value alone for its payload, each event of the turn a cut names, and the first
/// after an event of another run. An
/// event left out says nothing that one before it did not, so [`derive`] and
/// the cut answer over these as over the whole record.
#[derive(Default)]
pub struct Gathered {
    /// The run and the turn's name of a cut.
    turn: Option<(String, String)>,
    /// The run of the event before.
    last: Option<String>,
    seen: std::collections::HashSet<(String, String, String)>,
    pub events: Vec<Event>,
}

impl Gathered {
    pub fn through(turn: Option<(&str, u64)>) -> Self {
        Self {
            turn: turn.map(|(run, turn)| (run.to_owned(), format!("t-{turn}"))),
            ..Self::default()
        }
    }
}

impl crate::stream::Reader for Gathered {
    fn event(&mut self, event: &Event) -> crate::stream::Step {
        let envelope = &event.envelope;
        let mut new = |what: String| {
            let of = (envelope.session.clone(), envelope.run.clone(), what);
            self.seen.insert(of)
        };
        let mut kept = new(String::new());
        // **Where the lines go from one run to another is kept**, by the first of
        // each stretch: it shows a run that began inside another
        // ([`crate::lineage::does_not_say`]).
        if self.last.as_ref() != Some(&envelope.run) {
            self.last = Some(envelope.run.clone());
            kept = true;
        }
        let mut members = Vec::new();
        let read = READ.iter().find(|(kind, _)| *kind == envelope.kind);
        for path in read.map_or(&[][..], |(_, paths)| paths) {
            let value = event.payload.as_deref().and_then(|p| value_at(p, path));
            let Some(value) = value.filter(|value| new(format!("{path} {}", value.get()))) else {
                continue;
            };
            kept = true;
            members.push(match path.split_once('.') {
                Some((outer, inner)) => format!(r#""{outer}":{{"{inner}":{value}}}"#),
                None => format!(r#""{path}":{value}"#),
            });
        }
        kept |= self.turn.as_ref().is_some_and(|(run, turn)| {
            *run == envelope.run && envelope.turn.as_ref() == Some(turn)
        });
        if kept {
            self.events.push(Event {
                envelope: envelope.clone(),
                payload: RawValue::from_string(format!("{{{}}}", members.join(","))).ok(),
            });
        }
        crate::stream::Step::Continue
    }
}

/// The derived declaration, as the TOML the operator loads, per
/// `weaver-types-Spec` section 2. It is built as a typed value and written by
/// the `toml` crate, which does every string's escaping, so no member crosses
/// as hand-written text: each string and number is the value the record
/// carries, decoded from its JSON and written as TOML. **It carries no
/// identity**, per `weaver-types-Spec` section 2: a diagnostic replay's
/// identity is the preloaded record's own `message.system` events, which the
/// agent's open seats from the state member, and the agent's parse refuses an
/// identity in the declaration by name.
pub fn derive<E: std::borrow::Borrow<Event>>(
    events: &[E],
    inputs: &AnalystInputs,
) -> Result<String, DeriveRefusal> {
    let events: &[&Event] = &events.iter().map(E::borrow).collect::<Vec<_>>();
    let session = events
        .first()
        .map(|e| e.envelope.session.clone())
        .ok_or(DeriveRefusal::MemberAbsent { member: "session" })?;
    // **One session and one run, judged before any member is read.** A
    // record holding two sessions is two records concatenated, and one
    // holding two runs seats its prefix once per run, so a derivation over
    // either would compose a declaration from a mixture no run declared -
    // the disagreement refusal's own case, judged on the envelope first.
    let run = events[0].envelope.run.clone();
    for event in events {
        if event.envelope.session != session {
            return Err(DeriveRefusal::MemberDisagrees {
                member: "session",
                held: session,
                met: event.envelope.session.clone(),
            });
        }
        if event.envelope.run != run {
            return Err(DeriveRefusal::MemberDisagrees {
                member: "run",
                held: run,
                met: event.envelope.run.clone(),
            });
        }
    }
    if inputs.destination.is_empty() {
        return Err(DeriveRefusal::MemberAbsent {
            member: "destination",
        });
    }
    if inputs.destination == session {
        return Err(DeriveRefusal::MemberDisagrees {
            member: "destination",
            held: session,
            met: inputs.destination.clone(),
        });
    }
    let artifact: String = serde_json::from_str(&one_value(
        events,
        "model.measurement",
        "model",
        "model-binding.artifact",
    )?)
    .map_err(|_| DeriveRefusal::MemberAbsent {
        member: "model-binding.artifact",
    })?;
    let seed = number(
        &one_value(
            events,
            "model.request",
            "sampling.seed",
            "tunable-values.seed",
        )?,
        "tunable-values.seed",
    )?;
    if !matches!(seed, toml::Value::Integer(n) if n >= 0) {
        return Err(DeriveRefusal::MemberUncarried {
            member: "tunable-values.seed",
            met: seed.to_string(),
        });
    }
    let max_tokens = number(
        &one_value(
            events,
            "model.request",
            "stop.max_tokens",
            "tunable-values.max-tokens-per-turn",
        )?,
        "tunable-values.max-tokens-per-turn",
    )?;
    let capacity = number(
        &one_value(
            events,
            "model.output",
            "capacity",
            "tunable-values.context-capacity",
        )?,
        "tunable-values.context-capacity",
    )?;
    let mut model_binding = toml::Table::new();
    model_binding.insert("artifact".into(), artifact.into());
    model_binding.insert(
        "devices".into(),
        toml::Value::Array(
            inputs
                .devices
                .iter()
                .map(|&d| i64::from(d).into())
                .collect(),
        ),
    );
    let mut tunable = toml::Table::new();
    tunable.insert("seed".into(), seed);
    tunable.insert("context-capacity".into(), capacity);
    tunable.insert("max-tokens-per-turn".into(), max_tokens);
    let mut decoder = toml::Table::new();
    decoder.insert("model-binding".into(), model_binding.into());
    decoder.insert("residual-readout-election".into(), inputs.readout.into());
    if let Some(depth) = inputs.field_depth {
        let mut field = toml::Table::new();
        field.insert("depth".into(), i64::from(depth).into());
        decoder.insert("field-election".into(), field.into());
    }
    decoder.insert("surprisal-election".into(), inputs.surprisal.into());
    decoder.insert("tunable-values".into(), tunable.into());
    let mut spu = toml::Table::new();
    spu.insert("decoder".into(), decoder.into());

    let mut declaration = toml::Table::new();
    declaration.insert("session".into(), inputs.destination.clone().into());
    declaration.insert("binding-kind".into(), "diagnostic".into());
    // The fixed spelling, per the Spec: a member the record does not carry
    // and a run under this binding never reads takes a spelling rather than
    // a guess. `permission-mode` is not written: the agent retired it on
    // 2026-10-16 and its parse refuses it by name.
    declaration.insert("tool-set".into(), toml::Value::Array(Vec::new()));
    declaration.insert("spu-instruction".into(), spu.into());
    Ok(toml::to_string(&declaration).expect("a table of strings, numbers and tables writes"))
}

/// An integer the record spells as JSON text, as the TOML value the
/// declaration carries, refused by name where the declaration's integer cannot
/// hold it. **Every number derived is a count or a seed, so none is read as a
/// float**, as of 2026-12-26: a float is the nearest value its type holds, and
/// a capacity of `16384.000000000000001` was declared as `16384.0`, a value
/// the record does not carry.
fn number(json: &str, member: &'static str) -> Result<toml::Value, DeriveRefusal> {
    match serde_json::from_str::<i64>(json) {
        Ok(number) => Ok(number.into()),
        Err(_) => Err(DeriveRefusal::MemberUncarried {
            member,
            met: json.to_string(),
        }),
    }
}
