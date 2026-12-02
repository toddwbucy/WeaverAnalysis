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
            r#""composer":{"binary":"worker","file":"wires.py","sha256":"other"}"#,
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
