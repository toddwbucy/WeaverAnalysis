//! conforms: analysis-feed-event-crosses-byte-for-byte
//! conforms: analysis-feed-absent-input-refuses
//! conforms: analysis-feed-says-every-break
//! conforms: analysis-a-break-stops-the-gating-verbs
//! conforms: analysis-dropped-members-are-named
//!
//! The inputs a verb reads, per `weaver-analysis-Spec` sections 1, 2 and 5
//! as of 2026-12-21: each opened by path, or `-` for standard input, its
//! form decided by its first line of either form, and its events handed on
//! in order whichever form it is.
//!
//! **Every input is opened before any is read**, so a path that names no
//! file refuses the whole reading by name, before a line is written. A
//! dropped run's file is removed from Weaver Web's store, and a reading that
//! skipped it would run on what remains and call it whole.
//!
//! **A bare record crosses as it always did.** Its lines go to the reader as
//! read, the lines of neither form among them skipped by the reader as
//! before. **A run's file crosses through the feed check** of `feed.rs`: each
//! `event` body, a slice of its line with a newline after it, is the line the
//! reader is handed. So a run read from its file reaches every reader as its
//! bare record does, and each digest over its lines is the same digest.
//!
//! **What the envelope showed is kept per input**, as the `feeds` entry of
//! the header, or of the closing line where the header is written before an
//! input's end. And a run read from a run's file that is not clean, missing
//! its `run` line or its `end` or holding any break, is not vouched for: the
//! verb takes its whole and its digest away through [`Inputs::unvouched`].
//!
//! **What an input held and this crate does not know is counted here**, on
//! every road alike, so no verb counts for itself (`dropped.rs`). `preload`
//! alone reads its inputs uncounted, through [`read_all_uncounted`]: what it
//! dropped of a line depends on what its projection carried of that line, so
//! its lines are counted once, beside the projection, and not twice.
//!
//! **A line the verb's reader did not read is said here too**, as of
//! 2026-12-26 ([`PassedOver`]), by its place in the input. A verb that
//! compares refuses on one ([`Inputs::unread_refusal`]) and any other says
//! how many beside its reading ([`Inputs::passed_over`]).

use std::io::{BufRead, Read};

use serde::Serialize;

use crate::dropped::Dropped;
use crate::feed::{self, Checker, Form};
use crate::header::{Counted, RecordRead};
use crate::record::Event;
use crate::refusal::{RECORD_PAST_BOUND, Refusal};
use crate::stream::{Drained, Reader, Step};

/// One input as read: its form, what the envelope showed where it is a
/// run's file, and the runs whose events it carried.
#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub form: Option<Form>,
    pub report: Option<feed::Report>,
    /// Whether the reading drained the input to its end.
    pub ended: bool,
    /// The runs the input's events named, in the order each first came.
    pub runs: Vec<String>,
    /// The path the input was read from, as invoked.
    pub path: String,
    /// What the lines handed on held that the crate does not know.
    pub dropped: Dropped,
    /// The lines handed on that the reader did not read.
    pub passed: PassedOver,
    /// How many of the check's breaks the reader was told of.
    told: usize,
}

/// The lines of one input that the verb's reader did not read, per
/// `weaver-analysis-Spec` section 2 as of 2026-12-26: a line that is not one
/// JSON object, and one whose envelope the reader cannot read. A place is
/// counted from 1 over every line of the input. **A blank line is none**: it
/// is framing and holds nothing. A line a run's file check did not hand on is
/// none either, being one of the file's breaks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassedOver {
    /// How many, but for a last line cut short.
    pub lines: u64,
    /// The place of the first of them.
    pub first: Option<u64>,
    /// The place of a last line cut short, which is told apart: the input
    /// ends in the middle of it, as a copy taken while the record was being
    /// written does.
    pub cut: Option<u64>,
}

