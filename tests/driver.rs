//! conforms: analysis-summary-reports-the-run-and-its-conditions
//! conforms: analysis-reconstruction-follows-recorded-election
//! conforms: analysis-preload-validates-before-opener
//! conforms: analysis-diagnostic-requires-distinct-destination
//! conforms: analysis-derive-uses-explicit-destination
//! conforms: analysis-preload-reports-effective-selection
//! conforms: analysis-parse-skips-the-unknown
//! conforms: analysis-derives-no-absent-member
//! conforms: analysis-election-declares-what-follows
//! conforms: analysis-projection-splices-verbatim
//! conforms: analysis-sequence-order-preserved
//! conforms: analysis-seal-ends-the-preload
//! conforms: analysis-declaration-derives-from-the-record
//!
//! The driver half's watches, per `weaver-analysis-Spec` section 6, each
//! naming its perturbation. The fixtures are real records: the smoke-loop1
//! cell-q8 serving trace the null replay of 2026-08-31 certified against,
//! carried verbatim.

use weaver_analysis::project::{Distillate, project_beside, render_opener_for};
use weaver_analysis::selection::{Election, Mode};
use weaver_analysis::{AnalystInputs, DeriveRefusal, Event, parse_record};

const SOURCE: &str = include_str!("fixtures/serving-source.ndjson");

/// A derived declaration read back as the TOML value it is, so an assertion
/// reads a member's value rather than one spelling of it.
/// The distillates of a record that crosses whole under the diagnostic election,
/// by the road `preload` takes.
fn project(events: &[Event]) -> Vec<Distillate> {
    let rule = Election::diagnostic();
    project_beside(events, events, None, &rule, Mode::Diagnostic).distillates
}

fn declared(text: &str) -> toml::Table {
    text.parse().expect("the derived declaration is TOML")
}

fn at<'a>(table: &'a toml::Table, path: &str) -> &'a toml::Value {
    let mut parts = path.split('.');
    let mut value = &table[parts.next().expect("a path")];
    for part in parts {
        value = match part.parse::<usize>() {
            Ok(index) => &value[index],
            Err(_) => &value[part],
        };
    }
    value
}

fn inputs() -> AnalystInputs {
    AnalystInputs {
        destination: "s-diagnostic".to_string(),
        devices: vec![0],
        readout: false,
        field_depth: None,
        surprisal: false,
    }
}

