//! conforms: analysis-member-not-read-refuses
//! conforms: analysis-numbers-compare-exactly
//! conforms: analysis-captures-compare-exactly
//! conforms: analysis-only-a-capture-is-compared
//! conforms: analysis-compare-refuses-across-loops-and-members
//! conforms: analysis-loop-file-matches-by-its-sha256
//! conforms: analysis-laid-loops-match-by-their-sha256
//! conforms: analysis-reading-drains-within-a-turn
//!
//! A capture's columns and their comparison, per `weaver-analysis-Spec`
//! section 5. A capture is a certified diagnostic record kept whole, so
//! this module adds no format: it reads the record's `residual.column`
//! events and pairs them by turn.
//!
//! **`Streaming` holds the second half of `analysis-reading-drains-within-a-
//! turn`.** The drain in `stream.rs` retains nothing, and this reader holds
//! the turn in flight's final layers until its measurement pairs them, drops
//! them there, and keeps full columns for the named positions alone, so a
//! reading over a pipe costs one turn's final layers and the named positions
//! and never the record. `tests/stream.rs` watches both halves through this
//! reader.
//!
//! **The comparison is certification step 3's own check, performed where
//! both records are held.** Within one device model it is exact, per
//! `weaver-diagnostic-PRD` section 4 as measured, so two captures of one
//! source under one declaration agree value for value or the comparison
//! names the first disagreement. Cardinality is checked and never
//! truncated: an equal-and-empty comparison would be a verdict over no
//! evidence.

use std::collections::BTreeMap;

use crate::exact::{Json, Members};
use crate::record::{Event, value_at};
use crate::refusal::{RECORD_PAST_BOUND, Refusal};

/// One sampled position's columns, keyed by the turn beside the position:
/// a record holds several brackets and positions repeat across them.
pub type Key = (Option<String>, u64);

/// What a composer's `sha256` says of its loop file's bytes, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24. `compare` and
/// `compare-runs` both read the member by this and by nothing else, so the
/// two cannot part on what a sum is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sum<'a> {
    /// No sum is named: the member is absent, `null`, or the empty string,
    /// which names no bytes.
    None,
    /// A sha256 as the agent's admin writes one, 64 characters of `0-9a-f`,
    /// as the record spelled it.
    Named(&'a str),
    /// A `sha256` of any other shape, as a refusal spells it (`spelled`):
    /// it is not a sum, and it is not no sum either, so the pair refuses
    /// naming it.
    Other(String),
}

/// The most characters of a member that a refusal spells: the length of a
/// sum.
const SPELLED: usize = 64;

/// A composer's member that is not what its name says, as a refusal spells
/// it, per `weaver-analysis-Spec` section 5 as of 2026-12-24.
///
/// **No more than [`SPELLED`] characters of it are spelled, and the
/// refusal says how long the whole is.** Nothing this crate knows wrote
/// such a member, so nothing bounds its length, and until that date a
/// `sha256` of 5,000 characters made a refusal of 5,000 and more. A sum is
/// 64 characters, so a string no longer than a sum is spelled whole, as
/// JSON, as before, and a longer one by its first 64. **A string is counted
/// and cut by its own characters**, and then quoted, so the part spelled is
/// a JSON string whole and the count is the one the sum's rule speaks of. A
/// member that is no string is counted and cut by the characters of its
/// JSON text. **The cut is between characters**, never inside the bytes of
/// one. **The count stands ahead of the part**, as of 2026-12-26: the first
/// 64 characters of a longer string can be a sum's, and one copied from a
/// refusal should be read as a part first.
fn spelled(member: &Json) -> String {
    match member {
        Json::String(text) => bounded(text, SPELLED, |part| serde_json::json!(part).to_string()),
        other => bounded(&other.to_string(), SPELLED, str::to_owned),
    }
}

/// A text as a refusal spells it by `said`: whole where it is no longer than
/// `most` characters, else how long the whole is and then its first `most`.
/// Every cut a refusal makes is this one: of a member that is wrong
/// ([`spelled`]), of one that did not read and of the parser's ground
/// ([`read`]). The cut is between characters, never inside the bytes of one.
fn bounded(text: &str, most: usize, said: impl Fn(&str) -> String) -> String {
    let whole = text.chars().count();
    if whole <= most {
        return said(text);
    }
    let part: String = text.chars().take(most).collect();
    format!(
        "(the first {most} of its {whole} characters) {}",
        said(&part)
    )
}

impl<'a> Sum<'a> {
    /// The reading of a composer's `sha256` member.
    ///
    /// **A sum is 64 lower-case hexadecimal characters and nothing else.**
    /// WeaverAgent's admin writes the digest so and refuses another spelling
    /// where it reads one, so a string of another length, one holding a
    /// character past `0-9a-f`, an upper-case one among them, or a value
    /// that is no string was written by nothing this crate knows. **The case
    /// is not folded**: sums compare as the records spelled them, and an
    /// upper-case spelling is refused as no sum and never matched to its
    /// lower-case twin on a reading of this crate's.
    pub fn of(member: Option<&'a Json>) -> Self {
        match member {
            None | Some(Json::Null) => Sum::None,
            Some(Json::String(text)) if text.is_empty() => Sum::None,
            Some(Json::String(text))
                if text.len() == 64
                    && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) =>
            {
                Sum::Named(text)
            }
            Some(other) => Sum::Other(spelled(other)),
        }
    }
}

/// What a composer's `file` says of where its loop file stood, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24. `compare` and
/// `compare-runs` both read the member by this and by nothing else, as they
/// read the `sha256` by [`Sum`], so the two cannot part on what a path is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum File<'a> {
    /// No path is named: the member is absent or `null`.
    None,
    /// A path, as the record spelled it, the empty string among them: the
    /// path decides nothing, so no spelling of one is refused.
    Named(&'a str),
    /// A `file` that is no string, as a refusal spells it (`spelled`): it
    /// is no path, and it is not no path named either, so the pair refuses
    /// naming it.
    Other(String),
}

impl<'a> File<'a> {
    /// The reading of a composer's `file` member.
    ///
    /// **A `file` is a path only where it is a string**, on the executor's
    /// ruling of 2026-12-24. `weaver-trace-Spec` section 3 writes the loop
    /// file's path as a string, so a number, a boolean, a list or an object
    /// there was written by nothing this crate knows, and the composer rule
    /// compares what it can read. Until that date `compare-runs` took any
    /// `file` but a `null` for a path and `compare` took one that is no
    /// string for none named, so one pair refused under one verb and
    /// compared under the other.
    pub fn of(member: Option<&'a Json>) -> Self {
        match member {
            None | Some(Json::Null) => File::None,
            Some(Json::String(path)) => File::Named(path),
            Some(other) => File::Other(spelled(other)),
        }
    }

    /// The close of the refusal of a `file` that is no string, after the
    /// words that say whose composer it is, in one place so both verbs say
    /// it alike.
    pub fn refusal(spelled: &str) -> String {
        format!(
            "composer names the file {spelled}, which is not a string, so it is not a path and the composer is not one this crate reads"
        )
    }
}

/// One loop a `load` laid, as [`Laid::of`] read it from one entry of the
/// load's `loops`, per `weaver-analysis-Spec` section 5 as of 2026-12-24.
#[derive(Debug, Clone, PartialEq)]
pub struct LaidLoop {
    /// The loop's name, as the record spelled it: what a route names a loop
    /// by, so two loads' loops are matched on it.
    pub name: String,
    /// The wire file's sum ([`Sum::Named`]). A laid loop is never without
    /// one here: [`Laid::of`] refuses that shape.
    pub sha256: String,
    /// The wire file's path, where the entry names one ([`File::Named`]).
    pub file: Option<String>,
    /// Every other member of the entry, `max_decodes` and any member this
    /// crate does not know among them.
    pub rest: Members,
}

/// What a `load` says of the loops laid for its run, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24 on the planning seat's
/// ruling of that date: `compare` and `compare-runs` compare every laid loop
/// by its sha256, and not the composer's alone. Both read the member by this
/// and by nothing else, as they read a sum by [`Sum`] and a path by [`File`],
/// so the two cannot part on what a laid loop is.
#[derive(Debug, Clone, PartialEq)]
pub enum Laid {
    /// The loops the load names, in name order, and none where it names
    /// none: the member is absent, `null`, or an empty list.
    Loops(Vec<LaidLoop>),
    /// A `loops` that is not the list the agent writes: the close of the
    /// refusal, after the words that say whose load it is, in one place so
    /// both verbs say it alike.
    Other(String),
}

impl Default for Laid {
    fn default() -> Self {
        Laid::Loops(Vec::new())
    }
}

impl Laid {
    /// The reading of a load's `loops` member.
    ///
    /// **The shape is the agent's, read from `toddwbucy/WeaverAgent` at
    /// commit `daa11927ede4506c7cd626cbcc6220df42b08b8c`.** The harness
    /// writes every loop the enter carried, each an object of `name`,
    /// `file`, `sha256` and `max_decodes` (`LaidLoopIdentity` in
    /// `crates/weaver-trace/src/event.rs`), and it refuses an enter whose
    /// loops are out of name order, name one twice, or hold a `sha256` that
    /// is not 64 lower-case hexadecimal characters or an empty `file`
    /// (`loops_admitted` in `crates/weaver-types/src/laid_loop.rs`). It
    /// writes no member where none is laid.
    ///
    /// **An absent `loops`, a `null` and an empty list name no laid loop**,
    /// as an absent `sha256`, a `null` and an empty one name no sum: none
    /// names a loop, and the agent writes the first of the three.
    ///
    /// **Any other shape refuses, said as the record spelled it**, as a
    /// `sha256` of another shape does: nothing this crate knows wrote it.
    /// That is a `loops` that is no list, an entry that is no object, and a
    /// `name` that is no string. **Each wrong member is spelled by no more
    /// than 64 characters** ([`spelled`]), a sum that is no sum and a `file`
    /// that is no string among them. The sum and the path of an entry are read
    /// by [`Sum::of`] and [`File::of`] and refuse in the composer's order: a
    /// `sha256` that is no sum, then a `file` that is no string, then no sum
    /// at all. **A laid loop with no sum refuses with a `file` beside it or
    /// none**: a laid loop is a wire file, there is no compiled one, and a
    /// path does not stand for bytes that are not named.
    ///
    /// **A list out of name order, or naming one name twice, refuses too.**
    /// The name is what the loops of two loads are matched on, so a name
    /// given twice matches nothing, and sorting a list the agent would have
    /// refused is this crate's reading of a list no writer it knows makes.
    /// Names order as the agent orders them, byte by byte. **A name is not
    /// held to the agent's grammar**: it compares as spelled, whatever it
    /// spells.
    pub fn of(member: Option<&Json>) -> Laid {
        let unread = "is not one this crate reads";
        let entries = match member {
            None | Some(Json::Null) => return Laid::default(),
            Some(Json::Array(entries)) => entries,
            Some(other) => {
                return Laid::Other(format!(
                    "names its loops as {}, which is not a list, so the list {unread}",
                    spelled(other)
                ));
            }
        };
        let mut loops: Vec<LaidLoop> = Vec::new();
        for entry in entries {
            let Some(members) = entry.as_object() else {
                return Laid::Other(format!(
                    "lays a loop spelled {}, which is not an object, so the loop {unread}",
                    spelled(entry)
                ));
            };
            let name = match members.get("name") {
                Some(Json::String(name)) => name,
                None | Some(Json::Null) => {
                    return Laid::Other(format!("lays a loop with no name, so the loop {unread}"));
                }
                Some(other) => {
                    return Laid::Other(format!(
                        "lays a loop whose name is {}, which is not a string, so the loop {unread}",
                        spelled(other)
                    ));
                }
            };
            let named = serde_json::json!(name);
            let sum = match Sum::of(members.get("sha256")) {
                Sum::Other(spelled) => {
                    return Laid::Other(format!(
                        "lays the loop {named} under the sha256 {spelled}, which is not 64 lowercase hexadecimal characters, so the bytes of that loop are not named"
                    ));
                }
                Sum::Named(sum) => Some(sum),
                Sum::None => None,
            };
            let file = match File::of(members.get("file")) {
                File::Other(spelled) => {
                    return Laid::Other(format!(
                        "lays the loop {named} at the file {spelled}, which is not a string, so it is not a path and the loop {unread}"
                    ));
                }
                File::Named(path) => Some(path),
                File::None => None,
            };
            let Some(sum) = sum else {
                return Laid::Other(match file {
                    Some(path) => format!(
                        "lays the loop {named} at the file {} and names no sha256, so the bytes of that loop are not named and a path does not stand for them",
                        serde_json::json!(path)
                    ),
                    None => format!(
                        "lays the loop {named} and names no sha256, so the bytes of that loop are not named"
                    ),
                });
            };
            if let Some(before) = loops.last() {
                if before.name == *name {
                    return Laid::Other(format!(
                        "names the loop {named} twice, so the list {unread}"
                    ));
                }
                if before.name.as_str() > name.as_str() {
                    return Laid::Other(format!(
                        "names the loop {} before the loop {named}, which is not name order, so the list {unread}",
                        serde_json::json!(before.name)
                    ));
                }
            }
            loops.push(LaidLoop {
                name: name.clone(),
                sha256: sum.to_string(),
                file: file.map(str::to_string),
                rest: members
                    .iter()
                    .filter(|(key, _)| !matches!(key.as_str(), "name" | "sha256" | "file"))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect(),
            });
        }
        Laid::Loops(loops)
    }

