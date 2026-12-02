//! One run's transcript, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-02: its turn boundaries, its messages and its generations, one
//! JSON line each, in the order the record landed them.
//!
//! **It is the text a front end shows above the series.** Each message
//! crosses with its `role` and `content` as the record spelled them, and each
//! generation with the `emission` its `model.output` carried. A generation
//! line also carries `generation`, its index among the entries `signals`
//! writes for the run, counted the same way: a measurement whose drawn
//! tokens read is an entry, and one whose tokens do not read is not. So the
//! transcript and the series join on the run and that index, with no
//! alignment of tokens to characters, which the record does not carry and
//! this crate does not derive.
//!
//! **Each generation line stands where its `model.output` landed**, and the
//! measurement that closes it fills in its index, its token count and its own
//! sequence as `measured`. A generation whose measurement never landed still
//! shows its text, with no index, since `signals` wrote no entry for it, and
//! a measurement with no output before it in its turn stands where it landed.

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};

/// One line of the transcript.
#[derive(Debug, Serialize)]
pub struct Line {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    pub sequence: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emission: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invalid_utf8: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_count: Option<usize>,
    /// The sequence of the measurement that closed the generation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured: Option<String>,
}

impl Line {
    fn new(kind: &str, turn: Option<String>, sequence: String) -> Self {
        Self {
            kind: kind.to_string(),
            turn,
            sequence,
            role: None,
            content: None,
            close: None,
            generation: None,
            emission: None,
            invalid_utf8: None,
            finish: None,
            output_count: None,
            measured: None,
        }
    }
}

// The transcript admits a line with no session, as the other serving
// readers do.
#[derive(Deserialize)]
struct Envelope {
    sequence: String,
    run: String,
    turn: Option<String>,
    kind: String,
    payload: Option<Box<RawValue>>,
}

/// A generation's output line, open until a measurement in its turn closes it.
struct Open {
    turn: Option<String>,
    at: usize,
}

/// The transcript of one run, gathered on the drain.
pub struct Transcript {
    /// The run asked for, or none, in which case the record's one run.
    asked: Option<String>,
    pub run: Option<String>,
    pub lines: Vec<Line>,
    open: Option<Open>,
    entries: usize,
    /// A second run met where none was asked for.
    pub second: Option<String>,
    /// Whether any line of the run was drained, so a run the record holds
    /// with nothing to show is told from a run it does not hold.
    pub seen: bool,
}

impl Transcript {
    pub fn new(asked: Option<String>) -> Self {
        Self {
            run: asked.clone(),
            asked,
            lines: Vec::new(),
            open: None,
            entries: 0,
            second: None,
            seen: false,
        }
    }

    fn observe(&mut self, envelope: Envelope) -> Step {
        match (&self.asked, &self.run) {
            (Some(asked), _) if *asked != envelope.run => return Step::Continue,
            (None, None) => self.run = Some(envelope.run.clone()),
            (None, Some(run)) if *run != envelope.run => {
                self.second = Some(envelope.run);
                return Step::Done;
            }
            _ => {}
        }
        self.seen = true;
        let payload = envelope.payload.as_deref();
        let spliced = |key: &str| {
            payload
                .and_then(|p| value_at(p, key))
                .filter(|v| v.get() != "null")
                .map(RawValue::to_owned)
        };
        let kind = envelope.kind.as_str();
        match kind {
            "turn.started" => self
                .lines
                .push(Line::new(kind, envelope.turn, envelope.sequence)),
            "turn.closed" => {
                let mut line = Line::new(kind, envelope.turn, envelope.sequence);
                line.close = spliced("close");
                self.lines.push(line);
            }
            _ if kind.starts_with("message.") => {
                let mut line = Line::new(kind, envelope.turn, envelope.sequence);
                line.role = spliced("role");
                line.content = spliced("content");
                self.lines.push(line);
            }
            "model.output" => {
                let mut line = Line::new("generation", envelope.turn.clone(), envelope.sequence);
                line.emission = spliced("emission");
                line.invalid_utf8 = spliced("invalid_utf8");
                line.finish = spliced("finish");
                self.open = Some(Open {
                    turn: envelope.turn,
                    at: self.lines.len(),
                });
                self.lines.push(line);
            }
            "model.measurement" => {
                let at = match self.open.take() {
                    Some(open) if open.turn == envelope.turn => open.at,
                    _ => {
                        let line =
                            Line::new("generation", envelope.turn, envelope.sequence.clone());
                        self.lines.push(line);
                        self.lines.len() - 1
                    }
                };
                let line = &mut self.lines[at];
                line.measured = Some(envelope.sequence);
                let tokens = payload
                    .and_then(|p| value_at(p, "output_tokens"))
                    .and_then(|v| serde_json::from_str::<Vec<u32>>(v.get()).ok());
                if let Some(tokens) = tokens {
                    line.generation = Some(self.entries);
                    line.output_count = Some(tokens.len());
                    self.entries += 1;
                }
            }
            _ => {}
        }
        Step::Continue
    }
}

impl Reader for Transcript {
    fn event(&mut self, _event: &Event) -> Step {
        Step::Continue
    }

    fn line(&mut self, line: &str) -> Step {
        match serde_json::from_str::<Envelope>(line) {
            Ok(envelope) => self.observe(envelope),
            Err(_) => Step::Continue,
        }
    }
}