impl PassedOver {
    /// Note the line at `position`, given as read with its newline where it
    /// has one.
    fn note(&mut self, position: u64, raw: &[u8]) {
        if raw.trim_ascii().is_empty() {
            return;
        }
        if cut_short(raw) {
            self.cut = Some(position);
            return;
        }
        self.lines += 1;
        self.first.get_or_insert(position);
    }

    /// What was passed over, in words that follow the input's name, or
    /// nothing where every line was read.
    fn said(&self) -> Option<String> {
        let lines = self.first.map(|first| match self.lines {
            1 => format!("holds 1 line that is not read, line {first}"),
            lines => format!("holds {lines} lines that are not read, the first line {first}"),
        });
        let cut = self
            .cut
            .map(|line| format!("ends in the middle of a line, line {line}"));
        match (lines, cut) {
            (Some(lines), Some(cut)) => Some(format!("{lines}, and {cut}")),
            (lines, cut) => lines.or(cut),
        }
    }
}

/// Whether a line is an input's last cut short: it has no newline, and what
/// stands of it is the beginning of a JSON value and not a whole one. **It is
/// asked of a line that did not read**, so it costs a record nothing. A last
/// line that is whole and has no newline reads as before.
fn cut_short(raw: &[u8]) -> bool {
    if raw.ends_with(b"\n") {
        return false;
    }
    match std::str::from_utf8(raw) {
        Ok(text) => {
            serde_json::from_str::<serde::de::IgnoredAny>(text).is_err_and(|why| why.is_eof())
        }
        // Cut inside a character, and never a byte that begins none.
        Err(why) => why.error_len().is_none(),
    }
}

/// What keeps a run's file from vouching for its run, where the reading
/// asks for a closed run whole: its first break, or its `end` missing.
pub enum Flaw<'a> {
    Break(&'a feed::Break),
    NoEnd,
}

impl Entry {
    /// A reader's answer to the line at `position`, a line it did not read
    /// noted and passed.
    fn answered(&mut self, step: Step, position: u64, raw: &[u8]) -> Step {
        if step != Step::NotRead {
            return step;
        }
        self.passed.note(position, raw);
        Step::Continue
    }

    /// Whether the input vouches for the runs it carried: a bare record
    /// always, as before, and a run's file only with its `run` line, its
    /// `end` and no break.
    pub fn clean(&self) -> bool {
        match (&self.form, &self.report) {
            (Some(Form::Feed), Some(report)) => {
                report.run.is_some() && report.end.is_some() && report.breaks.is_empty()
            }
            (Some(Form::Feed), None) => false,
            _ => true,
        }
    }

