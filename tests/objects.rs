//! conforms: analysis-parse-skips-the-unknown
//!
//! What this crate decodes as a record is one JSON object, per
//! `weaver-analysis-Spec` section 2 as of 2026-12-24: an event line, and a
//! member read into a struct of its own. A JSON array is neither, though it
//! holds a value for each member in the order a reader declares them. Every
//! record here is built in the test, and none is a real run's.

use std::process::{Command, Output};

use weaver_analysis::signals::{Ratio, Verdict};
use weaver_analysis::{Address, Answer, Drained, FieldReader, parse_record};

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "weaver-analysis-objects-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        Self(dir)
    }

    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).expect("the record writes");
        path.to_str().unwrap().to_owned()
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `record` drained through `reader` as a verb drains an input.
fn drain(record: impl std::io::BufRead, reader: &mut dyn weaver_analysis::Reader) -> Drained {
    weaver_analysis::input::drain_opened(&["record"], vec![Box::new(record)], reader).0
}

fn verb(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .output()
        .expect("runs")
}

/// A verb's reading without what names the input's own bytes: the header's
/// `records`, and a run's `digest`.
fn reading(out: &Output) -> Vec<serde_json::Value> {
    String::from_utf8(out.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| {
            let mut line: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
            if let Some(header) = line.get_mut("header").and_then(|h| h.as_object_mut()) {
                header.remove("records");
            }
            line
        })
        .collect()
}

