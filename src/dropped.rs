//! conforms: analysis-dropped-members-are-named
//!
//! The members a record holds that this crate does not know, per
//! `weaver-analysis-Spec` section 2 as of 2026-12-24: each named by its kind
//! and its key path with a count, and none of them read, placed or
//! interpreted.
//!
//! **A reader passes over what it does not know**, which is section 2's rule
//! and stands. This says what was passed over, so a member the writer added
//! is found by the first reading of it and not by a person comparing two
//! documents.
//!
//! **One mechanism for every verb.** Each event line is counted where the
//! inputs hand it on (`input.rs`), before any reader sees it, so what is
//! known is the crate's and not one verb's. [`KNOWN`] is that list.
//!
//! **A line is counted where it is a record's event**: one object whose
//! `sequence`, `run` and `kind` are strings, which is the form `feed.rs`
//! reads a bare line by and the part every reader's envelope shares. What a
//! reader asks beyond it is that reader's own, and is not asked here:
//! `record.rs` asks a `session`, `inventory.rs` and `signals.rs` take one
//! where it stands, and `transcript.rs` asks none. So every line some
//! reading reads is counted. One envelope is kept, and not one per road,
//! because readers of two envelopes share one drain (`runs` drains beside
//! the header's reader, which asks a `session`), and because the line says
//! what the inputs held, which no verb's choice of reader changes.
//!
//! **An event a reader passed over for want of a `session` is said**, as of
//! 2026-12-24: where the verb's reader asks one ([`Dropped::asking_session`])
//! an event of a kind the crate knows that holds none is counted under
//! [`NO_SESSION`], so a verb that answers says what it passed over. A verb
//! that refuses the record says no dropped line: `acts` and `preload` name
//! the want of a `session` in the refusal itself, and the refusals of the
//! other verbs that ask one do not.
//!
//! **A key is spelled so that it is never read as the path's own marks**, as
//! of 2026-12-24 ([`spelled`]): a `\` stands before each `\`, `.`, `*`, `[`
//! and `(` a key holds. **A key given twice in one object is one member, the
//! last**, as every reading through a map has it ([`each_member`]).
//!
//! **A preload counts beside its projection.** What crossed is not dropped,
//! and only the projection knows what crossed, event by event, so
//! [`Dropped::line_past`] takes that from the distillate itself
//! (`project.rs`) and holds no rule of the election here.
//!
//! **What it holds is bounded and does not grow with the record**: a count
//! per name, at most [`CHILDREN`] names under one member and [`NAMES`] in
//! all, a name of at most [`KEY`] bytes, and [`DEPTH`] levels under a member
//! that is not known. A member whose own keys are data, as a map from a
//! digest is, keeps the first [`CHILDREN`] of them and counts the rest under
//! `*`.
//!
//! **A name once given is kept, and a bound refuses only a new one**, as of
//! 2026-12-24. The names kept are the first seen, in the order the lines are
//! read, under one member and in all alike: a count that began under a name
//! stays under it, so a reading of more of one record takes back no name a
//! shorter reading gave, and nothing is moved when a bound is met. The lines
//! of one input are read in one order, so its line is one line. Where
//! counts are joined, several inputs' and an event's gathered apart, the
//! names join in the one order they were first read ([`Node::take`]).

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::de::{Deserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::project::Carried;

/// The names one member's children take before a new one counts as `*`.
const CHILDREN: usize = 32;
/// The names one reading takes in all before a new one counts as `*`.
const NAMES: usize = 256;
/// The name every key past a bound counts under, in the member it stands in.
const REST: &str = "*";
/// What an element that is an object or an array is named.
const ELEMENT: &str = "[]";
/// The longest key that is a name.
const KEY: usize = 64;
/// The levels named from a member that is not known down.
const DEPTH: usize = 4;

/// The envelope's members, read or not.
const ENVELOPE: &[&str] = &[
    "session",
    "run",
    "turn",
    "sequence",
    "kind",
    "payload",
    "subsystem",
    "wall_ms",
    "monotonic_ns",
    "causal_parent",
];

/// Each kind this crate knows, with the payload members it knows of it.
///
/// **Known is read by some verb, or named in the Spec and deliberately not
/// read.** The second sort is marked here `unread`, and is not dropped: the
/// crate knows what it passes over.
///
/// A path names a member with all that is beneath it, so a member spliced
/// whole is one path. A member of which only some are known is given by those
/// paths alone, `stop.max_tokens`, and the rest beneath it are not known.
/// `*` is the whole payload. A step ending in `[]` is a list's element, so
/// `loops[].name` is the `name` of each entry of `loops`.
pub const KNOWN: &[(&str, &[&str])] = &[
    // `boot`, `command`, `inputs` and `uid` are unread.
    (
        "admin.act",
        &[
            "act",
            "verb",
            "answer",
            "refused",
            "run",
            "save_point",
            "started_wall_ms",
            "ended_wall_ms",
            "started_monotonic_ns",
            "ended_monotonic_ns",
            "boot",
            "command",
            "inputs",
            "uid",
        ],
    ),
    // `schema` is unread. The composer is known by its three members and not
    // whole, though `runs` splices it and both comparisons hold every member
    // of it to agree: a member the agent adds to it is said, on the
    // Planner's ruling of 2026-12-24.
    (
        "load",
        &[
            "beside",
            "changes",
            "composer.binary",
            "composer.file",
            "composer.sha256",
            "declaration",
            "field",
            "lineage",
            "loops[].file",
            "loops[].max_decodes",
            "loops[].name",
            "loops[].sha256",
            "reset",
            "runner",
            "schema",
            "shell_con",
            "stack",
            "state_member",
            "tee",
            "turn_context",
        ],
    ),
    ("unload", &[]),
    (
        "turn.started",
        &[
            "request",
            "source",
            "loop",
            "conversation",
            "exchange",
            "person",
        ],
    ),
    // `exchange`, the crossing of the gate, tells whose turn it is on a start
    // and a close (`turns.rs`), and is unread on the other kinds.
    (
        "turn.closed",
        &["close", "reply", "reply_text", "reason", "exchange"],
    ),
    ("reply.ended", &["exchange", "turn", "end", "report"]),
    ("message.system", &["role", "content"]),
    ("message.user", &["role", "content"]),
    ("message.assistant", &["role", "content"]),
    ("message.tool_result", &["role", "content"]),
    ("message.restored", &["*"]),
    ("tool.call.started", &["name", "arguments", "exchange"]),
    (
        "tool.call.completed",
        &[
            "outcome", "content", "reason", "detail", "partial", "by", "exchange",
        ],
    ),
    ("model.context", &["scale", "prefix"]),
    (
        "model.request",
        &["rendered", "template", "sampling", "stop.max_tokens"],
    ),
    (
        "model.output",
        &["emission", "finish", "resident", "capacity", "invalid_utf8"],
    ),
    (
        "model.measurement",
        &[
            "adapter.scale",
            "device",
            "engine",
            "entropies",
            "input_tokens",
            "model",
            "output_token_bytes",
            "output_tokens",
            "perplexity",
            "surprisals",
            "timings.decode_ns",
            "timings.prefill_ns",
            "weights_hash",
        ],
    ),
    ("model.field", &["position", "ranked", "realized"]),
    ("flush", &["resident_before", "resident_after", "scale"]),
    (
        "elision",
        &["from", "to", "resident_before", "resident_after", "scale"],
    ),
    ("recall", &["ask", "returned", "count", "seated"]),
    ("refusal", &["seam", "asked", "refusal", "case", "exchange"]),
    // `account.organ` is unread.
    (
        "fault",
        &[
            "case",
            "account.organ",
            "account.lost",
            "account.first_missing",
        ],
    ),
    ("score", &["*"]),
    // A rebuild carries these whole (section 4).
    ("state.write", &["*"]),
    ("state.append", &["*"]),
    ("state.change", &["*"]),
    ("state.remove", &["*"]),
    ("state.clear", &["*"]),
    ("conversation.set", &["*"]),
    // The members section 8 shows.
    (
        "turn.path",
        &[
            "state",
            "english",
            "risky",
            "ste",
            "hold_ms",
            "deadline_ns",
            "deadline_wall_ms",
            "line",
            "uid",
            "cause",
            "by",
            "of_turn",
            "of_sequence",
            "tag",
        ],
    ),
    (
        "match",
        &[
            "state",
            "side",
            "answer_of",
            "at",
            "text",
            "text_bytes",
            "pair",
            "hop",
            "parent",
            "row",
            "action_kind",
            "action",
            "bound",
            "cause",
            "translation",
            "translate_ns",
            "started_ns",
            "script_ns",
        ],
    ),
    ("replay.opened", &["reader_elected"]),
    // The model's file, its weights, the template and the digest of what was
    // fed are unread: a replay's result holds each generation to the record's.
    (
        "replay.identity",
        &[
            "fed_sha256",
            "model",
            "replayed_run",
            "replayed_session",
            "template",
            "through",
            "weights_hash",
        ],
    ),
    ("replay.closed", &["outcome"]),
    (
        "replay.fed",
        &[
            "run", "through", "turns", "tokens", "sha256", "outcome", "tools",
        ],
    ),
    ("fork.opened", &["run", "source"]),
    ("fork.closed", &["run", "outcome", "lost"]),
    (
        "replay.changed",
        &["at", "what", "from_sha256", "to_sha256"],
    ),
    ("residual.column", &["position", "values"]),
    ("loop.ask", &["*"]),
    // Unread, the whole payload of each.
    ("save_point", &["*"]),
    ("tool.return_rejected", &["*"]),
];

/// Where a path stands against a kind's known members.
enum Place {
    /// Known, with all beneath it.
    Known,
    /// Some of what is beneath it is known, an object's members.
    Within,
    /// Some of what is beneath it is known, the members of a list's elements.
    Elements,
    Unknown,
}

fn place(known: &[&str], path: &str) -> Place {
    let (mut within, mut elements) = (false, false);
    for member in known {
        if *member == "*" || *member == path {
            return Place::Known;
        }
        if let Some(rest) = member.strip_prefix(path) {
            within |= rest.starts_with('.');
            elements |= rest.starts_with("[].");
        }
    }
    if within {
        Place::Within
    } else if elements {
        Place::Elements
    } else {
        Place::Unknown
    }
}

/// One member's count, and what was named beneath it.
#[derive(Debug, Clone, Default)]
struct Node {
    count: u64,
    beneath: BTreeMap<String, Node>,
    /// How many names its count had given when this one was first read, so
    /// the names of one count stand in one order, whatever member each is
    /// under. A mark and a member the crate knows are no names and hold 0:
    /// each joins where its member does ([`Node::flat`]).
    seen: usize,
    /// A member the crate knows, held only for what is beneath it
    /// ([`Node::known`]). It is no name, so no bound counts it.
    known: bool,
}

impl Node {
    /// The child of this name, where the bounds allow one more, else `*`.
    ///
    /// **A name once given is kept**: a bound refuses a new name and takes
    /// none back, so the first [`CHILDREN`] seen under a member stay named
    /// and only the keys past them count under `*`. The three marks, `*`,
    /// [`SHAPE`] and [`NO_SESSION`], are no key's name and stand under no
    /// bound: a member holds at most one of each. **`key` is a name as the
    /// line writes it**, a record's key through [`spelled`], so no key of a
    /// record is one of the marks.
    fn child(&mut self, key: &str, names: &mut usize) -> &mut Node {
        if !mark(key) && !self.beneath.contains_key(key) {
            let named = self
                .beneath
                .iter()
                .filter(|(held, node)| !mark(held) && !node.known)
                .count();
            if named >= CHILDREN || key_bytes(key) > KEY || *names >= NAMES {
                return self.beneath.entry(REST.into()).or_default();
            }
            self.beneath.insert(
                key.to_owned(),
                Node {
                    seen: *names,
                    ..Node::default()
                },
            );
            *names += 1;
        }
        self.beneath.entry(key.to_owned()).or_default()
    }

    /// The child that is a member the crate knows, on the way to what is
    /// beneath it: `payload`, and a member known by a path beneath it, as
    /// `stop` and `adapter` are.
    ///
    /// **A known member is no name and stands under no bound.** It is named
    /// by the crate's own list and not by the record, so it is no data, and
    /// there are no more of them than `KNOWN` holds. Were it bounded as a
    /// key is, a mark beneath it would lose the member it is about once the
    /// keys not known beside it met the bound, `payload.*(shape)` for
    /// `payload.adapter(shape)`, and each known member seen first would take
    /// the place of a name.
    fn known(&mut self, key: &str) -> &mut Node {
        self.beneath.entry(key.to_owned()).or_insert_with(|| Node {
            known: true,
            ..Node::default()
        })
    }

    /// Every node beneath this one with its count, by its steps from here,
    /// each a key and whether the crate knows it, and by when it was first
    /// read: its own `seen`, or for a mark or a known member, which hold
    /// none, that of the nearest name above it.
    fn flat<'n>(&'n self, steps: &mut Steps<'n>, above: usize, all: &mut Vec<Read<'n>>) {
        for (key, child) in &self.beneath {
            let seen = child.seen.max(above);
            steps.push((key, child.known));
            all.push((seen, steps.clone(), child.count));
            child.flat(steps, seen, all);
            steps.pop();
        }
    }

    /// Another's counts added to this one's, within the same bounds. **Its
    /// names join in the one order it first read them**, as of 2026-12-24,
    /// whatever kind or member each stands under, so the names kept over
    /// several inputs are exactly the first read over the inputs in their
    /// order. Until that date they joined member by member, each with all
    /// beneath it and a known member first, so a name read later could take
    /// the last place from one read before it.
    ///
    /// Each node is walked to by its steps from the top. A step this count
    /// already holds is found again, and one a bound refused is refused
    /// again, a bound never being unmet, so a node lands beneath wherever
    /// its member landed: under its own name, or under `*`. The sort is
    /// stable and a member is listed before what is beneath it, so a mark or
    /// a known member, which sorts with the name above it, follows that name.
    fn take(&mut self, other: &Node, names: &mut usize) {
        self.count += other.count;
        let mut all = Vec::new();
        other.flat(&mut Vec::new(), 0, &mut all);
        all.sort_by_key(|(seen, ..)| *seen);
        for (_, steps, count) in all {
            let mut node = &mut *self;
            for (key, known) in steps {
                node = if known {
                    node.known(key)
                } else {
                    node.child(key, names)
                };
            }
            node.count += count;
        }
    }

    fn list(&self, kind: &str, path: &str, names: &mut Vec<Name>) {
        if self.count > 0 {
            names.push(Name {
                kind: kind.to_owned(),
                path: path.to_owned(),
                count: self.count,
            });
        }
        for (key, child) in &self.beneath {
            let path = match (path, key.as_str()) {
                ("", key) => key.to_owned(),
                (path, ELEMENT) => format!("{path}{ELEMENT}"),
                (path, SHAPE) => format!("{path}{SHAPE}"),
                (path, key) => format!("{path}.{key}"),
            };
            child.list(kind, &path, names);
        }
    }
}