    /// The loops read, or the refusal of the side `whose` names: `run a's`,
    /// or `the left record's`.
    pub fn loops(&self, whose: &str) -> Result<&[LaidLoop], String> {
        match self {
            Laid::Loops(loops) => Ok(loops),
            Laid::Other(why) => Err(format!("{whose} load {why}")),
        }
    }
}

/// The loops of two loads paired by name, in name order: both sides' where
/// both lay the name, and one side's where it alone does.
///
/// **The two lists are walked once, side by side.** Each is in name order
/// with no name twice, since [`Laid::of`] refuses a list that is not, so the
/// pairing needs no search. A search for each name costs the product of the
/// two lengths, which the agent's eight loops never show and a record of
/// tens of thousands does.
fn paired<'a>(
    left: &'a [LaidLoop],
    right: &'a [LaidLoop],
) -> impl Iterator<Item = (Option<&'a LaidLoop>, Option<&'a LaidLoop>)> {
    use std::cmp::Ordering;
    let (mut l, mut r) = (left.iter().peekable(), right.iter().peekable());
    std::iter::from_fn(move || {
        let order = match (l.peek(), r.peek()) {
            (None, None) => return None,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => {
                #[cfg(test)]
                tests::COMPARED.with(|count| count.set(count.get() + 1));
                a.name.cmp(&b.name)
            }
        };
        Some(match order {
            Ordering::Less => (l.next(), None),
            Ordering::Greater => (None, r.next()),
            Ordering::Equal => (l.next(), r.next()),
        })
    })
}

/// Whether two loads laid one set of loops, per `weaver-analysis-Spec`
/// section 5 as of 2026-12-24, or the sentence that says why not. `noun` is
/// what the verb calls a side, `run` or `record`, and the sentence is
/// otherwise one for both verbs.
///
/// **Every laid loop has to agree, matched by its name and compared by its
/// sha256**, on the planning seat's ruling of that date. A route names the
/// loop a turn runs under by its name (`weaver-coordinator-Spec` section 2.5 at
/// the commit [`Laid::of`] names), so a name laid on one side alone parts the
/// two, though its bytes stand under another name on the other.
///
/// **The path decides nothing, and every other member of an entry has to
/// agree**, as in a composer. `max_decodes` is among them: it is the cap the
/// harness counts that loop's `decode` and `translate` asks against in a
/// turn (the same section), so two caps over one file are two runs asked
/// under two bounds. So is any member this crate does not know, since none
/// is set aside on a guess.
///
/// **A load that names laid loops beside one that names none refuses.** The
/// agent writes the member wherever a loop is laid, so the side without it
/// laid none or is a record older than the member, and neither is known to
/// have laid the other's loops. **Two loads that name none compare as
/// before**: the composer names the one loop each record knows, and the
/// composer rule has matched it.
///
/// Both lists are in name order with no name twice, as [`Laid::of`] gives
/// them, and are walked once ([`paired`]).
pub fn same_laid(left: &[LaidLoop], right: &[LaidLoop], noun: &str) -> Result<(), String> {
    if left.is_empty() != right.is_empty() {
        let (names, none) = if right.is_empty() {
            ("left", "right")
        } else {
            ("right", "left")
        };
        return Err(format!(
            "the laid loops differ: the {names} {noun}'s load names the loops laid for it and the {none} {noun}'s names none: that {noun} laid none, or is older than the member and does not say which, so the two are not known to have laid one set of loops"
        ));
    }
    for (one, other) in paired(left, right) {
        let (a, b) = match (one, other) {
            (Some(a), Some(b)) => (a, b),
            (one, other) => {
                let Some(alone) = one.or(other) else {
                    continue;
                };
                let (lays, none) = if one.is_some() {
                    ("left", "right")
                } else {
                    ("right", "left")
                };
                return Err(format!(
                    "the laid loops differ: the {lays} {noun}'s load lays the loop {} and the {none} {noun}'s lays none of that name, so the two laid two sets of loops",
                    serde_json::json!(alone.name)
                ));
            }
        };
        let named = serde_json::json!(a.name);
        if a.sha256 != b.sha256 {
            let at = |laid: &LaidLoop| {
                laid.file.as_ref().map_or_else(
                    || "with no path named".to_string(),
                    |file| format!("at {}", serde_json::json!(file)),
                )
            };
            return Err(format!(
                "the laid loops differ at {named}: sha256 {} names the left {noun}'s loop file {} and sha256 {} the right's {}, so the turns it composes are two loops'",
                a.sha256,
                at(a),
                b.sha256,
                at(b)
            ));
        }
        let keys: std::collections::BTreeSet<&String> =
            a.rest.keys().chain(b.rest.keys()).collect();
        if let Some(key) = keys
            .into_iter()
            .find(|key| a.rest.get(*key) != b.rest.get(*key))
        {
            return Err(format!(
                "the laid loops differ at {named} in {key}: {} on the left {noun} and {} on the right, over one loop file by its sha256, so the loop was laid two ways",
                member(a.rest.get(key)),
                member(b.rest.get(key))
            ));
        }
    }
    Ok(())
}

/// The laid loops whose one file's bytes stood at two paths, for the verdict
/// line of a pair that was not refused, per `weaver-analysis-Spec` section 5
/// as of 2026-12-24: one object for each such loop, in name order, of its
/// `name`, the `sha256` both sides name, and `left` and `right`, the path of
/// each side that names one, as [`loop_file`] says it of the composer's.
/// None where every laid loop stands at one path on both sides, or names no
/// path, or no loop is laid, so a reading of two runs of one folder, and of
/// two records that lay no loop, is as it was before that date.
pub fn laid_loop_files(left: &Laid, right: &Laid) -> Option<serde_json::Value> {
    let (Laid::Loops(left), Laid::Loops(right)) = (left, right) else {
        return None;
    };
    let mut files = Vec::new();
    for pair in paired(left, right) {
        let (Some(a), Some(b)) = pair else {
            continue;
        };
        if a.sha256 != b.sha256 || a.file == b.file {
            continue;
        }
        let mut member = serde_json::Map::new();
        member.insert("name".into(), a.name.as_str().into());
        member.insert("sha256".into(), a.sha256.as_str().into());
        for (side, laid) in [("left", a), ("right", b)] {
            if let Some(file) = &laid.file {
                member.insert(side.into(), file.as_str().into());
            }
        }
        files.push(serde_json::Value::Object(member));
    }
    (!files.is_empty()).then(|| files.into())
}

/// A payload member a comparison reads, as `T`, per `weaver-analysis-Spec`
/// section 5 as of 2026-12-24, on the planning seat's ruling of that date: a
/// false match is worse than any refusal. `compare` and `compare-runs` both
/// read by this, so the two say one sentence.
///
/// **A member that is there and does not read is not a member that is
/// absent.** A payload is held as raw text, so a line stands though one
/// member of it is JSON this crate's parser refuses: a number past a
/// float's range (`1e999`), a nesting past the parser's depth, a string
/// holding half of a surrogate pair, or a value of a shape the member does
/// not take. Until that date each read as no member at all, and two of
/// them, one on each side, compared as two absences do: equal, or not
/// asked. So two composers that named two loops compared. **A payload
/// whose own member names do not read, or that is no object, is read the
/// same way**: until that date it held no member at all. The first such
/// member is kept in `not_read`, as the close of the refusal that names it,
/// and both verbs refuse on it before they compare anything. **A `null` is
/// absent only where `T` says so**: a caller that reads an `Option` reads a
/// `null` as none, as before.
///
/// **The refusal names the event, its turn, the member, what the record
/// spelled and the parser's own ground.** The text is spelled by its first
/// [`SPELLED`] characters. The ground is the parser's sentence, and the
/// place it names is a line and a column of the member's own text. It can
/// quote the text, so it is bounded too, at twice [`SPELLED`]: the parser's
/// own words, and as much of the text as the refusal spells.
///
/// **A member that holds one key twice is noted too**, at any depth, and so
/// is a member the payload gives twice, on the planning seat's ruling of
/// 2026-12-26: JSON does not say which of the two is meant, and until that
/// date the last was compared with nothing said, so a `max_decodes` of 3 and
/// then 8 agreed with an 8. A key the payload holds twice and no comparison
/// reads is no ground: what is compared does not hold it.
pub fn read<T: serde::de::DeserializeOwned>(
    event: &Event,
    key: &str,
    not_read: &mut Option<String>,
) -> Option<T> {
    let whose = || {
        let turn = event
            .envelope
            .turn
            .as_ref()
            .map_or_else(String::new, |turn| format!(" in turn {turn}"));
        format!("{}{turn}", event.envelope.kind)
    };
    let said = |member: &str, text: &str, ground: &serde_json::Error| {
        format!(
            "{} names the {member} {}, which this crate could not read ({}), so the pair cannot be compared",
            whose(),
            bounded(text, SPELLED, str::to_owned),
            bounded(&ground.to_string(), 2 * SPELLED, str::to_owned)
        )
    };
    let payload = event.payload.as_deref()?.get();
    let (raw, given) = match serde_json::from_str::<Named>(payload) {
        Ok(Named(members)) => {
            let mut named = members.iter().filter(|(name, _)| name == key);
            (named.next_back()?.1.get(), 1 + named.count())
        }
        Err(ground) => {
            not_read.get_or_insert_with(|| said("payload", payload, &ground));
            return None;
        }
    };
    match serde_json::from_str(raw) {
        Ok(member) => {
            let twice = if given > 1 {
                Some(key.to_owned())
            } else {
                twice(raw)
            };
            if let Some(twice) = twice {
                not_read.get_or_insert_with(|| {
                    format!(
                        "{} names the {key} {} and gives the key {} twice, so which of the two is meant is not known and the pair cannot be compared",
                        whose(),
                        bounded(raw, SPELLED, str::to_owned),
                        spelled(&Json::String(twice))
                    )
                });
            }
            Some(member)
        }
        Err(ground) => {
            not_read.get_or_insert_with(|| said(key, raw, &ground));
            None
        }
    }
}

