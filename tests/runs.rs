//! conforms: analysis-loop-file-matches-by-its-sha256
//! conforms: analysis-laid-loops-match-by-their-sha256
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
/// called another loop's.
///
/// Perturbations: take any string that is not empty for a sum, as until
/// that date, and every string here compares; fold the case and the
/// upper-case pair compares; read a `sha256` of another shape as none named
/// and the pairs with no `file` compare whole. Each watched.
#[test]
fn a_sha256_of_another_shape_is_no_sum() {
    let upper = SUM_ONE.to_uppercase();
    for other in [
        r#""a1a1""#.to_string(),
        format!(r#""{}""#, &SUM_ONE[1..]),
        format!(r#""{SUM_ONE}a""#),
        format!(r#""{upper}""#),
        format!(r#""{}g""#, &SUM_ONE[1..]),
        "7".to_string(),
    ] {
        let escaped = other.replace('"', r#"\""#);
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

/// **Every member but the path still has to agree, and a pair naming no sum
/// compares whole as before.** Over one loop file at two paths, another
/// `binary` refuses, and so does a member this crate does not know, differing
/// or held by one side alone, each named with both spellings and never
/// called two loops. Two compiled loops, and two composers that are not
/// objects, are matched whole and refused in the sentence of 2026-12-02.
///
/// Perturbations: match on the sums alone and the first three cases are
/// identical; pass over a composer that is not an object and the last is.
/// Watched under each.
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
    for (left, right) in [
        (r#"{"binary":"worker"}"#, r#"{"binary":"another"}"#),
        (r#""worker""#, r#""another""#),
    ] {
        let stderr = refusal(&composed_pair(left, right));
        assert!(
            stderr.contains("the composers differ: ") && stderr.contains("two loops'"),
            "{stderr}"
        );
    }
    let v = verdict(&composed_pair(r#""worker""#, r#""worker""#));
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("loop_file").is_none(), "{v}");
}

/// A third invented sum, and the invented folders of two agents' laid loops.
const SUM_THREE: &str = "e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5e5";
const LAID_ONE: &str = "/srv/one/loop";
const LAID_TWO: &str = "/srv/two/loop";

/// One entry of a load's `loops`, as the agent writes one: the loop `name`
/// at `<folder>/<name>.py`.
fn laid(name: &str, folder: &str, sum: &str, cap: u8) -> String {
    format!(
        r#"{{"name":"{name}","file":"{folder}/{name}.py","sha256":"{sum}","max_decodes":{cap}}}"#
    )
}

/// A load's `loops` of the entries given.
fn list(entries: &[&str]) -> String {
    format!("[{}]", entries.join(","))
}

/// `compare-runs` over runs `a` and `b` as `two_turns` writes them, each
/// under the composer given and its load carrying the `loops` given, both
/// spliced as spelled, and no `loops` where none is given.
fn laid_under(left: (&str, Option<&str>), right: (&str, Option<&str>)) -> Output {
    let scratch = Scratch::new();
    let under = |run: &str, (composer, loops): (&str, Option<&str>)| {
        let text = two_turns(run, SECOND);
        let from = r#"{"composer":{"binary":"worker"}}"#;
        assert_eq!(text.matches(from).count(), 1, "one load in run {run}");
        let loops = loops.map_or(String::new(), |loops| format!(r#","loops":{loops}"#));
        text.replace(from, &format!(r#"{{"composer":{composer}{loops}}}"#))
    };
    let path = scratch.write("pair.ndjson", &(under("a", left) + &under("b", right)));
    compare_runs(&[&path])
}

/// The same pair under two compiled loops, so only the `loops` can part it.
fn laid_pair(left: Option<&str>, right: Option<&str>) -> Output {
    let compiled = r#"{"binary":"worker"}"#;
    laid_under((compiled, left), (compiled, right))
}

/// The sentence of a refusal: status 1, nothing on standard output, and one
/// `incomparable` line on standard error, whose text this is.
fn detail(out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "no verdict on a refusal");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let line: serde_json::Value =
        serde_json::from_str(stderr.trim_end()).unwrap_or_else(|_| panic!("one line: {stderr}"));
    line["incomparable"]
        .as_str()
        .unwrap_or_else(|| panic!("an incomparable line: {stderr}"))
        .to_string()
}

/// The verdict line of a pair that was not refused.
fn laid_verdict(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("a verdict: {}", String::from_utf8_lossy(&out.stderr)))
}

/// **Two runs whose loads laid one set of loops compare**, per
/// `weaver-analysis-Spec` section 5 as of 2026-12-24 on the planning seat's
/// ruling of that date: every laid loop agrees by its name, its sha256 and
/// its cap, at one path, so the verdict is the one the pair had with no
/// `loops` and carries no `laid_loop_files`. **The member is known**: no
/// line on standard error names it as dropped. **Two loads that name no
/// laid loop compare as before**, an absent `loops`, a `null` and an empty
/// list each naming none.
///
/// Perturbations: refuse every pair that names a laid loop and the first
/// case refuses; take `loops` from the known members of a `load` and the
/// line names it; write `laid_loop_files` on every verdict and the first
/// case carries one; refuse an empty list, or a `null`, as another shape and
/// a case of the loop refuses. Each watched.
#[test]
fn runs_that_laid_one_set_of_loops_compare() {
    let both = list(&[
        &laid("default", LAID_ONE, SUM_ONE, 8),
        &laid("triage", LAID_ONE, SUM_TWO, 3),
    ]);
    let out = laid_pair(Some(&both), Some(&both));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert!(!stderr.contains("loops"), "the member is known: {stderr}");
    let v = laid_verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert!(v.get("laid_loop_files").is_none(), "one path each: {v}");
    assert!(v.get("loop_file").is_none(), "{v}");

    for (left, right) in [
        (None, None),
        (Some("[]"), None),
        (Some("null"), Some("[]")),
        (Some("[]"), Some("[]")),
    ] {
        let out = laid_pair(left, right);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(0), "{left:?} {right:?}: {stderr}");
        let v = laid_verdict(&out);
        assert_eq!(v["verdict"], "identical", "{left:?} {right:?}");
        assert!(v.get("laid_loop_files").is_none(), "{v}");
    }
}

/// **A laid loop of other bytes refuses, naming the loop and both sums**,
/// whole, though the composers agree: until 2026-12-24 such a pair was
/// compared, since neither verb read `loops`. Each side's path is said, or
/// that it names none, and **one path does not vouch for other bytes**.
///
/// Perturbations: compare the composer alone again and each pair here is
/// identical; match the laid loops by their paths and the last is; leave a
/// sum or the name out of the sentence and the assertion fails. Each
/// watched.
#[test]
fn a_laid_loop_of_other_bytes_refuses_naming_it_and_both_sums() {
    let default = laid("default", LAID_ONE, SUM_ONE, 8);
    let left = list(&[&default, &laid("triage", LAID_ONE, SUM_TWO, 3)]);
    let right = list(&[&default, &laid("triage", LAID_TWO, SUM_THREE, 3)]);
    assert_eq!(
        detail(&laid_pair(Some(&left), Some(&right))),
        format!(
            r#"the laid loops differ at "triage": sha256 {SUM_TWO} names the left run's loop file at "{LAID_ONE}/triage.py" and sha256 {SUM_THREE} the right's at "{LAID_TWO}/triage.py", so the turns it composes are two loops'"#
        )
    );
    let unplaced = |sum: &str| format!(r#"[{{"name":"default","sha256":"{sum}"}}]"#);
    assert_eq!(
        detail(&laid_pair(
            Some(&unplaced(SUM_ONE)),
            Some(&unplaced(SUM_TWO))
        )),
        format!(
            r#"the laid loops differ at "default": sha256 {SUM_ONE} names the left run's loop file with no path named and sha256 {SUM_TWO} the right's with no path named, so the turns it composes are two loops'"#
        )
    );
    let one_path = list(&[&default, &laid("triage", LAID_ONE, SUM_THREE, 3)]);
    assert!(
        detail(&laid_pair(Some(&left), Some(&one_path)))
            .starts_with(r#"the laid loops differ at "triage": sha256 "#)
    );
}

/// **A loop laid on one side alone refuses, naming it and the side**: the
/// loops are matched by name, so a load that lays a loop the other does not
/// parts the two. **A name decides beside the sum**: one file's bytes laid
/// under two names are two loops laid, since a route names a loop by its
/// name.
///
/// Perturbations: compare only the loops both sides name and every pair
/// here is identical; turn the sides in the sentence and each assertion
/// fails. Each watched.
#[test]
fn a_loop_laid_on_one_side_alone_refuses() {
    let only = |lays: &str, none: &str, name: &str| {
        format!(
            r#"the laid loops differ: the {lays} run's load lays the loop "{name}" and the {none} run's lays none of that name, so the two laid two sets of loops"#
        )
    };
    let default = laid("default", LAID_ONE, SUM_ONE, 8);
    let two = list(&[&default, &laid("triage", LAID_ONE, SUM_TWO, 3)]);
    let one = list(&[&default]);
    assert_eq!(
        detail(&laid_pair(Some(&two), Some(&one))),
        only("left", "right", "triage")
    );
    assert_eq!(
        detail(&laid_pair(Some(&one), Some(&two))),
        only("right", "left", "triage")
    );
    let alpha = list(&[&laid("alpha", LAID_ONE, SUM_ONE, 8)]);
    let beta = list(&[&laid("beta", LAID_ONE, SUM_ONE, 8)]);
    assert_eq!(
        detail(&laid_pair(Some(&alpha), Some(&beta))),
        only("left", "right", "alpha")
    );
}

/// **A load that names laid loops beside one that names none refuses,
/// naming the side that names none**: the agent writes the member wherever
/// a loop is laid, so that side laid none or is a record older than the
/// member, and neither is known to have laid the other's loops. An empty
/// list and a `null` name none, as an absent member does.
///
/// Perturbations: compare the laid loops only where both sides name them
/// and every pair here is identical; refuse an empty list, or a `null`, as
/// another shape and its pair refuses in that shape's words. Each watched.
#[test]
fn a_load_that_names_laid_loops_beside_one_that_names_none_refuses() {
    let none = |names: &str, none: &str| {
        format!(
            "the laid loops differ: the {names} run's load names the loops laid for it and the {none} run's names none: that run laid none, or is older than the member and does not say which, so the two are not known to have laid one set of loops"
        )
    };
    let one = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    for (left, right, names, other) in [
        (Some(one.as_str()), None, "left", "right"),
        (None, Some(one.as_str()), "right", "left"),
        (Some("[]"), Some(one.as_str()), "right", "left"),
        (Some(one.as_str()), Some("null"), "left", "right"),
    ] {
        assert_eq!(
            detail(&laid_pair(left, right)),
            none(names, other),
            "{left:?} {right:?}"
        );
    }
}

/// **A `loops` that is not the list the agent writes refuses, said as the
/// record spelled it**, in the words `compare` says it in: one that is no
/// list, an entry that is no object, a loop with no name or one that is no
/// string, a name given twice, and a list out of name order. Two loads of
/// one such spelling are not matched on it, and the left is named first.
/// Beside a load whose list is read, the side that holds it is named.
///
/// Perturbations: read a `loops` that is no list as none named and its
/// pairs compare, or refuse as one side naming none; pass over an entry that
/// is no object, or one with no name, and its pairs compare; take a name
/// that is no string as spelled and its pairs compare; drop the check of a
/// name given twice, or of the order, and its pair of one spelling
/// compares; read the right side first and the last assertion names it.
/// Each watched.
#[test]
fn a_list_of_laid_loops_the_agent_does_not_write_refuses() {
    let default = laid("default", LAID_ONE, SUM_ONE, 8);
    let triage = laid("triage", LAID_ONE, SUM_TWO, 3);
    let good = list(&[&default]);
    let unread = "is not one this crate reads";
    let no_list = |spelled: &str| {
        format!("names its loops as {spelled}, which is not a list, so the list {unread}")
    };
    let no_object = |spelled: &str| {
        format!("lays a loop spelled {spelled}, which is not an object, so the loop {unread}")
    };
    let no_name = format!("lays a loop with no name, so the loop {unread}");
    for (loops, close) in [
        (
            r#"{"default":{}}"#.to_string(),
            no_list(r#"{"default":{}}"#),
        ),
        (r#""default""#.to_string(), no_list(r#""default""#)),
        ("7".to_string(), no_list("7")),
        ("false".to_string(), no_list("false")),
        (r#"["default"]"#.to_string(), no_object(r#""default""#)),
        ("[7]".to_string(), no_object("7")),
        ("[[]]".to_string(), no_object("[]")),
        (list(&[&default, "null"]), no_object("null")),
        (format!(r#"[{{"sha256":"{SUM_ONE}"}}]"#), no_name.clone()),
        (
            format!(r#"[{{"name":null,"sha256":"{SUM_ONE}"}}]"#),
            no_name.clone(),
        ),
        (
            format!(r#"[{{"name":7,"sha256":"{SUM_ONE}"}}]"#),
            format!("lays a loop whose name is 7, which is not a string, so the loop {unread}"),
        ),
        (
            list(&[&default, &default]),
            format!(r#"names the loop "default" twice, so the list {unread}"#),
        ),
        (
            list(&[&triage, &default]),
            format!(
                r#"names the loop "triage" before the loop "default", which is not name order, so the list {unread}"#
            ),
        ),
    ] {
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("run a's load {close}"),
            "{loops}"
        );
        assert_eq!(
            detail(&laid_pair(Some(&good), Some(&loops))),
            format!("run b's load {close}"),
            "{loops}"
        );
    }
    assert_eq!(
        detail(&laid_pair(Some("7"), Some("true"))),
        format!("run a's load {}", no_list("7")),
        "the left is named first"
    );
}

/// **A laid loop whose bytes are not named refuses, naming the loop**, read
/// by the one reading of a sum and of a path the composer's are read by: a
/// `sha256` that is not 64 lower-case hexadecimal characters, named as
/// spelled; a `file` that is no string, named as spelled; and a loop with
/// no sum, with a `file` beside it or none, since a laid loop is a wire file
/// and a path does not stand for its bytes. They are said in that order of
/// one entry. Two loads of one such spelling are not matched on it.
///
/// Perturbations: take any string for a sum, or fold its case, and its
/// pairs compare; read a `sha256` of another shape as none named and they
/// refuse in the words of no sum; read a `file` that is no string as none
/// named and its pairs compare or refuse in the words of no sum; compare a
/// loop with no sum by its path, or pass it over, and its pairs compare.
/// Each watched.
#[test]
fn a_laid_loop_whose_bytes_are_not_named_refuses() {
    let good = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let entry = |members: &str| format!(r#"[{{"name":"default"{members}}}]"#);
    let path = format!("{LAID_ONE}/default.py");
    let no_sum = |spelled: &str| {
        format!(
            r#"lays the loop "default" under the sha256 {spelled}, which is not 64 lowercase hexadecimal characters, so the bytes of that loop are not named"#
        )
    };
    let no_path = |spelled: &str| {
        format!(
            r#"lays the loop "default" at the file {spelled}, which is not a string, so it is not a path and the loop is not one this crate reads"#
        )
    };
    let file_alone = format!(
        r#"lays the loop "default" at the file "{path}" and names no sha256, so the bytes of that loop are not named and a path does not stand for them"#
    );
    let nothing =
        r#"lays the loop "default" and names no sha256, so the bytes of that loop are not named"#
            .to_string();
    let upper = SUM_ONE.to_uppercase();
    let mut cases: Vec<(String, String)> = Vec::new();
    // Each `sha256` as its record spells it, and as the refusal does: one
    // of more than 64 characters is said by its first 64.
    for (spelled, said) in [
        (r#""abc""#.to_string(), None),
        (format!(r#""{upper}""#), None),
        (format!(r#""{}""#, &SUM_ONE[1..]), None),
        (
            format!(r#""{SUM_ONE}0""#),
            Some(format!(
                r#""{SUM_ONE}" (the first 64 of its 65 characters)"#
            )),
        ),
        ("7".to_string(), None),
        (
            format!(r#"["{SUM_ONE}"]"#),
            Some(format!(
                r#"["{} (the first 64 of its 68 characters)"#,
                &SUM_ONE[..62]
            )),
        ),
    ] {
        cases.push((
            entry(&format!(r#","file":"{path}","sha256":{spelled}"#)),
            no_sum(said.as_deref().unwrap_or(&spelled)),
        ));
    }
    for spelled in [
        "7",
        "true",
        r#"["/srv/one/loop/default.py"]"#,
        r#"{"path":"p"}"#,
    ] {
        cases.push((
            entry(&format!(r#","file":{spelled},"sha256":"{SUM_ONE}""#)),
            no_path(spelled),
        ));
    }
    cases.push((entry(r#","file":7"#), no_path("7")));
    cases.push((entry(r#","file":7,"sha256":"abc""#), no_sum(r#""abc""#)));
    for sum in ["", r#","sha256":null"#, r#","sha256":"""#] {
        cases.push((
            entry(&format!(r#","file":"{path}"{sum}"#)),
            file_alone.clone(),
        ));
    }
    cases.push((entry(""), nothing.clone()));
    cases.push((entry(r#","file":null,"sha256":"""#), nothing.clone()));
    for (loops, close) in cases {
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("run a's load {close}"),
            "{loops}"
        );
        assert_eq!(
            detail(&laid_pair(Some(&good), Some(&loops))),
            format!("run b's load {close}"),
            "{loops}"
        );
    }
}

/// **A `loops` this crate cannot read as a value refuses, and is not passed
/// over as no member**: a number past a float's range, lists nested past
/// the depth a value is read to, and a string holding half of a surrogate
/// pair, as a name and as another member. Each is JSON a record can spell.
/// **The sentence names no cause**, so it is true of each, and spells none
/// of the member. Two loads of one such spelling are not matched on it.
///
/// Perturbations: read a member that does not read as a value as none and
/// each pair of one spelling compares; name the number as the cause again
/// and each assertion fails. Each watched.
#[test]
fn a_list_of_laid_loops_that_does_not_read_as_a_value_refuses() {
    let good = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let entry =
        |name: &str, more: &str| format!(r#"[{{"name":"{name}","sha256":"{SUM_ONE}"{more}}}]"#);
    let deep = format!(r#","deep":{}{}"#, "[".repeat(200), "]".repeat(200));
    for loops in [
        entry("default", r#","max_decodes":1e999"#),
        entry("default", &deep),
        entry(r#"\ud800"#, ""),
        entry("default", r#","novel":"\ud800""#),
    ] {
        let close = "load names its loops in a spelling this crate cannot read as a value, so the list is not one this crate reads";
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("run a's {close}"),
            "{loops}"
        );
        assert_eq!(
            detail(&laid_pair(Some(&good), Some(&loops))),
            format!("run b's {close}"),
            "{loops}"
        );
    }
}

/// **A wrong member of a `loops` is spelled by no more than 64 characters**,
/// on the planning seat's ruling of 2026-12-24, in each sentence that spells
/// one: a `loops` that is no list, an entry that is no object, a name that
/// is no string, a `sha256` that is no sum and a `file` that is no string.
/// A string is cut by its characters and quoted, a member that is no string
/// by the characters of its JSON text, and each says how many of how many
/// it gives. **A member that is well formed is said whole**: a long name
/// laid on one side alone, and a long path beside no sum.
///
/// Perturbations: spell any of the five whole and its assertion fails; cut
/// a name, or a path, that is well formed and one of the last two fails.
/// Each watched. The edges of the cut are watched in `src/capture.rs`.
#[test]
fn a_wrong_member_of_a_laid_loop_is_spelled_by_no_more_than_64_characters() {
    let unread = "is not one this crate reads";
    let long = "x".repeat(200);
    let cut = format!(
        r#""{}" (the first 64 of its 200 characters)"#,
        "x".repeat(64)
    );
    // A list of 100 sevens: 201 characters of JSON text, `[7,7,` and on.
    let sevens = format!("[{}]", vec!["7"; 100].join(","));
    let cut_sevens = format!("{} (the first 64 of its 201 characters)", &sevens[..64]);
    for (loops, close) in [
        (
            format!(r#""{long}""#),
            format!("names its loops as {cut}, which is not a list, so the list {unread}"),
        ),
        (
            format!(r#"["{long}"]"#),
            format!("lays a loop spelled {cut}, which is not an object, so the loop {unread}"),
        ),
        (
            format!(r#"[{{"name":{sevens},"sha256":"{SUM_ONE}"}}]"#),
            format!(
                "lays a loop whose name is {cut_sevens}, which is not a string, so the loop {unread}"
            ),
        ),
        (
            format!(r#"[{{"name":"default","sha256":"{long}"}}]"#),
            format!(
                r#"lays the loop "default" under the sha256 {cut}, which is not 64 lowercase hexadecimal characters, so the bytes of that loop are not named"#
            ),
        ),
        (
            format!(r#"[{{"name":"default","file":{sevens},"sha256":"{SUM_ONE}"}}]"#),
            format!(
                r#"lays the loop "default" at the file {cut_sevens}, which is not a string, so it is not a path and the loop {unread}"#
            ),
        ),
        (
            format!(r#"[{{"name":"default","file":"/{long}"}}]"#),
            format!(
                r#"lays the loop "default" at the file "/{long}" and names no sha256, so the bytes of that loop are not named and a path does not stand for them"#
            ),
        ),
    ] {
        assert_eq!(
            detail(&laid_pair(Some(&loops), Some(&loops))),
            format!("run a's load {close}"),
            "{loops}"
        );
    }
    let named = |name: &str| format!(r#"[{{"name":"{name}","sha256":"{SUM_ONE}"}}]"#);
    assert!(
        detail(&laid_pair(Some(&named(&long)), Some(&named("zeta"))))
            .contains(&format!(r#"lays the loop "{long}" and"#)),
        "a name is said whole"
    );
}

/// **A laid loop kept at two paths compares, and the verdict says so**: the
/// path decides nothing, so two agents of one set of loops, each under its
/// own folder, are compared, and the line carries `laid_loop_files`, one
/// entry for each laid loop whose paths differ, with its name, the sum and
/// each side's path. A loop at one path on both sides has no entry, and a
/// side that names no path has no member. A divergence carries it too.
///
/// Perturbations: compare the `file` of a laid loop and the first pair
/// refuses; list every laid loop and `triage` is listed; leave the member
/// off a verdict, identical or diverged, and its assertion fails; write a
/// side that names no path as `null` and the second fails. Each watched.
#[test]
fn a_laid_loop_kept_at_two_paths_compares_and_the_verdict_says_so() {
    let triage = laid("triage", LAID_ONE, SUM_TWO, 3);
    let left = list(&[&laid("default", LAID_ONE, SUM_ONE, 8), &triage]);
    let right = list(&[&laid("default", LAID_TWO, SUM_ONE, 8), &triage]);
    let said = serde_json::json!([{
        "name": "default",
        "sha256": SUM_ONE,
        "left": format!("{LAID_ONE}/default.py"),
        "right": format!("{LAID_TWO}/default.py"),
    }]);
    let out = laid_pair(Some(&left), Some(&right));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = laid_verdict(&out);
    assert_eq!(v["verdict"], "identical");
    assert_eq!(v["laid_loop_files"], said);
    assert!(
        v.get("loop_file").is_none(),
        "the composer names no file: {v}"
    );

    let unplaced =
        format!(r#"[{{"name":"default","sha256":"{SUM_ONE}","max_decodes":8}},{triage}]"#);
    let v = laid_verdict(&laid_pair(Some(&unplaced), Some(&right)));
    assert_eq!(v["verdict"], "identical");
    assert_eq!(
        v["laid_loop_files"],
        serde_json::json!([{
            "name": "default",
            "sha256": SUM_ONE,
            "right": format!("{LAID_TWO}/default.py"),
        }])
    );

    let scratch = Scratch::new();
    let with = |run: &str, loops: &str| {
        two_turns(run, SECOND).replace(
            r#"{"composer":{"binary":"worker"}}"#,
            &format!(r#"{{"composer":{{"binary":"worker"}},"loops":{loops}}}"#),
        )
    };
    let parted = with("b", &right).replace(GEN0_ENTROPY.0, GEN0_ENTROPY.1);
    let path = scratch.write("parted.ndjson", &(with("a", &left) + &parted));
    let out = compare_runs(&[&path]);
    assert_eq!(out.status.code(), Some(1));
    let v = laid_verdict(&out);
    assert_eq!(v["verdict"], "diverged");
    assert_eq!(v["laid_loop_files"], said);
}

/// **The rest of a laid loop has to agree**, as the rest of a composer has:
/// two caps over one file refuse, naming the loop, the member and both
/// spellings, and so does a member this crate does not know, on one side or
/// spelled two ways. Nothing but the path is set aside.
///
/// Perturbations: compare a laid loop by its name and its sum alone and
/// every pair here is identical; compare `max_decodes` alone beside them
/// and the last two are. Each watched.
#[test]
fn the_rest_of_a_laid_loop_has_to_agree() {
    let rest = |key: &str, left: &str, right: &str| {
        format!(
            r#"the laid loops differ at "default" in {key}: {left} on the left run and {right} on the right, over one loop file by its sha256, so the loop was laid two ways"#
        )
    };
    let eight = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let three = list(&[&laid("default", LAID_TWO, SUM_ONE, 3)]);
    assert_eq!(
        detail(&laid_pair(Some(&eight), Some(&three))),
        rest("max_decodes", "8", "3")
    );
    let uncapped = eight.replace(r#","max_decodes":8"#, "");
    assert_ne!(uncapped, eight);
    assert_eq!(
        detail(&laid_pair(Some(&eight), Some(&uncapped))),
        rest("max_decodes", "8", "absent")
    );
    let novel = |value: &str| eight.replace('}', &format!(r#","novel":{value}}}"#));
    assert_eq!(
        detail(&laid_pair(Some(&eight), Some(&novel("true")))),
        rest("novel", "absent", "true")
    );
    assert_eq!(
        detail(&laid_pair(
            Some(&novel(r#"["a"]"#)),
            Some(&novel(r#"["b"]"#))
        )),
        rest("novel", r#"["a"]"#, r#"["b"]"#)
    );
}

/// **The composer is read before the laid loops**, so a pair the composer
/// rule refused before 2026-12-24 refuses in the sentence it had: two
/// composers of two sums, over loads whose laid loops part too.
///
/// Perturbation: read the laid loops first and the refusal is theirs.
/// Watched.
#[test]
fn the_composer_is_read_before_the_laid_loops() {
    let left = list(&[&laid("default", LAID_ONE, SUM_ONE, 8)]);
    let right = list(&[&laid("default", LAID_TWO, SUM_TWO, 8)]);
    let said = detail(&laid_under(
        (&file_loop(PATH_ONE, SUM_ONE), Some(&left)),
        (&file_loop(PATH_TWO, SUM_TWO), Some(&right)),
    ));
    assert!(
        said.starts_with(&format!("the loops differ: sha256 {SUM_ONE} names")),
        "{said}"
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
