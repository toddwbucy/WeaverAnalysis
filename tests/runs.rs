//! conforms: analysis-member-not-read-refuses
//! conforms: analysis-loop-file-matches-by-its-sha256
//!
//! The watches of `compare-runs`, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-02: an equal pair is identical, each input difference refuses
//! naming what differs, and a changed entropy names its turn.
//!
//! **The fixture is a real record.** `tests/fixtures/two-loads.ndjson` is
//! WeaverAgent's `tools/identity-run/fixtures/two-loads.ndjson` at commit
//! 3130fd924cf72a946544e45d7b76ce4ae5914406, copied byte for byte: one agent
//! loaded, unloaded at a save point, and loaded again from it, the same
//! first turn answered in each run. The first test holds its sha256, so a
//! change to the copy is a failing test rather than a silent drift. No test
//! reads a sibling checkout.

use std::process::{Command, Output};

const FIXTURE: &str = include_str!("fixtures/two-loads.ndjson");
const FIXTURE_SHA256: &str = "55e6209d78c74250fb0ae96a37762b5532454c2f7acdffc66144a60e0f433ed5";
const LEFT: &str = "2026-11-18T20:46:33.019Z-a1-c7d00f68c4fd6cff";
const RIGHT: &str = "2026-11-18T21:23:50.100Z-a1-6fce877b6b0deae6";

/// A scratch directory removed when the test ends, pass or fail.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-runs-{}-{}",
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

fn compare_runs(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("compare-runs")
        .args(arguments)
        .output()
        .unwrap()
}

/// The run a line's envelope names. A substring test would not do: a
/// restoring run's `load` names its parent run in its `lineage`.
fn run_of(line: &str) -> String {
    let event: serde_json::Value = serde_json::from_str(line).unwrap();
    event["run"].as_str().unwrap().to_string()
}

/// The record with one change on the right run's line of one kind. The
/// change must apply exactly once, so a fixture that moved under a test
/// fails it rather than turning it into a no-op.
fn right_changed(kind: &str, from: &str, to: &str) -> String {
    let mut applied = 0;
    let text: String = FIXTURE
        .split_inclusive('\n')
        .map(|line| {
            if run_of(line) == RIGHT && line.contains(&format!("\"kind\":\"{kind}\"")) {
                applied += line.matches(from).count();
                line.replace(from, to)
            } else {
                line.to_string()
            }
        })
        .collect();
    assert_eq!(applied, 1, "{from} on the right run's {kind} line once");
    text
}

fn verdict(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "a verdict on stdout; stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

/// A refusal: status 1, nothing on stdout, and the detail on stderr.
fn refusal(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1));
    assert!(
        out.stdout.is_empty(),
        "no verdict: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn the_fixture_is_the_one_its_source_names() {
    use sha2::{Digest, Sha256};
    assert_eq!(
        format!("{:x}", Sha256::digest(FIXTURE.as_bytes())),
        FIXTURE_SHA256
    );
}

