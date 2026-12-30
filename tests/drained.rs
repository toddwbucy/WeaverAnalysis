//! conforms: analysis-reading-drains-within-a-turn
//!
//! `derive`, `read` and `compare` drain their input, per `weaver-analysis-Spec`
//! section 5: what each reader holds is what its reading needs and not the
//! record. Its own binary, since it counts the allocator's bytes.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use weaver_analysis::capture::Gathering;
use weaver_analysis::declare::Gathered;
use weaver_analysis::input::drain_opened;
use weaver_analysis::reading::Gate;
use weaver_analysis::{Drained, Gated, Reader};

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let held = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(held, Ordering::SeqCst);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The values of each made-up column.
const WIDTH: usize = 4096;

fn line(sequence: usize, kind: &str, payload: &str) -> String {
    format!(
        "{{\"session\":\"s\",\"run\":\"r\",\"turn\":\"t-1\",\"sequence\":\"{sequence}\",\
         \"kind\":\"{kind}\",\"payload\":{payload}}}\n"
    )
}

/// A certified diagnostic-trace of about 8 MiB, nearly all of it columns,
/// and how many columns it holds.
fn made_up() -> (String, usize) {
    let values = vec!["-0.12345679"; WIDTH].join(",");
    let mut record = line(0, "replay.opened", "{\"reader_elected\":false}");
    let mut columns = 0;
    while record.len() < 8 << 20 {
        let payload = format!("{{\"position\":{columns},\"values\":[[{values}]]}}");
        record.push_str(&line(columns + 1, "residual.column", &payload));
        columns += 1;
    }
    let closed = "{\"outcome\":{\"kind\":\"certified\"}}";
    record.push_str(&line(columns + 1, "replay.closed", closed));
    (record, columns)
}

/// How many bytes more were held at the peak of one drain of `record`.
fn grown_over(record: &str, reader: &mut dyn Reader) -> usize {
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let (drained, inputs) = drain_opened(
        &["record.ndjson"],
        vec![Box::new(record.as_bytes())],
        reader,
    );
    let grown = PEAK.load(Ordering::SeqCst) - before;
    assert_eq!(drained, Drained::Exhausted);
    assert!(inputs.ended());
    grown
}

/// **An input that does not read is named**, since `compare` takes two.
///
/// Perturbation: leave the name out of either sentence and this fails.
#[test]
fn an_input_that_does_not_read_is_named() {
    let dir = std::env::temp_dir().join(format!("weaver-drained-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let whole = dir.join("whole");
    std::fs::write(&whole, line(0, "replay.opened", "{}")).unwrap();
    let broken = dir.join("broken");
    let bytes = [line(0, "replay.opened", "{}").as_bytes(), b"\xff\n"].concat();
    std::fs::write(&broken, bytes).unwrap();
    let said = |right: &std::path::Path| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(["compare".as_ref(), whole.as_os_str(), right.as_os_str()])
            .output()
            .unwrap();
        assert!(!out.status.success() && out.stdout.is_empty());
        String::from_utf8(out.stderr).unwrap()
    };
    let named = |path: &std::path::Path| format!("the input {} does not read: ", path.display());
    let (text, folder) = (said(&broken), said(&dir));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        text.contains(&(named(&broken) + "it is not UTF-8")),
        "{text}"
    );
    assert!(folder.contains(&named(&dir)), "{folder}");
}

/// **Neither reader holds the record it drains.** The gate keeps brackets.
/// The capture keeps the columns, as `f32` and so in less room than their
/// text, which is why its bound is the text's size and no smaller.
///
/// What decides a derivation is a few values.
///
/// Perturbation: have `Gate`, `Gathered` or `Gathering` keep a copy of each payload it
/// is handed, and its bound fails.
#[test]
fn derive_read_and_compare_hold_less_than_the_record() {
    let (record, columns) = made_up();
    let size = record.len();

    let mut gate = Gate::default();
    let grown = grown_over(&record, &mut gate);
    assert!(matches!(gate.gated(), Gated::Produces { .. }));
    assert!(
        grown < size / 8,
        "gating {size} bytes held {grown} more at its peak"
    );

    let mut gathered = Gathered::through(Some(("r", 2)));
    let grown = grown_over(&record, &mut gathered);
    assert!(
        grown < size / 8,
        "gathering a derivation of {size} bytes held {grown} more at its peak"
    );

    assert_eq!(gathered.events.len(), 1, "no event but the first decides");

    let mut gathering = Gathering::default();
    let grown = grown_over(&record, &mut gathering);
    assert_eq!(gathering.capture().columns.len(), columns);
    assert!(
        grown < size,
        "gathering a capture of {size} bytes held {grown} more at its peak"
    );
}

