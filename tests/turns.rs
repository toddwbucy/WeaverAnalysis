//! conforms: analysis-wind-down-turn-is-counted-apart
//!
//! Whose turn each turn is, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-24. Every record here is built in the test, in the shapes
//! `weaver-trace-Spec` section 3 gives, and none is a real run's.

use std::process::{Command, Output};

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "weaver-analysis-turns-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        Self(dir)
    }

    fn verb(&self, verb: &str, text: &str) -> Output {
        let path = self.0.join(format!("{verb}.ndjson"));
        std::fs::write(&path, text).expect("the record writes");
        let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args([verb, path.to_str().unwrap()])
            .output()
            .expect("runs");
        assert!(
            out.status.success(),
            "{verb}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn lines(&self, verb: &str, text: &str) -> Vec<serde_json::Value> {
        String::from_utf8(self.verb(verb, text).stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /// `turns`, `loop_turns`, `wind_down_turns` and `unsettled_turns`.
    fn counts(&self, text: &str) -> [Option<u64>; 4] {
        let entry = &self.lines("runs", text)[0];
        ["turns", "loop_turns", "wind_down_turns", "unsettled_turns"]
            .map(|member| entry.get(member).map(|v| v.as_u64().unwrap()))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

type Line = (Option<&'static str>, &'static str, &'static str);

const STARTED: &str = r#"{"request":"q"}"#;
const USER: &str = r#"{"role":"user","content":[{"type":"text","text":"q"}]}"#;
const OUTPUT: &str = r#"{"emission":"a","finish":"completed","resident":9,"capacity":64}"#;
const MEASURED: &str = r#"{"input_tokens":[1],"output_tokens":[2],"entropies":[0.5]}"#;
const SAID: &str = r#"{"role":"assistant","content":[{"type":"text","text":"a"}]}"#;
const ASK: &str = r#"{"ask":"decode","tag":0,"arguments":{},"value":{}}"#;
const REPLIED: &str = r#"{"close":"clean","reply":{"decode":1}}"#;
const NO_REPLY: &str = r#"{"close":"clean","reply":null}"#;
const CUT: &str = r#"{"close":"stopped","reason":"unload","cause":{"uid":7}}"#;

/// One decode's records in `turn`, as the harness authors them.
fn decode(turn: &'static str) -> Vec<Line> {
    [
        ("message.user", USER),
        ("model.request", "{}"),
        ("model.output", OUTPUT),
        ("model.measurement", MEASURED),
        ("message.assistant", SAID),
    ]
    .map(|(kind, payload)| (Some(turn), kind, payload))
    .to_vec()
}

/// A turn of `inside` between its start and `close`.
fn turn(name: &'static str, inside: Vec<Line>, close: &'static str) -> Vec<Line> {
    let mut lines = vec![(Some(name), "turn.started", STARTED)];
    lines.extend(inside);
    lines.push((Some(name), "turn.closed", close));
    lines
}

/// A loop's turn: a decode, then the `loop.ask` that asked for it.
fn looped(name: &'static str, close: &'static str) -> Vec<Line> {
    let mut inside = decode(name);
    inside.push((Some(name), "loop.ask", ASK));
    turn(name, inside, close)
}

/// The harness's own turn: the same decode, asked by no loop.
fn wind_down(name: &'static str, close: &'static str) -> Vec<Line> {
    turn(name, decode(name), close)
}

fn run(turns: &[Vec<Line>], end: &[Line]) -> Vec<Line> {
    let mut lines = vec![(None, "load", "{}")];
    lines.extend(turns.iter().flatten().copied());
    lines.extend(end);
    lines
}

const UNLOAD: Line = (None, "unload", "{}");

/// The record's text, each line numbered in order from 0.
fn text(lines: &[Line]) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(sequence, (turn, kind, payload))| {
            let turn = turn.map_or(String::new(), |t| format!(r#""turn":"{t}","#));
            format!(
                "{{\"session\":\"s\",\"run\":\"r\",{turn}\"sequence\":\"{sequence}\",\"kind\":\"{kind}\",\"payload\":{payload}}}\n"
            )
        })
        .collect()
}

/// **The wind-down is counted apart, and each reading says so**: `runs`
/// beside its total, `transcript` on each line of the turn, `signals` on the
/// turn's entry. The generations keep their count and their index, since the
/// transcript joins the series on it.
///
/// Perturbation: count the wind-down with the loop's turns, drop the member
/// from the transcript's lines, or drop it from the summary's entries, and
/// this fails. Each watched.
#[test]
fn the_wind_down_is_counted_apart_and_each_reading_says_so() {
    let scratch = Scratch::new("apart");
    let record = text(&run(
        &[
            looped("t-1", REPLIED),
            looped("t-2", REPLIED),
            wind_down("t-3", NO_REPLY),
        ],
        &[UNLOAD],
    ));
    assert_eq!(
        scratch.counts(&record),
        [Some(3), Some(2), Some(1), Some(0)]
    );
    let entry = &scratch.lines("runs", &record)[0];
    assert_eq!(entry["generations"], 3, "each entry signals writes");

    let lines = scratch.lines("transcript", &record);
    assert_eq!(lines.len(), 15, "five lines a turn");
    for line in &lines {
        let want = (line["turn"] == "t-3").then_some("wind_down");
        assert_eq!(
            line.get("turn_kind").and_then(|v| v.as_str()),
            want,
            "{line}"
        );
    }

    let summary = &scratch.lines("signals", &record)[0];
    let kinds: Vec<Option<&str>> = summary["generations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.get("turn_kind").and_then(|v| v.as_str()))
        .collect();
    assert_eq!(kinds, [None, None, Some("wind_down")]);
}

/// **A null reply is not the mark**: a loop that ended its pass with no reply
/// closes with one too, and its turn is a loop's, with a decode and its
/// `loop.ask` or with no ask made at all. **A turn a forced unload cut is the
/// loop's**, its `loop.ask` standing.
///
/// Perturbation: take a null `reply` alone as the wind-down's and this fails,
/// and so it does where a turn with no message is not read as a loop's. Each
/// watched.
#[test]
fn a_loop_that_ended_with_no_reply_is_a_loops_turn() {
    let scratch = Scratch::new("no-reply");
    for last in [
        looped("t-2", NO_REPLY),
        turn("t-2", vec![], NO_REPLY),
        turn("t-2", vec![(Some("t-2"), "loop.ask", ASK)], NO_REPLY),
        looped("t-2", CUT),
    ] {
        let record = text(&run(&[looped("t-1", REPLIED), last], &[UNLOAD]));
        assert_eq!(
            scratch.counts(&record),
            [Some(2), Some(2), Some(0), Some(0)],
            "{record}"
        );
    }
}

/// **A turn its loop's limit stopped is a loop's**, by the reason alone where
/// the copy lost the asks: no wind-down asks through a loop, so none closes
/// with it.
///
/// Perturbation: take `capped` for a close a wind-down writes and this fails.
#[test]
fn a_turn_stopped_at_its_loop_s_limit_is_a_loops() {
    const CAPPED: &str = r#"{"close":"stopped","reason":"capped"}"#;
    let scratch = Scratch::new("capped");
    for last in [looped("t-2", CAPPED), wind_down("t-2", CAPPED)] {
        let record = text(&run(&[looped("t-1", REPLIED), last], &[UNLOAD]));
        assert_eq!(
            scratch.counts(&record),
            [Some(2), Some(2), Some(0), Some(0)],
            "{record}"
        );
    }
}

/// **A wind-down that was cut or failed is still the wind-down**, by the ask
/// it does not hold, and so is one whose run holds no `unload`, the worker
/// having died after it.
///
/// Perturbation: take only a null `reply` and this fails on each stopped
/// close. Watched under exactly that change.
#[test]
fn a_wind_down_cut_or_failed_is_still_apart() {
    let scratch = Scratch::new("cut");
    let failed = |close| turn("t-2", vec![(Some("t-2"), "message.user", USER)], close);
    for (last, end) in [
        (wind_down("t-2", CUT), vec![UNLOAD]),
        (
            failed(r#"{"close":"stopped","reason":"fault"}"#),
            vec![UNLOAD],
        ),
        (
            failed(r#"{"close":"stopped","reason":"refused"}"#),
            vec![UNLOAD],
        ),
        (wind_down("t-2", NO_REPLY), vec![]),
    ] {
        let record = text(&run(&[looped("t-1", REPLIED), last], &end));
        assert_eq!(
            scratch.counts(&record),
            [Some(2), Some(1), Some(1), Some(0)],
            "{record}"
        );
    }
}

/// **What the record does not settle is said to be unsettled and never
/// guessed**: a last turn whose lines have a hole where its `loop.ask` may
/// have stood, one with no close, one closed before the record wrote
/// `reply`, one stopped by an unload in a run that holds no `loop.ask`, and
/// one in the wind-down's shape that another turn follows.
///
/// Perturbation: drop the check for a hole, the witness a stopped close asks
/// for, or the check that no turn follows, and this fails; read an unsettled
/// turn as a loop's, and it fails on the first four. Each watched.
#[test]
fn a_turn_the_record_does_not_settle_is_said_unsettled() {
    let scratch = Scratch::new("unsettled");
    let whole = text(&run(
        &[looped("t-1", REPLIED), looped("t-2", NO_REPLY)],
        &[UNLOAD],
    ));
    // The last `loop.ask` taken out, its sequence with it.
    let mut lines: Vec<&str> = whole.lines().collect();
    let ask = lines
        .iter()
        .rposition(|line| line.contains(r#""kind":"loop.ask""#))
        .expect("an ask stands");
    lines.remove(ask);
    let holed = lines.join("\n") + "\n";
    let mut open = wind_down("t-2", NO_REPLY);
    open.pop();
    for (record, looped_turns) in [
        (holed, 1),
        (text(&run(&[looped("t-1", REPLIED), open], &[])), 1),
        (
            text(&run(
                &[
                    looped("t-1", REPLIED),
                    wind_down("t-2", r#"{"close":"clean"}"#),
                ],
                &[UNLOAD],
            )),
            1,
        ),
        (text(&run(&[wind_down("t-1", CUT)], &[UNLOAD])), 0),
        (
            text(&run(
                &[wind_down("t-1", NO_REPLY), looped("t-2", REPLIED)],
                &[UNLOAD],
            )),
            1,
        ),
    ] {
        assert_eq!(
            scratch.counts(&record),
            [Some(looped_turns + 1), Some(looped_turns), Some(0), Some(1)],
            "{record}"
        );
        let marked = scratch
            .lines("transcript", &record)
            .iter()
            .filter(|line| line.get("turn_kind").is_some_and(|k| k == "unsettled"))
            .count();
        assert!(marked > 0, "the transcript says it too: {record}");
    }
}

/// **A close is read as the strings it holds, and not as their spelling**:
/// `close` and `reason` written with an escape, as JSON allows of any
/// character, read as the same words written plain. A wind-down closed
/// `clean` with a null `reply`, and one cut by the unload or failed, are
/// still the wind-down's, and a close that names a reply, or a reason that
/// is none of the wind-down's three, is still a loop's. **A member that is
/// no string keeps the reading it had**: a `close` that is a number says
/// nothing, so the turn is unsettled, and a `reason` that is one is no
/// wind-down's, so the turn is a loop's.
///
/// Perturbations: match the members as raw JSON text, as the reading did
/// until 2026-12-24, and the first five fail, each escaped `close`
/// unsettled and each escaped reason beside a plain `stopped` a loop's;
/// read a `reason` that is no string as none and the last is unsettled.
/// Each watched.
#[test]
fn a_close_is_read_as_the_string_it_is() {
    let scratch = Scratch::new("escaped");
    let whose = |close| {
        let record = text(&run(
            &[looped("t-1", REPLIED), wind_down("t-2", close)],
            &[UNLOAD],
        ));
        match scratch.counts(&record).map(Option::unwrap) {
            [2, 1, 1, 0] => "wind_down",
            [2, 2, 0, 0] => "loop",
            [2, 1, 0, 1] => "unsettled",
            other => panic!("{close}: {other:?}"),
        }
    };
    assert_eq!(
        [
            r#"{"close":"cl\u0065an","reply":null}"#,
            r#"{"close":"st\u006fpped","reason":"\u0075nload"}"#,
            r#"{"close":"stopped","reason":"f\u0061ult"}"#,
            r#"{"close":"stopped","reason":"refuse\u0064"}"#,
            r#"{"close":"\u0063lean","reply":{"decode":1}}"#,
            r#"{"close":"stopped","reason":"\u0073top"}"#,
            r#"{"close":5,"reply":null}"#,
            r#"{"close":"stopped","reason":5}"#,
        ]
        .map(whose),
        [
            "wind_down",
            "wind_down",
            "wind_down",
            "wind_down",
            "loop",
            "loop",
            "unsettled",
            "loop",
        ]
    );
}

/// The lines given, those of `kinds` written with no `turn`.
fn unturned(lines: Vec<Line>, kinds: &[&str]) -> Vec<Line> {
    lines
        .into_iter()
        .map(|(turn, kind, payload)| (turn.filter(|_| !kinds.contains(&kind)), kind, payload))
        .collect()
}

/// **A line that names no turn and lands in an open bracket is the open
/// turn's**, for each kind whose absence the rule reads:
/// - a loop's last turn whose `loop.ask` names no turn is still the loop's;
/// - a wind-down whose message and output name no turn is still apart;
/// - a `loop.ask` with no turn is still the run's witness for a stopped
///   close, in a bracket or outside one.
///
/// **Outside any bracket such a line names no turn**: a `loop.ask` after the
/// wind-down's close does not make it a loop's.
///
/// **A bracket takes such a line only while the record says it is open and
/// whole**:
/// - past a missing line the turn's own close may be what was lost, so a
///   `loop.ask` with no turn after the hole does not make the turn a loop's,
///   and it stays unsettled;
/// - a close that names no turn ends the open bracket's reach, so a
///   `loop.ask` with no turn after it is not the turn's either.
///
/// Perturbations: pass over a line that names no turn and this fails on the
/// first; count only a `loop.ask` for the open bracket and it fails on the
/// second; note the run's `loop.ask` only where one names a turn and it
/// fails on the third and the fourth; count a line with no turn for the
/// run's last turn, its bracket closed, and it fails on the fifth; give such
/// a line to a bracket that is not whole and it fails on the sixth; leave
/// the bracket open past a close that names no turn and it fails on the
/// last. Each watched.
#[test]
fn a_line_that_names_no_turn_counts_for_the_open_bracket() {
    let scratch = Scratch::new("no-turn");
    let asks = ["loop.ask"];
    let stray: Line = (None, "loop.ask", ASK);
    let closed_then_asked = run(
        &[looped("t-1", REPLIED), wind_down("t-2", NO_REPLY)],
        &[stray, UNLOAD],
    );
    // The last turn's close lost, and a `loop.ask` with no turn after the
    // hole: the turn holds a message and no close.
    let whole = text(&run(
        &[looped("t-1", REPLIED), wind_down("t-2", NO_REPLY)],
        &[stray, UNLOAD],
    ));
    let mut lines: Vec<&str> = whole.lines().collect();
    let close = lines
        .iter()
        .rposition(|line| line.contains(r#""kind":"turn.closed""#))
        .expect("a close stands");
    lines.remove(close);
    let holed = lines.join("\n") + "\n";
    assert_eq!(
        scratch.counts(&holed),
        [Some(2), Some(1), Some(0), Some(1)],
        "{holed}"
    );
    // The last turn's close names no turn, and a `loop.ask` with no turn
    // follows it.
    let unnamed_close = text(&run(
        &[
            looped("t-1", REPLIED),
            unturned(wind_down("t-2", NO_REPLY), &["turn.closed"]),
        ],
        &[stray, UNLOAD],
    ));
    assert_eq!(
        scratch.counts(&unnamed_close),
        [Some(2), Some(1), Some(0), Some(1)],
        "{unnamed_close}"
    );
    for (lines, want) in [
        (
            run(
                &[
                    looped("t-1", REPLIED),
                    unturned(looped("t-2", NO_REPLY), &asks),
                ],
                &[UNLOAD],
            ),
            [Some(2), Some(2), Some(0), Some(0)],
        ),
        (
            run(
                &[
                    looped("t-1", REPLIED),
                    unturned(
                        wind_down("t-2", NO_REPLY),
                        &["message.user", "model.output"],
                    ),
                ],
                &[UNLOAD],
            ),
            [Some(2), Some(1), Some(1), Some(0)],
        ),
        (
            run(
                &[
                    unturned(looped("t-1", REPLIED), &asks),
                    wind_down("t-2", CUT),
                ],
                &[UNLOAD],
            ),
            [Some(2), Some(1), Some(1), Some(0)],
        ),
        (
            {
                let mut lines = run(&[wind_down("t-1", CUT)], &[UNLOAD]);
                lines.insert(1, stray);
                lines
            },
            [Some(1), Some(0), Some(1), Some(0)],
        ),
        (closed_then_asked, [Some(2), Some(1), Some(1), Some(0)]),
    ] {
        let record = text(&lines);
        assert_eq!(scratch.counts(&record), want, "{record}");
    }
}

/// **A start that names a source or a loop is a loop's**, whatever its turn
/// lacks, since the harness's own turn names neither (`weaver-trace-Spec`
/// section 3). **A replay's turns are another run's**, so none is sorted and
/// the three counts are absent.
///
/// Perturbation: do not read the two members, or sort a replay's turns, and
/// this fails. Each watched.
#[test]
fn a_named_source_settles_a_turn_and_a_replay_sorts_none() {
    let scratch = Scratch::new("named");
    let mut open = wind_down("t-1", NO_REPLY);
    open.pop();
    open[0].2 = r#"{"request":"q","source":{"dialer":7},"loop":"l","conversation":null}"#;
    let record = text(&run(&[open], &[]));
    assert_eq!(
        scratch.counts(&record),
        [Some(1), Some(1), Some(0), Some(0)]
    );

    let mut replay = run(&[wind_down("t-1", NO_REPLY)], &[]);
    replay[0].1 = "replay.opened";
    assert_eq!(scratch.counts(&text(&replay)), [Some(1), None, None, None]);
}

/// **A turn that names the request it was opened by is a person's**, on its
/// start or on its close, whatever else of it is missing. One that names none
/// is judged as before, since an older record names none on any turn.
///
/// Perturbation: read the member on the start alone or on the close alone, or
/// take a `null` for a name, and this fails.
#[test]
fn a_turn_that_names_its_request_is_settled() {
    let scratch = Scratch::new("request");
    const STARTED_BY: &str = r#"{"request":"q","exchange":{"opener":"gate","ordinal":5}}"#;
    const CLOSED_BY: &str =
        r#"{"close":"stopped","reason":"fault","exchange":{"opener":"gate","ordinal":5}}"#;
    let counts = |lines: Vec<Line>, lost: Option<usize>| {
        let whole = text(&run(&[lines], &[]));
        let mut lines: Vec<&str> = whole.lines().collect();
        if let Some(lost) = lost {
            lines.remove(lost);
        }
        scratch.counts(&(lines.join("\n") + "\n"))
    };
    let person = [Some(1), Some(1), Some(0), Some(0)];
    let unsettled = [Some(1), Some(0), Some(0), Some(1)];
    let open = |started| {
        let mut lines = wind_down("t-1", NO_REPLY);
        lines.pop();
        lines[0].2 = started;
        lines
    };
    assert_eq!(counts(open(STARTED_BY), None), person);
    assert_eq!(counts(open(STARTED), None), unsettled);
    assert_eq!(
        counts(open(r#"{"request":"q","exchange":null}"#), None),
        unsettled
    );
    // The start is lost, or a line inside, and the close still names it.
    for lost in [1, 2] {
        assert_eq!(counts(wind_down("t-1", CLOSED_BY), Some(lost)), person);
        assert_eq!(counts(wind_down("t-1", CUT), Some(lost)), unsettled);
    }
    // The wind-down names none, and is told by its shape as before.
    let record = text(&run(
        &[looped("t-1", REPLIED), wind_down("t-2", NO_REPLY)],
        &[UNLOAD],
    ));
    assert_eq!(
        scratch.counts(&record),
        [Some(2), Some(1), Some(1), Some(0)]
    );
}
