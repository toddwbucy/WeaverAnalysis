//! conforms: analysis-chat-reads-exchange-by-exchange
//!
//! `chat`'s lines as a page a person reads, per `weaver-analysis-Spec`
//! section 13: plain words, the typed line apart from what else the agent was
//! shown, and nothing said that the lines do not say.
//!
//! **A record's text reaches a terminal with its control characters taken
//! out**, so no text of a record moves the cursor or changes the page.

use serde_json::Value;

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

/// The text with nothing in it that a terminal acts on.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| matches!(c, '\n' | '\t') || !(c.is_control() || unseen(*c)))
        .collect()
}

/// The characters that turn the direction of the text about them.
fn unseen(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A value as words: a string without its quotes, anything else as JSON.
fn words(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// A text under a heading, each line behind the mark.
fn under(page: &mut String, heading: &str, mark: &str, text: &str) {
    page.push_str(heading);
    page.push('\n');
    for line in clean(text).trim_matches('\n').split('\n') {
        page.push_str(format!("{mark}{line}").trim_end());
        page.push('\n');
    }
    page.push('\n');
}

fn say(page: &mut String, sentence: &str) {
    page.push_str(&clean(sentence));
    page.push_str("\n\n");
}

const PLAIN: &str = "    ";
const SHOWN: &str = "  | ";

/// Each block's text of a message, by its place.
fn blocks(step: &Value) -> Vec<String> {
    match &step["content"] {
        Value::Array(blocks) => blocks
            .iter()
            .map(|block| block["text"].as_str().unwrap_or_default().to_owned())
            .collect(),
        other => vec![other.as_str().unwrap_or_default().to_owned()],
    }
}

/// What a search looked for: its words where it was given some, else every
/// value it was given.
fn sought(arguments: &Value) -> String {
    let params = &arguments["params"];
    let list = params["words"]
        .as_str()
        .and_then(|words| serde_json::from_str::<Vec<String>>(words).ok());
    if let Some(list) = list {
        return format!(" for: {}", list.join(", "));
    }
    let given: Vec<String> = params
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, value)| format!("{name} {}", words(value)))
        .collect();
    let name = arguments["name"].as_str();
    let name = name.map_or(String::new(), |name| format!(" by \"{name}\""));
    if given.is_empty() {
        name
    } else {
        format!("{name} with {}", given.join(", "))
    }
}

fn search(page: &mut String, step: &Value) {
    let value = step.get("value");
    let found = match value {
        None => "The record does not keep what came back.".to_owned(),
        Some(Value::Null) => "No answer came back.".to_owned(),
        Some(value) if value.get("refused").is_some() => {
            format!("The search did not run ({}).", words(&value["refused"]))
        }
        Some(value) => match value["rows"].as_array().map(Vec::len) {
            None => "The record does not keep what came back.".to_owned(),
            Some(0) => "It found nothing.".to_owned(),
            Some(n) => {
                let more = if value["more"] == Value::Bool(true) {
                    ", and there were more"
                } else {
                    ""
                };
                let entries = if n == 1 { "entry" } else { "entries" };
                format!("It found {n} {entries}{more}.")
            }
        },
    };
    let looked = sought(&step["arguments"]);
    say(
        page,
        &format!("The agent searched its record{looked}. {found}"),
    );
}

fn step(page: &mut String, step: &Value, typed: bool) {
    match step["kind"].as_str().unwrap_or_default() {
        "message.system" => {
            let text = blocks(step).concat();
            if !text.trim().is_empty() {
                under(page, "Instructions given to the agent:", SHOWN, &text);
            }
        }
        "message.user" => {
            let blocks = blocks(step);
            let places = |name: &str| -> Vec<String> {
                let places = step[name].as_array().into_iter().flatten();
                places
                    .filter_map(|place| blocks.get(place.as_u64()? as usize).cloned())
                    .collect()
            };
            if !typed {
                let text = blocks.join("\n");
                if !text.trim().is_empty() {
                    under(page, "Shown to the agent:", SHOWN, &text);
                }
                return;
            }
            for text in places("added") {
                under(
                    page,
                    "Also shown to the agent, not typed by the person:",
                    SHOWN,
                    &text,
                );
            }
            for text in places("around") {
                under(
                    page,
                    "Shown to the agent, with the typed line inside it:",
                    SHOWN,
                    &text,
                );
            }
        }
        "loop.ask" if step["ask"] == "query" => search(page, step),
        "flush" => say(page, "The agent's working memory was cleared here."),
        "elision" => say(
            page,
            "A part of the agent's working memory was removed here.",
        ),
        "tool.call.started" => {
            let heading = format!("The agent used a tool, {}:", clean(&words(&step["name"])));
            under(page, &heading, PLAIN, &words(&step["arguments"]));
        }
        "tool.call.completed" => {
            let said = ["content", "reason", "detail", "partial"]
                .iter()
                .find_map(|name| step.get(name).filter(|value| !value.is_null()));
            let heading = match step["outcome"].as_str() {
                Some("result") => "The tool gave back:".to_owned(),
                Some(other) => format!("The tool did not finish ({}):", clean(other)),
                None => "The tool ended:".to_owned(),
            };
            under(page, &heading, SHOWN, &said.map(words).unwrap_or_default());
        }
        "fault" => say(
            page,
            &format!("Something went wrong here ({}).", words(&step["case"])),
        ),
        "refusal" => say(
            page,
            &format!(
                "A step was refused here ({}).",
                words(step.get("refusal").unwrap_or(&step["seam"]))
            ),
        ),
        _ => {}
    }
}