fn event(sequence: usize, turn: &str, kind: &str, payload: &str) -> String {
    let turn = match turn {
        "" => String::new(),
        turn => format!(r#""turn":"{turn}","#),
    };
    format!(
        "{{\"session\":\"s\",\"run\":\"r\",{turn}\"sequence\":\"{sequence}\",\"kind\":\"{kind}\",\
         \"payload\":{payload}}}\n"
    )
}

/// One run of one turn and one generation, which every reading of a serving
/// record answers. It is not closed, so no reading names a digest of it.
fn record() -> String {
    [
        (
            "",
            "load",
            r#"{"composer":{"binary":"w"},"declaration":"d","state_member":true,"tee":{"all_kinds":true,"keys":[]}}"#,
        ),
        ("", "message.system", r#"{"role":"system","content":[]}"#),
        ("t-1", "turn.started", r#"{"request":"q"}"#),
        ("t-1", "message.user", r#"{"role":"user","content":[]}"#),
        (
            "t-1",
            "model.request",
            r#"{"rendered":"p","template":"t","sampling":{"temperature":0.5,"top_p":0.9,"top_k":0,"repetition_penalty":1.0,"repetition_window":0,"seed":1,"generation_seed":2},"stop":{"max_tokens":8}}"#,
        ),
        (
            "t-1",
            "model.output",
            r#"{"emission":"a","finish":"completed","resident":3,"capacity":64}"#,
        ),
        (
            "t-1",
            "model.measurement",
            r#"{"model":"m","weights_hash":"h","input_tokens":[1],"output_tokens":[2],"entropies":[0.5],"surprisals":[0.5]}"#,
        ),
        (
            "t-1",
            "message.assistant",
            r#"{"role":"assistant","content":[]}"#,
        ),
        ("t-1", "turn.closed", r#"{"close":"clean","reply":{}}"#),
    ]
    .iter()
    .enumerate()
    .map(|(at, (turn, kind, payload))| event(at, turn, kind, payload))
    .collect()
}

/// **An array line is an event to no reader**, whichever reader's order its
/// elements stand in: the order of `inventory.rs` and `signals.rs`
/// (`sequence`, `session`, `run`, `turn`, `kind`, `payload`), that of
/// `transcript.rs` (`sequence`, `run`, `turn`, `kind`, `causal_parent`,
/// `monotonic_ns`, `payload`) and that of `record.rs` (`session`, `run`,
/// `turn`, `sequence`, `kind`, `subsystem`). Each line here would open a run
/// or a turn, or score the run, where it was read by position, so each verb
/// answers the record with the four lines as it answers the record without
/// them, and says of them on standard error only that it passed four lines
/// over: a line that is no event is read by nothing and named nowhere.
///
/// Perturbation: derive the trait as before on `Line` of `inventory.rs`, on
/// `Envelope` of `transcript.rs`, on `SignalEvent` of `signals.rs` or on
/// `Line` of `stages.rs`, and this fails under `runs`, `transcript`, `signals`
/// or `stages`: a second run, a second
/// turn, and a verdict the run never closed on. Each watched. `record.rs` took no array before this
/// act, its envelope being flattened; it is an object by the same trait
/// since 2026-12-26, and the verbs that read through it stand here for it.
#[test]
fn an_array_line_is_an_event_to_no_reader() {
    let scratch = Scratch::new("lines");
    let plain = record();
    let mut arrays = plain.clone();
    for line in [
        r#"["90","s","other",null,"load",{}]"#,
        r#"["93","s","r",null,"score",{"predicate":"p","passed":true}]"#,
        r#"["91","r","t-9","turn.started",null,null,{}]"#,
        r#"["s","other","t-9","92","turn.started","harness"]"#,
    ] {
        arrays.push_str(line);
        arrays.push('\n');
    }
    let plain = scratch.write("plain.ndjson", &plain);
    let arrays = scratch.write("arrays.ndjson", &arrays);
    let verbs: [&[&str]; 8] = [
        &["runs"],
        &["stages", "--docs", "d"],
        &["transcript"],
        &["chat"],
        &["signals"],
        &["acts"],
        &["derive", "--as", "d", "--devices", "0"],
        &["preload", "-"],
    ];
    for arguments in verbs {
        let of = |path: &str| {
            let mut all = vec![arguments[0], path];
            all.extend(&arguments[1..]);
            verb(&all)
        };
        let (without, with) = (of(&plain), of(&arrays));
        assert!(without.status.success(), "{arguments:?}: {without:?}");
        assert!(with.status.success(), "{arguments:?}: {with:?}");
        assert!(!with.stdout.is_empty(), "{arguments:?} wrote its reading");
        if arguments[0] == "derive" || arguments[0] == "preload" {
            assert_eq!(with.stdout, without.stdout, "{arguments:?}");
        } else {
            assert_eq!(reading(&with), reading(&without), "{arguments:?}");
        }
        // `preload`'s report names nothing of its input's bytes either.
        let said = String::from_utf8(with.stderr).unwrap();
        let (passed, rest): (Vec<&str>, Vec<&str>) = said
            .lines()
            .partition(|line| line.starts_with(r#"{"passed_over":"#));
        assert_eq!(passed.len(), 1, "{arguments:?}: {said}");
        assert!(passed[0].contains(r#""lines":4,"#), "{arguments:?}: {said}");
        assert_eq!(
            rest,
            String::from_utf8(without.stderr)
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            "{arguments:?}"
        );
    }
}

fn line(run: &str, sequence: u64, kind: &str, payload: &str) -> String {
    format!(
        "{{\"session\":\"s\",\"run\":\"{run}\",\"sequence\":\"{sequence}\",\"kind\":\"{kind}\",\
         \"payload\":{payload}}}\n"
    )
}

/// **A `load.lineage` that is an array names no run**: read by position,
/// `["r-a",1]` would bind the chain to run `r-a` at sequence 1 as the object
/// does. The object binds it, and the array refuses as malformed.
///
/// Perturbation: derive the trait as before on `Named` of `lineage.rs` and
/// the array's chain is followed. Watched.
#[test]
fn a_lineage_that_is_an_array_is_malformed() {
    let record = |lineage: &str| {
        [
            line("r-a", 0, "load", "{}"),
            line("r-a", 1, "turn.closed", "{}"),
            line("r-b", 0, "load", &format!(r#"{{"lineage":{lineage}}}"#)),
        ]
        .concat()
    };
    let events = parse_record(&record(r#"{"run":"r-a","sequence":1}"#));
    let chain = weaver_analysis::lineage::chain(&events).expect("the object's chain");
    assert_eq!(chain.len(), 3, "both runs, through the sequence named");
    let events = parse_record(&record(r#"["r-a",1]"#));
    let refusal = weaver_analysis::lineage::chain(&events).expect_err("an array names nothing");
    assert!(
        refusal.why.contains("load.lineage is malformed"),
        "{}",
        refusal.why
    );
}

/// **A `load.tee` that is an array elects nothing, and so does one whose
/// entry is an array**: read by position, `[false,[]]` is a rule and
/// `["message.user",["role"]]` an entry of one.
///
/// Perturbation: derive the trait as before on `Election` or on
/// `ElectedKind` of `selection.rs` and the array is read. Each watched.
#[test]
fn an_election_that_is_an_array_is_malformed() {
    use weaver_analysis::selection::Election;
    let object = r#"{"all_kinds":false,"keys":[{"kind":"message.user","paths":["role"]}]}"#;
    let rule: Election = serde_json::from_str(object).expect("the object is a rule");
    assert_eq!(
        serde_json::to_string(&rule).unwrap(),
        object,
        "and it is written as it was"
    );
    assert!(serde_json::from_str::<Election>("[false,[]]").is_err());
    let entry = r#"{"all_kinds":false,"keys":[["message.user",["role"]]]}"#;
    assert!(serde_json::from_str::<Election>(entry).is_err());
}

/// **A member that is no object refuses in the words it had**: the ground
/// names the struct that was expected, as a derived reading of it says. The
/// words are read by a caller of the refusal, and none is reworded.
///
/// Perturbation: say "an object" for what was expected and each fails.
/// Watched.
#[test]
fn a_member_that_is_no_object_refuses_in_the_words_it_had() {
    use weaver_analysis::selection::Election;
    let said = |text: &str| {
        serde_json::from_str::<Election>(text)
            .expect_err("no object")
            .to_string()
    };
    assert_eq!(
        said(r#""x""#),
        r#"invalid type: string "x", expected struct Election at line 1 column 3"#
    );
    let entry = said(r#"{"all_kinds":false,"keys":[7]}"#);
    assert!(
        entry.starts_with("invalid type: integer `7`, expected struct ElectedKind at "),
        "{entry}"
    );
    let events = parse_record(&line("r-b", 0, "load", r#"{"lineage":"x"}"#));
    let refusal = weaver_analysis::lineage::chain(&events).expect_err("a string names nothing");
    assert!(
        refusal.why.ends_with(
            r#"load.lineage is malformed: invalid type: string "x", expected struct Named at line 1 column 3"#
        ),
        "{}",
        refusal.why
    );
}

/// **A `score` that is an array is no verdict, and neither is one whose
/// `ratio` is an array**, at the top of a record's `score` event and as a
/// member of another value alike.
///
/// Perturbation: derive the trait as before on `Verdict` or on `Ratio` of
/// `signals.rs` and the array is read. Each watched.
#[test]
fn a_verdict_that_is_an_array_is_unreadable() {
    let object = r#"{"predicate":"p","passed":true,"ratio":{"measured":1,"denominator":2}}"#;
    let verdict: Verdict = serde_json::from_str(object).expect("the object is a verdict");
    assert_eq!(
        verdict.ratio,
        Some(Ratio {
            measured: 1,
            denominator: 2
        })
    );
    assert_eq!(serde_json::to_string(&verdict).unwrap(), object);
    assert!(serde_json::from_str::<Verdict>(r#"["p",true]"#).is_err());
    let ratio = r#"{"predicate":"p","passed":true,"ratio":[1,2]}"#;
    assert!(serde_json::from_str::<Verdict>(ratio).is_err());
    // As a member of another, which is how a summary read back holds one.
    let held =
        |verdict: &str| serde_json::from_str::<Vec<Option<Verdict>>>(&format!("[null,{verdict}]"));
    assert_eq!(held(object).expect("a verdict held"), [None, Some(verdict)]);
    assert!(held(r#"["p",true]"#).is_err());
}

/// **A candidate that is an array places no draw**: read by position, `[100]`
/// is the candidate of token 100. The list is then no list of candidates, so
/// the draw is the measurement's, as it is for a rank past the list.
///
/// Perturbation: derive the trait as before on `Peek` of `field.rs` and the
/// draw is the array's 100. Watched.
#[test]
fn a_candidate_that_is_an_array_places_no_draw() {
    let record = |ranked: &str| {
        [
            r#"{"session":"s","run":"r","sequence":"0","kind":"load","payload":{"field":2}}"#.to_owned(),
            r#"{"session":"s","run":"r","turn":"t-1","sequence":"1","kind":"turn.started"}"#.to_owned(),
            format!(
                r#"{{"session":"s","run":"r","turn":"t-1","sequence":"2","kind":"model.field","payload":{{"position":10,"ranked":{ranked},"realized":0}}}}"#
            ),
            r#"{"session":"s","run":"r","turn":"t-1","sequence":"3","kind":"model.measurement","payload":{"output_tokens":[7],"entropies":[0.5]}}"#.to_owned(),
        ]
        .join("\n")
            + "\n"
    };
    let drawn = |ranked: &str| {
        let mut answers: Vec<Answer> = Vec::new();
        let mut emit = |answer: &Answer| answers.push(answer.clone());
        let mut reader = FieldReader::new(Address::parse("t-1:10").unwrap(), None, &mut emit);
        let drained = drain(
            std::io::Cursor::new(record(ranked).into_bytes()),
            &mut reader,
        );
        if drained == Drained::Exhausted {
            reader.finish();
        }
        assert_eq!(answers.len(), 1, "{ranked}");
        answers[0].drawn
    };
    assert_eq!(
        drawn(r#"[{"token":100,"probability":0.9},{"token":101,"probability":0.1}]"#),
        Some(100)
    );
    assert_eq!(drawn("[[100],[101]]"), Some(7));
}
