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
//! **What it holds is bounded and does not grow with the record**: a count
//! per name, at most [`CHILDREN`] names under one member and [`NAMES`] in
//! all, a name of at most [`KEY`] bytes, and [`DEPTH`] levels under a member
//! that is not known. A member whose own keys are data, as a map from a
//! digest is, passes the first of these and is counted under `*`.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::de::{Deserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::selection::Election;

/// The names one member's children take before all of them count as `*`.
const CHILDREN: usize = 32;
/// The names one reading takes in all before a new one counts as `*`.
const NAMES: usize = 256;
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
/// `*` is the whole payload.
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
    // `schema` is unread.
    (
        "load",
        &[
            "composer",
            "declaration",
            "field",
            "lineage",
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
    /// Some of what is beneath it is known.
    Within,
    Unknown,
}

fn place(known: &[&str], path: &str) -> Place {
    let mut within = false;
    for member in known {
        if *member == "*" || *member == path {
            return Place::Known;
        }
        within |= member
            .strip_prefix(path)
            .is_some_and(|rest| rest.starts_with('.'));
    }
    if within {
        Place::Within
    } else {
        Place::Unknown
    }
}

/// One member's count, and what was named beneath it.
#[derive(Debug, Clone, Default)]
struct Node {
    count: u64,
    beneath: BTreeMap<String, Node>,
    /// Its children passed [`CHILDREN`], and each is counted under `*`.
    folded: bool,
}

impl Node {
    /// The child of this name, where the bounds allow one more, else `*`.
    fn child(&mut self, key: &str, names: &mut usize) -> &mut Node {
        if !self.folded && !self.beneath.contains_key(key) {
            if self.beneath.len() >= CHILDREN {
                self.fold(names);
            } else if key.len() > KEY || *names >= NAMES {
                return self.beneath.entry("*".into()).or_default();
            } else {
                *names += 1;
            }
        }
        let key = if self.folded { "*" } else { key };
        self.beneath.entry(key.to_owned()).or_default()
    }

    /// Every child from here on is one, `*`, and those named so far go to it.
    fn fold(&mut self, names: &mut usize) {
        self.folded = true;
        let named = std::mem::take(&mut self.beneath);
        *names -= named.values().map(Node::held).sum::<usize>().min(*names);
        let mut all = Node::default();
        for child in named.into_values() {
            all.take(child, names);
        }
        self.beneath.insert("*".into(), all);
    }

    /// The names held here and beneath.
    fn held(&self) -> usize {
        1 + self.beneath.values().map(Node::held).sum::<usize>()
    }

    /// Another's counts added to this one's, within the same bounds.
    fn take(&mut self, other: Node, names: &mut usize) {
        self.count += other.count;
        if other.folded && !self.folded {
            self.fold(names);
        }
        for (key, child) in other.beneath {
            self.child(&key, names).take(child, names);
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
                (path, key) => format!("{path}.{key}"),
            };
            child.list(kind, &path, names);
        }
    }
}

/// One member not known, as the line on standard error names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Name {
    pub kind: String,
    /// The key path from the event's own members, `[]` an element that is an
    /// object or an array, `*` the names past a bound, and [`LINE`] the whole
    /// event, of a kind that is not known.
    pub path: String,
    pub count: u64,
}

/// The path of an event whose kind is not known. Its members are not named:
/// they are none of them known, and the kind says so.
pub const LINE: &str = "(line)";

/// What the drained lines held and the crate does not know.
#[derive(Debug, Clone, Default)]
pub struct Dropped {
    /// The members of the known kinds, by kind.
    members: BTreeMap<&'static str, Node>,
    /// The kinds that are not known, as one node's children.
    kinds: Node,
    /// The names held in all.
    names: usize,
}

impl Dropped {
    /// Count one line. A line that is no event is not counted, since every
    /// reader passes it over whole.
    pub fn line(&mut self, line: &str) {
        let Some(event) = Line::parse(line) else {
            return;
        };
        let Some((kind, known)) = KNOWN.iter().find(|(kind, _)| *kind == event.kind) else {
            self.kinds.child(&event.kind, &mut self.names).count += 1;
            return;
        };
        for key in &event.others {
            let node = self.members.entry(kind).or_default();
            node.child(key, &mut self.names).count += 1;
        }
        let Some(payload) = event.payload else { return };
        if known.contains(&"*") {
            return;
        }
        let root = self.members.entry(kind).or_default();
        known_walk(known, payload, &mut String::new(), root, &mut self.names);
    }

