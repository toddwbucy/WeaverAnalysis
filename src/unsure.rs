//! conforms: analysis-one-turn-says-how-unsure
//!
//! How unsure the model was as it wrote one turn, per `weaver-analysis-Spec`
//! section 13.2. **The entropy alone is read**, since every generation measures
//! it and the surprisal stands only where it was elected. A page shows what
//! stands here and works out nothing: the limit, the counts and the sentences
//! are this module's.

use serde::Serialize;
use serde::de::IgnoredAny;
use serde_json::value::RawValue;

use crate::record::value_at;

/// The entropy, in bits, from which a piece counts as unsure. **It is no
/// measurement and no choice of taste**: one bit is by definition the entropy
/// of a choice between two equal options.
pub const LIMIT: u32 = 1;

/// What a page says beside every such reading.
const NOTE: &str = "Unsure does not mean wrong, and sure does not mean right.";

/// One generation of the turn.
#[derive(Debug, Clone, Serialize)]
pub struct Drawn {
    /// The sequence of the `model.output` in `steps` that it wrote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// The tokens it drew.
    pub pieces: usize,
    /// How many of them were drawn at the limit or past it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsure: Option<usize>,
    /// The entropy at each, in the order drawn and as the record spelled it.
    /// Absent, with `unsure`, where the record does not hold one for each.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bits: Option<Box<RawValue>>,
}

impl Drawn {
    /// What a `model.measurement` says, for the output it closes.
    pub fn of(payload: Option<&RawValue>, output: Option<String>) -> Self {
        let member = |name| payload.and_then(|payload| value_at(payload, name));
        let pieces = member("output_tokens")
            .and_then(|tokens| serde_json::from_str::<Vec<IgnoredAny>>(tokens.get()).ok())
            .map_or(0, |tokens| tokens.len());
        let read = member("entropies").and_then(|bits| {
            let each: Vec<f64> = serde_json::from_str(bits.get()).ok()?;
            let past = each.iter().filter(|bits| **bits >= f64::from(LIMIT));
            (each.len() == pieces && pieces > 0).then(|| (past.count(), bits.to_owned()))
        });
        let (unsure, bits) = read.unzip();
        Self {
            output,
            pieces,
            unsure,
            bits,
        }
    }
}

/// The turn's reading.
#[derive(Debug, Clone, Serialize)]
pub struct Unsure {
    pub words: String,
    pub note: &'static str,
    pub limit_bits: u32,
    /// Over the generations that were measured.
    pub unsure: usize,
    pub pieces: usize,
    pub generations: Vec<Drawn>,
}

impl Unsure {
    /// The reading, or nothing where no generation was measured.
    pub fn of(generations: Vec<Drawn>) -> Option<Self> {
        let measured = || generations.iter().filter(|one| one.bits.is_some());
        let pieces: usize = measured().map(|one| one.pieces).sum();
        let unsure: usize = measured().filter_map(|one| one.unsure).sum();
        if pieces == 0 {
            return None;
        }
        let at = match unsure {
            0 => "none".to_owned(),
            some => some.to_string(),
        };
        let mut words = format!(
            "At {at} of the {pieces} pieces it wrote, the model was as unsure as between two \
             equal choices, or more so."
        );
        if measured().count() < generations.len() {
            words.push_str(" Part of what it wrote was not measured.");
        }
        Some(Self {
            words,
            note: NOTE,
            limit_bits: LIMIT,
            unsure,
            pieces,
            generations,
        })
    }
}