/// A node's steps from the top of its count: each a key, and whether it is
/// a member the crate knows.
type Steps<'n> = Vec<(&'n str, bool)>;

/// One node of a count on its way into another: when it was first read, its
/// steps, and its count.
type Read<'n> = (usize, Steps<'n>, u64);

/// One member not known, as the line on standard error names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Name {
    /// The event's kind, a kind the crate does not know as [`spelled_kind`]
    /// writes it, and `*` the kinds past a bound.
    pub kind: String,
    /// The key path from the event's own members, each key as [`spelled`]
    /// writes it, `[]` an element that is an object or an array, `*` the
    /// names past a bound, [`SHAPE`] closing the path of a member that is not
    /// of the shape known, [`LINE`] the whole event, of a kind that is not
    /// known, and [`NO_SESSION`] the whole event, passed over for want of a
    /// `session`.
    pub path: String,
    pub count: u64,
}

/// The path of an event whose kind is not known. Its members are not named:
/// they are none of them known, and the kind says so.
pub const LINE: &str = "(line)";

/// What closes the path of a member that stands in a shape the crate does
/// not know, per `weaver-analysis-Spec` section 2 as of 2026-12-24: a payload
/// that is no object, `payload(shape)`, and a member known only by a path
/// beneath it that is no object, as `payload.stop(shape)` where the crate
/// knows `stop.max_tokens`. **The path is the member's own, as spelled, and
/// the mark says why it is named**: the member is known and this value of it
/// was passed over, which the bare path, that of a member not known, would
/// not say. **Nothing beneath it is named**, since what stands there is a
/// value and no member: a number, a string or a list, which is data. A
/// `null` is not marked: it holds nothing, and reads as the member absent.
pub const SHAPE: &str = "(shape)";

