//! conforms: analysis-gates-on-the-stated-outcome
//! conforms: analysis-null-replay-gates-the-rest
//!
//! The reading half's watches, per `weaver-analysis-Spec` sections 5 and 6,
//! against the real diagnostic-traces of 2026-08-31: the certified null
//! replay and the abandoned first run, carried verbatim.

use weaver_analysis::{Gated, Outcome, RecordKind, parse_record};

const CERTIFIED: &str = include_str!("fixtures/diagnostic-certified.ndjson");
const ABANDONED: &str = include_str!("fixtures/diagnostic-abandoned.ndjson");
const SERVING: &str = include_str!("fixtures/serving-source.ndjson");

/// **Which record this crate holds is answered by the record**, never by
/// the invocation: a diagnostic-trace opens with `replay.opened`, a
/// serving record with `load`, and a record answering neither is neither.
#[test]
fn the_record_answers_which_record_it_is() {
    assert_eq!(
        weaver_analysis::record_kind(&parse_record(CERTIFIED)),
        RecordKind::Diagnostic
    );
    assert_eq!(
        weaver_analysis::record_kind(&parse_record(SERVING)),
        RecordKind::Serving
    );
    assert_eq!(
        weaver_analysis::record_kind(&parse_record("{\"x\":1}")),
        RecordKind::Neither
    );
}

/// **A certified null pass licenses the reading**, read from the real
/// record the null replay closed.
#[test]
fn a_certified_null_pass_produces() {
    let Gated::Produces { passes } = weaver_analysis::gate(&parse_record(CERTIFIED)) else {
        panic!("the certified record produces");
    };
    assert_eq!(passes.len(), 1);
    assert_eq!(
        passes[0].reader_elected,
        Some(false),
        "the null pass elected no reader"
    );
    assert!(matches!(passes[0].outcome, Some(Outcome::Certified)));
}

/// **An abandoned pass produces nothing**, its account standing in the
/// record: the real first run, whose replay ask went unanswered.
#[test]
fn an_abandoned_pass_produces_nothing() {
    let Gated::Nothing { why } = weaver_analysis::gate(&parse_record(ABANDONED)) else {
        panic!("an abandoned record licenses nothing");
    };
    assert!(why.contains("no certified null pass"), "{why}");
}

/// **The gate reads the stated outcome and never the end of available
/// bytes.** A record whose bracket never closed produces nothing, on the
/// same terms whichever way it came to be unclosed - a pass that died and
/// a pass still running leave one absence between them.
///
/// Perturbation: read the end of available bytes as an ending in
/// `brackets` - a fallback outcome for an unclosed bracket - and the
/// truncated certified record produces. Watched under exactly that change.
#[test]
fn an_unclosed_bracket_produces_nothing() {
    let truncated: String = CERTIFIED
        .lines()
        .filter(|l| !l.contains("replay.closed"))
        .collect::<Vec<_>>()
        .join("\n");
    let Gated::Nothing { why } = weaver_analysis::gate(&parse_record(&truncated)) else {
        panic!("an unclosed bracket licenses nothing");
    };
    assert!(why.contains("no certified null pass"), "{why}");
    let passes = weaver_analysis::brackets(&parse_record(&truncated));
    assert_eq!(passes.len(), 1);
    assert!(
        passes[0].outcome.is_none(),
        "the not-ended answer is one answer and not two"
    );
}

