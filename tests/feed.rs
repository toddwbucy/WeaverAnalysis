//! The watches of the feed's envelope, per `weaver-analysis-Spec` section 2
//! as of 2026-12-21: each rule of the check of a run's file, one test each.
//!
//! **Every run's file here is built, not caught.** Each is built from the
//! events of `tests/fixtures/serving-source.ndjson`, wrapped in feed lines the
//! builder below numbers and chains. Each line's `prev` is the sha256 of the
//! bytes the builder wrote for the line before it, so the chain these tests
//! hold is one computed over bytes, independently of `src/feed.rs`. A run's
//! file caught from a real service is sub-act F's.

use sha2::{Digest, Sha256};
use weaver_analysis::feed::{self, Break, Form, Kind, Refusal, Setting};

const RECORD: &str = include_str!("fixtures/serving-source.ndjson");
const ZEROS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The record's events, each the worker's line without its newline.
fn events() -> Vec<&'static str> {
    RECORD.lines().filter(|line| !line.is_empty()).collect()
}

/// One line to build: its body's name and body, with an optional `prev`
/// written in place of the computed one.
struct Line {
    name: &'static str,
    body: String,
    prev: Option<String>,
}

fn body(name: &'static str, body: impl Into<String>) -> Line {
    Line {
        name,
        body: body.into(),
        prev: None,
    }
}

fn run(setting: &str) -> Line {
    body(
        "run",
        format!(r#"{{"started":"2026-12-20T12:13:36Z","on_full":"{setting}","buffer":33554432}}"#),
    )
}

fn end(reason: &str) -> Line {
    body("end", format!(r#"{{"reason":"{reason}"}}"#))
}

fn event(line: &str) -> Line {
    body("event", line)
}

/// The feed lines, numbered from `from`, each chained to the bytes of the
/// line written before it, the first to `first_prev`.
fn build(from: u64, first_prev: &str, lines: Vec<Line>) -> Vec<String> {
    let mut prev = first_prev.to_owned();
    let mut written = Vec::new();
    for (offset, line) in lines.into_iter().enumerate() {
        let n = from + offset as u64;
        let stated = line.prev.unwrap_or(prev);
        let text = format!(
            r#"{{"n":{n},"prev":"{stated}","{}":{}}}"#,
            line.name, line.body
        );
        prev = sha(text.as_bytes());
        written.push(text);
    }
    written
}

/// A run's file: `run` under `mark_gap`, the record's events, `end` `closed`,
/// numbered from 2, after a feed's line 1.
fn whole() -> Vec<String> {
    let mut lines = vec![run("mark_gap")];
    lines.extend(events().into_iter().map(event));
    lines.push(end("closed"));
    build(2, &sha(b"line 1"), lines)
}

fn bytes(lines: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in lines {
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
    }
    out
}

fn read(lines: &[String]) -> (Vec<String>, feed::Report) {
    let copy = bytes(lines);
    let (events, report) = feed::read(&copy).expect("a run's file");
    (events.into_iter().map(str::to_owned).collect(), report)
}

/// Each break as `(position, line, kind name, sentence)`, for one assertion.
fn said(report: &feed::Report) -> Vec<(u64, Option<u64>, &'static str, String)> {
    report
        .breaks
        .iter()
        .map(|b: &Break| (b.position, b.line, b.name(), b.sentence()))
        .collect()
}

#[test]
fn the_first_line_of_either_form_decides_the_form() {
    let feed_line = &whole()[0];
    let event_line = events()[0];
    assert_eq!(feed::line_form(feed_line.as_bytes()), Some(Form::Feed));
    assert_eq!(feed::line_form(event_line.as_bytes()), Some(Form::Record));
    assert_eq!(feed::line_form(b"not json"), None);
    let junk_then_feed = format!("not json\n{{}}\n{feed_line}\n{event_line}\n");
    assert_eq!(feed::form_of(junk_then_feed.as_bytes()), Some(Form::Feed));
    let junk_then_record = format!("not json\n{event_line}\n{feed_line}\n");
    assert_eq!(
        feed::form_of(junk_then_record.as_bytes()),
        Some(Form::Record)
    );
    assert_eq!(feed::form_of(b"not json\n{}\n"), None);
    assert_eq!(feed::form_of(b""), None);
}

#[test]
fn a_whole_run_reads_with_no_break_and_reports_its_ends() {
    let lines = whole();
    let (_, report) = read(&lines);
    assert_eq!(said(&report), vec![]);
    assert_eq!(report.first, Some(2));
    assert_eq!(report.first_prev.as_deref(), Some(sha(b"line 1").as_str()));
    let last = lines.len() as u64 + 1;
    assert_eq!(report.last, Some(last));
    let end_hash = sha(lines.last().unwrap().as_bytes());
    assert_eq!(report.last_hash.as_deref(), Some(end_hash.as_str()));
    let end = report.end.expect("the run's end");
    assert_eq!(
        (end.line, end.hash, end.reason.as_str()),
        (last, end_hash, "closed")
    );
    let run = report.run.expect("the run's facts");
    assert_eq!(run.started, "2026-12-20T12:13:36Z");
    assert_eq!((run.on_full, run.buffer), (Setting::MarkGap, 33554432));
    assert_eq!(report.unknown, 0);
}

#[test]
fn the_chain_is_hashed_over_the_bytes_received() {
    // The record's events are spelled as the worker wrote them, members in
    // the envelope's order and not sorted, so a line parsed and written again
    // hashes otherwise than the bytes the builder chained.
    let event_line = events()[0];
    let reencoded =
        serde_json::to_string(&serde_json::from_str::<serde_json::Value>(event_line).unwrap())
            .unwrap();
    assert_ne!(
        reencoded, event_line,
        "the fixture's spelling survives a re-encoding"
    );
    let (_, report) = read(&whole());
    assert_eq!(said(&report), vec![]);
}

#[test]
fn each_event_crosses_byte_for_byte_and_in_order() {
    let (crossed, _) = read(&whole());
    assert_eq!(crossed, events());
}

#[test]
fn a_prev_that_does_not_follow_is_one_chain_break() {
    let mut lines = vec![run("mark_gap")];
    lines.extend(events().into_iter().map(event));
    lines[5].prev = Some("ab".repeat(32));
    lines.push(end("closed"));
    let built = build(2, ZEROS, lines);
    let (crossed, report) = read(&built);
    assert_eq!(
        said(&report),
        vec![(
            6,
            Some(7),
            "chain",
            "line 7 does not follow line 6: the chain breaks here".into()
        )]
    );
    assert_eq!(crossed, events(), "a chain break withholds no event");
}

#[test]
fn a_hole_is_one_skip_and_no_prev_is_judged_across_it() {
    let mut lines = whole();
    lines.drain(4..7);
    let (_, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            5,
            Some(6),
            "skip",
            "lines 6 to 8 are not in this copy".into()
        )]
    );
    let mut lines = whole();
    lines.remove(4);
    let (_, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(5, Some(6), "skip", "line 6 is not in this copy".into())]
    );
}

