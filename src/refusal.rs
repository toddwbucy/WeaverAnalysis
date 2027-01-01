//! conforms: analysis-a-refused-ask-says-its-word
//!
//! Why the program refuses an ask, per `weaver-analysis-web-contract` section
//! 2.8 as of 2026-12-30: a fixed word for a page, and the sentence for a
//! person. **What a page can act on is the word and never the sentence.**

use crate::marks::Ground;

/// The ask itself is none this program knows: its verb, an option, a mark's
/// name, or what it must stand with.
pub const ASK_NOT_KNOWN: &str = "ask_not_known";
/// A line of the marks file holds a member or a mark of a later version.
pub const MARKS_LINE_NOT_KNOWN: &str = "marks_line_not_known";
/// A record cannot be opened or read, or holds no run.
pub const RECORD_NOT_READ: &str = "record_not_read";
/// The records hold more than the ask reads at once.
pub const RECORD_PAST_BOUND: &str = "record_past_bound";
/// A record given as the conversation is a replay's.
pub const RECORD_IS_REPLAY: &str = "record_is_replay";
/// A replay's record names another run than the one asked for.
pub const OTHER_RUN: &str = "other_run";
/// A replay's record names another turn of the run as the last it goes through.
pub const OTHER_TURN: &str = "other_turn";
/// A file that was given holds no `end` for its run.
pub const RECORD_OPEN: &str = "record_open";
/// Any ground that has no word of its own.
pub const OTHER: &str = "other";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub reason: &'static str,
    pub why: String,
    /// What a page can ask again with, by the name of its member.
    pub beside: Option<(&'static str, String)>,
}

impl Refusal {
    pub fn of(reason: &'static str, why: impl Into<String>) -> Self {
        Self {
            reason,
            why: why.into(),
            beside: None,
        }
    }

    /// The same with a member beside its word.
    pub fn with(self, name: &'static str, value: impl Into<String>) -> Self {
        Self {
            beside: Some((name, value.into())),
            ..self
        }
    }

    pub fn ask(usage: impl Into<String>) -> Self {
        Self::of(ASK_NOT_KNOWN, usage)
    }

    pub fn record(why: impl Into<String>) -> Self {
        Self::of(RECORD_NOT_READ, why)
    }

    /// The one line on standard error.
    pub fn line(&self) -> String {
        let mut line = serde_json::json!({"analysis_refusal": self.why, "reason": self.reason});
        if let Some((name, value)) = &self.beside {
            line[name] = value.as_str().into();
        }
        line.to_string()
    }
}

impl From<String> for Refusal {
    fn from(why: String) -> Self {
        Self::of(OTHER, why)
    }
}

/// A run or a turn that is not held, or a turn that takes no mark, says so by
/// the word that a refused mark gives.
impl From<Ground> for Refusal {
    fn from(ground: Ground) -> Self {
        Self::of(ground.reason, ground.why)
    }
}