/// A payload's members as given, a name given twice standing twice.
struct Named<'a>(Vec<(String, &'a serde_json::value::RawValue)>);

impl<'de> serde::Deserialize<'de> for Named<'de> {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Each;
        impl<'de> serde::de::Visitor<'de> for Each {
            type Value = Named<'de>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a map")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Named<'de>, A::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Named(members))
            }
        }
        from.deserialize_map(Each)
    }
}

/// The first key an object of the text gives twice, at any depth, or
/// nothing. Two spellings of one key are one, as every reading of an object
/// has them. **The text has been read whole by here**, which bounds how deep
/// this goes, and one that holds no object, as a turn's entropies and tokens
/// do not, costs a search for a brace.
fn twice(text: &str) -> Option<String> {
    let text = text.trim_ascii();
    let within = |member: &serde_json::value::RawValue| twice(member.get());
    match text.as_bytes().first() {
        Some(b'{') => {
            let Named(members) = serde_json::from_str(text).ok()?;
            let mut names = std::collections::BTreeSet::new();
            members.iter().find_map(|(name, member)| {
                if names.insert(name) {
                    within(member)
                } else {
                    Some(name.clone())
                }
            })
        }
        Some(b'[') if text.contains('{') => {
            let entries: Vec<&serde_json::value::RawValue> = serde_json::from_str(text).ok()?;
            entries.into_iter().find_map(within)
        }
        _ => None,
    }
}

/// A composer that is an object: its members by name, as the record holds
/// them.
pub type Composer = Members;

/// Where two composers part, by the one rule `compare` and `compare-runs`
/// both ask ([`parted`]). Each verb says it in its own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parted<'a> {
    /// Both name a sum and the sums differ: two loops.
    Sums { left: &'a str, right: &'a str },
    /// One sum, and a member other than `file` that the two do not hold
    /// alike, the first by the order of the keys: two composers over one
    /// loop file. A side that does not hold the member carries none.
    Member {
        key: &'a str,
        left: Option<&'a Json>,
        right: Option<&'a Json>,
    },
    /// A sum is not named on both sides, and the two composers are not
    /// equal: nothing says they read one file's bytes.
    Whole,
}

/// Where two composers part, or none where one loop composed both, per
/// `weaver-analysis-Spec` section 5.
///
/// **Every member of a composer has to agree but the `file`**, in
/// `compare` as in `compare-runs`: the `binary`, the `sha256`, and any
/// member this crate does not know. It stands on the Planner's rulings of
/// 2026-12-24, that `compare` compares a composer as `compare-runs` does
/// and that a match that is false is worse than a fault of wording. Until
/// that date `compare` read the `binary` and the `sha256` alone, so two
/// composers that differed at another member, a `runtime` say, compared
/// there and refused in `compare-runs`. So the rule is this one function,
/// and both verbs ask it.
///
/// Where both name a sum, the sums have to agree, and then every member but
/// the `file`: the path is where an agent keeps the loop, and nothing else
/// in a composer is known to be that. Where a sum is not named on both
/// sides the two composers have to be equal whole. **A member is matched by
/// its value** and not by its text ([`Json`]): the order of an object's keys
/// decides nothing, and a number is its exact decimal value, so `0.0` is
/// `-0.0` and `1` is `1.0`, and two that only a float would call one part. A member that is
/// wrong, a `sha256` that is no sum or a `file` that is no string or has no
/// sum beside it, is refused by each verb before it asks.
pub fn parted<'a>(left: &'a Composer, right: &'a Composer) -> Option<Parted<'a>> {
    let sum = |composer: &'a Composer| match Sum::of(composer.get("sha256")) {
        Sum::Named(sum) => Some(sum),
        Sum::None | Sum::Other(_) => None,
    };
    let (Some(left_sum), Some(right_sum)) = (sum(left), sum(right)) else {
        return (left != right).then_some(Parted::Whole);
    };
    if left_sum != right_sum {
        return Some(Parted::Sums {
            left: left_sum,
            right: right_sum,
        });
    }
    let keys: std::collections::BTreeSet<&str> = left
        .keys()
        .chain(right.keys())
        .map(String::as_str)
        .filter(|key| *key != "file")
        .collect();
    keys.into_iter()
        .find(|key| left.get(*key) != right.get(*key))
        .map(|key| Parted::Member {
            key,
            left: left.get(key),
            right: right.get(key),
        })
}

/// A member of a composer as a refusal spells it where two composers part
/// at it: `absent` where the side does not hold it, else its JSON text,
/// whole, a string quoted. So a member that is the string `absent` is not
/// read as none. `compare-runs` spells it so, and `compare` does from
/// 2026-12-24.
pub fn member(value: Option<&Json>) -> String {
    value.map_or_else(|| "absent".to_string(), Json::to_string)
}

/// What a record's `load` event says about who composed the run and
/// whether the state member stood, per `weaver-trace-Spec` section 3 as of
/// 2026-09-03: the two facts that decide whether two records are two
/// captures of one run, per `weaver-analysis-PRD` section 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    /// The composer's `binary`, or the empty string where it names none:
    /// the member is absent, is no string, or is empty.
    pub binary: String,
    /// The composer as the record holds it, every member: [`compare`] holds
    /// each but the `file` to agree ([`parted`]). The members read apart
    /// here are read from it by [`Provenance::of`], which is how a
    /// provenance is made.
    pub members: Json,
    /// A composer that is no object, as a refusal spells it
    /// ([`Provenance::no_object`]), which [`compare`] refuses naming it.
    pub not_an_object: Option<String>,
    /// The loop file's path, as the record spelled it.
    pub file: Option<String>,
    /// The loop file's sum, where the composer names one ([`Sum::Named`]).
    pub sha256: Option<String>,
    /// A `sha256` the composer spells that is no sum ([`Sum::Other`]), as a
    /// refusal spells it, which [`compare`] refuses naming it.
    pub not_a_sum: Option<String>,
    /// A `file` the composer spells that is no string ([`File::Other`]), as
    /// a refusal spells it, which [`compare`] refuses naming it.
    pub not_a_path: Option<String>,
}

impl Provenance {
    /// The composer as a reader names it: the binary, and the file with its
    /// digest where the loop is a file. The path is spelled as JSON, quoted,
    /// as `compare-runs` spells it, so a path that holds a space or is empty
    /// reads as one.
    ///
    /// **A composer that names no binary is said in words**, as of
    /// 2026-12-24, since one that names its loop file by a sum compares from
    /// that date and so reaches this sentence beside a compiled loop.
    pub fn composer(&self) -> String {
        let quoted = |file: &String| serde_json::json!(file).to_string();
        let short = |digest: &String| digest[..digest.len().min(12)].to_string();
        let binary = match self.members.get("binary") {
            _ if !self.binary.is_empty() => self.binary.clone(),
            None => "a composer with no binary".to_string(),
            Some(other) => format!("a composer with the binary {other}"),
        };
        match (&self.file, &self.sha256) {
            (Some(file), Some(digest)) => {
                format!("{binary} reading {} ({})", quoted(file), short(digest))
            }
            (Some(file), None) => format!("{binary} reading {}", quoted(file)),
            (None, Some(digest)) => format!(
                "{binary} reading a loop file with no path named ({})",
                short(digest)
            ),
            (None, None) => binary,
        }
    }

    /// A composer that is no object, as a refusal spells it (`spelled`), or
    /// none where it is one. **A composer is an object**, on the Planner's
    /// ruling of 2026-12-24: `weaver-trace-Spec` section 3 writes it as one,
    /// so a number, a string or a list there was written by nothing this
    /// crate knows, and it holds no member to read. `compare` and
    /// `compare-runs` both ask by this, so the two cannot part on it. A
    /// `null` is not asked: each verb reads it as no composer, as before.
    pub fn no_object(composer: &Json) -> Option<String> {
        composer.as_object().is_none().then(|| spelled(composer))
    }

    /// The close of the refusal of a composer that is no object, after the
    /// words that say whose it is, in one place so both verbs say it alike.
    pub fn no_object_refusal(spelled: &str) -> String {
        format!(
            "composer is {spelled}, which is not an object, so it names no loop and is not one this crate reads"
        )
    }

    /// The provenance a `load` event's `composer` names, or none where the
    /// composer is `null`, which names none. **What the composer says of
    /// its loop file is kept as the record spelled it and judged in
    /// [`compare`]**, as of 2026-12-24, so a refusal says what the record
    /// holds: until that date a `file` with no sum, and a sum with no
    /// `file`, read here as no loop named, and the refusal called a current
    /// record one older than the fact, which was false of it.
    ///
    /// **The `file` and the `sha256` are read whether or not a `binary`
    /// stands**, as of 2026-12-24 (this repository's issue #54). Until then
    /// a composer with no `binary`, or an empty one, was no provenance at
    /// all, and this returned before it read the other two. So [`compare`]
    /// called a composer whose `sha256` is no sum, or whose `file` is no
    /// string, a record older than the fact, where `compare-runs` named the
    /// member. Such a composer is kept now with an empty `binary`, and
    /// [`compare`] says what is wrong in it first.
    ///
    /// **A composer that is no object is kept as what it is**
    /// ([`Provenance::no_object`]), with no member read, and [`compare`]
    /// refuses naming it.
    ///
    /// **An empty `sha256` is no sum**, per `weaver-analysis-Spec` section 5
    /// as of 2026-12-24, as it is none in `compare-runs`: it names no bytes,
    /// so a `file` beside it is a file with no sum. **An empty `file` stays
    /// as spelled**: the path decides nothing. Both verbs read the two
    /// members alike in this, the `sha256` by [`Sum::of`] and the `file` by
    /// [`File::of`].
    pub fn of(composer: &Json) -> Option<Provenance> {
        if composer.is_null() {
            return None;
        }
        let binary = composer
            .get("binary")
            .and_then(|binary| binary.as_str())
            .unwrap_or_default();
        let (file, not_a_path) = match File::of(composer.get("file")) {
            File::None => (None, None),
            File::Named(path) => (Some(path.to_string()), None),
            File::Other(spelled) => (None, Some(spelled)),
        };
        let (sha256, not_a_sum) = match Sum::of(composer.get("sha256")) {
            Sum::None => (None, None),
            Sum::Named(sum) => (Some(sum.to_string()), None),
            Sum::Other(spelled) => (None, Some(spelled)),
        };
        Some(Provenance {
            binary: binary.to_string(),
            members: composer.clone(),
            not_an_object: Provenance::no_object(composer),
            file,
            sha256,
            not_a_sum,
            not_a_path,
        })
    }
}

