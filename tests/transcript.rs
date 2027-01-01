//! The watches of `transcript`, one run's turns, messages and generations
//! in landing order, per `weaver-analysis-Spec` section 5 as of 2026-12-02.
//! The real record is `tests/fixtures/two-loads.ndjson`, whose provenance and
//! sha256 `tests/runs.rs` holds.

use std::process::{Command, Output, Stdio};

const FIXTURE: &str = include_str!("fixtures/two-loads.ndjson");
const LEFT: &str = "2026-11-18T20:46:33.019Z-a1-c7d00f68c4fd6cff";
const RIGHT: &str = "2026-11-18T21:23:50.100Z-a1-6fce877b6b0deae6";

fn verb(arguments: &[&str], stdin: &str) -> Output {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn lines(out: &Output) -> (Vec<serde_json::Value>, String) {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let raw = String::from_utf8(out.stdout.clone()).unwrap();
    (
        raw.lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        raw,
    )
}

/// **A run's transcript is its turn, its messages and its generation, in the
/// order the record landed them, and only that run's.** The real record's
/// first run reads as its turn opening, the system and user messages, the
/// generation with the text the model emitted, the assistant's message and
/// the turn's close. The content crosses as the record spelled it. The
/// generation's index is the one `signals` gives its entry for the run, and
/// its text is the entry's `emission`, so the two join.
///
/// Perturbations: write lines from the other run too and the count fails;
/// sort the lines by kind and the order fails; re-encode the content and the
/// spelling check fails; drop the output's emission and the join fails.
/// Watched under each.
#[test]
fn a_run_reads_in_landing_order_and_joins_the_series() {
    for (run, other) in [(LEFT, RIGHT), (RIGHT, LEFT)] {
        let out = verb(&["transcript", "-", "--run", run], FIXTURE);
        let (list, raw) = lines(&out);
        let kinds: Vec<&str> = list.iter().map(|l| l["kind"].as_str().unwrap()).collect();
        assert_eq!(
            kinds,
            [
                "turn.started",
                "message.system",
                "message.user",
                "generation",
                "message.assistant",
                "turn.closed"
            ]
        );
        let sequences: Vec<&str> = list
            .iter()
            .map(|l| l["sequence"].as_str().unwrap())
            .collect();
        assert_eq!(sequences, ["2", "3", "4", "6", "8", "9"]);
        assert_eq!(list[0]["header"]["runs"], serde_json::json!([run]));
        assert!(!raw.contains(other));
        let generation = &list[3];
        assert_eq!(generation["generation"], 0);
        assert_eq!(generation["emission"], "implementation");
        assert_eq!(generation["finish"], "completed");
        assert_eq!(generation["output_count"], 1);
        assert_eq!(generation["measured"], "7");
        assert_eq!(list[5]["close"], "clean");
        assert!(raw.contains(r#""content":[{"type":"text","text":"implementation"}]"#));

        let series = verb(&["signals", "-"], FIXTURE);
        let summary: serde_json::Value =
            serde_json::from_slice(series.stdout.split(|b| *b == b'\n').next().unwrap()).unwrap();
        let entries: Vec<&serde_json::Value> = summary["generations"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["run"] == run)
            .collect();
        assert_eq!(entries[0]["emission"], generation["emission"]);
        assert_eq!(entries[0]["output_count"], generation["output_count"]);
    }
}

fn line(run: &str, sequence: u64, kind: &str, turn: Option<&str>, payload: &str) -> String {
    let turn = turn.map_or(String::new(), |t| format!(r#""turn":"{t}","#));
    format!(
        r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}","payload":{payload}}}"#
    ) + "\n"
}

/// **Each generation stands where its output landed, and its index counts as
/// `signals` counts.** A measurement whose tokens do not read gets no index,
/// and the next readable one takes the next. An output no measurement closed
/// shows its text with no index, a measurement with no output before it in
/// its turn stands where it landed, and a `null` emission is absent. A tool
/// result is a message like the others, with its content spelled as the
/// record spelled it.
///
/// Perturbations: index every measurement and the indices fail; move an
/// unmeasured output after the lines that landed after it and the order fails; let a `null` cross and
/// the absence check fails; carry an output into a measurement of another
/// turn and the stand-alone case fails; drop messages other than the three
/// conversation roles and the tool result is lost. Watched under each.
#[test]
fn generations_stand_where_they_landed_and_index_as_signals_does() {
    let text = [
        line("r", 0, "load", None, "{}"),
        line("r", 1, "turn.started", Some("t-1"), "{}"),
        line(
            "r",
            2,
            "model.output",
            Some("t-1"),
            r#"{"emission":"one","finish":"tool_call"}"#,
        ),
        line(
            "r",
            3,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":[1,2]}"#,
        ),
        line(
            "r",
            4,
            "message.tool_result",
            Some("t-1"),
            r#"{"role":"tool", "content":[ {"type":"text","text":"ok"} ]}"#,
        ),
        line("r", 5, "model.output", Some("t-1"), r#"{"emission":null}"#),
        line(
            "r",
            6,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":"unreadable"}"#,
        ),
        line(
            "r",
            7,
            "model.output",
            Some("t-1"),
            r#"{"emission":"never measured"}"#,
        ),
        line("r", 8, "turn.closed", Some("t-1"), r#"{"close":"clean"}"#),
        line("r", 9, "turn.started", Some("t-2"), "{}"),
        line(
            "r",
            10,
            "model.measurement",
            Some("t-2"),
            r#"{"output_tokens":[3]}"#,
        ),
        line("r", 11, "unload", None, "{}"),
    ]
    .concat();
    let out = verb(&["transcript", "-"], &text);
    let (list, raw) = lines(&out);
    let shape: Vec<(String, String, Option<u64>)> = list
        .iter()
        .map(|l| {
            (
                l["kind"].as_str().unwrap().to_string(),
                l["sequence"].as_str().unwrap().to_string(),
                l.get("generation").and_then(|g| g.as_u64()),
            )
        })
        .collect();
    let expected: Vec<(String, String, Option<u64>)> = [
        ("turn.started", "1", None),
        ("generation", "2", Some(0)),
        ("message.tool_result", "4", None),
        ("generation", "5", None),
        ("generation", "7", None),
        ("turn.closed", "8", None),
        ("turn.started", "9", None),
        ("generation", "10", Some(1)),
    ]
    .into_iter()
    .map(|(k, s, g)| (k.to_string(), s.to_string(), g))
    .collect();
    assert_eq!(shape, expected);
    assert_eq!(list[1]["emission"], "one");
    assert_eq!(list[1]["measured"], "3");
    assert!(
        list[3].get("emission").is_none(),
        "a null emission is absent"
    );
    assert_eq!(list[3]["measured"], "6");
    assert_eq!(list[4]["emission"], "never measured");
    assert!(list[4].get("measured").is_none());
    assert!(list[7].get("emission").is_none());
    assert_eq!(list[7]["measured"], "10");
    assert!(
        raw.contains(r#""content":[ {"type":"text","text":"ok"} ]"#),
        "{raw}"
    );
}

/// **An output that was not measured by the next request is no later
/// measurement's.** It keeps its text and no index, and the measurement
/// stands where it landed with no text. No count stands past it but one that
/// a cut stated after it.
///
/// Perturbation: keep the output over the request, keep the count from before
/// it, or drop the cut that landed in it, and this fails.
#[test]
fn an_output_before_a_request_is_not_closed_by_what_follows() {
    let turn = |sequence, kind, payload: &str| line("r", sequence, kind, Some("t-1"), payload);
    let measured = |sequence| {
        turn(
            sequence,
            "model.measurement",
            r#"{"input_tokens":[1],"output_tokens":[2]}"#,
        )
    };
    let output = |sequence, text: &str, resident: u64| {
        let payload = format!(r#"{{"emission":"{text}","resident":{resident}}}"#);
        turn(sequence, "model.output", &payload)
    };
    let of = |cut: &str| {
        let text = [
            line("r", 0, "load", None, "{}"),
            turn(1, "turn.started", "{}"),
            output(2, "one", 20),
            measured(3),
            output(4, "left", 30),
            cut.to_owned(),
            turn(6, "model.request", "{}"),
            measured(7),
            turn(8, "turn.closed", r#"{"close":"clean"}"#),
        ];
        lines(&verb(&["transcript", "-"], &text.concat())).0
    };
    let list = of("");
    let sequences: Vec<&str> = list
        .iter()
        .map(|l| l["sequence"].as_str().unwrap())
        .collect();
    assert_eq!(sequences, ["1", "2", "4", "7", "8"]);
    let (left, own) = (&list[2], &list[3]);
    assert_eq!(left["emission"], "left");
    for absent in ["measured", "generation", "output_count"] {
        assert!(left.get(absent).is_none(), "{absent}: {left}");
    }
    assert_eq!(
        (&own["measured"], &own["generation"]),
        (&"7".into(), &1.into())
    );
    for absent in ["emission", "resident", "resident_before"] {
        assert!(own.get(absent).is_none(), "{absent}: {own}");
    }
    let cut = turn(5, "flush", r#"{"resident_before":30,"resident_after":12}"#);
    let list = of(&cut);
    assert_eq!(list[3]["resident_before"], 12, "{}", list[3]);
}

/// **A generation line carries what its measurement prefilled and how long
/// each phase took, as the record spelled them, and the context's count
/// before it.** On the real records: `serving-source.ndjson`'s two turns
/// prefill 17 and 43 tokens, and its second turn starts from the first's
/// resident 73, so its residual is 560 - 73 - 43 - 443 = 1. Its first turn
/// follows no stated count and carries none. `two-loads.ndjson`'s generation
/// follows a flush to 0: 97 - 0 - 95 - 1 = 1. Both timings cross as the
/// record's decimal strings. Every turn of these records finished
/// `completed`: none was cut at `max_tokens`.
///
/// Perturbations: count `output_tokens` as the input and the counts fail;
/// write the timings as numbers and the spelling check fails; swap the two
/// timings and the values fail; take no count from a generation and the
/// second turn's `resident_before` fails. Watched under each.
#[test]
fn a_generation_carries_its_counts_and_timings_as_measured() {
    const SERVING: &str = include_str!("fixtures/serving-source.ndjson");
    let (list, raw) = lines(&verb(&["transcript", "-"], SERVING));
    let generations: Vec<&serde_json::Value> =
        list.iter().filter(|l| l["kind"] == "generation").collect();
    assert_eq!(generations.len(), 2);
    let (first, second) = (generations[0], generations[1]);
    assert_eq!(first["input_count"], 17);
    assert_eq!(first["prefill_ns"], "2210990");
    assert_eq!(first["decode_ns"], "57983901");
    assert_eq!(first["resident"], 73);
    assert!(first.get("resident_before").is_none(), "{first}");
    assert!(first.get("residual").is_none(), "{first}");
    assert_eq!(second["input_count"], 43);
    assert_eq!(second["output_count"], 443);
    assert_eq!(second["prefill_ns"], "2623498");
    assert_eq!(second["decode_ns"], "1498954605");
    assert_eq!(second["resident"], 560);
    assert_eq!(second["resident_before"], 73);
    assert_eq!(second["residual"], 1);
    assert!(
        raw.contains(r#""prefill_ns":"2210990","decode_ns":"57983901""#),
        "{raw}"
    );

    for run in [LEFT, RIGHT] {
        let (list, _) = lines(&verb(&["transcript", "-", "--run", run], FIXTURE));
        let generation = &list[3];
        assert_eq!(generation["input_count"], 95);
        assert_eq!(generation["resident"], 97);
        assert_eq!(generation["resident_before"], 0);
        assert_eq!(generation["residual"], 1);
    }
}

/// **The resident chain is the record's own counts, one per context, printed
/// and never judged.** A run's `load` opens it empty, so a flush before it
/// is not this load's. A `flush` or an `elision` sets its context's count to
/// its `resident_after`, and each generation's `resident` sets its own
/// context's, the context being the one its measurement's `adapter` names by
/// its scale. A generation at another scale does not read the base's count.
/// A residual below zero is printed as it falls. An output no measurement
/// closed leaves no count standing in any context, one carried into another
/// turn's measurement included, and a measurement with no output before it
/// has no `resident`, so its context has none after it. A cut that lands
/// between an output and its measurement stands after that generation, and
/// a scale is its value, a `null` one the base context.
/// A measurement with no `input_tokens` or `timings` carries neither.
///
/// Perturbations: keep the chain across the `load`; ignore the flush; ignore
/// the elision; key every context as one; keep the chain past an unclosed
/// output, or past one carried into another turn; drop a residual below zero;
/// keep a count past a measurement with no output; apply a cut inside a
/// generation before it closes; key a scale by its spelling; key a `null`
/// scale inside an adapter apart from a flush's. Each fails its row. Watched
/// under each.
#[test]
fn the_resident_chain_is_the_record_s_own_counts() {
    let measured = |sequence: u64, inputs: &str, outputs: &str, adapter: &str| {
        line(
            "r",
            sequence,
            "model.measurement",
            Some("t-1"),
            &format!(r#"{{"input_tokens":{inputs},"output_tokens":{outputs}{adapter}}}"#),
        )
    };
    let output = |sequence: u64, resident: u64| {
        line(
            "r",
            sequence,
            "model.output",
            Some("t-1"),
            &format!(r#"{{"emission":"e","finish":"completed","resident":{resident}}}"#),
        )
    };
    const HALF: &str = r#","adapter":{"artifact":"a","sha256":"0","scale":0.5}"#;
    let text = [
        line(
            "r",
            0,
            "flush",
            None,
            r#"{"resident_after":5,"scale":null}"#,
        ),
        line("r", 1, "load", None, "{}"),
        line("r", 2, "turn.started", Some("t-1"), "{}"),
        output(3, 20),
        measured(4, "[1,2,3]", "[1,2]", r#","adapter":null"#),
        line(
            "r",
            5,
            "flush",
            Some("t-1"),
            r#"{"keep":10,"resident_before":20,"resident_after":10,"scale":null}"#,
        ),
        output(6, 16),
        measured(7, "[1,2,3,4]", "[1]", ""),
        output(8, 9),
        measured(9, "[1,2]", "[1]", HALF),
        line(
            "r",
            10,
            "elision",
            Some("t-1"),
            r#"{"from":2,"to":6,"resident_before":16,"resident_after":12,"scale":null}"#,
        ),
        output(11, 14),
        measured(12, "[1,2]", "[1,2,3,4]", ""),
        output(13, 30),
        measured(14, "[1,2,3]", "[1]", HALF),
        output(15, 40),
        output(16, 45),
        measured(17, "[1]", "[1]", ""),
        measured(18, "[1]", "[1]", ""),
        output(19, 50),
        line(
            "r",
            20,
            "model.measurement",
            Some("t-1"),
            r#"{"output_tokens":[1]}"#,
        ),
        output(21, 60),
        line("r", 22, "turn.started", Some("t-2"), "{}"),
        line(
            "r",
            23,
            "model.measurement",
            Some("t-2"),
            &format!(r#"{{"input_tokens":[1],"output_tokens":[1]{HALF}}}"#),
        ),
        line(
            "r",
            24,
            "model.output",
            Some("t-2"),
            r#"{"emission":"e","resident":70}"#,
        ),
        line(
            "r",
            25,
            "model.measurement",
            Some("t-2"),
            r#"{"input_tokens":[1],"output_tokens":[1]}"#,
        ),
        line("r", 26, "unload", None, "{}"),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-"], &text));
    // A member present as anything but an integer reads as `Some(None)`.
    let number = |line: &serde_json::Value, member: &str| line.get(member).map(|v| v.as_i64());
    type Row = (
        String,
        Option<Option<i64>>,
        Option<Option<i64>>,
        Option<Option<i64>>,
    );
    let shape: Vec<Row> = list
        .iter()
        .filter(|l| l["kind"] == "generation")
        .map(|l| {
            (
                l["sequence"].as_str().unwrap().to_string(),
                number(l, "resident"),
                number(l, "resident_before"),
                number(l, "residual"),
            )
        })
        .collect();
    let row = |sequence: &str,
               resident: Option<i64>,
               before: Option<i64>,
               residual: Option<i64>|
     -> Row {
        (
            sequence.to_string(),
            resident.map(Some),
            before.map(Some),
            residual.map(Some),
        )
    };
    assert_eq!(
        shape,
        [
            row("3", Some(20), None, None),
            row("6", Some(16), Some(10), Some(1)),
            row("8", Some(9), None, None),
            row("11", Some(14), Some(12), Some(-4)),
            row("13", Some(30), Some(9), Some(17)),
            row("15", Some(40), None, None),
            row("16", Some(45), None, None),
            row("18", None, Some(45), None),
            row("19", Some(50), None, None),
            row("21", Some(60), None, None),
            row("23", None, None, None),
            row("24", Some(70), None, None),
        ]
    );
    let last = list.iter().find(|l| l["sequence"] == "19").unwrap();
    for absent in ["input_count", "prefill_ns", "decode_ns"] {
        assert!(last.get(absent).is_none(), "{last}");
    }
    assert_eq!(list[1]["input_count"], 3);

    // **A cut that lands inside a generation is the generation's after, not
    // its before**, and one scale is one context however it is spelled: a
    // flush at `0.50` landing between an output at `0.5` and its measurement
    // leaves that generation's count before it 20 and the next one's 10, and
    // a `null` scale inside an adapter is the base context a flush's `null`
    // names.
    let at = |scale: &str| format!(r#","adapter":{{"artifact":"a","sha256":"0","scale":{scale}}}"#);
    let text = [
        line("r", 0, "load", None, "{}"),
        line("r", 1, "turn.started", Some("t-1"), "{}"),
        output(2, 20),
        measured(3, "[1,2,3]", "[1,2]", &at("0.5")),
        output(4, 30),
        line(
            "r",
            5,
            "flush",
            Some("t-1"),
            r#"{"resident_after":10,"scale":0.50}"#,
        ),
        measured(6, "[1,2,3,4]", "[1]", &at("0.5")),
        output(7, 15),
        measured(8, "[1,2,3,4]", "[1]", &at("5e-1")),
        line(
            "r",
            9,
            "flush",
            Some("t-1"),
            r#"{"resident_after":3,"scale":null}"#,
        ),
        output(10, 8),
        measured(11, "[1,2,3,4]", "[1]", &at("null")),
        line("r", 12, "unload", None, "{}"),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-"], &text));
    let shape: Vec<Row> = list
        .iter()
        .filter(|l| l["kind"] == "generation")
        .map(|l| {
            (
                l["sequence"].as_str().unwrap().to_string(),
                number(l, "resident"),
                number(l, "resident_before"),
                number(l, "residual"),
            )
        })
        .collect();
    assert_eq!(
        shape,
        [
            row("2", Some(20), None, None),
            row("4", Some(30), Some(20), Some(5)),
            row("7", Some(15), Some(10), Some(0)),
            row("10", Some(8), Some(3), Some(0)),
        ]
    );
}

/// **A cut that names no scale cuts the load's context**, as the trace
/// Spec has a base-only load's cut and a diagnostic run's carry none. The
/// load's context is the scale its `model.context` with no `prefix` names,
/// or the one context of a load whose measurements name no scale. Until the
/// record names it, such a cut is held, and a generation it may have cut
/// carries no count before it: three turns at 0.7, each after a flush with
/// no scale, read no `resident_before` rather than the last turn's count,
/// and a fourth with no flush between reads the third's. Where the load's
/// `model.context` names 0.7, the same turns read 0 and 1 after each flush.
/// A `null` `prefix` is no prefix. Scales key as the harness keys them, by
/// the f32 each narrows to: 0.699999988079071 is 0.7, and -0.0 is 0. A cut
/// held inside an output from before the run's `load` does not cross it, nor
/// does the output: a measurement after the load pairs with none. A held cut
/// is not placed over a later measurement that left no count standing.
///
/// Perturbations: file a scaleless cut under the base context; ignore the
/// load's `model.context`; take a context with a `prefix` as the load's; key
/// by the f64; keep -0 apart from 0; read past a held cut; let a held cut
/// shadow a later count; read a `null` prefix as a prefix; keep an open
/// output's cuts across the `load`; keep the open output across the `load`;
/// forget a statement of no count, so a held cut is placed over it. Each
/// fails its row. Watched under each.
#[test]
fn a_cut_naming_no_scale_cuts_the_load_s_context() {
    let adapter =
        |scale: &str| format!(r#","adapter":{{"artifact":"a","sha256":"0","scale":{scale}}}"#);
    let measured = |sequence: u64, scale: &str| {
        line(
            "r",
            sequence,
            "model.measurement",
            Some("t-1"),
            &format!(
                r#"{{"input_tokens":[1,2],"output_tokens":[1]{}}}"#,
                adapter(scale)
            ),
        )
    };
    let output = |sequence: u64, resident: u64| {
        line(
            "r",
            sequence,
            "model.output",
            Some("t-1"),
            &format!(r#"{{"emission":"e","resident":{resident}}}"#),
        )
    };
    let flush = |sequence: u64, scale: &str| {
        line(
            "r",
            sequence,
            "flush",
            Some("t-1"),
            &format!(r#"{{"resident_before":4,"resident_after":0{scale}}}"#),
        )
    };
    let read = |text: &str| -> Vec<(String, Option<i64>, Option<i64>)> {
        let (list, _) = lines(&verb(&["transcript", "-"], text));
        list.iter()
            .filter(|l| l["kind"] == "generation")
            .map(|l| {
                (
                    l["sequence"].as_str().unwrap().to_string(),
                    l.get("resident_before").and_then(|v| v.as_i64()),
                    l.get("residual").and_then(|v| v.as_i64()),
                )
            })
            .collect()
    };
    let row = |sequence: &str, before: Option<i64>, residual: Option<i64>| {
        (sequence.to_string(), before, residual)
    };
    let turns = |opening: &str| {
        [
            line("r", 0, "load", None, "{}"),
            opening.to_string(),
            line("r", 2, "turn.started", Some("t-1"), "{}"),
            flush(3, ""),
            output(4, 4),
            measured(5, "0.7"),
            flush(6, ""),
            output(7, 4),
            measured(8, "0.7"),
            flush(9, ""),
            output(10, 4),
            measured(11, "0.7"),
            output(12, 8),
            measured(13, "0.7"),
            output(14, 10),
            measured(15, "0"),
            flush(16, r#","scale":-0.0"#),
            output(17, 5),
            measured(18, "0"),
            line("r", 19, "unload", None, "{}"),
        ]
        .concat()
    };

    let unnamed = turns(&line(
        "r",
        1,
        "model.context",
        None,
        r#"{"scale":0.5,"prefix":{"tokens":1}}"#,
    ));
    assert_eq!(
        read(&unnamed),
        [
            row("4", None, None),
            row("7", None, None),
            row("10", None, None),
            row("12", Some(4), Some(1)),
            row("14", None, None),
            row("17", Some(0), Some(2)),
        ]
    );

    for opening in [
        r#"{"scale":0.699999988079071,"adapter":{"artifact":"a","sha256":"0"}}"#,
        r#"{"scale":0.7,"adapter":{"artifact":"a","sha256":"0"},"prefix":null}"#,
    ] {
        let named = turns(&line("r", 1, "model.context", None, opening));
        assert_eq!(
            read(&named),
            [
                row("4", Some(0), Some(1)),
                row("7", Some(0), Some(1)),
                row("10", Some(0), Some(1)),
                row("12", Some(4), Some(1)),
                row("14", None, None),
                row("17", Some(0), Some(2)),
            ]
        );
    }

    // A cut held inside an output from before the run's `load` is not the
    // load's: no count stands at the load.
    let before_load = [
        output(0, 9),
        line(
            "r",
            1,
            "flush",
            Some("t-1"),
            r#"{"resident_after":0,"scale":0.7}"#,
        ),
        line("r", 2, "load", None, "{}"),
        line("r", 3, "turn.started", Some("t-1"), "{}"),
        output(4, 4),
        measured(5, "0.7"),
        line("r", 6, "unload", None, "{}"),
    ]
    .concat();
    assert_eq!(
        read(&before_load),
        [row("0", None, None), row("4", None, None)]
    );

    // Nor does the output itself: a measurement after the load closes no
    // output from before it, so its own line carries no `resident` and the
    // next generation no count before it, rather than the pre-load 9.
    let across_load = [
        output(0, 9),
        line("r", 1, "load", None, "{}"),
        measured(2, "0.7"),
        output(3, 12),
        measured(4, "0.7"),
        line("r", 5, "unload", None, "{}"),
    ]
    .concat();
    assert_eq!(
        read(&across_load),
        [
            row("0", None, None),
            row("2", None, None),
            row("3", None, None)
        ]
    );

    // A held cut is not placed over a later statement of no count: a
    // measurement at 0.7 with no output after the scaleless flush leaves no
    // count there, and naming 0.7 the load's context afterward does not
    // bring the flush's 0 back.
    let stated_after = [
        line("r", 0, "load", None, "{}"),
        line("r", 1, "turn.started", Some("t-1"), "{}"),
        flush(2, ""),
        measured(3, "0.7"),
        line("r", 4, "model.context", None, r#"{"scale":0.7}"#),
        output(5, 4),
        measured(6, "0.7"),
        line("r", 7, "unload", None, "{}"),
    ]
    .concat();
    assert_eq!(
        read(&stated_after),
        [row("3", None, None), row("5", None, None)]
    );
}

/// **Which run is read is never guessed.** A record of two runs refuses
/// without `--run`, naming both; `--run` naming a run the record does not hold
/// refuses naming it; and a record holding no run refuses.
///
/// Perturbations: take the first run when none is named and the two-run case
/// answers; answer an unknown run with an empty success and that case does.
/// Watched under each.
#[test]
fn the_run_is_named_or_the_only_one() {
    for (arguments, named) in [
        (
            vec!["transcript", "-"],
            format!("more than one run ({LEFT} and {RIGHT})"),
        ),
        (
            vec!["transcript", "-", "--run", "z"],
            "the record holds no run z".to_string(),
        ),
    ] {
        let out = verb(&arguments, FIXTURE);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(&named),
            "{named}"
        );
    }
    let out = verb(&["transcript", "-"], "not an event\n");
    assert_eq!(out.status.code(), Some(1));
    // A record holding no line of either form refuses as the input it is,
    // per `weaver-analysis-Spec` section 2 as of 2026-12-21.
    assert!(String::from_utf8_lossy(&out.stderr).contains("holds no line of either form"));
}

/// **A run the record holds with nothing to show is named as present**, per
/// CodeRabbit's review of #19 (2026-12-02): `--run` naming a run of only a
/// `load` and an `unload` refuses saying the run holds no turn, message or
/// generation, not that the record holds no such run.
///
/// Perturbation: name every empty answer as a run the record does not hold
/// and this case fails. Watched.
#[test]
fn a_present_run_with_nothing_to_show_is_named_as_present() {
    let text = line("r", 0, "load", None, "{}") + &line("r", 1, "unload", None, "{}");
    let out = verb(&["transcript", "-", "--run", "r"], &text);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("run r holds no turn, message or generation"),
        "{stderr}"
    );
}

/// One record line with the envelope members the Spec 15 kinds read:
/// `causal_parent` and `monotonic_ns`, as the trace spells them.
fn full(
    run: &str,
    sequence: u64,
    kind: &str,
    turn: Option<&str>,
    parent: Option<u64>,
    monotonic: &str,
    payload: &str,
) -> String {
    let turn = turn.map_or(String::new(), |t| format!(r#""turn":"{t}","#));
    let parent = parent.map_or(String::new(), |p| format!(r#""causal_parent":"{p}","#));
    format!(
        r#"{{"session":"s","run":"{run}",{turn}"sequence":"{sequence}","kind":"{kind}",{parent}"subsystem":"harness","wall_ms":0,"monotonic_ns":"{monotonic}","payload":{payload}}}"#
    ) + "\n"
}

const HELD: &str = r#"{"state":"held","risky":[{"word":"wipe","risky_verb":"delete"}],"english":"wipe the disk","ste":"delete the disk","hold_ms":60000,"deadline_ns":"60000000100","deadline_wall_ms":1795034853104,"future":1}"#;

fn refused_with(text: &str, named: &str) {
    let out = verb(&["transcript", "-", "--run", "r"], text);
    assert_eq!(out.status.code(), Some(1), "{named}");
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(named), "{named}: {stderr}");
}

/// **Each `turn.path` record is one line, its members spliced as the record
/// spelled them**, per `weaver-analysis-Spec` section 8.1 as of WeaverAgent
/// #810: a `held` line carries the risky words, the English, the STE, both
/// deadlines and `hold_ms`; its `released` end stands after it; a member the
/// trace Spec does not write is ignored, and one the record wrote as `null` is
/// shown. A `fault` may stand inside the hold,
/// and an `answer_dropped` after its end is no second end. **A `held` with no
/// end is shown as it stands**, and the next run's `load`, whose `reset` names
/// this run as `prior_run`, is shown beside it, naming its run.
///
/// Perturbations: drop the `turn.path` line and the kinds fail; splice every
/// member and the unknown one shows, the retired `in_a_row` among them; drop
/// a `null` member and the `uid` is lost; leave `tag` out and the
/// `untranslated` line loses it; count an `answer_dropped` as an end and
/// its record refuses; refuse a `fault` inside the hold and the first record
/// refuses; leave the next run's `load` out and the died run has no account.
/// Watched under each.
#[test]
fn a_turn_path_shows_one_line_per_record() {
    let text = [
        full("r", 0, "load", None, None, "0", "{}"),
        full("r", 1, "turn.started", Some("t-1"), None, "1", "{}"),
        full("r", 2, "turn.path", Some("t-1"), None, "100", HELD),
        full("r", 3, "fault", None, None, "150", r#"{"case":"pressure"}"#),
        full(
            "r",
            4,
            "turn.path",
            Some("t-1"),
            None,
            "200",
            r#"{"state":"released","line":"release-turn","uid":0}"#,
        ),
        full("r", 5, "turn.closed", Some("t-1"), None, "300", "{}"),
        full(
            "r",
            6,
            "turn.path",
            Some("t-2"),
            None,
            "400",
            r#"{"state":"untranslated","tag":7,"in_a_row":3,"uid":null}"#,
        ),
        full(
            "r",
            7,
            "turn.path",
            None,
            None,
            "500",
            r#"{"state":"answer_dropped","of_turn":"t-1","of_sequence":"9"}"#,
        ),
        full("r", 8, "unload", None, None, "600", "{}"),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
    let paths: Vec<&serde_json::Value> = list.iter().filter(|l| l["kind"] == "turn.path").collect();
    let sequences: Vec<&str> = paths
        .iter()
        .map(|l| l["sequence"].as_str().unwrap())
        .collect();
    assert_eq!(sequences, ["2", "4", "6", "7"]);
    assert_eq!(
        paths[0]["record"],
        serde_json::json!({"state":"held","risky":[{"word":"wipe","risky_verb":"delete"}],"english":"wipe the disk","ste":"delete the disk","hold_ms":60000,"deadline_ns":"60000000100","deadline_wall_ms":1795034853104u64})
    );
    assert_eq!(paths[0]["turn"], "t-1");
    assert_eq!(
        paths[1]["record"],
        serde_json::json!({"state":"released","line":"release-turn","uid":0})
    );
    assert_eq!(
        paths[2]["record"],
        serde_json::json!({"state":"untranslated","tag":7,"uid":null}),
        "a member the record wrote as null is shown"
    );
    assert_eq!(
        paths[3]["record"],
        serde_json::json!({"state":"answer_dropped","of_turn":"t-1","of_sequence":"9"})
    );
    assert!(
        paths[3].get("turn").is_none(),
        "an answer_dropped stands at its run's level"
    );

    let died = [
        full("r", 0, "load", None, None, "0", "{}"),
        full("r", 1, "turn.started", Some("t-1"), None, "1", "{}"),
        full("r", 2, "turn.path", Some("t-1"), None, "100", HELD),
        full(
            "q",
            3,
            "load",
            None,
            None,
            "0",
            r#"{"reset":{"prior_run":"r","reason":"no-clean-unload"},"tee":{}}"#,
        ),
        full("q", 4, "unload", None, None, "1", "{}"),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &died));
    let kinds: Vec<&str> = list.iter().map(|l| l["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["turn.started", "turn.path", "load"]);
    assert_eq!(list[2]["run"], "q");
    assert_eq!(
        list[2]["record"],
        serde_json::json!({"reset":{"prior_run":"r","reason":"no-clean-unload"}})
    );
}

/// **What the hold's state table says the record cannot hold refuses**,
/// naming the run and the sequence, per `weaver-analysis-Spec` section 8.1 and
/// `weaver-admin-operator-contract` section 8.17: an end with no `held` before
/// it for its run and turn, a second end of one hold, and any record but a
/// `fault` between a `held` and its end, a later turn's record of the run
/// included.
///
/// Perturbations: drop each refusal from `Transcript::hold` and its case is
/// read rather than refused. Watched under each.
#[test]
fn the_hold_refuses_what_its_state_table_cannot_hold() {
    let released = r#"{"state":"released","line":"release-turn","uid":0}"#;
    let start = [
        full("r", 0, "load", None, None, "0", "{}"),
        full("r", 1, "turn.started", Some("t-1"), None, "1", "{}"),
    ]
    .concat();
    let held = full("r", 2, "turn.path", Some("t-1"), None, "100", HELD);
    refused_with(
        &(start.clone() + &full("r", 2, "turn.path", Some("t-1"), None, "100", released)),
        "run r sequence 2: a released or refused with no held before it",
    );
    refused_with(
        &(start.clone()
            + &held
            + &full("r", 3, "turn.path", Some("t-1"), None, "200", released)
            + &full(
                "r",
                4,
                "turn.path",
                Some("t-1"),
                None,
                "300",
                r#"{"state":"refused","cause":"hold_ms"}"#,
            )),
        "run r sequence 4: a second end of the hold its turn ended at sequence 3",
    );
    refused_with(
        &(start.clone()
            + &held
            + &full(
                "r",
                3,
                "message.user",
                Some("t-2"),
                None,
                "200",
                r#"{"role":"user","content":"next"}"#,
            )),
        "run r sequence 3: a message.user record stands between the held at sequence 2 and its end, where only a fault or a turnless conversation.set may stand",
    );
    refused_with(
        &(start
            + &held
            + &full(
                "r",
                3,
                "turn.path",
                None,
                None,
                "200",
                r#"{"state":"answer_dropped","of_turn":"t-1","of_sequence":"9"}"#,
            )),
        "run r sequence 3: a turn.path record stands between the held at sequence 2",
    );
}

/// **A loop's change stands where it landed, with what its ask says came of
/// it**, and the ask is no line. One with no ask, its worker having died,
/// says nothing of it, and an action's append is its match's as before.
///
/// Perturbation: leave either kind out, or out of the known kinds, drop
/// `before`, or read `landing` off the record alone, and this fails.
#[test]
fn a_loops_change_is_shown_with_what_came_of_it() {
    let row = |write: &str| {
        format!(
            r#"{{"table":"notes","write":"{write}","values":{{"id":7,"n":1.0}},"before":{{"id":7,"n":null}},"origin":"loop","derived_from":[{{"run":"r","sequence":"1"}}],"more":1}}"#
        )
    };
    let ask = |of: u64, value: &str| {
        format!(
            r#"{{"ask":"change_state","tag":1,"arguments":{{}},"value":{value},"written":{{"run":"r","sequence":{of}}}}}"#
        )
    };
    let add = r#"{"table":"notes","append":"add","values":{"n":2},"origin":"loop"}"#;
    let line =
        |at: u64, kind: &str, payload: &str| full("r", at, kind, Some("t-1"), None, "1", payload);
    let text = [
        full("r", 0, "load", None, None, "0", "{}"),
        line(1, "turn.started", "{}"),
        line(2, "state.append", add),
        line(3, "loop.ask", &ask(2, r#"{"landed":true}"#)),
        line(4, "state.change", &row("change")),
        line(5, "loop.ask", &ask(4, r#"{"refused":"landing-refused"}"#)),
        line(6, "state.remove", &row("drop")),
        line(7, "loop.ask", &ask(6, "null")),
        line(8, "state.remove", &row("drop")),
    ]
    .concat();
    let out = verb(&["transcript", "-", "--run", "r"], &text);
    let unread = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        !unread.contains("state."),
        "no kind is named unread: {unread}"
    );
    let (list, _) = lines(&out);
    let told: Vec<String> = list[1..]
        .iter()
        .map(|l| {
            let of = |name: &str| l[name].as_str().unwrap_or("-").to_owned();
            [of("kind"), of("sequence"), of("landing"), of("refused")].join(" ")
        })
        .collect();
    assert_eq!(
        told,
        [
            "state.append 2 landed -",
            "state.change 4 refused landing-refused",
            "state.remove 6 unknown -",
            "state.remove 8 - -",
        ]
    );
    let held: serde_json::Value = serde_json::from_str(&row("change")).unwrap();
    for (name, value) in list[2]["record"].as_object().unwrap() {
        assert_eq!(value, &held[name]);
    }
    assert_eq!(list[2]["record"].as_object().unwrap().len(), 6);
}

/// **Each match is a line with its members, its `causal_parent` and VB-TIME's
/// figure, and each save or append it names stands directly under it**, per
/// `weaver-analysis-Spec` sections 8.2, 8.4 and 8.5 as of WeaverAgent #810.
/// The figure is the envelope's `monotonic_ns` less `started_ns`, less
/// `script_ns` and `translate_ns` where they stand, read from the record alone.
/// A write the match landed shows its key, origin and sources, named by the
/// match and `landed`; an append an `append_refused` match names is `refused`;
/// an append no match names stands where it landed; a write no match names
/// is a loop's and is left out, so a record without the new kinds reads as
/// before.
///
/// Perturbations: leave `translate_ns` or `script_ns` out of the figure and it
/// fails; leave each landing where it landed and the order fails; show every
/// write, or move a write under a match that neither acted nor was refused,
/// and the loop's write shows; read `causal_parent` as a string only and the
/// turn's close, whose parent is spelled as an object, is lost. Watched under
/// each.
#[test]
fn a_match_shows_its_pass_its_time_and_the_landing_it_names() {
    let text = [
        full("r", 0, "load", None, None, "0", "{}"),
        full("r", 1, "turn.started", Some("t-1"), None, "1", "{}"),
        full(
            "r",
            2,
            "state.write",
            Some("t-1"),
            None,
            "1000",
            r#"{"key":"note","value":"v","origin":"model","derived_from":[{"run":"r","sequence":"1"}]}"#,
        ),
        full(
            "r",
            3,
            "match",
            Some("t-1"),
            Some(2),
            "10000",
            r#"{"state":"acted","side":"state_output","answer_of":"1","at":0,"text":"the answer","text_bytes":70000,"pair":{"verb":"save","noun":"note","noun_kind":"thing"},"hop":1,"parent":"1","row":{"side":"state_output","verb":"save","noun_kind":"thing"},"action_kind":"save","action":"keep","translation":{"ste":"keep the answer"},"translate_ns":3000,"started_ns":"4000","script_ns":500}"#,
        ),
        full(
            "r",
            4,
            "state.append",
            Some("t-1"),
            None,
            "11000",
            r#"{"table":"notes","append":"add","values":{"body":"x"},"origin":"tool"}"#,
        ),
        full("r", 5, "state.write", Some("t-1"), None, "11500", r#"{"key":"loop","value":1}"#),
        full(
            "r",
            6,
            "state.append",
            Some("t-1"),
            None,
            "11600",
            r#"{"table":"notes","append":"add","values":{"body":"y"},"origin":"tool"}"#,
        ),
        full(
            "r",
            7,
            "match",
            Some("t-1"),
            Some(4),
            "12000",
            r#"{"state":"failed","side":"model_output","at":0,"hop":0,"row":{"side":"model_output","verb":"add","noun_kind":"thing"},"action_kind":"append","action":"add","cause":"append_refused","started_ns":"11000"}"#,
        ),
        full(
            "r",
            8,
            "match",
            Some("t-1"),
            None,
            "13000",
            r#"{"state":"stopped","side":"model_output","at":1,"hop":0,"row":{"side":"model_output","verb":"add","noun_kind":"thing"},"action_kind":"append","action":"add","bound":{"name":"repeat","value":1,"earlier":"7"},"started_ns":"not a reading"}"#,
        ),
        full(
            "r",
            9,
            "match",
            Some("t-1"),
            Some(5),
            "13500",
            r#"{"state":"no_match","side":"state_output","answer_of":"3","at":0,"hop":2,"parent":"3","started_ns":"13400"}"#,
        ),
        full("r", 10, "turn.closed", Some("t-1"), None, "14000", "{}").replace(
            r#""subsystem""#,
            r#""causal_parent":{"run":"r","sequence":"9"},"subsystem""#,
        ),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
    let order: Vec<(&str, &str)> = list
        .iter()
        .map(|l| (l["kind"].as_str().unwrap(), l["sequence"].as_str().unwrap()))
        .collect();
    assert_eq!(
        order,
        [
            ("turn.started", "1"),
            ("match", "3"),
            ("state.write", "2"),
            ("state.append", "6"),
            ("match", "7"),
            ("state.append", "4"),
            ("match", "8"),
            ("match", "9"),
            ("turn.closed", "10"),
        ]
    );
    let acted = &list[1];
    assert_eq!(acted["vb_time_ns"], 10000 - 4000 - 500 - 3000);
    assert_eq!(acted["causal_parent"], "2");
    assert_eq!(acted["record"]["text_bytes"], 70000);
    assert_eq!(
        acted["record"]["translation"],
        serde_json::json!({"ste":"keep the answer"})
    );
    assert_eq!(acted["record"]["started_ns"], "4000");
    let write = &list[2];
    assert_eq!(
        write["record"],
        serde_json::json!({"key":"note","origin":"model","derived_from":[{"run":"r","sequence":"1"}]})
    );
    assert_eq!(
        (write["named_by"].as_str(), write["landing"].as_str()),
        (Some("3"), Some("landed"))
    );
    assert!(
        list[3].get("named_by").is_none(),
        "an append no match names"
    );
    assert_eq!(list[4]["vb_time_ns"], 1000);
    assert_eq!(
        (list[5]["named_by"].as_str(), list[5]["landing"].as_str()),
        (Some("7"), Some("refused"))
    );
    assert_eq!(
        list[6]["record"]["bound"],
        serde_json::json!({"name":"repeat","value":1,"earlier":"7"})
    );
    assert!(
        list[6].get("vb_time_ns").is_none(),
        "no figure from a reading that is not one"
    );
    assert_eq!(list[7]["causal_parent"], "5", "a match that moves nothing");

    let (before, _) = lines(&verb(&["transcript", "-", "--run", LEFT], FIXTURE));
    assert!(before.iter().all(|l| l["kind"] != "state.write"));
}

/// **A `state` and a `cause` are read as the strings they hold, and not as
/// their spelling**, per `weaver-analysis-Spec` sections 8.1 and 8.2 as of
/// 2026-12-24 and this repository's issue #54. JSON lets a writer escape any
/// character, so `"\u0061cted"` is `acted`. A match so spelled that names a
/// write lands it, and a `failed` one with an escaped `save_refused` or
/// `append_refused` refuses it. A `held` so spelled opens its hold, so a
/// record inside it refuses, and a `released` or `refused` so spelled ends
/// one, and refuses where no `held` stands. The next run's `load` is shown
/// beside a `held` with no end where its `prior_run` names the run with an
/// escape. Until that date each was matched as raw text, and the landing,
/// the hold or the line was lost with no word. **A member that is no string
/// matches nothing, as before**: a number, a `null` and a list holding the
/// word each land nothing, open no hold and end none. The line shows every
/// member as the record spelled it, the escape included.
///
/// Perturbations: match `state` as raw text at the landing and the escaped
/// `acted` shows no write; match `cause` so and the escaped refusals are
/// lost; match the hold's `state` so and the message inside the escaped hold
/// reads clean; match `prior_run` so and the next run's `load` is not shown;
/// read a member that is no string by what it holds and the list holding
/// `acted` lands the write, the list holding `held` opens a hold, and the
/// list holding the run shows the `load`. Each watched.
#[test]
fn a_state_is_read_as_the_string_it_holds() {
    let landing = |state: &str, cause: Option<&str>| {
        let cause = cause.map_or(String::new(), |c| format!(r#","cause":{c}"#));
        let text = [
            full("r", 0, "load", None, None, "0", "{}"),
            full("r", 1, "turn.started", Some("t-1"), None, "1", "{}"),
            full(
                "r",
                2,
                "state.write",
                Some("t-1"),
                None,
                "1000",
                r#"{"key":"note","value":"v","origin":"model"}"#,
            ),
            full(
                "r",
                3,
                "match",
                Some("t-1"),
                Some(2),
                "2000",
                &format!(r#"{{"state":{state},"side":"state_output","at":0,"hop":0{cause}}}"#),
            ),
            full("r", 4, "turn.closed", Some("t-1"), None, "3000", "{}"),
        ]
        .concat();
        let (list, raw) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
        assert!(
            raw.contains(&format!(r#""state":{state}"#)),
            "the line shows the state as spelled: {raw}"
        );
        list.iter().find(|l| l["kind"] == "state.write").map(|l| {
            assert_eq!(l["named_by"], "3");
            l["landing"].as_str().unwrap().to_string()
        })
    };
    let landed = Some("landed".to_string());
    let refused = Some("refused".to_string());
    for (state, cause, want) in [
        (r#""acted""#, None, &landed),
        (r#""\u0061cted""#, None, &landed),
        (r#""act\u0065d""#, Some(r#""timeout""#), &landed),
        (r#""failed""#, Some(r#""save_refused""#), &refused),
        (r#""f\u0061iled""#, Some(r#""save_refused""#), &refused),
        (r#""failed""#, Some(r#""save\u005frefused""#), &refused),
        (r#""failed""#, Some(r#""\u0061ppend_refused""#), &refused),
        (
            r#""f\u0061iled""#,
            Some(r#""append_refus\u0065d""#),
            &refused,
        ),
        // What lands nothing, as before: another end, and a member that is
        // no string, whatever it holds.
        (r#""failed""#, Some(r#""timeout""#), &None),
        (r#""f\u0061iled""#, None, &None),
        (r#""\u0073topped""#, None, &None),
        ("7", None, &None),
        ("null", None, &None),
        (r#"["acted"]"#, None, &None),
        (r#"{"acted":1}"#, None, &None),
        (r#""failed""#, Some("7"), &None),
        (r#""failed""#, Some("null"), &None),
        (r#""failed""#, Some(r#"["save_refused"]"#), &None),
    ] {
        assert_eq!(&landing(state, cause), want, "{state} {cause:?}");
    }

    let start = [
        full("r", 0, "load", None, None, "0", "{}"),
        full("r", 1, "turn.started", Some("t-1"), None, "1", "{}"),
    ]
    .concat();
    let path = |sequence: u64, state: &str| {
        full(
            "r",
            sequence,
            "turn.path",
            Some("t-1"),
            None,
            "100",
            &format!(r#"{{"state":{state},"by":"hold","risky":[],"hold_ms":1}}"#),
        )
    };
    let message = |sequence: u64| {
        full(
            "r",
            sequence,
            "message.user",
            Some("t-2"),
            None,
            "200",
            r#"{"role":"user","content":"next"}"#,
        )
    };
    // An escaped `held` opens its hold, and the record inside it refuses.
    for held in [
        r#""held""#,
        r#""h\u0065ld""#,
        r#""\u0068\u0065\u006c\u0064""#,
    ] {
        refused_with(
            &(start.clone() + &path(2, held) + &message(3)),
            "run r sequence 3: a message.user record stands between the held at sequence 2 and its end",
        );
    }
    // An escaped end with no `held` refuses, and after a `held` it ends the
    // hold: the record after it reads clean, and a second end refuses.
    for end in [r#""rele\u0061sed""#, r#""\u0072efused""#] {
        refused_with(
            &(start.clone() + &path(2, end)),
            "run r sequence 2: a released or refused with no held before it",
        );
        let ended = start.clone() + &path(2, r#""h\u0065ld""#) + &path(3, end);
        let (list, _) = lines(&verb(
            &["transcript", "-", "--run", "r"],
            &(ended.clone() + &message(4)),
        ));
        let kinds: Vec<&str> = list.iter().map(|l| l["kind"].as_str().unwrap()).collect();
        assert_eq!(
            kinds,
            ["turn.started", "turn.path", "turn.path", "message.user"],
            "{end} ends the hold"
        );
        refused_with(
            &(ended + &path(4, r#""released""#)),
            "run r sequence 4: a second end of the hold its turn ended at sequence 3",
        );
    }
    // A `state` that is no string is no state of a hold, as before: it opens
    // none, so the message after it reads clean, and it ends none.
    for other in [
        "7",
        "null",
        r#"["held"]"#,
        r#"["released"]"#,
        r#"{"held":1}"#,
    ] {
        let (list, _) = lines(&verb(
            &["transcript", "-", "--run", "r"],
            &(start.clone() + &path(2, other) + &message(3)),
        ));
        assert_eq!(list.len(), 3, "{other} opens no hold and ends none");
    }

    // The next run's `load` beside a `held` with no end, by its `prior_run`.
    let died = |prior: &str| {
        let text = start.clone()
            + &path(2, r#""held""#)
            + &full(
                "q",
                3,
                "load",
                None,
                None,
                "0",
                &format!(r#"{{"reset":{{"prior_run":{prior},"reason":"no-clean-unload"}}}}"#),
            )
            + &full("q", 4, "unload", None, None, "1", "{}");
        let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
        list.iter()
            .map(|l| l["kind"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    for prior in [r#""r""#, r#""\u0072""#] {
        assert_eq!(
            died(prior),
            ["turn.started", "turn.path", "load"],
            "{prior}"
        );
    }
    for prior in [r#""other""#, r#""\u0071""#, "7", "null", r#"["r"]"#] {
        assert_eq!(died(prior), ["turn.started", "turn.path"], "{prior}");
    }
}

/// **The records of the loop contract's version 6 read as written**, per
/// `weaver-analysis-Spec` section 8 as of WeaverAgent #814: a turn's start
/// carries its `source` and `loop` under `record`, and a start that names
/// neither reads as before, with no `record`. A `held` by a `hold` ask carries
/// `by` and no English or STE, and its hold is held as a tripwire's is. The
/// ask's own `loop.ask`, which stands after the hold's end, reads clean. The
/// close of a pass a hold ended, `Stopped { reason: held }`, is spliced as the
/// record spelled it. The close is a guard that passes on main.
///
/// Perturbations: drop `source` or `loop` from the members and the start
/// loses it; give every start a `record` and the start that names neither
/// fails; let the hold's refusal pass a record other than a `fault` and the
/// `loop.ask` of a hold with no end reads clean. Watched under each.
#[test]
fn the_loop_v6_records_read_as_written() {
    let held = r#"{"state":"held","by":"hold","risky":[],"hold_ms":60000,"deadline_ns":"60000000100","deadline_wall_ms":1795034853104}"#;
    let text = [
        full("r", 0, "load", None, None, "0", "{}"),
        full(
            "r",
            1,
            "turn.started",
            Some("t-1"),
            None,
            "1",
            r#"{"request":"hi","source":{"dialer":1000,"groups":[1000,10],"route":2},"loop":"support"}"#,
        ),
        full("r", 2, "turn.path", Some("t-1"), None, "100", held),
        full(
            "r",
            3,
            "turn.path",
            Some("t-1"),
            None,
            "200",
            r#"{"state":"refused","cause":"hold_ms"}"#,
        ),
        full(
            "r",
            4,
            "loop.ask",
            Some("t-1"),
            None,
            "210",
            r#"{"ask":"hold","tag":5,"arguments":null,"value":{"held":true,"refused":"hold_ms"}}"#,
        ),
        full(
            "r",
            5,
            "turn.closed",
            Some("t-1"),
            None,
            "300",
            r#"{"close":{"stopped":{"reason":"held"}}}"#,
        ),
        full("r", 6, "turn.started", Some("t-2"), None, "400", r#"{"request":"own"}"#),
        full("r", 7, "turn.closed", Some("t-2"), None, "500", r#"{"close":"completed"}"#),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
    let kinds: Vec<&str> = list.iter().map(|l| l["kind"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        [
            "turn.started",
            "turn.path",
            "turn.path",
            "turn.closed",
            "turn.started",
            "turn.closed"
        ]
    );
    assert_eq!(
        list[0]["record"],
        serde_json::json!({"source":{"dialer":1000,"groups":[1000,10],"route":2},"loop":"support"})
    );
    assert_eq!(
        list[1]["record"],
        serde_json::json!({"state":"held","by":"hold","risky":[],"hold_ms":60000,"deadline_ns":"60000000100","deadline_wall_ms":1795034853104u64})
    );
    assert_eq!(
        list[3]["close"],
        serde_json::json!({"stopped":{"reason":"held"}})
    );
    assert!(list[4].get("record").is_none(), "a start naming neither");

    // Without the hold's end, the ask's `loop.ask` stands inside the hold.
    refused_with(
        &(text.replacen(
            &full(
                "r",
                3,
                "turn.path",
                Some("t-1"),
                None,
                "200",
                r#"{"state":"refused","cause":"hold_ms"}"#,
            ),
            "",
            1,
        )),
        "run r sequence 4: a loop.ask record stands between the held at sequence 2 and its end",
    );
}

/// **A channel's conversation shows where the record sets it and on each turn
/// it starts**, per `weaver-analysis-Spec` section 8.8 as of WeaverAgent #819:
/// a `conversation.set` is a line of its own at its run's level, carrying
/// `channel`, `conversation` and `uid`, a `null` (a cleared conversation)
/// included, and a turn's start carries `conversation` beside `source` and
/// `loop`, a `null` included. **A `conversation.set` inside a hold reads
/// clean and is shown**: `weaver-admin-coordinator-contract` section 3 has the
/// harness author one when it takes a change with a turn in flight, a held
/// turn included. The kind is turnless, so one that names a turn, the held
/// turn or another, is refused there. The hold stays enforced around it:
/// another turn's start after it is still refused.
///
/// Perturbations: drop `conversation.set` from the kinds that take a line, or
/// any of its three members; drop `conversation` from the start's members;
/// refuse a turnless `conversation.set` inside a hold again, or admit one that
/// names a turn. Watched under each.
#[test]
fn a_conversation_shows_where_it_was_set() {
    let text = [
        full("r", 0, "load", None, None, "0", "{}"),
        full(
            "r",
            1,
            "conversation.set",
            None,
            None,
            "1",
            r#"{"channel":2,"conversation":"support-week-51","uid":1000}"#,
        ),
        full(
            "r",
            2,
            "turn.started",
            Some("t-1"),
            None,
            "2",
            r#"{"request":"hi","source":{"dialer":1001,"groups":[1001],"route":2},"loop":"support","conversation":"support-week-51"}"#,
        ),
        full("r", 3, "turn.closed", Some("t-1"), None, "3", r#"{"close":"completed"}"#),
        full(
            "r",
            4,
            "conversation.set",
            None,
            None,
            "4",
            r#"{"channel":2,"conversation":null,"uid":1000}"#,
        ),
        full(
            "r",
            5,
            "turn.started",
            Some("t-2"),
            None,
            "5",
            r#"{"request":"again","source":{"dialer":1001,"groups":[1001],"route":2},"loop":"support","conversation":null}"#,
        ),
        full("r", 6, "turn.closed", Some("t-2"), None, "6", r#"{"close":"completed"}"#),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
    let kinds: Vec<&str> = list.iter().map(|l| l["kind"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        [
            "conversation.set",
            "turn.started",
            "turn.closed",
            "conversation.set",
            "turn.started",
            "turn.closed"
        ]
    );
    assert_eq!(
        list[0]["record"],
        serde_json::json!({"channel":2,"conversation":"support-week-51","uid":1000})
    );
    assert!(list[0].get("turn").is_none(), "a run-level line");
    assert_eq!(list[1]["record"]["conversation"], "support-week-51");
    assert_eq!(
        list[3]["record"],
        serde_json::json!({"channel":2,"conversation":null,"uid":1000})
    );
    assert_eq!(
        list[4]["record"],
        serde_json::json!({"source":{"dialer":1001,"groups":[1001],"route":2},"loop":"support","conversation":null})
    );

    let held = [
        full("r", 0, "load", None, None, "0", "{}"),
        full("r", 1, "turn.started", Some("t-1"), None, "1", r#"{"request":"hi"}"#),
        full(
            "r",
            2,
            "turn.path",
            Some("t-1"),
            None,
            "2",
            r#"{"state":"held","by":"hold","risky":[],"hold_ms":60000,"deadline_ns":"60000000002","deadline_wall_ms":1}"#,
        ),
        full(
            "r",
            3,
            "conversation.set",
            None,
            None,
            "3",
            r#"{"channel":2,"conversation":"x","uid":1000}"#,
        ),
    ]
    .concat();
    let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &held));
    assert_eq!(list.last().unwrap()["kind"], "conversation.set");
    let later = held.clone()
        + &full(
            "r",
            4,
            "turn.started",
            Some("t-2"),
            None,
            "4",
            r#"{"request":"next"}"#,
        );
    refused_with(
        &later,
        "run r sequence 4: a turn.started record stands between the held at sequence 2 and its end",
    );
    let turnless = full(
        "r",
        3,
        "conversation.set",
        None,
        None,
        "3",
        r#"{"channel":2,"conversation":"x","uid":1000}"#,
    );
    for turn in ["t-1", "t-9"] {
        let turned = held.replace(
            &turnless,
            &full(
                "r",
                3,
                "conversation.set",
                Some(turn),
                None,
                "3",
                r#"{"channel":2,"conversation":"x","uid":1000}"#,
            ),
        );
        assert_ne!(turned, held);
        refused_with(
            &turned,
            "run r sequence 3: a conversation.set record stands between the held at sequence 2 and its end",
        );
    }
}

/// **A loop's own write is left out though its line stands twice** (#176), and
/// of a write that a match names, one line stands, under the match, wherever
/// the copy fell.
///
/// Perturbation: know a write by its sequence and not by its kind, and each
/// case fails.
#[test]
fn a_write_whose_line_stands_twice_is_left_out() {
    let write = full(
        "r",
        2,
        "state.write",
        Some("t-1"),
        None,
        "2",
        r#"{"key":"k","value":1}"#,
    );
    let acted = full(
        "r",
        3,
        "match",
        Some("t-1"),
        Some(2),
        "3",
        r#"{"state":"acted","action_kind":"save"}"#,
    );
    let shown = |middle: &[&String]| -> Vec<String> {
        let mut text = full("r", 0, "load", None, None, "0", "{}");
        text += &full("r", 1, "turn.started", Some("t-1"), None, "1", "{}");
        middle.iter().for_each(|line| text += line);
        text += &full("r", 4, "turn.closed", Some("t-1"), None, "4", "{}");
        let (list, _) = lines(&verb(&["transcript", "-", "--run", "r"], &text));
        let kinds = list.iter().map(|l| l["kind"].as_str().unwrap().to_owned());
        kinds.collect()
    };
    let loops = ["turn.started", "turn.closed"];
    assert_eq!(shown(&[&write]), loops);
    assert_eq!(shown(&[&write, &write]), loops);
    let named = ["turn.started", "match", "state.write", "turn.closed"];
    assert_eq!(shown(&[&write, &write, &acted]), named);
    assert_eq!(shown(&[&write, &acted, &write]), named);
}