#[test]
fn a_second_copy_of_a_number_is_a_repeat_and_the_first_stands() {
    let mut lines = whole();
    let copy = lines[4].clone();
    lines.insert(5, copy);
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            6,
            Some(6),
            "repeat",
            "line 6 stands twice in this copy: the first stands".into()
        )]
    );
    assert_eq!(crossed, events(), "the repeat crosses once");

    // A second copy with other bytes: the line after is judged against the first.
    let mut lines = whole();
    let other = build(6, ZEROS, vec![event(events()[9])]).remove(0);
    lines.insert(5, other);
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            6,
            Some(6),
            "repeat",
            "line 6 stands twice in this copy: the first stands".into()
        )]
    );
    assert_eq!(crossed, events());
}

#[test]
fn a_number_out_of_its_place_is_an_order_break() {
    let mut lines = whole();
    lines.swap(4, 5);
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![
            (5, Some(6), "skip", "line 6 is not in this copy".into()),
            (
                6,
                Some(6),
                "order",
                "line 6 stands out of its place, after line 7".into()
            ),
        ]
    );
    let mut expected = events();
    expected.remove(3);
    assert_eq!(crossed, expected, "the line out of its place is not read");
}

#[test]
fn a_line_not_of_the_feed_shape_is_not_feed() {
    let lines = whole();
    let at = &lines[4];
    let tail = at.strip_prefix(r#"{"n":6,"prev":""#).unwrap();
    let (prev, rest) = tail.split_at(64);
    let variants: Vec<Vec<u8>> = vec![
        at.replacen(r#"{"n":6"#, r#"{"n": 6"#, 1).into_bytes(),
        at.replacen(r#"{"n":6"#, r#"{"n":06"#, 1).into_bytes(),
        at.replacen(r#"{"n":6"#, r#"{"n":0"#, 1).into_bytes(),
        at.replacen(r#"{"n":6"#, r#"{"n":-6"#, 1).into_bytes(),
        format!(r#"{{"n":6,"prev":"{}{rest}"#, prev.to_uppercase()).into_bytes(),
        format!(r#"{{"n":6,"prev":"{}{rest}"#, &prev[1..]).into_bytes(),
        format!(r#"{{"prev":"{prev}","n":6{}"#, &rest[1..]).into_bytes(),
        format!("{at} ").into_bytes(),
        format!("{at}\r").into_bytes(),
        format!(r#"{{"n":6,"prev":"{prev}","event":}}"#).into_bytes(),
        format!(r#"{{"n":6,"prev":"{prev}","":{{}}}}"#).into_bytes(),
        format!(r#"{{"n":6,"prev":"{prev}","ev\"ent":{{}}}}"#).into_bytes(),
        [at.as_bytes(), b"\xff"].concat(),
        events()[3].as_bytes().to_vec(),
        Vec::new(),
    ];
    for variant in variants {
        let mut copy = bytes(&lines[..4]);
        copy.extend_from_slice(&variant);
        copy.push(b'\n');
        copy.extend_from_slice(&bytes(&lines[4..]));
        let (crossed, report) = feed::read(&copy).unwrap();
        let shown = String::from_utf8_lossy(&variant).into_owned();
        assert_eq!(
            said(&report),
            vec![(
                5,
                None,
                "not_feed",
                "the copy's line at position 5 is not a feed line: it is not read".into()
            )],
            "{shown}"
        );
        assert_eq!(crossed, events(), "{shown}");
    }
}

#[test]
fn the_line_past_a_not_feed_line_is_judged_against_the_last_in_order() {
    let lines = whole();
    // Junk, then a repeat of the line before it: the repeat is said.
    let mut copy = lines[..5].to_vec();
    copy.push("junk".into());
    copy.push(lines[4].clone());
    copy.extend_from_slice(&lines[5..]);
    let (_, report) = read(&copy);
    let kinds: Vec<_> = report.breaks.iter().map(Break::name).collect();
    assert_eq!(kinds, vec!["not_feed", "repeat"]);
    // Junk in a line's place: the hole past it is said.
    let mut copy = lines.clone();
    copy[4] = "junk".into();
    let (_, report) = read(&copy);
    assert_eq!(
        said(&report),
        vec![
            (
                5,
                None,
                "not_feed",
                "the copy's line at position 5 is not a feed line: it is not read".into()
            ),
            (6, Some(6), "skip", "line 6 is not in this copy".into()),
        ]
    );
}

#[test]
fn a_gap_after_a_kept_line_is_said_by_the_setting_that_line_stood_under() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("mark_gap"),
            event(e[0]),
            body("gap", r#"{"lines":2,"bytes":100}"#),
            event(e[1]),
            body("on_full", r#""hold""#),
            event(e[2]),
            body("gap", r#"{"lines":1,"bytes":50}"#),
            end("closed"),
        ],
    );
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![
            (
                3,
                Some(4),
                "gap",
                "the agent dropped 2 lines (100 bytes) while its buffer was full".into()
            ),
            (
                7,
                Some(8),
                "gap",
                "the agent's service closed the run's intake, a flow line not taken within 10 \
                 seconds: 1 lines (50 bytes) read and not kept, and what the worker wrote after \
                 is lost"
                    .into()
            ),
        ]
    );
    assert_eq!(crossed, e[..3].to_vec());
    assert_eq!(report.on_full.len(), 1);
    assert_eq!(
        (
            report.on_full[0].position,
            report.on_full[0].line,
            report.on_full[0].setting
        ),
        (5, 6, Setting::Hold)
    );
}

#[test]
fn a_suffix_is_said_and_its_gap_names_no_setting() {
    let e = events();
    let lines = build(
        40,
        &sha(b"line 39"),
        vec![
            event(e[4]),
            body("gap", r#"{"lines":3,"bytes":12345}"#),
            event(e[5]),
            end("closed"),
        ],
    );
    let mut copy = vec!["junk".to_owned()];
    copy.extend(lines);
    let (crossed, report) = read(&copy);
    assert_eq!(
        said(&report),
        vec![
            (
                1,
                None,
                "not_feed",
                "the copy's line at position 1 is not a feed line: it is not read".into()
            ),
            (
                2,
                Some(40),
                "suffix",
                "the copy begins at line 40, not at its run's `run` line".into()
            ),
            (
                3,
                Some(41),
                "gap",
                "the agent's service did not carry 3 lines (12345 bytes); the setting in force \
                 is not in this copy"
                    .into()
            ),
        ]
    );
    assert_eq!(crossed, vec![e[4], e[5]]);
    assert_eq!(
        (report.first, report.first_prev),
        (Some(40), Some(sha(b"line 39")))
    );
    assert_eq!(report.run, None);
}

#[test]
fn a_malformed_line_is_said_with_its_digest() {
    let digest = "cd".repeat(32);
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            body(
                "malformed",
                format!(r#"{{"bytes":17000000,"sha256":"{digest}"}}"#),
            ),
            end("closed"),
        ],
    );
    let (_, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            2,
            Some(3),
            "malformed",
            format!(
                "line 3 was not carried: the agent's line was 17000000 bytes and not one JSON \
                 object, or past the bound; its digest is {digest}"
            )
        )]
    );
}

#[test]
fn a_last_line_with_no_newline_is_partial_and_never_parsed() {
    let lines = whole();
    let mut copy = bytes(&lines[..lines.len() - 1]);
    copy.extend_from_slice(lines.last().unwrap().as_bytes());
    let (_, report) = feed::read(&copy).unwrap();
    let at = lines.len() as u64;
    assert_eq!(
        said(&report),
        vec![(
            at,
            None,
            "partial",
            format!("the copy's last line, at position {at}, has no newline: it is not read")
        )]
    );
    assert_eq!(report.end, None, "a partial `end` ends nothing");

    // Cut inside a character: still partial, never not_feed.
    let built = build(
        2,
        ZEROS,
        vec![run("hold"), body("event", "{\"note\":\"caf\u{e9}\"}")],
    );
    // The line ends in the two bytes of the accent, then `"}}`: four bytes off
    // leave the first byte of the accent alone at the cut.
    let accented = &built[1];
    let mut copy = bytes(&built[..1]);
    copy.extend_from_slice(&accented.as_bytes()[..accented.len() - 4]);
    assert!(
        std::str::from_utf8(&copy).is_err(),
        "the cut falls inside the character"
    );
    let (crossed, report) = feed::read(&copy).unwrap();
    assert_eq!(
        report.breaks.iter().map(Break::name).collect::<Vec<_>>(),
        vec!["partial"]
    );
    assert!(crossed.is_empty());
}

#[test]
fn a_copy_without_its_end_says_so_by_absence_alone() {
    let mut lines = whole();
    lines.pop();
    let (crossed, report) = read(&lines);
    assert_eq!(said(&report), vec![]);
    assert_eq!(report.end, None);
    assert_eq!(crossed, events());
    assert_eq!(report.last, Some(lines.len() as u64 + 1));
}

#[test]
fn a_feed_s_own_file_refuses_as_holding_no_run() {
    let own = build(
        1,
        ZEROS,
        vec![
            body("feed", r#"{"agent":"a1","instance":"bc3268939b55f4ff"}"#),
            body("on_full", r#""hold""#),
        ],
    );
    assert_eq!(
        feed::read(&bytes(&own)).unwrap_err(),
        Refusal::FeedOwnFile { line: 1 }
    );
    let mut copy = vec!["junk".to_owned()];
    copy.extend(own);
    assert_eq!(
        feed::read(&bytes(&copy)).unwrap_err(),
        Refusal::FeedOwnFile { line: 1 }
    );
    assert_eq!(
        feed::read(b"{\"n\":junk\n").unwrap_err().to_string(),
        "the copy holds no feed line, so no run"
    );
}

#[test]
fn a_feed_line_inside_a_run_s_file_is_a_break() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            event(e[0]),
            body("feed", r#"{"agent":"a1","instance":"bc3268939b55f4ff"}"#),
            event(e[1]),
            end("closed"),
        ],
    );
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            3,
            Some(4),
            "feed_line",
            "line 4 opens a feed inside a run's file".into()
        )]
    );
    assert_eq!(crossed, vec![e[0], e[1]]);
}

#[test]
fn a_second_run_line_stops_the_reading() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            event(e[0]),
            event(e[1]),
            run("hold"),
            event(e[2]),
            body("gap", r#"{"lines":1,"bytes":1}"#),
            end("closed"),
        ],
    );
    let mut copy = lines.clone();
    copy.push("junk".into());
    let (crossed, report) = read(&copy);
    assert_eq!(
        said(&report),
        vec![(
            4,
            Some(5),
            "run_line",
            "line 5 opens another run: what follows is not read".into()
        )]
    );
    assert_eq!(crossed, vec![e[0], e[1]]);
    assert_eq!((report.end, report.last), (None, Some(4)));
}

#[test]
fn lines_after_the_end_are_one_break_and_reach_no_reader() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            event(e[0]),
            end("closed"),
            event(e[1]),
            run("hold"),
        ],
    );
    let mut copy = bytes(&lines);
    copy.extend_from_slice(b"junk\n");
    copy.extend_from_slice(lines[1].as_bytes());
    let (crossed, report) = feed::read(&copy).unwrap();
    assert_eq!(
        said(&report),
        vec![(
            4,
            Some(5),
            "after_end",
            "4 lines follow the run's `end` at line 4: they are not read".into()
        )]
    );
    assert_eq!(report.breaks[0].count(), Some(4));
    assert_eq!(crossed, vec![e[0]]);
    assert_eq!(report.end.map(|end| end.line), Some(4));
    assert_eq!(report.last, Some(4));
}

