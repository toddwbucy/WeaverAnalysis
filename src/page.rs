//! conforms: analysis-chat-reads-exchange-by-exchange
//!
//! `chat`'s lines as a page a person reads, per `weaver-analysis-Spec`
//! section 13: plain words, the typed line apart from what else the agent was
//! shown, and nothing said that the lines do not say.
//!
//! **A record's text reaches a terminal with its control characters taken
//! out**, so no text of a record moves the cursor or changes the page, **and
//! never at the start of a line**: a text's own lines stand behind a mark, and
//! a name or a reason inside a sentence is kept to one line. So no record can
//! write a heading of this page.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde_json::value::RawValue;
use serde_json::{Map, Value};

const RULE: &str = "----------------------------------------------------------------------";

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The day and the time of day in UTC of a wall reading in milliseconds, by
/// the calendar's own arithmetic (days counted in 400-year cycles from
/// 1 March of the year 0).
fn when(wall_ms: &Value) -> Option<(String, String)> {
    let seconds = wall_ms.as_u64()? / 1000;
    let (days, rest) = (seconds / 86_400 + 719_468, seconds % 86_400);
    let (cycle, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let shifted = (5 * day + 2) / 153;
    let date = day - (153 * shifted + 2) / 5 + 1;
    let month = (shifted + 2) % 12;
    let year = cycle * 400 + year + u64::from(month < 2);
    let (hour, minute, second) = (rest / 3600, rest / 60 % 60, rest % 60);
    Some((
        format!("{date} {} {year}", MONTHS[month as usize]),
        format!("{hour:02}:{minute:02}:{second:02} UTC"),
    ))
}

/// How long, in words.
fn lasted(from: &Value, to: &Value) -> Option<String> {
    let seconds = to.as_u64()?.checked_sub(from.as_u64()?)? / 1000;
    let (minutes, rest) = (seconds / 60, seconds % 60);
    let some = |n: u64, unit: &str| format!("{n} {unit}{}", if n == 1 { "" } else { "s" });
    Some(match (minutes, rest) {
        (0, 0) => "less than a second".into(),
        (0, rest) => some(rest, "second"),
        (minutes, 0) => some(minutes, "minute"),
        (minutes, rest) => format!("{} {}", some(minutes, "minute"), some(rest, "second")),
    })
}

/// The levels of a line that are read apart where it does not read whole.
const DEPTH: usize = 8;

/// A line's JSON as a value, **with what does not read left out**: a number
/// past every f64 and a half of a character stand in a record and in no
/// `Value`, and one of them loses its own member and nothing beside it.
fn lenient(raw: &str, depth: usize) -> Option<Value> {
    if let Ok(value) = serde_json::from_str(raw) {
        return Some(value);
    }
    let depth = depth.checked_sub(1)?;
    if let Ok(members) = serde_json::from_str::<BTreeMap<Cow<'_, str>, &RawValue>>(raw) {
        let read = members
            .into_iter()
            .filter_map(|(name, value)| Some((name.into_owned(), lenient(value.get(), depth)?)));
        return Some(Value::Object(read.collect()));
    }
    let elements = serde_json::from_str::<Vec<&RawValue>>(raw).ok()?;
    // An element that does not read keeps its place, since places are named,
    // and says so, since a `null` would be the record's own.
    let read = elements
        .into_iter()
        .map(|value| lenient(value.get(), depth).unwrap_or_else(|| "(not readable)".into()));
    Some(Value::Array(read.collect()))
}

/// The text with nothing in it that a terminal acts on.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| matches!(c, '\n' | '\t') || !(c.is_control() || unseen(*c)))
        .collect()
}

