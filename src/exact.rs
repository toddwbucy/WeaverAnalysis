//! conforms: analysis-numbers-compare-exactly
//!
//! A member of a record as a comparison holds it, its numbers whole, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-26.
//!
//! **`serde_json`'s own value holds a number as a `u64`, an `i64` or an
//! `f64`**, so a number past the first two is the float nearest it, and
//! `18446744073709551616` and `18446744073709551617` were one value. Two
//! records that differ there were said to agree. [`Json`] holds each number
//! as the record spelled it and compares two by the decimal value the
//! spellings name, with no float between.

use std::collections::BTreeMap;

use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

/// A JSON value whose numbers are whole.
///
/// **Two are equal by value**: an object by its members whatever their
/// order, a string by its characters whatever its escapes, and a number by
/// [`Number`]'s rule. A key given twice is read as its last, as
/// `serde_json` reads one: a verb that compares refuses one before it asks
/// (`capture::read`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Json>),
    Object(Members),
}

/// An object's members, by name.
pub type Members = BTreeMap<String, Json>;

impl Json {
    /// The value a text holds. **What `serde_json` refuses is refused, in its
    /// own words**: the text is read by it first, so a number past a float's
    /// range, a nesting past its depth and half of a surrogate pair each
    /// stay a member that does not read, as they were before this type.
    pub fn read(text: &str) -> Result<Json, serde_json::Error> {
        serde_json::from_str::<serde_json::Value>(text)?;
        Json::of(text)
    }

    /// The value of a text [`Json::read`] has found to read, which bounds how
    /// deep this goes.
    fn of(text: &str) -> Result<Json, serde_json::Error> {
        let text = text.trim_ascii();
        Ok(match text.as_bytes().first() {
            Some(b'{') => Json::Object(
                serde_json::from_str::<BTreeMap<String, &RawValue>>(text)?
                    .into_iter()
                    .map(|(key, member)| Ok((key, Json::of(member.get())?)))
                    .collect::<Result<_, serde_json::Error>>()?,
            ),
            Some(b'[') => Json::Array(
                serde_json::from_str::<Vec<&RawValue>>(text)?
                    .into_iter()
                    .map(|entry| Json::of(entry.get()))
                    .collect::<Result<_, _>>()?,
            ),
            Some(b'"') => Json::String(serde_json::from_str(text)?),
            Some(b't' | b'f') => Json::Bool(serde_json::from_str(text)?),
            Some(b'n') => Json::Null,
            _ => Json::Number(Number(text.to_string())),
        })
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&Members> {
        match self {
            Json::Object(members) => Some(members),
            _ => None,
        }
    }

    /// An object's member, and none of a value that is no object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object()?.get(key)
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Json::read(Box::<RawValue>::deserialize(from)?.get()).map_err(D::Error::custom)
    }
}

/// The JSON text of the value: no space, an object's members in the order of
/// their names, and **each number as the record spelled it**, so two that
/// differ are never written alike.
impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let quoted = |text: &str| serde_json::Value::from(text).to_string();
        match self {
            Json::Null => f.write_str("null"),
            Json::Bool(value) => write!(f, "{value}"),
            Json::Number(number) => f.write_str(&number.0),
            Json::String(text) => f.write_str(&quoted(text)),
            Json::Array(entries) => {
                f.write_str("[")?;
                for (at, entry) in entries.iter().enumerate() {
                    let comma = if at == 0 { "" } else { "," };
                    write!(f, "{comma}{entry}")?;
                }
                f.write_str("]")
            }
            Json::Object(members) => {
                f.write_str("{")?;
                for (at, (key, member)) in members.iter().enumerate() {
                    let comma = if at == 0 { "" } else { "," };
                    write!(f, "{comma}{}:{member}", quoted(key))?;
                }
                f.write_str("}")
            }
        }
    }
}

/// A JSON number as the record spelled it.
///
/// **Two are equal where their spellings name one decimal value**: `1`,
/// `1.0`, `1.00` and `10e-1` are one number, as `100` and `1e2` are, and a
/// zero is a zero under any sign. Any other two differ, however many digits
/// agree.
#[derive(Debug, Clone)]
pub struct Number(String);

impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 || value(&self.0) == value(&other.0)
    }
}
impl Eq for Number {}

/// A decimal value in its one form: `0.<digits>` times ten to `point`, the
/// digits with no zero at either end. Zero is no digits, no sign and no
/// point.
#[derive(Debug, PartialEq, Eq)]
struct Decimal<'a> {
    negative: bool,
    digits: String,
    point: Point<'a>,
}

/// Where a value's point stands.
#[derive(Debug, PartialEq, Eq)]
enum Point<'a> {
    At(i128),
    /// The exponent is past an `i128`, as written or once the digits' offset
    /// is added to it, which only a value far below any float's least can be
    /// and still read. It is held as spelled, with the digits' own offset, so
    /// two such are equal only where both agree: of one value spelled two
    /// ways there, the answer is that they differ.
    Past(&'a str, i128),
}