#[test]
fn a_body_that_does_not_parse_is_unparsed_and_keeps_its_place() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            body("event", r#"{"x":1}"#),
            body("event", r#"{"session":"s"}"#),
            body("event", "[1]"),
            body("gap", r#"{"lines":1}"#),
            body("malformed", "[17,\"cd\"]"),
            body("on_full", "5"),
            body("on_full", r#""drop""#),
            body("end", r#""closed""#),
            body("end", r#"{"why":"closed"}"#),
            event(e[0]),
            end("closed"),
        ],
    );
    let (crossed, report) = read(&lines);
    let expected: Vec<_> = [
        (3, "event"),
        (4, "event"),
        (5, "event"),
        (6, "gap"),
        (7, "malformed"),
        (8, "on_full"),
        (9, "on_full"),
        (10, "end"),
        (11, "end"),
    ]
    .into_iter()
    .map(|(n, name)| {
        (
            n - 1,
            Some(n),
            "unparsed",
            format!("line {n}'s {name} does not parse: it is not read"),
        )
    })
    .collect();
    assert_eq!(said(&report), expected);
    assert_eq!(
        crossed,
        vec![e[0]],
        "an unparsed event never falls to a silent skip, and never crosses"
    );
    assert_eq!(report.end.map(|end| end.line), Some(13));

    let lines = build(
        2,
        ZEROS,
        vec![
            body("run", r#"{"started":"t","on_full":"hold"}"#),
            event(e[0]),
        ],
    );
    let (_, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            1,
            Some(2),
            "unparsed",
            "line 2's run does not parse: it is not read".into()
        )]
    );
    assert_eq!(report.run, None);
}

#[test]
fn an_unknown_body_keeps_its_place_and_is_counted() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            event(e[0]),
            body("stats", r#"{"x":1}"#),
            event(e[1]),
            end("closed"),
        ],
    );
    let (crossed, report) = read(&lines);
    assert_eq!(said(&report), vec![]);
    assert_eq!(report.unknown, 1);
    assert_eq!(crossed, vec![e[0], e[1]]);
}