    /// Another input's counts added.
    pub fn take(&mut self, other: Dropped) {
        for (kind, node) in other.members {
            let held = self.members.entry(kind).or_default();
            held.take(node, &mut self.names);
        }
        self.kinds.take(other.kinds, &mut self.names);
    }

    /// Each name with its count, by kind and then by path.
    pub fn names(&self) -> Vec<Name> {
        let mut names = Vec::new();
        for (kind, node) in &self.members {
            node.list(kind, "", &mut names);
        }
        for (kind, node) in &self.kinds.beneath {
            node.list(kind, LINE, &mut names);
        }
        names.sort_by(|a, b| (&a.kind, &a.path).cmp(&(&b.kind, &b.path)));
        names
    }

    /// The names without those `election` carried: a preload sends an elected
    /// path as the record spelled it, known here or not, so it dropped none.
    pub fn names_past(&self, election: &Election) -> Vec<Name> {
        let mut names = self.names();
        names.retain(|name| {
            !election.keys.iter().any(|elected| {
                elected.kind == name.kind
                    && (name.path == LINE
                        || elected.paths.iter().any(|path| {
                            name.path
                                .strip_prefix("payload.")
                                .and_then(|held| held.strip_prefix(path.as_str()))
                                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
                        }))
            })
        });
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
/// are not known. It asks for the members every reader's envelope asks for.
struct Line<'a> {
    kind: Cow<'a, str>,
    payload: Option<&'a RawValue>,
    others: Vec<Cow<'a, str>>,
}

impl<'a> Line<'a> {
    fn parse(line: &'a str) -> Option<Self> {
        let line: &RawValue = serde_json::from_str(line).ok()?;
        let (mut kind, mut payload, mut others) = (None, None, Vec::new());
        let mut asked = 0;
        let whole = members(line, |key, value| match key.as_ref() {
            "kind" => kind = serde_json::from_str::<Text>(value.get()).ok(),
            "session" | "run" | "sequence" => asked += usize::from(value.get().starts_with('"')),
            "payload" => payload = Some(value),
            known if ENVELOPE.contains(&known) => {}
            _ => others.push(key),
        });
        (whole && asked == 3).then_some(Line {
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
fn at<'t>(root: &'t mut Node, path: &str, names: &mut usize) -> &'t mut Node {
    path.split('.')
        .filter(|step| !step.is_empty())
        .fold(root.child("payload", names), |node, step| {
            node.child(step, names)
        })
}

/// The walk of an object at `path` some of whose members are known. What is
/// known is passed over, and nothing of it is held.
fn known_walk(
    known: &[&str],
    object: &RawValue,
    path: &mut String,
    root: &mut Node,
    names: &mut usize,
) {
    members(object, |key, value| {
        let held = path.len();
        if held > 0 {
            path.push('.');
        }
        path.push_str(&key);
        match place(known, path) {
            Place::Known => {}
            Place::Within => known_walk(known, value, path, root, names),
            Place::Unknown => {
                let node = at(root, &path[..held], names).child(&key, names);
                unknown_walk(value, node, names, 1);
            }
        }
        path.truncate(held);
    });
}

/// A member that is not known counted, and what is beneath it named too, to
/// [`DEPTH`] levels. An element is named `[]` where it is an object or an
/// array, since a list of numbers holds no member.
fn unknown_walk(value: &RawValue, node: &mut Node, names: &mut usize, depth: usize) {
    node.count += 1;
    if depth == DEPTH {
        return;
    }
    members(value, |key, value| {
        unknown_walk(value, node.child(&key, names), names, depth + 1);
    });
    elements(value, |value| {
        if value.get().starts_with(['{', '[']) {
            unknown_walk(value, node.child("[]", names), names, depth + 1);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{KNOWN, Place, place};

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
