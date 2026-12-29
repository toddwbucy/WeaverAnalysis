//! conforms: analysis-a-change-is-told-with-what-came-of-it
//!
//! What came of a loop's change of one row of the agent's tables, per
//! `weaver-analysis-Spec` section 8.9. **Every reader that says it asks
//! here**, so none can call a change done that another calls refused.
//!
//! The harness records a change before the state member runs it, so the record
//! of one is no proof that a row changed. The `loop.ask` of `change_state`
//! that follows names that record under `written` and holds the answer.

use serde_json::Value;
use serde_json::value::RawValue;

use crate::record::value_at;

/// The three records of a change: an add, a change and a removal.
pub const KINDS: [&str; 3] = ["state.append", "state.change", "state.remove"];

/// What an ask says of the change it made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Came {
    /// The sequence of the change's own record, as an envelope spells it.
    pub sequence: String,
    /// `landed`, `refused`, or `unknown` where the answer was `null`.
    pub landing: &'static str,
    /// The word of a refusal.
    pub refused: Option<String>,
}

/// What the ask says, where it is a `change_state` that names a record of
/// this run. **Its `written` has no `landed`**, which only a read's has.
pub fn came(payload: Option<&RawValue>, run: &str) -> Option<Came> {
    let payload = payload?;
    let held =
        |path| -> Option<Value> { serde_json::from_str(value_at(payload, path)?.get()).ok() };
    if held("ask")? != "change_state" || held("written.run")? != run {
        return None;
    }
    // The harness writes a number here and a string in an envelope.
    let sequence = match held("written.sequence")? {
        Value::String(text) => text,
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    let value = held("value")?;
    let refused = value["refused"].as_str().map(str::to_owned);
    let landing = match (&value, &refused) {
        (Value::Null, _) => "unknown",
        (_, Some(_)) => "refused",
        _ if value["landed"] == true => "landed",
        _ => return None,
    };
    Some(Came {
        sequence,
        landing,
        refused,
    })
}