/// **An equal pair is identical**: the real record's two loads, which agree
/// on their loop, weights, sampling and rendered prompt and drew the same
/// token at the same entropy, whether read as two loads of one record or as
/// one run from each of two records, and in either order.
///
/// Perturbation: refuse every pair and this fails. Watched.
#[test]
fn an_equal_pair_is_identical() {
    let scratch = Scratch::new();
    let one = scratch.write("one.ndjson", FIXTURE);
    let out = compare_runs(&[&one]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert_eq!(v["generations"], 1);
    assert_eq!(v["entropies"], 1);
    assert_eq!(
        (v["left_run"].as_str(), v["right_run"].as_str()),
        (Some(LEFT), Some(RIGHT))
    );

    let swapped = compare_runs(&[&one, "--runs", &format!("{RIGHT},{LEFT}")]);
    let v = verdict(&swapped);
    assert_eq!(v["verdict"], "identical");
    assert_eq!(v["left_run"], RIGHT);

    let split = |run: &str| -> String {
        FIXTURE
            .split_inclusive('\n')
            .filter(|line| run_of(line) == run)
            .collect()
    };
    let left = scratch.write("left.ndjson", &split(LEFT));
    let right = scratch.write("right.ndjson", &split(RIGHT));
    let out = compare_runs(&[&left, &right]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(verdict(&out)["verdict"], "identical");
}

/// **Each input difference refuses, naming what differs, before an entropy
/// is read**: the composer on the `load`, the weights hash, a declared
/// sampling member, and the rendered prompt, each changed on the right run
/// alone. The entropies of every case still agree, so a comparison that read
/// them first would answer identical.
///
/// Perturbation: drop any one of the four checks and its case answers
/// identical. Watched under each.
#[test]
fn each_input_difference_refuses_naming_it() {
    let scratch = Scratch::new();
    for (kind, from, to, named) in [
        (
            "load",
            r#""composer":{"binary":"worker"}"#,
            r#""composer":{"binary":"worker","file":"wires.py","sha256":"f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6f6"}"#,
            "the composers differ",
        ),
        (
            "model.measurement",
            r#""weights_hash":"41b2efe4743c896072aeebf0b6a24c73afb40642b5aa93d9e31f252daef048fc""#,
            r#""weights_hash":"0000""#,
            "the weights differ",
        ),
        (
            "model.request",
            r#""temperature":0.699999988079071"#,
            r#""temperature":0.75"#,
            "sampling.temperature",
        ),
        (
            "model.request",
            "careful assistant",
            "careless assistant",
            "the rendered prompts differ from character",
        ),
    ] {
        let path = scratch.write("changed.ndjson", &right_changed(kind, from, to));
        let stderr = refusal(&compare_runs(&[&path]));
        assert!(stderr.contains("incomparable"), "{stderr}");
        assert!(stderr.contains(named), "{named}: {stderr}");
    }
}

/// **A changed entropy names its turn and its position, as the record spelled
/// it.** The right run's one entropy changed in its last digit is a
/// divergence at turn `t-1`, ordinal 0, carrying both spellings. The same
/// value spelled with a trailing zero is a divergence too: the comparison is
/// of what the record wrote, and two spellings were written.
///
/// Perturbation: compare the entropies as parsed floats and the second case
/// answers identical. Watched under exactly that change.
#[test]
fn a_changed_entropy_names_its_turn() {
    let scratch = Scratch::new();
    for to in ["1.0234211683273317", "1.02342116832733150"] {
        let text = right_changed(
            "model.measurement",
            r#""entropies":[1.0234211683273315]"#,
            &format!(r#""entropies":[{to}]"#),
        );
        let path = scratch.write("entropy.ndjson", &text);
        let out = compare_runs(&[&path]);
        assert_eq!(out.status.code(), Some(1));
        let v = verdict(&out);
        assert_eq!(v["verdict"], "diverged");
        assert_eq!(v["turn"], "t-1");
        assert_eq!(v["generation"], 0);
        assert_eq!(v["ordinal"], 0);
        assert_eq!(v["member"], "entropies");
        assert_eq!(v["left"], "1.0234211683273315");
        assert_eq!(v["right"], to);
    }
}

fn line(run: &str, sequence: u64, kind: &str, turn: Option<&str>, payload: &str) -> String {
    let turn = turn.map_or(String::new(), |t| format!(r#""turn":"{t}","#));
    format!(
        r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
    ) + "\n"
}

/// A run of two generations, each with its seed and its entropies.
fn two_turns(run: &str, second: &str) -> String {
    let request = |seed: u64| {
        format!(
            r#"{{"rendered":"prompt","sampling":{{"seed":7,"temperature":0.5,"generation_seed":{seed}}}}}"#
        )
    };
    [
        line(run, 0, "load", None, r#"{"composer":{"binary":"worker"}}"#),
        line(run, 1, "model.request", Some("t-1"), &request(11)),
        line(
            run,
            2,
            "model.measurement",
            Some("t-1"),
            r#"{"weights_hash":"w","output_tokens":[5,6],"entropies":[1.5,2.5]}"#,
        ),
        line(run, 3, "model.request", Some("t-2"), &request(22)),
        line(run, 4, "model.measurement", Some("t-2"), second),
        line(run, 5, "unload", None, "{}"),
    ]
    .concat()
}

const SECOND: &str = r#"{"weights_hash":"w","output_tokens":[7,8,9],"entropies":[0.5,0.25,0.125]}"#;

/// **The walk is in order and names the first place the runs part**: a
/// later generation's entropy names that generation's turn and ordinal; a
/// token drawn differently at an equal entropy names the token; a longer
/// entropy vector names the count; a derived seed that differs under equal
/// declared sampling names the seed. Each case agrees with the left run on
/// every input.
///
/// Perturbations: compare only the first generation and the `t-2` cases
/// answer identical; skip the token check and the token case does; stop at
/// the shorter vector and the count case does. Watched under each.
#[test]
fn the_first_divergence_is_named_where_it_falls() {
    let scratch = Scratch::new();
    let left = two_turns("a", SECOND);
    for (second, seed, member, ordinal, left_value, right_value) in [
        (
            r#"{"weights_hash":"w","output_tokens":[7,8,9],"entropies":[0.5,0.75,0.125]}"#,
            22,
            "entropies",
            Some(1),
            "0.25",
            "0.75",
        ),
        (
            r#"{"weights_hash":"w","output_tokens":[7,4,9],"entropies":[0.5,0.25,0.125]}"#,
            22,
            "output_tokens",
            Some(1),
            "8",
            "4",
        ),
        (
            r#"{"weights_hash":"w","output_tokens":[7,8,9,1],"entropies":[0.5,0.25,0.125,3.0]}"#,
            22,
            "entropies.count",
            Some(3),
            "3",
            "4",
        ),
        (SECOND, 23, "sampling.generation_seed", None, "22", "23"),
    ] {
        let right = two_turns("b", second).replace(
            "\"generation_seed\":22",
            &format!("\"generation_seed\":{seed}"),
        );
        let path = scratch.write("pair.ndjson", &(left.clone() + &right));
        let out = compare_runs(&[&path]);
        assert_eq!(out.status.code(), Some(1), "{member}");
        let v = verdict(&out);
        assert_eq!(v["verdict"], "diverged", "{member}");
        assert_eq!(v["turn"], "t-2", "{member}");
        assert_eq!(v["generation"], 1, "{member}");
        assert_eq!(v["member"], member);
        assert_eq!(
            v.get("ordinal").and_then(|o| o.as_u64()),
            ordinal.map(|o: u64| o),
            "{member}"
        );
        assert_eq!(v["left"], left_value, "{member}");
        assert_eq!(v["right"], right_value, "{member}");
    }
    let same = scratch.write("same.ndjson", &(left.clone() + &two_turns("b", SECOND)));
    let v = verdict(&compare_runs(&[&same]));
    assert_eq!(v["verdict"], "identical");
    assert_eq!(v["generations"], 2);
    assert_eq!(v["entropies"], 5);
}

/// **What cannot be compared refuses rather than verdicting**: runs holding
/// different counts of generations, a generation measured with entropies on
/// one side only, runs measuring no entropy at all, a run with no `load`, a
/// diagnostic record, a record holding other than two runs without `--runs`,
/// and a `--runs` naming a run the record does not hold.
///
/// Perturbations: truncate to the shorter run and the count case answers
/// identical; treat a one-sided absence as nothing to compare and that case
/// does; verdict over zero entropies and the empty case does. Watched under
/// each.
#[test]
fn what_cannot_be_compared_refuses() {
    let scratch = Scratch::new();
    let left = two_turns("a", SECOND);
    let one_turn: String = two_turns("b", SECOND)
        .lines()
        .filter(|l| !l.contains("t-2"))
        .map(|l| format!("{l}\n"))
        .collect();
    let no_entropies = |run: &str| {
        two_turns(run, SECOND)
            .replace(r#","entropies":[1.5,2.5]"#, "")
            .replace(r#","entropies":[0.5,0.25,0.125]"#, "")
    };
    let no_load: String = two_turns("b", SECOND)
        .lines()
        .filter(|l| !l.contains("\"load\""))
        .map(|l| format!("{l}\n"))
        .collect();
    for (text, named) in [
        (
            left.clone() + &one_turn,
            "the runs hold 2 and 1 generations",
        ),
        (
            left.clone() + &no_entropies("b"),
            "one side measured entropies",
        ),
        (
            no_entropies("a") + &no_entropies("b"),
            "neither run measured an entropy",
        ),
        (left.clone() + &no_load, "run b has no load"),
        (
            line("d", 0, "replay.opened", None, r#"{"reader_elected":false}"#) + &left,
            "a diagnostic record compares with compare",
        ),
        (left.clone(), "holds 1 runs (a)"),
        (
            left.clone() + &two_turns("b", SECOND) + &two_turns("c", SECOND),
            "holds 3 runs (a, b, c)",
        ),
    ] {
        let path = scratch.write("refused.ndjson", &text);
        let stderr = refusal(&compare_runs(&[&path]));
        assert!(stderr.contains(named), "{named}: {stderr}");
    }
    let path = scratch.write(
        "three.ndjson",
        &(left.clone() + &two_turns("b", SECOND) + &two_turns("c", SECOND)),
    );
    assert_eq!(
        verdict(&compare_runs(&[&path, "--runs", "a,c"]))["verdict"],
        "identical"
    );
    let stderr = refusal(&compare_runs(&[&path, "--runs", "a,z"]));
    assert!(stderr.contains("holds no run z"), "{stderr}");
}

/// Two invented sums and two invented folders: no test here reads a real
/// loop file, and none of these names one.
const SUM_ONE: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
const SUM_TWO: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
const PATH_ONE: &str = "/srv/one/loop/main.py";
const PATH_TWO: &str = "/srv/two/loop/main.py";

/// A composer naming a loop file by its path and its sum.
fn file_loop(file: &str, sum: &str) -> String {
    format!(r#"{{"binary":"worker","file":"{file}","sha256":"{sum}"}}"#)
}

/// `compare-runs` over runs `a` and `b` as `two_turns` writes them, each
/// under the composer given, spliced as spelled.
fn composed_pair(left: &str, right: &str) -> Output {
    let scratch = Scratch::new();
    let under = |run: &str, composer: &str| {
        let text = two_turns(run, SECOND);
        let from = r#"{"composer":{"binary":"worker"}}"#;
        assert_eq!(text.matches(from).count(), 1, "one load in run {run}");
        text.replace(from, &format!(r#"{{"composer":{composer}}}"#))
    };
    let path = scratch.write("pair.ndjson", &(under("a", left) + &under("b", right)));
    compare_runs(&[&path])
}

/// **One loop file kept at two paths compares, and the verdict says the two
/// paths**, per `weaver-analysis-Spec` section 5 as of 2026-12-24: two runs
/// whose composers name one sha256 under two folders are identical, and the
/// line carries `loop_file` with the sum and each side's path. A pair naming
/// one path carries no `loop_file`, so what compared before reads as it did.
/// A divergence across two paths carries the member too.
///
/// Perturbations: put the whole-composer equality back and the first case
/// refuses; write `loop_file` on every verdict and the one-path case carries
/// it; leave it off a divergence and the last case fails. Watched under
/// each.
#[test]
fn one_loop_file_at_two_paths_compares() {
    let out = composed_pair(&file_loop(PATH_ONE, SUM_ONE), &file_loop(PATH_TWO, SUM_ONE));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert_eq!(
        (v["generations"].as_u64(), v["entropies"].as_u64()),
        (Some(2), Some(5))
    );
    assert_eq!(
        v["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "left": PATH_ONE, "right": PATH_TWO})
    );

    let out = composed_pair(&file_loop(PATH_ONE, SUM_ONE), &file_loop(PATH_ONE, SUM_ONE));
    let v = verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("loop_file").is_none(), "one path, no member: {v}");

    let scratch = Scratch::new();
    let left =
        two_turns("a", SECOND).replace(r#"{"binary":"worker"}"#, &file_loop(PATH_ONE, SUM_ONE));
    let right = two_turns("b", SECOND)
        .replace(r#"{"binary":"worker"}"#, &file_loop(PATH_TWO, SUM_ONE))
        .replace(GEN0_ENTROPY.0, GEN0_ENTROPY.1);
    let path = scratch.write("parted.ndjson", &(left + &right));
    let out = compare_runs(&[&path]);
    assert_eq!(out.status.code(), Some(1));
    let v = verdict(&out);
    assert_eq!(v["verdict"], "diverged");
    assert_eq!(v["loop_file"]["right"], PATH_TWO);
}

/// **Loop files of other bytes refuse, and the refusal names both sums**,
/// whole: two runs under two folders whose composers name two sha256s were
/// composed by two loops, and a reader of the refusal can check each sum
/// against the file it holds.
///
/// Perturbations: match the composers with the sha256 set aside as the path
/// is, and this pair is identical; name one sum in the sentence, or the first
/// twelve characters of each, and an assertion below fails. Watched under
/// each.
#[test]
fn loop_files_of_other_bytes_refuse_naming_both_sums() {
    let out = composed_pair(&file_loop(PATH_ONE, SUM_ONE), &file_loop(PATH_TWO, SUM_TWO));
    let stderr = refusal(&out);
    assert!(stderr.contains("incomparable"), "{stderr}");
    assert!(stderr.contains("the loops differ"), "{stderr}");
    assert!(
        stderr.contains(&format!("sha256 {SUM_ONE} names the left run's loop file")),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!("sha256 {SUM_TWO} the right's")),
        "{stderr}"
    );
    assert!(
        stderr.contains(PATH_ONE) && stderr.contains(PATH_TWO),
        "{stderr}"
    );
}

/// **A path does not vouch for the bytes under it**: two runs whose composers
/// name one path and two sha256s refuse as two loops, both sums named. One
/// folder holds one loop at a time and not one loop for all time.
///
/// Perturbation: match the composers with the sha256 set aside and this pair
/// is identical. Watched. The whole-composer equality of 2026-12-02 refused
/// this pair too, in a sentence that did not say the bytes are what parted.
#[test]
fn one_path_does_not_vouch_for_other_bytes() {
    let out = composed_pair(&file_loop(PATH_ONE, SUM_ONE), &file_loop(PATH_ONE, SUM_TWO));
    let stderr = refusal(&out);
    assert!(
        stderr.contains(&format!("the loops differ: sha256 {SUM_ONE} names")),
        "{stderr}"
    );
    assert!(stderr.contains(SUM_TWO), "{stderr}");
    assert!(stderr.contains("two loops'"), "{stderr}");
}

/// **A loop file with no sum refuses, and its path never stands in**: a
/// composer naming a `file` and no `sha256`, on the right alone, on both
/// sides at one path, with a `null` sum and with an empty one, each refuses
/// naming the run, the file and what is missing. The both-sides case is two
/// composers equal member for member, which compared until 2026-12-24.
///
/// Perturbations: drop the check, so a pair naming no sum is matched whole as
/// two compiled loops are, and the first case refuses in the sentence of
/// 2026-12-02 while the other three are identical; take an empty string for a
/// sum and its case is identical; read a `null` as a `sha256` of another
/// shape and its case refuses in that shape's sentence. Watched under each.
#[test]
fn a_loop_file_with_no_sum_refuses() {
    let no_sum = format!(r#"{{"binary":"worker","file":"{PATH_ONE}"}}"#);
    let null_sum = format!(r#"{{"binary":"worker","file":"{PATH_ONE}","sha256":null}}"#);
    let empty_sum = format!(r#"{{"binary":"worker","file":"{PATH_ONE}","sha256":""}}"#);
    let named = file_loop(PATH_ONE, SUM_ONE);
    for (left, right, run) in [
        (named.as_str(), no_sum.as_str(), "b"),
        (no_sum.as_str(), no_sum.as_str(), "a"),
        (null_sum.as_str(), null_sum.as_str(), "a"),
        (empty_sum.as_str(), empty_sum.as_str(), "a"),
    ] {
        let stderr = refusal(&composed_pair(left, right));
        assert!(stderr.contains("incomparable"), "{stderr}");
        assert!(
            stderr.contains(&format!(
                r#"run {run}'s composer names the file \"{PATH_ONE}\" and no sha256"#
            )),
            "{right}: {stderr}"
        );
        assert!(
            stderr.contains("a path does not stand for them"),
            "{stderr}"
        );
    }
}

/// **A sum with no `file` beside it is matched by the sum**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24, as `compare` matches
/// it: the operator approved matching by the sum alone. Two runs naming one
/// sum and no path compare, with no `loop_file`, there being no two paths to
/// say. One naming a path beside one naming none compares, and the verdict
/// carries the sum and the one path. Two sums with no path refuse as two
/// loops', each `with no path named`.
///
/// Perturbations: ask a `file` beside each sum and the first two refuse;
/// leave `loop_file` off where one side names no path and the second fails.
/// Each watched.
#[test]
fn a_sum_with_no_file_is_matched_by_the_sum() {
    let sum_alone = |sum: &str| format!(r#"{{"binary":"worker","sha256":"{sum}"}}"#);
    let out = composed_pair(&sum_alone(SUM_ONE), &sum_alone(SUM_ONE));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("loop_file").is_none(), "no path, no member: {v}");

    let out = composed_pair(&file_loop(PATH_ONE, SUM_ONE), &sum_alone(SUM_ONE));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert_eq!(
        v["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "left": PATH_ONE})
    );

    let stderr = refusal(&composed_pair(&sum_alone(SUM_ONE), &sum_alone(SUM_TWO)));
    assert!(
        stderr.contains(&format!(
            "the loops differ: sha256 {SUM_ONE} names the left run's loop file with no path named and sha256 {SUM_TWO} the right's with no path named"
        )),
        "{stderr}"
    );
}

/// **A `file` is a path only where it is a string**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24: a number, a boolean, a
/// list and an object each refuse, named as spelled, on either side, with a
/// sum beside it and with none, in the words `compare` says it in. Until
/// that date this verb took any `file` but a `null` for a path, so two such
/// composers under one sum compared, and one beside a path was written into
/// `loop_file` as a path. **A `null` names none**, as an absent `file` does:
/// beside a sum the pair is matched by the sum.
///
/// Perturbations: drop the refusal, so a `file` that is no string is read
/// as none named, as `compare` read it, and this fails at the first pair,
/// which compares; refuse a `null` as another shape and the last pair
/// refuses. Each watched.
#[test]
fn a_file_that_is_no_string_refuses() {
    for other in [
        "7",
        "true",
        r#"["/srv/one/loop/main.py"]"#,
        r#"{"path":"p"}"#,
    ] {
        let escaped = other.replace('"', r#"\""#);
        let named = |run: &str| {
            format!(
                "run {run}'s composer names the file {escaped}, which is not a string, so it is not a path and the composer is not one this crate reads"
            )
        };
        let alone = format!(r#"{{"binary":"worker","file":{other}}}"#);
        let summed = format!(r#"{{"binary":"worker","file":{other},"sha256":"{SUM_ONE}"}}"#);
        for composer in [&alone, &summed] {
            let stderr = refusal(&composed_pair(composer, composer));
            assert!(stderr.contains("incomparable"), "{stderr}");
            assert!(stderr.contains(&named("a")), "{composer}: {stderr}");
        }
        let stderr = refusal(&composed_pair(&file_loop(PATH_ONE, SUM_ONE), &summed));
        assert!(stderr.contains(&named("b")), "{summed}: {stderr}");
    }
    let null = format!(r#"{{"binary":"worker","file":null,"sha256":"{SUM_ONE}"}}"#);
    let out = composed_pair(&null, &file_loop(PATH_ONE, SUM_ONE));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        verdict(&out)["loop_file"],
        serde_json::json!({"sha256": SUM_ONE, "right": PATH_ONE})
    );
}

/// **A `sha256` that is not 64 lower-case hexadecimal characters is no sum,
/// and the pair refuses naming it**, per `weaver-analysis-Spec` section 5 as
/// of 2026-12-24: a short one, one a character long or short of 64, an
/// upper-case one and one that is no string, each on both sides in one
/// spelling, with a `file` beside it and with none. Two of one spelling are
/// not matched on it, and two such composers equal member for member
/// compared until that date. **The case is not folded**: an upper-case
/// spelling beside its lower-case twin refuses as no sum, and is never
/// called another loop's. Each is spelled whole but the one a character
/// long, which is longer than a sum and is spelled by its first 64 (the
/// bound's own test is below).
///
/// Perturbations: take any string that is not empty for a sum, as until
/// that date, and every string here compares; fold the case and the
/// upper-case pair compares; read a `sha256` of another shape as none named
/// and the pairs with no `file` compare whole. Each watched.
#[test]
fn a_sha256_of_another_shape_is_no_sum() {
    let upper = SUM_ONE.to_uppercase();
    let whole = |other: String| (other.clone(), other);
    for (other, said) in [
        whole(r#""a1a1""#.to_string()),
        whole(format!(r#""{}""#, &SUM_ONE[1..])),
        (
            format!(r#""{SUM_ONE}a""#),
            format!(r#"(the first 64 of its 65 characters) "{SUM_ONE}""#),
        ),
        whole(format!(r#""{upper}""#)),
        whole(format!(r#""{}g""#, &SUM_ONE[1..])),
        whole("7".to_string()),
    ] {
        let escaped = said.replace('"', r#"\""#);
        for composer in [
            format!(r#"{{"binary":"worker","file":"{PATH_ONE}","sha256":{other}}}"#),
            format!(r#"{{"binary":"worker","sha256":{other}}}"#),
        ] {
            let stderr = refusal(&composed_pair(&composer, &composer));
            assert!(stderr.contains("incomparable"), "{stderr}");
            assert!(
                stderr.contains(&format!(
                    "run a's composer names the sha256 {escaped}, which is not 64 lowercase hexadecimal characters"
                )),
                "{composer}: {stderr}"
            );
        }
    }
    let stderr = refusal(&composed_pair(
        &file_loop(PATH_ONE, SUM_ONE),
        &file_loop(PATH_ONE, &upper),
    ));
    assert!(
        stderr.contains(&format!(r#"run b's composer names the sha256 \"{upper}\""#)),
        "{stderr}"
    );
    assert!(!stderr.contains("two loops'"), "{stderr}");
}

/// The whole of a refusal's `incomparable` line, decoded.
fn incomparable(out: &Output) -> String {
    let stderr = refusal(out);
    let line: serde_json::Value = serde_json::from_str(stderr.trim_end()).expect("one JSON line");
    line["incomparable"]
        .as_str()
        .expect("an incomparable line")
        .to_string()
}

/// **A refusal spells no more than 64 characters of a `sha256` that is no
/// sum, or of a `file` that is no string, and says how long the whole is**,
/// per `weaver-analysis-Spec` section 5 as of 2026-12-24. Nothing bounds
/// the length of a member nothing known wrote, and until that date a
/// `sha256` of 5,000 characters made a line of 5,000 and more. A string no
/// longer than a sum is spelled whole, as before, one of exactly 64
/// characters among them. **A string is cut and counted by its own
/// characters and then quoted**, so a cut never falls inside the bytes of
/// one character nor inside an escape, and a member that is no string by
/// the characters of its JSON text.
///
/// Perturbations: spell the member whole and the long cases fail; count by
/// bytes and the string of 64 two-byte characters is cut; cut by bytes and
/// the two-byte case fails, where it does not panic inside a character; cut
/// and count a string in its JSON text and its count is two more and the
/// quoted case ends inside an escape; cut at 63 or at 65 and the string of
/// 64 or of 65 fails. Each watched.
#[test]
fn a_refusal_spells_a_bounded_part_of_a_member_that_is_wrong() {
    let no_sum = |said: &str| {
        format!(
            "run a's composer names the sha256 {said}, which is not 64 lowercase hexadecimal characters, so the bytes of its loop are not named"
        )
    };
    let numbers = serde_json::json!((0..300).collect::<Vec<u32>>()).to_string();
    for (sum, said) in [
        // A string of 64 characters that is no sum, and one of 64 two-byte
        // characters, are no longer than a sum and are spelled whole.
        (
            format!(r#""{}""#, "z".repeat(64)),
            format!(r#""{}""#, "z".repeat(64)),
        ),
        (
            format!(r#""{}""#, "\u{e9}".repeat(64)),
            format!(r#""{}""#, "\u{e9}".repeat(64)),
        ),
        (
            format!(r#""{}""#, "c".repeat(5000)),
            format!(
                r#"(the first 64 of its 5000 characters) "{}""#,
                "c".repeat(64)
            ),
        ),
        (
            format!(r#""{}""#, "\u{e9}".repeat(200)),
            format!(
                r#"(the first 64 of its 200 characters) "{}""#,
                "\u{e9}".repeat(64)
            ),
        ),
        // The 64th character is one of four bytes, and stands whole.
        (
            format!(r#""{}{}""#, "a".repeat(63), "\u{1F600}".repeat(9)),
            format!(
                r#"(the first 64 of its 72 characters) "{}{}""#,
                "a".repeat(63),
                "\u{1F600}"
            ),
        ),
        // Sixty-five quotes, each an escape of two bytes in its JSON text.
        (
            format!(r#""{}""#, r#"\""#.repeat(65)),
            format!(
                r#"(the first 64 of its 65 characters) "{}""#,
                r#"\""#.repeat(64)
            ),
        ),
        (
            numbers.clone(),
            format!(
                "(the first 64 of its {} characters) {}",
                numbers.len(),
                &numbers[..64]
            ),
        ),
    ] {
        let composer = format!(r#"{{"binary":"worker","file":"{PATH_ONE}","sha256":{sum}}}"#);
        let detail = incomparable(&composed_pair(&composer, &composer));
        assert_eq!(detail, no_sum(&said), "{}", &sum[..sum.len().min(80)]);
    }
    let long = refusal(&composed_pair(
        &format!(r#"{{"binary":"worker","sha256":"{}"}}"#, "c".repeat(5000)),
        &file_loop(PATH_ONE, SUM_ONE),
    ));
    assert!(long.len() < 300, "{} bytes", long.len());

    let composer = format!(r#"{{"binary":"worker","file":{numbers},"sha256":"{SUM_ONE}"}}"#);
    assert_eq!(
        incomparable(&composed_pair(&composer, &composer)),
        format!(
            "run a's composer names the file (the first 64 of its {} characters) {}, which is not a string, so it is not a path and the composer is not one this crate reads",
            numbers.len(),
            &numbers[..64]
        )
    );
}

/// **Every member but the path still has to agree, and a pair naming no sum
/// compares whole as before.** Over one loop file at two paths, another
/// `binary` refuses, and so does a member this crate does not know, differing
/// or held by one side alone, each named with both spellings and never
/// called two loops. Two compiled loops are matched whole and refused in the
/// sentence of 2026-12-02, and two alike compare. A composer that is no
/// object is not matched whole from 2026-12-24 (its own test is below).
///
/// Perturbations: match on the sums alone and the first three cases are
/// identical; pass over a pair that names no sum and the two compiled loops
/// are. Watched under each.
#[test]
fn the_rest_of_the_composer_still_agrees() {
    let with = |file: &str, more: &str| {
        format!(r#"{{"binary":"worker","file":"{file}","sha256":"{SUM_ONE}"{more}}}"#)
    };
    let other_binary = with(PATH_TWO, "").replace(r#""worker""#, r#""another""#);
    for (left, right, named) in [
        (
            with(PATH_ONE, ""),
            other_binary,
            r#"the composers differ at binary: \"worker\" on the left run and \"another\" on the right"#,
        ),
        (
            with(PATH_ONE, r#","runtime":"3.12""#),
            with(PATH_TWO, r#","runtime":"3.13""#),
            r#"the composers differ at runtime: \"3.12\" on the left run and \"3.13\" on the right"#,
        ),
        (
            with(PATH_ONE, ""),
            with(PATH_TWO, r#","runtime":"3.13""#),
            r#"the composers differ at runtime: absent on the left run and \"3.13\" on the right"#,
        ),
    ] {
        let stderr = refusal(&composed_pair(&left, &right));
        assert!(stderr.contains(named), "{named}: {stderr}");
        assert!(stderr.contains("two composers'"), "{stderr}");
        assert!(!stderr.contains("two loops'"), "one loop file: {stderr}");
    }
    let stderr = refusal(&composed_pair(
        r#"{"binary":"worker"}"#,
        r#"{"binary":"another"}"#,
    ));
    assert!(
        stderr.contains("the composers differ: ") && stderr.contains("two loops'"),
        "{stderr}"
    );
    let v = verdict(&composed_pair(
        r#"{"binary":"worker"}"#,
        r#"{"binary":"worker"}"#,
    ));
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("loop_file").is_none(), "{v}");
}

/// **A composer that is no object refuses, named**, per
/// `weaver-analysis-Spec` section 5 on the Planner's ruling of 2026-12-24: a
/// number, a boolean, a string and a list each refuse, on either side,
/// spelled by no more than 64 characters, in the sentence `compare` says
/// after the words that name the side. Until that date two of them were
/// matched whole: two alike compared, and two that differed were called two
/// loops'. **It is said ahead of any member**, the left run's first, a
/// member that is wrong in the other run among them. **A `null` is no
/// composer**, as an absent one is, and keeps its sentence.
///
/// Perturbations: drop the check and two alike are identical; ask it of the
/// left run alone and the right run's is matched whole; pass a `null` on as
/// a composer and it is refused as no object; spell the composer whole and
/// the long one is not bounded. Each watched.
#[test]
fn a_composer_that_is_no_object_refuses() {
    let good = file_loop(PATH_ONE, SUM_ONE);
    let wrong = r#"{"binary":"worker","sha256":"zz"}"#;
    let long = format!(r#""{}""#, "w".repeat(5000));
    for (other, said) in [
        ("7", "7".to_string()),
        ("true", "true".to_string()),
        (r#""worker""#, r#""worker""#.to_string()),
        (r#"["worker"]"#, r#"["worker"]"#.to_string()),
        (
            long.as_str(),
            format!(
                r#"(the first 64 of its 5000 characters) "{}""#,
                "w".repeat(64)
            ),
        ),
    ] {
        let named = |run: &str| {
            format!(
                "run {run}'s composer is {said}, which is not an object, so it names no loop and is not one this crate reads"
            )
        };
        for (left, right, run) in [
            (other, other, "a"),
            (other, good.as_str(), "a"),
            (good.as_str(), other, "b"),
            (other, wrong, "a"),
            (wrong, other, "b"),
        ] {
            let out = composed_pair(left, right);
            assert_eq!(
                incomparable(&out),
                named(run),
                "{}",
                &left[..left.len().min(40)]
            );
        }
    }
    assert_eq!(
        incomparable(&composed_pair("null", "7")),
        "run a's load names no composer, so the loop that composed it cannot be known"
    );
}

/// Run `compare-runs` over run `a` as `two_turns` writes it beside run `b`
/// with the given changes, each applied exactly once.
fn changed_pair(changes: &[(&str, &str)]) -> Output {
    let scratch = Scratch::new();
    let mut right = two_turns("b", SECOND);
    for (from, to) in changes {
        assert_eq!(right.matches(from).count(), 1, "{from}");
        right = right.replace(from, to);
    }
    let path = scratch.write("pair.ndjson", &(two_turns("a", SECOND) + &right));
    compare_runs(&[&path])
}

const GEN0_ENTROPY: (&str, &str) = (r#""entropies":[1.5,2.5]"#, r#""entropies":[1.5,9.5]"#);
const GEN0_SEED: (&str, &str) = (r#""generation_seed":11"#, r#""generation_seed":12"#);
const GEN1_REQUEST: &str =
    r#"{"rendered":"prompt","sampling":{"seed":7,"temperature":0.5,"generation_seed":22}}"#;

/// **What no output can move is read for every generation before any output
/// is**, per CodeRabbit's review of #19 (2026-12-02): a declared sampling
/// member that differs in a later generation refuses, though an earlier
/// generation's entropy differs too; so does an entropy measured on one side
/// only, and so do runs that measured no entropy, though a derived seed
/// differs. **The rendered prompt is read at its own generation**: a later
/// turn's delta can carry an earlier output back in, so a later prompt that
/// differs after an earlier divergence leaves that divergence named.
///
/// Perturbations: drop the declared sampling from the first pass and the
/// first case answers the entropy divergence; drop the one-sided or the
/// no-entropy check from it and its seed case answers a divergence; read the
/// rendered prompts in the first pass and the last case refuses. Watched
/// under each.
#[test]
fn inputs_are_read_before_outputs_and_a_later_prompt_follows_its_generation() {
    let later_sampling = (GEN1_REQUEST, GEN1_REQUEST.replace("0.5", "0.75"));
    let out = changed_pair(&[GEN0_ENTROPY, (later_sampling.0, &later_sampling.1)]);
    assert!(
        refusal(&out)
            .contains("generation 1 (turn t-2): the sampling differs at sampling.temperature")
    );

    let one_sided = (r#""entropies":[0.5,0.25,0.125]"#, "\"entropies\":null");
    let out = changed_pair(&[GEN0_SEED, (one_sided.0, one_sided.1)]);
    assert!(refusal(&out).contains("generation 1 (turn t-2): one side measured entropies"));

    let scratch = Scratch::new();
    let strip = |text: String| {
        text.replace(r#","entropies":[1.5,2.5]"#, "")
            .replace(r#","entropies":[0.5,0.25,0.125]"#, "")
    };
    let text = strip(two_turns("a", SECOND))
        + &strip(two_turns("b", SECOND)).replace(GEN0_SEED.0, GEN0_SEED.1);
    let path = scratch.write("bare.ndjson", &text);
    assert!(refusal(&compare_runs(&[&path])).contains("neither run measured an entropy"));

    let later_prompt = GEN1_REQUEST.replace("\"prompt\"", "\"another prompt\"");
    let out = changed_pair(&[GEN0_ENTROPY, (GEN1_REQUEST, &later_prompt)]);
    let v = verdict(&out);
    assert_eq!(v["verdict"], "diverged");
    assert_eq!(
        (v["generation"].as_u64(), v["member"].as_str()),
        (Some(0), Some("entropies"))
    );
}

/// **Every drawn token is accounted for**, per CodeRabbit's review of #19:
/// a token past the entropy vector that differs is a divergence named at its
/// ordinal, and so is one side drawing a token the other did not.
///
/// Perturbation: compare tokens only beside entropies and both cases answer
/// identical. Watched.
#[test]
fn tokens_past_the_entropies_are_compared() {
    for (to, ordinal, left, right) in [
        (r#""output_tokens":[7,8,4]"#, 2, "9", "4"),
        (r#""output_tokens":[7,8,9,1]"#, 3, "absent", "1"),
    ] {
        let short = r#""output_tokens":[7,8,9],"entropies":[0.5,0.25]"#;
        let scratch = Scratch::new();
        let left_text = two_turns("a", SECOND).replace(
            r#""output_tokens":[7,8,9],"entropies":[0.5,0.25,0.125]"#,
            short,
        );
        let right_text = two_turns("b", SECOND)
            .replace(
                r#""output_tokens":[7,8,9],"entropies":[0.5,0.25,0.125]"#,
                short,
            )
            .replace(r#""output_tokens":[7,8,9]"#, to);
        let path = scratch.write("tokens.ndjson", &(left_text + &right_text));
        let v = verdict(&compare_runs(&[&path]));
        assert_eq!(v["verdict"], "diverged", "{to}");
        assert_eq!(v["member"], "output_tokens");
        assert_eq!(v["generation"], 1);
        assert_eq!(v["ordinal"], ordinal);
        assert_eq!(
            (v["left"].as_str(), v["right"].as_str()),
            (Some(left), Some(right))
        );
    }
}

/// **A count of generations is an output, so a divergence before it is named
/// first**, per CodeRabbit's review of #19: runs of two and one generations
/// whose first generations already differ answer that divergence. Unequal
/// counts refuse only where every paired generation agrees, which
/// `what_cannot_be_compared_refuses` watches.
///
/// Perturbation: refuse on the count before the walk and this case refuses.
/// Watched.
#[test]
fn a_divergence_before_a_count_difference_is_named() {
    let scratch = Scratch::new();
    let one_turn: String = two_turns("b", SECOND)
        .replace(GEN0_ENTROPY.0, GEN0_ENTROPY.1)
        .lines()
        .filter(|l| !l.contains("t-2"))
        .map(|l| format!("{l}\n"))
        .collect();
    let path = scratch.write("short.ndjson", &(two_turns("a", SECOND) + &one_turn));
    let v = verdict(&compare_runs(&[&path]));
    assert_eq!(v["verdict"], "diverged");
    assert_eq!(
        (v["generation"].as_u64(), v["ordinal"].as_u64()),
        (Some(0), Some(1))
    );
}

/// `compare-runs` over runs `a` and `b` as `two_turns` writes them, the
/// first `from` of each replaced by what is given, or left as written.
fn member_pair(from: &str, left: Option<&str>, right: Option<&str>) -> Output {
    let scratch = Scratch::new();
    let under = |run: &str, to: Option<&str>| {
        let text = two_turns(run, SECOND);
        assert!(text.contains(from), "{from} in run {run}");
        to.map_or(text.clone(), |to| text.replacen(from, to, 1))
    };
    let path = scratch.write("pair.ndjson", &(under("a", left) + &under("b", right)));
    compare_runs(&[&path])
}

/// A text as the refusal's JSON line carries it.
fn escaped(text: &str) -> String {
    let quoted = serde_json::json!(text).to_string();
    quoted[1..quoted.len() - 1].to_string()
}

/// **The state member stood for both runs or for neither**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-26 (issue #56): a pair
/// where it stood for one refuses, and so does one where a single `load`
/// says, an absent member and a `null` alike. Two that agree compare, and
/// two that do not say compare as before. A member that is no boolean did
/// not read. Until that date `compare-runs` did not read the member, and
/// each of these pairs was identical.
///
/// Perturbations: drop the check and the differing pairs are identical; ask
/// only two that say and the mute ones are; refuse two that do not say and
/// the last pairs fail. Each watched.
#[test]
fn the_state_member_stood_for_both_runs_or_for_neither() {
    let from = r#""composer":{"binary":"worker"}"#;
    let load = |member: &str| format!(r#"{from}{member}"#);
    let (yes, no, null) = (
        load(r#","state_member":true"#),
        load(r#","state_member":false"#),
        load(r#","state_member":null"#),
    );
    let mute = load("");
    for (left, right, words) in [
        (
            &yes,
            &no,
            "the state member stood for the left run and not the right, so one session's past",
        ),
        (
            &no,
            &yes,
            "the state member stood for the right run and not the left, so one session's past",
        ),
        (
            &no,
            &mute,
            "the left run's load says whether the state member stood and the right run's does not",
        ),
        (
            &null,
            &yes,
            "the right run's load says whether the state member stood and the left run's does not",
        ),
    ] {
        let stderr = refusal(&member_pair(from, Some(left), Some(right)));
        assert!(stderr.contains(words), "{left} {right}: {stderr}");
    }
    for (left, right) in [(&yes, &yes), (&no, &no), (&mute, &mute), (&null, &mute)] {
        let out = member_pair(from, Some(left), Some(right));
        assert_eq!(out.status.code(), Some(0), "{left} {right}");
    }
    let wrong = load(r#","state_member":"true""#);
    let stderr = refusal(&member_pair(from, Some(&wrong), Some(&wrong)));
    assert!(
        stderr.contains("run a's load names the state_member"),
        "{stderr}"
    );
}

/// **A member that is there and does not read refuses, naming its run**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24: the composer, the
/// rendered prompt, the sampling, the weights hash, the entropies and the
/// drawn tokens, each JSON the line's own parse lets stand and the member's
/// does not, a number past a float's range, half of a surrogate pair or a
/// value of another shape; and a payload whose own member name does not
/// read, or that is no object. Each on both sides, where the two differ in
/// what could not be read, and on either side alone. The refusal names the
/// run, the event and its turn, the member as spelled and the parser's
/// ground. Until that date each pair that held one on both sides was called
/// identical, the composers of two binaries among them, and drawn tokens on
/// one side alone were a divergence from `absent`.
///
/// Perturbations: drop the refusal in `compare_runs` and every case that
/// holds one on both sides is identical; read any one member as before,
/// absent where it does not read, and its cases fail, the composer's among
/// them; read a payload that does not read as one holding no member and the
/// last two fail; ask the right run first and each first case names run
/// `b`; ask for the composer first and a `load` whose payload does not read
/// is said to name none. Each watched.
#[test]
fn a_member_that_does_not_read_refuses_naming_its_run() {
    for (event, key, good, left, right, ground) in [
        (
            "load",
            "composer",
            r#"{"binary":"worker"}"#,
            r#"{"binary":"one","n":1e999}"#,
            r#"{"binary":"two","n":1e999}"#,
            "number out of range",
        ),
        (
            "model.request in turn t-1",
            "rendered",
            r#""prompt""#,
            r#""one \ud800""#,
            r#""two \ud800""#,
            "hex escape",
        ),
        (
            "model.request in turn t-1",
            "sampling",
            r#"{"seed":7,"temperature":0.5,"generation_seed":11}"#,
            r#"{"seed":7,"temperature":1e999,"generation_seed":11}"#,
            r#"{"seed":8,"temperature":1e999,"generation_seed":11}"#,
            "number out of range",
        ),
        (
            "model.measurement in turn t-1",
            "weights_hash",
            r#""w""#,
            "7",
            "8",
            "expected a string",
        ),
        (
            "model.measurement in turn t-2",
            "entropies",
            "[0.5,0.25,0.125]",
            r#"{"0":0.5}"#,
            r#"{"0":0.75}"#,
            "expected a sequence",
        ),
        (
            "model.measurement in turn t-2",
            "output_tokens",
            "[7,8,9]",
            "[7,8,1e999]",
            "[1,8,1e999]",
            "number out of range",
        ),
        (
            "model.request in turn t-1",
            "payload",
            r#"{"rendered":"prompt","sampling":{"seed":7,"temperature":0.5,"generation_seed":11}}"#,
            r#"{"rendered":"one","\ud800":1}"#,
            r#"{"rendered":"two","\ud800":1}"#,
            "hex escape",
        ),
        (
            "model.measurement in turn t-2",
            "payload",
            SECOND,
            "[7]",
            "[8]",
            "expected a map",
        ),
    ] {
        let member = |value: &str| format!(r#""{key}":{value}"#);
        let (from, left, right) = (member(good), member(left), member(right));
        let whole = verdict(&member_pair(&from, None, None));
        assert_eq!(whole["verdict"], "identical", "{key} as written");
        for (l, r, run, bad) in [
            (Some(&left), Some(&right), "a", &left),
            (Some(&left), None, "a", &left),
            (None, Some(&right), "b", &right),
        ] {
            let out = member_pair(&from, l.map(String::as_str), r.map(String::as_str));
            let stderr = refusal(&out);
            assert!(stderr.contains("incomparable"), "{stderr}");
            let spelled = escaped(&bad[key.len() + 3..]);
            let named = format!(
                "run {run}'s {event} names the {key} {spelled}, which this crate could not read ("
            );
            assert!(stderr.contains(&named), "{named}: {stderr}");
            assert!(stderr.contains(ground), "{ground}: {stderr}");
            assert!(
                stderr.contains("so the pair cannot be compared"),
                "{stderr}"
            );
        }
    }
    // A `load` whose payload does not read names no composer, and it is the
    // payload that is said.
    let stderr = refusal(&member_pair(
        r#""payload":{"composer":{"binary":"worker"}}"#,
        Some(r#""payload":{"composer":{"binary":"worker"},"\ud800":1}"#),
        None,
    ));
    assert!(
        stderr.contains("run a's load names the payload "),
        "{stderr}"
    );
    assert!(!stderr.contains("names no composer"), "{stderr}");
}

/// **A `null` is a member that is absent, as before, and the first member
/// that does not read is the one named.** Two runs whose first request
/// holds `"rendered":null` compare as two that hold none, and a `null`
/// composer is no composer named. A run whose composer and whose drawn
/// tokens both do not read is refused on its composer, which landed first.
///
/// Perturbations: read the rendered prompt as a string and no `Option`, so
/// a `null` does not read, and the first pair refuses; keep the last
/// member that does not read and the last case names the tokens. Each
/// watched.
#[test]
fn a_null_member_is_absent_and_the_first_not_read_is_named() {
    let null = r#""rendered":null"#;
    let out = member_pair(r#""rendered":"prompt""#, Some(null), Some(null));
    assert_eq!(
        verdict(&out)["verdict"],
        "identical",
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let null = r#""composer":null"#;
    let stderr = refusal(&member_pair(
        r#""composer":{"binary":"worker"}"#,
        Some(null),
        Some(null),
    ));
    assert!(
        stderr.contains("run a's load names no composer"),
        "{stderr}"
    );

    let scratch = Scratch::new();
    let twice = two_turns("a", SECOND)
        .replace(r#"{"binary":"worker"}"#, r#"{"binary":"worker","n":1e999}"#)
        .replace("[7,8,9]", "[7,8,1e999]");
    let path = scratch.write("twice.ndjson", &(twice + &two_turns("b", SECOND)));
    let stderr = refusal(&compare_runs(&[&path]));
    assert!(
        stderr.contains("run a's load names the composer "),
        "{stderr}"
    );
    assert!(!stderr.contains("output_tokens"), "{stderr}");
}

/// **The refusal spells no more than 64 characters of a member that does
/// not read, and says how long the whole is**: nothing bounds what a record
/// spells there. A composer nested past the parser's depth is JSON the
/// line's own parse lets stand, and is spelled by its first 64 characters.
/// **The cut is between characters**: a composer whose 64th character
/// begins in the middle of the bytes of one is cut after it. **The parser's
/// ground is bounded too**, at 128, since it can quote the member: drawn
/// tokens that are one string of 300 characters are quoted by their first
/// characters in both places. **A member of 64 characters is spelled
/// whole.**
///
/// Perturbations: spell the member whole and the first two cases fail; cut
/// at the 64th byte and the second fails; spell the ground whole and the
/// third does; cut a text of 64 characters and the last does. Each watched.
#[test]
fn a_member_that_does_not_read_is_spelled_by_its_first_characters() {
    let from = r#""composer":{"binary":"worker"}"#;
    let deep = format!(
        r#"{{"binary":"one","n":{}{}}}"#,
        "[".repeat(200),
        "]".repeat(200)
    );
    let stderr = refusal(&member_pair(
        from,
        Some(&format!(r#""composer":{deep}"#)),
        None,
    ));
    let part = escaped(&deep[..64]);
    assert!(
        stderr.contains(&format!(
            "run a's load names the composer (the first 64 of its {} characters) {part}, which this crate could not read (recursion limit exceeded",
            deep.len()
        )),
        "{stderr}"
    );
    assert!(!stderr.contains(&"[".repeat(64)), "{stderr}");

    let wide = format!(r#"{{"binary":"{}","n":1e999}}"#, "\u{e9}".repeat(100));
    let stderr = refusal(&member_pair(
        from,
        None,
        Some(&format!(r#""composer":{wide}"#)),
    ));
    let part: String = wide.chars().take(64).collect();
    assert!(
        stderr.contains(&format!(
            "run b's load names the composer (the first 64 of its {} characters) {}, which",
            wide.chars().count(),
            escaped(&part)
        )),
        "{stderr}"
    );

    let long = format!(r#""output_tokens":["{}"]"#, "a".repeat(300));
    let stderr = refusal(&member_pair(
        r#""output_tokens":[7,8,9]"#,
        Some(&long),
        None,
    ));
    assert!(
        stderr.contains("names the output_tokens (the first 64 of its 304 characters) ["),
        "{stderr}"
    );
    assert!(
        stderr.contains("which this crate could not read ((the first 128 of its "),
        "{stderr}"
    );
    assert!(!stderr.contains(&"a".repeat(107)), "{stderr}");

    let even = format!(r#"{{"binary":"{}","n":1e999}}"#, "w".repeat(41));
    assert_eq!(even.len(), 64);
    let stderr = refusal(&member_pair(
        from,
        Some(&format!(r#""composer":{even}"#)),
        None,
    ));
    assert!(
        stderr.contains(&format!(
            "run a's load names the composer {}, which this crate could not read (",
            escaped(&even)
        )),
        "{stderr}"
    );
}