/// The value a JSON number's spelling names. No power of ten is ever
/// written out, so an exponent of any size costs its own digits.
fn value(text: &str) -> Decimal<'_> {
    let (negative, text) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let (whole, part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{whole}{part}");
    let led = digits.trim_start_matches('0');
    let offset = whole.len() as i128 - (digits.len() - led.len()) as i128;
    let digits = led.trim_end_matches('0').to_string();
    if digits.is_empty() {
        return Decimal {
            negative: false,
            digits,
            point: Point::At(0),
        };
    }
    let point = exponent
        .parse::<i128>()
        .ok()
        .and_then(|exponent| exponent.checked_add(offset))
        .map_or(Point::Past(exponent, offset), Point::At);
    Decimal {
        negative,
        digits,
        point,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(text: &str) -> Json {
        Json::read(text).unwrap_or_else(|why| panic!("{text}: {why}"))
    }

    /// **Numbers are equal by their exact decimal value**, whatever their
    /// spelling and however many digits they share. Each spelling of a row is
    /// equal to every other of its row and to none of another's, both ways
    /// round.
    ///
    /// Perturbations: compare the texts and the rows of two spellings part;
    /// compare through an `f64` and the rows past one meet; keep a zero's
    /// sign, or its exponent, and the first row parts; keep the zeros at the
    /// end and `1.00` parts from `1`; count the point from the digits written
    /// and not from the first that is no zero and `0.1` meets `0.01`. Each
    /// watched.
    #[test]
    fn numbers_are_equal_by_their_exact_value() {
        let rows: [&[&str]; 19] = [
            &["0", "-0", "0.0", "-0.0", "0e5", "0.00E-7", "-0e99999999999"],
            &[
                "1", "1.0", "1.00", "1e0", "10e-1", "0.1e1", "0.01E+2", "1E-0",
            ],
            &["-1", "-1.0", "-10e-1"],
            &["100", "1e2", "1E+2", "100.0", "0.1e3", "1000e-1", "1e02"],
            &["101"],
            &["0.1", "1e-1", "0.10"],
            &["0.01", "1e-2"],
            &["10", "1e1"],
            &["18446744073709551615"],
            &[
                "18446744073709551616",
                "18446744073709551616.0",
                "1.8446744073709551616e19",
            ],
            &["18446744073709551617", "184467440737095516170e-1"],
            &["1.8446744073709552e19", "18446744073709552000"],
            &["-18446744073709551616"],
            &["9007199254740992.0"],
            &["9007199254740993.0", "9007199254740993"],
            &["0.1000000000000000055511151231257827"],
            // Each below any float's least, and read as a zero by one.
            &["1e-400", "10e-401"],
            &["1e-401"],
            &["1e-170141183460469231731687303715884105729"],
        ];
        for (at, row) in rows.iter().enumerate() {
            for (other, against) in rows.iter().enumerate() {
                for one in *row {
                    for two in *against {
                        assert_eq!(json(one) == json(two), at == other, "{one} and {two}");
                    }
                }
            }
        }
        // Past an i128 a value equals its own spelling, and another spelling
        // of it is said to differ.
        let past = "1e-999999999999999999999999999999999999999999";
        assert_eq!(json(past), json(past));
        assert_ne!(json(past), json(&past.replacen('1', "2", 1)));
        assert_ne!(json(past), json(&past.replacen('1', "10", 1)));
        // So is one whose exponent as written fits, and passes an i128 only
        // once the digits' offset is added: these two are one value.
        assert_ne!(
            json("0.01e-170141183460469231731687303715884105728"),
            json("0.001e-170141183460469231731687303715884105727")
        );
    }

    /// **The rest of a value compares as it did**, and what `serde_json`
    /// refuses is refused in its words. A value is written as `serde_json`
    /// writes it but for its numbers, which stand as the record spelled them.
    ///
    /// Perturbations: hold an object as its text and the order of two keys
    /// parts them; write a number through a float and the third spelling
    /// fails; read without asking `serde_json` first and `1e999` is a value.
    /// Each watched.
    #[test]
    fn a_value_compares_and_is_written_whole() {
        let one = r#" { "b" : [ 1 , { "n" : null } , true ] , "a" : "\u0061\"" } "#;
        let two = r#"{"a":"a\"","b":[1.0,{"n":null},true]}"#;
        assert_eq!(json(one), json(two));
        assert_eq!(
            json(one).to_string(),
            r#"{"a":"a\"","b":[1,{"n":null},true]}"#
        );
        assert_eq!(json(two).to_string(), two);
        for (one, two) in [
            ("[1,2]", "[2,1]"),
            ("[1]", "[1,1]"),
            ("1", r#""1""#),
            ("0", "false"),
            ("0", "null"),
            (r#"{"a":1}"#, r#"{"b":1}"#),
            (r#"{"a":1}"#, r#"{"a":1,"b":null}"#),
        ] {
            assert_ne!(json(one), json(two), "{one} and {two}");
        }
        assert_eq!(json(r#"{"a":1,"a":2}"#), json(r#"{"a":2}"#), "the last");
        assert_eq!(json(two).get("a").and_then(Json::as_str), Some("a\""));
        assert!(json("[1]").get("a").is_none() && json(" null ").is_null());
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        let refused = |text: &str| {
            let why = serde_json::from_str::<serde_json::Value>(text).expect_err(text);
            why.to_string()
        };
        // As a member is read, and as the type's own reading.
        for text in ["1e999", "[1e999]", r#""\ud800""#, deep.as_str()] {
            let held = serde_json::from_str::<Json>(text).expect_err(text);
            assert_eq!(held.to_string(), refused(text), "{text}");
        }
        for text in ["1e999", "", "1 2", "{", deep.as_str()] {
            let read = Json::read(text).expect_err(text);
            assert_eq!(read.to_string(), refused(text), "{text}");
        }
    }
}