/// The path of an event of a kind the crate knows that the verb's reader
/// passed over for want of a `session`, per `weaver-analysis-Spec` section 2
/// as of 2026-12-24: the event holds no `session` that is one string, and
/// the reader's envelope asks one (`record.rs`). **It is said only of a
/// reading whose reader asks**: `runs`, `signals` and `transcript` read such
/// a line, and say nothing was passed over. **Its members are named beside
/// it as before**, what the line held being no less for who read it. An
/// event of a kind not known is [`LINE`] with or without a `session`: no
/// reader reads it either way, and the one mark says so.
pub const NO_SESSION: &str = "(no session)";

/// Whether a name is one of the line's own marks, which no bound counts.
fn mark(name: &str) -> bool {
    name == REST || name == SHAPE || name == NO_SESSION
}

/// **A key as a path spells it**, per `weaver-analysis-Spec` section 2 as of
/// 2026-12-24: a `\` before each `\`, `.`, `*`, `[` and `(` it holds, and
/// every other key byte for byte as the record spelled it. A path steps by
/// `.`, and each mark opens with `*`, `[` or `(`, so with the five escaped a
/// key is never read as a step or as a mark: a key spelled `a.b` is
/// `a\.b` and not the `b` of `a`, and keys spelled `*`, `q[]`, `r(shape)`
/// and `(line)` are `\*`, `q\[]`, `r\(shape)` and `\(line)`. A reader of
/// the line reads a path from its start: a `\` gives the character after it
/// as the key's own, and any other `.`, `*`, `[` or `(` is the path's.
///
/// **An escape is chosen over one name for all such keys**, because the line
/// is there to name what the writer added, and a key spelled with a mark is
/// as likely a mistake as any. **Every key with one of the five is escaped,
/// and not only one that spells a whole mark**, so the rule is one sentence
/// and a mark added later, opening as these do, needs no new one.
///
/// Until that date a key was written as spelled, so `{"a.b":1,"a":{"b":2}}`
/// gave two rows of one path (this repository's issue #53), and a key
/// spelled as a mark read as the mark (issue #54).
fn spelled(key: &str) -> Cow<'_, str> {
    escaped(key, true)
}

/// **A kind not known as the line's `kind` spells it**: escaped as a key is
/// but for its `.`, which a kind holds by its form and which is no step
/// there. So a kind spelled `*` is `\*`, and is not the kinds past a bound.
fn spelled_kind(kind: &str) -> Cow<'_, str> {
    escaped(kind, false)
}

/// The bytes of the key a name spells, its escapes not counted, so that the
/// longest key that is a name is the [`KEY`] bytes it was before the escape:
/// a key the line named until 2026-12-24 is named still, and a name is at
/// most twice [`KEY`].
fn key_bytes(name: &str) -> usize {
    let mut bytes = name.bytes();
    let mut count = 0;
    while let Some(byte) = bytes.next() {
        if byte == b'\\' {
            bytes.next();
        }
        count += 1;
    }
    count
}

fn escaped(text: &str, steps: bool) -> Cow<'_, str> {
    let syntax = |c: char| matches!(c, '\\' | '*' | '[' | '(') || (steps && c == '.');
    if !text.contains(syntax) {
        return Cow::Borrowed(text);
    }
    let mut spelled = String::with_capacity(text.len() + 1);
    for c in text.chars() {
        if syntax(c) {
            spelled.push('\\');
        }
        spelled.push(c);
    }
    Cow::Owned(spelled)
}

/// What the drained lines held and the crate does not know.
#[derive(Debug, Clone, Default)]
pub struct Dropped {
    /// The kinds, as one node's children, so that one order runs over them
    /// all: a kind the crate knows is held as a known member is
    /// ([`Node::known`]), for the members beneath it, and a kind not known
    /// is a name, bounded as a key is.
    kinds: Node,
    /// The names held in all.
    names: usize,
    /// Whether the reader of these lines asks a `session` of an event.
    session_asked: bool,
    /// The events that hold no `session`, of any kind, where one is asked.
    no_session: u64,
}

impl Dropped {
    /// The count for a reading whose reader asks a `session` of an event
    /// (`stream::Reader::asks_session`), so an event without one is counted
    /// under [`NO_SESSION`]. The default asks none.
    pub fn asking_session() -> Self {
        Self {
            session_asked: true,
            ..Self::default()
        }
    }

    /// How many events the reader passed over for want of a `session`, of a
    /// kind known or not.
    pub fn no_session(&self) -> u64 {
        self.no_session
    }

    /// **The refusal of a verb that read no event because none holds a
    /// `session`**, per `weaver-analysis-Spec` section 2 as of 2026-12-24, or
    /// nothing where no event was passed over for want of one. A refusal
    /// names no dropped member, so the sentence itself says what was passed
    /// over: until that date `preload` answered "the record holds no event"
    /// and `acts` "the record holds no run" of a record that held both.
    pub fn none_read(&self, verb: &str) -> Option<String> {
        let events = match self.no_session {
            0 => return None,
            1 => "1 event".to_owned(),
            several => format!("{several} events"),
        };
        Some(format!(
            "the record holds {events} with no `session`, and {verb} reads no event without \
             one: it read none"
        ))
    }

    /// Count one line. A line that is no event is not counted, since every
    /// reader passes it over whole.
    pub fn line(&mut self, line: &str) {
        self.line_past(line, None);
    }

