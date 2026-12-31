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

use crate::chat::Why;
use crate::record::value_at;

/// The entropy, in bits, from which a piece counts as unsure. **It is no
/// measurement and no choice of taste**: one bit is by definition the entropy
/// of a choice between two equal options.
pub const LIMIT: u32 = 1;

/// What a page says beside every such reading.
const NOTE: &str = "Unsure does not mean wrong, and sure does not mean right.";

pub(crate) const NO_LENGTHS: Why = Why {
    reason: "no_lengths",
    words: "The record does not say which words these pieces are.",
};
pub(crate) const NOT_FITTING: Why = Why {
    reason: "not_fitting",
    words: "The lengths in the record do not fit the text, so no word is named.",
};
pub(crate) const NO_TEXT: Why = Why {
    reason: "no_text",
    words: "The record does not hold the text that these pieces wrote.",
};

/// A part of the text that whole tokens wrote. **It is one token's, but where
/// a character is split across several**: then it is theirs together, since a
/// text is never cut inside a character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Written {
    /// The place of its first token in `bits`, from 0.
    pub token: usize,
    pub tokens: usize,
    /// Empty for a token that wrote nothing.
    pub text: String,
    /// Present and true where one of its tokens was drawn at the limit or past
    /// it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unsure: bool,
}

/// The text in the parts its tokens wrote, by the length in bytes of each, or
/// nothing where the lengths are not the text's.
pub(crate) fn written(text: &str, lengths: &[usize], bits: &[f64]) -> Option<Vec<Written>> {
    if lengths.len() != bits.len() {
        return None;
    }
    let mut parts = Vec::new();
    let (mut first, mut from, mut to) = (0, 0, 0usize);
    for (at, length) in lengths.iter().enumerate() {
        to = to.checked_add(*length)?;
        if to > text.len() {
            return None;
        }
        if text.is_char_boundary(to) {
            parts.push(Written {
                token: first,
                tokens: at + 1 - first,
                text: text[from..to].to_owned(),
                unsure: bits[first..=at].iter().any(|bits| is_unsure(*bits)),
            });
            (first, from) = (at + 1, to);
        }
    }
    (to == text.len()).then_some(parts)
}

fn is_unsure(bits: f64) -> bool {
    bits >= f64::from(LIMIT)
}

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
    /// The text of its output in the parts that the tokens wrote, which joined
    /// are the whole of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written: Option<Vec<Written>>,
    /// Why `written` is absent, where `bits` stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_written: Option<Why>,
}

impl Drawn {
    /// What a `model.measurement` says, for the output it closes and the text
    /// that this output holds.
    pub fn of(payload: Option<&RawValue>, output: Option<String>, text: Option<&str>) -> Self {
        let member = |name| payload.and_then(|payload| value_at(payload, name));
        let drew = member("output_tokens")
            .and_then(|tokens| serde_json::from_str::<Vec<IgnoredAny>>(tokens.get()).ok())
            .map(|tokens| tokens.len());
        let read = member("entropies").and_then(|bits| {
            let each: Vec<f64> = serde_json::from_str(bits.get()).ok()?;
            (Some(each.len()) == drew).then(|| (each, bits.to_owned()))
        });
        let (each, bits) = read.unzip();
        let named = each.as_ref().map(|each| {
            let lengths = member("output_token_bytes").ok_or(NO_LENGTHS)?;
            let text = text.ok_or(NO_TEXT)?;
            let lengths: Vec<usize> =
                serde_json::from_str(lengths.get()).map_err(|_| NOT_FITTING)?;
            written(text, &lengths, each).ok_or(NOT_FITTING)
        });
        let (written, no_written) = match named {
            Some(Ok(written)) => (Some(written), None),
            Some(Err(why)) => (None, Some(why)),
            None => (None, None),
        };
        Self {
            output,
            pieces: drew.unwrap_or(0),
            unsure: each.map(|each| each.iter().filter(|bits| is_unsure(**bits)).count()),
            bits,
            written,
            no_written,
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