/// **The outcome is read as the string the close holds, and not as its
/// spelling**, per `weaver-analysis-Spec` section 5 as of 2026-12-24 and
/// this repository's issue #54. JSON lets a writer escape any character, so
/// a close whose `outcome.kind` is spelled `"\u0063ertified"` is certified,
/// as the header's `bracket` says of it, and until that date the gate read
/// it as stating no outcome. **A kind that is no string states none, as
/// before**: a number, a `null`, and a list holding the word.
///
/// Perturbations: match the raw text again and the escaped spellings state
/// no outcome; read a kind that is no string by its text and the list
/// holding `certified` certifies. Each watched.
#[test]
fn an_outcome_is_read_as_the_string_it_holds() {
    let closed = |kind: &str| {
        let text = [
            r#"{"session":"s","run":"r","sequence":"0","kind":"replay.opened","payload":{"reader_elected":false}}"#.to_string(),
            format!(
                r#"{{"session":"s","run":"r","sequence":"1","kind":"replay.closed","payload":{{"outcome":{{"kind":{kind},"at":4}}}}}}"#
            ),
        ]
        .join("\n");
        let mut passes = weaver_analysis::brackets(&parse_record(&text));
        assert_eq!(passes.len(), 1, "{kind}");
        (
            passes.remove(0).outcome,
            matches!(
                weaver_analysis::gate(&parse_record(&text)),
                Gated::Produces { .. }
            ),
        )
    };
    for kind in [
        r#""certified""#,
        r#""\u0063ertified""#,
        r#""certifi\u0065d""#,
    ] {
        let (outcome, produces) = closed(kind);
        assert!(matches!(outcome, Some(Outcome::Certified)), "{kind}");
        assert!(produces, "{kind} licenses the reading");
    }
    let (outcome, produces) = closed(r#""\u0064iverged""#);
    assert!(
        matches!(outcome, Some(Outcome::Diverged { .. })),
        "{outcome:?}"
    );
    assert!(!produces);
    let (outcome, _) = closed(r#""\u0061bandoned""#);
    let Some(Outcome::Abandoned { detail }) = outcome else {
        panic!("an escaped abandoned is abandoned");
    };
    assert!(
        detail.contains(r#""kind":"\u0061bandoned""#),
        "the account is the close's own, as spelled: {detail}"
    );
    for other in [
        "7",
        "null",
        r#"["certified"]"#,
        r#"{"certified":1}"#,
        r#""Certified""#,
        r#""\"certified\"""#,
    ] {
        let (outcome, produces) = closed(other);
        assert!(outcome.is_none(), "{other} states no outcome: {outcome:?}");
        assert!(!produces, "{other} licenses nothing");
    }
}

/// **A certified null pass beside an unclosed pass licenses the closed
/// alone**: the gate produces nothing for an unclosed bracket, on the same
/// terms whichever way it came to be unclosed, so the licensed list
/// carries stated outcomes and nothing else.
///
/// Perturbation: drop the outcome filter from the gate and the not-ended
/// pass rides the licensed list. Watched under exactly that removal.
#[test]
fn an_unclosed_sibling_is_not_in_the_licensed_list() {
    let with_open_sibling = format!(
        "{}\n{}",
        CERTIFIED.trim_end(),
        r#"{"session":"s-karl-1","run":"r-later","sequence":"0","kind":"replay.opened","subsystem":"harness","payload":{"reader_elected":true}}"#,
    );
    let Gated::Produces { passes } = weaver_analysis::gate(&parse_record(&with_open_sibling))
    else {
        panic!("the certified null pass licenses the closed outcomes");
    };
    assert_eq!(passes.len(), 1, "the unclosed sibling is not produced");
    assert!(matches!(passes[0].outcome, Some(Outcome::Certified)));
}

/// **The null replay gates the rest**: a certified reader pass beside no
/// certified null pass licenses nothing, a readout from an uncertified
/// replay being a picture of an unknown run.
///
/// Perturbation: drop the reader distinction from the gate and the reader
/// pass licenses itself. Watched under exactly that removal.
#[test]
fn a_reader_pass_alone_licenses_nothing() {
    let reader_only = CERTIFIED.replace(
        r#""payload":{"reader_elected":false}"#,
        r#""payload":{"reader_elected":true}"#,
    );
    assert_ne!(reader_only, CERTIFIED, "the fixture moved");
    let Gated::Nothing { why } = weaver_analysis::gate(&parse_record(&reader_only)) else {
        panic!("a reader pass alone licenses nothing");
    };
    assert!(why.contains("no certified null pass"), "{why}");
}

/// **A pass that does not say whether a reader was elected is no null pass**, as
/// of 2026-12-31: absent, `null` or no boolean, the record does not show that
/// the replay ran bare.
///
/// Perturbation: take any opening that does not say `true` for the null pass,
/// and this fails.
#[test]
fn a_pass_that_does_not_say_is_no_null_pass() {
    for payload in [
        "{}",
        r#"{"reader_elected":null}"#,
        r#"{"reader_elected":"false"}"#,
        r#"{"reader_elected":0}"#,
    ] {
        let unsaid = CERTIFIED.replace(
            r#""payload":{"reader_elected":false}"#,
            &format!(r#""payload":{payload}"#),
        );
        assert_ne!(unsaid, CERTIFIED, "the fixture moved");
        let Gated::Nothing { why } = weaver_analysis::gate(&parse_record(&unsaid)) else {
            panic!("{payload} was the null pass");
        };
        assert!(why.contains("null pass"), "{why}");
    }
}