    /// The first flaw of a run's file, where it has one: its first break,
    /// else, where `ends` asks for it, its missing `end`. A bare record has
    /// none, having no chain and no `end` line.
    pub fn flaw(&self, ends: bool) -> Option<Flaw<'_>> {
        let report = self.report.as_ref()?;
        if let Some(first) = report.breaks.first() {
            return Some(Flaw::Break(first));
        }
        (ends && report.end.is_none()).then_some(Flaw::NoEnd)
    }

    /// The break of a run's file said before its first event, where one
    /// was: it may have taken the run's opening, so the copy cannot say
    /// whether the run is a replay.
    pub fn before_event(&self) -> Option<&feed::Break> {
        let report = self.report.as_ref()?;
        match report.before_event {
            Some(0) => None,
            _ => report.breaks.first(),
        }
    }

    /// The refusal of a reading that reads no run across a break, per
    /// `weaver-analysis-Spec` section 5 as of 2026-12-21, naming the input
    /// and its first break or its missing `end`.
    pub fn refusal(&self, verb: &str, ends: bool) -> Option<String> {
        let path = shown(&self.path);
        self.flaw(ends).map(|flaw| match flaw {
            Flaw::Break(first) => format!(
                "the input {path} holds a break, and {verb} reads no run across one: its \
                 first is {}: {}",
                first.name(),
                first.sentence()
            ),
            Flaw::NoEnd => format!(
                "the input {path} holds no `end` for its run, and {verb} reads closed runs \
                 only: a run still being written is not read"
            ),
        })
    }

    /// The `feeds` entry, per `weaver-analysis-web-contract` section 2.4. A
    /// bare record's carries its form alone, since it has no chain to vouch
    /// for. `drained` is added where the reading stopped short of the end.
    pub fn feeds_entry(&self) -> FeedsEntry {
        let mut entry = FeedsEntry {
            form: self.form.map(Form::name),
            ..FeedsEntry::default()
        };
        if let Some(report) = &self.report {
            entry.first = report.first;
            entry.last = report.last;
            entry.first_prev = report.first_prev.clone();
            entry.last_hash = report.last_hash.clone();
            entry.end_hash = report.end.as_ref().map(|end| end.hash.clone());
            entry.end_reason = report.end.as_ref().map(|end| end.reason.clone());
            entry.started = report.run.as_ref().map(|run| run.started.clone());
            entry.on_full = report.run.as_ref().map(|run| run.on_full.name());
            entry.buffer = report.run.as_ref().map(|run| run.buffer);
            entry.unknown = Some(report.unknown);
            entry.breaks = Some(report.breaks.iter().map(BreakEntry::of).collect());
            if !self.ended {
                entry.drained = report.last;
            }
        }
        entry
    }
}

/// One `feeds` entry, its members in the contract's order, each absent
/// where the input does not show it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct FeedsEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_prev: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_full: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buffer: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breaks: Option<Vec<BreakEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drained: Option<u64>,
}

/// One break as `feeds` carries it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BreakEntry {
    pub position: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u64>,
    pub kind: &'static str,
    pub sentence: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
}

impl BreakEntry {
    pub fn of(said: &feed::Break) -> Self {
        Self {
            position: said.position,
            line: said.line,
            kind: said.name(),
            sentence: said.sentence(),
            count: said.count(),
        }
    }
}

/// Every input of one reading, in invocation order.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub entries: Vec<Entry>,
    pub records: Vec<Option<RecordRead>>,
}

impl Inputs {
    /// The `feeds` member: one entry per input.
    pub fn feeds(&self) -> Vec<FeedsEntry> {
        self.entries.iter().map(Entry::feeds_entry).collect()
    }

    /// What the inputs held that the crate does not know, over them all.
    pub fn dropped(&self) -> Dropped {
        let mut all = Dropped::default();
        for entry in &self.entries {
            all.take(entry.dropped.clone());
        }
        all
    }

    /// Whether every input was drained to its end, which is where `feeds`
    /// rides the header. Otherwise it rides a closing line.
    pub fn ended(&self) -> bool {
        self.entries.iter().all(|entry| entry.ended)
    }

    /// The closing line, `{"feeds":[...]}`, for a reading whose header was
    /// written before its inputs' end.
    pub fn closing_line(&self) -> String {
        #[derive(Serialize)]
        struct Closing {
            feeds: Vec<FeedsEntry>,
        }
        serde_json::to_string(&Closing {
            feeds: self.feeds(),
        })
        .expect("a closing line serializes")
    }

