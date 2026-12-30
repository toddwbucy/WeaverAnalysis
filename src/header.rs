//! The header every reading's first line carries, per `weaver-analysis-Spec`
//! section 5 and `weaver-analysis-web-contract` section 2.4 as of 2026-12-02.
//!
//! **One member, `header`, first on the first line of every reading verb's
//! output**, so a reader parses one shape before it parses the verb's own:
//! which verb wrote the lines, which emitter, which inputs it read, and which
//! runs the reading covers. It is added beside what each verb already writes,
//! never in place of it, per the contract's section 7: a reader built to an
//! earlier wire finds every member it read where it was.
//!
//! **Each member is present only where the verb knows it when it writes its
//! first line.** `records` names each input by its sha256 and its length, and
//! only where every input was read to its end before that line: a verb that
//! answers as it drains, `field`, writes its first line before it has seen
//! its input's end, and an input it has not seen whole has no digest it can
//! vouch for. `runs` is present where the verb names the runs it read.
//!
//! **`facts` carries the record's own facts once per run**, per
//! `weaver-analysis-web-contract` section 2.3 as of 2026-12-10 (this
//! repository's issue #11): each run's opening kind, `load` for a serving run
//! and `replay.opened` for a diagnostic one, and its bracket's outcome where
//! its first `replay.closed` stating a recognized one landed, so a reader
//! tells a serving series from a certified diagnostic one by what the record
//! said rather than by trusting that a gate ran upstream. Each is the
//! record's own spelling and each is absent where the drain did not see it: a
//! run whose first drained event is neither opening kind, as a drain begun
//! mid-run sees it, names no opening, and a run with no drained close stating
//! a recognized outcome names no bracket, which a reader of a `replay.opened`
//! run reads as not certified, whether the bracket never closed or closed
//! stating no outcome it knows. The facts are those of the runs the header
//! names, and of every run drained where it names none.

use std::collections::HashMap;
use std::io::{BufRead, Read};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};

/// The emitter, named by the crate and its version, which `build.rs` gives with
/// the commit it was built from where it knows one.
pub fn emitter() -> String {
    format!("weaver-analysis/{}", env!("WEAVER_ANALYSIS_VERSION"))
}

/// One input as the header names it: what was read of it, whole.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RecordRead {
    pub sha256: String,
    pub bytes: u64,
}

impl RecordRead {
    /// An input held whole in memory.
    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self {
            sha256: format!("{:x}", Sha256::digest(bytes)),
            bytes: bytes.len() as u64,
        }
    }
}

/// The header itself.
#[derive(Debug, Clone, Serialize)]
pub struct Header {
    pub verb: &'static str,
    pub emitter: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Vec<RecordRead>>,
    /// Each input's form and what its feed envelope showed, per
    /// `weaver-analysis-web-contract` section 2.4 as of 2026-12-21, present
    /// where `records` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feeds: Option<Vec<crate::input::FeedsEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<Vec<RunFact>>,
}

impl Header {
    pub fn new(verb: &'static str) -> Self {
        Self {
            verb,
            emitter: emitter(),
            records: None,
            feeds: None,
            runs: None,
            facts: None,
        }
    }

    /// Name the inputs, where every one of them was read to its end.
    pub fn records(mut self, records: Vec<Option<RecordRead>>) -> Self {
        self.records = records.into_iter().collect();
        self
    }

    /// Name the inputs and what their envelopes showed, both only where
    /// every input was read to its end: otherwise `feeds` rides the
    /// reading's closing line, and `records` is absent as before.
    pub fn inputs(mut self, inputs: &crate::input::Inputs) -> Self {
        self = self.records(inputs.records.clone());
        if inputs.ended() {
            self.feeds = Some(inputs.feeds());
        }
        self
    }

    pub fn runs(mut self, runs: Vec<String>) -> Self {
        self.runs = Some(runs);
        self
    }

    /// The record's facts for the runs this header names, in the order it
    /// names them, or for every run drained where it names none. Called
    /// after `runs`. Absent where no run is covered.
    pub fn facts(mut self, facts: &Facts) -> Self {
        let chosen: Vec<RunFact> = match &self.runs {
            Some(runs) => runs
                .iter()
                .filter_map(|run| facts.places.get(run).map(|at| facts.seen[*at].clone()))
                .collect(),
            None => facts.seen.clone(),
        };
        self.facts = (!chosen.is_empty()).then_some(chosen);
        self
    }

    /// The first line with the header put first in its object. The line is
    /// the verb's own serialization, so every member it carried crosses
    /// byte for byte after the header.
    pub fn first(&self, line: &str) -> String {
        let header = serde_json::to_string(self).expect("a header serializes");
        let body = line
            .strip_prefix('{')
            .expect("a reading's first line is a JSON object");
        if body.trim_start().starts_with('}') {
            format!("{{\"header\":{header}{body}")
        } else {
            format!("{{\"header\":{header},{body}")
        }
    }
}

