//! conforms: analysis-feed-is-checked-on-its-bytes
//! conforms: analysis-feed-says-every-break
//!
//! The feed's envelope, per `weaver-analysis-Spec` section 2 as of
//! 2026-12-21: how a run's file from Weaver Web's store is read and checked
//! before any event in it reaches the event parse of `record.rs`.
//! `weaver-admin-operator-contract` section 8.5.1 is authoritative for every
//! shape spelled here.
//!
//! **Two forms, told apart by the first line of either form.** A line opening
//! `{"n":` is a feed line, and the input is a run's file. A line whose
//! envelope stands at the top level is a bare record, read as before. The
//! feed opening is tested first, so a line holding both shapes is a feed line.
//!
//! **Each line is checked on its bytes as received, without its newline.**
//! The shape is a byte check, its hash is the sha256 of those bytes, and its
//! `prev` is compared with the hash of the last line in order. Nothing here
//! parses a line and writes it again, so a chain that holds over the bytes
//! the service sent holds here.
//!
//! **An `event` body crosses as a slice of the line**, never re-encoded, so a
//! run read from its file yields the bytes its bare record carried.
//!
//! **Every break is said, once, and none is repaired.** A `repeat`, an
//! `order` line and a `not_feed` line count toward neither the chain nor the
//! numbering, so the line after each is judged against the last line in
//! order. No `prev` is judged across a skip. Lines after the run's `end` are
//! one `after_end` break, and a second `run` line stops the reading.
//!
//! **Every verb that reads a record reads a run's file through this**, since
//! `input.rs` puts the checker in front of the drain and of the whole-record
//! parse. The checker takes one line at a time, so one serves both.

use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;
use sha2::{Digest, Sha256};

/// The two forms an input is read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A run's file from Weaver Web's store: feed lines.
    Feed,
    /// A bare record: the worker's lines with their envelope at the top level.
    Record,
}

impl Form {
    /// The form as the header's `feeds` entry spells it.
    pub fn name(self) -> &'static str {
        match self {
            Form::Feed => "feed",
            Form::Record => "record",
        }
    }
}

/// The form one line shows, if either. The line is given without its
/// newline. **A bare record's line is one whose envelope stands at the top
/// level**, as the most lenient of the readers takes it: a `sequence`, a
/// `run` and a `kind`, with no `session` asked for, since `signals` and
/// `runs` read a record written before the envelope carried one. So the bare
/// road reads what it read before.
pub fn line_form(line: &[u8]) -> Option<Form> {
    if line.starts_with(FEED_OPENING) {
        return Some(Form::Feed);
    }
    event_run(line).map(|_| Form::Record)
}

/// The run a line, or an `event` body, names, where it is one event with
/// its envelope: one object holding a `sequence`, a `run` and a `kind`. The
/// same test decides a bare line's form and an `event` body's parse, so the
/// two roads admit the same events. **A line opening on whitespace is
/// neither**, as a feed line opening so is not one: section 2 names the edge.
fn event_run(bytes: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct Envelope {
        #[serde(rename = "sequence")]
        _sequence: String,
        run: String,
        #[serde(rename = "kind")]
        _kind: String,
    }
    if !bytes.starts_with(b"{") {
        return None;
    }
    serde_json::from_slice::<Envelope>(bytes)
        .ok()
        .map(|envelope| envelope.run)
}

/// An input's form, decided by its first line of either form, or `None`
/// where it holds no line of either, which refuses.
pub fn form_of(bytes: &[u8]) -> Option<Form> {
    bytes.split(|byte| *byte == b'\n').find_map(line_form)
}

const FEED_OPENING: &[u8] = b"{\"n\":";

/// A full-buffer setting, as section 8.5.2 names the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Hold,
    MarkGap,
}

impl Setting {
    fn of(spelled: &str) -> Option<Setting> {
        match spelled {
            "hold" => Some(Setting::Hold),
            "mark_gap" => Some(Setting::MarkGap),
            _ => None,
        }
    }

    /// The setting as section 8.5.1 spells it.
    pub fn name(self) -> &'static str {
        match self {
            Setting::Hold => "hold",
            Setting::MarkGap => "mark_gap",
        }
    }
}