    /// **What a verb that does not compare says of the lines it passed
    /// over**, in one line, or nothing where it read every one: each input
    /// that held one by its name, with the count and the first's place, and
    /// the place of a last line cut short.
    pub fn passed_over(&self) -> Option<String> {
        #[derive(Serialize)]
        struct Said<'a> {
            input: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            lines: Option<u64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            first: Option<u64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            cut: Option<&'a u64>,
            sentence: String,
        }
        #[derive(Serialize)]
        struct Line<'a> {
            passed_over: Vec<Said<'a>>,
        }
        let passed_over: Vec<Said<'_>> = self
            .entries
            .iter()
            .filter_map(|entry| {
                let input = shown(&entry.path);
                let sentence = format!("the input {input} {}", entry.passed.said()?);
                Some(Said {
                    input,
                    lines: entry.passed.first.map(|_| entry.passed.lines),
                    first: entry.passed.first,
                    cut: entry.passed.cut.as_ref(),
                    sentence,
                })
            })
            .collect();
        (!passed_over.is_empty())
            .then(|| serde_json::to_string(&Line { passed_over }).expect("the line serializes"))
    }

    /// **The refusal of a verb that compares, where an input holds a line it
    /// did not read**, the first such input in invocation order, or nothing.
    /// What the record says on that line is not known, so neither a match nor
    /// a difference is the record's, and a false match is the one answer such
    /// a verb may never give.
    pub fn unread_refusal(&self) -> Option<String> {
        self.entries.iter().find_map(|entry| {
            Some(format!(
                "the input {} {}, so what the record says there is not known and the pair \
                 cannot be compared",
                shown(&entry.path),
                entry.passed.said()?
            ))
        })
    }

    /// The first refusal any input gives, in invocation order.
    pub fn refusal(&self, verb: &str, ends: bool) -> Option<String> {
        refusal(&self.entries, verb, ends)
    }

    /// Why a run cannot be compared, where the input it was taken from, the
    /// `at`th, has a flaw: its first break, naming the run and the line, or
    /// its missing `end`. Per `weaver-analysis-Spec` section 5 as of
    /// 2026-12-21. The input is named by its place, not found by the run's
    /// name, since two inputs may carry runs of one name.
    pub fn run_flaw(&self, at: usize, run: &str) -> Option<String> {
        let entry = self.entries.get(at)?;
        entry.flaw(true).map(|flaw| match flaw {
            Flaw::Break(first) => {
                let place = match first.line {
                    Some(line) => format!("line {line}"),
                    None => format!("position {}", first.position),
                };
                format!(
                    "run {run} holds a break at {place} of {}, its first, a {}: {}",
                    shown(&entry.path),
                    first.name(),
                    first.sentence()
                )
            }
            Flaw::NoEnd => format!(
                "run {run}'s file {} holds no `end`: a run still being written is not compared",
                shown(&entry.path)
            ),
        })
    }

    /// The runs read from a run's file that is not clean: none of them is
    /// whole, and none has a digest, per section 5.
    pub fn unvouched(&self) -> Vec<String> {
        let mut runs = Vec::new();
        for entry in self.entries.iter().filter(|entry| !entry.clean()) {
            for run in &entry.runs {
                if !runs.contains(run) {
                    runs.push(run.clone());
                }
            }
        }
        runs
    }
}

/// Open every input, or refuse naming the first that does not open.
pub fn open_all(paths: &[&str]) -> Result<Vec<Box<dyn BufRead>>, String> {
    if paths.len() > 1 && paths.contains(&"-") {
        return Err("standard input stands only as the sole input".into());
    }
    paths
        .iter()
        .map(|path| {
            crate::stream::open(path)
                .map_err(|error| format!("the input {} does not open: {error}", shown(path)))
        })
        .collect()
}

/// The first refusal any of the entries gives, in their order.
pub fn refusal<'a>(
    entries: impl IntoIterator<Item = &'a Entry>,
    verb: &str,
    ends: bool,
) -> Option<String> {
    entries
        .into_iter()
        .find_map(|entry| entry.refusal(verb, ends))
}

fn shown(path: &str) -> String {
    if path == "-" {
        "standard input".into()
    } else {
        path.into()
    }
}

/// The run an event line names, read from its envelope alone.
fn run_of(line: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Run {
        run: String,
    }
    serde_json::from_str::<Run>(line).ok().map(|run| run.run)
}

