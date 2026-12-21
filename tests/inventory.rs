//! The watches of `runs`, the index of a record's runs, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-02. The real record is
//! `tests/fixtures/two-loads.ndjson`, whose provenance and sha256
//! `tests/runs.rs` holds.

use std::process::{Command, Output};

const FIXTURE: &str = include_str!("fixtures/two-loads.ndjson");
const LEFT: &str = "2026-11-18T20:46:33.019Z-a1-c7d00f68c4fd6cff";
const RIGHT: &str = "2026-11-18T21:23:50.100Z-a1-6fce877b6b0deae6";

fn runs_of(text: &str) -> Output {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["runs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn entries(text: &str) -> (Vec<serde_json::Value>, String) {
    let out = runs_of(text);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let raw = String::from_utf8(out.stdout).unwrap();
    let parsed = raw
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    (parsed, raw)
}

fn run_of(line: &str) -> String {
    let event: serde_json::Value = serde_json::from_str(line).unwrap();
    event["run"].as_str().unwrap().to_string()
}

/// **The real record lists its two runs in landing order, each whole, each
/// with the digest of its own lines.** The loop and the declaration digest are
/// the `load`'s, the restoring run's `lineage` crosses as the record spelled
/// it, and the first run, which stood from no save point, carries none.
///
/// Perturbations: hash every line of the record into each run's digest and
/// the digests fail; drop the `lineage` splice and the second entry fails;
/// count turns per line instead of distinct turns and the counts fail.
/// Watched under each.
#[test]
fn the_real_record_lists_both_runs_whole() {
    use sha2::{Digest, Sha256};
    let (list, raw) = entries(FIXTURE);
    assert_eq!(list.len(), 2);
    for (entry, run) in list.iter().zip([LEFT, RIGHT]) {
        let own: String = FIXTURE
            .split_inclusive('\n')
            .filter(|l| run_of(l) == run)
            .collect();
        assert_eq!(entry["run"], run);
        assert_eq!(entry["session"], "a1-001");
        assert_eq!(entry["whole"], true);
        assert_eq!(
            entry["digest"],
            format!("{:x}", Sha256::digest(own.as_bytes()))
        );
        assert_eq!(entry["composer"], serde_json::json!({"binary":"worker"}));
        assert_eq!(
            entry["declaration"],
            "e01f00ac28753ce6f9184836751330d706518871c83f0fcde5b67af13d03ffd1"
        );
        assert_eq!(entry["turns"], 1);
        assert_eq!(entry["generations"], 1);
    }
    assert!(list[0].get("lineage").is_none());
    assert!(raw.contains(&format!(
        r#""lineage":{{"save_point":"7a9bb470e7eadebca2cd92a79ceb7e59538acf8f65143e7bd4558fc4b45d0acf","run":"{LEFT}","sequence":224,"turn":25,"named_at_restore":false}}"#
    )));
}

fn line(run: &str, sequence: u64, kind: &str, turn: Option<&str>, payload: &str) -> String {
    let turn = turn.map_or(String::new(), |t| format!(r#""turn":"{t}","#));
    format!(
        r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
    ) + "\n"
}

fn whole_run(run: &str) -> String {
    [
        line(
            run,
            0,
            "load",
            None,
            r#"{"composer": {"binary": "worker"}, "lineage":null}"#,
        ),
        line(
            run,
            1,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":[1,2]}"#,
        ),
        line(
            run,
            2,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":"unreadable"}"#,
        ),
        line(
            run,
            3,
            "model.measurement",
            Some("t-2"),
            r#"{"output_tokens":[3]}"#,
        ),
        line(run, 4, "unload", None, "{}"),
    ]
    .concat()
}

/// **Whole is from `load` to `unload`, and only a whole run has a digest.**
/// A run with no `unload`, a run whose drain began after its `load`, a run
/// with a line drained before its `load`, and a run with a line after its
/// `unload` are each listed, not whole, and
/// carry no digest. A measurement whose tokens do not read is not a
/// generation, as `signals` writes no entry for it. A `null` composer or
/// lineage is absent, and the composer crosses with the record's spacing.
///
/// Perturbations: drop the first-line check and the preceded case reads whole;
/// drop the after-unload check and that case does; give every run its digest
/// and the absence checks fail; count every measurement and the count reads
/// 3; let a `null` cross and the lineage check fails; re-encode the splice
/// and the spacing check fails. Watched under each.
#[test]
fn only_a_whole_run_has_a_digest() {
    let complete = whole_run("a");
    let (list, raw) = entries(&complete);
    assert_eq!(list[0]["whole"], true);
    assert!(list[0]["digest"].is_string());
    assert_eq!(list[0]["generations"], 2);
    assert_eq!(list[0]["turns"], 2);
    assert!(list[0].get("lineage").is_none(), "a null lineage is absent");
    assert!(raw.contains(r#""composer":{"binary": "worker"}"#), "{raw}");

    let open: String = complete
        .lines()
        .filter(|l| !l.contains("\"unload\""))
        .map(|l| format!("{l}\n"))
        .collect();
    let suffix: String = complete.lines().skip(1).map(|l| format!("{l}\n")).collect();
    let trailing = complete.clone() + &line("a", 5, "flush", None, "{}");
    let preceded = line("a", 9, "flush", None, "{}") + &complete;
    for (text, loaded, unloaded) in [
        (open, true, false),
        (suffix, false, true),
        (trailing, true, true),
        (preceded, true, true),
    ] {
        let (list, _) = entries(&text);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["whole"], false, "{text}");
        assert!(list[0].get("digest").is_none(), "{text}");
        assert_eq!(list[0]["loaded"], loaded);
        assert_eq!(list[0]["unloaded"], unloaded);
    }
}

/// **Runs are listed in the order each first landed, interleaved or not, and
/// a record holding none refuses.** Lines that are not events are skipped,
/// as every reader skips them.
///
/// Perturbations: sort the entries by run and the order check fails; list an
/// empty record as an empty success and the refusal check fails. Watched
/// under each.
#[test]
fn runs_list_in_landing_order_and_an_empty_record_refuses() {
    let (b, a) = (whole_run("b"), whole_run("a"));
    let mixed: String = b
        .split_inclusive('\n')
        .zip(a.split_inclusive('\n'))
        .flat_map(|(x, y)| [x, y])
        .collect();
    let (list, _) = entries(&("not an event\n".to_string() + &mixed));
    let order: Vec<&str> = list.iter().map(|e| e["run"].as_str().unwrap()).collect();
    assert_eq!(order, ["b", "a"]);
    assert!(list.iter().all(|e| e["whole"] == true));

    let out = runs_of("not an event\n");
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    // A record holding no line of either form refuses as the input it is,
    // per `weaver-analysis-Spec` section 2 as of 2026-12-21.
    assert!(String::from_utf8_lossy(&out.stderr).contains("holds no line of either form"));
}