/// The `end` reasons section 8.5.1 names. Another still ends the run, and is
/// counted with the unknown bodies.
const END_REASONS: [&str; 3] = ["closed", "broken", "stopping"];

/// One break, with what its sentence names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    NotFeed,
    /// The `line` is the first number missing, and `last` the last.
    Skip {
        last: u64,
    },
    Repeat,
    /// `after` is the last line in order.
    Order {
        after: u64,
    },
    Chain,
    FeedLine,
    /// `setting` is the one the drop happened under, where the copy says:
    /// `mark_gap` wherever it stood since the last kept worker line.
    Gap {
        lines: u64,
        bytes: u64,
        setting: Option<Setting>,
    },
    Malformed {
        bytes: u64,
        sha256: String,
    },
    Partial,
    Suffix,
    RunLine,
    /// `body` is the body's name as the line spelled it.
    Unparsed {
        body: String,
    },
    /// `end` is the number of the run's `end` line, and `count` the lines
    /// past it.
    AfterEnd {
        end: u64,
        count: u64,
    },
    /// An event naming `run`, a run other than `first`, the run the file's
    /// first event named.
    SecondRun {
        first: String,
        run: String,
    },
}

/// A break: its place in the copy, its feed number where the line holds one,
/// and its kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Break {
    /// The line's place in the copy, counted from 1 over every line.
    pub position: u64,
    /// The feed number the break names, where it names one.
    pub line: Option<u64>,
    pub kind: Kind,
}

impl Break {
    /// The kind as the header spells it.
    pub fn name(&self) -> &'static str {
        match self.kind {
            Kind::NotFeed => "not_feed",
            Kind::Skip { .. } => "skip",
            Kind::Repeat => "repeat",
            Kind::Order { .. } => "order",
            Kind::Chain => "chain",
            Kind::FeedLine => "feed_line",
            Kind::Gap { .. } => "gap",
            Kind::Malformed { .. } => "malformed",
            Kind::Partial => "partial",
            Kind::Suffix => "suffix",
            Kind::RunLine => "run_line",
            Kind::Unparsed { .. } => "unparsed",
            Kind::AfterEnd { .. } => "after_end",
            Kind::SecondRun { .. } => "second_run",
        }
    }

    /// The `after_end` break's count, the one break that carries one.
    pub fn count(&self) -> Option<u64> {
        match self.kind {
            Kind::AfterEnd { count, .. } => Some(count),
            _ => None,
        }
    }

    /// The sentence `weaver-analysis-Spec` section 2 spells for the kind:
    /// `weaver-web-Spec` section 7.11's where it says the same thing, and
    /// this crate's own otherwise.
    pub fn sentence(&self) -> String {
        let n = self.line.unwrap_or_default();
        let position = self.position;
        match &self.kind {
            Kind::Gap {
                lines,
                bytes,
                setting: Some(Setting::MarkGap),
            } => {
                format!("the agent dropped {lines} lines ({bytes} bytes) while its buffer was full")
            }
            Kind::Gap {
                lines,
                bytes,
                setting: Some(Setting::Hold),
            } => format!(
                "the agent's service closed the run's intake, a flow line not taken within \
                 10 seconds: {lines} lines ({bytes} bytes) read and not kept, and what the \
                 worker wrote after is lost"
            ),
            Kind::Gap {
                lines,
                bytes,
                setting: None,
            } => format!(
                "the agent's service did not carry {lines} lines ({bytes} bytes); the setting \
                 in force is not in this copy"
            ),
            Kind::Malformed { bytes, sha256 } => format!(
                "line {n} was not carried: the agent's line was {bytes} bytes and not one JSON \
                 object, or past the bound; its digest is {sha256}"
            ),
            Kind::Chain => format!(
                "line {n} does not follow line {}: the chain breaks here",
                n.saturating_sub(1)
            ),
            Kind::Skip { last } if *last == n => format!("line {n} is not in this copy"),
            Kind::Skip { last } => format!("lines {n} to {last} are not in this copy"),
            Kind::Repeat => format!("line {n} stands twice in this copy: the first stands"),
            Kind::Order { after } => {
                format!("line {n} stands out of its place, after line {after}")
            }
            Kind::NotFeed => {
                format!("the copy's line at position {position} is not a feed line: it is not read")
            }
            Kind::Unparsed { body } => format!("line {n}'s {body} does not parse: it is not read"),
            Kind::FeedLine => format!("line {n} opens a feed inside a run's file"),
            Kind::Partial => format!(
                "the copy's last line, at position {position}, has no newline: it is not read"
            ),
            Kind::Suffix => format!("the copy begins at line {n}, not at its run's `run` line"),
            Kind::RunLine => format!("line {n} opens another run: what follows is not read"),
            Kind::AfterEnd { end, count } => {
                format!("{count} lines follow the run's `end` at line {end}: they are not read")
            }
            Kind::SecondRun { first, run } => format!(
                "line {n}'s event names the run {run}, not {first}: a run's file holds one \
                 run, so no run of this file is whole"
            ),
        }
    }
}