/// A capture's columns, the token each position drew, and what its record
/// says about the loop and the member, absent where the record predates
/// the `load` event naming them.
#[derive(Debug, Default)]
pub struct Capture<'a> {
    pub columns: BTreeMap<Key, Vec<Vec<f32>>>,
    /// What each column came to against another capture's, in place of
    /// `columns`, where it was gathered beside one ([`Gathering::beside`]).
    /// **It holds that one too**, so nothing changes it meanwhile.
    judged: Option<(&'a Capture<'a>, BTreeMap<Key, Judged>)>,
    pub drawn: BTreeMap<Key, u32>,
    /// How many tokens its measurements that read drew, with a column or
    /// without: none where no measurement reads.
    pub tokens: Option<usize>,
    /// The first measurement whose turn holds another number of columns than
    /// it drew tokens, as the close of the refusal that names it.
    pub uneven: Option<String>,
    /// The first member that is there and did not read ([`read`]), as the
    /// close of the refusal that names it.
    pub not_read: Option<String>,
    /// The composer the record's `load` names, or none where it names none.
    pub provenance: Option<Provenance>,
    /// Whether the state member stood, where that `load` says so.
    pub state_member: Option<bool>,
    /// The loops the record's `load` laid, read beside the provenance and
    /// from the same `load`.
    pub laid: Laid,
    /// Whether the record holds a `load` at all.
    pub loaded: bool,
    /// The run its columns are of: the first that has one.
    run: Option<String>,
    /// The first column that is another run's, or that landed where one
    /// stands, as the close of the refusal that names it.
    mixed: Option<String>,
    /// Each replay the record holds, by its run and what its close said.
    replays: Vec<(String, Close)>,
}

/// What the record says of one replay's end.
#[derive(Debug, Clone, PartialEq)]
enum Close {
    /// The record names or closes a replay that it does not open.
    NotOpened,
    None,
    /// An outcome that is no string, or none.
    NotRead,
    Said(String),
}

impl<'a> Capture<'a> {
    /// A copy for a caller that needs to alter one value and compare, the
    /// tests' own use: the columns are the bulk and this clones them, so
    /// it is named for what it costs rather than derived silently.
    pub fn clone_shallow(&self) -> Capture<'a> {
        Capture {
            columns: self.columns.clone(),
            judged: self.judged.clone(),
            drawn: self.drawn.clone(),
            tokens: self.tokens,
            uneven: self.uneven.clone(),
            not_read: self.not_read.clone(),
            provenance: self.provenance.clone(),
            state_member: self.state_member,
            laid: self.laid.clone(),
            loaded: self.loaded,
            run: self.run.clone(),
            mixed: self.mixed.clone(),
            replays: self.replays.clone(),
        }
    }

    /// Why nothing is compared of this capture, whatever its columns hold, as
    /// the close of the refusal that names its side: **a column that took
    /// another's place, or a replay that did not close certified**, per
    /// `weaver-analysis-Spec` section 5 as of 2026-12-31. A record that holds
    /// no part of a replay has no close to ask.
    fn no_capture(&self) -> Option<String> {
        if let Some(mixed) = &self.mixed {
            return Some(mixed.clone());
        }
        let certified = |close: &Close| matches!(close, Close::Said(said) if said == "certified");
        let own = |run: &String| self.run.as_ref().is_none_or(|own| own == run);
        let (_, close) = self
            .replays
            .iter()
            .find(|(run, close)| own(run) && !certified(close))?;
        let says = match close {
            Close::NotOpened => "holds no opening".to_owned(),
            Close::None => "did not close".to_owned(),
            Close::NotRead => "closed and states no outcome that reads".to_owned(),
            Close::Said(said) if matches!(said.as_str(), "abandoned" | "diverged") => {
                format!("closed {said}")
            }
            Close::Said(other) => format!("closed {}", spelled(&Json::String(other.clone()))),
        };
        Some(format!(
            "capture's replay {says}, and only one that closed certified is a capture"
        ))
    }

    /// The columns of a diagnostic record, paired by turn and by the
    /// measurement's own order: a turn's measurement consumes exactly the
    /// positions gathered for that turn, the output order being the draws'
    /// own order - the same pairing the field's realized rank encodes. A
    /// column that pairs with no drawn token is held and not read.
    pub fn of(events: &[Event]) -> Capture<'a> {
        let mut gathering = Gathering::default();
        for event in events {
            crate::stream::Reader::event(&mut gathering, event);
        }
        gathering.capture()
    }

    /// The positions holding both a column and the token it drew, in
    /// order: what a reading reads.
    pub fn paired(&self) -> Vec<Key> {
        self.columns
            .keys()
            .filter(|key| self.drawn.contains_key(*key))
            .cloned()
            .collect()
    }
}

/// A reader that gathers a [`Capture`] as the events land, holding the
/// columns and never the record's text.
#[derive(Default)]
pub struct Gathering<'a> {
    capture: Capture<'a>,
    /// The bytes of the columns held, and the most that may be.
    held: usize,
    most: Option<usize>,
    /// The positions gathered for each turn and not yet paired.
    pending: BTreeMap<Option<String>, Vec<u64>>,
}

impl<'a> Gathering<'a> {
    /// One that holds at most `most` bytes of columns, and refuses past it.
    pub fn within(most: usize) -> Self {
        Self {
            most: Some(most),
            ..Self::default()
        }
    }

    /// One that holds no column, for the right side of a comparison with
    /// `left`: of two captures one alone has to be held.
    pub fn beside(left: &'a Capture<'a>) -> Self {
        let mut gathering = Self::default();
        gathering.capture.judged = Some((left, BTreeMap::new()));
        gathering
    }

    /// Why no more is read, where the columns passed the bound.
    pub fn past(&self) -> Option<Refusal> {
        let most = self.most.filter(|most| self.held > *most)?;
        let why = format!(
            "the left record's columns take more than {most} bytes, and at most so many are held at once"
        );
        Some(Refusal::of(RECORD_PAST_BOUND, why))
    }

    /// What the events handed on came to.
    pub fn capture(self) -> Capture<'a> {
        self.capture
    }
}

impl crate::stream::Reader for Gathering<'_> {
    fn event(&mut self, event: &Event) -> crate::stream::Step {
        use crate::stream::Step;
        let turn = event.envelope.turn.clone();
        match event.envelope.kind.as_str() {
            // **The load names the loop and the member**, per
            // `weaver-trace-Spec` section 3 as of 2026-09-03, and a
            // record naming neither is one whose loop cannot be known.
            // **A `state_member` that is there and is no boolean is
            // noted too** ([`read`]), as of 2026-12-24: it read as a load
            // that does not say whether the member stood, which a later
            // `load` of a record was passed over for, so the provenance of
            // an earlier one stood and matched. An absent one and a
            // `null` say nothing.
            // **The composer is read whether or not the load says that**,
            // as of 2026-12-26 on the planning seat's ruling of that date
            // (this repository's issue #56), and the other way round, so
            // [`compare`] says what is wrong in either. A `load` that
            // holds neither, a `null` composer being none, is passed
            // over for an earlier one, as before. **A composer that is no
            // `null` is read whatever it names**, `{}` too: the record was
            // loaded again by a loop nobody named, and the earlier
            // composer could be a false match.
            "load" => {
                self.capture.loaded = true;
                let composer = read::<Json>(event, "composer", &mut self.capture.not_read);
                let state_member =
                    read::<Option<bool>>(event, "state_member", &mut self.capture.not_read)
                        .flatten();
                let loops = read::<Json>(event, "loops", &mut self.capture.not_read);
                let provenance = composer.as_ref().and_then(Provenance::of);
                if provenance.is_some() || state_member.is_some() {
                    self.capture.provenance = provenance;
                    self.capture.state_member = state_member;
                    // **The loops laid are read from the load the
                    // provenance is read from**, as of 2026-12-24, so
                    // the two are one load's.
                    self.capture.laid = Laid::of(loops.as_ref());
                }
            }
            // **A column or a measurement whose member does not read is
            // passed over as before, and noted** ([`read`]), as of
            // 2026-12-24: two records that each passed over one column
            // compared over the rest, and were called identical.
            "residual.column" => {
                let not_read = &mut self.capture.not_read;
                // Both are read before either passes the column over, as
                // of 2026-12-26: a column with no position left its
                // values unread, so values that do not read were not
                // noted.
                let position = read::<Option<u64>>(event, "position", not_read).flatten();
                let values = read::<Option<Vec<Vec<f32>>>>(event, "values", not_read).flatten();
                let (Some(position), Some(values)) = (position, values) else {
                    return Step::Continue;
                };
                let key = (turn.clone(), position);
                // **A column is kept by its turn and position alone**, so one
                // of another run, or a second at one place, stood where the
                // first had, and a difference in the first was not seen.
                let run = &event.envelope.run;
                let own = self.capture.run.get_or_insert_with(|| run.clone());
                if own != run {
                    self.capture.mixed.get_or_insert_with(|| {
                        format!(
                            "capture holds the columns of run {own:?} and of run {run:?}, and a \
                             capture is of one run"
                        )
                    });
                }
                let at = turn
                    .as_ref()
                    .map_or("no turn".into(), |t| format!("turn {t}"));
                let twice = || {
                    format!(
                        "capture holds two columns at position {position} in {at}, so which of \
                         them is the replay's is not known"
                    )
                };
                self.pending.entry(turn).or_default().push(position);
                if let Some((left, judged)) = &mut self.capture.judged {
                    let one = judge(&key, left.columns.get(&key), &values);
                    if judged.insert(key, one).is_some() {
                        self.capture.mixed.get_or_insert_with(twice);
                    }
                    return Step::Continue;
                }
                self.held += size(&values);
                if let Some(old) = self.capture.columns.insert(key, values) {
                    self.held -= size(&old);
                    self.capture.mixed.get_or_insert_with(twice);
                }
                if let Some(past) = self.past() {
                    return Step::Refuse(past.why);
                }
            }
            "replay.opened" => {
                let run = event.envelope.run.clone();
                self.capture.replays.push((run, Close::None));
            }
            "replay.identity" | "replay.closed" => {
                let run = &event.envelope.run;
                let replays = &mut self.capture.replays;
                let at = replays.iter().rposition(|(of, _)| of == run);
                let at = at.unwrap_or_else(|| {
                    replays.push((run.clone(), Close::NotOpened));
                    replays.len() - 1
                });
                // The first close is the replay's, as `lens` reads it.
                if event.envelope.kind == "replay.closed" && replays[at].1 == Close::None {
                    let kind = event.payload.as_deref();
                    let kind = kind.and_then(|payload| value_at(payload, "outcome.kind"));
                    let kind = kind.and_then(|kind| serde_json::from_str(kind.get()).ok());
                    replays[at].1 = kind.map_or(Close::NotRead, Close::Said);
                }
            }
            "model.measurement" => {
                let not_read = &mut self.capture.not_read;
                let Some(out) =
                    read::<Option<Vec<u32>>>(event, "output_tokens", not_read).flatten()
                else {
                    return Step::Continue;
                };
                *self.capture.tokens.get_or_insert(0) += out.len();
                let mut positions = self.pending.remove(&turn).unwrap_or_default();
                positions.sort_unstable();
                // **A replay writes one column for each drawn token**, so
                // another number is a column lost, or one that is not its
                // own. A generation that drew nothing has none of either.
                if positions.len() != out.len() {
                    self.capture.uneven.get_or_insert_with(|| {
                        format!(
                            "{} in {} has {} residual columns against {} drawn tokens, so the pair cannot be compared",
                            event.envelope.kind,
                            turn.as_ref().map_or("no turn".into(), |t| format!("turn {t}")),
                            positions.len(),
                            out.len()
                        )
                    });
                }
                for (position, token) in positions.into_iter().zip(out) {
                    self.capture.drawn.insert((turn.clone(), position), token);
                }
            }
            _ => {}
        }
        Step::Continue
    }
}

