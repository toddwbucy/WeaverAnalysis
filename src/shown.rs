//! conforms: analysis-shown-says-only-what-the-record-proves
//!
//! Whether what a search found stood in front of the model, per
//! `weaver-analysis-Spec` section 13.1. **A row's words are looked for in what
//! the turn's later requests rendered**, and what is not found there is said
//! to be not found, never not shown: a loop may have put it in other words,
//! and an earlier turn may have shown it. Nothing here says that the model
//! used a row.

use serde::Serialize;
use serde_json::value::RawValue;

/// The fewest characters of a row's beginning that say anything. A shorter
/// one may be there by chance, as the name of who spoke is. A text as long is
/// taken as it stands, with no look at what is beside it.
const BEGINNING: usize = 40;

/// The columns that hold a row's words by their name, before any other.
const WORDS: [&str; 3] = ["text", "said", "note"];

/// What the record proves of one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// The place in the row of the cell that was looked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<usize>,
    #[serde(flatten)]
    pub found: Found,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "found", rename_all = "snake_case")]
pub enum Found {
    /// The words stand whole in the request of this sequence, the first.
    Whole { request: String },
    /// No request holds more of them than their first `characters`.
    Beginning { request: String, characters: usize },
    /// Neither stands in any later request of the turn, all of them read.
    No,
    /// The model was not asked after the search.
    NoRequest,
    /// The row holds no words to look for.
    NoText,
    /// The record does not settle it.
    Unknown,
}

/// The turn after a search, as the copy holds it.
pub struct After {
    /// Each `model.request`: its sequence, and what it rendered where that
    /// reads.
    pub requests: Vec<(String, Option<String>)>,
    /// The copy holds every line of the turn, and nothing in it says that the
    /// model was asked with no request recorded.
    pub settled: bool,
}

/// What a row holds to look for: its words, or each of its texts, by place.
enum Held {
    Words(Vec<(usize, String)>),
    Nothing,
    Unread,
}