#[test]
fn an_unknown_end_reason_still_ends_the_run() {
    let lines = build(
        2,
        ZEROS,
        vec![run("hold"), end("vanished"), body("stats", "{}")],
    );
    let (_, report) = read(&lines);
    let end = report.end.clone().expect("the run's end");
    assert_eq!((end.line, end.reason.as_str()), (3, "vanished"));
    assert_eq!(
        report.unknown, 1,
        "the reason counts with the unknown bodies; the line after it is past the end"
    );
    assert_eq!(
        report.breaks.iter().map(|b| &b.kind).collect::<Vec<_>>(),
        vec![&Kind::AfterEnd { end: 3, count: 1 }]
    );
}

#[test]
fn a_line_holding_both_shapes_is_a_feed_line() {
    let both = br#"{"n":1,"session":"s","run":"r","sequence":"1","kind":"k"}"#;
    assert!(
        weaver_analysis::record::Event::parse(std::str::from_utf8(both).unwrap()).is_some(),
        "the line carries a top-level envelope"
    );
    assert_eq!(feed::line_form(both), Some(Form::Feed));
}

#[test]
fn another_run_numbered_from_the_start_is_one_run_line() {
    let e = events();
    let mut lines = build(
        2,
        ZEROS,
        vec![run("hold"), event(e[0]), event(e[1]), event(e[2])],
    );
    lines.extend(build(
        2,
        ZEROS,
        vec![run("mark_gap"), event(e[3]), end("closed")],
    ));
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![(
            5,
            Some(2),
            "run_line",
            "line 2 opens another run: what follows is not read".into()
        )]
    );
    assert_eq!(crossed, e[..3].to_vec());
}

