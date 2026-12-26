//! conforms: analysis-parse-skips-the-unknown
//! conforms: analysis-derives-no-absent-member
//!
//! The parse of a serving record, per `weaver-analysis-Spec` section 2: the
//! read types are this crate's own and share no code with the writer, which
//! is the boundary working as intended. `weaver-trace-Spec` section 3 is
//! authoritative for every shape spelled here, per G5.
//!
//! **Envelope-first and payload-lazy.** Every line yields its envelope
//! eagerly, that being what the projection groups and orders by, and a
//! payload is held as raw text until a key path is read out of it, which is
//! what lets an elected value cross this crate byte-identical to what the
//! record spelled.
//!
//! **A kind this crate does not know is skipped, and a payload member it
//! does not know is ignored.** The kind is held as the string the record
//! spelled rather than an enum, so an unknown kind cannot fail a parse and
//! cannot decide a grouping: the walk runs on run and turn from the
//! envelope, which no unrecognised record can move. **A member a record
//! does not carry is absent and is never derived from the members beside
//! it**: this module offers a raw path read and nothing that computes one
//! member from another.

use serde::Deserialize;
use serde_json::value::RawValue;

/// **What this crate decodes as a record is one JSON object**, per
/// `weaver-analysis-Spec` section 2 as of 2026-12-24: an event line, and a
/// member read into a struct of its own. A derived `Deserialize` takes a JSON
/// array for a struct as well, element by element in the order the members
/// are declared, so `["2","s","r","t-9","turn.started",{}]` read as an event
/// of run `r` that named no member. This writes the type's `Deserialize` so
/// that only an object is taken, wherever the type stands: at the top of a
/// line, as a member, or as an element of a list.
///
/// The type derives with `#[serde(remote = "Self")]`, which makes the derive
/// write its reading as the type's own function and leaves the trait to be
/// written here: the trait asks the input for a map, which a JSON array is
/// not, and hands the map to that function. With `serialize` the type's
/// `Serialize`, which the attribute moves the same way, is handed back
/// unchanged. A value of another shape is refused in the derive's own words,
/// `expected struct Election`, so no refusal of one is reworded.
macro_rules! object_only {
    ($name:ty) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                struct Object;
                impl<'de> serde::de::Visitor<'de> for Object {
                    type Value = $name;
                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str(concat!("struct ", stringify!($name)))
                    }
                    fn visit_map<A: serde::de::MapAccess<'de>>(
                        self,
                        map: A,
                    ) -> Result<$name, A::Error> {
                        <$name>::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                from.deserialize_map(Object)
            }
        }
    };
    ($name:ty, serialize) => {
        $crate::record::object_only!($name);
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                <$name>::serialize(self, to)
            }
        }
    };
}
pub(crate) use object_only;

/// The envelope's five walked members, spelled as the record spells them.
/// The sequence stays the decimal string the canonical form elects, parsed
/// to a number only where an order is compared, so what crosses onward is
/// the record's own spelling.
#[derive(Debug, Clone)]
pub struct Envelope {
    pub session: String,
    pub run: String,
    pub turn: Option<String>,
    pub sequence: String,
    pub kind: String,
}

/// One record line: the envelope eager, the payload raw.
#[derive(Debug, Deserialize)]
#[serde(from = "Line")]
pub struct Event {
    pub envelope: Envelope,
    pub payload: Option<Box<RawValue>>,
}

/// The line as it is read. **It names the members this crate reads and no
/// other, so no other can lose the line**, per `weaver-analysis-Spec` section
/// 2 as of 2026-12-26: `serde` passes a member that is not named here by
/// without parsing its value. Until that date the envelope was flattened into
/// [`Event`], which makes `serde` hold every other member as a value first,
/// so a `wall_ms` of `1e999`, which no verb reads, lost the event it stood
/// in. A `subsystem` was named too, and lost the event where it was no
/// string, and nothing read it.
#[derive(Deserialize)]
#[serde(remote = "Self")]
struct Line {
    session: String,
    run: String,
    #[serde(default)]
    turn: Option<String>,
    sequence: String,
    kind: String,
    #[serde(default)]
    payload: Option<Box<RawValue>>,
}
object_only!(Line);

impl From<Line> for Event {
    fn from(line: Line) -> Self {
        Event {
            envelope: Envelope {
                session: line.session,
                run: line.run,
                turn: line.turn,
                sequence: line.sequence,
                kind: line.kind,
            },
            payload: line.payload,
        }
    }
}

impl Event {
    /// The line parsed, or `None` for a line that is not an event: a
    /// malformed line answers nothing rather than failing the record, the
    /// reader rule's own posture toward what it does not know. **Whoever reads
    /// a record's lines says which it did not read** (`input.rs`), and a verb
    /// that compares refuses on one.
    pub fn parse(line: &str) -> Option<Event> {
        serde_json::from_str(line).ok()
    }

    /// The sequence as a number, for order comparisons alone. The record's
    /// spelling is what crosses onward.
    pub fn ordinal(&self) -> Option<u64> {
        self.envelope.sequence.parse().ok()
    }
}

/// Walk a dotted key path through raw payload JSON, returning the raw text
/// at the leaf. Each step reparses one object's keys and nothing else, so
/// the value that crosses is byte-identical to the record's spelling. A
/// path the payload does not hold is absent, never defaulted: a miss costs
/// nothing and derives nothing.
pub fn value_at<'a>(payload: &'a RawValue, path: &str) -> Option<&'a RawValue> {
    let mut cursor = payload;
    for segment in path.split('.') {
        let object: std::collections::BTreeMap<std::borrow::Cow<'_, str>, &RawValue> =
            serde_json::from_str(cursor.get()).ok()?;
        cursor = object.get(segment)?;
    }
    Some(cursor)
}

/// Every event of a record, in landing order, malformed lines skipped.
pub fn parse_record(text: &str) -> Vec<Event> {
    text.lines().filter_map(Event::parse).collect()
}

/// [`parse_record`], and beside the events, for each line of the text,
/// whether it is one of them. So the `n`th event's line is the `n`th line
/// marked, for a reading that goes back to a line with what its event came
/// to.
pub fn parse_record_marked(text: &str) -> (Vec<Event>, Vec<bool>) {
    let mut events = Vec::new();
    let marks = text
        .lines()
        .map(|line| Event::parse(line).map(|event| events.push(event)).is_some())
        .collect();
    (events, marks)
}
