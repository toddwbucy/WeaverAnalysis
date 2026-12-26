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
            "stack",
            "state_member",
            "tee",
            "turn_context",
        ],
    ),
    ("unload", &[]),
    // `request` is unread.
    (
        "turn.started",
        &["request", "source", "loop", "conversation"],
    ),
    ("turn.closed", &["close", "reply", "reason"]),
    ("message.system", &["role", "content"]),
    ("message.user", &["role", "content"]),
    ("message.assistant", &["role", "content"]),
    ("message.tool_result", &["role", "content"]),
    ("message.restored", &["*"]),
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
    ("recall", &["ask", "returned", "count"]),
    ("fault", &["case"]),
    ("score", &["*"]),
    // A rebuild carries these whole (section 4).
    ("state.write", &["*"]),
    ("state.append", &["*"]),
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
    ("replay.closed", &["outcome"]),
    ("residual.column", &["position", "values"]),
    // Unread, the whole payload of each.
    ("loop.ask", &["*"]),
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
    /// and only the keys past them count under `*`. The two marks, `*` and
    /// [`SHAPE`], are no key's name and stand under no bound: a member holds
    /// at most one of each.
    fn child(&mut self, key: &str, names: &mut usize) -> &mut Node {
        if key != REST && key != SHAPE && !self.beneath.contains_key(key) {
            let named = self
                .beneath
                .iter()
                .filter(|(held, node)| *held != REST && *held != SHAPE && !node.known)
                .count();
            if named >= CHILDREN || key.len() > KEY || *names >= NAMES {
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
                (path, "[]") => format!("{path}[]"),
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
    pub kind: String,
    /// The key path from the event's own members, `[]` an element that is an
    /// object or an array, `*` the names past a bound, [`SHAPE`] closing the
    /// path of a member that is not of the shape known, and [`LINE`] the
    /// whole event, of a kind that is not known.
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
}

impl Dropped {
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
        let Some((kind, known)) = KNOWN.iter().find(|(kind, _)| *kind == event.kind) else {
            if crossed.is_none() {
                self.kinds.child(&event.kind, &mut self.names).count += 1;
                return;
            }
            // Gathered apart, so a line that names nothing takes no name.
            let (mut root, mut names) = (Node::default(), 0);
            for key in &event.others {
                root.child(key, &mut names).count += 1;
            }
            if let Some(payload) = payload {
                payload_walk(&[], payload, &mut root, &mut names, carried);
            }
            if !root.beneath.is_empty() {
                let held = self.kinds.child(&event.kind, &mut self.names);
                held.take(&root, &mut self.names);
            }
            return;
        };
        if event.others.is_empty() && payload.is_none() {
            return;
        }
        let root = self.kinds.known(kind);
        for key in &event.others {
            root.child(key, &mut self.names).count += 1;
        }
        if let Some(payload) = payload {
            payload_walk(known, payload, root, &mut self.names, carried);
        }
    }

    /// Another input's counts added, its names in the order it first read
    /// them ([`Node::take`]).
    pub fn take(&mut self, other: Dropped) {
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
/// one, and a line a reading reads is a line that is counted.
struct Line<'a> {
    kind: Cow<'a, str>,
    payload: Option<&'a RawValue>,
    others: Vec<Cow<'a, str>>,
}

impl<'a> Line<'a> {
    fn parse(line: &'a str) -> Option<Self> {
        let line: &RawValue = serde_json::from_str(line).ok()?;
        let (mut kind, mut payload, mut others) = (None, None, Vec::new());
        // The asked members seen, a bit each, and whether each so far is a
        // string and stands once.
        let (mut seen, mut once) = (0u8, true);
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
            known if ENVELOPE.contains(&known) => {}
            _ => others.push(key),
        });
        (whole && once && seen == 7).then_some(Line {
            kind: kind?.0,
            payload,
            others,
        })
    }
}

/// A string borrowed where it holds no escape.
#[derive(Deserialize)]
struct Text<'a>(#[serde(borrow)] Cow<'a, str>);

/// Each member of an object, in order, its value raw: **no value is parsed**,
/// so a number no f64 holds stops nothing. False where the value is no
/// object, or one whose keys do not read.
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
    members(object, |key, value| {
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
        // member spelled `stop.max_tokens`, which no reader reads. Nor is it
        // asked of a key that ends as an element's step does, `loops[]`.
        let placed = if key.contains('.') || key.ends_with("[]") {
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
                let node = at(root, &path[..held]).child(&key, names);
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
    members(value, |key, value| {
        if carried.is_empty() {
            unknown_walk(
                value,
                node.child(&key, names),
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
                node.child(&key, names),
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
            unknown_walk(value, node.child("[]", names), names, depth + 1, path, &[]);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{Dropped, KNOWN, Place, place};
    use crate::project::Carried;

    /// **A key that holds a `.` stands on no carried path**: a path steps
    /// from key to key by `.`, so `a.b` carried is the `b` of `a` and never a
    /// member spelled `a.b`, which did not cross and is named. Both are
    /// written `payload.a.b`, a name being its keys joined.
    ///
    /// Perturbation: match a carried path against a key of any spelling and
    /// the member spelled `a.b` is not named. Watched.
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
            ["payload.a 1", "payload.a.b 1", "payload.a.d 1"],
            "the member spelled `a.b`, and not the `b` of `a`"
        );
        assert_eq!(
            named(None),
            [
                "payload.a 1",
                "payload.a.b 1",
                "payload.a.b 1",
                "payload.a.b.c 1",
                "payload.a.d 1"
            ],
            "where nothing crossed, the two members of one spelling"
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
            ["payload.stop.max_tokens 1"]
        );
        assert_eq!(
            named(
                "model.measurement",
                r#"{"adapter.scale":1,"timings.decode_ns":2,"timings.prefill_ns":3}"#
            ),
            [
                "payload.adapter.scale 1",
                "payload.timings.decode_ns 1",
                "payload.timings.prefill_ns 1"
            ]
        );
        assert_eq!(
            named("model.request", r#"{"stop.max_tokens":{"a":{"b":1}}}"#),
            [
                "payload.stop.max_tokens 1",
                "payload.stop.max_tokens.a 1",
                "payload.stop.max_tokens.a.b 1"
            ]
        );
        assert_eq!(
            named("model.request", r#"{"stop.x":1,"stop":{"max.tokens":2}}"#),
            ["payload.stop.max.tokens 1", "payload.stop.x 1"]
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