/// Drain every input through one reader, in order, as one record. The
/// reader's end is asked once, after the last input or where the reader
/// stopped.
pub fn drain(paths: &[&str], reader: &mut dyn Reader) -> (Drained, Inputs) {
    match open_all(paths) {
        Ok(sources) => drain_opened(paths, sources, reader),
        Err(why) => (Drained::Refused(why), Inputs::default()),
    }
}

/// [`drain`] over inputs [`open_all`] already opened, each path beside its
/// source. **Each input is opened once**: a FIFO's open is what pairs the
/// reader with its writer, so a second open would meet a writer the first
/// one let go.
pub fn drain_opened(
    paths: &[&str],
    sources: Vec<Box<dyn BufRead + '_>>,
    reader: &mut dyn Reader,
) -> (Drained, Inputs) {
    let mut inputs = Inputs::default();
    let mut stopped = false;
    for (path, source) in paths.iter().zip(sources) {
        let mut entry = Entry {
            path: (*path).to_owned(),
            dropped: counted_for(reader),
            ..Entry::default()
        };
        if stopped {
            inputs.entries.push(entry);
            inputs.records.push(None);
            continue;
        }
        let mut source = Counted::new(source);
        let step = drain_one(path, &mut source, reader, &mut entry);
        inputs.records.push(source.record());
        inputs.entries.push(entry);
        match step {
            // A line not read is noted where it is handed on.
            Ok(Step::Continue | Step::NotRead) => {}
            Ok(Step::Done) => stopped = true,
            Ok(Step::Refuse(why)) | Err(why) => return (Drained::Refused(why), inputs),
        }
    }
    let drained = match (reader.end(), stopped) {
        (Step::Refuse(why), _) => Drained::Refused(why),
        (_, true) => Drained::Stopped,
        (_, false) => Drained::Exhausted,
    };
    (drained, inputs)
}

/// The count of what a reader's lines held: one that says an event passed
/// over for want of a `session` where the reader's envelope asks one
/// (`dropped::NO_SESSION`), per `weaver-analysis-Spec` section 2 as of
/// 2026-12-24.
fn counted_for(reader: &dyn Reader) -> Dropped {
    if reader.asks_session() {
        Dropped::asking_session()
    } else {
        Dropped::default()
    }
}

/// One input drained: `Continue` where it ended, `Done` where the reader
/// stopped in it, `Refuse` where the reader refused, and `Err` where the
/// input itself refuses.
fn drain_one(
    path: &str,
    source: &mut dyn BufRead,
    reader: &mut dyn Reader,
    entry: &mut Entry,
) -> Result<Step, String> {
    let mut checker: Option<Checker> = None;
    let mut drained = drain_lines(path, source, reader, entry, &mut checker);
    // **At the input's end, every break not yet told is told**: those before
    // a file's first event where none came, and an `after_end` with its
    // count whole.
    if let (Ok(Step::Continue), Some(checker)) = (&drained, checker.as_ref()) {
        drained = Ok(tell(checker, reader, entry, true));
    }
    // **What the envelope showed is kept where the input refuses too**, so
    // a reading that wrote before the refusal can say how far it drained.
    let report = checker.map(Checker::finish);
    let step = match drained {
        Ok(step) => step,
        Err(why) => {
            entry.report = report.and_then(Result::ok);
            return Err(why);
        }
    };
    if entry.form.is_none() {
        return Err(format!(
            "the input {} holds no line of either form, a feed line or a record's event",
            shown(path)
        ));
    }
    if let Some(report) = report {
        entry.report = Some(report.map_err(|refusal| {
            format!("the input {} is not a run's file: {refusal}", shown(path))
        })?);
    }
    entry.ended = step == Step::Continue;
    Ok(step)
}

