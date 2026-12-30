//! The record's runner, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-21: the `load` event's `runner` crosses whole as the record
//! spelled it, in the summary's code identity beside `stack`, absent where
//! the record holds none, and no reading's output changes otherwise.
//!
//! **`load-runner.ndjson` is `two-loads.ndjson` with one member added**: its
//! first run's `load` carries `runner`, `{"interpreter","tree_sha256"}`, as
//! WeaverAgent's runner step will write it (WeaverAgent #879, on the
//! operator's approval of 2026-12-21). The tree digest is a made one, the
//! sha256 of a fixed phrase, since no agent has written the member yet. Every
//! other byte is the real record's, which `tests/runs.rs` pins.

use std::process::{Command, Output, Stdio};

use serde_json::Value;
use sha2::{Digest, Sha256};

const WITHOUT: &str = include_str!("fixtures/two-loads.ndjson");
const WITH: &str = include_str!("fixtures/load-runner.ndjson");

/// The member as the fixture spells it.
const RUNNER: &str = r#"{"interpreter":"/usr/bin/python3","tree_sha256":"b511e561d8c955415a9b035bc921cc578112947b7f57099db38a84b838625ea9"}"#;

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-runner-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn runs(record: &str) -> Vec<String> {
    let mut runs: Vec<String> = Vec::new();
    for line in record.lines().filter(|line| !line.is_empty()) {
        let run = serde_json::from_str::<Value>(line).unwrap()["run"]
            .as_str()
            .unwrap()
            .to_owned();
        if !runs.contains(&run) {
            runs.push(run);
        }
    }
    runs
}