    /// Count one line of a preload's input beside what its event carried
    /// across: `None` where the event did not cross, else the distillate's
    /// own account. **A member is named only if it did not cross**, and one
    /// that is known is named nowhere:
    /// - an event that did not cross is counted as any verb counts it;
    /// - the envelope crosses as its five walked members and no other, so a
    ///   member of it that is not known is named whatever crossed;
    /// - a payload that crossed whole names nothing;
    /// - a payload that crossed by key paths names what stands at none of
    ///   them and beneath none. A member above a path is named, since the
    ///   pairs hold that part of it and not the member.
    ///
    /// **An event of a kind not known that crossed is not `(line)`**, which
    /// would say the event was passed over: its envelope went, so what did
    /// not is named member by member, as a known kind's is.
    pub fn line_past(&mut self, line: &str, crossed: Option<&Carried>) {
        let Some(event) = Line::parse(line) else {
            return;
        };
        let carried: &[String] = match crossed {
            Some(Carried::Paths(paths)) => paths,
            Some(Carried::Whole) | None => &[],
        };
        let payload = event
            .payload
            .filter(|_| !matches!(crossed, Some(Carried::Whole)));
        // An event that holds no `session` where the reader asks one was
        // passed over, and never crossed.
        let unread = self.session_asked && !event.session;
        self.no_session += u64::from(unread);
        let Some((kind, known)) = KNOWN.iter().find(|(kind, _)| *kind == event.kind) else {
            let kind = spelled_kind(&event.kind);
            if crossed.is_none() {
                self.kinds.child(&kind, &mut self.names).count += 1;
                return;
            }
            // Gathered apart, so a line that names nothing takes no name.
            let (mut root, mut names) = (Node::default(), 0);
            for key in &event.others {
                root.child(&spelled(key), &mut names).count += 1;
            }
            if let Some(payload) = payload {
                payload_walk(&[], payload, &mut root, &mut names, carried);
            }
            if !root.beneath.is_empty() {
                let held = self.kinds.child(&kind, &mut self.names);
                held.take(&root, &mut self.names);
            }
            return;
        };
        if unread {
            let root = self.kinds.known(kind);
            root.child(NO_SESSION, &mut self.names).count += 1;
        }
        if event.others.is_empty() && payload.is_none() {
            return;
        }
        let root = self.kinds.known(kind);
        for key in &event.others {
            root.child(&spelled(key), &mut self.names).count += 1;
        }
        if let Some(payload) = payload {
            payload_walk(known, payload, root, &mut self.names, carried);
        }
    }

    /// Another input's counts added, its names in the order it first read
    /// them ([`Node::take`]).
    pub fn take(&mut self, other: Dropped) {
        self.no_session += other.no_session;
        self.kinds.take(&other.kinds, &mut self.names);
    }

    /// Each name with its count, by kind and then by path.
    pub fn names(&self) -> Vec<Name> {
        let mut names = Vec::new();
        for (kind, node) in &self.kinds.beneath {
            if node.known {
                node.list(kind, "", &mut names);
                continue;
            }
            // A kind not known: its events passed over whole are `(line)`,
            // and the members of those a preload sent on stand under their
            // own paths.
            if node.count > 0 {
                names.push(Name {
                    kind: kind.clone(),
                    path: LINE.to_owned(),
                    count: node.count,
                });
            }
            for (key, member) in &node.beneath {
                member.list(kind, key, &mut names);
            }
        }
        names.sort_by(|a, b| (&a.kind, &a.path).cmp(&(&b.kind, &b.path)));
        names
    }
}

/// The line that says them, or none where nothing was dropped.
pub fn said(names: &[Name]) -> Option<String> {
    #[derive(Serialize)]
    struct Said<'a> {
        dropped: &'a [Name],
    }
    (!names.is_empty())
        .then(|| serde_json::to_string(&Said { dropped: names }).expect("the names serialize"))
}

/// An event line: its kind, its payload raw, and the envelope's members that
/// are not known. **It asks for what every reader's envelope asks, and no
/// more**: a `sequence`, a `run` and a `kind`, each a string and each once,
/// since every reader's envelope refuses a member given twice. A `session`
/// is not asked for: `runs`, `signals` and `transcript` read a line without
/// one, and a line a reading reads is a line that is counted. Whether it
/// holds one is kept, for the reading whose reader asks ([`NO_SESSION`]).
struct Line<'a> {
    kind: Cow<'a, str>,
    payload: Option<&'a RawValue>,
    /// Each once, a member given twice being one member ([`last_given`]).
    others: Vec<Cow<'a, str>>,
    /// Whether it holds a `session` that is a string and stands once, which
    /// is what `record.rs` asks of one.
    session: bool,
}

impl<'a> Line<'a> {
    fn parse(line: &'a str) -> Option<Self> {
        let line: &RawValue = serde_json::from_str(line).ok()?;
        let (mut kind, mut payload, mut others) = (None, None, Vec::new());
        // The asked members seen, a bit each, and whether each so far is a
        // string and stands once.
        let (mut seen, mut once) = (0u8, true);
        // The `session` members seen, and whether the last is a string.
        let (mut sessions, mut named) = (0u8, false);
        let whole = members(line, |key, value| match key.as_ref() {
            asked @ ("kind" | "run" | "sequence") => {
                let bit = match asked {
                    "kind" => 1,
                    "run" => 2,
                    _ => 4,
                };
                once &= seen & bit == 0 && value.get().starts_with('"');
                seen |= bit;
                if bit == 1 {
                    kind = serde_json::from_str::<Text>(value.get()).ok();
                }
            }
            "payload" => payload = Some(value),
            "session" => {
                sessions = sessions.saturating_add(1);
                named = value.get().starts_with('"');
            }
            known if ENVELOPE.contains(&known) => {}
            _ => others.push((key, ())),
        });
        (whole && once && seen == 7).then_some(Line {
            kind: kind?.0,
            payload,
            others: last_given(others)
                .into_iter()
                .map(|(key, ())| key)
                .collect(),
            session: sessions == 1 && named,
        })
    }
}

/// A string borrowed where it holds no escape.
#[derive(Deserialize)]
struct Text<'a>(#[serde(borrow)] Cow<'a, str>);

/// Each member of an object as given, in order, its value raw, a key given
/// twice given twice: **no value is parsed**, so a number no f64 holds stops
/// nothing. False where the value is no object, or one whose keys do not
/// read.
fn members<'a>(object: &'a RawValue, each: impl FnMut(Cow<'a, str>, &'a RawValue)) -> bool {
    struct Members<F>(F);
    impl<'de, F: FnMut(Cow<'de, str>, &'de RawValue)> Visitor<'de> for Members<F> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object")
        }
        fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<(), A::Error> {
            while let Some((Text(key), value)) = map.next_entry()? {
                (self.0)(key, value);
            }
            Ok(())
        }
    }
    object.get().starts_with('{')
        && serde_json::Deserializer::from_str(object.get())
            .deserialize_map(Members(each))
            .is_ok()
}

/// **A key given twice in one object is one member, the last**, per
/// `weaver-analysis-Spec` section 2 as of 2026-12-24, which is what every
/// reading through a map keeps: a map read by `serde_json` holds the last
/// value given under a key, and `record::value_at` reads a path through such
/// a map, so of `{"novel":1,"novel":2}` the `2` is the member and the `1` is
/// none. A reading into a struct is no such reading: it refuses a member of
/// its own given twice. Until that date the walk counted each, `payload.novel` twice
/// on one line, and under a path a preload carried took both as crossed
/// where one did (this repository's issue #53).
///
/// **The member stands where its last value stands**, the earlier ones being
/// no members, so the order the names are first read in is the order of the
/// members that are read. What is held meanwhile is one object's keys, of a
/// line already held whole.
fn last_given<'a, T>(mut given: Vec<(Cow<'a, str>, T)>) -> Vec<(Cow<'a, str>, T)> {
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (at, (key, _)) in given.iter().enumerate() {
        last.insert(key, at);
    }
    if last.len() < given.len() {
        let mut kept = given
            .iter()
            .enumerate()
            .map(|(at, (key, _))| last[key.as_ref()] == at)
            .collect::<Vec<_>>()
            .into_iter();
        given.retain(|_| kept.next().is_some_and(|kept| kept));
    }
    given
}

