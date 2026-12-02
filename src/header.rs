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

use std::io::{BufRead, Read};

use serde::Serialize;
use sha2::{Digest, Sha256};

/// The emitter, named by the crate and its version.
pub fn emitter() -> String {
    format!("weaver-analysis/{}", env!("CARGO_PKG_VERSION"))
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs: Option<Vec<String>>,
}

impl Header {
    pub fn new(verb: &'static str) -> Self {
        Self {
            verb,
            emitter: emitter(),
            records: None,
            runs: None,
        }
    }

    /// Name the inputs, where every one of them was read to its end.
    pub fn records(mut self, records: Vec<Option<RecordRead>>) -> Self {
        self.records = records.into_iter().collect();
        self
    }

    pub fn runs(mut self, runs: Vec<String>) -> Self {
        self.runs = Some(runs);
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