/// The lines of one input handed on, until its end, the reader's stop or a
/// refusal.
fn drain_lines(
    path: &str,
    source: &mut dyn BufRead,
    reader: &mut dyn Reader,
    entry: &mut Entry,
    checker: &mut Option<Checker>,
) -> Result<Step, String> {
    let mut undecided: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut raw = Vec::new();
    let mut position = 0u64;
    let mut step = Step::Continue;
    loop {
        raw.clear();
        match source.read_until(b'\n', &mut raw) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                return Err(format!("the input {} does not read: {error}", shown(path)));
            }
        }
        position += 1;
        if entry.form.is_none() {
            let line = raw.strip_suffix(b"\n").unwrap_or(&raw);
            match feed::line_form(line) {
                None => {
                    undecided.push((position, raw.clone()));
                    continue;
                }
                Some(form) => {
                    entry.form = Some(form);
                    if form == Form::Feed {
                        *checker = Some(Checker::new());
                    }
                    for (at, held) in std::mem::take(&mut undecided) {
                        step = hand(path, &held, at, checker.as_mut(), reader, entry)?;
                        if step != Step::Continue {
                            break;
                        }
                    }
                    if step != Step::Continue {
                        break;
                    }
                }
            }
        }
        step = hand(path, &raw, position, checker.as_mut(), reader, entry)?;
        if step != Step::Continue {
            break;
        }
    }
    Ok(step)
}

/// Tell the reader each break the check said since it was last told, with
/// the file's run. An `after_end` is told only `at_end`, since its count
/// grows with each line past the `end`, and it is the last break a file has.
fn tell(checker: &Checker, reader: &mut dyn Reader, entry: &mut Entry, at_end: bool) -> Step {
    let run = checker.run();
    for said in &checker.breaks()[entry.told..] {
        if !at_end && matches!(said.kind, feed::Kind::AfterEnd { .. }) {
            break;
        }
        entry.told += 1;
        let step = reader.said(run, said);
        if step != Step::Continue {
            return step;
        }
    }
    Step::Continue
}

/// One line handed on: through the feed check where the input is a run's
/// file, as read where it is a bare record. `position` is the line's place
/// in the input. **A line the reader did not read is noted by it**, and the
/// drain goes on.
fn hand(
    path: &str,
    raw: &[u8],
    position: u64,
    checker: Option<&mut Checker>,
    reader: &mut dyn Reader,
    entry: &mut Entry,
) -> Result<Step, String> {
    match checker {
        Some(checker) => {
            let crossed = checker.push(raw).map_err(|refusal| {
                format!("the input {} is not a run's file: {refusal}", shown(path))
            })?;
            // The breaks said so far reach the reader before the line that
            // follows them, once the file's events named its run.
            if checker.run().is_some() {
                let step = tell(checker, reader, entry, false);
                if step != Step::Continue {
                    return Ok(step);
                }
            }
            let Some(body) = crossed else {
                return Ok(Step::Continue);
            };
            if let Some(run) = run_of(body)
                && !entry.runs.contains(&run)
            {
                entry.runs.push(run);
            }
            entry.dropped.line(body);
            let mut line = String::with_capacity(body.len() + 1);
            line.push_str(body);
            line.push('\n');
            Ok(entry.answered(reader.line(&line), position, raw))
        }
        None => {
            if feed::line_form(raw.strip_suffix(b"\n").unwrap_or(raw)) == Some(Form::Feed) {
                return Err(bare_holds_feed_line(path, position));
            }
            let line = match std::str::from_utf8(raw) {
                Ok(line) => line,
                // A record cut inside a character ends in the middle of a
                // line, as one cut beside it does.
                Err(_) if cut_short(raw) => {
                    return Ok(entry.answered(Step::NotRead, position, raw));
                }
                Err(_) => {
                    return Err(format!(
                        "the input {} does not read: it is not UTF-8",
                        shown(path)
                    ));
                }
            };
            entry.dropped.line(line);
            Ok(entry.answered(reader.line(line), position, raw))
        }
    }
}