/// A run's name or a time, which names a row and is none of its words.
fn names(cell: &str) -> bool {
    let bytes = cell.as_bytes();
    bytes.len() >= 10
        && !cell.contains(char::is_whitespace)
        && bytes[..10].iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

/// The words of a row: the cell of a column named for them, or else each that
/// is text and no name.
fn held(row: &RawValue, columns: &[String]) -> Held {
    let Ok(cells) = serde_json::from_str::<Vec<&RawValue>>(row.get()) else {
        return Held::Unread;
    };
    let mut texts = Vec::new();
    for (at, cell) in cells.iter().enumerate() {
        if cell.get().starts_with('"') {
            let Ok(text) = serde_json::from_str::<String>(cell.get()) else {
                return Held::Unread;
            };
            let text = text.trim();
            if !text.is_empty() {
                texts.push((at, text.to_owned()));
            }
        }
    }
    let named = |(at, _): &(usize, String)| {
        let column = columns.get(*at);
        column.is_some_and(|column| WORDS.contains(&column.as_str()))
    };
    if let Some(at) = texts.iter().position(named) {
        return Held::Words(vec![texts.swap_remove(at)]);
    }
    texts.retain(|(_, text)| !names(text));
    if texts.is_empty() {
        Held::Nothing
    } else {
        Held::Words(texts)
    }
}

/// Every place the text stands at, one inside another among them.
fn places<'a>(request: &'a str, text: &'a str) -> impl Iterator<Item = usize> + 'a {
    let step = text.chars().next().map_or(1, char::len_utf8);
    let mut from = 0;
    std::iter::from_fn(move || {
        let at = from + request.get(from..)?.find(text)?;
        from = at + step;
        Some(at)
    })
}

/// Whether the text at this place is a piece of a longer word or number.
fn inside(request: &str, at: usize, text: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let joins = |edge: Option<char>, mut out: [Option<char>; 2]| {
        // A point between two digits is inside a number.
        if edge.is_some_and(|c| c.is_ascii_digit())
            && out[0].is_some_and(|c| ".,-:/".contains(c))
            && out[1].is_some_and(|c| c.is_ascii_digit())
        {
            out[0] = out[1];
        }
        word(edge) && word(out[0])
    };
    let mut before = request[..at].chars().rev();
    let mut after = request[at + text.len()..].chars();
    joins(text.chars().next(), [before.next(), before.next()])
        || joins(text.chars().next_back(), [after.next(), after.next()])
}

/// How many characters the two texts share at their start.
fn shared(one: &str, other: &str) -> usize {
    one.chars()
        .zip(other.chars())
        .take_while(|(one, other)| one == other)
        .count()
}

/// How many of the text's first characters stand together in the request.
fn beginning(request: &str, text: &str) -> usize {
    let ends: Vec<usize> = text
        .char_indices()
        .map(|(at, c)| at + c.len_utf8())
        .collect();
    // Each beginning of one that stands stands too, so the search halves.
    ends.partition_point(|end| request.contains(&text[..*end]))
}

fn look(text: &str, others: &[&str], after: &After) -> Found {
    let read = || {
        after
            .requests
            .iter()
            .filter_map(|(at, text)| Some((at, text.as_deref()?)))
    };
    let long = text.chars().count() >= BEGINNING;
    let whole = |request: &str| places(request, text).any(|at| long || !inside(request, at, text));
    if let Some((at, _)) = read().find(|(_, request)| whole(request)) {
        return Found::Whole {
            request: at.clone(),
        };
    }
    // **Past here an answer rests on what is not there**, so it needs the
    // whole of the turn and the words of every request.
    if !after.settled || after.requests.iter().any(|(_, text)| text.is_none()) {
        return Found::Unknown;
    }
    if after.requests.is_empty() {
        return Found::NoRequest;
    }
    // A short text that stands only inside a word or a number is not settled.
    if read().any(|(_, request)| request.contains(text)) {
        return Found::Unknown;
    }
    let mut most: Option<(usize, &String, &str)> = None;
    for (at, request) in read() {
        let characters = beginning(request, text);
        if characters >= BEGINNING && most.is_none_or(|(held, ..)| characters > held) {
            most = Some((characters, at, request));
        }
    }
    let Some((characters, at, request)) = most else {
        return Found::No;
    };
    // **Two rows may begin alike**, so a beginning that another row accounts
    // for is not this one's: where another goes on further there, or as far.
    let end = text.char_indices().nth(characters);
    let start = &text[..end.map_or(text.len(), |(end, _)| end)];
    let accounted = places(request, start).all(|place| {
        others
            .iter()
            .any(|other| shared(&request[place..], other) >= characters)
    });
    if accounted {
        Found::Unknown
    } else {
        Found::Beginning {
            request: at.clone(),
            characters,
        }
    }
}

/// A row of several texts, none of them named as its words. **Which of them a
/// loop would show is not known**, so one that stands is said, by its place,
/// and none that does not. Only a long text that no other row holds counts:
/// who wrote a row, or where it came from, may stand there by chance.
fn any(texts: &[(usize, String)], others: &[&str], after: &After) -> Row {
    let mut most: Option<(usize, Row)> = None;
    for (cell, text) in texts {
        if text.chars().count() < BEGINNING || others.contains(&text.as_str()) {
            continue;
        }
        let found = look(text, others, after);
        let characters = match &found {
            Found::Whole { .. } => usize::MAX,
            Found::Beginning { characters, .. } => *characters,
            _ => continue,
        };
        if most.as_ref().is_none_or(|(held, _)| characters > *held) {
            let cell = Some(*cell);
            most = Some((characters, Row { cell, found }));
        }
    }
    let unsaid = if after.settled && after.requests.is_empty() {
        Found::NoRequest
    } else {
        Found::Unknown
    };
    most.map_or(
        Row {
            cell: None,
            found: unsaid,
        },
        |(_, row)| row,
    )
}

/// Each row of a search, looked for in the turn after it.
pub fn rows(rows: &[&RawValue], columns: &[String], after: &After) -> Vec<Row> {
    let held: Vec<Held> = rows.iter().map(|row| held(row, columns)).collect();
    let row = |(at, row): (usize, &Held)| {
        let texts = match row {
            Held::Unread => {
                return Row {
                    cell: None,
                    found: Found::Unknown,
                };
            }
            Held::Nothing => {
                return Row {
                    cell: None,
                    found: Found::NoText,
                };
            }
            Held::Words(texts) => texts,
        };
        let others: Vec<&str> = held
            .iter()
            .enumerate()
            .filter_map(|(other, held)| match held {
                Held::Words(texts) if other != at => Some(texts),
                _ => None,
            })
            .flatten()
            .map(|(_, text)| text.as_str())
            .collect();
        let [(cell, text)] = texts.as_slice() else {
            return any(texts, &others, after);
        };
        // A row that says the same accounts for nothing of this one.
        let others: Vec<&str> = others.into_iter().filter(|other| other != text).collect();
        Row {
            cell: Some(*cell),
            found: look(text, &others, after),
        }
    };
    held.iter().enumerate().map(row).collect()
}