/// **A derivation over what was gathered is the one over the whole record**, at
/// each cut of it and with none: the values, the one that disagrees first, and
/// the refusal of a cut.
///
/// Perturbation: take a later value of a member for one already seen, leave out
/// the run or the session from what tells two values apart, or keep nothing of
/// the cut's turn, and this fails.
#[test]
fn a_derivation_is_decided_by_what_was_gathered() {
    let say = |run: &str, turn: &str, kind: &str, payload: &str| {
        format!(
            "{{\"session\":\"s\",\"run\":\"{run}\",\"turn\":\"{turn}\",\"sequence\":\"1\",\
             \"kind\":\"{kind}\",\"payload\":{payload}}}\n"
        )
    };
    let turn = |run: &str, turn: &str, seed: &str, capacity: u64| {
        [
            say(
                run,
                turn,
                "model.request",
                &format!("{{\"sampling\":{{\"seed\":{seed}}},\"stop\":{{\"max_tokens\":9}}}}"),
            ),
            say(
                run,
                turn,
                "model.output",
                &format!("{{\"emission\":\"x\",\"capacity\":{capacity}}}"),
            ),
            say(run, turn, "model.measurement", "{\"model\":\"m\"}"),
            say(run, turn, "turn.closed", "{}"),
        ]
        .concat()
    };
    let open = say("r", "t-4", "turn.started", "{}");
    let plain = turn("r", "t-1", "7", 64) + &turn("r", "t-2", "7", 64);
    let records = [
        plain.clone(),
        plain.clone() + &turn("r", "t-3", "8", 32) + &turn("r", "t-1", "7", 64) + &open,
        turn("q", "t-1", "8", 32) + &plain + &turn("q", "t-2", "7", 16),
        plain.replacen("\"seed\":7", "\"seed\":7.0", 1),
        plain.replace("\"model\":\"m\"", "\"model\":null"),
        plain.replacen("\"session\":\"s\"", "\"session\":\"o\"", 1),
        plain.replace(",\"capacity\":64", ""),
        // Another session, by an event that holds nothing that is read.
        plain.clone() + &open.replace("\"session\":\"s\"", "\"session\":\"o\""),
        String::new(),
    ];
    let mut answers = std::collections::BTreeSet::new();
    let inputs = weaver_analysis::AnalystInputs {
        destination: "again".into(),
        devices: vec![0],
        readout: false,
        field_depth: None,
        surprisal: false,
    };
    for (at, record) in records.iter().enumerate() {
        let events = weaver_analysis::parse_record(record);
        for run in ["r", "q", "none"] {
            for cut in [
                None,
                Some(None),
                Some(Some(1)),
                Some(Some(2)),
                Some(Some(3)),
                Some(Some(4)),
                Some(Some(5)),
            ] {
                let answer = |events: &[weaver_analysis::Event]| {
                    let prefix = match cut {
                        None => return Ok(weaver_analysis::derive(events, &inputs)),
                        Some(None) => weaver_analysis::cut_run(events, run),
                        Some(Some(turn)) => weaver_analysis::cut_through(events, run, turn),
                    };
                    let own = |event: &&weaver_analysis::Event| event.envelope.run == run;
                    prefix.map(|held| {
                        weaver_analysis::derive(
                            &held.iter().filter(own).collect::<Vec<_>>(),
                            &inputs,
                        )
                    })
                };
                let mut gathered = Gathered::through(cut.flatten().map(|turn| (run, turn)));
                for event in &events {
                    gathered.event(event);
                }
                let whole = format!("{:?}", answer(&events));
                assert_eq!(
                    format!("{:?}", answer(&gathered.events)),
                    whole,
                    "{at} {run} {cut:?}"
                );
                answers.insert(whole);
            }
        }
    }
    assert!(answers.len() > 9, "the cases answer alike: {answers:?}");
}