/// The last thing the agent wrote in the turn, for a turn whose close names
/// no reply.
fn written(steps: &[Value]) -> Option<String> {
    let last = steps
        .iter()
        .rev()
        .find(|step| step["kind"] == "message.assistant" || step["kind"] == "model.output")?;
    Some(match last["emission"].as_str() {
        Some(emission) => emission.to_owned(),
        None => blocks(last).concat(),
    })
}

fn exchange(page: &mut String, line: &Value) {
    let steps = line["steps"].as_array().map_or(&[][..], Vec::as_slice);
    page.push_str(RULE);
    page.push('\n');
    let turn = clean(&words(&line["turn"]));
    let time = when(&line["started_wall_ms"]);
    let time = time.map_or("time not in the record".into(), |(day, time)| {
        format!("{day}, {time}")
    });
    page.push_str(&format!("{turn}   {time}\n\n"));
    let request = line["request"].as_str();
    if let Some(request) = request {
        let asked = match line["turn_kind"].as_str() {
            Some("wind_down") => "Nobody typed this. The system asked, before it shut down:",
            _ => "The person typed:",
        };
        under(page, asked, PLAIN, request);
    }
    for held in steps {
        step(page, held, request.is_some());
    }
    let answer = &line["answer"];
    let asked = steps.iter().any(|step| step["kind"] == "model.request");
    match (answer["by"].as_str(), answer["text"].as_str()) {
        (Some("model"), Some(text)) => under(page, "The agent answered:", PLAIN, text),
        (Some("loop"), text) => {
            let model = if line["whole"] == true && !asked {
                " The model was not asked."
            } else {
                ""
            };
            match text {
                Some(text) => {
                    under(page, "The agent's program answered:", PLAIN, text);
                    if !model.is_empty() {
                        say(page, model.trim_start());
                    }
                }
                None => say(
                    page,
                    &format!(
                        "The agent's program answered with a sentence of its own.{model} \
                         The record does not keep the words."
                    ),
                ),
            }
        }
        (Some("none"), _) => {
            say(page, "No answer was sent.");
            if let Some(text) = written(steps) {
                under(page, "The agent had written:", PLAIN, &text);
            }
        }
        _ => {
            if let Some(text) = written(steps) {
                under(page, "The last thing the agent wrote:", PLAIN, &text);
            }
        }
    }
    let after = lasted(&line["started_wall_ms"], &line["closed_wall_ms"]);
    let after = after.map_or(String::new(), |lasted| format!(" It took {lasted}."));
    let ended = match (line["close"].as_str(), line["reason"].as_str()) {
        (Some("clean"), _) => format!("Ended normally.{after}"),
        (Some("stopped"), reason) => {
            let why = match reason {
                Some("directive") => "someone stopped it".to_owned(),
                Some("fault") => "something failed".to_owned(),
                Some("refused") => "a step was refused".to_owned(),
                Some("unload") => "the agent was being shut down".to_owned(),
                Some("loop") => "the agent's program gave up or broke".to_owned(),
                Some("held") => "it was held for a person and not let go".to_owned(),
                Some(other) => other.to_owned(),
                None => "the record does not say why".to_owned(),
            };
            format!("Stopped early: {why}.{after}")
        }
        _ if line.get("closed").is_some() => {
            format!("Ended. The record does not say how.{after}")
        }
        _ => "The record holds no end of this exchange.".to_owned(),
    };
    say(page, &ended);
    if line["whole"] != true && line.get("closed").is_some() {
        say(
            page,
            "Some of this exchange is missing from this copy of the record.",
        );
    }
}

/// The page of the lines `chat` writes.
pub fn page(lines: &[crate::chat::Line]) -> String {
    let mut page = String::new();
    let mut runs = 0;
    for line in lines {
        let line = serde_json::to_value(line).expect("a line is JSON");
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
                for prompt in line["prompt"].as_array().into_iter().flatten() {
                    match prompt["text"].as_str() {
                        Some(text) => {
                            under(&mut page, "The agent's standing instructions:", SHOWN, text)
                        }
                        None => say(
                            &mut page,
                            "The agent had standing instructions. Their words are in an \
                             earlier record, which was not given here.",
                        ),
                    }
                }
            }
            "exchange" => exchange(&mut page, &line),
            // The prompt already stands under its conversation's heading.
            "between" if line["step"]["kind"] != "message.system" => {
                step(&mut page, &line["step"], false);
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