/// Each member of an object, a key given twice once ([`last_given`]), in the
/// order the members stand. Nothing where the value is no object.
fn each_member<'a>(object: &'a RawValue, mut each: impl FnMut(Cow<'a, str>, &'a RawValue)) {
    let mut given = Vec::new();
    members(object, |key, value| given.push((key, value)));
    for (key, value) in last_given(given) {
        each(key, value);
    }
}

/// Each element of an array, raw. Nothing where the value is no array.
fn elements<'a>(array: &'a RawValue, each: impl FnMut(&'a RawValue)) {
    struct Elements<F>(F);
    impl<'de, F: FnMut(&'de RawValue)> Visitor<'de> for Elements<F> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an array")
        }
        fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<(), A::Error> {
            while let Some(value) = seq.next_element()? {
                (self.0)(value);
            }
            Ok(())
        }
    }
    if array.get().starts_with('[') {
        // A raw value is whole JSON, so its elements read.
        let _ = serde_json::Deserializer::from_str(array.get()).deserialize_seq(Elements(each));
    }
}

/// The node beneath `payload` at a path that holds members known and not.
///
/// Every step is a member the crate knows ([`Node::known`]): the walk comes
/// here only by a path `place` answered `Within` for.
fn at<'t>(root: &'t mut Node, path: &str) -> &'t mut Node {
    path.split('.')
        .filter(|step| !step.is_empty())
        .fold(root.known("payload"), |node, step| {
            match step.strip_suffix("[]") {
                Some(list) => node.known(list).known("[]"),
                None => node.known(step),
            }
        })
}

/// The key paths that can still name a member at or beneath `key`: none
/// where the key holds a `.`, since a path steps by `.` from one object's
/// key to the next (`record::value_at`), so no path names such a key or
/// anything under it.
fn beneath<'c>(carried: &'c [String], key: &str) -> &'c [String] {
    if key.contains('.') { &[] } else { carried }
}

/// What a value is, for a walk that reads an object's members.
enum Shape {
    Object,
    /// Nothing: it reads as the member absent.
    Null,
    /// A number, a string, a boolean or a list.
    Other,
}

impl Shape {
    fn of(value: &RawValue) -> Self {
        match value.get() {
            "null" => Self::Null,
            text if text.starts_with('{') => Self::Object,
            _ => Self::Other,
        }
    }
}

/// The walk of a payload against the members known of its kind, `*` the
/// whole of it. **Every kind's payload is known as an object**, a kind known
/// whole among them: `*` knows every member, and a payload that is no object
/// holds none, so it is named [`SHAPE`] and not walked. The projection reads
/// a payload by its members too, so such a payload never crossed.
fn payload_walk(
    known: &[&str],
    payload: &RawValue,
    root: &mut Node,
    names: &mut usize,
    carried: &[String],
) {
    match Shape::of(payload) {
        Shape::Object if known.contains(&"*") => {}
        Shape::Object => known_walk(known, payload, &mut String::new(), root, names, carried),
        Shape::Null => {}
        Shape::Other => at(root, "").child(SHAPE, names).count += 1,
    }
}

/// The walk of an object at `path` some of whose members are known. What is
/// known is passed over, and nothing of it is held. So is what stands at one
/// of `carried`, the key paths a preload's distillate took from this payload:
/// it crossed with all beneath it, known or not.
fn known_walk(
    known: &[&str],
    object: &RawValue,
    path: &mut String,
    root: &mut Node,
    names: &mut usize,
    carried: &[String],
) {
    each_member(object, |key, value| {
        let held = path.len();
        if held > 0 {
            path.push('.');
        }
        path.push_str(&key);
        let carried = beneath(carried, &key);
        // **A key that holds a `.` is not known**, and `KNOWN` is not asked
        // of it, as of 2026-12-24: a known path steps by `.` from one
        // object's key to the next, as a carried one does ([`beneath`]), so
        // `stop.max_tokens` knows the `max_tokens` of `stop` and never a
        // member spelled `stop.max_tokens`, which no reader reads. **Nor is
        // it asked of any other key the path escapes** ([`spelled`]), as of
        // 2026-12-26: `KNOWN` spells the step to a list's elements `[]`, so
        // a key a record spells `loops[]` would read as that step.
        let placed = if matches!(spelled(&key), Cow::Owned(_)) {
            Place::Unknown
        } else {
            place(known, path)
        };
        match placed {
            Place::Known => {}
            _ if carried.iter().any(|crossed| crossed == path) => {}
            // **A member known only beneath it is known as an object**: of
            // another shape it holds none of the paths known, so the value
            // was passed over whole and is named [`SHAPE`].
            Place::Within => match Shape::of(value) {
                Shape::Object => known_walk(known, value, path, root, names, carried),
                Shape::Null => {}
                Shape::Other => at(root, path).child(SHAPE, names).count += 1,
            },
            // **A list known by its elements' members is walked entry by
            // entry**, as of 2026-12-26, so a member the agent adds to one is
            // named. A value that is no list, and an element that is no
            // object, are each named [`SHAPE`] at their own path.
            Place::Elements => {
                if value.get().starts_with('[') {
                    path.push_str("[]");
                    elements(value, |entry| match Shape::of(entry) {
                        Shape::Object => known_walk(known, entry, path, root, names, &[]),
                        Shape::Null => {}
                        Shape::Other => at(root, path).child(SHAPE, names).count += 1,
                    });
                } else if value.get() != "null" {
                    at(root, path).child(SHAPE, names).count += 1;
                }
            }
            Place::Unknown => {
                let node = at(root, &path[..held]).child(&spelled(&key), names);
                unknown_walk(value, node, names, 1, path, carried);
            }
        }
        path.truncate(held);
    });
}

