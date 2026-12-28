//! conforms: analysis-a-line-not-read-is-said
//!
//! The lines of a record that a verb's reader does not read, per
//! `weaver-analysis-Spec` section 2 as of 2026-12-26: a verb that compares
//! refuses on one, and every other verb goes on and says how many it passed
//! over. Every record here is built in the test, and none is a real run's.

use std::process::{Command, Output};

use sha2::{Digest, Sha256};

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "weaver-analysis-unread-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        Self(dir)
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, bytes).expect("the record writes");
        path.to_str().unwrap().to_owned()
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .output()
        .expect("runs")
}

fn said(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

/// The `passed_over` list of what a verb said, or nothing where it said none.
fn passed_over(out: &Output) -> Option<serde_json::Value> {
    said(out).lines().find_map(|line| {
        let mut line: serde_json::Value = serde_json::from_str(line).ok()?;
        line.get_mut("passed_over").map(serde_json::Value::take)
    })
}

/// One event line of a run, `more` standing in its envelope.
fn line(run: &str, sequence: u64, turn: &str, kind: &str, more: &str, payload: &str) -> String {
    let turn = match turn {
        "" => String::new(),
        turn => format!(r#""turn":{turn},"#),
    };
    format!(
        r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}",{more}"payload":{payload}}}"#
    ) + "\n"
}

/// One turn of a run: what was asked and what was measured, over lines
/// `from` and the next.
fn turn(run: &str, turn: &str, from: u64, more: &str) -> String {
    line(
        run,
        from,
        turn,
        "model.request",
        more,
        r#"{"rendered":"p","sampling":{"seed":"7"}}"#,
    ) + &line(
        run,
        from + 1,
        turn,
        "model.measurement",
        more,
        r#"{"weights_hash":"w","entropies":[0.5,0.25],"output_tokens":[3,4]}"#,
    )
}

/// A `load` a preload takes: it says what of the run was elected.
const LOAD: &str = r#"{"composer":{"binary":"w"},"declaration":"d","state_member":true,"schema":{"version":1},"tee":{"all_kinds":false,"keys":[{"kind":"message.user","paths":["role","content"]}]}}"#;

fn load(run: &str) -> String {
    line(run, 1, "", "load", "", LOAD)
}

fn unload(run: &str) -> String {
    line(run, 9, "", "unload", "", "{}")
}

/// A run of one turn, with `added` before its `unload`.
fn run(name: &str, added: &str) -> String {
    load(name) + &turn(name, r#""t-1""#, 2, "") + added + &unload(name)
}

/// A run's file of `bodies`, each an event, its chain holding.
fn feed(bodies: &str) -> String {
    let mut text = String::new();
    let mut prev = "0".repeat(64);
    let run = r#""run":{"started":"2026-12-26T00:00:00.000Z","on_full":"hold","buffer":1}"#;
    let events = bodies.lines().map(|body| format!(r#""event":{body}"#));
    let end = r#""end":{"reason":"closed"}"#;
    let all = [run.to_owned()]
        .into_iter()
        .chain(events)
        .chain([end.to_owned()]);
    for (n, body) in (1..).zip(all) {
        let line = format!(r#"{{"n":{n},"prev":"{prev}",{body}}}"#);
        prev = Sha256::digest(line.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// **A run that holds a turn the other does not is never `identical` to it**,
/// however the lines of that turn are spelled. Until 2026-12-26 each of the
/// last four was: the lines did not read, and `compare-runs` compared what
/// was left. Where the lines read, the pair is refused by the generations
/// the runs hold, and where they do not
/// the verb refuses naming the record and the first of the lines.
///
/// Perturbation: refuse on no line in `compare-runs` and the last three
/// answer `identical`; flatten the envelope again and the second refuses.
#[test]
fn a_turn_that_does_not_read_is_never_a_match() {
    let scratch = Scratch::new("match");
    let plain = scratch.write("plain.ndjson", run("a", ""));
    let same = scratch.write("same.ndjson", run("b", ""));
    let out = verb(&["compare-runs", &plain, &same]);
    let verdict = String::from_utf8(out.stdout).unwrap();
    assert!(verdict.contains(r#""verdict":"identical""#), "{verdict}");
    for (name, added, refused) in [
        ("read", turn("b", r#""t-2""#, 4, ""), false),
        // A member no verb reads, holding a number no f64 holds.
        (
            "wall",
            turn("b", r#""t-2""#, 4, r#""wall_ms":1e999,"#),
            false,
        ),
        ("turn", turn("b", "5", 4, ""), true),
        ("twice", turn("b", r#""t-2""#, 4, r#""payload":{},"#), true),
        ("junk", "not json\n".to_owned(), true),
    ] {
        let other = scratch.write("other.ndjson", run("b", &added));
        let both = scratch.write("both.ndjson", run("a", "") + &run("b", &added));
        for (arguments, held, at) in [
            (
                vec!["compare-runs", plain.as_str(), other.as_str()],
                &other,
                4,
            ),
            (
                vec!["compare-runs", other.as_str(), plain.as_str()],
                &other,
                4,
            ),
            (vec!["compare-runs", both.as_str()], &both, 8),
        ] {
            let out = verb(&arguments);
            assert!(!out.status.success(), "{name}: {out:?}");
            if !refused {
                // The turn was read, so the pair is refused by what it holds.
                let said = said(&out);
                assert!(said.starts_with(r#"{"incomparable":"#), "{name}: {said}");
                assert!(!said.contains("not read"), "{name}: {said}");
                continue;
            }
            assert!(out.stdout.is_empty(), "{name}: {out:?}");
            let said = said(&out);
            assert_eq!(said.lines().count(), 1, "{name}: {said}");
            assert!(
                said.starts_with(r#"{"analysis_refusal":"#),
                "{name}: {said}"
            );
            assert!(said.contains(held.as_str()), "{name}: {said}");
            assert!(said.contains(&format!("line {at}")), "{name}: {said}");
        }
    }
}

/// **`compare` refuses as `compare-runs` does**, on either side, over a pair
/// it answers `identical` without the line.
///
/// Perturbation: refuse on no line in `compare` and it answers `identical`.
#[test]
fn compare_refuses_on_a_line_it_does_not_read() {
    let scratch = Scratch::new("compare");
    let plain = std::fs::read_to_string("tests/fixtures/diagnostic-certified.ndjson").unwrap();
    let whole = scratch.write("whole.ndjson", &plain);
    let (first, rest) = plain.split_once('\n').unwrap();
    let odd = scratch.write("odd.ndjson", format!("{first}\nnot json\n{rest}"));
    let same = verb(&["compare", &whole, &whole]);
    let answer = String::from_utf8(same.stdout.clone()).unwrap() + &said(&same);
    for pair in [["compare", &whole, &odd], ["compare", &odd, &whole]] {
        let out = verb(&pair);
        assert!(!out.status.success() && out.stdout.is_empty(), "{out:?}");
        let said = said(&out);
        assert!(!answer.contains("not read"), "{answer}");
        assert!(
            said.contains(&format!(
                "the input {odd} holds 1 line that is not read, line 2"
            )),
            "{said}"
        );
    }
}

/// **Every other verb goes on and says how many lines it passed over**, with
/// the number of the first counted over every line of the file, a blank one
/// among them, and a blank line is not one passed over. Its reading is the
/// reading of the record without the lines.
///
/// Perturbation: count a blank line, count from the first event, or say
/// nothing in one verb, and this fails.
#[test]
fn a_verb_that_does_not_compare_goes_on_and_says() {
    let scratch = Scratch::new("others");
    let odd = format!("\nnot json\n{}", run("r", "[1]\n\n{\"a\":1}\n"));
    let path = scratch.write("odd.ndjson", &odd);
    let clean = scratch.write("clean.ndjson", run("r", ""));
    for arguments in [
        vec!["runs"],
        vec!["transcript"],
        vec!["chat"],
        vec!["stages", "--docs", "d"],
        vec!["signals"],
        vec!["acts"],
        vec!["preload", "-"],
    ] {
        let of = |path: &str| {
            let mut all = vec![arguments[0], path];
            all.extend(&arguments[1..]);
            verb(&all)
        };
        let (with, without) = (of(&path), of(&clean));
        assert!(with.status.success(), "{arguments:?}: {with:?}");
        assert_eq!(passed_over(&without), None, "{arguments:?}");
        let passed = passed_over(&with).unwrap_or_else(|| panic!("{arguments:?}: {with:?}"));
        assert_eq!(
            passed,
            serde_json::json!([{
                "input": path, "lines": 3, "first": 2,
                "sentence": format!(
                    "the input {path} holds 3 lines that are not read, the first line 2"
                ),
            }]),
            "{arguments:?}"
        );
        if arguments[0] == "preload" {
            assert_eq!(with.stdout, without.stdout);
        }
    }
}

/// **A record that ends in the middle of a line is told apart**, cut beside a
/// character or inside one: a verb that compares refuses in those words, and
/// another goes on, reads every line before it and says the same. **A last
/// line that is whole and has no newline reads**, and a whole one that is no
/// event is a line not read, not one cut short.
///
/// Perturbation: take every last line with no newline for one cut short, or
/// none, and this fails; refuse a cut character as before and it fails.
#[test]
fn a_last_line_cut_short_is_told_apart() {
    let scratch = Scratch::new("cut");
    let whole = run("r", "");
    let bytes = |more: &[u8]| [whole.as_bytes(), more].concat();
    let start = r#"{"session":"s","run":"r","sequence":"10","kind":"flush","payload":{"a":""#;
    let inside = [start.as_bytes(), &"\u{e9}".as_bytes()[..1]].concat();
    for cut in [start.as_bytes(), &inside] {
        let path = scratch.write("cut.ndjson", bytes(cut));
        let clean = scratch.write("clean.ndjson", run("a", ""));
        for arguments in [
            ["compare-runs", path.as_str(), clean.as_str()],
            ["compare", clean.as_str(), path.as_str()],
        ] {
            let out = verb(&arguments);
            assert!(!out.status.success() && out.stdout.is_empty(), "{out:?}");
            let said = said(&out);
            assert!(
                said.contains(&format!("{path} ends in the middle of a line, line 5")),
                "{said}"
            );
        }
        for arguments in [
            vec!["runs", path.as_str()],
            vec!["preload", path.as_str(), "-"],
        ] {
            let out = verb(&arguments);
            assert!(out.status.success(), "{arguments:?}: {out:?}");
            assert_eq!(
                passed_over(&out).expect("the cut is said"),
                serde_json::json!([{
                    "input": path, "cut": 5,
                    "sentence": format!(
                        "the input {path} ends in the middle of a line, line 5"
                    ),
                }])
            );
        }
    }
    let path = scratch.write("whole.ndjson", whole.trim_end());
    assert_eq!(passed_over(&verb(&["runs", &path])), None);
    let path = scratch.write("odd.ndjson", bytes(b"[1]"));
    let passed = passed_over(&verb(&["runs", &path])).expect("said");
    assert_eq!(
        (&passed[0]["first"], passed[0].get("cut")),
        (&5.into(), None)
    );
}

/// **An event of a run's file that a reader does not read is said by its
/// line in the file**, the envelope's own lines counted: the file's check
/// takes an event with no `session`, and `compare-runs` reads none.
///
/// Perturbation: say the place among the events and the number is one less.
#[test]
fn a_run_file_s_line_is_numbered_in_the_file() {
    let scratch = Scratch::new("feed");
    let bare = run("r", &turn("r", r#""t-2""#, 4, "")).replacen(
        r#"{"session":"s","run":"r","turn":"t-2""#,
        r#"{"run":"r","turn":"t-2""#,
        1,
    );
    let path = scratch.write("run.ndjson", feed(&bare));
    let other = scratch.write("other.ndjson", feed(&run("a", "")));
    for arguments in [
        ["compare-runs", path.as_str(), other.as_str()],
        ["compare", other.as_str(), path.as_str()],
    ] {
        let said = said(&verb(&arguments));
        assert!(
            said.contains("holds 1 line that is not read, line 5"),
            "{said}"
        );
    }
    // `runs` asks no `session`, so it read the line.
    let out = verb(&["runs", &path]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(passed_over(&out), None);
}

/// **Two inputs are said each by its own name**, in the order given.
///
/// Perturbation: number the lines over the inputs as one and this fails.
#[test]
fn each_input_is_said_by_its_name() {
    let scratch = Scratch::new("inputs");
    let one = scratch.write("one.ndjson", run("a", "[1]\n"));
    let two = scratch.write("two.ndjson", run("b", "[1]\n[2]\n"));
    for arguments in [vec!["runs", &one, &two], vec!["preload", &one, &two, "-"]] {
        let passed = passed_over(&verb(&arguments)).expect("said");
        let rows: Vec<_> = passed
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row["input"].as_str().unwrap(),
                    row["lines"].as_u64(),
                    row["first"].as_u64(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (one.as_str(), Some(1), Some(4)),
                (two.as_str(), Some(2), Some(4))
            ]
        );
    }
}

const SUM: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
const OTHER_SUM: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";

/// **A key given twice in what is compared refuses, naming the key and the
/// member**, under `compare` and `compare-runs`, at any depth, on either side
/// and where both sides give it alike. Until 2026-12-26 the last was read and
/// each pair here compared. **A key given twice that neither verb compares is
/// no ground**, and neither is one name in two objects.
///
/// Perturbations: search a member's own names and nothing beneath them, pass
/// a list over, ask nothing of the payload's own names, or compare the keys
/// as spelled, and this fails. Each watched.
#[test]
fn a_key_given_twice_in_what_is_compared_refuses() {
    let scratch = Scratch::new("twice");
    let laid = |more: &str| {
        format!(
            r#","loops":[{{"name":"l","file":"/srv/l",{more}"sha256":"{SUM}","max_decodes":8}}]"#
        )
    };
    let load = |composer: &str, more: &str| {
        line(
            "r",
            1,
            "",
            "load",
            "",
            &format!(r#"{{"composer":{composer},"state_member":true{more}}}"#),
        )
    };
    let plain = r#"{"binary":"w","x":{"a":2}}"#;
    let twice = r#"{"binary":"w","x":{"a":1,"a":2}}"#;
    // Each load, the load it was read as, and what the refusal names.
    let cases = [
        (
            load(r#"{"binary":"v","binary":"w","x":{"a":2}}"#, ""),
            load(plain, ""),
            "composer",
            "binary",
        ),
        (load(twice, ""), load(plain, ""), "composer", "a"),
        (
            load(r#"{"binary":"w","x":{"\u0061":1,"a":2}}"#, ""),
            load(plain, ""),
            "composer",
            "a",
        ),
        (load(twice, ""), load(twice, ""), "composer", "a"),
        (
            load(plain, &laid(r#""max_decodes":3,"#)),
            load(plain, &laid("")),
            "loops",
            "max_decodes",
        ),
        (
            load(plain, &laid(&format!(r#""sha256":"{OTHER_SUM}","#))),
            load(plain, &laid("")),
            "loops",
            "sha256",
        ),
        (
            load(plain, r#","composer":{"binary":"w","x":{"a":2}}"#),
            load(plain, ""),
            "composer",
            "composer",
        ),
    ];
    let serving = |load: &str| load.to_owned() + &turn("r", r#""t-1""#, 2, "") + &unload("r");
    let replay = |load: &str| {
        load.to_owned()
            + &line(
                "r",
                2,
                r#""t-1""#,
                "residual.column",
                "",
                r#"{"position":4,"values":[[0.5]]}"#,
            )
            + &line(
                "r",
                3,
                r#""t-1""#,
                "model.measurement",
                "",
                r#"{"output_tokens":[7]}"#,
            )
    };
    type Record<'a> = &'a dyn Fn(&str) -> String;
    let verbs: [(&str, Record); 2] = [("compare-runs", &serving), ("compare", &replay)];
    for (name, record) in verbs {
        let run = |left: &str, right: &str| {
            let left = scratch.write("left.ndjson", record(left));
            let right = scratch.write("right.ndjson", record(right));
            verb(&[name, &left, &right])
        };
        // What neither verb reads may stand twice, and one name may stand in
        // two objects.
        let unread = load(
            r#"{"binary":"w","x":{"a":2},"y":[{"a":1},{"a":1}]}"#,
            r#","new":1,"new":2"#,
        );
        let same = String::from_utf8(run(&unread, &unread).stdout).unwrap();
        assert!(same.contains(r#""verdict":"identical""#), "{name}: {same}");
        for (left, right, member, key) in &cases {
            for (left, right) in [(left, right), (right, left)] {
                let out = run(left, right);
                let said = said(&out);
                assert!(
                    !out.status.success() && out.stdout.is_empty(),
                    "{name}: {out:?}"
                );
                assert!(said.starts_with(r#"{"incomparable":"#), "{name}: {said}");
                assert!(
                    said.contains(&format!("load names the {member} ")),
                    "{name}: {said}"
                );
                assert!(
                    said.contains(&format!(r#"gives the key \"{key}\" twice"#)),
                    "{name}: {said}"
                );
            }
        }
    }
    // A sampling names its turn, and a verb that compares nothing reads on.
    let odd = serving(&load(plain, "")).replace(r#""seed":"7""#, r#""seed":"8","seed":"7""#);
    let odd = scratch.write("odd.ndjson", odd);
    let clean = scratch.write("clean.ndjson", serving(&load(plain, "")));
    let said = said(&verb(&["compare-runs", &clean, &odd]));
    assert!(
        said.contains(r#"model.request in turn t-1 names the sampling {"#)
            && said.contains(r#"gives the key \"seed\" twice"#),
        "{said}"
    );
    assert!(verb(&["runs", &odd]).status.success());
}