/// One input read whole, for the verbs that hold their record whole: the
/// digest and size of the bytes as read, the record text its events make, and
/// its entry. **The bytes are not kept beside the text**: a
/// bare record's bytes become its text, so an input is held once.
pub struct Whole {
    pub record: RecordRead,
    pub text: String,
    /// The place in the input of each line of a run's file's text, and
    /// nothing for a bare record, whose text is the input line for line.
    places: Vec<u64>,
    pub entry: Entry,
}

impl Whole {
    /// The events `record.rs` reads of the text, in landing order, and for
    /// each line of the text whether it is one of them. **A line that is not
    /// is noted in the entry**, so a verb parses here before it asks its
    /// inputs what was passed over. The parse is the verb's step and not the
    /// unwrap's, so an input unwrapped is held once.
    pub fn events(&mut self) -> (Vec<Event>, Vec<bool>) {
        let (events, marks) = crate::record::parse_record_marked(&self.text);
        if events.len() < marks.len() {
            for (at, (line, read)) in self.text.split_inclusive('\n').zip(&marks).enumerate() {
                if !read {
                    let place = self.places.get(at).copied().unwrap_or(at as u64 + 1);
                    self.entry.passed.note(place, line.as_bytes());
                }
            }
        }
        (events, marks)
    }
}

/// Read every input whole, in order, or refuse naming the first that does
/// not open or does not read. **No line is counted**, each entry's `dropped`
/// left empty, for the one verb that counts its lines beside what each carried
/// across (`Dropped::line_past`). The lines are those of each [`Whole::text`].
///
/// **Inputs that hold more than `bound` bytes together are refused by name**,
/// as of 2026-12-30, since all of them are held at once: the files before any
/// is opened, and a pipe, which has no size to ask, once it has given more.
pub fn read_all_uncounted(paths: &[&str], bound: u64) -> Result<Vec<Whole>, Refusal> {
    // `-` is standard input, and a file of that name is not asked for.
    let files = paths.iter().filter(|path| **path != "-");
    let sizes = files.filter_map(|path| {
        let held = std::fs::metadata(path).ok()?;
        held.is_file().then_some(held.len())
    });
    let files: u64 = sizes.sum();
    if files > bound {
        return Err(past(paths, &format!("{files} bytes"), bound));
    }
    let mut wholes = Vec::new();
    let mut left = bound;
    let sources = open_all(paths).map_err(Refusal::record)?;
    for (path, source) in paths.iter().zip(sources) {
        let bytes = bytes_of(path, Box::new(source.take(left + 1))).map_err(Refusal::record)?;
        left = left
            .checked_sub(bytes.len() as u64)
            .ok_or_else(|| past(paths, "more", bound))?;
        wholes.push(unwrapped(path, bytes, false).map_err(Refusal::record)?);
    }
    Ok(wholes)
}

/// Whether [`read_all_uncounted`] takes these inputs together, by the bytes
/// each was read as, **for a verb that names them to a preload**.
pub fn within<'a>(wholes: impl Iterator<Item = &'a Whole>, bound: u64) -> Result<(), Refusal> {
    let (paths, sizes): (Vec<&str>, Vec<u64>) = wholes
        .map(|whole| (whole.entry.path.as_str(), whole.record.bytes))
        .unzip();
    let held: u64 = sizes.iter().sum();
    if held > bound {
        return Err(past(&paths, &format!("{held} bytes"), bound));
    }
    Ok(())
}

fn past(paths: &[&str], held: &str, bound: u64) -> Refusal {
    let who = match paths {
        [path] => format!("the input {} holds", shown(path)),
        _ => format!("the {} inputs together hold", paths.len()),
    };
    let why = format!("{who} {held}, and at most {bound} bytes are read at once");
    Refusal::of(RECORD_PAST_BOUND, why)
}

/// An opened input's bytes to its end, **for a verb that reads one input in two
/// ways**: a pipe gives its bytes once.
pub fn bytes_of(path: &str, mut source: Box<dyn BufRead>) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    source
        .read_to_end(&mut bytes)
        .map_err(|error| format!("the input {} does not read: {error}", shown(path)))?;
    Ok(bytes)
}