/// A member that is not known counted, and what is beneath it named too, to
/// [`DEPTH`] levels. An element is named `[]` where it is an object or an
/// array, since a list of numbers holds no member. `path` is the member's
/// own, and is walked on only where `carried` holds a path, so the walk of
/// every verb but `preload` is as it was.
fn unknown_walk(
    value: &RawValue,
    node: &mut Node,
    names: &mut usize,
    depth: usize,
    path: &mut String,
    carried: &[String],
) {
    node.count += 1;
    if depth == DEPTH {
        return;
    }
    each_member(value, |key, value| {
        if carried.is_empty() {
            unknown_walk(
                value,
                node.child(&spelled(&key), names),
                names,
                depth + 1,
                path,
                carried,
            );
            return;
        }
        let held = path.len();
        path.push('.');
        path.push_str(&key);
        let carried = beneath(carried, &key);
        if !carried.iter().any(|crossed| crossed == path) {
            unknown_walk(
                value,
                node.child(&spelled(&key), names),
                names,
                depth + 1,
                path,
                carried,
            );
        }
        path.truncate(held);
    });
    elements(value, |value| {
        if value.get().starts_with(['{', '[']) {
            // A key path steps through objects alone, so nothing beneath an
            // element crossed by one.
            let element = node.child(ELEMENT, names);
            unknown_walk(value, element, names, depth + 1, path, &[]);
        }
    });
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::{Dropped, KNOWN, Place, place, spelled, spelled_kind};
    use crate::project::Carried;

    /// Each name of a count, `kind path count`.
    fn rows(dropped: &Dropped) -> Vec<String> {
        let names = dropped.names().into_iter();
        names
            .map(|n| format!("{} {} {}", n.kind, n.path, n.count))
            .collect()
    }

    /// The rows of one `flush` whose envelope holds `more` and whose payload
    /// is `payload`, with the two members the crate knows of it.
    fn flushed(more: &str, payload: &str) -> Vec<String> {
        let mut dropped = Dropped::default();
        dropped.line(&format!(
            r#"{{"run":"r","sequence":"1","kind":"flush"{more},"payload":{{{payload}"resident_before":1,"resident_after":0}}}}"#
        ));
        rows(&dropped)
    }

    /// A path read back to its steps, as `spelled` says a reader reads one:
    /// a `\` gives the character after it as the key's own, and any other
    /// `.` is a step.
    fn steps(path: &str) -> Vec<String> {
        let (mut steps, mut key, mut given) = (Vec::new(), String::new(), path.chars());
        while let Some(c) = given.next() {
            match c {
                '\\' => key.extend(given.next()),
                '.' => steps.push(std::mem::take(&mut key)),
                c => key.push(c),
            }
        }
        steps.push(key);
        steps
    }

    /// **A key is never read as the path's own marks or as a step**: keys
    /// spelled as the five marks, keys that end as two of them, and keys that
    /// hold a `.` or a `\`, in the envelope and in a payload, each stand
    /// under a path of their own, which reads back to the key. **An ordinary
    /// key is spelled byte for byte as the record spelled it**, one that
    /// holds a `]`, a `)` or a space among them.
    ///
    /// Perturbations: spell a key as the record does and the envelope's `*`
    /// and `(line)` and the payload's `[]` and `(shape)` read as the marks;
    /// leave any one of the five characters out of the escape and its key
    /// here reads as a mark or as a step; bound a name by its bytes as
    /// written and the key of 64 `.` counts under `*`. Each watched.
    #[test]
    fn a_key_is_spelled_apart_from_a_mark_and_a_step() {
        let keys = [
            "*",
            "[]",
            "(shape)",
            "(line)",
            "(no session)",
            "q[]",
            "r(shape)",
            "a.b",
            r"back\slash",
            r"\.",
            ".",
            "..",
        ];
        let members: String = keys
            .iter()
            .map(|key| format!("{}:1,", serde_json::json!(key)))
            .collect();
        let envelope = format!(",{}", members.trim_end_matches(','));
        let mut expected = vec![
            r"flush \(line) 1",
            r"flush \(no session) 1",
            r"flush \(shape) 1",
            r"flush \* 1",
            r"flush \. 1",
            r"flush \.\. 1",
            r"flush \[] 1",
            r"flush \\\. 1",
            r"flush a\.b 1",
            r"flush back\\slash 1",
            r"flush payload.\(line) 1",
            r"flush payload.\(no session) 1",
            r"flush payload.\(shape) 1",
            r"flush payload.\* 1",
            r"flush payload.\. 1",
            r"flush payload.\.\. 1",
            r"flush payload.\[] 1",
            r"flush payload.\\\. 1",
            r"flush payload.a\.b 1",
            r"flush payload.back\\slash 1",
            r"flush payload.q\[] 1",
            r"flush payload.r\(shape) 1",
            r"flush q\[] 1",
            r"flush r\(shape) 1",
        ];
        expected.sort_unstable();
        let named = flushed(&envelope, &members);
        assert_eq!(named, expected);
        // Each path reads back to the key, under `payload` or alone.
        let mut read: Vec<Vec<String>> = named
            .iter()
            .map(|row| steps(&row["flush ".len()..row.len() - " 1".len()]))
            .collect();
        read.sort();
        let mut asked: Vec<Vec<String>> = keys
            .iter()
            .flat_map(|key| {
                [
                    vec![(*key).to_owned()],
                    vec!["payload".to_owned(), (*key).to_owned()],
                ]
            })
            .collect();
        asked.sort();
        assert_eq!(read, asked);

        // A member beneath one, and an element's: each step is its own key.
        assert_eq!(
            flushed("", r#""a.b":{"c.d":[{"*":1}]},"a":{"b":2},"#),
            [
                "flush payload.a 1",
                "flush payload.a.b 1",
                r"flush payload.a\.b 1",
                r"flush payload.a\.b.c\.d 1",
                r"flush payload.a\.b.c\.d[] 1",
                r"flush payload.a\.b.c\.d[].\* 1",
            ]
        );

        // The longest key that is a name is 64 bytes as the record spells it,
        // whatever its escapes, counted alone and joined alike.
        let (longest, longer) = (".".repeat(64), ".".repeat(65));
        let mut dropped = Dropped::default();
        for key in [&longest, &longer] {
            dropped.line(&format!(
                r#"{{"run":"r","sequence":"1","kind":"flush","payload":{{"{key}":1}}}}"#
            ));
        }
        let expected = [
            "flush payload.* 1".to_owned(),
            format!("flush payload.{} 1", r"\.".repeat(64)),
        ];
        assert_eq!(rows(&dropped), expected);
        let mut joined = Dropped::default();
        joined.take(dropped);
        assert_eq!(rows(&joined), expected);

        for ordinary in [
            "resident_before",
            "kebab-case",
            "with space",
            "closes])",
            "a/b:c",
            "",
        ] {
            assert!(
                matches!(spelled(ordinary), Cow::Borrowed(_)),
                "{ordinary:?} is spelled as it stands"
            );
        }
    }

    /// **A key spelled `*` is a name, and the names past a bound still count
    /// under `*` beside it**: of 34 keys under one member the first 32 read
    /// are named, the key spelled `*` among them, and the last two count
    /// under the mark. **A kind spelled `*` is a kind**, written `\*`, and is
    /// not the kinds past a bound; a kind keeps its `.`.
    ///
    /// Perturbations: spell a key as the record does and the key spelled `*`
    /// counts under the mark, three there and no name for it; spell a kind
    /// so and the kind is `*`. Each watched.
    #[test]
    fn a_key_spelled_as_the_rest_mark_is_a_name_under_the_bound() {
        let keys: String = (0..33).map(|at| format!(r#","k{at:02}":1"#)).collect();
        let named = flushed("", &format!(r#""m":{{"*":1{keys}}},"#));
        assert_eq!(named.len(), 34, "the member, its 32 names and the mark");
        assert!(named.contains(&r"flush payload.m.\* 1".to_owned()));
        assert!(named.contains(&"flush payload.m.k30 1".to_owned()));
        assert!(
            named.contains(&"flush payload.m.* 2".to_owned()),
            "k31 and k32"
        );

        let mut dropped = Dropped::default();
        for kind in ["*", "kind.of_tomorrow", "(shape)"] {
            dropped.line(&format!(
                r#"{{"run":"r","sequence":"1","kind":"{kind}","payload":{{}}}}"#
            ));
        }
        assert_eq!(
            rows(&dropped),
            [
                r"\(shape) (line) 1",
                r"\* (line) 1",
                "kind.of_tomorrow (line) 1"
            ]
        );
        assert!(matches!(spelled_kind("model.request"), Cow::Borrowed(_)));
    }

    /// **No member the crate knows needs the escape**: `KNOWN` names a member
    /// by its keys joined with `.`, with `[]` after a key whose list it steps
    /// into, and no key holds one of the five characters. So the walk asks
    /// the list of no key that is escaped and passes over no member the
    /// crate knows, and no known member's spelling moved with the escape.
    /// Nor did a known kind's.
    ///
    /// Perturbation: add a member spelled `a(b)` or `a*` to a kind and this
    /// fails. Watched.
    #[test]
    fn no_known_member_needs_the_escape() {
        for (kind, members) in KNOWN {
            assert!(matches!(spelled_kind(kind), Cow::Borrowed(_)), "{kind}");
            for member in members.iter().filter(|member| **member != "*") {
                for step in member.split('.') {
                    let step = step.strip_suffix("[]").unwrap_or(step);
                    assert!(matches!(spelled(step), Cow::Borrowed(_)), "{kind} {member}");
                }
            }
        }
    }

    /// **A key given twice in one object is one member, the last**: it is
    /// counted once, what is beneath it is the last value's, and a member
    /// known beneath it is of the shape the last value has. An envelope's
    /// member not known that is given twice is one too. **Under a path a
    /// preload carried, what crossed is the last**, as `record::value_at`
    /// reads it: where the last holds the path's member nothing is named,
    /// and where only an earlier one did, the last is named with what it
    /// holds. **The member stands where its last value stands**, so of 33
    /// keys the one given first and again last is the 33rd read.
    ///
    /// Perturbations: walk every member as given and `payload.novel` counts
    /// 2; keep the first of two and the names beneath are the first's; keep
    /// the member at its first place and `dup` is named where `k31` is not.
    /// Each watched.
    #[test]
    fn a_key_given_twice_is_one_member_the_last() {
        assert_eq!(
            flushed("", r#""novel":1,"novel":2,"#),
            ["flush payload.novel 1"]
        );
        assert_eq!(
            flushed("", r#""novel":{"a":1},"other":1,"novel":{"b":2},"#),
            [
                "flush payload.novel 1",
                "flush payload.novel.b 1",
                "flush payload.other 1"
            ]
        );
        assert_eq!(
            flushed(r#","added":1,"added":{"x":2}"#, ""),
            ["flush added 1"]
        );
        let request = |payload: &str| {
            let mut dropped = Dropped::default();
            dropped.line(&format!(
                r#"{{"run":"r","sequence":"1","kind":"model.request","payload":{payload}}}"#
            ));
            rows(&dropped)
        };
        assert!(request(r#"{"stop":5,"stop":{"max_tokens":8}}"#).is_empty());
        assert_eq!(
            request(r#"{"stop":{"max_tokens":8},"stop":5}"#),
            ["model.request payload.stop(shape) 1"]
        );

        let past = |payload: &str, carried: &[&str]| {
            let line = format!(
                r#"{{"run":"r","sequence":"1","kind":"flush","payload":{{{payload},"resident_before":1,"resident_after":0}}}}"#
            );
            let carried = Carried::Paths(carried.iter().map(|path| (*path).to_owned()).collect());
            let mut dropped = Dropped::default();
            dropped.line_past(&line, Some(&carried));
            rows(&dropped)
        };
        assert!(past(r#""novel":1,"novel":2"#, &["novel"]).is_empty());
        // What `value_at` reads at `a.b` here is nothing: the last `a` holds
        // no `b`.
        let twice = r#"{"a":{"b":1},"a":{"c":2}}"#;
        let payload: &serde_json::value::RawValue = serde_json::from_str(twice).unwrap();
        assert!(crate::record::value_at(payload, "a.b").is_none());
        assert_eq!(
            past(r#""a":{"b":1},"a":{"c":2}"#, &["a.b"]),
            ["flush payload.a 1", "flush payload.a.c 1"]
        );

        let keys: String = (0..32).map(|at| format!(r#""k{at:02}":1,"#)).collect();
        let named = flushed("", &format!(r#""m":{{"dup":1,{keys}"dup":2}},"#));
        assert!(named.contains(&"flush payload.m.k31 1".to_owned()));
        assert!(named.contains(&"flush payload.m.* 1".to_owned()));
        assert!(!named.iter().any(|row| row.contains("dup")), "{named:?}");
    }

    /// **An event passed over for want of a `session` is said where the
    /// reader asks one, and only there**: an event of a kind the crate knows
    /// that holds no `session`, one that is no string, a `null`, or two, is
    /// counted under `(no session)`. That is the one fault of an envelope
    /// said here: an event `record.rs` does not read for another, a `turn`
    /// that is a number or a `payload` given twice, is passed over and not
    /// said. The members of the event are named beside the mark as before. An
    /// event of a kind not known is `(line)` with a `session` or without. A
    /// key spelled as the mark stands apart from it. **A reader that asks no
    /// `session` says none**, the other rows being the same. **The mark is no
    /// name**, so it takes no key's place under a bound. **The count joins as
    /// the rows do**, and the refusal of a verb that read nothing names it.
    ///
    /// Perturbations: count it whatever the reader asks and the second half
    /// fails; take a `session` that is no string, or one of two, for one and
    /// the count is short; count the mark after the walk and the event that
    /// holds nothing else is not said; take the mark for a name and the 32nd
    /// key beside it counts under `*`; leave the count out of the join and
    /// no refusal is made. Each watched.
    #[test]
    fn an_event_with_no_session_is_said_where_one_is_asked() {
        let line = |session: &str, kind: &str, payload: &str| {
            format!(r#"{{{session}"run":"r","sequence":"1","kind":"{kind}","payload":{payload}}}"#)
        };
        let lines = [
            line("", "flush", r#"{"extra":1}"#),
            line(r#""session":5,"#, "flush", "{}"),
            line(r#""session":null,"#, "unload", "{}"),
            line(r#""session":"s","session":"s","#, "flush", "{}"),
            line("", "kind.of_tomorrow", "{}"),
            line(r#""session":"s","#, "flush", r#"{"extra":1}"#),
            line(r#""session":"s","#, "kind.of_tomorrow", "{}"),
            line(r#""session":"s","(no session)":1,"#, "unload", "{}"),
            // An event that holds its envelope and nothing else.
            r#"{"run":"r","sequence":"1","kind":"fault"}"#.to_owned(),
        ];
        // The mark says what `record.rs` does: of these it reads three.
        let read: Vec<bool> = lines
            .iter()
            .map(|line| crate::record::Event::parse(line).is_some())
            .collect();
        assert_eq!(
            read,
            [false, false, false, false, false, true, true, true, false]
        );

        let counted = |mut dropped: Dropped| {
            lines.iter().for_each(|line| dropped.line(line));
            dropped
        };
        let asked = counted(Dropped::asking_session());
        assert_eq!(
            rows(&asked),
            [
                "fault (no session) 1",
                "flush (no session) 3",
                "flush payload.extra 2",
                "kind.of_tomorrow (line) 2",
                "unload (no session) 1",
                r"unload \(no session) 1",
            ]
        );
        assert_eq!(asked.no_session(), 6, "the event of a kind not known too");
        let unasked = counted(Dropped::default());
        assert_eq!(
            rows(&unasked),
            [
                "flush payload.extra 2",
                "kind.of_tomorrow (line) 2",
                r"unload \(no session) 1",
            ]
        );
        assert_eq!(unasked.no_session(), 0);
        assert_eq!(unasked.none_read("acts"), None);

        let mut joined = Dropped::default();
        joined.take(asked.clone());
        joined.take(asked);
        assert!(rows(&joined).contains(&"flush (no session) 6".to_owned()));
        assert_eq!(
            joined.none_read("acts").as_deref(),
            Some(
                "the record holds 12 events with no `session`, and acts reads no event \
                 without one: it read none"
            )
        );
        // The mark is no name: 32 keys beside it are all named, counted alone
        // and joined alike.
        let keys: String = (0..32).map(|at| format!(r#""k{at:02}":1,"#)).collect();
        let mut beside = Dropped::asking_session();
        beside.line(&format!(
            r#"{{{keys}"run":"r","sequence":"1","kind":"fault"}}"#
        ));
        let mut joined = Dropped::default();
        joined.take(beside.clone());
        for count in [beside, joined] {
            let named = rows(&count);
            assert_eq!(named.len(), 33, "{named:?}");
            assert_eq!(named[0], "fault (no session) 1");
            assert_eq!(named[32], "fault k31 1");
        }

        let mut one = Dropped::asking_session();
        one.line(&lines[0]);
        assert_eq!(
            one.none_read("preload").as_deref(),
            Some(
                "the record holds 1 event with no `session`, and preload reads no event \
                 without one: it read none"
            )
        );
    }

    /// **A key that holds a `.` stands on no carried path**: a path steps
    /// from key to key by `.`, so `a.b` carried is the `b` of `a` and never a
    /// member spelled `a.b`, which did not cross and is named. **The two are
    /// told apart in the line**: the nested one is `payload.a.b` and the one
    /// key is `payload.a\.b`.
    ///
    /// Perturbations: match a carried path against a key of any spelling and
    /// the member spelled `a.b` is not named; spell a key as the record does
    /// and the two are one path again. Each watched.
    #[test]
    fn a_key_holding_a_dot_stands_on_no_carried_path() {
        let line = concat!(
            r#"{"run":"r","sequence":"1","kind":"flush","payload":"#,
            r#"{"a.b":1,"a":{"b":{"c":2},"d":3},"resident_before":1,"resident_after":0}}"#,
        );
        let named = |carried: Option<&Carried>| -> Vec<String> {
            let mut dropped = Dropped::default();
            dropped.line_past(line, carried);
            let names = dropped.names().into_iter();
            names.map(|n| format!("{} {}", n.path, n.count)).collect()
        };
        assert_eq!(
            named(Some(&Carried::Paths(vec!["a.b".into()]))),
            ["payload.a 1", "payload.a.d 1", r"payload.a\.b 1"],
            "the member spelled `a.b`, and not the `b` of `a`"
        );
        assert_eq!(
            named(None),
            [
                "payload.a 1",
                "payload.a.b 1",
                "payload.a.b.c 1",
                "payload.a.d 1",
                r"payload.a\.b 1"
            ],
            "where nothing crossed, both, each by its own path"
        );
        assert!(named(Some(&Carried::Whole)).is_empty());
    }

    /// **A key that holds a `.` is not known, whatever it spells**: the
    /// crate reads `stop.max_tokens` as the `max_tokens` of `stop`
    /// (`record::value_at`), so a member spelled `stop.max_tokens` is read
    /// by nothing and is named, with what is beneath it, and so are members
    /// spelled `adapter.scale` and as the two `timings`. The nested members
    /// are known as before and name nothing. A key that holds a `.` beside a
    /// member known in part, `stop.x`, was named before and still is.
    ///
    /// Perturbation: ask the known paths of a key of any spelling, as the
    /// walk did until 2026-12-24, and this fails, nothing named of the
    /// member spelled `stop.max_tokens`. Watched.
    #[test]
    fn a_key_holding_a_dot_is_not_known() {
        let named = |kind: &str, payload: &str| -> Vec<String> {
            let mut dropped = Dropped::default();
            dropped.line(&format!(
                r#"{{"run":"r","sequence":"1","kind":"{kind}","payload":{payload}}}"#
            ));
            let names = dropped.names().into_iter();
            names.map(|n| format!("{} {}", n.path, n.count)).collect()
        };
        assert_eq!(
            named("model.request", r#"{"stop.max_tokens":8}"#),
            [r"payload.stop\.max_tokens 1"]
        );
        assert_eq!(
            named(
                "model.measurement",
                r#"{"adapter.scale":1,"timings.decode_ns":2,"timings.prefill_ns":3}"#
            ),
            [
                r"payload.adapter\.scale 1",
                r"payload.timings\.decode_ns 1",
                r"payload.timings\.prefill_ns 1"
            ]
        );
        assert_eq!(
            named("model.request", r#"{"stop.max_tokens":{"a":{"b":1}}}"#),
            [
                r"payload.stop\.max_tokens 1",
                r"payload.stop\.max_tokens.a 1",
                r"payload.stop\.max_tokens.a.b 1"
            ]
        );
        assert_eq!(
            named("model.request", r#"{"stop.x":1,"stop":{"max.tokens":2}}"#),
            [r"payload.stop.max\.tokens 1", r"payload.stop\.x 1"]
        );
        let nested = r#"{"stop":{"max_tokens":8},"rendered":"p"}"#;
        assert!(named("model.request", nested).is_empty());
        let nested = r#"{"adapter":{"scale":1},"timings":{"decode_ns":2,"prefill_ns":3}}"#;
        assert!(named("model.measurement", nested).is_empty());
    }

    /// **A value in a shape not known is named once, by its own path, and
    /// nothing beneath it**: a number, a string, a boolean and a list, as a
    /// payload and as a member known only by a path beneath it. A list's
    /// elements are data and are not walked, though one is an object. **A
    /// `null` and an empty object name nothing**: neither holds anything
    /// that was passed over. A member of the shape known still names the
    /// members beneath it that are not known, beside the mark.
    ///
    /// Perturbations: walk a value of another shape as a member not known
    /// and the list names its element; mark a `null` and the first of the
    /// two that name nothing fails. Each watched.
    #[test]
    fn a_shape_not_known_is_named_and_nothing_beneath_it() {
        let named = |payloads: &[&str]| -> Vec<String> {
            let mut dropped = Dropped::default();
            for payload in payloads {
                dropped.line(&format!(
                    r#"{{"run":"r","sequence":"1","kind":"model.request","payload":{payload}}}"#
                ));
            }
            let names = dropped.names().into_iter();
            names.map(|n| format!("{} {}", n.path, n.count)).collect()
        };
        for shape in ["5", r#""x""#, "true", r#"[{"max_tokens":8},[1]]"#] {
            assert_eq!(named(&[shape]), ["payload(shape) 1"], "{shape}");
            assert_eq!(
                named(&[&format!(r#"{{"stop":{shape}}}"#)]),
                ["payload.stop(shape) 1"],
                "{shape}"
            );
        }
        for nothing in ["null", "{}", " null ", " { } "] {
            assert!(named(&[nothing]).is_empty(), "{nothing}");
            let stop = format!(r#"{{"stop":{nothing}}}"#);
            assert!(named(&[&stop]).is_empty(), "{stop}");
        }
        assert_eq!(
            named(&[r#" { "stop" : [ 1 ] } "#]),
            ["payload.stop(shape) 1"]
        );
        assert_eq!(
            named(&[
                r#"{"stop":5}"#,
                r#"{"stop":{"max_tokens":8,"other":1}}"#,
                r#"{"stop":"x"}"#
            ]),
            ["payload.stop(shape) 2", "payload.stop.other 1"]
        );
    }

    /// **What this crate elects or shows, it knows**: every path of the
    /// diagnostic election and every member the transcript writes from a
    /// table stands in [`KNOWN`], so neither is ever said to be dropped.
    ///
    /// Perturbation: take `content` from a message kind, or `bound` from
    /// `match`, and this fails. Each watched.
    #[test]
    fn every_elected_path_and_shown_member_is_known() {
        let known = |kind: &str, path: &str| {
            KNOWN
                .iter()
                .find(|(known, _)| *known == kind)
                .is_some_and(|(_, members)| matches!(place(members, path), Place::Known))
        };
        // One known whole is known in each of its members, which are not
        // walked: `engine` holds `engine.backend`.
        let known = |kind: &str, path: &str| {
            let above = path.match_indices('.').map(|(at, _)| &path[..at]);
            above.chain([path]).any(|path| known(kind, path))
        };
        for elected in crate::project::ELECTION {
            for path in elected.paths {
                assert!(known(elected.kind, path), "{} {path}", elected.kind);
            }
        }
        for (kind, _) in KNOWN {
            for member in crate::transcript::members(kind) {
                assert!(known(kind, member), "{kind} {member}");
            }
        }
    }
}