/// Each run's digest, as `runs` reads it.
fn digests(path: &str) -> Vec<String> {
    let out = verb(&["runs", path]);
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| {
            serde_json::from_str::<Value>(line).unwrap()["digest"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn the_fixture_is_the_real_record_with_one_member_added() {
    let mut lines = WITH.split('\n');
    let mut real = WITHOUT.split('\n');
    let first = lines.next().unwrap();
    let real_first = real.next().unwrap();
    assert_eq!(
        first.replacen(&format!(r#","runner":{RUNNER}"#), "", 1),
        real_first
    );
    assert!(lines.eq(real), "every other line is the real record's");
    assert_eq!(
        sha(WITH.as_bytes()),
        "19ff69d028c25b9bceca9712a07eb4b86d783b211534eacbba64914dff062ad2"
    );
}

#[test]
fn the_runner_crosses_whole_beside_stack_and_only_where_the_load_holds_it() {
    let scratch = Scratch::new();
    let with = scratch.write("with.ndjson", WITH);
    let out = verb(&["signals", &with]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let summary = text.lines().next().unwrap();
    assert!(
        summary.contains(&format!(r#""runner":{RUNNER}"#)),
        "the member crosses as the record spelled it"
    );
    let summary: Value = serde_json::from_str(summary).unwrap();
    let names = runs(WITH);
    let expected: Value = serde_json::from_str(RUNNER).unwrap();
    for generation in summary["generations"].as_array().unwrap() {
        let identity = &generation["code_identity"];
        assert!(identity["stack"].is_object(), "{identity}");
        if generation["run"] == names[0].as_str() {
            assert_eq!(identity["runner"], expected);
        } else {
            assert!(identity.get("runner").is_none(), "{identity}");
        }
    }
}

/// **The load's `shell_con` is the same fact under the program's later name**, and
/// crosses under the member's own name. A `null` fills nothing. No agent writes
/// both, and where both stand the later name is taken.
///
/// Perturbation: read one of the two names alone, take a `null` for a value, or
/// take the earlier name first, and this fails.
#[test]
fn the_later_name_crosses_as_the_runner() {
    let scratch = Scratch::new();
    let old = format!(r#""runner":{RUNNER}"#);
    let later = RUNNER.replace("b511", "c622");
    for (load, crosses) in [
        (format!(r#""shell_con":{later}"#), later.as_str()),
        (format!(r#"{old},"shell_con":null"#), RUNNER),
        (format!(r#""runner":null,"shell_con":{later}"#), &later),
        (format!(r#"{old},"shell_con":{later}"#), &later),
    ] {
        let path = scratch.write("later.ndjson", &WITH.replacen(&old, &load, 1));
        let out = verb(&["signals", &path]);
        let text = String::from_utf8(out.stdout).unwrap();
        let summary = text.lines().next().unwrap();
        let member = format!(r#""runner":{crosses}"#);
        assert!(summary.contains(&member), "{load}: {summary}");
        assert!(!summary.contains("shell_con"), "{load}: {summary}");
        let said = String::from_utf8(out.stderr).unwrap();
        assert!(!said.contains("shell_con"), "{load}: {said}");
    }
}

#[test]
fn no_reading_changes_but_by_the_runner_itself() {
    let scratch = Scratch::new();
    let without = scratch.write("without.ndjson", WITHOUT);
    let with = scratch.write("with.ndjson", WITH);
    let names = runs(WITH);
    // The first run alone, for `derive`, which reads one.
    let first_of = |record: &str| -> String {
        record
            .lines()
            .filter(|line| line.contains(&format!(r#""run":"{}""#, names[0])))
            .map(|line| format!("{line}\n"))
            .collect()
    };
    let without_first = scratch.write("without-first.ndjson", &first_of(WITHOUT));
    let with_first = scratch.write("with-first.ndjson", &first_of(WITH));
    // What changes with the input's bytes, and nothing else: each input's
    // digest and length, and the first run's digest, its `load` line being
    // longer.
    let mut moved: Vec<(String, String)> = vec![
        (sha(WITH.as_bytes()), sha(WITHOUT.as_bytes())),
        (
            format!(r#""bytes":{}"#, WITH.len()),
            format!(r#""bytes":{}"#, WITHOUT.len()),
        ),
    ];
    let (a, b) = (digests(&with), digests(&without));
    moved.push((a[0].clone(), b[0].clone()));
    assert_eq!(a[1], b[1], "the run without the member keeps its digest");
    let first_with = std::fs::read(&with_first).unwrap();
    let first_without = std::fs::read(&without_first).unwrap();
    moved.push((sha(&first_with), sha(&first_without)));
    moved.push((
        format!(r#""bytes":{}"#, first_with.len()),
        format!(r#""bytes":{}"#, first_without.len()),
    ));
    let back = |text: &[u8]| -> String {
        let mut text = String::from_utf8_lossy(text).replace(&format!(r#","runner":{RUNNER}"#), "");
        for (from, to) in &moved {
            text = text.replace(from, to);
        }
        text
    };
    // **The member stands only where it is owed**: once on each of the
    // first run's summary entries, and nowhere in any other reading. The count
    // is asserted before the member is set aside, so a leak cannot hide in it.
    let owed = {
        let out = verb(&["signals", &with]);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let summary: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        summary["generations"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|generation| generation["run"] == names[0].as_str())
            .count()
    };
    assert!(owed > 0, "the first run has entries to carry the member");
    let member = format!(r#","runner":{RUNNER}"#);
    let tree = serde_json::from_str::<Value>(RUNNER).unwrap()["tree_sha256"]
        .as_str()
        .unwrap()
        .to_owned();
    for (arguments, swap, stands) in [
        (vec!["runs"], false, 0),
        (vec!["acts"], false, 0),
        (vec!["transcript", "--run", &names[0]], false, 0),
        (vec!["transcript", "--run", &names[1]], false, 0),
        (vec!["signals"], false, owed),
        (vec!["compare-runs"], false, 0),
        (vec!["preload", "-"], false, 0),
        (vec!["read"], false, 0),
        (vec!["field", "--position", "t-1:10"], false, 0),
        (vec!["derive", "--as", "s", "--devices", "0"], true, 0),
    ] {
        let (left, right) = if swap {
            (&with_first, &without_first)
        } else {
            (&with, &without)
        };
        let call = |path: &str| {
            let mut all = vec![arguments[0], path];
            all.extend(&arguments[1..]);
            verb(&all)
        };
        let (a, b) = (call(left), call(right));
        assert_eq!(a.status.code(), b.status.code(), "{arguments:?}");
        let all = [a.stdout.as_slice(), a.stderr.as_slice()].concat();
        let all = String::from_utf8_lossy(&all);
        assert_eq!(all.matches(&member).count(), stands, "{arguments:?}");
        assert_eq!(
            all.matches(&tree).count(),
            stands,
            "{arguments:?}: the tree digest stands nowhere but in the member"
        );
        assert_eq!(
            back(&a.stdout),
            String::from_utf8_lossy(&b.stdout),
            "{arguments:?}"
        );
        assert_eq!(
            back(&a.stderr),
            String::from_utf8_lossy(&b.stderr),
            "{arguments:?}"
        );
    }
}