/// [`unwrap`] with no line counted, as [`read_all_uncounted`] reads.
pub fn unwrap_uncounted(path: &str, bytes: Vec<u8>) -> Result<Whole, String> {
    unwrapped(path, bytes, false)
}

/// One input's bytes unwrapped by form: a bare record's text as it stands,
/// a run's file's `event` bodies, each with its newline.
pub fn unwrap(path: &str, bytes: Vec<u8>) -> Result<Whole, String> {
    unwrapped(path, bytes, true)
}

fn unwrapped(path: &str, bytes: Vec<u8>, counted: bool) -> Result<Whole, String> {
    let form = feed::form_of(&bytes).ok_or_else(|| {
        format!(
            "the input {} holds no line of either form, a feed line or a record's event",
            shown(path)
        )
    })?;
    // **A record held whole is read through `record.rs`**, by every verb
    // that takes this road, and its envelope asks a `session`.
    let mut entry = Entry {
        form: Some(form),
        ended: true,
        path: path.to_owned(),
        dropped: Dropped::asking_session(),
        ..Entry::default()
    };
    let record = RecordRead::of_bytes(&bytes);
    let mut places: Vec<u64> = Vec::new();
    let text = match form {
        Form::Record => {
            if let Some(position) = feed_line_in(&bytes) {
                return Err(bare_holds_feed_line(path, position));
            }
            let text = text_of(bytes, &mut entry.passed).ok_or_else(|| {
                format!("the input {} does not read: it is not UTF-8", shown(path))
            })?;
            if counted {
                for line in text.lines() {
                    entry.dropped.line(line);
                }
            }
            text
        }
        Form::Feed => {
            let (events, report) = feed::read_placed(&bytes).map_err(|refusal| {
                format!("the input {} is not a run's file: {refusal}", shown(path))
            })?;
            let mut text = String::new();
            for (place, body) in events {
                places.push(place);
                if let Some(run) = run_of(body)
                    && !entry.runs.contains(&run)
                {
                    entry.runs.push(run);
                }
                if counted {
                    entry.dropped.line(body);
                }
                text.push_str(body);
                text.push('\n');
            }
            entry.report = Some(report);
            text
        }
    };
    Ok(Whole {
        record,
        text,
        places,
        entry,
    })
}

/// A bare record's bytes as text, or nothing where they are not UTF-8. **A
/// record cut inside a character ends in the middle of a line**: the line is
/// noted and leaves the text, which holds every line before it.
fn text_of(bytes: Vec<u8>, passed: &mut PassedOver) -> Option<String> {
    let mut bytes = match String::from_utf8(bytes) {
        Ok(text) => return Some(text),
        Err(why) if why.utf8_error().error_len().is_none() => why.into_bytes(),
        Err(_) => return None,
    };
    let last = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |at| at + 1);
    let place = bytes.iter().filter(|byte| **byte == b'\n').count() as u64 + 1;
    passed.note(place, &bytes[last..]);
    bytes.truncate(last);
    String::from_utf8(bytes).ok()
}

/// The place, counted from 1 over every line, of a bare record's first
/// feed line, if it holds one.
fn feed_line_in(bytes: &[u8]) -> Option<u64> {
    bytes
        .split(|byte| *byte == b'\n')
        .position(|line| feed::line_form(line) == Some(Form::Feed))
        .map(|at| at as u64 + 1)
}

/// **A bare record holding a feed line is neither form**, per
/// `weaver-analysis-Spec` section 2 as of 2026-12-21: the feed lines after a
/// stray event are refused by name, never skipped, as the feed road says
/// every foreign line.
fn bare_holds_feed_line(path: &str, position: u64) -> String {
    format!(
        "the input {} is neither form: it opens as a bare record, and its line at position \
         {position} is a feed line",
        shown(path)
    )
}