/// The settings since the last kept worker line.
#[derive(Debug, Clone, Copy, Default)]
struct Since {
    mark_gap: bool,
    known: bool,
}

impl Since {
    /// The window opened at a kept worker line, under `setting`.
    fn at(setting: Option<Setting>) -> Self {
        Self {
            mark_gap: setting == Some(Setting::MarkGap),
            known: setting.is_some(),
        }
    }

    /// The setting a drop in the window happened under, where the copy says.
    fn setting(self) -> Option<Setting> {
        match (self.mark_gap, self.known) {
            (true, _) => Some(Setting::MarkGap),
            (false, true) => Some(Setting::Hold),
            (false, false) => None,
        }
    }
}

/// The run's `run` line, as it named the run's facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFacts {
    /// The wall time as spelled.
    pub started: String,
    pub on_full: Setting,
    pub buffer: u64,
}

/// The run's `end` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct End {
    pub line: u64,
    /// The sha256 of the `end` line's bytes, the run's end hash.
    pub hash: String,
    /// The reason as spelled, known or not.
    pub reason: String,
}

/// An `on_full` line, reported in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnFull {
    pub position: u64,
    pub line: u64,
    pub setting: Setting,
}

/// What the envelope showed of one run's file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// The first feed line's number and its `prev`, reported and not judged.
    pub first: Option<u64>,
    pub first_prev: Option<String>,
    /// The last line in order: its number and its hash, whether or not it is
    /// the `end`. A line said as `not_feed`, `repeat`, `order`, `run_line`
    /// or `partial` is never the last, while an `unparsed` line, which counts
    /// toward the chain, can be.
    pub last: Option<u64>,
    pub last_hash: Option<String>,
    pub end: Option<End>,
    pub run: Option<RunFacts>,
    pub on_full: Vec<OnFull>,
    /// Bodies this crate does not know, and `end` reasons it does not know.
    pub unknown: u64,
    pub breaks: Vec<Break>,
    /// How many breaks were said before the copy's first event crossed, or
    /// `None` where none crossed: a break there may have taken the run's
    /// opening.
    pub before_event: Option<usize>,
}

/// Why a run's file is not read as a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Its first feed line is a `feed` body: a feed's own file.
    FeedOwnFile { line: u64 },
    /// It holds no feed line at all.
    NoFeedLine,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::FeedOwnFile { line } => write!(
                f,
                "a feed's own file holds no run: its first feed line, line {line}, is a `feed` line"
            ),
            Refusal::NoFeedLine => write!(f, "the copy holds no feed line, so no run"),
        }
    }
}

/// One feed line's parts, found by its bytes.
struct Shape<'a> {
    n: u64,
    prev: &'a str,
    name: &'a str,
    body: &'a str,
}