#[test]
fn a_second_copy_of_a_line_out_of_its_place_is_a_repeat() {
    let mut lines = whole();
    lines.swap(4, 5);
    let copy = lines[5].clone();
    lines.insert(6, copy);
    let (_, report) = read(&lines);
    let kinds: Vec<_> = report.breaks.iter().map(Break::name).collect();
    assert_eq!(kinds, vec!["skip", "order", "repeat"]);
    assert_eq!(report.breaks[2].line, Some(6));
}

#[test]
fn an_on_full_that_does_not_parse_leaves_the_setting_not_in_the_copy() {
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            body("on_full", r#""drop""#),
            body("gap", r#"{"lines":1,"bytes":9}"#),
            // An event kept while the setting is not in the copy.
            event(events()[0]),
            body("gap", r#"{"lines":3,"bytes":7}"#),
            body("on_full", r#""mark_gap""#),
            body("gap", r#"{"lines":2,"bytes":8}"#),
        ],
    );
    let (_, report) = read(&lines);
    let sentences: Vec<_> = report.breaks.iter().map(Break::sentence).collect();
    assert_eq!(
        sentences,
        vec![
            "line 3's on_full does not parse: it is not read".to_owned(),
            "the agent's service did not carry 1 lines (9 bytes); the setting in force is not \
             in this copy"
                .to_owned(),
            "the agent's service did not carry 3 lines (7 bytes); the setting in force is not \
             in this copy"
                .to_owned(),
            "the agent dropped 2 lines (8 bytes) while its buffer was full".to_owned(),
        ]
    );
}

#[test]
fn an_unparsed_line_can_be_the_last_in_order() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![run("hold"), event(e[0]), body("event", r#"{"x":1}"#)],
    );
    let (_, report) = read(&lines);
    assert_eq!(
        report.breaks.iter().map(Break::name).collect::<Vec<_>>(),
        vec!["unparsed"]
    );
    let last_hash = sha(lines[2].as_bytes());
    assert_eq!(
        (report.last, report.last_hash.as_deref()),
        (Some(4), Some(last_hash.as_str()))
    );
}

#[test]
fn a_byte_identical_copy_of_the_run_line_is_a_repeat() {
    let lines = whole();
    let mut copy = lines[..4].to_vec();
    copy.push(lines[0].clone());
    copy.extend_from_slice(&lines[4..]);
    let (crossed, report) = read(&copy);
    assert_eq!(
        said(&report),
        vec![(
            5,
            Some(2),
            "repeat",
            "line 2 stands twice in this copy: the first stands".into()
        )]
    );
    assert_eq!(
        crossed,
        events(),
        "the run is read past its repeated `run` line"
    );
    assert!(report.end.is_some());
}

#[test]
fn an_unknown_body_that_is_not_one_json_value_is_unparsed() {
    let e = events();
    let lines = build(
        2,
        ZEROS,
        vec![
            run("hold"),
            body("stats", "not json"),
            body("stats", r#"1,"event":{"x":1}"#),
            body("stats", r#"{"x":1}"#),
            event(e[0]),
            end("closed"),
        ],
    );
    let (crossed, report) = read(&lines);
    assert_eq!(
        said(&report),
        vec![
            (
                2,
                Some(3),
                "unparsed",
                "line 3's stats does not parse: it is not read".into()
            ),
            (
                3,
                Some(4),
                "unparsed",
                "line 4's stats does not parse: it is not read".into()
            ),
        ]
    );
    assert_eq!(report.unknown, 1);
    assert_eq!(crossed, vec![e[0]]);
}

#[test]
fn a_name_holding_a_backslash_is_not_a_feed_line() {
    let lines = whole();
    let prev = sha(lines[3].as_bytes());
    let mut copy = bytes(&lines[..4]);
    copy.extend_from_slice(format!(r#"{{"n":6,"prev":"{prev}","a\":{{}}}}"#).as_bytes());
    copy.push(b'\n');
    copy.extend_from_slice(&bytes(&lines[4..]));
    let (_, report) = feed::read(&copy).unwrap();
    assert_eq!(
        report.breaks.iter().map(Break::name).collect::<Vec<_>>(),
        vec!["not_feed"]
    );
    assert_eq!(report.unknown, 0);
}

#[test]
fn what_the_checker_keeps_is_bounded_by_the_breaks() {
    let e = events()[0];
    let mut lines = vec![run("hold")];
    lines.extend((0..20_000).map(|_| event(e)));
    let mut lines = build(2, ZEROS, lines);
    let mut checker = feed::Checker::new();
    for line in &lines {
        checker.push(format!("{line}\n").as_bytes()).unwrap();
    }
    assert_eq!(checker.kept(), 0, "a clean copy keeps no number");
    assert_eq!(checker.finish().unwrap().last, Some(20_002));

    // A hole, and a number from inside it that came out of its place, twice:
    // one hole and one number kept.
    let late = lines.remove(100);
    lines.drain(100..110);
    lines.insert(500, late.clone());
    lines.insert(501, late);
    let mut checker = feed::Checker::new();
    for line in &lines {
        checker.push(format!("{line}\n").as_bytes()).unwrap();
    }
    assert_eq!(checker.kept(), 2);
    let report = checker.finish().unwrap();
    let kinds: Vec<_> = report.breaks.iter().map(Break::name).collect();
    assert_eq!(kinds, vec!["skip", "order", "repeat"]);
}

#[test]
fn an_empty_push_is_no_line() {
    let lines = whole();
    let mut checker = feed::Checker::new();
    for line in &lines {
        checker.push(b"").unwrap();
        checker.push(format!("{line}\n").as_bytes()).unwrap();
    }
    checker.push(b"").unwrap();
    let report = checker.finish().unwrap();
    assert_eq!(said(&report), vec![]);
    assert!(report.end.is_some());
}

#[test]
fn an_event_naming_a_second_run_is_said_once_per_run_and_read_on() {
    let events = events();
    let other = |line: &str| {
        let mut value: serde_json::Value = serde_json::from_str(line).unwrap();
        value["run"] = "r-other".into();
        value.to_string()
    };
    let (second, third) = (other(events[1]), other(events[2]));
    let mut lines = vec![run("mark_gap"), event(events[0])];
    lines.push(body("event", second.clone()));
    lines.push(body("event", third.clone()));
    lines.push(end("closed"));
    let (read, report) = read(&build(2, &sha(b"line 1"), lines));
    assert_eq!(
        read,
        vec![events[0].to_owned(), second, third],
        "each event is read on"
    );
    let first_run: serde_json::Value = serde_json::from_str(events[0]).unwrap();
    assert_eq!(
        said(&report),
        vec![(
            3,
            Some(4),
            "second_run",
            format!(
                "line 4's event names the run r-other, not {}: a run's file holds one run, so \
                 no run of this file is whole",
                first_run["run"].as_str().unwrap()
            )
        )]
    );
}

#[test]
fn a_line_opening_on_whitespace_is_neither_form() {
    let event_line = format!(" {}", events()[0]);
    let feed_line = format!(" {}", whole()[0]);
    assert_eq!(feed::line_form(event_line.as_bytes()), None);
    assert_eq!(feed::line_form(feed_line.as_bytes()), None);
}

/// **A gap is said by the setting its drop happened under**, per
/// `weaver-web-Spec` section 7.11 as of 2026-12-21: `mark_gap` wherever it
/// stood since the last kept worker line, `hold` otherwise.
#[test]
fn a_gap_is_said_by_the_setting_its_drop_happened_under() {
    let events = events();
    let sentences = |lines: Vec<Line>| -> Vec<String> {
        let (_, report) = read(&build(2, ZEROS, lines));
        report
            .breaks
            .iter()
            .filter(|b| b.name() == "gap")
            .map(Break::sentence)
            .collect()
    };
    let dropped = "the agent dropped 1 lines (9 bytes) while its buffer was full";
    let held = "the agent's service closed the run's intake, a flow line not taken within 10 \
                seconds: 1 lines (9 bytes) read and not kept, and what the worker wrote after \
                is lost";
    // The count pending from `mark_gap`, written after an `on_full` naming
    // `hold`: the drop happened under `mark_gap`.
    assert_eq!(
        sentences(vec![
            run("mark_gap"),
            event(events[0]),
            body("on_full", r#""hold""#),
            body("gap", r#"{"lines":1,"bytes":9}"#),
        ]),
        vec![dropped]
    );
    // An event kept under `hold` closes the window `mark_gap` stood in.
    assert_eq!(
        sentences(vec![
            run("mark_gap"),
            body("on_full", r#""hold""#),
            event(events[0]),
            body("gap", r#"{"lines":1,"bytes":9}"#),
        ]),
        vec![held]
    );
    // `mark_gap` named and left again since the last kept line still stood.
    assert_eq!(
        sentences(vec![
            run("hold"),
            event(events[0]),
            body("on_full", r#""mark_gap""#),
            body("on_full", r#""hold""#),
            body("gap", r#"{"lines":1,"bytes":9}"#),
        ]),
        vec![dropped]
    );
}

/// **A skip leaves the setting out of the copy** (`weaver-analysis-Spec`
/// section 2): the line it names may have held an `on_full` or a kept line.
#[test]
fn a_skip_leaves_the_setting_and_its_window_out_of_the_copy() {
    let events = events();
    let sentences = |lines: Vec<Line>, hidden: usize| -> Vec<String> {
        let mut lines = build(2, ZEROS, lines);
        lines.remove(hidden);
        let (_, report) = read(&lines);
        assert!(
            report.breaks.iter().any(|b| b.name() == "skip"),
            "the hidden line is a skip"
        );
        report
            .breaks
            .iter()
            .filter(|b| b.name() == "gap")
            .map(Break::sentence)
            .collect()
    };
    let dropped = "the agent dropped 1 lines (9 bytes) while its buffer was full";
    let unknown = "the agent's service did not carry 1 lines (9 bytes); the setting in force is \
                   not in this copy";
    let gap = || body("gap", r#"{"lines":1,"bytes":9}"#);
    // A hidden `on_full` naming `mark_gap`: no `hold` is said.
    assert_eq!(
        sentences(
            vec![
                run("hold"),
                event(events[0]),
                body("on_full", r#""mark_gap""#),
                gap()
            ],
            2
        ),
        vec![unknown]
    );
    // A hidden kept line under `hold` may close the window `mark_gap` stood
    // in: no `mark_gap` drop is said.
    assert_eq!(
        sentences(
            vec![
                run("mark_gap"),
                event(events[0]),
                body("on_full", r#""hold""#),
                event(events[1]),
                gap()
            ],
            3
        ),
        vec![unknown]
    );
    // A line kept after the hole, under no setting the copy holds.
    assert_eq!(
        sentences(
            vec![
                run("hold"),
                event(events[0]),
                event(events[1]),
                event(events[2]),
                gap()
            ],
            2
        ),
        vec![unknown]
    );
    // An `on_full` in the copy after the hole names the setting again.
    assert_eq!(
        sentences(
            vec![
                run("hold"),
                event(events[0]),
                event(events[1]),
                body("on_full", r#""mark_gap""#),
                gap()
            ],
            2
        ),
        vec![dropped]
    );
}