/// What a comparison of two captures answers.
#[derive(Debug, Clone, PartialEq)]
pub enum Comparison {
    /// Every value equal, with the count that was compared: the evidence
    /// the verdict rests on rather than the verdict alone.
    Identical { positions: usize, values: usize },
    /// The first disagreement, named by where it sits.
    Diverged {
        turn: Option<String>,
        position: u64,
        layer: usize,
        left: f32,
        right: f32,
    },
    /// The two records are not two captures of one run, or one holds
    /// nothing to compare.
    Incomparable { detail: String },
}

/// What one column of the right capture came to against the left's.
#[derive(Debug, Clone, PartialEq)]
enum Judged {
    /// The left holds none of this key.
    Alone,
    /// Every value equal, and how many.
    Same(usize),
    Not(Comparison),
}

/// The bytes that a column's values take.
fn size(column: &[Vec<f32>]) -> usize {
    let layer = |layer: &Vec<f32>| layer.capacity() * size_of::<f32>() + size_of::<Vec<f32>>();
    column.iter().map(layer).sum()
}

/// Two captures differenced position for position. **Cardinality is
/// checked and never truncated**: differing position sets, layer counts,
/// or widths refuse rather than comparing what happens to align, and an
/// empty set refuses rather than verdicting over no evidence.
pub fn compare(left: &Capture, right: &Capture) -> Comparison {
    compare_from(left, right, [left, right])
}

/// [`compare`], with what composed each side read from another record than its
/// columns, the run it replayed (`source.rs`): **a replay's own record holds no
/// `load`**.
pub fn compare_from(left: &Capture, right: &Capture, loaded: [&Capture; 2]) -> Comparison {
    // **A member that is there and did not read refuses before anything is
    // compared**, as of 2026-12-24 ([`read`]), the left record's first: what
    // it holds is not known, so neither a match nor a difference past it is
    // the records'. Until that date a composer that did not read was called
    // a record older than the fact, which was false of it.
    let sides = [
        ("left", left),
        ("right", right),
        ("left", loaded[0]),
        ("right", loaded[1]),
    ];
    for (side, capture) in sides {
        if let Some(close) = &capture.not_read {
            return Comparison::Incomparable {
                detail: format!("the {side} record's {close}"),
            };
        }
    }
    for (side, capture) in [("left", left), ("right", right)] {
        if let Some(why) = capture.no_capture() {
            return Comparison::Incomparable {
                detail: format!("the {side} {why}"),
            };
        }
    }
    let [from_left, from_right] = loaded;
    // **The load is read before any value**, per `weaver-analysis-Spec`
    // section 5 as of 2026-09-07 and issue #381: a prompt assembled by
    // another loop diverges at the first token, and the token-path refusal
    // below would report that as two runs rather than as two loops.
    // **Only a `load` that names no composer and does not say whether the
    // state member stood is older than the fact**, on the planning seat's
    // ruling of 2026-12-26 (this repository's issue #56). One that says the
    // one and not the other is current, and refuses for what it does not
    // say, a missing composer in the words `compare-runs` says it in.
    let older = |side: &str| Comparison::Incomparable {
        detail: format!(
            "the {side} record's load names no loop and no member: a record older than the fact cannot be compared"
        ),
    };
    let unnamed = |side: &str| Comparison::Incomparable {
        detail: format!(
            "the {side} record's load names no composer, so the loop that composed it cannot be known"
        ),
    };
    let (a, b) = match (&from_left.provenance, &from_right.provenance) {
        (Some(a), Some(b)) => (a, b),
        (None, _) if from_left.state_member.is_none() => return older("left"),
        (None, _) => return unnamed("left"),
        (_, None) if from_right.state_member.is_none() => return older("right"),
        (_, None) => return unnamed("right"),
    };
    // **A composer that is no object refuses, named**, on the Planner's
    // ruling of 2026-12-24, the left side's first and ahead of any member,
    // since it holds none: the order and the words of `compare-runs`
    // (`runs::same_loop`). Until that date it was called a record older
    // than the fact here, and matched whole there.
    for (side, composer) in [("left", a), ("right", b)] {
        if let Some(spelled) = &composer.not_an_object {
            return Comparison::Incomparable {
                detail: format!(
                    "the {side} record's {}",
                    Provenance::no_object_refusal(spelled)
                ),
            };
        }
    }
    // **A composer that names its loop file and not the file's bytes
    // refuses, saying which**, as of 2026-12-24, in the words `compare-runs`
    // says it in (`runs::same_loop`) and in its order, the left side first:
    // a `sha256` that is no sum, then a `file` that is no string, then a
    // `file` with no sum beside it. None is a record older than the fact,
    // and the refusal no longer says so.
    for (side, composer) in [("left", a), ("right", b)] {
        if let Some(spelled) = &composer.not_a_sum {
            return Comparison::Incomparable {
                detail: format!(
                    "the {side} record's composer names the sha256 {spelled}, which is not 64 lowercase hexadecimal characters, so the bytes of its loop are not named"
                ),
            };
        }
        if let Some(spelled) = &composer.not_a_path {
            return Comparison::Incomparable {
                detail: format!("the {side} record's {}", File::refusal(spelled)),
            };
        }
        if let (Some(file), None) = (&composer.file, &composer.sha256) {
            return Comparison::Incomparable {
                detail: format!(
                    "the {side} record's composer names the file {} and no sha256, so the bytes of its loop are not named and a path does not stand for them",
                    serde_json::json!(file)
                ),
            };
        }
    }
    // **A composer that names nothing at all, no binary, no file and no
    // sum, leaves its loop unknown, and refuses**, after every member that is wrong on either side has been said
    // (above), as of 2026-12-24 (this repository's issue #54). **One that
    // names a sum and no binary is compared by the sum**, on the Planner's
    // ruling of that date, as `compare-runs`, which asks no `binary` of a
    // composer, compares it. **It is older than the fact only where the
    // `load` does not say whether the state member stood either**, as of
    // 2026-12-26. A file is never without its sum here (above).
    for (side, capture, composer) in [("left", from_left, a), ("right", from_right, b)] {
        if composer.binary.is_empty() && composer.file.is_none() && composer.sha256.is_none() {
            if capture.state_member.is_none() {
                return older(side);
            }
            return Comparison::Incomparable {
                detail: format!(
                    "the {side} record's composer names no binary, no file and no sha256, so the loop that composed it cannot be known"
                ),
            };
        }
    }
    // **One rule decides whether one loop composed both, and it is
    // `compare-runs`'s** ([`parted`]): the sums where both name one, then
    // every member but the `file`, and the whole composer where a sum is not
    // named on both sides. Until 2026-12-24 this verb read the `binary` and
    // the `sha256` alone, and two composers that differed at another member
    // compared.
    if let (Some(l), Some(r)) = (a.members.as_object(), b.members.as_object()) {
        let detail = match parted(l, r) {
            None => None,
            // **Where the bytes differ, both sums are said in full**, as of
            // 2026-12-24. **A sum decides with no path beside it**, on
            // either side. The path is spelled as JSON, quoted, as
            // `compare-runs` spells it.
            Some(Parted::Sums { left, right }) => {
                let at = |p: &Provenance| {
                    p.file.as_ref().map_or_else(
                        || "with no path named".to_string(),
                        |f| format!("at {}", serde_json::json!(f)),
                    )
                };
                Some(format!(
                    "the loops differ: sha256 {left} names the left record's loop file {} and sha256 {right} the right's {}, so the prompts are two loops'",
                    at(a),
                    at(b)
                ))
            }
            // **One sum under composers that differ is two composers', and
            // never two loops'**, with the member and both spellings, as
            // `compare-runs` says it ([`member`]). **A `binary` is spelled
            // as any member is**, as JSON, quoted, from 2026-12-24: it was
            // spelled bare, and a binary named `absent` read as none.
            Some(Parted::Member { key, left, right }) => Some(format!(
                "the composers differ at {key}: {} on the left record and {} on the right, over one loop file by its sha256, so the prompts are two composers'",
                member(left),
                member(right)
            )),
            // **Where no sum stands on both sides, the sentence of
            // 2026-09-07 is kept wherever it tells the two apart**, by the
            // binary and the loop file. Where it would say one thing of
            // both, two compiled loops of one binary that differ at another
            // member, the two composers are spelled whole, as
            // `compare-runs` says it, each as JSON with its members in the
            // order of their names.
            Some(Parted::Whole) => {
                let (left, right) = (a.composer(), b.composer());
                Some(if left == right {
                    format!(
                        "the composers differ: {} composed the left record and {} the right, so the prompts are two loops'",
                        a.members, b.members
                    )
                } else {
                    format!(
                        "the loops differ: {left} composed the left record and {right} the right, so the prompts are two loops'"
                    )
                })
            }
        };
        if let Some(detail) = detail {
            return Comparison::Incomparable {
                detail: format!("{detail} and no disagreement below is the engine's"),
            };
        }
    }
    // **Every loop the two loads laid is compared, after the composer**, as
    // of 2026-12-24 on the planning seat's ruling of that date, in the words
    // `compare-runs` says it in: a `loops` this crate does not read refuses
    // naming the side, the left first, and then the two lists have to agree
    // ([`same_laid`]).
    let laid = match (
        from_left.laid.loops("the left record's"),
        from_right.laid.loops("the right record's"),
    ) {
        (Ok(l), Ok(r)) => same_laid(l, r, "record"),
        (Err(why), _) | (_, Err(why)) => Err(why),
    };
    if let Err(detail) = laid {
        return Comparison::Incomparable { detail };
    }
    // **Each record says whether the state member stood, and the two say
    // one thing.** A `load` that does not say it refuses after everything
    // its composer and its loops have to say, as `compare-runs` orders it
    // and in its words where one side alone says it. Where neither does,
    // `compare-runs` compares the pair and this verb does not, on the
    // planning seat's rulings of 2026-12-26: a match here licenses a
    // discard.
    let detail = match (from_left.state_member, from_right.state_member) {
        (Some(l), Some(r)) if l == r => None,
        (Some(l), Some(_)) => {
            let (stood, not) = if l { ("left", "right") } else { ("right", "left") };
            Some(format!(
                "the state member stood for the {stood} record and not the {not}, so one session's past reached a prompt the other's did not"
            ))
        }
        (None, None) => Some(
            "neither record's load says whether the state member stood, so whether one session's past reached both records' prompts cannot be known".to_string(),
        ),
        (l, _) => {
            let (says, mute) = if l.is_some() { ("left", "right") } else { ("right", "left") };
            Some(format!(
                "the {says} record's load says whether the state member stood and the {mute} record's does not, so whether one session's past reached both records' prompts cannot be known"
            ))
        }
    };
    if let Some(detail) = detail {
        return Comparison::Incomparable { detail };
    }
    let judged = match &right.judged {
        Some((of, judged)) if std::ptr::eq(*of, left) => judged,
        Some(_) => {
            return Comparison::Incomparable {
                detail: "the right record was judged against another than the left".to_string(),
            };
        }
        None => &right
            .columns
            .iter()
            .map(|(key, b)| (key.clone(), judge(key, left.columns.get(key), b)))
            .collect(),
    };
    if left.columns.is_empty() || judged.is_empty() {
        // **A column stands beside a drawn token**, so a record that drew
        // none lost no column, and there is nothing here to compare.
        let detail = match (left.tokens, right.tokens) {
            (Some(0), Some(0)) => "neither record drew a token, so there is no column to compare",
            (Some(0), Some(_)) | (Some(_), Some(0)) => {
                "the token paths differ: these are not two replays of one run"
            }
            _ => "a record holds no residual column",
        };
        return Comparison::Incomparable {
            detail: detail.to_string(),
        };
    }
    // **A capture that lost a column refuses, named**, the left record's
    // first: two that lost the same one agreed over the rest and were called
    // identical, and that verdict is what lets a capture be thrown away.
    for (side, capture) in [("left", left), ("right", right)] {
        if let Some(close) = &capture.uneven {
            return Comparison::Incomparable {
                detail: format!("the {side} record's {close}"),
            };
        }
    }
    if left.drawn != right.drawn {
        return Comparison::Incomparable {
            detail: "the token paths differ: these are not two replays of one run".to_string(),
        };
    }
    if !left.columns.keys().eq(judged.keys()) {
        return Comparison::Incomparable {
            detail: "the sampled positions differ".to_string(),
        };
    }
    let mut values = 0usize;
    for one in judged.values() {
        match one {
            Judged::Same(count) => values += count,
            Judged::Not(why) => return why.clone(),
            Judged::Alone => unreachable!("both sides hold the same positions"),
        }
    }
    Comparison::Identical {
        positions: left.columns.len(),
        values,
    }
}