impl<'a> Shape<'a> {
    /// `{"n":<integer from 1, no leading zero>,"prev":"<64 lowercase hex>","<name>":<body>}`,
    /// byte for byte, or nothing.
    fn of(line: &'a [u8]) -> Option<Shape<'a>> {
        let text = std::str::from_utf8(line).ok()?;
        let rest = text.strip_prefix("{\"n\":")?;
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let (number, rest) = rest.split_at(digits);
        if number.is_empty() || number.starts_with('0') {
            return None;
        }
        let n: u64 = number.parse().ok()?;
        let rest = rest.strip_prefix(",\"prev\":\"")?;
        let prev = rest.get(..64)?;
        if !prev
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        {
            return None;
        }
        let rest = rest[64..].strip_prefix("\",\"")?;
        let close = rest.find('"')?;
        let (name, rest) = rest.split_at(close);
        if name.is_empty() || name.contains('\\') {
            return None;
        }
        let body = rest.strip_prefix("\":")?.strip_suffix('}')?;
        if body.is_empty() {
            return None;
        }
        Some(Shape {
            n,
            prev,
            name,
            body,
        })
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(Deserialize)]
struct RunBody {
    started: String,
    on_full: String,
    buffer: u64,
}

#[derive(Deserialize)]
struct GapBody {
    lines: u64,
    bytes: u64,
}

#[derive(Deserialize)]
struct MalformedBody {
    bytes: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct EndBody {
    reason: String,
}

/// An object body's members, or nothing where the body is not one object
/// holding them. A JSON array would satisfy a derived struct, and holds no
/// member section 8.5.1 names.
fn object<'a, T: Deserialize<'a>>(body: &'a str) -> Option<T> {
    if !body.starts_with('{') {
        return None;
    }
    serde_json::from_str(body).ok()
}

/// The check of one run's file, a line at a time, in the copy's order.
#[derive(Debug, Default)]
pub struct Checker {
    position: u64,
    /// The last line in order: its number and its hash.
    last: Option<(u64, String)>,
    /// The first feed line's hash, so a byte-identical copy of the `run`
    /// line is told from another run's.
    first_hash: Option<String>,
    /// What the copy holds is every number from the first feed line's to
    /// the last in order, less the holes the skips left, plus the numbers
    /// that came out of their place. So what is kept is bounded by the
    /// breaks, never by the copy's length, and a run's file of gigabytes
    /// costs no more to check than its breaks.
    holes: Vec<(u64, u64)>,
    filled: HashSet<u64>,
    setting: Option<Setting>,
    /// What the settings were since the last kept worker line, a `run` line
    /// or an event: whether `mark_gap` stood at any point, and whether the
    /// setting was in the copy throughout. A `gap` is said by these.
    since_kept: Since,
    /// Where the `after_end` break stands, once a line follows the `end`.
    after_end: Option<usize>,
    /// Set by a second `run` line, and by a line with no newline.
    stopped: bool,
    /// The runs the events named, the file's own first. Each beyond the
    /// first is a break, so what is kept is bounded by the breaks.
    runs: Vec<String>,
    report: Report,
}

impl Checker {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many numbers and holes the checker keeps to tell a repeat from
    /// an order line: one per `skip` and one per `order` line, whatever the
    /// copy's length.
    pub fn kept(&self) -> usize {
        self.holes.len() + self.filled.len()
    }

    /// The breaks said so far, in the copy's order.
    pub fn breaks(&self) -> &[Break] {
        &self.report.breaks
    }

    /// The run the copy's first event named, once one has.
    pub fn run(&self) -> Option<&str> {
        self.runs.first().map(String::as_str)
    }

    /// Whether the copy already holds the number `n`.
    fn held(&self, n: u64) -> bool {
        if self.filled.contains(&n) {
            return true;
        }
        let (Some(first), Some((last, _))) = (self.report.first, &self.last) else {
            return false;
        };
        if n < first || n > *last {
            return false;
        }
        // The holes stand in ascending order and never overlap, since each
        // skip opens past the last line in order.
        let at = self.holes.partition_point(|(from, _)| *from <= n);
        !(at > 0 && n <= self.holes[at - 1].1)
    }

    /// Check one line of the copy, given as read, with its newline where it
    /// has one. A line with no newline is the copy's last. Answers the
    /// `event` body that crosses to the event parse, if the line is one, or
    /// the refusal of a feed's own file. An empty push is nothing: it is no
    /// line and takes no position, so a drain that pushes the empty read at
    /// its end says no break.
    pub fn push<'a>(&mut self, raw: &'a [u8]) -> Result<Option<&'a str>, Refusal> {
        if raw.is_empty() {
            return Ok(None);
        }
        self.position += 1;
        let position = self.position;
        let (line, whole) = match raw.strip_suffix(b"\n") {
            Some(line) => (line, true),
            None => (raw, false),
        };
        if self.stopped {
            return Ok(None);
        }
        if let Some(end) = &self.report.end {
            let end = end.line;
            match self.after_end {
                Some(at) => {
                    if let Kind::AfterEnd { count, .. } = &mut self.report.breaks[at].kind {
                        *count += 1;
                    }
                }
                None => {
                    let named = if whole {
                        Shape::of(line).map(|shape| shape.n)
                    } else {
                        None
                    };
                    self.after_end = Some(self.report.breaks.len());
                    self.say(position, named, Kind::AfterEnd { end, count: 1 });
                }
            }
            if !whole {
                self.stopped = true;
            }
            return Ok(None);
        }
        if !whole {
            self.stopped = true;
            self.say(position, None, Kind::Partial);
            return Ok(None);
        }
        let Some(shape) = Shape::of(line) else {
            self.say(position, None, Kind::NotFeed);
            return Ok(None);
        };
        let n = shape.n;
        let first = self.last.is_none();
        let hash = sha256_hex(line);
        // Another run's `run` line stops the reading whatever its number, so
        // a run from another instance's feed, numbered from 1 again, is one
        // `run_line` and not a `repeat` or an `order` line apiece. A copy of
        // this run's own `run` line, byte for byte, is a `repeat`: the service
        // writes each line once, so a held number whose bytes hash the same
        // is the same line, whatever its body.
        if !first && shape.name == "run" {
            let copy = self.report.first == Some(n) && self.first_hash.as_ref() == Some(&hash);
            if !copy {
                self.stopped = true;
                self.say(position, Some(n), Kind::RunLine);
                return Ok(None);
            }
        }
        if self.held(n) {
            self.say(position, Some(n), Kind::Repeat);
            return Ok(None);
        }
        if let Some((last, _)) = &self.last
            && n <= *last
        {
            let after = *last;
            self.say(position, Some(n), Kind::Order { after });
            // The copy holds the number now, though out of its place, so a
            // second copy of it is a `repeat`.
            self.filled.insert(n);
            return Ok(None);
        }
        match &self.last {
            None => {
                self.first_hash = Some(hash.clone());
                self.report.first = Some(n);
                self.report.first_prev = Some(shape.prev.to_owned());
            }
            Some((last, _)) if n > last + 1 => {
                let last = *last;
                self.holes.push((last + 1, n - 1));
                // **A skip leaves the setting out of the copy**, per
                // `weaver-analysis-Spec` section 2 as of 2026-12-21: the
                // lines it names may have held an `on_full` or a kept line,
                // so neither the setting nor the window since the last kept
                // line is in the copy, until the copy names them again.
                self.setting = None;
                self.since_kept = Since::default();
                self.say(position, Some(last + 1), Kind::Skip { last: n - 1 });
            }
            Some((_, last_hash)) => {
                if shape.prev != last_hash {
                    self.say(position, Some(n), Kind::Chain);
                }
            }
        }
        self.last = Some((n, hash.clone()));
        if first {
            if shape.name == "feed" {
                return Err(Refusal::FeedOwnFile { line: n });
            }
            if shape.name != "run" {
                self.say(position, Some(n), Kind::Suffix);
            }
        }
        Ok(self.body(position, &shape, hash))
    }

    /// What a counted line's body yields, past the numbering and the chain.
    fn body<'a>(&mut self, position: u64, shape: &Shape<'a>, hash: String) -> Option<&'a str> {
        let n = shape.n;
        let unparsed = Kind::Unparsed {
            body: shape.name.to_owned(),
        };
        match shape.name {
            "event" => {
                let Some(run) = event_run(shape.body.as_bytes()) else {
                    self.say(position, Some(n), unparsed);
                    return None;
                };
                // **A run's file holds one run**, per `weaver-analysis-Spec`
                // section 2 as of 2026-12-21: the `run` line names no run, so
                // an event naming a second is said, and read on.
                if self.runs.is_empty() {
                    self.report.before_event = Some(self.report.breaks.len());
                }
                if !self.runs.contains(&run) {
                    if let Some(first) = self.runs.first().cloned() {
                        self.say(
                            position,
                            Some(n),
                            Kind::SecondRun {
                                first,
                                run: run.clone(),
                            },
                        );
                    }
                    self.runs.push(run);
                }
                self.since_kept = Since::at(self.setting);
                return Some(shape.body);
            }
            "run" => match object::<RunBody>(shape.body)
                .and_then(|run| Some((Setting::of(&run.on_full)?, run)))
            {
                Some((on_full, run)) => {
                    self.setting = Some(on_full);
                    self.since_kept = Since::at(self.setting);
                    self.report.run = Some(RunFacts {
                        started: run.started,
                        on_full,
                        buffer: run.buffer,
                    });
                }
                None => self.say(position, Some(n), unparsed),
            },
            "on_full" => {
                let setting = serde_json::from_str::<String>(shape.body)
                    .ok()
                    .and_then(|spelled| Setting::of(&spelled));
                self.setting = setting;
                match setting {
                    Some(Setting::MarkGap) => self.since_kept.mark_gap = true,
                    Some(Setting::Hold) => {}
                    None => self.since_kept.known = false,
                }
                match setting {
                    Some(setting) => self.report.on_full.push(OnFull {
                        position,
                        line: n,
                        setting,
                    }),
                    None => self.say(position, Some(n), unparsed),
                }
            }
            "gap" => match object::<GapBody>(shape.body) {
                Some(gap) => {
                    // **A gap is said by the setting its drop happened
                    // under**, as `weaver-web-Spec` section 7.11 has it as of
                    // 2026-12-21: `mark_gap` wherever it stood since the last
                    // kept worker line, `hold` where `hold` stood throughout,
                    // and not in the copy otherwise.
                    let setting = self.since_kept.setting();
                    self.say(
                        position,
                        Some(n),
                        Kind::Gap {
                            lines: gap.lines,
                            bytes: gap.bytes,
                            setting,
                        },
                    );
                }
                None => self.say(position, Some(n), unparsed),
            },
            "malformed" => match object::<MalformedBody>(shape.body) {
                Some(malformed) => self.say(
                    position,
                    Some(n),
                    Kind::Malformed {
                        bytes: malformed.bytes,
                        sha256: malformed.sha256,
                    },
                ),
                None => self.say(position, Some(n), unparsed),
            },
            "end" => match object::<EndBody>(shape.body) {
                Some(end) => {
                    if !END_REASONS.contains(&end.reason.as_str()) {
                        self.report.unknown += 1;
                    }
                    self.report.end = Some(End {
                        line: n,
                        hash,
                        reason: end.reason,
                    });
                }
                None => self.say(position, Some(n), unparsed),
            },
            "feed" => self.say(position, Some(n), Kind::FeedLine),
            // An unknown body is kept once it is one JSON value. One that is
            // not, or a line carrying a second member past it, is `unparsed`.
            _ => {
                if serde_json::from_str::<serde::de::IgnoredAny>(shape.body).is_ok() {
                    self.report.unknown += 1;
                } else {
                    self.say(position, Some(n), unparsed);
                }
            }
        }
        None
    }

    fn say(&mut self, position: u64, line: Option<u64>, kind: Kind) {
        self.report.breaks.push(Break {
            position,
            line,
            kind,
        });
    }

    /// The report, once every line is pushed, or the refusal of a copy that
    /// held no feed line.
    pub fn finish(mut self) -> Result<Report, Refusal> {
        let Some((last, last_hash)) = self.last.take() else {
            return Err(Refusal::NoFeedLine);
        };
        self.report.last = Some(last);
        self.report.last_hash = Some(last_hash);
        Ok(self.report)
    }
}

/// A whole run's file read: the `event` bodies that cross, in order, and
/// the report.
pub fn read(bytes: &[u8]) -> Result<(Vec<&str>, Report), Refusal> {
    let (events, report) = read_placed(bytes)?;
    Ok((events.into_iter().map(|(_, event)| event).collect(), report))
}

/// An `event` body with its line's place in the copy.
pub type Placed<'a> = (u64, &'a str);

/// [`read`], each body with its line's place in the copy, counted from 1 over
/// every line as a break's `position` is.
pub fn read_placed(bytes: &[u8]) -> Result<(Vec<Placed<'_>>, Report), Refusal> {
    let mut checker = Checker::new();
    let mut events = Vec::new();
    for (position, raw) in (1..).zip(bytes.split_inclusive(|byte| *byte == b'\n')) {
        if let Some(event) = checker.push(raw)? {
            events.push((position, event));
        }
    }
    Ok((events, checker.finish()?))
}