/// The characters that turn the direction of the text about them, and the two
/// that end a line in some programs.
fn unseen(c: char) -> bool {
    matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A value as words: a string without its quotes, anything else as JSON.
fn words(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// A text under a heading, each line behind the mark.
fn under(page: &mut String, heading: &str, mark: &str, text: &str) {
    page.push_str(&inline(heading));
    page.push('\n');
    for line in clean(text).trim_matches('\n').split('\n') {
        page.push_str(format!("{mark}{line}").trim_end());
        page.push('\n');
    }
    page.push('\n');
}

/// A text kept to one line.
fn inline(text: &str) -> String {
    let words = clean(text);
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn say(page: &mut String, sentence: &str) {
    page.push_str(&inline(sentence));
    page.push_str("\n\n");
}

/// A sentence, and under it what the record says of it, a line for each
/// member, or the sentence alone where it says nothing.
fn recorded<'a>(
    page: &mut String,
    said: &str,
    members: impl IntoIterator<Item = (&'a String, &'a Value)>,
) {
    let line = |(name, value): (&String, &Value)| format!("{name}: {}", words(value));
    let lines: Vec<String> = members.into_iter().map(line).collect();
    if lines.is_empty() {
        say(page, said);
    } else {
        let heading = format!("{said} The record says of it:");
        under(page, &heading, PLAIN, &lines.join("\n"));
    }
}

/// A sentence on a fault, and below it each member of the `account` that the
/// sentence does not tell.
fn faulted(page: &mut String, said: &str, account: &Value, told: impl Fn(&str, &Value) -> bool) {
    match account {
        Value::Null => say(page, said),
        Value::Object(account) => {
            let rest = account.iter().filter(|(name, value)| !told(name, value));
            recorded(page, said, rest);
        }
        other => recorded(page, said, [(&"account".to_owned(), other)]),
    }
}

/// The members of a refusal that stand below its sentence.
fn refused<'a>(page: &mut String, said: &str, step: &'a Value) {
    let members = step.as_object().into_iter().flatten();
    let told =
        |(name, _): &(&'a String, &'a Value)| ["name", "code", "detail"].contains(&name.as_str());
    recorded(page, said, members.filter(told));
}

const PLAIN: &str = "    ";
const SHOWN: &str = "  | ";

/// Each block of a message as a person reads it, by its place: its text, a
/// tool's result, or, for a block of another sort, the block as it stands.
fn blocks(step: &Value) -> Vec<String> {
    let shown = |block: &Value| {
        let text = block["text"].as_str().or(block["content"].as_str());
        text.map_or_else(|| words(block), str::to_owned)
    };
    match &step["content"] {
        Value::Array(blocks) => blocks.iter().map(shown).collect(),
        Value::Null => Vec::new(),
        other => vec![words(other)],
    }
}

/// The value in brackets after a sentence, where there is one.
fn aside(value: &Value) -> String {
    if value.is_null() {
        String::new()
    } else {
        format!(" ({})", words(value))
    }
}

/// The day after a date of the calendar, both as `YYYY-MM-DD`.
fn day_after(date: &str) -> Option<String> {
    let bytes = date.as_bytes();
    let dated = bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !dated {
        return None;
    }
    let part = |range: std::ops::Range<usize>| date[range].parse::<u32>().ok();
    let (year, month, day) = (part(0..4)?, part(5..7)?, part(8..10)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    let (year, month, day) = match (month, day) {
        (_, day) if day == 0 || day > days => return None,
        (12, 31) => (year + 1, 1, 1),
        (month, day) if day == days => (year, month + 1, 1),
        (month, day) => (year, month, day + 1),
    };
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// The time a search was bound to, by its `since` and `until`, as the record
/// spells them: a day where they are the two ends of one. An empty text, and
/// `~` for the end, bound nothing.
fn bound(params: &Value) -> String {
    let side = |name: &str| {
        let value = &params[name];
        let open = value.is_null() || value == "" || (name == "until" && value == "~");
        (!open).then(|| words(value))
    };
    match (side("since"), side("until")) {
        (None, None) => String::new(),
        (Some(since), Some(until)) if day_after(&since).as_ref() == Some(&until) => {
            format!(", on {since}")
        }
        (Some(since), Some(until)) => format!(", from {since} and before {until}"),
        (Some(since), None) => format!(", from {since} on"),
        (None, Some(until)) => format!(", before {until}"),
    }
}

/// What a search looked for: its words where it was given some, else every
/// value it was given.
fn sought(arguments: &Value) -> String {
    let params = &arguments["params"];
    let list = params["words"]
        .as_str()
        .and_then(|words| serde_json::from_str::<Vec<String>>(words).ok());
    // Beside the words, the time and the most entries are told in their place.
    let told = ["words", "since", "until", "most"];
    let given: Vec<String> = params
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| list.is_none() || !told.contains(&name.as_str()))
        .map(|(name, value)| format!("{name} {}", words(value)))
        .collect();
    if let Some(list) = list {
        let with = if given.is_empty() {
            String::new()
        } else {
            format!(", with {}", given.join(", "))
        };
        return format!(" for: {}{}{with}", list.join(", "), bound(params));
    }
    let name = arguments["name"].as_str();
    let name = name.map_or(String::new(), |name| format!(" by \"{name}\""));
    if given.is_empty() {
        name
    } else {
        format!("{name} with {}", given.join(", "))
    }
}

/// What the record proves of the entries a search brought.
fn stood(step: &Value, all: usize) -> String {
    let rows = step["rows_shown"].as_array().map_or(&[][..], Vec::as_slice);
    let count = |found: &str| rows.iter().filter(|row| row["found"] == found).count();
    // Each with its words for one, for all of several and for some of them.
    let kinds = [
        (
            "whole",
            "The agent was shown it whole",
            "The agent was shown all of them whole",
            "shown to the agent whole",
        ),
        (
            "beginning",
            "Only its beginning was found in what the agent was shown after that",
            "Only their beginnings were found in what the agent was shown after that",
            "found only in its beginning",
        ),
        (
            "no",
            "Its words were not found in what the agent was shown after that",
            "Their words were not found in what the agent was shown after that",
            "not found in what the agent was shown after that",
        ),
        (
            "no_request",
            "The model was not asked anything after that",
            "The model was not asked anything after that",
            "with the model not asked after that",
        ),
        (
            "no_text",
            "It holds no words to look for",
            "They hold no words to look for",
            "without words to look for",
        ),
        (
            "unknown",
            "Whether the agent was shown it cannot be told",
            "Whether the agent was shown them cannot be told",
            "for which it cannot be told",
        ),
    ];
    let said: Vec<String> = kinds
        .iter()
        .map(|(found, one, every, some)| (count(found), one, every, some))
        .filter(|(n, ..)| *n > 0)
        .map(|(n, one, every, some)| match (n == all, all) {
            (true, 1) => (*one).to_owned(),
            (true, _) => (*every).to_owned(),
            _ => format!("{n} {some}"),
        })
        .collect();
    if said.is_empty() {
        String::new()
    } else {
        let of = if said.len() > 1 { "Of these: " } else { "" };
        format!(" {of}{}.", said.join(", "))
    }
}

fn search(page: &mut String, step: &Value, short: Option<&str>) {
    let value = step.get("value");
    let found = match value {
        None => "The record does not keep what came back.".to_owned(),
        Some(Value::Null) => "No answer came back.".to_owned(),
        Some(value) if value.get("refused").is_some() => {
            format!(
                "It was refused ({}), so nothing came back.",
                words(&value["refused"])
            )
        }
        Some(value) => match value["rows"].as_array().map(Vec::len) {
            None => format!("What came back is no list of entries: {value}."),
            Some(0) => {
                let was = match short {
                    Some("yes") => "was",
                    Some(_) => "may have been",
                    None => "",
                };
                if was.is_empty() {
                    "It found nothing.".to_owned()
                } else {
                    format!(
                        "It found nothing. The agent's memory {was} short by then, so this does \
                         not say that nothing was there."
                    )
                }
            }
            Some(n) => {
                let more = if value["more"] == Value::Bool(true) {
                    ", and there were more"
                } else if step["arguments"]["params"]["most"].as_u64() == Some(n as u64) {
                    ", the most it asked for"
                } else {
                    ""
                };
                let entries = if n == 1 { "entry" } else { "entries" };
                format!("It found {n} {entries}{more}.{}", stood(step, n))
            }
        },
    };
    let looked = sought(&step["arguments"]);
    say(
        page,
        &format!("The agent's program searched the agent's memory{looked}. {found}"),
    );
}

/// The columns that the harness fills, last on the page.
const FILLED: [&str; 3] = ["turn", "at", "origin"];

/// A row as a person reads it, a column on each line: what the agent's
/// program gave first, and then what the harness filled.
fn row(columns: &Map<String, Value>) -> String {
    let line = |(name, value): (&String, &Value)| match value {
        Value::Null => format!("{name}: (empty)"),
        value => format!("{name}: {}", words(value)),
    };
    let (filled, given): (Vec<_>, Vec<_>) = columns
        .iter()
        .partition(|(name, _)| FILLED.contains(&name.as_str()));
    let all = given.into_iter().chain(filled);
    all.map(line).collect::<Vec<_>>().join("\n")
}

/// One entry of the agent's tables that its loop added, changed or removed,
/// **or tried to**: its record stands before the change is made, so what came
/// of it is said with it.
fn change(page: &mut String, step: &Value) {
    let columns = |name: &str| step[name].as_object();
    let (before, values) = (columns("before"), columns("values"));
    // A row is told from what the record holds of it, or not at all.
    let held = |columns: Option<&Map<String, Value>>| {
        columns.map_or_else(|| "(not in the record)".to_owned(), row)
    };
    let after = before.zip(values).map(|(before, values)| {
        let mut after = before.clone();
        after.extend(values.clone());
        after
    });
    let table = match &step["table"] {
        Value::Null => "a table that the record does not name".to_owned(),
        name => format!("its table \"{}\"", words(name)),
    };
    let landed = step["landing"] == "landed";
    let (did, tried) = match step["kind"].as_str() {
        Some("state.append") => ("added an entry to", "add an entry to"),
        Some("state.change") => ("changed an entry in", "change an entry in"),
        _ => ("removed an entry from", "remove an entry from"),
    };
    let said = if landed {
        format!("The agent's program {did} {table}.")
    } else if step["landing"] == "refused" {
        format!(
            "The agent's program tried to {tried} {table}, and was refused{}. Nothing was \
             changed.",
            aside(&step["refused"])
        )
    } else {
        format!(
            "The agent's program asked to {tried} {table}, and the record does not say whether \
             it was done."
        )
    };
    let (first, then) = match (step["kind"].as_str(), landed) {
        (Some("state.append"), _) => ("The entry:", None),
        (Some("state.change"), true) => ("It was:", Some("It is now:")),
        (Some("state.change"), false) => ("The entry:", Some("What it would have become:")),
        (_, true) => ("It was:", None),
        (_, false) => ("The entry:", None),
    };
    let shown = match step["kind"].as_str() {
        Some("state.append") => values,
        _ => before,
    };
    under(page, &format!("{said} {first}"), SHOWN, &held(shown));
    if let Some(then) = then {
        under(page, then, SHOWN, &held(after.as_ref()));
    }
}

/// An ask for a change that no record shown here stands for.
fn unrecorded(page: &mut String, step: &Value) {
    let came = match step.get("value") {
        None => "The record does not keep what came back.".to_owned(),
        Some(Value::Null) => "No answer came back.".to_owned(),
        Some(value) if value.get("refused").is_some() => format!(
            "It was refused ({}). Nothing was changed.",
            words(&value["refused"])
        ),
        Some(value) if value["landed"] == true => "It was done.".to_owned(),
        Some(value) => format!("What came back is not known here: {value}."),
    };
    let held = match step.get("written") {
        Some(_) => " The record of the change itself is not in this exchange as given here.",
        None if came.starts_with("It was refused") => "",
        None => " The record holds no change made by it.",
    };
    let name = match &step["arguments"]["name"] {
        Value::Null => String::new(),
        name => format!(", \"{}\"", words(name)),
    };
    let said = format!("The agent's program asked for a change of its tables{name}. {came}{held}");
    match step["arguments"]["values"].as_object() {
        Some(values) if !values.is_empty() => {
            under(page, &format!("{said} It gave:"), SHOWN, &row(values));
        }
        _ => say(page, &said),
    }
}

/// What a turn's steps are told by, carried from one to the next.
#[derive(Default)]
struct Told {
    /// The turn says what was typed.
    typed: bool,
    /// The sequence of the last output.
    output: Option<String>,
    /// The sequence of the output that is the answer, where the line says it.
    answer: Option<String>,
    /// An output's words have not been given yet.
    owed: Option<String>,
    /// How the last output ended, where it did not end by itself.
    cut: Option<&'static str>,
    /// What the last tool call gave back.
    tool: Option<String>,
    /// Whether the agent's state was short in this turn, as its line says.
    short: Option<String>,
    /// The run lost state, and the record says from where on.
    since: bool,
    /// The sequences of the changes told so far.
    changes: Vec<String>,
    /// Whether the model was asked anything after the step at hand.
    read: Read,
}

/// Whether what stands in a message was put to the model. **A message lands
/// before the model is asked**, so one with no ask after it was only written.
#[derive(Default, Clone, Copy, PartialEq)]
enum Read {
    #[default]
    Shown,
    /// The turn holds no ask after it.
    Written,
    /// Nor can it have had one, since the turn is whole and nothing in it failed.
    Unasked,
}

impl Read {
    fn heading(self, heading: &str) -> String {
        if self == Read::Shown {
            return format!("{heading}:");
        }
        let heading = heading
            .replacen("Shown to the agent", "Written for the agent", 1)
            .replacen("Also shown to the agent", "Also written for the agent", 1);
        match self {
            Read::Unasked => {
                format!("{heading} (the model was asked nothing after this in this turn):")
            }
            _ => format!("{heading}:"),
        }
    }
}

impl Told {
    /// The words of an output, once: its message's, or its own where no
    /// message of it landed.
    fn wrote(&mut self, page: &mut String, text: &str) {
        self.owed = None;
        if !text.trim().is_empty() {
            self.words(page, text);
        }
        if let Some(cut) = self.cut {
            say(page, cut);
        }
    }

    fn words(&self, page: &mut String, text: &str) {
        let heading = if self.answer.is_some() && self.answer == self.output {
            "The agent answered:"
        } else {
            "The agent wrote:"
        };
        under(page, heading, PLAIN, text);
    }

    fn settle(&mut self, page: &mut String) {
        if let Some(emission) = self.owed.take() {
            self.wrote(page, &emission);
        }
    }

    fn message(&mut self, page: &mut String, step: &Value) {
        let blocks = blocks(step);
        let text = blocks.join("\n");
        let read = self.read;
        let mut shown = |heading: &str, text: &str| {
            if !text.trim().is_empty() {
                under(page, &read.heading(heading), SHOWN, text);
            }
        };
        match step["kind"].as_str().unwrap_or_default() {
            "message.system" => shown("Instructions given to the agent", &text),
            "message.restored" => shown("Shown to the agent, from an earlier conversation", &text),
            // What the tool gave back already stands.
            "message.tool_result" if self.tool.as_deref() == Some(&*text) => {}
            "message.tool_result" => shown("Shown to the agent, as a tool's result", &text),
            "message.user" if !self.typed => shown("Shown to the agent", &text),
            "message.user" => {
                for (place, text) in blocks.iter().enumerate() {
                    let listed = |name: &str| {
                        let mut places = step[name].as_array().into_iter().flatten();
                        places.any(|held| held.as_u64() == Some(place as u64))
                    };
                    if listed("added") {
                        shown("Also shown to the agent, not typed by the person", text);
                    } else if listed("around") {
                        shown("Shown to the agent, with the typed line inside it", text);
                    } else if listed("part") {
                        shown("Shown to the agent, a part of the typed line", text);
                    }
                }
            }
            // An output's own message, or one the agent was shown as its own.
            _ if self.owed.is_some() => {
                let own = step["content"].as_array().map_or_else(
                    || text.clone(),
                    |blocks| blocks.iter().filter_map(|b| b["text"].as_str()).collect(),
                );
                if own.trim().is_empty() {
                    self.settle(page);
                } else {
                    self.wrote(page, &own);
                }
            }
            _ => shown("Shown to the agent, as its own earlier words", &text),
        }
    }

    fn step(&mut self, page: &mut String, step: &Value) {
        let kind = step["kind"].as_str().unwrap_or_default();
        if kind.starts_with("message.") {
            if kind != "message.assistant" {
                self.settle(page);
            }
            return self.message(page, step);
        }
        self.settle(page);
        match kind {
            "model.output" => {
                self.output = step["sequence"].as_str().map(str::to_owned);
                self.owed = Some(step["emission"].as_str().unwrap_or_default().to_owned());
                self.cut = match step["finish"].as_str() {
                    Some("length") => {
                        Some("The agent's writing was cut off there, at its limit of length.")
                    }
                    Some("stopped") => Some("The agent's writing was stopped there."),
                    _ => None,
                };
            }
            "loop.ask" if step["ask"] == "query" => search(page, step, self.short.as_deref()),
            "state.append" | "state.change" | "state.remove" => {
                self.changes
                    .extend(step["sequence"].as_str().map(str::to_owned));
                change(page, step);
            }
            "loop.ask" if step["ask"] == "change_state" => {
                let of = words(&step["written"]["sequence"]);
                if !self.changes.contains(&of) {
                    unrecorded(page, step);
                }
            }
            "flush" => {
                let of = [&step["resident_before"], &step["resident_after"]];
                let sizes = match of.map(Value::as_u64) {
                    [Some(before), Some(after)] => format!(", from {before} tokens to {after}"),
                    _ => String::new(),
                };
                say(
                    page,
                    &format!("The agent's working memory was cut back here{sizes}."),
                );
            }
            "fork.opened" => {
                let of = &step["source"]["through"];
                let of = match of {
                    Value::Null => "an earlier turn".to_owned(),
                    turn => format!("turn t-{}", words(turn)),
                };
                say(
                    page,
                    &format!(
                        "A side talk was opened here, from {of}. Its name in the record: {}. \
                         Nothing said in it reached this conversation.",
                        words(&step["run"])
                    ),
                );
            }
            "fork.closed" => {
                let ended = match &step["outcome"]["kind"] {
                    Value::String(kind) if kind == "context_kept" => {
                        "The side talk could not be opened.".to_owned()
                    }
                    Value::String(kind) if ["certified", "stopped"].contains(&kind.as_str()) => {
                        "The side talk ended here.".to_owned()
                    }
                    Value::Null => "The side talk ended here.".to_owned(),
                    // A word with no sentence here is shown as it stands.
                    kind => format!(
                        "The side talk ended here. The record says of its end: {}.",
                        words(kind)
                    ),
                };
                let lost = match step["lost"].as_u64() {
                    Some(0) | None => String::new(),
                    Some(lines) => format!(" Lines of its record that were lost: {lines}."),
                };
                say(page, &format!("{ended}{lost}"));
            }
            "elision" => say(
                page,
                "A part of the agent's working memory was removed here.",
            ),
            "tool.call.started" => {
                let name = match &step["name"] {
                    Value::Null => "which the record does not name".to_owned(),
                    name => words(name),
                };
                match &step["arguments"] {
                    Value::Null => say(page, &format!("The agent called a tool, {name}.")),
                    given => under(
                        page,
                        &format!("The agent called a tool, {name}:"),
                        PLAIN,
                        &words(given),
                    ),
                }
            }
            "tool.call.completed" => {
                let said: Vec<String> = ["content", "reason", "detail", "partial"]
                    .iter()
                    .filter_map(|name| step.get(name).filter(|value| !value.is_null()))
                    .map(words)
                    .collect();
                let heading = match step["outcome"].as_str() {
                    Some("result") => "The tool gave back".to_owned(),
                    Some("refused") => "The tool was refused, and did not run".to_owned(),
                    // What the tool did by then nobody knows.
                    Some("killed") if step["by"] == "fault" => {
                        "What became of the tool is not known (killed, fault)".to_owned()
                    }
                    // The program may have gone on after a child of it was
                    // killed, so it is not told as one that did not finish.
                    Some("killed") if step["by"] == "memory" => {
                        "The tool was stopped, or a part of it (killed, memory)".to_owned()
                    }
                    Some(other) => {
                        let by = step["by"].as_str();
                        let by = by.map_or(String::new(), |by| format!(", {by}"));
                        format!("The tool did not finish ({other}{by})")
                    }
                    None => "The tool ended".to_owned(),
                };
                self.tool = step["content"].as_str().map(str::to_owned);
                if said.is_empty() {
                    say(page, &format!("{heading}."));
                } else {
                    under(page, &format!("{heading}:"), SHOWN, &said.join("\n"));
                }
            }
            "fault" if step["case"] == "state_lost" => {
                let said = if self.since {
                    "The agent's program found here that the agent's memory had stopped taking \
                     in what this record holds."
                } else {
                    "The agent's memory lost some of what this record holds, and from where on \
                     is not known. It may have been short in any exchange above."
                };
                // The two sentences are the two ways a state is lost.
                faulted(page, said, &step["account"], |name, value| match name {
                    "organ" => value == "state",
                    "lost" => value == "tee" || value == "seam",
                    "first_missing" => value.is_null() || value.is_string(),
                    _ => false,
                });
            }
            "score" => {
                let passed = match step["passed"].as_bool() {
                    Some(true) => "passed",
                    Some(false) => "did not pass",
                    None => "the record does not say whether it passed",
                };
                let ratio = &step["ratio"];
                let (measured, denominator) = (&ratio["measured"], &ratio["denominator"]);
                let of = if measured.is_null() || denominator.is_null() {
                    String::new()
                } else {
                    format!(", {} of {}", words(measured), words(denominator))
                };
                say(
                    page,
                    &format!(
                        "The run was scored{}: {passed}{of}.",
                        aside(&step["predicate"])
                    ),
                );
            }
            // **A recall is told only where it was cut**: a history with no word
            // of it would read as a short one.
            "recall" if step["omitted"].is_object() => {
                let what = if step["count"].as_u64() == Some(0) {
                    "and was given none of it, since its newest turn alone was too large."
                } else {
                    "and was not given all of it, since the whole was too large. The oldest \
                     turns were left out."
                };
                let turns = match &step["omitted"]["turns"] {
                    Value::Null => String::new(),
                    turns => format!(" Turns left out: {}.", words(turns)),
                };
                say(
                    page,
                    &format!(
                        "The agent's program asked the agent's memory here for the \
                         conversation so far, {what}{turns}"
                    ),
                );
            }
            "fault" if step["case"] == "state_answer_past_bound" => {
                let account = &step["account"];
                let sizes = match [&account["bytes"], &account["bound"]].map(Value::as_u64) {
                    [Some(bytes), Some(bound)] => {
                        format!(" It was {bytes} bytes long, and {bound} is the most that fits.")
                    }
                    _ => String::new(),
                };
                let sized = !sizes.is_empty();
                faulted(
                    page,
                    &format!(
                        "Something went wrong here{}. The agent's memory had an answer too \
                         large to give{}.{sizes}",
                        aside(&step["case"]),
                        match &account["ask"] {
                            Value::Null => String::new(),
                            ask => format!(", to the ask {}", words(ask)),
                        }
                    ),
                    account,
                    |name, value| match name {
                        "organ" => value == "state",
                        "ask" => true,
                        "bytes" | "bound" => sized,
                        _ => false,
                    },
                );
            }
            "fault" => {
                let said = format!("Something went wrong here{}.", aside(&step["case"]));
                faulted(page, &said, &step["account"], |_, _| false);
            }
            // Of a line that came in and opened no turn, so no step.
            // **A report of a reply is no message**, and past the record's
            // bound nothing says which of the two a line was.
            "refusal" if step["seam"] == "world" => {
                let what = match step["case"].as_str() {
                    Some("report_other_run" | "report_unknown") => "A report of a reply",
                    Some("more") => "More than the record keeps",
                    _ => "A message",
                };
                let said = format!("{what} was refused here{}.", aside(&step["case"]));
                refused(page, &said, step);
            }
            "refusal" => {
                let said = format!(
                    "A step was refused here{}.",
                    aside(step.get("refusal").unwrap_or(&step["seam"]))
                );
                refused(page, &said, step);
            }
            _ => {}
        }
    }
}

fn exchange(page: &mut String, line: &Value, since: bool) {
    let steps = line["steps"].as_array().map_or(&[][..], Vec::as_slice);
    page.push_str(RULE);
    page.push('\n');
    let turn = inline(&words(&line["turn"]));
    let time = when(&line["started_wall_ms"]);
    let time = time.map_or("time not in the record".into(), |(day, time)| {
        format!("{day}, {time}")
    });
    page.push_str(&format!("Turn {turn}   {time}\n\n"));
    let request = line["request"].as_str();
    if let Some(request) = request {
        let asked = match line["turn_kind"].as_str() {
            None => "The person typed:",
            Some("wind_down") => "Nobody typed this. The system asked, before it shut down:",
            Some(_) => "Asked, by a person or by the system (the record does not settle which):",
        };
        under(page, asked, PLAIN, request);
    }
    let whole = line["whole"] == true;
    let answer = &line["answer"];
    let mut told = Told {
        typed: request.is_some(),
        answer: answer["output"].as_str().map(str::to_owned),
        short: line["state_short"].as_str().map(str::to_owned),
        since,
        ..Told::default()
    };
    // A line past the close is none of the turn's asks.
    let number = |value: &Value| value.as_str()?.parse::<u64>().ok();
    let closed = number(&line["closed"]);
    let late = |step: &Value| closed.is_some_and(|at| number(&step["sequence"]) > Some(at));
    let asks = |step: &Value| {
        (step["kind"] == "model.output" || step["kind"] == "model.request") && !late(step)
    };
    let last = steps.iter().rposition(asks);
    // An ask that failed leaves no request, so only a turn that shows no
    // failure proves that there was none (`chat.rs`, on `model_asked`).
    let failed = |step: &Value| step["kind"] == "fault" || step["kind"] == "refusal";
    let sound = whole && line["close"] == "clean" && !steps.iter().any(failed);
    for (at, held) in steps.iter().enumerate() {
        told.read = match last {
            Some(last) if at < last => Read::Shown,
            _ if sound => Read::Unasked,
            _ => Read::Written,
        };
        told.step(page, held);
    }
    told.settle(page);
    match (answer["by"].as_str(), answer["text"].as_str()) {
        (Some("model"), None) => say(
            page,
            "The record says the answer was the agent's own writing, and this copy does not \
             show which.",
        ),
        (Some("loop"), text) => {
            if let Some(text) = text {
                under(page, "The agent's program answered:", PLAIN, text);
            } else if answer["text_unmatched"] == true {
                say(
                    page,
                    "The agent's program answered with a sentence of its own. The words the \
                     record holds for it do not pass its own check, so they are not shown.",
                );
            } else {
                say(
                    page,
                    "The agent's program answered with a sentence of its own. The record does \
                     not keep the words.",
                );
            }
        }
        (Some("model"), Some(text)) if text.trim().is_empty() => {
            say(page, "The answer holds no words.");
        }
        (Some("none"), _) => say(page, "No answer was sent."),
        _ => {}
    }
    if line["model_asked"] == false {
        say(page, "The model was not asked.");
    }
    match line["reply_end"]["end"].as_str() {
        Some("delivered") => say(page, "The answer was delivered."),
        Some("failed") => say(page, "The answer could not be sent."),
        _ => {}
    }
    // The reply may be an earlier decode's, so a reader is told.
    if let (Some(cap), Some("clean"), Some("model" | "loop")) = (
        line["capped"].as_u64(),
        line["close"].as_str(),
        answer["by"].as_str(),
    ) {
        say(
            page,
            &format!(
                "The agent's program reached its limit for asking the model in one exchange \
                 ({cap}), and gave an answer all the same."
            ),
        );
    }
    let after = lasted(&line["started_wall_ms"], &line["closed_wall_ms"]);
    let after = after.map_or(String::new(), |lasted| format!(" It took {lasted}."));
    let closed = line.get("closed").is_some();
    let ended = match (line["close"].as_str(), line["reason"].as_str()) {
        (Some("clean"), _) => format!("Ended normally.{after}"),
        (Some("stopped"), reason) => {
            let limit = line["capped"].as_u64();
            let limit = limit.map_or(String::new(), |cap| format!(" ({cap})"));
            let capped = format!(
                "the agent's program reached its limit for asking the model in one exchange{limit}"
            );
            let why = match reason {
                Some("directive") => "someone stopped it",
                Some("fault") => "something failed",
                Some("refused") => "a step was refused",
                Some("unload") => "the agent was being shut down",
                Some("loop") => "the agent's program gave up or broke",
                Some("capped") => &capped,
                Some("held") => "it was held for a person and not let go",
                Some(other) => other,
                None => "the record does not say why",
            };
            format!("Stopped early: {why}.{after}")
        }
        (Some(other), _) => format!("Ended ({other}).{after}"),
        (None, _) if closed => format!("Ended. The record does not say how.{after}"),
        (None, _) => "The record holds no end of this exchange.".to_owned(),
    };
    say(page, &ended);
    if !whole && closed {
        say(
            page,
            "This copy does not hold this exchange as it was written: some of it is missing, \
             changed, out of order or there twice.",
        );
    }
}

/// The page of the lines `chat` writes.
pub fn page(lines: &[crate::chat::Line]) -> String {
    let mut page = String::new();
    let mut runs = 0;
    // The prompt texts the conversation's heading has given.
    let mut given: Vec<String> = Vec::new();
    // The run's loss of state, and whether the page has said that it began.
    let (mut since, mut said) = (false, false);
    for line in lines {
        let line = serde_json::to_string(line).expect("a line serializes");
        let line = lenient(&line, DEPTH).unwrap_or_default();
        match line["line"].as_str().unwrap_or_default() {
            "run" => {
                runs += 1;
                page.push_str(&"=".repeat(RULE.len()));
                let began = when(&line["wall_ms"]).map_or(String::new(), |(day, time)| {
                    format!(", begun {day}, {time}")
                });
                page.push_str(&format!("\nConversation {runs}{began}\n"));
                say(
                    &mut page,
                    &format!("Its name in the record: {}", words(&line["run"])),
                );
                // A play-on's `load` names changes too, and no crash is behind them.
                let from = &line["built_from"];
                if !from.is_null() {
                    let turn = &from["through"];
                    let turn = match turn {
                        Value::Null => "a turn".to_owned(),
                        turn => format!("turn t-{}", words(turn)),
                    };
                    let run = match &from["run"] {
                        Value::Null => "a conversation that the record does not name".to_owned(),
                        run => format!("the one named {}", words(run)),
                    };
                    say(
                        &mut page,
                        &format!(
                            "It was cut from another: it plays on from {turn} of {run}. The turns \
                             up to there stand in that one."
                        ),
                    );
                    if !line["beside"].is_null() {
                        say(
                            &mut page,
                            &format!(
                                "It is a side talk: it was held while the conversation named {} \
                                 waited.",
                                words(&line["beside"])
                            ),
                        );
                    }
                } else if line["changes"]["run"].is_string() {
                    say(
                        &mut page,
                        &format!(
                            "The agent had stopped without saving. It began this conversation \
                             with the finished turns of the one named {}.",
                            words(&line["changes"]["run"])
                        ),
                    );
                }
                given.clear();
                since = line["state_lost"]["first_missing"].is_string();
                said = false;
                for prompt in line["prompt"].as_array().into_iter().flatten() {
                    given.extend(prompt["text"].as_str().map(str::to_owned));
                    match prompt["text"].as_str() {
                        Some(text) => {
                            under(&mut page, "The agent's standing instructions:", SHOWN, text)
                        }
                        None => say(
                            &mut page,
                            "The agent had standing instructions. Their words are not in the \
                             records given here.",
                        ),
                    }
                }
            }
            "exchange" => {
                if line["state_short"] == "yes" && !said {
                    said = true;
                    page.push_str(RULE);
                    page.push('\n');
                    say(
                        &mut page,
                        "From here on the agent's memory lacked some of what this record holds. \
                         It may not have found things that are written above.",
                    );
                }
                exchange(&mut page, &line, since);
            }
            "between" => {
                let held = &line["step"];
                // A prompt the conversation's heading gave is not given twice.
                let prompt = held["kind"] == "message.system" && {
                    let text = blocks(held).concat();
                    given.contains(&text)
                };
                if !prompt {
                    let mut told = Told {
                        since,
                        ..Told::default()
                    };
                    told.step(&mut page, held);
                    told.settle(&mut page);
                }
            }
            "break" => say(
                &mut page,
                "This copy of the record is damaged or incomplete at this place.",
            ),
            _ => {}
        }
    }
    page
}