/// One column of the right capture against the left's of its key.
fn judge(key: &Key, a: Option<&Vec<Vec<f32>>>, b: &[Vec<f32>]) -> Judged {
    let Some(a) = a else {
        return Judged::Alone;
    };
    let incomparable = |detail| Judged::Not(Comparison::Incomparable { detail });
    if a.len() != b.len() {
        return incomparable(format!(
            "the layer counts differ at position {}: {} and {}",
            key.1,
            a.len(),
            b.len()
        ));
    }
    if a.is_empty() {
        return incomparable(format!("the column at position {} holds no layers", key.1));
    }
    let mut values = 0usize;
    for (layer, (la, lb)) in a.iter().zip(b).enumerate() {
        if la.len() != lb.len() {
            return incomparable(format!(
                "the widths differ at position {} layer {layer}: {} and {}",
                key.1,
                la.len(),
                lb.len()
            ));
        }
        if la.is_empty() {
            return incomparable(format!(
                "the layer {layer} at position {} holds no values",
                key.1
            ));
        }
        for (x, y) in la.iter().zip(lb) {
            values += 1;
            // **The bits, not the values.** Two captures of one run are
            // the same bytes or they are not: `==` on floats calls
            // `0.0` and `-0.0` equal though their bits differ, and
            // calls a `NaN` unequal to its own bit pattern, so an
            // arithmetic comparison would admit one difference and
            // invent another. The measurement this bar rests on was
            // taken over bytes.
            if x.to_bits() != y.to_bits() {
                return Judged::Not(Comparison::Diverged {
                    turn: key.0.clone(),
                    position: key.1,
                    layer,
                    left: *x,
                    right: *y,
                });
            }
        }
    }
    Judged::Same(values)
}

/// The two paths one loop file's bytes stood at, for the verdict line of a
/// pair `compare` did not refuse, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-24: the sum both records name and the path of each side that
/// names one. None where the two name one path, or neither names a path, or
/// no loop file, so a reading of two captures of one folder is as it was
/// before that date.
pub fn loop_file(left: &Capture, right: &Capture) -> Option<serde_json::Value> {
    let (a, b) = (left.provenance.as_ref()?, right.provenance.as_ref()?);
    let sum = a
        .sha256
        .as_ref()
        .filter(|sum| b.sha256.as_ref() == Some(*sum))?;
    if a.file == b.file {
        return None;
    }
    let mut member = serde_json::Map::new();
    member.insert("sha256".into(), sum.as_str().into());
    for (side, provenance) in [("left", a), ("right", b)] {
        if let Some(file) = &provenance.file {
            member.insert(side.into(), file.as_str().into());
        }
    }
    Some(member.into())
}

/// The capture read as the stream drains, per `weaver-analysis-Spec`
/// section 5, holding one turn at a time.
///
/// **What it holds is bounded by the turn in flight and the analyst's
/// named positions.** The control needs each position's final-layer
/// column against the token that position drew, and the drawn tokens
/// arrive with the turn's measurement after its columns, so the final
/// layers of the turn in flight are held until that measurement pairs
/// them - then the ranks are taken by the caller's own reading and the
/// columns are dropped. The trajectory's columns are held only for the
/// positions the analyst named. So a reading over a pipe costs one turn's
/// final layers and the named positions, never the record.
pub struct Streaming<'a> {
    wanted: Vec<u64>,
    /// The turn in flight: its positions in landing order, and the final
    /// layer of each, held until the measurement names their tokens.
    pending: Vec<(u64, Vec<f32>)>,
    /// Full columns for the named positions, which the trajectory reads.
    pub kept: BTreeMap<Key, Vec<Vec<f32>>>,
    /// What the caller does with each paired position as it lands: the
    /// final-layer column and the token drawn there.
    paired: &'a mut dyn FnMut(&Key, &[f32], u32),
    /// The record's own outcome, which gates whether a reading is
    /// produced at all. `None` until a `replay.closed` lands.
    pub outcome: Option<String>,
    /// How many tokens the measurements read so far drew: none where no
    /// measurement read.
    pub tokens: Option<usize>,
    pub opened: bool,
    /// The run the opened bracket belongs to. **A close carries its own
    /// run**, and a record may hold several brackets, so the close that
    /// ends this reading is the one whose run opened it: another run's
    /// outcome certifying these columns would be one pass vouching for
    /// another's.
    run: Option<String>,
}

impl<'a> Streaming<'a> {
    pub fn new(wanted: Vec<u64>, paired: &'a mut dyn FnMut(&Key, &[f32], u32)) -> Streaming<'a> {
        Streaming {
            wanted,
            pending: Vec::new(),
            kept: BTreeMap::new(),
            paired,
            outcome: None,
            tokens: None,
            opened: false,
            run: None,
        }
    }

    /// Whether the record's bracket closed certified, which is the only
    /// outcome a reading may be produced over.
    pub fn certified(&self) -> bool {
        self.outcome.as_deref() == Some("certified")
    }
}

impl crate::stream::Reader for Streaming<'_> {
    fn event(&mut self, event: &crate::record::Event) -> crate::stream::Step {
        use crate::stream::Step;
        let turn = event.envelope.turn.clone();
        match event.envelope.kind.as_str() {
            "replay.opened" => {
                self.opened = true;
                self.run = Some(event.envelope.run.clone());
            }
            "residual.column" => {
                let Some(payload) = event.payload.as_deref() else {
                    return Step::Continue;
                };
                let Some(position) = column_position(event) else {
                    return Step::Continue;
                };
                let Some(values) = value_at(payload, "values")
                    .and_then(|r| serde_json::from_str::<Vec<Vec<f32>>>(r.get()).ok())
                else {
                    return Step::Continue;
                };
                let Some(final_layer) = values.last().cloned() else {
                    return Step::Refuse(format!(
                        "the column at position {position} holds no layers"
                    ));
                };
                if self.wanted.contains(&position) {
                    self.kept.insert((turn, position), values);
                }
                self.pending.push((position, final_layer));
            }
            "model.measurement" => {
                let Some(payload) = event.payload.as_deref() else {
                    return Step::Continue;
                };
                let Some(out) = value_at(payload, "output_tokens")
                    .and_then(|r| serde_json::from_str::<Vec<u32>>(r.get()).ok())
                else {
                    return Step::Continue;
                };
                *self.tokens.get_or_insert(0) += out.len();
                // The turn's columns pair with its own measurement, in the
                // draws' own order, and are dropped as they pair.
                let mut pending = std::mem::take(&mut self.pending);
                pending.sort_by_key(|(position, _)| *position);
                // **The counts agree or the reading refuses.** A zip would
                // pair a prefix and drop the rest silently, where a turn
                // whose columns and drawn tokens disagree is exactly the
                // 13.10 fault the SPU refuses on its own side.
                if pending.len() != out.len() {
                    return Step::Refuse(format!(
                        "turn {:?} holds {} columns against {} drawn tokens",
                        turn,
                        pending.len(),
                        out.len()
                    ));
                }
                for ((position, column), token) in pending.into_iter().zip(out) {
                    (self.paired)(&(turn.clone(), position), &column, token);
                }
            }
            "replay.closed" => {
                // A close from another run ends no reading of this one.
                if self.run.as_deref() != Some(event.envelope.run.as_str()) {
                    return Step::Continue;
                }
                // **The outcome is the string the close holds, and not its
                // spelling**, as of 2026-12-24 (this repository's issue #54): JSON lets a
                // writer escape any character, so `"\u0063ertified"` is
                // `certified`, as `signals` and the header read it. Until
                // that date the raw text was kept, less its quotes, and such
                // a close refused the reading. A kind that is no string is
                // kept as spelled, as before, and certifies nothing.
                self.outcome = event
                    .payload
                    .as_deref()
                    .and_then(|p| value_at(p, "outcome.kind"))
                    .map(|raw| {
                        serde_json::from_str::<String>(raw.get())
                            .unwrap_or_else(|_| raw.get().to_string())
                    });
                // **The bracket's close ends the reading, not the
                // stream's end.** A pipe's writer is the agent, which
                // holds it open for the run's whole residency, so a
                // reader waiting for end-of-stream would wait for the
                // unload - and on a socket, for longer. The pass's own
                // close is the fact that says the reading is complete.
                return Step::Done;
            }
            _ => {}
        }
        Step::Continue
    }
}

/// **The file's default spread**, per `weaver-analysis-Spec` section 5 as of
/// 2026-09-04: `count` of the record's positions in order, the first and the
/// last among them and the rest evenly spaced by index, every position where
/// the record holds `count` or fewer. Duplicates in the input collapse
/// before the spread is taken, so a position seen on two brackets counts
/// once.
pub fn spread(positions: &[u64], count: usize) -> Vec<u64> {
    let ordered: Vec<u64> = positions
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<u64>>()
        .into_iter()
        .collect();
    if count == 0 || ordered.is_empty() {
        return Vec::new();
    }
    if ordered.len() <= count || count == 1 {
        return if count == 1 {
            vec![ordered[0]]
        } else {
            ordered
        };
    }
    let last = ordered.len() - 1;
    let mut chosen: Vec<u64> = (0..count)
        .map(|i| ordered[i * last / (count - 1)])
        .collect();
    chosen.dedup();
    chosen
}

