//! conforms: analysis-chat-reads-exchange-by-exchange
//!
//! `chat`'s own answer thinned to the calls of one tool, per
//! `weaver-analysis-Spec` section 13, so a page can show what an agent did
//! with that tool beside what it did it to. **The program knows nothing of
//! what a tool does**: the name and the beginning are the asker's.
//!
//! **A `message.tool_result` names no call**, though a call that was sent and
//! its end name one `exchange`. So a call and its result are matched by order,
//! and only within a batch: the steps of a turn from one `model.request` to the
//! next. **Where order cannot tell, more is kept and nothing is guessed.**

use std::collections::BTreeSet;

use serde_json::Value;
use serde_json::value::RawValue;

use crate::chat::{LeftOut, Line, Step};

fn member<'a>(step: &'a Step, name: &str) -> Option<&'a RawValue> {
    let held = step.members.iter().find(|(held, _)| *held == name);
    held.map(|(_, value)| &**value)
}

fn read(step: &Step, name: &str) -> Option<Value> {
    serde_json::from_str(member(step, name)?.get()).ok()
}

/// Whether a call is of the tool and, where a text is given, has an argument
/// that begins with it. `arguments` is a string that holds an object, or the
/// object itself: each member that is a string is an argument. A string that
/// holds no object is the one argument.
fn matches(call: &Step, tool: &str, begins: Option<&str>) -> bool {
    if read(call, "name").as_ref().and_then(Value::as_str) != Some(tool) {
        return false;
    }
    let Some(begins) = begins else { return true };
    let starts = |value: &Value| value.as_str().is_some_and(|s| s.starts_with(begins));
    match read(call, "arguments") {
        Some(Value::Object(members)) => members.values().any(starts),
        Some(Value::String(given)) => match serde_json::from_str(&given) {
            Ok(Value::Object(members)) => members.values().any(starts),
            _ => given.starts_with(begins),
        },
        _ => false,
    }
}

/// The places of one batch to keep, counted from its first step.
fn kept(batch: &[Step], tool: &str, begins: Option<&str>) -> BTreeSet<usize> {
    let of = |kind: &str| -> Vec<usize> {
        let places = 0..batch.len();
        places.filter(|at| batch[*at].kind == kind).collect()
    };
    let (calls, results) = (of("tool.call.started"), of("message.tool_result"));
    let mut keep = BTreeSet::new();
    for (n, &at) in calls.iter().enumerate() {
        if !matches(&batch[at], tool, begins) {
            continue;
        }
        keep.insert(at);
        // A call that has not ended has none, and takes no later call's.
        let next = calls.get(n + 1).copied().unwrap_or(batch.len());
        let ended = (at + 1..next).find(|at| batch[*at].kind == "tool.call.completed");
        keep.extend(ended);
        // With one missing or one too many, which is whose cannot be told.
        if results.len() == calls.len() {
            keep.insert(results[n]);
        } else {
            keep.extend(&results);
        }
        // What the model said with the call: its message, or its output where
        // the batch landed no message before the call.
        let last = |kind: &str| batch[..at].iter().rposition(|step| step.kind == kind);
        keep.extend(last("message.assistant").or_else(|| last("model.output")));
    }
    keep
}

/// Drops the steps of a turn that no matching call keeps, and says how many,
/// or none where no call of the turn matches.
fn thin(steps: &mut Vec<Step>, tool: &str, begins: Option<&str>) -> Option<usize> {
    let mut keep = BTreeSet::new();
    let mut from = 0;
    for to in 1..=steps.len() {
        if to == steps.len() || steps[to].kind == "model.request" {
            let batch = kept(&steps[from..to], tool, begins);
            keep.extend(batch.into_iter().map(|at| from + at));
            from = to;
        }
    }
    if keep.is_empty() {
        return None;
    }
    let all = steps.len();
    let mut at = 0;
    steps.retain(|_| {
        at += 1;
        keep.contains(&(at - 1))
    });
    Some(all - steps.len())
}

/// The lines of `chat` thinned to the calls of `tool` that begin as `begins`
/// says. **A `run` line, a `break` and a `score` always stand**, since a page
/// needs which run it is, that the copy is damaged and how the run came out.
/// **Each `run` line and exchange says what was dropped**, so a thinned answer
/// is not read as the whole. Nothing matching is an answer: a page asks while
/// the run still goes. Every other member stands as it was, `turn_sha256`
/// among them, which is of the whole turn.
pub fn of_tool(lines: Vec<Line>, tool: &str, begins: Option<&str>) -> Vec<Line> {
    let mut held = Vec::new();
    // The place of the run's own line. A run's lines stand together after it.
    let mut run = 0;
    let mut dropped = LeftOut::default();
    let say = |held: &mut Vec<Line>, at: usize, dropped: LeftOut| {
        if let Some(Line::Run { left_out, .. }) = held.get_mut(at) {
            *left_out = Some(dropped);
        }
    };
    for mut line in lines {
        match &mut line {
            Line::Run { .. } => {
                say(&mut held, run, dropped);
                (run, dropped) = (held.len(), LeftOut::default());
            }
            Line::Exchange(exchange) => match thin(&mut exchange.steps, tool, begins) {
                Some(n) => exchange.left_out = Some(n),
                None => {
                    dropped.turns += 1;
                    continue;
                }
            },
            Line::Between { step, .. } if step.kind != "score" => {
                dropped.between += 1;
                continue;
            }
            Line::Between { .. } | Line::Break { .. } => {}
        }
        held.push(line);
    }
    say(&mut held, run, dropped);
    held
}