/// **The parse skips a kind and a payload member it does not know, and
/// neither decides a grouping.** An invented kind and an invented member
/// land in the record and the projection is byte-identical to the
/// projection without them.
///
/// Perturbation: refuse a payload member the parse does not know and the
/// salted request line vanishes from the projection, the count moving.
/// Watched under exactly that addition.
#[test]
fn an_invented_kind_and_member_move_no_grouping() {
    let clean: Vec<String> = project(&parse_record(SOURCE))
        .iter()
        .map(|d| d.frame().to_string())
        .collect();
    let salted = format!(
        "{}{}{}",
        r#"{"session":"s-karl-1","run":"r-x","sequence":"90","kind":"invented.kind","subsystem":"harness","payload":{"who":"knows"}}"#,
        "\n",
        SOURCE.replacen(
            r#""payload": {"rendered"#,
            r#""payload": {"invented_member": 7, "rendered"#,
            1
        ),
    );
    assert!(
        salted.contains(r#""invented_member": 7"#),
        "the salt landed in the source"
    );
    let salted: Vec<String> = project(&parse_record(&salted))
        .iter()
        .map(|d| d.frame().to_string())
        .collect();
    assert_eq!(clean, salted, "the unknown decides nothing");
}

/// **No absent member is derived.** A record whose `model.output` carries
/// no capacity refuses the derivation naming the member, rather than
/// computing one from the members beside it or defaulting.
///
/// Perturbation: default the absent capacity in `derive` and the refusal
/// disappears. Watched under exactly that change.
#[test]
fn an_absent_member_refuses_rather_than_derives() {
    let without: String = SOURCE
        .lines()
        .filter(|l| !l.contains(r#""kind": "model.output""#))
        .collect::<Vec<_>>()
        .join("\n");
    let refused = weaver_analysis::derive(&parse_record(&without), &inputs());
    assert_eq!(
        refused,
        Err(DeriveRefusal::MemberAbsent {
            member: "tunable-values.context-capacity"
        }),
        "absence refuses naming the member"
    );
}

/// **A member the record spells two ways refuses naming the member**,
/// disagreement being the operator's question and never a pick.
#[test]
fn a_disagreeing_member_refuses_rather_than_picks() {
    let salted = format!(
        "{}\n{}",
        SOURCE.trim_end(),
        r#"{"session":"s-karl-1","run":"2026-08-29T21:50:19.925Z-karl-93ebb51980edc046","sequence":"90","kind":"model.measurement","subsystem":"spu.decoder","payload":{"model":"/other/artifact.gguf","input_tokens":[],"output_tokens":[1],"weights_hash":"x"}}"#,
    );
    let refused = weaver_analysis::derive(&parse_record(&salted), &inputs());
    assert!(
        matches!(
            refused,
            Err(DeriveRefusal::MemberDisagrees {
                member: "model-binding.artifact",
                ..
            })
        ),
        "disagreement refuses naming the member: {refused:?}"
    );
}

/// **A derived declaration carries no `trace-sink` table.** The agent's
/// trace streams out of its admin service to Weaver Web, the declaration
/// grammar dropped the table, and admin refuses a declaration naming it
/// (WeaverAgent act S), so a derivation writing one would be refused whole.
///
/// Perturbation: put the `trace-sink` insert back in `src/declare.rs` and
/// this fails, as does the pinned surrogate fixture. Watched under exactly
/// that change.
#[test]
fn a_derived_declaration_carries_no_trace_sink() {
    let declaration =
        weaver_analysis::derive(&parse_record(SOURCE), &inputs()).expect("the record is whole");
    assert!(
        !declared(&declaration).contains_key("trace-sink"),
        "a derived declaration carries no trace-sink table: {declaration}"
    );
    assert!(
        !declaration.contains("trace-sink"),
        "nothing names a trace sink: {declaration}"
    );
}

/// **A record holding two sessions or two runs refuses before any member
/// is read**: two sessions are two records concatenated, and a second run
/// seats its prefix again, so a derivation over either would compose a
/// declaration from a mixture no run declared.
#[test]
fn a_mixed_record_refuses_on_the_envelope() {
    let two_runs = format!(
        "{}\n{}",
        SOURCE.trim_end(),
        r#"{"session":"s-karl-1","run":"r-2","sequence":"0","kind":"load","subsystem":"harness","payload":{"tee":{"all_kinds":true}}}"#,
    );
    let refused = weaver_analysis::derive(&parse_record(&two_runs), &inputs());
    assert!(
        matches!(
            refused,
            Err(DeriveRefusal::MemberDisagrees { member: "run", .. })
        ),
        "a second run refuses on the envelope: {refused:?}"
    );
    let two_sessions = SOURCE.replacen("s-karl-1", "s-other", 1);
    let refused = weaver_analysis::derive(&parse_record(&two_sessions), &inputs());
    assert!(
        matches!(
            refused,
            Err(DeriveRefusal::MemberDisagrees {
                member: "session",
                ..
            })
        ),
        "a second session refuses on the envelope: {refused:?}"
    );
}

/// **The election declares what follows**: the stream carries no kind the
/// opener did not name, read against a record that holds plenty of others.
///
/// Perturbation: project every kind and the set widens past the opener.
/// Watched under exactly that change.
#[test]
fn no_kind_crosses_past_the_election() {
    let opener: serde_json::Value =
        serde_json::from_str(&render_opener_for("s-karl-1", &Election::diagnostic())).unwrap();
    let elected: Vec<&str> = opener["election"]["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["kind"].as_str().unwrap())
        .collect();
    for distillate in project(&parse_record(SOURCE)) {
        let frame: serde_json::Value = serde_json::from_str(distillate.frame()).unwrap();
        let kind = frame["envelope"]["kind"].as_str().unwrap();
        assert!(elected.contains(&kind), "{kind} crossed past the election");
    }
    assert_eq!(
        project(&parse_record(SOURCE)).len(),
        14,
        "one load, the prefix, two turns' messages, requests, outputs, measurements and closes"
    );
    // Of an answer the size of its context crosses, and none of its text.
    let output = project(&parse_record(SOURCE))
        .iter()
        .map(|distillate| serde_json::from_str(distillate.frame()).unwrap())
        .find(|frame: &serde_json::Value| frame["envelope"]["kind"] == "model.output")
        .expect("an output crossed");
    let pairs = output["pairs"].as_object().unwrap();
    assert!(pairs["capacity"].is_u64() && pairs.len() == 1, "{output}");
}

/// **The engine's name and build cross, and what a loop asked for by name**,
/// and none of what stands beside either. A record that names no engine gives
/// the pairs it has.
///
/// Perturbation: leave any of the four out of the election, or elect the whole
/// member that holds it, and this fails.
#[test]
fn a_replay_is_told_the_engine_and_the_asks() {
    let engine = r#"{"backend":"b","mechanism":"m","build":{"ggml_version":"1","ggml_commit":"c","libraries":[1]}}"#;
    let with = |engine: &str| format!(r#"{{"model":"m","output_tokens":[1]{engine}}}"#);
    let record = [
        line(
            "r",
            1,
            "model.measurement",
            Some("t-1"),
            &with(&format!(r#","engine":{engine}"#)),
        ),
        line(
            "r",
            2,
            "loop.ask",
            Some("t-1"),
            r#"{"ask":"recall","value":{"words":"private"}}"#,
        ),
        line("r", 3, "model.measurement", Some("t-2"), &with("")),
    ]
    .concat();
    let pairs: Vec<serde_json::Value> = project(&parse_record(&record))
        .iter()
        .map(|one| serde_json::from_str::<serde_json::Value>(one.frame()).unwrap()["pairs"].clone())
        .collect();
    let drawn = serde_json::json!({"model": "m", "output_tokens": [1]});
    let mut told = drawn.clone();
    for (path, value) in [
        ("engine.backend", "b"),
        ("engine.build.ggml_version", "1"),
        ("engine.build.ggml_commit", "c"),
    ] {
        told[path] = value.into();
    }
    assert_eq!(pairs, [told, serde_json::json!({"ask": "recall"}), drawn]);
}

/// **The projection splices verbatim.** Values a re-encoding would change -
/// an exponent spelling, a float at full precision, an integer past 2^53 -
/// cross byte-identical into the distillate's frame.
///
/// Perturbation: re-encode a parsed value in `project` and the exponent
/// spelling collapses. Watched under exactly that change.
#[test]
fn the_projection_splices_the_records_own_bytes() {
    let record = concat!(
        r#"{"session":"s-1","run":"r-1","turn":"t-1","sequence":"4","kind":"model.request","subsystem":"spu.decoder","#,
        r#""payload":{"rendered":"x","template":"y","sampling":{"seed":14458752852352082704,"temperature":0.699999988079071,"odd":1e3}}}"#,
    );
    let distillates = project(&parse_record(record));
    let frame = distillates[0].frame();
    assert!(
        frame.contains(
            r#""sampling":{"seed":14458752852352082704,"temperature":0.699999988079071,"odd":1e3}"#
        ),
        "the record's own spellings cross: {frame}"
    );
}

/// **Sequence order is preserved**: distillates leave in the record's
/// landing order, never sorted and never grouped before sending.
///
/// Perturbation: sort the projection by kind and the interleaving of
/// requests and measurements collapses. Watched under exactly that change.
#[test]
fn distillates_leave_in_landing_order() {
    let kinds: Vec<String> = project(&parse_record(SOURCE))
        .iter()
        .map(|d| {
            let frame: serde_json::Value = serde_json::from_str(d.frame()).unwrap();
            frame["envelope"]["kind"].as_str().unwrap().to_string()
        })
        .collect();
    // The election carries the four message kinds since 2026-09-06, per
    // Spec section 3, so the interleaving holds the prefix and the turns'
    // messages beside the requests and measurements, in landing order.
    assert_eq!(
        kinds,
        vec![
            "load",
            "message.system",
            "message.user",
            "model.request",
            "model.output",
            "model.measurement",
            "message.assistant",
            "turn.closed",
            "message.user",
            "model.request",
            "model.output",
            "model.measurement",
            "message.assistant",
            "turn.closed",
        ],
        "the record's own interleaving"
    );
}

/// **The seal ends the preload**: one empty JSON object on its own line
/// after the last distillate, `{}` canonically and never a blank line.
///
/// Perturbation: substitute a blank line for the seal and this fails, a
/// blank line being framing residue the custodian does not read as a seal.
/// Watched under exactly that change.
#[test]
fn the_seal_is_an_empty_object_on_its_own_line() {
    let events = parse_record(SOURCE);
    let mut wire: Vec<u8> = Vec::new();
    {
        let mut sender =
            weaver_analysis::preload::open_with(&mut wire, "s-karl-1", &Election::diagnostic())
                .unwrap();
        for distillate in &project(&events) {
            sender.send(distillate).unwrap();
        }
        sender.seal().unwrap();
    }
    let text = String::from_utf8(wire).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 16, "opener, fourteen distillates, the seal");
    assert_eq!(*lines.last().unwrap(), "{}", "the seal's one spelling");
    let opener: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(opener["session"], "s-karl-1", "the election opens the flow");
}

/// **The declaration derives from the record, correct to the run and never
/// to the analyst's memory.** Every source-run fact of the real record
/// lands in the derived declaration: the artifact, the seed the run
/// declared, the bounds, and the seated prefix verbatim.
///
/// Perturbation: fill the seed from a constant instead of the record and
/// the assertion fails on the recorded value. Watched under exactly that
/// change.
#[test]
fn the_declaration_derives_every_source_run_fact() {
    let declaration =
        weaver_analysis::derive(&parse_record(SOURCE), &inputs()).expect("the record is whole");
    let d = declared(&declaration);
    assert_eq!(
        at(&d, "spu-instruction.decoder.model-binding.artifact").as_str(),
        Some("/bulk-store/weaver-testing/cross-precision-repro/qwen2.5-0.5b-instruct-q8_0.gguf")
    );
    let tunable = "spu-instruction.decoder.tunable-values";
    assert_eq!(
        at(&d, &format!("{tunable}.seed")).as_integer(),
        Some(451234785645)
    );
    assert_eq!(
        at(&d, &format!("{tunable}.context-capacity")).as_integer(),
        Some(16384)
    );
    assert_eq!(
        at(&d, &format!("{tunable}.max-tokens-per-turn")).as_integer(),
        Some(1024)
    );
    assert_eq!(at(&d, "binding-kind").as_str(), Some("diagnostic"));
    // **The declaration carries no identity**, per `weaver-types-Spec`
    // section 2: the replay's identity is the preloaded record's own, and the
    // agent's parse refuses an identity in the declaration by name, though the
    // record holds a seated prefix to copy. Perturbation: restore the
    // `identity` insert in `src/declare.rs` and this fails, as does the
    // pinned surrogate fixture. Watched under exactly that change.
    assert!(SOURCE.contains("You are Karl"), "the record holds a prefix");
    assert!(
        !at(&d, "spu-instruction.decoder")
            .as_table()
            .is_some_and(|decoder| decoder.contains_key("identity")),
        "a diagnostic declaration carries no identity: {declaration}"
    );
    assert!(
        !declaration.contains("You are Karl"),
        "nothing of the prefix is written: {declaration}"
    );
    assert!(
        !d.contains_key("gate-instruction"),
        "a diagnostic declaration carries no gate"
    );

    // A destination holding TOML-significant characters crosses as the
    // value it is rather than as markup. It is the one free string of the
    // analyst's the declaration still carries.
    let hostile = AnalystInputs {
        destination: "s-x = \"{y}\" [z]".to_string(),
        ..inputs()
    };
    let declaration =
        weaver_analysis::derive(&parse_record(SOURCE), &hostile).expect("the record is whole");
    assert_eq!(
        at(&declared(&declaration), "session").as_str(),
        Some("s-x = \"{y}\" [z]"),
        "a TOML-significant destination stays a value: {declaration}"
    );
}

/// **A character the record escapes as a surrogate pair crosses as that
/// character**, the declaration being written by the toml crate rather than
/// respelled from the JSON: a respelling copied `\ud83d\ude00` as two escapes
/// TOML refuses. The artifact path is the record's one free string the
/// declaration carries, so the pair rides in it. The derived text is pinned
/// byte for byte in `fixtures/derived-surrogate.toml`, which the suite
/// repository's grammar test reads as TOML 1.0.
///
/// Perturbation: carry the artifact as its JSON text rather than its decoded
/// value and the pinned bytes and the character both fail. Watched under
/// exactly that change.
#[test]
fn a_surrogate_pair_crosses_as_its_character() {
    let source = SOURCE.replace("q8_0.gguf", "q8_0 \\ud83d\\ude00.gguf");
    assert_ne!(source, SOURCE, "the escape landed in the record");
    let declaration =
        weaver_analysis::derive(&parse_record(&source), &inputs()).expect("the record is whole");
    assert_eq!(declaration, include_str!("fixtures/derived-surrogate.toml"));
    assert!(
        at(
            &declared(&declaration),
            "spu-instruction.decoder.model-binding.artifact"
        )
        .as_str()
        .is_some_and(|t| t.ends_with("q8_0 \u{1F600}.gguf")),
        "{declaration}"
    );
}

/// **The declaration carries no `permission-mode`**, per `weaver-analysis-Spec`
/// section 3's fixed values: the agent retired the member on 2026-10-16 and its
/// declaration parse refuses it by name, so a derivation that wrote it would be
/// refused whole. `tool-set` remains the one fixed spelling.
///
/// Perturbation: restore the `permission-mode` insert in `src/declare.rs` and
/// this fails, as does the pinned surrogate fixture. Watched under exactly that
/// change.
#[test]
fn the_declaration_carries_no_retired_permission_mode() {
    let declaration =
        weaver_analysis::derive(&parse_record(SOURCE), &inputs()).expect("the record is whole");
    let table = declared(&declaration);
    assert!(
        table.get("permission-mode").is_none(),
        "the retired member is not written: {declaration}"
    );
    assert_eq!(
        at(&table, "tool-set").as_array().map(Vec::len),
        Some(0),
        "{declaration}"
    );
}

/// **A recorded seed the declaration's integer cannot hold refuses the
/// derivation, naming the member**, per `determinism-matrix-Spec` section 4's
/// declared-seed domain of 0 to `i64::MAX`: written as it stands it is a
/// declaration the stack's parser refuses, and derive answered it as whole.
///
/// Perturbation: read the number as a float where it is no `i64`, and drop
/// the seed's integer check, and this derives. Watched under exactly that
/// change.
#[test]
fn a_seed_past_the_declarations_integer_refuses() {
    let source = SOURCE.replace("451234785645", "9223372036854775808");
    assert_ne!(source, SOURCE, "the seed landed in the record");
    match weaver_analysis::derive(&parse_record(&source), &inputs()) {
        Err(DeriveRefusal::MemberUncarried { member, met }) => {
            assert_eq!(member, "tunable-values.seed");
            assert_eq!(met, "9223372036854775808");
        }
        other => panic!("a seed past i64::MAX refuses naming the member, got {other:?}"),
    }
}

/// **No number is declared as the nearest float to it**: a capacity and a
/// per-turn ceiling that are no integer refuse naming the member and the
/// number as spelled, as the seed does. Until 2026-12-26 each was declared as
/// `16384.0`, a value the record does not carry.
///
/// Perturbation: read the number as a float where it is no `i64` and this
/// derives.
#[test]
fn a_number_that_is_no_integer_is_not_declared() {
    for (key, member) in [
        ("capacity", "tunable-values.context-capacity"),
        ("max_tokens", "tunable-values.max-tokens-per-turn"),
    ] {
        let mut source = String::new();
        let mut landed = 0;
        for line in SOURCE.lines() {
            let mut line = line.to_owned();
            if let Some(at) = line.find(&format!(r#""{key}""#)) {
                let digits = line[at..].find(|c: char| c.is_ascii_digit()).unwrap() + at;
                let end = line[digits..].find(|c: char| !c.is_ascii_digit()).unwrap() + digits;
                line.replace_range(digits..end, "16384.000000000000001");
                landed += 1;
            }
            source.push_str(&line);
            source.push('\n');
        }
        assert!(landed > 0, "the {key} landed in the record");
        match weaver_analysis::derive(&parse_record(&source), &inputs()) {
            Err(DeriveRefusal::MemberUncarried { member: named, met }) => {
                assert_eq!(named, member);
                assert_eq!(met, "16384.000000000000001");
            }
            other => panic!("{key} refuses naming the member, got {other:?}"),
        }
    }
}

// A real CLI process whose standard output is the preload's channel, as
// Weaver Web carries it. Refusals must write nothing there: a custodian's
// prior holdings therefore cannot meet a new opener.
struct Door {
    dir: std::path::PathBuf,
}

impl Door {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "e1-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir).unwrap();
        Self { dir }
    }

    fn invoke(&self, record: &str, args: &[&str]) -> std::process::Output {
        std::fs::write(self.dir.join("record"), record).unwrap();
        std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .arg("preload")
            .arg(self.dir.join("record"))
            .arg("-")
            .args(args)
            .output()
            .unwrap()
    }

    /// The stream as the channel received it, and the report, which rides
    /// standard error so the channel carries the stream and nothing else.
    /// What the record held and the crate does not know follows the report
    /// on a line of its own, where there is any.
    fn loaded(record: &str, args: &[&str]) -> (Vec<String>, serde_json::Value) {
        let door = Self::new();
        let result = door.invoke(record, args);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let wire = String::from_utf8(result.stdout).expect("the stream is UTF-8");
        let report = String::from_utf8(result.stderr).expect("the report is UTF-8");
        let lines: Vec<&str> = report.lines().collect();
        assert!(
            lines.len() == 1 || (lines.len() == 2 && lines[1].starts_with(r#"{"dropped":["#)),
            "one report line, then the dropped members': {report}"
        );
        (
            wire.lines().map(str::to_string).collect(),
            serde_json::from_str(lines[0]).unwrap(),
        )
    }

    fn refuses(record: &str, args: &[&str], reason: &str) {
        let door = Self::new();
        let result = door.invoke(record, args);
        assert!(!result.status.success(), "refusal required: {args:?}");
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            error.contains(reason),
            "{args:?}: {error}, expected {reason}"
        );
        assert!(
            result.stdout.is_empty(),
            "a refusal wrote to the custodian's channel; existing holdings could be retired: {args:?}"
        );
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn line(run: &str, sequence: u64, kind: &str, turn: Option<&str>, payload: &str) -> String {
    format!(
        "{{\"session\":\"source\",\"run\":{run:?},\"sequence\":\"{sequence}\",\"kind\":{kind:?},\"turn\":{},\"subsystem\":\"harness\",\"wall_ms\":0,\"monotonic_ns\":0,\"payload\":{payload}}}\n",
        serde_json::json!(turn)
    )
}

fn selection_record(rule: &str, run: &str) -> String {
    [
        line(run, 0, "load", None, &format!("{{\"tee\":{rule}}}")),
        line(
            run,
            1,
            "message.system",
            None,
            r#"{"role":"system","future":{"z":1.00, "a":1e3},"content":"identity"}"#,
        ),
        line(
            run,
            2,
            "future.kind",
            Some("t-1"),
            r#"{"future":{"raw":{"z":1.00, "a":1e3},"null":null,"empty":""},"other":42}"#,
        ),
        line(
            run,
            3,
            "message.user",
            Some("t-1"),
            r#"{"role":"user","content":"hello"}"#,
        ),
        line(run, 4, "turn.closed", Some("t-1"), "{}"),
    ]
    .concat()
}

const RAW_RULE: &str = r#"{"all_kinds":false,"keys":[{"kind":"future.kind","paths":["future.raw","future.null","future.empty","future.absent"]},{"kind":"future.kind","paths":["other"]}]}"#;

/// The record's next run restoring the previous run's save point at its last
/// event, sequence 4, as a serving load does: the rebuild follows the lineage,
/// so a run that names none would stand empty and leave the previous run off
/// the chain (Spec section 4).
fn following(record: String, previous: &str) -> String {
    record.replacen(
        "{\"tee\":",
        &format!(
            "{{\"lineage\":{{\"save_point\":\"sp\",\"run\":{previous:?},\"sequence\":4,\"turn\":1,\"named_at_restore\":false}},\"tee\":"
        ),
        1,
    )
}

/// Perturbations: restore the fixed default, drop unknown elected material,
/// suppress the system exception, or merge/sort duplicate-kind entries.
/// Each changes a separately asserted reading of the actual CLI wire.
#[test]
fn recorded_selection_preserves_unknown_raw_values_and_first_match() {
    let record = selection_record(RAW_RULE, "r-one");
    let (wire, _) = Door::loaded(&record, &[]);
    assert_eq!(wire.len(), 4, "opener, turnless system, future kind, seal");
    let opener: serde_json::Value = serde_json::from_str(&wire[0]).unwrap();
    assert_eq!(
        opener["election"],
        serde_json::from_str::<serde_json::Value>(RAW_RULE).unwrap()
    );
    let system: serde_json::Value = serde_json::from_str(&wire[1]).unwrap();
    assert_eq!(system["envelope"]["kind"], "message.system");
    assert!(
        wire[1].contains(r#""future":{"z":1.00, "a":1e3}"#),
        "whole system payload crosses under every rule"
    );
    let future: serde_json::Value = serde_json::from_str(&wire[2]).unwrap();
    assert_eq!(future["envelope"]["kind"], "future.kind");
    assert_eq!(future["envelope"]["session"], "source");
    let pairs = future["pairs"].as_object().unwrap();
    assert_eq!(pairs.len(), 3);
    assert!(!pairs.contains_key("future.absent"));
    assert_eq!(pairs.get("future.null"), Some(&serde_json::Value::Null));
    assert_eq!(pairs.get("future.empty"), Some(&serde_json::json!("")));
    assert!(
        !pairs.contains_key("other"),
        "later duplicate kind is shadowed"
    );
    assert!(wire[2].contains(r#""future.raw":{"z":1.00, "a":1e3}"#));
    assert_eq!(wire[3], "{}");

    // Reverse conflicting duplicate kinds: first-match must reverse too.
    let reversed = r#"{"all_kinds":false,"keys":[{"kind":"future.kind","paths":["other"]},{"kind":"future.kind","paths":["future.raw"]}]}"#;
    let (wire, _) = Door::loaded(&selection_record(reversed, "r-one"), &[]);
    let future: serde_json::Value = serde_json::from_str(&wire[2]).unwrap();
    assert_eq!(future["pairs"], serde_json::json!({"other":42}));
}

#[test]
fn all_kinds_and_empty_restrictive_rules_keep_the_system_exception() {
    for (all, expected) in [(true, 5), (false, 1)] {
        let rule = format!(r#"{{"all_kinds":{all},"keys":[]}}"#);
        let (wire, report) = Door::loaded(&selection_record(&rule, "r-one"), &[]);
        assert_eq!(wire.len(), expected + 2);
        assert_eq!(report["preloaded"], expected);
        let mut systems = 0;
        for frame in &wire[1..wire.len() - 1] {
            let frame: serde_json::Value = serde_json::from_str(frame).unwrap();
            if frame["envelope"]["kind"] == "message.system" {
                systems += 1;
                assert_eq!(frame["pairs"].as_object().unwrap().len(), 3);
            } else {
                assert_eq!(frame["pairs"], serde_json::json!({}));
            }
        }
        assert_eq!(systems, 1);
    }
}

/// Refusal coverage is against a live listening socket, including every
/// evidence class, not an unavailable pathname that could hide an early dial.
/// Perturbations: validate after opening, default missing evidence, or accept
/// a source-named cut / diagnostic destination.
#[test]
fn every_preflight_refusal_leaves_the_door_untouched() {
    let good = selection_record(RAW_RULE, "r-one");
    for (args, reason) in [
        (vec!["--unknown"], "unknown"),
        (vec!["--diagnostic", "--diagnostic"], "repeated"),
        (vec!["--as", ""], "nonempty"),
        (vec!["--as"], "takes"),
        (vec!["--through"], "takes"),
        (vec!["--through", "bad"], "colon"),
        (vec!["--through", "r-one:bad"], "number"),
        (vec!["--through", "absent:1", "--as", "branch"], "no run"),
        (vec!["--through", "r-one:9", "--as", "branch"], "no turn"),
        (vec!["--through", "r-one:1"], "distinct"),
        (vec!["--through", "r-one:1", "--as", "source"], "distinct"),
        (vec!["--diagnostic"], "distinct"),
        (vec!["--diagnostic", "--as", "source"], "distinct"),
        (vec!["--diagnostic", "--as", ""], "nonempty"),
    ] {
        Door::refuses(&good, &args, reason);
    }
    // An empty record holds no line of either form, and refuses as the
    // input it is, per `weaver-analysis-Spec` section 2 as of 2026-12-21.
    Door::refuses("", &[], "holds no line of either form");
    Door::refuses(
        &good.replace("turn.closed", "turn.started"),
        &["--through", "r-one:1", "--as", "branch"],
        "without its close",
    );
    Door::refuses(
        &good.replacen("source", "another", 1),
        &[],
        "one nonempty source",
    );
    Door::refuses(&good.replace("source", ""), &[], "one nonempty source");
    Door::refuses(
        &good.lines().skip(1).collect::<Vec<_>>().join("\n"),
        &[],
        "governing load",
    );
    for bad in [
        "null",
        "{}",
        r#"{"all_kinds":false}"#,
        r#"{"keys":[]}"#,
        r#"{"all_kinds":"true","keys":[]}"#,
        r#"{"all_kinds":false,"keys":[{"kind":"x"}]}"#,
        r#"{"all_kinds":false,"keys":[{"paths":[]}]}"#,
        r#"{"all_kinds":false,"keys":[{"kind":"x","paths":[1]}]}"#,
    ] {
        Door::refuses(&selection_record(bad, "r-one"), &[], "malformed");
    }
    Door::refuses(
        &good.replacen(&format!(r#""tee":{RAW_RULE}"#), "", 1),
        &[],
        "lacks tee",
    );
    let changed = selection_record(r#"{"all_kinds":true,"keys":[]}"#, "r-two");
    Door::refuses(
        &format!("{good}{}", following(changed.clone(), "r-one")),
        &[],
        "different effective",
    );
    Door::refuses(
        &format!("{good}{}", changed.replace("r-two", "r-one")),
        &[],
        "conflicting duplicate",
    );
    let reversed = r#"{"all_kinds":false,"keys":[{"kind":"future.kind","paths":["other"]},{"kind":"future.kind","paths":["future.raw","future.null","future.empty","future.absent"]}]}"#;
    Door::refuses(
        &format!(
            "{good}{}",
            following(selection_record(reversed, "r-two"), "r-one")
        ),
        &[],
        "different effective",
    );
}

#[test]
fn effective_rules_ignore_only_irrelevant_order_and_the_cut_bounds_evidence() {
    let rule = r#"{"all_kinds":false,"keys":[{"kind":"future.kind","paths":["future.raw","future.null"]},{"kind":"message.user","paths":["content","role"]}]}"#;
    let equivalent = r#"{"all_kinds":false,"keys":[{"kind":"message.user","paths":["role","content","role"]},{"kind":"future.kind","paths":["future.null","future.raw"]},{"kind":"future.kind","paths":["shadow"]}]}"#;
    let first = selection_record(rule, "r-one");
    let (wire, _) = Door::loaded(
        &format!(
            "{first}{}",
            following(selection_record(equivalent, "r-two"), "r-one")
        ),
        &[],
    );
    assert_eq!(wire.len(), 8, "three events per run");
    let changed = selection_record(r#"{"all_kinds":true,"keys":[]}"#, "r-two");
    let (wire, _) = Door::loaded(
        &format!("{first}{changed}"),
        &["--through", "r-one:1", "--as", "branch"],
    );
    assert_eq!(wire.len(), 5);
    for frame in &wire[1..wire.len() - 1] {
        let value: serde_json::Value = serde_json::from_str(frame).unwrap();
        assert_eq!(value["envelope"]["session"], "branch");
        assert_eq!(value["envelope"]["run"], "r-one");
    }
    // Diagnostic selection can cross differing source elections, without
    // claiming those holdings reproduce the original session's state.
    let (_, report) = Door::loaded(
        &format!("{first}{changed}"),
        &["--diagnostic", "--as", "diagnostic"],
    );
    assert_eq!(report["preloaded"], 8);
}

/// **A record past the bound is refused with a word**, and one that does not
/// open with another. The file is a hole and holds nothing on the disk.
///
/// Perturbation: raise the bound, or leave either word out, and this fails.
#[test]
fn a_preload_refuses_a_record_past_its_bound() {
    let door = Door::new();
    let path = door.dir.join("large");
    let ask = |held: Option<u64>| {
        if let Some(held) = held {
            std::fs::File::create(&path).unwrap().set_len(held).unwrap();
        }
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(["preload".as_ref(), path.as_os_str(), "-".as_ref()])
            .output()
            .unwrap();
        assert!(!out.status.success() && out.stdout.is_empty());
        serde_json::from_slice::<serde_json::Value>(&out.stderr).unwrap()
    };
    assert_eq!(ask(None)["reason"], "record_not_read");
    let refusal = ask(Some(268_435_457));
    assert_eq!(refusal["reason"], "record_past_bound");
    let why = refusal["analysis_refusal"].as_str().unwrap();
    assert!(why.contains("large holds 268435457 bytes"), "{why}");
    assert!(why.contains("at most 268435456 bytes"), "{why}");
}

/// **`-` is standard input, whatever file of that name stands there**, so the
/// size of that file is not asked.
///
/// Perturbation: ask the size of every operand, and this fails.
#[test]
fn a_file_named_as_standard_input_is_not_measured() {
    let door = Door::new();
    let file = std::fs::File::create(door.dir.join("-")).unwrap();
    file.set_len(268_435_457).unwrap();
    let record = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/serving-source.ndjson"
    );
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["preload", "-", "-"])
        .current_dir(&door.dir)
        .stdin(std::fs::File::open(record).unwrap())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && !out.stdout.is_empty(), "{said}");
}

/// Report assertions use independently stated expectations for BOTH modes;
/// falsifying any member fails here even if the wire is otherwise valid.
#[test]
fn the_report_names_the_selection_that_crossed() {
    let recorded: serde_json::Value = serde_json::from_str(RAW_RULE).unwrap();
    let diagnostic = serde_json::json!({"all_kinds":false,"keys":[
        {"kind":"load","paths":["tee","turn_context"]},
        {"kind":"model.request","paths":["rendered","template","sampling"]},
        {"kind":"model.measurement","paths":["input_tokens","output_tokens","model","weights_hash","engine.backend","engine.build.ggml_version","engine.build.ggml_commit"]},
        {"kind":"model.output","paths":["capacity"]},
        {"kind":"loop.ask","paths":["ask"]},
        {"kind":"message.system","paths":["role","content"]},
        {"kind":"message.user","paths":["role","content"]},
        {"kind":"message.assistant","paths":["role","content"]},
        {"kind":"message.tool_result","paths":["role","content"]},
        {"kind":"flush","paths":["resident_before","resident_after"]},
        {"kind":"elision","paths":["from","to","resident_before","resident_after"]},
        {"kind":"fault","paths":["case"]},
        {"kind":"recall","paths":["ask","returned","count","seated","omitted"]},
        {"kind":"turn.closed","paths":[]}
    ]});
    for (args, mode, destination, election, count) in [
        (vec![], "recorded", "source", recorded.clone(), 2),
        (vec!["--as", "branch"], "recorded", "branch", recorded, 2),
        (
            vec!["--diagnostic", "--as", "diagnostic"],
            "diagnostic",
            "diagnostic",
            diagnostic,
            4,
        ),
    ] {
        let (wire, report) = Door::loaded(&selection_record(RAW_RULE, "r-one"), &args);
        let stream: String = wire.iter().map(|frame| format!("{frame}\n")).collect();
        let sha = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&stream));
        assert_eq!(
            report,
            serde_json::json!({"mode":mode,"source_session":"source","destination_session":destination,"session":destination,"election":election,"preloaded":count,"sealed":true,"bytes":stream.len(),"sha256":sha,"feeds":[{"form":"record"}]})
        );
        let opener: serde_json::Value = serde_json::from_str(&wire[0]).unwrap();
        assert_eq!(
            opener,
            serde_json::json!({"session":destination,"election":election})
        );
        assert_eq!(wire.len(), count + 2);
        for frame in &wire[1..wire.len() - 1] {
            let event: serde_json::Value = serde_json::from_str(frame).unwrap();
            assert_eq!(event["envelope"]["session"], destination);
        }
        assert_eq!(wire.last().unwrap(), "{}");
    }
}

/// **A diagnostic preload carries the run's turn-context election on its
/// `load`**, per `weaver-analysis-Spec` section 3: the replay's identity step
/// reads `turn_context` from the `load` in the replay answer, and under
/// `independent` a flush owes no recall, so a `load` landed without it refuses
/// such a run at identity. A `load` written before the member existed
/// projects as before, the elected path skipped where the event lacks it. Read
/// on the CLI wire and against WeaverAgent's own two-load record, whose runs
/// both name `independent`.
///
/// Perturbation: drop `turn_context` from the `load` entry of `ELECTION` and
/// the member is gone from both frames. Watched under exactly that change.
#[test]
fn a_diagnostic_preload_carries_the_turn_context_election() {
    let tee = r#"{"all_kinds":true,"keys":[]}"#;
    let record = [
        line(
            "r-one",
            0,
            "load",
            None,
            &format!(r#"{{"tee":{tee},"turn_context":"independent"}}"#),
        ),
        line(
            "r-one",
            1,
            "message.system",
            None,
            r#"{"role":"system","content":"identity"}"#,
        ),
        line(
            "r-one",
            2,
            "flush",
            None,
            r#"{"resident_before":9,"resident_after":1}"#,
        ),
        line(
            "r-one",
            3,
            "message.user",
            Some("t-1"),
            r#"{"role":"user","content":"hello"}"#,
        ),
        line("r-one", 4, "turn.closed", Some("t-1"), "{}"),
    ]
    .concat();
    let older = record.replace(r#","turn_context":"independent""#, "");
    assert_ne!(older, record, "the member left the older record");
    for (source, expected) in [
        (record, Some(serde_json::json!("independent"))),
        (older, None),
    ] {
        let (wire, _) = Door::loaded(&source, &["--diagnostic", "--as", "diagnostic"]);
        let load: serde_json::Value = serde_json::from_str(&wire[1]).unwrap();
        assert_eq!(load["envelope"]["kind"], "load");
        let pairs = load["pairs"].as_object().unwrap();
        assert!(pairs.contains_key("tee"), "{load}");
        assert_eq!(pairs.get("turn_context"), expected.as_ref(), "{load}");
    }
    let (wire, _) = Door::loaded(
        include_str!("fixtures/two-loads.ndjson"),
        &["--diagnostic", "--as", "diagnostic"],
    );
    let loads: Vec<serde_json::Value> = wire[1..wire.len() - 1]
        .iter()
        .map(|frame| serde_json::from_str::<serde_json::Value>(frame).unwrap())
        .filter(|frame| frame["envelope"]["kind"] == "load")
        .collect();
    assert_eq!(loads.len(), 2, "one load per run of the real record");
    for load in loads {
        assert_eq!(load["pairs"]["turn_context"], "independent", "{load}");
    }
}

/// Every distillate on the wire between the opener and the seal, as its run,
/// its sequence and its kind, in the order they crossed.
fn crossed(wire: &[String]) -> Vec<(String, u64, String)> {
    wire[1..wire.len() - 1]
        .iter()
        .map(|frame| {
            let frame: serde_json::Value = serde_json::from_str(frame).unwrap();
            let envelope = &frame["envelope"];
            (
                envelope["run"].as_str().unwrap().to_string(),
                envelope["sequence"].as_str().unwrap().parse().unwrap(),
                envelope["kind"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// The `state.write` frames that crossed, each as its key and value pairs.
fn writes(wire: &[String]) -> Vec<serde_json::Value> {
    wire[1..wire.len() - 1]
        .iter()
        .map(|frame| serde_json::from_str::<serde_json::Value>(frame).unwrap())
        .filter(|frame| frame["envelope"]["kind"] == "state.write")
        .map(|frame| frame["pairs"].clone())
        .collect()
}

const EVERY_KIND: &str = r#"{"all_kinds":true,"keys":[]}"#;

fn load_with(tee: &str, lineage: Option<&str>) -> String {
    match lineage {
        Some(lineage) => format!(r#"{{"lineage":{lineage},"tee":{tee}}}"#),
        None => format!(r#"{{"tee":{tee}}}"#),
    }
}

/// **A `state.write` crosses an ordinary reconstruction whole under every
/// election**, as the tee distills it, per `weaver-trace-Spec` section 11 and
/// `weaver-analysis-Spec` section 3: an election naming nothing, or naming the
/// kind with one path, still carries both pairs, spelled as the record spelled
/// them. A diagnostic preload keeps its own election and carries none. On main
/// the restrictive election preloaded nothing.
///
/// Perturbation: drop `state.write` from `project_with`'s whole-line rule and
/// the restrictive elections carry no write, or one pair. Watched under
/// exactly that change.
#[test]
fn a_state_write_crosses_whole_under_every_election() {
    let value = r#"{"z":1.00, "a":1e3}"#;
    for rule in [
        r#"{"all_kinds":false,"keys":[]}"#,
        r#"{"all_kinds":false,"keys":[{"kind":"state.write","paths":["key"]}]}"#,
        EVERY_KIND,
    ] {
        let record = [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line(
                "r-one",
                1,
                "state.write",
                Some("t-1"),
                &format!(r#"{{"key":"x","value":{value}}}"#),
            ),
            line("r-one", 2, "turn.closed", Some("t-1"), "{}"),
        ]
        .concat();
        let (wire, _) = Door::loaded(&record, &[]);
        assert_eq!(
            writes(&wire),
            vec![serde_json::json!({"key":"x","value":{"z":1.00,"a":1e3}})],
            "{rule}"
        );
        let write = wire
            .iter()
            .find(|frame| frame.contains(r#""kind":"state.write","sequence""#))
            .unwrap();
        assert!(write.contains(value), "the record's own spelling: {write}");
        let (wire, _) = Door::loaded(&record, &["--diagnostic", "--as", "diagnostic"]);
        assert!(writes(&wire).is_empty(), "the diagnostic election: {rule}");
    }
}

/// **A save point never crosses**, whatever the election, as the tee's
/// `distill` refuses it before consulting the election, per `weaver-trace-Spec`
/// section 11 and `weaver-analysis-Spec` section 3: not under `all_kinds`, not
/// under an election naming it, and not from WeaverAgent's real two-load record,
/// whose ordinary stream on main carried both its runs' `save_point` events.
///
/// Perturbation: let `save_point` through `project_with` and each case carries
/// it. Watched under exactly that change.
#[test]
fn a_save_point_never_crosses() {
    for rule in [
        EVERY_KIND,
        r#"{"all_kinds":false,"keys":[{"kind":"save_point","paths":["save_point"]}]}"#,
    ] {
        let record = [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line("r-one", 1, "turn.closed", Some("t-1"), "{}"),
            line(
                "r-one",
                2,
                "save_point",
                None,
                r#"{"save_point":"sp","run":"r-one","sequence":1,"turn":1,"name":"n"}"#,
            ),
            line("r-one", 3, "unload", None, "{}"),
        ]
        .concat();
        let (wire, _) = Door::loaded(&record, &[]);
        let kinds: Vec<String> = crossed(&wire).into_iter().map(|(_, _, k)| k).collect();
        assert!(
            !kinds.contains(&"save_point".to_string()),
            "{rule}: {kinds:?}"
        );
    }
    let (wire, _) = Door::loaded(include_str!("fixtures/two-loads.ndjson"), &[]);
    assert!(
        crossed(&wire)
            .iter()
            .all(|(_, _, kind)| kind != "save_point"),
        "the real record's save points stay home"
    );
}

/// **An admin act never crosses**, whatever the election, as the tee's
/// `distill` refuses it before consulting the election, per `weaver-trace-Spec`
/// sections 3 and 11 as of WeaverAgent #771 (2026-12-12) and
/// `weaver-analysis-Spec` section 3: not under `all_kinds`, which WeaverAgent's
/// real records elect, and not under an election naming it. The line stands
/// where the harness writes it, turnless and directly after `load`, and the
/// turnless `message.system` beside it crosses under both, so the stream is not
/// empty. On main the ordinary preload landed the act under both.
///
/// Perturbation: let `admin.act` through `project_with` and each case carries
/// it. Watched under exactly that change.
#[test]
fn an_admin_act_never_crosses() {
    let act = concat!(
        r#"{"act":"0123456789abcdef","verb":"load","command":"weaver-admin load a1","uid":0,"#,
        r#""answer":"loaded","run":"r-one","started_wall_ms":1795034790000,"#,
        r#""ended_wall_ms":1795034793500,"started_monotonic_ns":"1000000","#,
        r#""ended_monotonic_ns":"3501000000","boot":"0123abcd-0123-4567-89ab-0123456789ab"}"#,
    );
    for rule in [
        EVERY_KIND,
        r#"{"all_kinds":false,"keys":[{"kind":"admin.act","paths":["verb"]}]}"#,
    ] {
        let record = [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line("r-one", 1, "admin.act", None, act),
            line("r-one", 2, "message.system", None, r#"{"content":"x"}"#),
            line("r-one", 3, "turn.closed", Some("t-1"), "{}"),
            line("r-one", 4, "unload", None, "{}"),
        ]
        .concat();
        let (wire, _) = Door::loaded(&record, &[]);
        let kinds: Vec<String> = crossed(&wire).into_iter().map(|(_, _, k)| k).collect();
        assert!(
            kinds.contains(&"message.system".to_string()),
            "{rule}: the run crossed: {kinds:?}"
        );
        assert!(
            !kinds.contains(&"admin.act".to_string()),
            "{rule}: {kinds:?}"
        );
    }
}

/// **What a tool did to the files never crosses**, whatever the election, as
/// the tee never sends a `tool.files` to state
/// (`weaver-trace-Spec` section 11, `weaver-analysis-Spec` section 3). Until
/// 2027-01-01 its envelope crossed under both elections below, so a rebuilt
/// state held a line that a live one never does.
///
/// Perturbation: let `tool.files` through `distill` and each case carries it.
#[test]
fn a_tool_files_line_never_crosses() {
    let files = r#"{"name":"shell","call":"1","changed":[]}"#;
    for rule in [
        EVERY_KIND,
        r#"{"all_kinds":false,"keys":[{"kind":"tool.files","paths":["name"]}]}"#,
    ] {
        let record = [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line("r-one", 1, "message.system", None, r#"{"content":"x"}"#),
            line("r-one", 2, "tool.files", Some("t-1"), files),
            line("r-one", 3, "turn.closed", Some("t-1"), "{}"),
            line("r-one", 4, "unload", None, "{}"),
        ]
        .concat();
        let (wire, _) = Door::loaded(&record, &[]);
        let kinds: Vec<String> = crossed(&wire).into_iter().map(|(_, _, k)| k).collect();
        assert!(kinds.contains(&"message.system".to_string()), "{kinds:?}");
        assert!(
            !kinds.contains(&"tool.files".to_string()),
            "{rule}: {kinds:?}"
        );
    }
}

/// **A named restore after a seed rebuilds what the restore holds**, per
/// `weaver-analysis-Spec` section 4 and `weaver-state-Spec` section 3 as of
/// WeaverAgent #758. Run A writes `x=1`, takes save point SA at sequence 3,
/// then writes `z`; run B is a seed writing `y` and `x=2`; run C restores SA by
/// name. The rebuild at C's end holds A through sequence 3 and C: `x=1`, no
/// `y`, no `z`, nothing of B. And WeaverAgent's real two-load record rebuilds
/// its run 1 through the sequence its lineage names, 224, so run 1's `unload`
/// at 226 stays home, as its `save_point` at 225 does. A chain of two hops
/// is followed to its end, each hop under its own bound: B restores A through
/// sequence 3 and C restores B through 6, so A through 3, B through 6 and C
/// cross, and nothing of A past 3 or of B past 6. On main every run landed
/// whole.
///
/// Perturbations, each watched failing: land every run (main's rule); land
/// from the newest seed's `load`; follow the lineage to its run but ignore its
/// `sequence`; stop the walk after the first named run; carry the first hop's
/// bound to the second.
#[test]
fn a_named_restore_after_a_seed_rebuilds_the_restored_holdings() {
    let save = |run: &str, sequence: u64, at: u64| {
        line(
            run,
            at,
            "save_point",
            None,
            &format!(
                r#"{{"save_point":"s-{run}-{sequence}","run":"{run}","sequence":{sequence},"turn":1,"name":"n"}}"#
            ),
        )
    };
    let record = [
        line("r-a", 0, "load", None, &load_with(EVERY_KIND, None)),
        line("r-a", 1, "message.system", None, r#"{"role":"system","content":"identity"}"#),
        line("r-a", 2, "state.write", Some("t-1"), r#"{"key":"x","value":1}"#),
        line("r-a", 3, "turn.closed", Some("t-1"), "{}"),
        save("r-a", 3, 4),
        line("r-a", 5, "state.write", Some("t-2"), r#"{"key":"z","value":1}"#),
        line("r-a", 6, "turn.closed", Some("t-2"), "{}"),
        save("r-a", 6, 7),
        line("r-a", 8, "unload", None, "{}"),
        line("r-b", 0, "load", None, &load_with(EVERY_KIND, None)),
        line("r-b", 1, "message.system", None, r#"{"role":"system","content":"seeded"}"#),
        line("r-b", 2, "state.write", None, r#"{"key":"y","value":1}"#),
        line("r-b", 3, "state.write", None, r#"{"key":"x","value":2}"#),
        save("r-b", 3, 4),
        line("r-b", 5, "unload", None, "{}"),
        line(
            "r-c",
            0,
            "load",
            None,
            &load_with(
                EVERY_KIND,
                Some(r#"{"save_point":"s-r-a-3","run":"r-a","sequence":3,"turn":1,"named_at_restore":true}"#),
            ),
        ),
        line("r-c", 1, "message.user", Some("t-1"), r#"{"role":"user","content":"hello"}"#),
        line("r-c", 2, "turn.closed", Some("t-1"), "{}"),
    ]
    .concat();
    let (wire, _) = Door::loaded(&record, &[]);
    let expected: Vec<(String, u64, String)> = [
        ("r-a", 0, "load"),
        ("r-a", 1, "message.system"),
        ("r-a", 2, "state.write"),
        ("r-a", 3, "turn.closed"),
        ("r-c", 0, "load"),
        ("r-c", 1, "message.user"),
        ("r-c", 2, "turn.closed"),
    ]
    .into_iter()
    .map(|(run, sequence, kind)| (run.to_string(), sequence, kind.to_string()))
    .collect();
    assert_eq!(crossed(&wire), expected);
    assert_eq!(
        writes(&wire),
        vec![serde_json::json!({"key":"x","value":1})]
    );

    let restoring = |run: &str, sequence: u64| {
        load_with(
            EVERY_KIND,
            Some(&format!(
                r#"{{"save_point":"s-{run}-{sequence}","run":"{run}","sequence":{sequence},"turn":1,"named_at_restore":true}}"#
            )),
        )
    };
    let write = |key: &str| format!(r#"{{"key":"{key}","value":1}}"#);
    let two_hops = [
        line("r-a", 0, "load", None, &load_with(EVERY_KIND, None)),
        line(
            "r-a",
            1,
            "message.system",
            None,
            r#"{"role":"system","content":"identity"}"#,
        ),
        line("r-a", 2, "state.write", Some("t-1"), &write("x")),
        line("r-a", 3, "turn.closed", Some("t-1"), "{}"),
        line("r-a", 4, "state.write", Some("t-2"), &write("z")),
        line("r-a", 5, "turn.closed", Some("t-2"), "{}"),
        line("r-a", 6, "unload", None, "{}"),
        line("r-b", 0, "load", None, &restoring("r-a", 3)),
        line("r-b", 1, "state.write", Some("t-1"), &write("w")),
        line("r-b", 2, "turn.closed", Some("t-1"), "{}"),
        line("r-b", 3, "state.write", Some("t-2"), &write("v")),
        line("r-b", 4, "turn.closed", Some("t-2"), "{}"),
        line(
            "r-b",
            5,
            "message.user",
            Some("t-3"),
            r#"{"role":"user","content":"hi"}"#,
        ),
        line("r-b", 6, "turn.closed", Some("t-3"), "{}"),
        line("r-b", 7, "state.write", Some("t-4"), &write("u")),
        line("r-b", 8, "turn.closed", Some("t-4"), "{}"),
        line("r-c", 0, "load", None, &restoring("r-b", 6)),
        line(
            "r-c",
            1,
            "message.user",
            Some("t-1"),
            r#"{"role":"user","content":"hello"}"#,
        ),
        line("r-c", 2, "turn.closed", Some("t-1"), "{}"),
    ]
    .concat();
    let (wire, _) = Door::loaded(&two_hops, &[]);
    let expected: Vec<(String, u64)> = (0..=3)
        .map(|sequence| ("r-a".to_string(), sequence))
        .chain((0..=6).map(|sequence| ("r-b".to_string(), sequence)))
        .chain((0..=2).map(|sequence| ("r-c".to_string(), sequence)))
        .collect();
    let got: Vec<(String, u64)> = crossed(&wire)
        .into_iter()
        .map(|(run, sequence, _)| (run, sequence))
        .collect();
    assert_eq!(got, expected, "A through 3, B through 6, C whole");
    assert_eq!(
        writes(&wire),
        ["x", "w", "v"]
            .map(|key| serde_json::json!({"key":key,"value":1}))
            .to_vec()
    );

    let (wire, _) = Door::loaded(include_str!("fixtures/two-loads.ndjson"), &[]);
    let crossed = crossed(&wire);
    let first = "2026-11-18T20:46:33.019Z-a1-c7d00f68c4fd6cff";
    assert!(
        crossed
            .iter()
            .filter(|(run, _, _)| run == first)
            .all(|(_, sequence, _)| *sequence <= 224),
        "run 1 through its save point's sequence: {crossed:?}"
    );
    assert_eq!(
        crossed.iter().filter(|(run, _, _)| run == first).count(),
        10,
        "run 1's ten events at or below 224"
    );
    assert_eq!(crossed.len(), 21, "and run 2 whole, its save point aside");
}

/// **A refused seed lands nothing**, per `weaver-analysis-Spec` section 4 and
/// `weaver-state-Spec` section 3 as of WeaverAgent #758. Seed A completes and
/// saves at sequence 2; seed B writes `x=2` and fails its read-back, publishing
/// nothing; the next load restores A's save point, its `reset` naming B. No
/// load's chain passes through B, so none of B crosses though its write is on
/// the record. On main B's write landed and `x` read 2.
///
/// Perturbation: land every run (main's rule). Watched failing.
#[test]
fn a_refused_seed_lands_nothing() {
    let record = [
        line("r-a", 0, "load", None, &load_with(EVERY_KIND, None)),
        line("r-a", 1, "message.system", None, r#"{"role":"system","content":"seeded"}"#),
        line("r-a", 2, "state.write", None, r#"{"key":"x","value":1}"#),
        line(
            "r-a",
            3,
            "save_point",
            None,
            r#"{"save_point":"sa","run":"r-a","sequence":2,"turn":0,"name":"n"}"#,
        ),
        line("r-a", 4, "unload", None, "{}"),
        line("r-b", 0, "load", None, &load_with(EVERY_KIND, None)),
        line("r-b", 1, "message.system", None, r#"{"role":"system","content":"reseeded"}"#),
        line("r-b", 2, "state.write", None, r#"{"key":"x","value":2}"#),
        line(
            "r-c",
            0,
            "load",
            None,
            &format!(
                r#"{{"lineage":{{"save_point":"sa","run":"r-a","sequence":2,"turn":0,"named_at_restore":false}},"reset":{{"prior_run":"r-b","reason":"no-clean-unload"}},"tee":{EVERY_KIND}}}"#
            ),
        ),
        line("r-c", 1, "message.user", Some("t-1"), r#"{"role":"user","content":"hello"}"#),
        line("r-c", 2, "turn.closed", Some("t-1"), "{}"),
    ]
    .concat();
    let (wire, _) = Door::loaded(&record, &[]);
    let crossed = crossed(&wire);
    assert!(
        crossed.iter().all(|(run, _, _)| run != "r-b"),
        "nothing of the refused seed: {crossed:?}"
    );
    assert_eq!(crossed.len(), 6, "A through 2, and C: {crossed:?}");
    assert_eq!(
        writes(&wire),
        vec![serde_json::json!({"key":"x","value":1})]
    );
}

/// **A chain the record cannot follow refuses before any opener**, per
/// `weaver-analysis-Spec` section 4: a lineage naming a run the record does not
/// hold (a save point built from another record among them, the current bound
/// and not a rule for all time), a run on the chain with no load, a lineage
/// whose run's load does not stand before the load naming it, a malformed
/// lineage, and a bound run whose sequence is not a number. Each refusal names
/// its ground and writes nothing on the channel.
///
/// Perturbation: drop the not-held check from `lineage::chain` and the first
/// case writes a stream. Watched under exactly that change.
#[test]
fn the_rebuild_refuses_a_lineage_the_record_does_not_hold() {
    let tail = |lineage: &str| {
        [
            line(
                "r-b",
                0,
                "load",
                None,
                &load_with(EVERY_KIND, Some(lineage)),
            ),
            line("r-b", 1, "turn.closed", Some("t-1"), "{}"),
        ]
        .concat()
    };
    let head = [
        line("r-a", 0, "load", None, &load_with(EVERY_KIND, None)),
        line("r-a", 1, "turn.closed", Some("t-1"), "{}"),
    ]
    .concat();
    Door::refuses(
        &format!(
            "{head}{}",
            tail(
                r#"{"save_point":"sp","run":"elsewhere","sequence":1,"turn":1,"named_at_restore":false,"built_from":{"parent":"other","run":"elsewhere","through":1}}"#
            )
        ),
        &["--through", "r-b:1", "--as", "branch"],
        "does not hold",
    );
    Door::refuses(
        &format!(
            "{head}{}",
            tail(
                r#"{"save_point":"sp","run":"elsewhere","sequence":1,"turn":1,"named_at_restore":false}"#
            )
        ),
        &[],
        "does not hold",
    );
    Door::refuses(
        &format!(
            "{}{}",
            head.lines()
                .skip(1)
                .map(|l| format!("{l}\n"))
                .collect::<String>(),
            tail(
                r#"{"save_point":"sp","run":"r-a","sequence":1,"turn":1,"named_at_restore":false}"#
            )
        ),
        &[],
        "holds no governing load",
    );
    Door::refuses(
        &format!(
            "{head}{}",
            tail(
                r#"{"save_point":"sp","run":"r-b","sequence":1,"turn":1,"named_at_restore":false}"#
            )
        ),
        &[],
        "does not stand before",
    );
    Door::refuses(
        &format!(
            "{head}{}",
            tail(r#"{"save_point":"sp","run":"r-a","turn":1,"named_at_restore":false}"#)
        ),
        &[],
        "malformed",
    );
    Door::refuses(
        &format!(
            "{}{}",
            head.replacen(r#""sequence":"1""#, r#""sequence":"one""#, 1),
            tail(
                r#"{"save_point":"sp","run":"r-a","sequence":1,"turn":1,"named_at_restore":false}"#
            )
        ),
        &[],
        "not a number",
    );
}

/// The CLI must require and render the analyst's destination. Source facts
/// remain watched by the existing declaration test, not redefined here.
#[test]
fn derive_requires_and_renders_a_distinct_destination() {
    let door = Door::new();
    std::fs::write(door.dir.join("record"), SOURCE).unwrap();
    for (as_args, succeeds) in [
        (vec![], false),
        (vec!["--as", ""], false),
        (vec!["--as", "s-karl-1"], false),
        (vec!["--as", "diagnostic"], true),
    ] {
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .arg("derive")
            .arg(door.dir.join("record"))
            .args(["--devices", "0"])
            .args(as_args)
            .output()
            .unwrap();
        assert_eq!(
            result.status.success(),
            succeeds,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        if succeeds {
            assert_eq!(
                at(
                    &declared(&String::from_utf8_lossy(&result.stdout)),
                    "session"
                )
                .as_str(),
                Some("diagnostic")
            );
        } else {
            assert!(String::from_utf8_lossy(&result.stderr).contains("destination"));
        }
    }
}

/// **Each election of the analyst's crosses into the declaration as it was
/// asked**, by the option of `derive` that names it, and no other moves with it.
///
/// Perturbation: read any of the three options and leave its election as it was,
/// and this fails.
#[test]
fn each_election_asked_of_derive_is_in_the_declaration() {
    let door = Door::new();
    let record = door.dir.join("record");
    std::fs::write(&record, SOURCE).unwrap();
    let elected = |more: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .arg("derive")
            .arg(&record)
            .args(["--as", "s", "--devices", "0"])
            .args(more)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let table = declared(&String::from_utf8(out.stdout).unwrap());
        let decoder = at(&table, "spu-instruction.decoder").as_table().unwrap();
        let on = |name: &str| decoder[name].as_bool().unwrap();
        (
            on("residual-readout-election"),
            on("surprisal-election"),
            decoder
                .get("field-election")
                .and_then(|field| field["depth"].as_integer()),
        )
    };
    assert_eq!(elected(&[]), (false, false, None));
    assert_eq!(elected(&["--readout"]), (true, false, None));
    assert_eq!(elected(&["--surprisal"]), (false, true, None));
    assert_eq!(elected(&["--field-depth", "7"]), (false, false, Some(7)));
    let all = ["--field-depth", "3", "--surprisal", "--readout"];
    assert_eq!(elected(&all), (true, true, Some(3)));
}

/// **A retired sink argument refuses by name, wherever it stands, and writes
/// nothing.** The declaration carries no `trace-sink` table any more
/// (WeaverAgent act S), so a caller still naming a sink is told so rather
/// than having the path dropped without a word, or `--sink` taken for the
/// trace when it stands first.
///
/// Perturbation: accept `--sink` and discard its value in `run_derive` and
/// the derivation writes its declaration; drop the retired arm and the case
/// with `--sink` first names `/tmp/trace.ndjson` instead. Watched under
/// exactly those changes.
#[test]
fn a_sink_argument_refuses_by_name_and_writes_nothing() {
    let door = Door::new();
    let record = door.dir.join("record");
    std::fs::write(&record, SOURCE).unwrap();
    let record = record.to_str().expect("a UTF-8 path").to_string();
    let out = door.dir.join("derived.toml");
    let out_arg = out.to_str().expect("a UTF-8 path").to_string();
    for (retired, arguments) in [
        ("--sink", vec![&record[..], "--sink", "/tmp/trace.ndjson"]),
        ("--sink", vec!["--sink", "/tmp/trace.ndjson", &record[..]]),
        ("--sink-kind", vec![&record[..], "--sink-kind", "pipe"]),
    ] {
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .arg("derive")
            .args(&arguments)
            .args(["--as", "diagnostic", "--devices", "0", "--out", &out_arg])
            .output()
            .unwrap();
        assert!(!result.status.success(), "{arguments:?} derived");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(&format!("{retired} is retired")),
            "{arguments:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(!out.exists(), "{arguments:?} wrote a declaration");
        assert!(
            result.stdout.is_empty(),
            "{arguments:?} printed a declaration"
        );
    }
}

// A child may refuse before reading stdin. Its status and stderr still decide
// the result; only the resulting broken pipe is an expected write failure.
fn write_signals_input(mut input: std::process::ChildStdin, record: &[u8]) {
    use std::io::{ErrorKind, Write};
    if let Err(error) = input.write_all(record) {
        assert_eq!(error.kind(), ErrorKind::BrokenPipe, "{error}");
    }
}

/// Wait for an actual early refusal before writing, making the pipe failure
/// deterministic. Restoring write_all(...).unwrap() must fail this watch.
#[test]
fn signals_input_tolerates_a_child_that_already_refused() {
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["signals", "-", "not-a-number"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let input = child.stdin.take().unwrap();
    assert!(!child.wait().unwrap().success());
    write_signals_input(input, b"record the refusing child never reads\n");
    let result = child.wait_with_output().unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("the spike bar is not a finite number: not-a-number")
    );
}

struct SignalsFiles(std::path::PathBuf);

impl SignalsFiles {
    fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "weaver-signals-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn run(&self, deposit: Option<&str>, pipe: bool) -> std::process::Output {
        self.run_record(SIGNALS_RECORD, deposit, pipe)
    }

    fn run_record(&self, record: &str, deposit: Option<&str>, pipe: bool) -> std::process::Output {
        use std::process::{Command, Stdio};
        let path = self.0.join("a-path-that-is-not-the-record-run.ndjson");
        std::fs::write(&path, record).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
        command.args(["signals", if pipe { "-" } else { path.to_str().unwrap() }]);
        if let Some(path) = deposit {
            command.args(["--deposit", path]);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        if pipe {
            write_signals_input(input, record.as_bytes());
        } else {
            drop(input);
        }
        child.wait_with_output().unwrap()
    }
}

impl Drop for SignalsFiles {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const SIGNALS_RECORD: &str = concat!(
    "{\"session\":\"record-session\",\"run\":\"record-run\",\"sequence\":\"0\",\"kind\":\"load\",\"payload\":{\"stack\":{\"gate\":\"record-sha\"}}}\n",
    "{\"session\":\"record-session\",\"run\":\"record-run\",\"turn\":\"one\",\"sequence\":\"1\",\"kind\":\"model.measurement\",\"payload\":{\"output_tokens\":[3],\"weights_hash\":\"\"}}\n",
    "{\"session\":\"record-session\",\"run\":\"record-run\",\"sequence\":\"2\",\"kind\":\"unload\",\"payload\":{}}\n",
);

fn signal_entry(out: std::process::Output) -> serde_json::Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let summary: serde_json::Value =
        serde_json::from_slice(out.stdout.split(|b| *b == b'\n').next().unwrap()).unwrap();
    summary["generations"][0].clone()
}

/// The explicit deposit reaches the same members for a file and a pipe;
/// source binary identity wins, and each deposit member is independently absent.
#[test]
fn the_deposit_is_explicit_and_its_members_are_never_inferred() {
    let files = SignalsFiles::new();
    let deposit = serde_json::json!({
        "device_model":"observed GPU", "commit":"commit-hash", "toolchain":"pinned-rust",
        "driver":"pinned-driver", "engine_libraries":{"engine.so":"library-sha"},
        "stack":{"gate":"deposit-must-not-win"}
    });
    let path = files.0.join("named.json");
    std::fs::write(&path, deposit.to_string()).unwrap();
    let mut expected = signal_entry(files.run(Some(path.to_str().unwrap()), false));
    assert_eq!(
        signal_entry(files.run(Some(path.to_str().unwrap()), true)),
        expected
    );
    assert_eq!(expected["run"], "record-run");
    assert_eq!(expected["session"], "record-session");
    assert_eq!(expected["device_model"], "observed GPU");
    assert_eq!(expected["weights_hash"], "");
    assert_eq!(
        expected["code_identity"],
        serde_json::json!({
            "stack":{"gate":"record-sha"}, "commit":"commit-hash", "toolchain":"pinned-rust",
            "driver":"pinned-driver", "engine_libraries":{"engine.so":"library-sha"}
        })
    );
    assert!(expected.get("verdict").is_none());
    for member in [
        "device_model",
        "commit",
        "toolchain",
        "driver",
        "engine_libraries",
    ] {
        let mut missing = deposit.clone();
        missing.as_object_mut().unwrap().remove(member);
        std::fs::write(&path, missing.to_string()).unwrap();
        let actual = signal_entry(files.run(Some(path.to_str().unwrap()), true));
        let mut wanted = expected.clone();
        if member == "device_model" {
            wanted.as_object_mut().unwrap().remove(member);
        } else {
            wanted["code_identity"]
                .as_object_mut()
                .unwrap()
                .remove(member);
        }
        assert_eq!(actual, wanted, "only {member} is omitted");
    }
    // Candidate sibling names must not supply a deposit without an argument.
    for name in [
        "deposit.json",
        "a-path-that-is-not-the-record-run.json",
        "a-path-that-is-not-the-record-run.deposit.json",
    ] {
        std::fs::write(files.0.join(name), deposit.to_string()).unwrap();
    }
    expected.as_object_mut().unwrap().remove("device_model");
    expected["code_identity"] = serde_json::json!({"stack":{"gate":"record-sha"}});
    for pipe in [false, true] {
        assert_eq!(signal_entry(files.run(None, pipe)), expected);
    }
}

#[test]
fn named_missing_or_unreadable_deposits_refuse_instead_of_becoming_absent() {
    let files = SignalsFiles::new();
    let path = files.0.join("bad.json");
    for contents in [None, Some("{broken"), Some(r#"{"device_model":4}"#)] {
        if let Some(contents) = contents {
            std::fs::write(&path, contents).unwrap();
        }
        let out = files.run(Some(path.to_str().unwrap()), true);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("deposit"));
    }
}

/// **What the record carries stands in place of the deposit**: a measurement
/// naming its `device` crosses it spliced and the deposit's device model
/// stands down, and one naming its engine's library digests crosses its
/// `engine` spliced and the deposit's engine libraries stand down. Each rule
/// reaches its own member alone: the deposit's commit, toolchain and driver,
/// which no record carries, still cross, and a record lacking one of the two
/// members gets the deposit's answer for that one. A `null` is a member the
/// record did not fill.
///
/// Perturbations: keep the deposit's device model beside a recorded device,
/// or its engine libraries beside recorded digests, and the first case
/// fails; re-encode either splice and the spacing check fails; let a recorded
/// device suppress the engine libraries, or the reverse, and the one-sided
/// cases fail. Watched under each.
#[test]
fn the_record_s_engine_and_device_stand_in_place_of_the_deposit() {
    let files = SignalsFiles::new();
    let deposit = serde_json::json!({
        "device_model":"deposited GPU", "commit":"commit-hash", "toolchain":"pinned-rust",
        "driver":"pinned-driver", "engine_libraries":{"engine.so":"deposited-sha"}
    });
    let path = files.0.join("named.json");
    std::fs::write(&path, deposit.to_string()).unwrap();
    let engine = r#"{"backend":"gguf", "build":{"ggml_version":"0.9.11","libraries":[{"path":"libggml.so","sha256":"recorded-sha"}]}}"#;
    let device = r#"{"n_threads":4, "devices":[{"name":"GPU0","description":"recorded GPU"}]}"#;
    let record = |engine: &str, device: &str| {
        SIGNALS_RECORD.replace(
            r#""weights_hash":"""#,
            &format!(r#""weights_hash":"","engine":{engine},"device":{device}"#),
        )
    };
    let entry_and_line = |text: &str, pipe: bool| {
        let out = files.run_record(text, Some(path.to_str().unwrap()), pipe);
        let line = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or_default()
            .to_string();
        (signal_entry(out), line)
    };
    let both = record(engine, device);
    for pipe in [false, true] {
        let (entry, line) = entry_and_line(&both, pipe);
        assert!(line.contains(&format!(r#""engine":{engine}"#)), "{line}");
        assert!(line.contains(&format!(r#""device":{device}"#)), "{line}");
        assert!(entry.get("device_model").is_none(), "{entry}");
        assert_eq!(
            entry["code_identity"],
            serde_json::json!({
                "stack":{"gate":"record-sha"}, "commit":"commit-hash",
                "toolchain":"pinned-rust", "driver":"pinned-driver"
            })
        );
    }

    // A recorded device and no recorded libraries: the deposit's libraries cross.
    let (entry, _) = entry_and_line(&record(r#"{"backend":"gguf"}"#, device), true);
    assert!(entry.get("device_model").is_none());
    assert_eq!(
        entry["code_identity"]["engine_libraries"],
        serde_json::json!({"engine.so":"deposited-sha"})
    );
    assert_eq!(entry["engine"], serde_json::json!({"backend":"gguf"}));

    // Recorded libraries and a null device: the deposit's device model crosses.
    let (entry, _) = entry_and_line(&record(engine, "null"), true);
    assert_eq!(entry["device_model"], "deposited GPU");
    assert!(
        entry.get("device").is_none(),
        "a null device is absent: {entry}"
    );
    assert!(entry["code_identity"].get("engine_libraries").is_none());

    // Neither recorded: the deposit answers for both, as before this act.
    let (entry, _) = entry_and_line(SIGNALS_RECORD, true);
    assert_eq!(entry["device_model"], "deposited GPU");
    assert_eq!(
        entry["code_identity"]["engine_libraries"],
        serde_json::json!({"engine.so":"deposited-sha"})
    );
    assert!(entry.get("engine").is_none() && entry.get("device").is_none());
}

/// **The preload writes its stream to standard output and nothing else**, per
/// `weaver-analysis-Spec` section 4 as of 2026-12-03: the opener first, one
/// distillate per elected event, the seal last, and the report of what
/// crossed on standard error. A trace read from standard input writes the same
/// bytes. A target other than `-` refuses and writes nothing, so no path or
/// socket can stand in for the channel Weaver Web carries.
///
/// Perturbations: write the report to standard output again and the
/// nothing-else check fails; accept a path as the target and the refusal
/// check fails. Watched under each.
#[test]
fn the_preload_writes_its_stream_to_standard_output_and_nothing_else() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let door = Door::new();
    let args = ["--diagnostic", "--as", "d"];
    let result = door.invoke(SOURCE, &args);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let wire = String::from_utf8(result.stdout.clone()).unwrap();
    let lines: Vec<&str> = wire.lines().collect();
    let opener: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert!(
        opener.get("election").is_some(),
        "the opener leads: {}",
        lines[0]
    );
    assert_eq!(*lines.last().unwrap(), "{}", "the seal ends the stream");
    for line in &lines[1..lines.len() - 1] {
        let distillate: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(
            distillate.get("envelope").is_some(),
            "only distillates between: {line}"
        );
    }
    let said = String::from_utf8(result.stderr.clone()).unwrap();
    let report: serde_json::Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
    assert_eq!(report["preloaded"], lines.len() - 2);
    assert_eq!(report["sealed"], true);

    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["preload", "-", "-"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(SOURCE.as_bytes())
        .unwrap();
    let piped = child.wait_with_output().unwrap();
    assert!(piped.status.success());
    assert_eq!(
        piped.stdout, result.stdout,
        "a piped trace writes the same bytes"
    );

    let target = door.dir.join("door");
    let refused = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("preload")
        .arg(door.dir.join("record"))
        .arg(&target)
        .args(args)
        .output()
        .unwrap();
    assert!(!refused.status.success());
    assert!(refused.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("writes its stream to standard output")
    );
    assert!(!target.exists(), "nothing was written at the named path");
}

/// Every frame on the wire of one kind, whole.
fn frames_of(wire: &[String], kind: &str) -> Vec<serde_json::Value> {
    wire[1..wire.len() - 1]
        .iter()
        .map(|frame| serde_json::from_str::<serde_json::Value>(frame).unwrap())
        .filter(|frame| frame["envelope"]["kind"] == kind)
        .collect()
}

const HELD: &str = r#"{"state":"held","risky":[{"word":"wipe","risky_verb":"delete"}],"english":"wipe the disk","ste":"delete the disk","hold_ms":60000,"deadline_ns":"60000000000","deadline_wall_ms":1795034853104}"#;
const MATCH: &str = r#"{"state":"no_match","side":"gate_input","at":0,"text":"delete the disk","hop":0,"started_ns":"5"}"#;

/// **A `turn.path` and a `match` cross by the election as their envelopes
/// only**, per `weaver-trace-Spec` sections 3 and 11 as of WeaverAgent #810
/// and `weaver-analysis-Spec` sections 8.1 and 8.2: an election naming either
/// kind with a path carries its envelope and no pair, `all_kinds` with no
/// entry carries it with no pair, and an election naming neither drops it.
/// On main the named path crossed: a `match` named with `text` crossed as
/// `"pairs":{"text":...}`, the person's words.
///
/// Perturbation: drop the envelope-only rule from `project_with` and the
/// named paths cross as pairs. Watched under exactly that change.
#[test]
fn a_turn_path_and_a_match_cross_as_envelopes_only() {
    let record = |rule: &str| {
        [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line("r-one", 1, "turn.path", Some("t-1"), HELD),
            line(
                "r-one",
                2,
                "turn.path",
                Some("t-1"),
                r#"{"state":"released","line":"release-turn","uid":0}"#,
            ),
            line("r-one", 3, "match", Some("t-1"), MATCH),
            line("r-one", 4, "turn.closed", Some("t-1"), "{}"),
        ]
        .concat()
    };
    for rule in [
        r#"{"all_kinds":false,"keys":[{"kind":"turn.path","paths":["english","state"]},{"kind":"match","paths":["text"]}]}"#,
        EVERY_KIND,
        r#"{"all_kinds":true,"keys":[{"kind":"turn.path","paths":["ste"]},{"kind":"match","paths":["text","pair"]}]}"#,
    ] {
        let (wire, _) = Door::loaded(&record(rule), &[]);
        let paths = frames_of(&wire, "turn.path");
        let matches = frames_of(&wire, "match");
        assert_eq!((paths.len(), matches.len()), (2, 1), "{rule}");
        for frame in paths.iter().chain(&matches) {
            assert_eq!(frame["pairs"], serde_json::json!({}), "{rule}: {frame}");
        }
        assert!(
            !wire.iter().any(|frame| frame.contains("wipe the disk")),
            "{rule}: the person's English stays home"
        );
    }
    let (wire, _) = Door::loaded(&record(r#"{"all_kinds":false,"keys":[]}"#), &[]);
    assert!(frames_of(&wire, "turn.path").is_empty());
    assert!(frames_of(&wire, "match").is_empty());
}

/// A record whose second run is a tables-form install restoring the first
/// run's save point at sequence 3: its `load` names the lineage, its
/// `admin.act` follows, then its `state.clear` and one turnless write per
/// table entry. The first run appends a row and writes a key, each with an
/// origin, in a turn.
fn tables_record(rule: &str) -> String {
    let lineage =
        r#"{"save_point":"sp","run":"r-one","sequence":3,"turn":1,"named_at_restore":false}"#;
    let act = concat!(
        r#"{"act":"0123456789abcdef","verb":"install-tables","command":"weaver-admin install-tables a1","#,
        r#""uid":0,"answer":"ran","run":"r-two","started_wall_ms":1,"ended_wall_ms":2,"#,
        r#""started_monotonic_ns":"1","ended_monotonic_ns":"2","boot":"0123abcd-0123-4567-89ab-0123456789ab"}"#,
    );
    [
        line("r-one", 0, "load", None, &load_with(rule, None)),
        line(
            "r-one",
            1,
            "state.append",
            Some("t-1"),
            r#"{"table":"notes","append":"add_note","values":{"body":"hi","n":1.0},"origin":"model","derived_from":[{"run":"r-one","sequence":"0"}]}"#,
        ),
        line(
            "r-one",
            2,
            "state.write",
            Some("t-1"),
            r#"{"key":"x","value":1,"origin":"loop","derived_from":[{"run":"r-one","sequence":"1"}]}"#,
        ),
        line("r-one", 3, "turn.closed", Some("t-1"), "{}"),
        line(
            "r-one",
            4,
            "save_point",
            None,
            r#"{"save_point":"sp","run":"r-one","sequence":3,"turn":1,"name":"n"}"#,
        ),
        line("r-one", 5, "unload", None, "{}"),
        line(
            "r-two",
            6,
            "load",
            None,
            &load_with(rule, Some(lineage)),
        ),
        line("r-two", 7, "admin.act", None, act),
        line(
            "r-two",
            8,
            "state.clear",
            None,
            r#"{"tables":["vocabulary","gate_input","state_output","model_output","supervisory","risky_words","tools","settings","routes"]}"#,
        ),
        line(
            "r-two",
            9,
            "state.write",
            None,
            r#"{"key":"vocabulary","value":[],"origin":"operator"}"#,
        ),
        line("r-two", 10, "unload", None, "{}"),
    ]
    .concat()
}

/// **A `state.clear` and a `state.append` cross whole under every election**,
/// one pair per top-level payload member, as the tee distills them, per
/// `weaver-trace-Spec` section 11 as of WeaverAgent #810 and
/// `weaver-analysis-Spec` sections 8.3 and 8.5: under an election naming no
/// kind and under `all_kinds`, the clear carries its `tables` and the append its
/// `table`, `append`, `values` spelled as the record spelled them, `origin`
/// and `derived_from`. A diagnostic preload carries neither. On main an
/// election not naming them dropped both, and `all_kinds` carried each with
/// `"pairs":{}`.
///
/// Perturbation: drop `state.clear`, or `state.append`, from `project_with`'s
/// whole-line rule and that kind's frames go or empty. Watched under each.
#[test]
fn a_state_clear_and_a_state_append_cross_whole_under_every_election() {
    for rule in [r#"{"all_kinds":false,"keys":[]}"#, EVERY_KIND] {
        let record = tables_record(rule);
        let (wire, _) = Door::loaded(&record, &[]);
        let clears = frames_of(&wire, "state.clear");
        assert_eq!(clears.len(), 1, "{rule}");
        assert_eq!(
            clears[0]["pairs"],
            serde_json::json!({"tables":["vocabulary","gate_input","state_output","model_output","supervisory","risky_words","tools","settings","routes"]}),
            "{rule}"
        );
        let appends = frames_of(&wire, "state.append");
        assert_eq!(appends.len(), 1, "{rule}");
        assert_eq!(
            appends[0]["pairs"],
            serde_json::json!({"table":"notes","append":"add_note","values":{"body":"hi","n":1.0},"origin":"model","derived_from":[{"run":"r-one","sequence":"0"}]}),
            "{rule}"
        );
        assert!(
            wire.iter()
                .any(|frame| frame.contains(r#""values":{"body":"hi","n":1.0}"#)),
            "{rule}: the record's own spelling"
        );
        let (wire, _) = Door::loaded(&record, &["--diagnostic", "--as", "diagnostic"]);
        assert!(frames_of(&wire, "state.clear").is_empty(), "{rule}");
        assert!(frames_of(&wire, "state.append").is_empty(), "{rule}");
    }
}

/// **A `state.change` and a `state.remove` cross whole under every election**,
/// as the tee distills them (`weaver-trace-Spec` section 11 as of WeaverAgent
/// #953, `weaver-analysis-Spec` section 8.9), and a diagnostic preload carries
/// neither.
///
/// Perturbation: drop either kind from the whole-line rule and this fails.
#[test]
fn a_changed_and_a_removed_row_cross_whole_under_every_election() {
    let row = r#"{"table":"notes","write":"w","values":{"id":7,"n":1.0},"before":{"id":7,"n":null},"origin":"operator","derived_from":[{"run":"r-one","sequence":"0"}]}"#;
    let whole: serde_json::Value = serde_json::from_str(row).unwrap();
    for rule in [r#"{"all_kinds":false,"keys":[]}"#, EVERY_KIND] {
        let record = [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line("r-one", 1, "state.change", Some("t-1"), row),
            line("r-one", 2, "state.remove", Some("t-1"), row),
            line("r-one", 3, "turn.closed", Some("t-1"), "{}"),
        ]
        .concat();
        let (wire, _) = Door::loaded(&record, &[]);
        let (fed, _) = Door::loaded(&record, &["--diagnostic", "--as", "diagnostic"]);
        for kind in ["state.change", "state.remove"] {
            let frames = frames_of(&wire, kind);
            assert_eq!(frames.len(), 1, "{rule}");
            assert_eq!(frames[0]["pairs"], whole, "{rule}");
            assert!(frames_of(&fed, kind).is_empty(), "{rule}");
        }
        assert!(
            wire.iter()
                .any(|frame| frame.contains(r#""values":{"id":7,"n":1.0}"#))
        );
    }
}

/// **A chain through a tables-form install lands the save point it restored,
/// then its clear and its writes**, per `weaver-analysis-Spec` section 8.3 and
/// `weaver-state-Spec` section 3: the install's `load` names its `lineage`, so
/// the rebuild holds the first run through sequence 3 (its append, its write
/// and its close), then the install's clear and its write, and the first run's
/// save point and unload past the bound stay home.
///
/// It is a guard that passes on main, since `lineage::chain` already followed
/// a `load`'s `lineage` and the clear crossed under `all_kinds`, as an empty
/// frame.
///
/// Perturbation: stop following a `load`'s `lineage` in `lineage::chain` and
/// the restored holdings are dropped. Watched under exactly that change.
#[test]
fn a_chain_through_a_tables_form_run_lands_its_restored_holdings() {
    let (wire, _) = Door::loaded(&tables_record(EVERY_KIND), &[]);
    let landed: Vec<(String, u64, String)> = crossed(&wire);
    let expected: Vec<(String, u64, String)> = [
        ("r-one", 0, "load"),
        ("r-one", 1, "state.append"),
        ("r-one", 2, "state.write"),
        ("r-one", 3, "turn.closed"),
        ("r-two", 6, "load"),
        ("r-two", 8, "state.clear"),
        ("r-two", 9, "state.write"),
        ("r-two", 10, "unload"),
    ]
    .iter()
    .map(|(run, sequence, kind)| (run.to_string(), *sequence, kind.to_string()))
    .collect();
    assert_eq!(landed, expected);
}

/// **A `state.clear` a tables-form install could not have authored refuses
/// before any opener**, naming its run and sequence, per
/// `weaver-analysis-Spec` section 8.3 and `weaver-trace-Spec` sections 3 and 5:
/// a clear in a turn, a second clear, a clear after any record of its run but
/// its `load` and `admin.act` records (a `fault` included), a clear whose run's
/// `load` names no `lineage`, a clear in a run that opens a turn, and a clear
/// whose `tables` is neither the nine in their order nor `routes` alone, or is
/// not a list: the eight of WeaverAgent #810's text, the nine out of order,
/// and `routes` beside some vocabulary tables each refuse, and `routes` alone
/// crosses (WeaverAgent #814). The run is judged whole, so a turn past the
/// bound a later load's lineage sets still refuses. On main each was carried,
/// and since #814 the eight refuse and the nine and `routes` alone stand.
///
/// Perturbation: remove each check from `clear::check` and its case is carried
/// rather than refused; accept the eight again, refuse `routes` alone or a last
/// `queries`, or take `queries` in another place, and that case fails. Watched under each.
#[test]
fn a_state_clear_out_of_place_refuses() {
    let good = tables_record(EVERY_KIND);
    let clear_line = good
        .lines()
        .find(|l| l.contains(r#""kind":"state.clear""#))
        .unwrap()
        .to_string();
    let in_turn = clear_line.replace(r#""turn":null"#, r#""turn":"t-1""#);
    let second = good.replace(
        &format!("{clear_line}\n"),
        &format!("{clear_line}\n{}\n", clear_line),
    );
    let fault = line("r-two", 7, "fault", None, r#"{"case":"pressure"}"#);
    let after_fault = good.replace(
        &format!("{clear_line}\n"),
        &format!("{fault}{clear_line}\n"),
    );
    let no_lineage = good.replacen(
        r#"{"lineage":{"save_point":"sp","run":"r-one","sequence":3,"turn":1,"named_at_restore":false},"tee":"#,
        r#"{"tee":"#,
        1,
    );
    let turned = good.replace(
        &line("r-two", 10, "unload", None, "{}"),
        &[
            line("r-two", 10, "turn.closed", Some("t-1"), "{}"),
            line("r-two", 11, "unload", None, "{}"),
        ]
        .concat(),
    );
    let reordered = good.replace(
        r#"["vocabulary","gate_input","state_output","model_output","supervisory","risky_words","tools","settings","routes"]"#,
        r#"["gate_input","vocabulary","state_output","model_output","supervisory","risky_words","tools","settings","routes"]"#,
    );
    // The eight of WeaverAgent #810's text, which #814 retired.
    let eight = good.replace(r#","routes"]"#, "]");
    let some_and_routes = good.replace(
        r#"["vocabulary","gate_input","state_output","model_output","supervisory","risky_words","tools","settings","routes"]"#,
        r#"["vocabulary","routes"]"#,
    );
    let not_a_list = good.replace(
        r#"{"tables":["vocabulary""#,
        r#"{"other":1,"tables_x":["vocabulary""#,
    );
    let as_array = good
        .replace(r#"{"tables":["#, r#"[["#)
        .replace(r#""routes"]}"#, r#""routes"]]"#);
    // A later load's lineage bounds the install's run at sequence 9, so its
    // turn at 10 is off the chain: the run is judged whole all the same.
    let restored = |run_two: String| {
        run_two
            + &line(
                "r-three",
                12,
                "load",
                None,
                &load_with(
                    EVERY_KIND,
                    Some(
                        r#"{"save_point":"sp2","run":"r-two","sequence":9,"turn":0,"named_at_restore":false}"#,
                    ),
                ),
            )
            + &line("r-three", 13, "unload", None, "{}")
    };
    let cleared_again = good.replace(
        &line("r-two", 10, "unload", None, "{}"),
        &[
            clear_line.replace(r#""sequence":"8""#, r#""sequence":"10""#) + "\n",
            line("r-two", 11, "unload", None, "{}"),
        ]
        .concat(),
    );
    for (record, reason) in [
        (restored(turned.clone()), "opens a turn, at sequence 10"),
        (
            restored(cleared_again),
            "a second state.clear in the run, at sequence 10",
        ),
        (good.replace(&clear_line, &in_turn), "stands in a turn"),
        (second, "a second state.clear"),
        (after_fault, "after the run's fault at sequence 7"),
        (no_lineage, "names no lineage"),
        (turned, "opens a turn, at sequence 10"),
        (
            reordered,
            "neither the nine in their order nor routes alone",
        ),
        (eight, "neither the nine in their order nor routes alone"),
        (
            some_and_routes,
            "neither the nine in their order nor routes alone",
        ),
        (not_a_list, "holds no list of tables"),
        (as_array, "holds no list of tables"),
    ] {
        Door::refuses(&record, &[], reason);
        Door::refuses(&record, &[], r#"run \"r-two\" sequence 8"#);
    }
    // **`routes` alone is the other form**, where the schema declares none of
    // the eight vocabulary tables (WeaverAgent #814), and it crosses whole.
    let routes_alone = good.replace(r#"["vocabulary","gate_input","state_output","model_output","supervisory","risky_words","tools","settings","routes"]"#, r#"["routes"]"#);
    let (wire, _) = Door::loaded(&routes_alone, &[]);
    let clears = frames_of(&wire, "state.clear");
    assert_eq!(clears.len(), 1);
    assert_eq!(clears[0]["pairs"], serde_json::json!({"tables":["routes"]}));
    // **Either form may name `queries` after its own tables**, where the schema
    // declares it, and it crosses as recorded. Nowhere else, and not twice.
    for form in [&good, &routes_alone] {
        let with = |tail: &str| form.replace(r#""routes"]"#, &format!(r#""routes",{tail}]"#));
        let (wire, _) = Door::loaded(&with(r#""queries""#), &[]);
        let clears = frames_of(&wire, "state.clear");
        let tables = clears[0]["pairs"]["tables"].as_array().unwrap();
        assert_eq!(tables[tables.len() - 2..], ["routes", "queries"]);
        for wrong in [
            with(r#""queries","queries""#),
            with(r#""others""#),
            form.replace(r#""routes"]"#, r#""queries","routes"]"#),
            form.replace(r#""routes"]"#, r#""queries"]"#),
        ] {
            Door::refuses(&wrong, &[], "with queries last or not at all");
        }
    }
}

/// **A `state.write`'s `origin` and `derived_from` cross as the record spells
/// them**, under every election, per `weaver-trace-Spec` sections 3 and 11 as
/// of WeaverAgent #810 and `weaver-analysis-Spec` section 8.4. A write the
/// record wrote without an origin crosses without one: never defaulted, and
/// never inferred from its content, which here is the person's words.
///
/// It is a guard that passes on main, whose `state.write` floor already
/// carried every top-level payload member.
///
/// Perturbation: give an origin-less write a default `external`, or drop the
/// payload members the floor carries but `key` and `value`, and the pairs
/// fail. Watched under each.
#[test]
fn a_state_write_origin_crosses_as_the_record_spells_it() {
    for rule in [r#"{"all_kinds":false,"keys":[]}"#, EVERY_KIND] {
        let (wire, _) = Door::loaded(&tables_record(rule), &[]);
        assert_eq!(
            writes(&wire),
            vec![
                serde_json::json!({"key":"x","value":1,"origin":"loop","derived_from":[{"run":"r-one","sequence":"1"}]}),
                serde_json::json!({"key":"vocabulary","value":[],"origin":"operator"}),
            ],
            "{rule}"
        );
        let record = [
            line("r-one", 0, "load", None, &load_with(rule, None)),
            line(
                "r-one",
                1,
                "state.write",
                Some("t-1"),
                r#"{"key":"said","value":"wipe the disk"}"#,
            ),
            line("r-one", 2, "turn.closed", Some("t-1"), "{}"),
        ]
        .concat();
        let (wire, _) = Door::loaded(&record, &[]);
        assert_eq!(
            writes(&wire),
            vec![serde_json::json!({"key":"said","value":"wipe the disk"})],
            "{rule}"
        );
    }
}

/// A served run under `rule`: two `conversation.set` records at its opening,
/// a turn whose start carries its keys, one whose channel has no conversation
/// (`null`), one carrying `source` and `loop` with no `conversation`, and one
/// written before any of the three stood, as `weaver-trace-Spec` section 3
/// spells them as of WeaverAgent #819.
fn conversation_record(rule: &str) -> String {
    [
        line("r", 0, "load", None, &load_with(rule, None)),
        line(
            "r",
            1,
            "conversation.set",
            None,
            r#"{"channel":2,"conversation":"support-week-51","uid":1000}"#,
        ),
        line(
            "r",
            2,
            "turn.started",
            Some("t-1"),
            r#"{"request":"hi","source":{"dialer":1001,"groups":[1001],"route":2},"loop":"support","conversation":"support-week-51"}"#,
        ),
        line("r", 3, "turn.closed", Some("t-1"), "{}"),
        line(
            "r",
            4,
            "turn.started",
            Some("t-2"),
            r#"{"request":"there","source":{"dialer":1002,"groups":[],"route":3},"loop":"triage","conversation":null}"#,
        ),
        line("r", 5, "turn.closed", Some("t-2"), "{}"),
        line(
            "r",
            6,
            "turn.started",
            Some("t-3"),
            r#"{"request":"older","source":{"dialer":1002,"groups":[],"route":3},"loop":"triage"}"#,
        ),
        line("r", 7, "turn.closed", Some("t-3"), "{}"),
        line("r", 8, "turn.started", Some("t-4"), r#"{"request":"oldest"}"#),
        line("r", 9, "turn.closed", Some("t-4"), "{}"),
    ]
    .concat()
}

/// **A `conversation.set` crosses whole, and a `turn.started` holding any of
/// `source`, `loop` and `conversation` crosses with those of the three it
/// holds under every election**, per `weaver-trace-Spec` section 11 and
/// `weaver-state-Spec` section 3 as of WeaverAgent #819 and #826 (B3's tee)
/// and `weaver-analysis-Spec` section 8.8, so the member lands the store's
/// `turn` rows from the preload whatever the operator elected. Under an
/// election naming no kind both cross; under one naming `turn.started` with
/// `request`, the elected pair stands beside the three; under `all_kinds` the
/// three stand all the same; `"conversation":null` crosses as `null`, and a
/// start holding only some of the three crosses with those alone, never with
/// a `null` for the others. A `turn.started` holding none of them is the
/// older record's and crosses by the election alone: dropped under the
/// election naming no kind, its elected pair alone under the other. A
/// diagnostic preload carries none of it by the floor. Under the rule keyed on
/// `conversation` alone, the start with `source` and `loop` and no
/// `conversation` was dropped under the election naming no kind and carried
/// its elected pair alone under the other.
///
/// Perturbations: drop `conversation.set` from `project_with`'s whole-line
/// rule; drop the keyed floor; take every `turn.started` by it, keys or none;
/// key on `conversation` alone, on `source` alone, or on `loop` alone; key
/// outside `Mode::Recorded`; leave `conversation` out of the pairs it carries.
#[test]
fn a_conversation_and_a_turns_keys_cross_under_every_election() {
    let set = serde_json::json!({"channel":2,"conversation":"support-week-51","uid":1000});
    let keys_1 = serde_json::json!({"source":{"dialer":1001,"groups":[1001],"route":2},"loop":"support","conversation":"support-week-51"});
    let keys_2 = serde_json::json!({"source":{"dialer":1002,"groups":[],"route":3},"loop":"triage","conversation":null});
    let keys_3 =
        serde_json::json!({"source":{"dialer":1002,"groups":[],"route":3},"loop":"triage"});

    let (wire, _) = Door::loaded(
        &conversation_record(r#"{"all_kinds":false,"keys":[]}"#),
        &[],
    );
    let sets = frames_of(&wire, "conversation.set");
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0]["pairs"], set);
    let starts = frames_of(&wire, "turn.started");
    assert_eq!(
        starts.len(),
        3,
        "the start holding none of the three crosses by the election alone"
    );
    assert_eq!(starts[0]["pairs"], keys_1);
    assert_eq!(starts[1]["pairs"], keys_2);
    assert_eq!(starts[2]["pairs"], keys_3);

    let (wire, _) = Door::loaded(
        &conversation_record(
            r#"{"all_kinds":false,"keys":[{"kind":"turn.started","paths":["request"]}]}"#,
        ),
        &[],
    );
    let starts = frames_of(&wire, "turn.started");
    assert_eq!(starts.len(), 4);
    let mut with_request = keys_1.clone();
    with_request["request"] = serde_json::json!("hi");
    assert_eq!(starts[0]["pairs"], with_request);
    let mut older = keys_3.clone();
    older["request"] = serde_json::json!("older");
    assert_eq!(starts[2]["pairs"], older);
    assert_eq!(starts[3]["pairs"], serde_json::json!({"request":"oldest"}));
    assert_eq!(frames_of(&wire, "conversation.set")[0]["pairs"], set);

    // Under `all_kinds` the three ride the floor all the same, and the start
    // holding none of them crosses by the election with no pair.
    let (wire, _) = Door::loaded(&conversation_record(EVERY_KIND), &[]);
    assert_eq!(frames_of(&wire, "conversation.set")[0]["pairs"], set);
    let starts = frames_of(&wire, "turn.started");
    assert_eq!(starts.len(), 4);
    assert_eq!(starts[0]["pairs"], keys_1);
    assert_eq!(starts[1]["pairs"], keys_2);
    assert_eq!(starts[2]["pairs"], keys_3);
    assert_eq!(starts[3]["pairs"], serde_json::json!({}));

    // A keyed start without `source` and `loop` crosses without them, never
    // as `null`.
    let bare = conversation_record(r#"{"all_kinds":false,"keys":[]}"#).replace(
        r#"{"request":"hi","source":{"dialer":1001,"groups":[1001],"route":2},"loop":"support","conversation":"support-week-51"}"#,
        r#"{"request":"hi","conversation":"support-week-51"}"#,
    );
    let (wire, _) = Door::loaded(&bare, &[]);
    assert_eq!(
        frames_of(&wire, "turn.started")[0]["pairs"],
        serde_json::json!({"conversation":"support-week-51"})
    );

    // Each of `source` and `loop` alone keys the start too, as B3's tee keys
    // it, and crosses alone.
    let older =
        r#"{"request":"older","source":{"dialer":1002,"groups":[],"route":3},"loop":"triage"}"#;
    for (held, pairs) in [
        (
            r#"{"request":"older","source":{"dialer":1002,"groups":[],"route":3}}"#,
            serde_json::json!({"source":{"dialer":1002,"groups":[],"route":3}}),
        ),
        (
            r#"{"request":"older","loop":"triage"}"#,
            serde_json::json!({"loop":"triage"}),
        ),
    ] {
        let one = conversation_record(r#"{"all_kinds":false,"keys":[]}"#).replace(older, held);
        let (wire, _) = Door::loaded(&one, &[]);
        let starts = frames_of(&wire, "turn.started");
        assert_eq!(starts.len(), 3);
        assert_eq!(starts[2]["pairs"], pairs);
    }

    let (wire, _) = Door::loaded(
        &conversation_record(r#"{"all_kinds":false,"keys":[]}"#),
        &["--diagnostic", "--as", "diagnostic"],
    );
    assert!(frames_of(&wire, "conversation.set").is_empty());
    assert!(frames_of(&wire, "turn.started").iter().all(|frame| {
        ["source", "loop", "conversation"]
            .iter()
            .all(|member| frame["pairs"].get(member).is_none())
    }));
}

/// **The three records the `turn` rows were measured from**, as WeaverAgent's
/// recorder wrote them at WeaverAgent `8fe62b99` (2026-12-17), copied byte for
/// byte and held by their sha256. They differ only in the `load`'s `tee`
/// election: naming no kind, naming `turn.started` with `request`, and
/// `all_kinds`. Each holds a turnless `conversation.set`, a `turn.started`
/// keyed on channel 2 with conversation `"billing"` (`t-1`), one on channel 0
/// with `null` (`t-2`), Loop 0's own with `conversation` `null` alone (`t-3`),
/// and `t-4`, artificial, an older start holding none of the three.
const TURN_KEYS: [(&str, &str, &str); 3] = [
    (
        include_str!("fixtures/turn-keys-none.ndjson"),
        "075e68998fd8be4536918c9b2feebd3d78cd0888a59374c4cbb8c07200e7b24a",
        "c5277b55b882c038250064385822fd7aa2fd4df648cf8f6f0abf53087444cc6c",
    ),
    (
        include_str!("fixtures/turn-keys-request.ndjson"),
        "d2248b9bca703798a32863c449a723ed23ae60215f49db91a41f17ad74f65847",
        "f7a2a1bc8418183fab762d75c4aacb472bbd66c903f726b64a6f971a58856f4d",
    ),
    (
        include_str!("fixtures/turn-keys-all.ndjson"),
        "27b51794c7ee85dbf2b2fd612d346b802c52365b3197b0261007099bd4d4891b",
        "69ad5c45d7075ea42291f851d18bc476fc535ecdfa5de40d6cdfc0f3e49761aa",
    ),
];

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

/// **This crate's half of the `turn` rows' measurement**, per
/// `weaver-analysis-Spec` section 8.8 as of 2026-12-17. Our ordinary preload
/// of each recorded fixture carries `t-1` to `t-3` with exactly the members
/// each holds as pairs, beside any the election names, a `null` as `null`;
/// it carries `t-4` by the election alone. The whole stream is the one
/// carried to WeaverAgent's preload door in the measurement, held by its
/// sha256: a change to it means the measurement is run again before the
/// digest moves. Perturbations: the projection's keyed floor dropped,
/// `conversation` left out of the pairs it carries, or `turn.started` crossed
/// as its envelope only, and the stream differs. Keying on `conversation`
/// alone passes here, since every keyed start of these records holds it; the
/// test of section 8.8 above holds that case.
#[test]
fn the_measured_turn_records_preload_as_measured() {
    let t1 = serde_json::json!({"source":{"dialer":1000,"groups":[1000,900],"route":2},"loop":"gate","conversation":"billing"});
    let t2 = serde_json::json!({"source":{"dialer":1001,"groups":[1001],"route":0},"loop":"gate","conversation":null});
    let t3 = serde_json::json!({"conversation":null});
    for (index, (record, record_sha256, stream_sha256)) in TURN_KEYS.iter().enumerate() {
        assert_eq!(
            sha256_hex(record.as_bytes()),
            *record_sha256,
            "fixture {index}"
        );
        let (wire, report) = Door::loaded(record, &[]);
        assert_eq!(report["mode"], "recorded");
        let stream: String = wire.iter().map(|line| format!("{line}\n")).collect();
        assert_eq!(
            sha256_hex(stream.as_bytes()),
            *stream_sha256,
            "fixture {index}: the stream the door landed"
        );
        let starts: Vec<(serde_json::Value, serde_json::Value)> = frames_of(&wire, "turn.started")
            .into_iter()
            .map(|frame| (frame["envelope"]["turn"].clone(), frame["pairs"].clone()))
            .collect();
        let with = |keys: &serde_json::Value, request: &str| {
            let mut pairs = keys.clone();
            pairs["request"] = serde_json::json!(request);
            pairs
        };
        let expected = match index {
            0 => vec![
                ("t-1", t1.clone()),
                ("t-2", t2.clone()),
                ("t-3", t3.clone()),
            ],
            1 => vec![
                ("t-1", with(&t1, "hi")),
                ("t-2", with(&t2, "there")),
                ("t-3", with(&t3, "wind down")),
                ("t-4", serde_json::json!({"request":"older"})),
            ],
            _ => vec![
                ("t-1", t1.clone()),
                ("t-2", t2.clone()),
                ("t-3", t3.clone()),
                ("t-4", serde_json::json!({})),
            ],
        };
        let expected: Vec<(serde_json::Value, serde_json::Value)> = expected
            .into_iter()
            .map(|(turn, pairs)| (serde_json::json!(turn), pairs))
            .collect();
        assert_eq!(starts, expected, "fixture {index}");
        assert_eq!(
            frames_of(&wire, "conversation.set")[0]["pairs"],
            serde_json::json!({"channel":2,"conversation":"billing","uid":1000})
        );
    }
}

/// `derive` over `record`, which it finds at `at`, with `more` after its own
/// arguments: whether it derived, and what it said on standard error.
fn derive_at(at: &std::path::Path, more: &[&str]) -> (bool, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("derive")
        .arg(at)
        .args(["--as", "s", "--devices", "0"])
        .args(more)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    (out.status.success(), String::from_utf8(out.stderr).unwrap())
}

/// **`derive` does not write its declaration over the record it read**, named
/// by its path, by another path to it, by a hard link or by a symbolic one.
///
/// Perturbations: compare the paths as given alone, or leave out the device and
/// the inode, and this fails.
#[test]
fn derive_does_not_write_over_its_record() {
    let door = Door::new();
    let record = door.dir.join("record");
    std::fs::write(&record, SOURCE).unwrap();
    let (hard, soft) = (door.dir.join("hard"), door.dir.join("soft"));
    std::fs::hard_link(&record, &hard).unwrap();
    std::os::unix::fs::symlink(&record, &soft).unwrap();
    for out in [&record, &door.dir.join("./record"), &hard, &soft] {
        let (well, said) = derive_at(&record, &["--out", out.to_str().unwrap()]);
        assert!(!well, "{out:?} was written over");
        assert!(said.contains("is the record that derive reads"), "{said}");
        assert_eq!(std::fs::read_to_string(&record).unwrap(), SOURCE);
    }

    // The record on standard input is a file too, where the shell names one.
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(["derive", "-", "--as", "s", "--devices", "0", "--out"])
        .arg(&record)
        .stdin(std::fs::File::open(&record).unwrap())
        .output()
        .unwrap();
    assert!(!out.status.success(), "standard input was written over");
    assert_eq!(std::fs::read_to_string(&record).unwrap(), SOURCE);

    // Another file, there already or not, is written.
    let other = door.dir.join("declared");
    for _ in 0..2 {
        let (well, said) = derive_at(&record, &["--out", other.to_str().unwrap()]);
        assert!(well, "{said}");
        declared(&std::fs::read_to_string(&other).unwrap());
    }
}

/// **`preload --as` takes no option for the session's name**, as `derive` takes
/// none: the option after it was the name, and was not obeyed.
///
/// Perturbation: take any word for the name, and this fails.
#[test]
fn an_option_is_no_session_name() {
    let door = Door::new();
    for args in [&["--as", "--diagnostic"][..], &["--as", "--through", "r:1"]] {
        let out = door.invoke(SOURCE, args);
        assert!(!out.status.success() && out.stdout.is_empty(), "{args:?}");
        let said = String::from_utf8(out.stderr).unwrap();
        let said: serde_json::Value = serde_json::from_str(said.trim()).unwrap();
        assert_eq!(said["reason"], "ask_not_known", "{said}");
        assert_eq!(said["analysis_refusal"], "--as takes <session>", "{said}");
    }
}

/// **A run that plays on is not declared for a replay**, by the word and the
/// check of `preload --diagnostic`, whole or cut. One whose `load` names no
/// other run is declared as before.
///
/// Perturbations: leave the check out, ask it only of a cut, ask it only of a
/// whole run, drain the record without what the `load` says of it, or take a
/// `null` for a run. Each fails here.
#[test]
fn a_run_that_plays_on_is_not_declared() {
    let events: Vec<serde_json::Value> = SOURCE
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let run = events[0]["run"].as_str().unwrap().to_owned();
    let text = |events: &[serde_json::Value]| -> String {
        events.iter().map(|event| format!("{event}\n")).collect()
    };
    let turn = events
        .iter()
        .filter(|event| event["kind"] == "turn.closed")
        .find_map(|event| event["turn"].as_str()?.strip_prefix("t-"))
        .expect("a turn that closed");
    let through = format!("{run}:{turn}");
    let from = serde_json::json!({"run": "before", "through": 1});
    let mut on = events.clone();
    on[0]["payload"]["lineage"] = serde_json::json!({"built_from": from});
    let mut null = events.clone();
    null[0]["payload"]["lineage"] = serde_json::json!({"built_from": null});
    let door = Door::new();
    let at = door.dir.join("record");
    let cuts = [vec![], vec!["--run", &run], vec!["--through", &through]];
    for (record, reason, asks) in [
        (&events, None, &cuts[..]),
        (&null, None, &cuts[..]),
        (&on, Some("run_plays_on"), &cuts[..]),
    ] {
        std::fs::write(&at, text(record)).unwrap();
        for more in asks {
            let (well, said) = derive_at(&at, more);
            let Some(reason) = reason else {
                assert!(well, "{more:?}: {said}");
                continue;
            };
            assert!(!well, "{more:?} was declared");
            let said: serde_json::Value =
                serde_json::from_str(said.lines().next().unwrap()).unwrap();
            assert_eq!(said["reason"], reason, "{more:?}: {said}");
        }
    }
}