/// One run's facts as the record stated them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunFact {
    pub run: String,
    /// The kind of the run's first drained event, where it is an opening
    /// kind: `load` or `replay.opened`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening: Option<String>,
    /// The `outcome.kind` the run's first `replay.closed` stating a
    /// recognized one carried, `certified`, `diverged` or `abandoned`, where
    /// it landed. A later close changes nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bracket: Option<String>,
}

/// The facts of every run drained, in the order each run first landed. It
/// rides beside a verb's own reader through [`Both`], or reads a record held
/// whole through [`Facts::of`], and never refuses or stops a drain.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    seen: Vec<RunFact>,
    /// Each run's place in `seen`: a record may hold thousands of runs, and
    /// every event asks for its own.
    places: HashMap<String, usize>,
}

impl Facts {
    pub fn of(events: &[Event]) -> Self {
        let mut facts = Self::default();
        for event in events {
            facts.event(event);
        }
        facts
    }
}

impl Reader for Facts {
    fn event(&mut self, event: &Event) -> Step {
        let kind = event.envelope.kind.as_str();
        let at = match self.places.get(&event.envelope.run) {
            Some(at) => *at,
            None => {
                self.seen.push(RunFact {
                    run: event.envelope.run.clone(),
                    opening: matches!(kind, "load" | "replay.opened").then(|| kind.to_string()),
                    bracket: None,
                });
                let at = self.seen.len() - 1;
                self.places.insert(event.envelope.run.clone(), at);
                at
            }
        };
        // **The first close that states a recognized outcome is the run's
        // bracket**, and a later close neither replaces nor clears it: the rule
        // `brackets` fills a reading by. `signals` and `lens` stop at the run's
        // first close and refuse any but `certified`, so where they write a
        // header the two agree.
        if kind == "replay.closed" && self.seen[at].bracket.is_none() {
            self.seen[at].bracket = event
                .payload
                .as_deref()
                .and_then(|p| value_at(p, "outcome.kind"))
                .and_then(|v| serde_json::from_str::<String>(v.get()).ok())
                .filter(|k| matches!(k.as_str(), "certified" | "diverged" | "abandoned"));
        }
        Step::Continue
    }
}

/// A verb's reader with the facts drained beside it: each line reaches both
/// within the one call, so a close the reader stops on is a close the facts
/// hold, and the reader's own answer is the drain's.
pub struct Both<'a> {
    pub facts: &'a mut Facts,
    pub reader: &'a mut dyn Reader,
}

impl Reader for Both<'_> {
    fn event(&mut self, event: &Event) -> Step {
        self.facts.event(event);
        self.reader.event(event)
    }

    fn line(&mut self, line: &str) -> Step {
        if let Some(event) = Event::parse(line) {
            self.facts.event(&event);
        }
        self.reader.line(line)
    }

    fn end(&mut self) -> Step {
        self.reader.end()
    }

    /// The reader's own answer: the facts are drained beside a reading and
    /// are not it, so a line the reader read was not passed over.
    fn asks_session(&self) -> bool {
        self.reader.asks_session()
    }

    fn said(&mut self, run: Option<&str>, said: &crate::feed::Break) -> Step {
        self.reader.said(run, said)
    }
}

/// A byte stream that counts and hashes what its reader consumes, and knows
/// whether its reader reached the end.
pub struct Counted<R> {
    inner: R,
    hash: Sha256,
    bytes: u64,
    ended: bool,
}

impl<R: BufRead> Counted<R> {
    pub fn new(inner: R) -> Self {
        Self {
            inner,
            hash: Sha256::new(),
            bytes: 0,
            ended: false,
        }
    }

    /// What was read, where the reader reached the end; else nothing, since
    /// a digest of part of an input names no input.
    pub fn record(&self) -> Option<RecordRead> {
        self.ended.then(|| RecordRead {
            sha256: format!("{:x}", self.hash.clone().finalize()),
            bytes: self.bytes,
        })
    }
}

impl<R: BufRead> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n == 0 && !buf.is_empty() {
            self.ended = true;
        }
        self.hash.update(&buf[..n]);
        self.bytes += n as u64;
        Ok(n)
    }
}

impl<R: BufRead> BufRead for Counted<R> {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        let buffer = self.inner.fill_buf()?;
        if buffer.is_empty() {
            self.ended = true;
        }
        Ok(buffer)
    }

    fn consume(&mut self, amount: usize) {
        // The buffer the caller consumes from is the one `fill_buf` answered,
        // still held by the inner reader, so asking again reads nothing.
        if let Ok(buffer) = self.inner.fill_buf() {
            let taken = amount.min(buffer.len());
            self.hash.update(&buffer[..taken]);
        }
        self.bytes += amount as u64;
        self.inner.consume(amount);
    }
}