/// The position a `residual.column` event carries, or nothing where the
/// event is another kind or its payload does not spell one.
fn column_position(event: &crate::record::Event) -> Option<u64> {
    if event.envelope.kind != "residual.column" {
        return None;
    }
    let payload = event.payload.as_deref()?;
    value_at(payload, "position").and_then(|r| r.get().parse::<u64>().ok())
}

/// A reader that learns which positions a record holds columns for and
/// keeps nothing else: the first of the file's two reads under the default
/// spread.
#[derive(Default)]
pub struct Positions {
    pub held: Vec<u64>,
    /// The run the opened bracket belongs to, so the read ends at that
    /// bracket's own close and not at the file's end, the record boundary
    /// [`Streaming`] keeps: a file may hold several brackets and the spread
    /// is taken over the one the reading will read.
    run: Option<String>,
}

impl crate::stream::Reader for Positions {
    fn event(&mut self, event: &crate::record::Event) -> crate::stream::Step {
        use crate::stream::Step;
        match event.envelope.kind.as_str() {
            "replay.opened" => self.run = Some(event.envelope.run.clone()),
            "replay.closed" if self.run.as_deref() == Some(event.envelope.run.as_str()) => {
                return Step::Done;
            }
            _ => {
                if let Some(position) = column_position(event) {
                    self.held.push(position);
                }
            }
        }
        Step::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::parse_record;

    fn load(composer: &str, member: &str) -> String {
        format!(
            "{{\"session\":\"s\",\"run\":\"r\",\"sequence\":\"0\",\"kind\":\"load\",\"payload\":{{\"composer\":{composer},\"state_member\":{member}}}}}\n"
        )
    }

    /// **The provenance holds what the load's composer says, as spelled**,
    /// per `weaver-trace-Spec` section 3: a compiled loop is a binary alone
    /// and a file loop a file with its sum. A load that does not say
    /// whether the member stood names its composer all the same, as of
    /// 2026-12-26 (issue #56), and a composer that is `null` names none. **A composer that is no object is kept as a
    /// refusal spells it**, with no member read, as of 2026-12-24, since
    /// `compare` refuses naming it. **A composer with no binary, an empty
    /// one, or one that is no string is kept with an empty `binary`, and
    /// its `file` and `sha256` are read all the same**, as of 2026-12-24,
    /// since `compare` says what is wrong in them, and compares such a
    /// composer by its sum. **The composer is kept whole beside them, every
    /// member as the record holds it**, since `compare` holds each but the
    /// `file` to agree. **A `file` with no sum and a sum with no `file` are
    /// each kept**, since `compare` says which it met.
    ///
    /// **A sum is 64 lower-case hexadecimal characters.** An empty `sha256`
    /// and a `null` are no sum, and any other spelling is kept as what it
    /// is, no sum and not nothing: a short one, a long one, an upper-case
    /// one, and one that is no string. **A path is a string**, and a `file`
    /// of another shape is kept as what it is too, no path and not nothing.
    /// Each is kept as a refusal spells it, whole where it is no longer than
    /// a sum.
    ///
    /// Perturbations: read a file with no sum as no composer again and the
    /// second case carries no provenance; take the empty string, or any
    /// string, for a sum and the third or the short one carries one; fold
    /// the case and the upper-case one is a sum. Each watched. Read a `file`
    /// that is no string as none named, as until 2026-12-24, and the shapes
    /// of the last loop are not kept. Watched. Return where no `binary`
    /// stands, before the `file` and the `sha256` are read, as until
    /// 2026-12-24, and the composers with none carry no provenance; read a
    /// composer that is no object as an object that holds nothing and none
    /// of the five is kept as what it is; keep a `null` as a composer and it
    /// carries a provenance; keep of a composer the three members read
    /// apart and no other and the member this crate does not know is lost.
    /// Each watched.
    #[test]
    fn the_provenance_holds_what_the_composer_says() {
        const SUM: &str = "e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5";
        let read = |composer: &str| {
            Capture::of(&parse_record(&load(composer, "false")))
                .provenance
                .map(|p| {
                    assert_eq!(p.not_a_path, None, "{composer}");
                    (p.file, p.sha256, p.not_a_sum)
                })
        };
        let text = |text: &str| Some(text.to_string());
        let compiled = Capture::of(&parse_record(&load(r#"{"binary":"worker"}"#, "false")));
        assert_eq!(
            compiled.provenance,
            Some(Provenance {
                binary: "worker".into(),
                members: Json::read(r#"{"binary":"worker"}"#).unwrap(),
                not_an_object: None,
                file: None,
                sha256: None,
                not_a_sum: None,
                not_a_path: None,
            })
        );
        let file = Capture::of(&parse_record(&load(
            &format!(r#"{{"binary":"pyworker","file":"/l/a.py","sha256":"{SUM}"}}"#),
            "true",
        )));
        assert_eq!(
            (file.state_member, compiled.state_member),
            (Some(true), Some(false))
        );
        assert_eq!(
            file.provenance.as_ref().unwrap().composer(),
            r#"pyworker reading "/l/a.py" (e5e5e5e5e5e5)"#
        );
        assert_eq!(read("null"), None, "a null names no composer");
        let long = format!(r#""{}""#, "w".repeat(70));
        for (other, said) in [
            ("7", "7".to_string()),
            ("true", "true".to_string()),
            (r#""worker""#, r#""worker""#.to_string()),
            (r#"["worker"]"#, r#"["worker"]"#.to_string()),
            (
                long.as_str(),
                format!(
                    r#"(the first 64 of its 70 characters) "{}""#,
                    "w".repeat(64)
                ),
            ),
        ] {
            let held = Capture::of(&parse_record(&load(other, "false"))).provenance;
            let held = held.unwrap_or_else(|| panic!("{other} is kept"));
            assert_eq!(held.not_an_object, Some(said), "{other} is no object");
            assert_eq!(
                (held.binary.as_str(), held.file, held.sha256),
                ("", None, None),
                "{other} holds no member"
            );
        }
        for (composer, binary, file, sum, other) in [
            (r#"{}"#, "absent", None, None, None),
            (r#"{"binary":""}"#, r#""""#, None, None, None),
            (r#"{"binary":7}"#, "7", None, None, None),
            (r#"{"binary":null}"#, "null", None, None, None),
            (
                r#"{"file":"/l/a.py"}"#,
                "absent",
                text("/l/a.py"),
                None,
                None,
            ),
            (
                r#"{"binary":"","sha256":"ab"}"#,
                r#""""#,
                None,
                None,
                text(r#""ab""#),
            ),
            (
                r#"{"binary":["w"],"sha256":12}"#,
                r#"["w"]"#,
                None,
                None,
                text("12"),
            ),
            (
                &format!(r#"{{"file":"/l/a.py","sha256":"{SUM}"}}"#),
                "absent",
                text("/l/a.py"),
                text(SUM),
                None,
            ),
        ] {
            let held = Capture::of(&parse_record(&load(composer, "false"))).provenance;
            let held = held.unwrap_or_else(|| panic!("{composer} is read"));
            assert_eq!(held.binary, "", "{composer} names no binary");
            assert_eq!(member(held.members.get("binary")), binary, "{composer}");
            assert_eq!(held.not_an_object, None, "{composer} is an object");
            assert_eq!(
                (held.file, held.sha256, held.not_a_sum),
                (file, sum, other),
                "{composer}"
            );
        }
        let no_binary = Capture::of(&parse_record(&load(r#"{"file":7}"#, "false"))).provenance;
        assert_eq!(
            no_binary.map(|p| (p.binary, p.not_a_path)),
            Some((String::new(), text("7")))
        );
        let named = Capture::of(&parse_record(&load(
            &format!(r#"{{"binary":"absent","sha256":"{SUM}"}}"#),
            "false",
        )));
        assert_eq!(
            named.provenance.map(|p| (p.binary.clone(), p.composer())),
            Some((
                "absent".to_string(),
                "absent reading a loop file with no path named (e5e5e5e5e5e5)".to_string()
            )),
            "a binary of that name is a name"
        );
        let whole = r#"{"binary":"worker","runtime":"3.12","threads":[2,4]}"#;
        let held = Capture::of(&parse_record(&load(whole, "false"))).provenance;
        assert_eq!(
            held.map(|p| p.members),
            Json::read(whole).ok(),
            "every member is kept"
        );
        for (composer, file, sum) in [
            (r#"{"binary":"w","file":"/l/a.py"}"#, text("/l/a.py"), None),
            (
                r#"{"binary":"w","file":"/l/a.py","sha256":""}"#,
                text("/l/a.py"),
                None,
            ),
            (
                r#"{"binary":"w","file":"/l/a.py","sha256":null}"#,
                text("/l/a.py"),
                None,
            ),
            (r#"{"binary":"w","file":"","sha256":""}"#, text(""), None),
            (r#"{"binary":"w","sha256":""}"#, None, None),
            (
                &format!(r#"{{"binary":"w","sha256":"{SUM}"}}"#),
                None,
                text(SUM),
            ),
        ] {
            assert_eq!(read(composer), Some((file, sum, None)), "{composer}");
        }
        let upper = SUM.to_uppercase();
        let whole = |other: String| (other.clone(), other);
        let listed = format!(r#"["{SUM}"]"#);
        for (other, said) in [
            whole(r#""ab""#.to_string()),
            whole(format!(r#""{}""#, &SUM[1..])),
            (
                format!(r#""{SUM}0""#),
                format!(r#"(the first 64 of its 65 characters) "{SUM}""#),
            ),
            whole(format!(r#""{upper}""#)),
            whole(format!(r#""{}g""#, &SUM[1..])),
            whole("12".to_string()),
            (
                listed.clone(),
                format!("(the first 64 of its 68 characters) {}", &listed[..64]),
            ),
        ] {
            assert_eq!(
                read(&format!(r#"{{"binary":"w","sha256":{other}}}"#)),
                Some((None, None, Some(said))),
                "{other} is no sum, and is kept as a refusal spells it"
            );
        }
        for other in ["7", "false", r#"["/l/a.py"]"#, r#"{"path":"/l/a.py"}"#] {
            let composer = format!(r#"{{"binary":"w","file":{other},"sha256":"{SUM}"}}"#);
            let held = Capture::of(&parse_record(&load(&composer, "false"))).provenance;
            let held = held.expect("a composer is named");
            assert_eq!(
                (held.file, held.not_a_path, held.sha256),
                (None, text(other), text(SUM)),
                "{other} is no path, and is kept as spelled"
            );
        }
        let mute = Capture::of(&parse_record(&load(r#"{"binary":"worker"}"#, "null")));
        assert_eq!(
            (mute.provenance, mute.state_member),
            (compiled.provenance, None),
            "the composer is read where the member standing is not stated"
        );
    }

    const LAID_SUM: &str = "f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6";

    fn laid(loops: &str) -> Laid {
        let value = Json::read(loops).expect("the test's JSON");
        Laid::of(Some(&value))
    }

    /// **A load's `loops` is read as the agent writes it**, per
    /// `weaver-analysis-Spec` section 5 as of 2026-12-24: each entry by its
    /// name, its sum and its path, with every other member kept beside them
    /// to be compared. An absent member, a `null` and an empty list name no
    /// laid loop. A sum with no `file`, and with a `null` one, is a laid
    /// loop with no path named.
    ///
    /// Perturbations: keep `file` among the members compared and the first
    /// case holds it in `rest`; drop `max_decodes` from them and it holds
    /// none; read an empty list as another shape and the third of the none
    /// cases refuses. Each watched.
    #[test]
    fn the_laid_loops_hold_what_the_load_says() {
        let read = laid(&format!(
            r#"[{{"name":"default","file":"/l/default.py","sha256":"{LAID_SUM}","max_decodes":8}},{{"name":"triage","sha256":"{LAID_SUM}","file":null,"novel":[1]}}]"#
        ));
        let rest = |members: serde_json::Value| {
            let members = Json::read(&members.to_string()).expect("JSON");
            members.as_object().expect("an object").clone()
        };
        assert_eq!(
            read,
            Laid::Loops(vec![
                LaidLoop {
                    name: "default".into(),
                    sha256: LAID_SUM.into(),
                    file: Some("/l/default.py".into()),
                    rest: rest(serde_json::json!({"max_decodes": 8})),
                },
                LaidLoop {
                    name: "triage".into(),
                    sha256: LAID_SUM.into(),
                    file: None,
                    rest: rest(serde_json::json!({"novel": [1]})),
                },
            ])
        );
        assert_eq!(Laid::of(None), Laid::Loops(Vec::new()));
        assert_eq!(laid("null"), Laid::Loops(Vec::new()));
        assert_eq!(laid("[]"), Laid::Loops(Vec::new()));
        assert_eq!(Laid::default(), Laid::Loops(Vec::new()));
    }

    thread_local! {
        /// The name comparisons [`paired`] has made on this thread: the
        /// tests' count of its work, which reads no clock.
        pub(super) static COMPARED: std::cell::Cell<usize> =
            const { std::cell::Cell::new(0) };
    }

    /// **Two loads' loops are paired in one pass**, counted by the name
    /// comparisons made and not by a clock: two lists of 1,000 loops under
    /// the same names take 1,000 comparisons to compare and 1,000 to say
    /// the paths of, and two lists that share no name, each name falling
    /// between two of the other's, take one fewer than their sum.
    ///
    /// The count is `paired`'s own, so what is held is that both functions
    /// pair through it and that it compares a name once. A search put
    /// beside the walk, comparing names by another road, is not counted.
    ///
    /// Perturbations: find each name by a search of the other list, in
    /// `same_laid` or in `laid_loop_files`, and the count is 0; compare a
    /// pair of names twice in `paired` and it doubles. Each watched.
    #[test]
    fn two_lists_of_laid_loops_are_paired_in_one_pass() {
        const LOOPS: usize = 1_000;
        let side = |folder: &str, names: &dyn Fn(usize) -> usize| {
            let entries: Vec<serde_json::Value> = (0..LOOPS)
                .map(|at| {
                    let name = format!("loop-{:06}", names(at));
                    serde_json::json!({
                        "name": name,
                        "file": format!("/{folder}/{name}.py"),
                        "sha256": LAID_SUM,
                    })
                })
                .collect();
            laid(&serde_json::Value::Array(entries).to_string())
        };
        let compared = |work: &mut dyn FnMut()| {
            COMPARED.with(|count| count.set(0));
            work();
            COMPARED.with(std::cell::Cell::get)
        };
        let (left, right) = (side("one", &|at| at), side("two", &|at| at));
        let (Laid::Loops(l), Laid::Loops(r)) = (&left, &right) else {
            panic!("both lists are read");
        };
        assert_eq!((l.len(), r.len()), (LOOPS, LOOPS));
        assert_eq!(
            compared(&mut || assert_eq!(same_laid(l, r, "run"), Ok(()))),
            LOOPS
        );
        assert_eq!(
            compared(&mut || {
                let files = laid_loop_files(&left, &right).expect("each loop at two paths");
                assert_eq!(files.as_array().map(Vec::len), Some(LOOPS));
            }),
            LOOPS
        );
        // No name shared: the evens on the left, the odds on the right.
        let (evens, odds) = (side("one", &|at| 2 * at), side("two", &|at| 2 * at + 1));
        let (Laid::Loops(l), Laid::Loops(r)) = (&evens, &odds) else {
            panic!("both lists are read");
        };
        assert_eq!(
            compared(&mut || {
                assert!(paired(l, r).all(|pair| pair.0.is_some() != pair.1.is_some()));
            }),
            2 * LOOPS - 1
        );
        assert_eq!(paired(l, r).count(), 2 * LOOPS);
    }

    /// **The load's `loops` is read beside the provenance, from the same
    /// `load`**: a capture holds the loops its load laid. **A later `load`
    /// that names no composer and does not say whether the member stood is
    /// passed over whole**, and one that says either is the one read.
    ///
    /// Perturbations: do not read the member in `Capture::of` and the first
    /// holds none; read it from a `load` that says neither and the second
    /// holds the later one's; pass over a `load` that says one of the two
    /// and the last pair keep the first one's composer; leave it out of
    /// `clone_shallow` and the copy holds none.
    #[test]
    fn a_capture_holds_the_loops_its_load_laid() {
        let loops = format!(r#"[{{"name":"default","sha256":"{LAID_SUM}"}}]"#);
        let line = |composer: &str| {
            format!(
                "{{\"session\":\"s\",\"run\":\"r\",\"sequence\":\"0\",\"kind\":\"load\",\"payload\":{{{composer}\"loops\":{loops},\"state_member\":false}}}}\n"
            )
        };
        let held = Capture::of(&parse_record(&line(r#""composer":{"binary":"worker"},"#)));
        assert_eq!(held.laid, laid(&loops));
        assert_ne!(held.laid, Laid::default());
        assert_eq!(held.clone_shallow().laid, held.laid);
        let first = line(r#""composer":{"binary":"worker"},"#);
        let after = |payload: &str| {
            let later = format!(
                "{{\"session\":\"s\",\"run\":\"r\",\"sequence\":\"1\",\"kind\":\"load\",\"payload\":{{{payload}}}}}\n"
            );
            let held = Capture::of(&parse_record(&format!("{first}{later}")));
            let binary = held.provenance.map(|p| p.binary);
            (binary, held.state_member, held.laid)
        };
        assert_eq!(
            after(r#""loops":[]"#),
            (Some("worker".to_string()), Some(false), laid(&loops))
        );
        assert_eq!(
            after(r#""composer":{"binary":"another"}"#),
            (Some("another".to_string()), None, Laid::default())
        );
        assert_eq!(
            after(r#""state_member":true"#),
            (None, Some(true), Laid::default())
        );
    }

    /// **A laid loop kept at two paths is said, in name order, and one kept
    /// at one path is not**: the entry holds the name, the sum both sides
    /// name and each side's path, and a side that names none has no member.
    /// No list is made where no laid loop stands at two paths, where a sum
    /// differs, or where a side's `loops` is not read.
    ///
    /// Perturbations: say every laid loop and the one-path loop is listed;
    /// say a loop whose sums differ and the last case lists one; write an
    /// empty list and the one-path pair carries a member. Each watched.
    #[test]
    fn the_laid_loops_at_two_paths_are_said() {
        let entry = |name: &str, file: &str| {
            format!(r#"{{"name":"{name}","file":{file},"sha256":"{LAID_SUM}"}}"#)
        };
        let left = laid(&format!(
            "[{},{},{}]",
            entry("alpha", r#""/one/alpha.py""#),
            entry("beta", r#""/one/beta.py""#),
            entry("gamma", r#""/one/gamma.py""#)
        ));
        let right = laid(&format!(
            "[{},{},{}]",
            entry("alpha", r#""/two/alpha.py""#),
            entry("beta", r#""/one/beta.py""#),
            entry("gamma", "null")
        ));
        assert_eq!(
            laid_loop_files(&left, &right),
            Some(serde_json::json!([
                {"name": "alpha", "sha256": LAID_SUM, "left": "/one/alpha.py", "right": "/two/alpha.py"},
                {"name": "gamma", "sha256": LAID_SUM, "left": "/one/gamma.py"},
            ]))
        );
        assert_eq!(laid_loop_files(&left, &left), None);
        assert_eq!(laid_loop_files(&left, &Laid::default()), None);
        assert_eq!(laid_loop_files(&left, &Laid::Other("x".into())), None);
        let other = laid(&format!(
            "[{}]",
            entry("alpha", r#""/two/alpha.py""#).replace(LAID_SUM, &"0".repeat(64))
        ));
        assert_eq!(laid_loop_files(&left, &other), None);
    }

    /// **A refusal spells no more than 64 characters of a member that is
    /// wrong, and says how long the whole is**, per `weaver-analysis-Spec`
    /// section 5 as of 2026-12-24. One of 64 characters or fewer is its
    /// JSON text whole, whatever its bytes. A longer string is its first 64
    /// characters, quoted, and a longer member of another shape the first
    /// 64 characters of its JSON text, each with the count of the whole.
    /// **The cut is between characters**: the 64th of each string here is
    /// of two or of four bytes and stands whole, and what follows it is
    /// gone.
    ///
    /// Perturbations: cut at 63 or at 65 and the string of 64 or of 65
    /// fails; count by bytes and the string of 64 two-byte characters is
    /// cut; cut by bytes and the two-byte case fails, where it does not
    /// panic inside a character; cut a string in its JSON text and the part
    /// spelled loses its closing quote. Each watched.
    #[test]
    fn a_member_that_is_wrong_is_spelled_by_its_first_64_characters() {
        let said =
            |member: serde_json::Value| spelled(&Json::read(&member.to_string()).expect("JSON"));
        let wide = "\u{e9}".repeat(64);
        for whole in [
            serde_json::json!("z".repeat(64)),
            serde_json::json!(wide),
            serde_json::json!(""),
            serde_json::json!(7),
            serde_json::json!(false),
            serde_json::json!({"path": "p"}),
        ] {
            assert_eq!(said(whole.clone()), whole.to_string());
        }
        assert_eq!(
            said(serde_json::json!("z".repeat(65))),
            format!(
                r#"(the first 64 of its 65 characters) "{}""#,
                "z".repeat(64)
            )
        );
        assert_eq!(
            said(serde_json::json!(format!("{wide}\u{e9}"))),
            format!(r#"(the first 64 of its 65 characters) "{wide}""#)
        );
        assert_eq!(
            said(serde_json::json!(format!(
                "{}\u{1F600}\u{1F600}",
                "a".repeat(63)
            ))),
            format!(
                r#"(the first 64 of its 65 characters) "{}{}""#,
                "a".repeat(63),
                "\u{1F600}"
            )
        );
        // A quote is one character of the string and two of its JSON text.
        assert_eq!(
            said(serde_json::json!("\"".repeat(70))),
            format!(
                r#"(the first 64 of its 70 characters) "{}""#,
                r#"\""#.repeat(64)
            )
        );
        let numbers = serde_json::json!((0..100).collect::<Vec<u32>>());
        let text = numbers.to_string();
        assert_eq!(
            said(numbers),
            format!(
                "(the first 64 of its {} characters) {}",
                text.len(),
                &text[..64]
            )
        );
        let nested = serde_json::json!({ "k": "\u{e9}".repeat(80) });
        let cut: String = nested.to_string().chars().take(64).collect();
        assert_eq!(
            said(nested),
            format!("(the first 64 of its 88 characters) {cut}")
        );
    }
}
