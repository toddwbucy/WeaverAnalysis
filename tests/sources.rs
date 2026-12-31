//! `compare --source`, per `weaver-analysis-Spec` section 5 as of 2026-12-31: a
//! replay's record holds no `load`, so what composed it is read from the run it
//! replayed, once the capture is seen to be that run's.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

const RUN: &str = "2026-08-29T21:50:19.925Z-karl-93ebb51980edc046";

fn fixture(name: &str) -> Vec<Value> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The run of two turns, its `load` naming a loop as an agent of today does.
fn source() -> Vec<Value> {
    let mut lines = fixture("serving-source.ndjson");
    assert_eq!(lines[0]["kind"], "load");
    lines[0]["payload"]["composer"] = json!({"binary": "worker"});
    lines[0]["payload"]["state_member"] = true.into();
    lines
}

/// The replay of it in the shape that an agent of today writes: the identity
/// names the run and the cut, a column stands before the measurement of each
/// token it drew, and there is no `load`.
fn capture() -> Vec<Value> {
    let mut lines: Vec<Value> = Vec::new();
    for mut line in fixture("diagnostic-certified.ndjson") {
        assert_ne!(line["kind"], "load");
        if line["kind"] == "replay.identity" {
            line["payload"]["replayed_run"] = RUN.into();
            line["payload"]["through"] = 2.into();
            line["payload"]["fed_sha256"] = "ab".repeat(32).into();
        }
        let drawn = line["payload"]["output_tokens"]
            .as_array()
            .map_or(0, Vec::len);
        for at in 0..drawn {
            let mut column = line.clone();
            column["kind"] = "residual.column".into();
            column["payload"] =
                json!({"position": at, "layers": 1, "width": 2, "values": [[0.5, at]]});
            lines.push(column);
        }
        lines.push(line);
    }
    numbered(&mut lines);
    lines
}

fn numbered(lines: &mut [Value]) {
    for (at, line) in lines.iter_mut().enumerate() {
        line["sequence"] = at.to_string().into();
    }
}

fn find<'a>(lines: &'a mut [Value], kind: &str) -> &'a mut Value {
    lines.iter_mut().find(|line| line["kind"] == kind).unwrap()
}

/// What `compare` said of two captures under the sources given: the line of
/// either output.
fn compare(captures: [&[Value]; 2], sources: &[&[Value]]) -> Value {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let one = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("weaver-sources-{}-{one}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let write = |name: String, lines: &[Value]| {
        let path = dir.join(name);
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(&path, text).unwrap();
        path
    };
    let mut verb = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"));
    verb.arg("compare").stdin(Stdio::null());
    for (at, lines) in captures.iter().enumerate() {
        verb.arg(write(format!("capture-{at}"), lines));
    }
    for (at, lines) in sources.iter().enumerate() {
        verb.arg("--source")
            .arg(write(format!("source-{at}"), lines));
    }
    let out = verb.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let said = if out.stdout.is_empty() {
        out.stderr
    } else {
        out.stdout
    };
    let text = String::from_utf8(said).unwrap();
    serde_json::from_str(text.lines().next().unwrap()).unwrap()
}

fn refused(said: &Value, reason: &str, holds: &str) {
    assert_eq!(said["reason"], reason, "{said}");
    let why = said["analysis_refusal"].as_str().unwrap();
    assert!(why.contains(holds), "{why}");
}

/// **Two captures of one run compare under that run's record, given once or
/// twice**, and the verdict names what each replayed.
///
/// Perturbation: read the load from the capture, and both refuse.
#[test]
fn two_replays_of_one_run_compare_by_its_record() {
    let (capture, source) = (capture(), source());
    for sources in [vec![&source[..]], vec![&source[..], &source[..]]] {
        let said = compare([&capture, &capture], &sources);
        assert_eq!(said["verdict"], "identical", "{said}");
        assert_eq!(said["positions"], 12 + 443);
        let of = json!({"run": RUN, "through": 2});
        assert_eq!(said["sources"], json!({"left": of, "right": of}));
    }

    let mut other = capture.clone();
    find(&mut other, "residual.column")["payload"]["values"][0][1] = 7.into();
    let said = compare([&capture, &other], &[&source]);
    assert_eq!(said["verdict"], "diverged", "{said}");
    assert_eq!(said["right"], 7.0);
}

/// Without a source the refusal says what is wanted, and no longer calls the
/// record an old one.
#[test]
fn a_replay_without_its_source_is_refused_by_a_word() {
    let capture = capture();
    let said = compare([&capture, &capture], &[]);
    refused(&said, "source_not_given", "the left capture");
}

/// **A source that does not fit its capture is refused by a word**, on either
/// side.
///
/// Perturbation: leave out any one of the checks and its case compares.
#[test]
fn a_source_that_is_not_the_capture_s_is_refused() {
    let (capture, source) = (capture(), source());
    let with = |change: &dyn Fn(&mut Vec<Value>)| {
        let mut other = source.clone();
        change(&mut other);
        numbered(&mut other);
        other
    };
    let renamed = with(&|lines| lines.iter_mut().for_each(|line| line["run"] = "r".into()));
    let session = with(&|lines| {
        lines
            .iter_mut()
            .for_each(|line| line["session"] = "s".into())
    });
    let short =
        with(&|lines| lines.retain(|line| line["kind"] != "turn.closed" || line["turn"] != "t-2"));
    let token = with(&|lines| {
        find(lines, "model.measurement")["payload"]["input_tokens"][0] = 1.into();
    });
    let weights = with(&|lines| {
        find(lines, "model.measurement")["payload"]["weights_hash"] = "cd".repeat(32).into();
    });
    for (other, reason, holds) in [
        (&renamed, "run_not_held", "does not hold that run"),
        (&short, "turn_not_held", "turn t-2"),
        (&session, "source_differs", "two sessions"),
        (&token, "source_differs", "they differ in the input"),
        (&weights, "source_differs", "they differ in the weights"),
    ] {
        let said = compare([&capture, &capture], &[other, &source]);
        refused(&said, reason, "the left capture");
        refused(&said, reason, holds);
        let said = compare([&capture, &capture], &[&source, other]);
        refused(&said, reason, "the right capture");
    }
}

/// **A capture that does not name its run and its cut is tied to nothing**, as
/// one whose holdings came by the preload door.
#[test]
fn a_capture_that_names_no_source_is_refused() {
    let (whole, source) = (capture(), source());
    for member in ["replayed_run", "through"] {
        let mut bare = whole.clone();
        let identity = &mut find(&mut bare, "replay.identity")["payload"];
        identity.as_object_mut().unwrap().remove(member);
        let said = compare([&whole, &bare], &[&source]);
        refused(&said, "source_not_named", "the right capture");
    }
}

/// **A capture that holds no generation is not taken on its name alone**: it
/// names the run and the cut, and nothing it holds shows that they are its own.
///
/// Perturbation: take a capture that is tied by its name, and this fails.
#[test]
fn a_name_alone_ties_no_capture() {
    let (whole, source) = (capture(), source());
    let mut bare = whole.clone();
    bare.retain(|line| line["kind"] != "model.measurement" && line["kind"] != "replay.closed");
    numbered(&mut bare);
    let said = compare([&whole, &bare], &[&source]);
    refused(&said, "source_differs", "the right capture");
    assert!(
        said.to_string().contains("no generation that shows"),
        "{said}"
    );
}

/// **The rule on the loop and the member stands, over the sources' loads**: two
/// runs that differ in either are no pair, and a source that names neither
/// refuses as a record older than the fact.
#[test]
fn what_the_sources_say_is_held_to_the_same_rule() {
    let (capture, source) = (capture(), source());
    let mut load = source.clone();
    load[0]["payload"]["composer"] = json!({"binary": "other"});
    let mut member = source.clone();
    member[0]["payload"]["state_member"] = false.into();
    let mut old = source.clone();
    old[0]["payload"] = json!({});
    for (other, holds) in [
        (load, "the loops differ"),
        (member, "the state member stood for the left"),
        (old, "the right record's load names no loop"),
    ] {
        let said = compare([&capture, &capture], &[&source, &other]);
        let why = said["incomparable"].as_str().unwrap_or_default();
        assert!(why.contains(holds), "{said}");
    }
}

/// The sources stand as options, one or two of them.
#[test]
fn the_sources_are_one_or_two() {
    let (capture, source) = (capture(), source());
    let said = compare([&capture, &capture], &[&source, &source, &source]);
    refused(&said, "ask_not_known", "--source");
}

/// `capture`, which says itself what loaded it, as a run of `run`.
fn loaded(run: &str) -> Vec<Value> {
    let mut lines = capture();
    let mut load = lines[0].clone();
    load["kind"] = "load".into();
    load["payload"] = json!({"composer": {"binary": "one"}, "state_member": false});
    lines.insert(0, load);
    for line in &mut lines {
        line["run"] = run.into();
    }
    numbered(&mut lines);
    lines
}

/// Why `compare` gave no verdict.
fn incomparable(said: &Value) -> &str {
    let why = said["incomparable"].as_str();
    why.unwrap_or_else(|| panic!("a verdict was given: {said}"))
}

/// **No verdict over a replay that did not close certified**, on either side,
/// tied to its source or loaded by its own word. The refusal names the capture
/// and what its bracket says.
///
/// Perturbations: ask the left alone, or the right; take a bracket that did
/// not close, one that closed diverged, one whose outcome does not read or one
/// that never opened for a certified one. Each fails here.
#[test]
fn a_replay_that_did_not_close_certified_gives_no_verdict() {
    let source = source();
    let close = |lines: &mut Vec<Value>, outcome: Value| {
        find(lines, "replay.closed")["payload"] = outcome;
    };
    for (whole, sources) in [(capture(), vec![&source[..]]), (loaded("r"), vec![])] {
        let certified = compare([&whole, &whole], &sources);
        assert_eq!(certified["verdict"], "identical", "{certified}");
        let ended = |kind: &str| {
            let mut lines = whole.clone();
            close(&mut lines, json!({"outcome": {"kind": kind}}));
            lines
        };
        let without = |kind: &str| {
            let mut lines = whole.clone();
            lines.retain(|line| line["kind"] != kind);
            lines
        };
        let mut unread = whole.clone();
        close(&mut unread, json!({"outcome": 7}));
        let mut twice = without("replay.closed");
        let mut again = whole[whole.len() - 1].clone();
        again["payload"] = json!({"outcome": {"kind": "certified"}});
        let mut opened = again.clone();
        opened["kind"] = "replay.opened".into();
        opened["payload"] = json!({"reader_elected": true});
        twice.extend([opened.clone(), again]);
        let mut reopened = whole.clone();
        reopened.push(opened);
        let mut cases = vec![
            (ended("abandoned"), "closed abandoned"),
            (ended("diverged"), "closed diverged"),
            (ended("new"), "closed \"new\""),
            (unread, "closed and states no outcome"),
            (without("replay.closed"), "did not close"),
        ];
        if sources.is_empty() {
            // Neither shows whose it is, so with a source it is not tied.
            cases.push((without("replay.opened"), "holds no opening"));
            cases.push((twice, "did not close"));
            cases.push((reopened, "did not close"));
        }
        for (other, says) in cases {
            for (pair, side) in [([&other, &whole], "left"), ([&whole, &other], "right")] {
                let said = compare(pair.map(Vec::as_slice), &sources);
                // An outcome that this program does not know ties no capture to
                // its source, which is asked first.
                if !sources.is_empty()
                    && ["closed \"new\"", "closed and states"]
                        .iter()
                        .any(|of| says.starts_with(of))
                {
                    refused(&said, "source_differs", &format!("the {side} capture"));
                    continue;
                }
                let why = incomparable(&said);
                let holds = format!("the {side} capture's replay {says}");
                assert!(why.contains(&holds), "{why}");
            }
        }
    }
}

/// **The close asked is the one of the replay that the columns are of**, as
/// `lens` asks it: another run's replay beside it, which holds no column, may
/// have come to nothing.
///
/// Perturbation: ask each replay of the record, and this fails.
#[test]
fn the_close_asked_is_the_columns_own() {
    let one = loaded("r");
    let mut beside = loaded("other");
    beside.retain(|line| line["kind"] == "replay.opened");
    beside.extend(one.iter().cloned());
    let said = compare([&beside, &one], &[]);
    assert_eq!(said["verdict"], "identical", "{said}");
}

/// **A capture is of one run.** Its columns are kept by their turn and
/// position, so a second run's took the place of the first's, and two files
/// whose first runs differed were called identical.
///
/// Perturbations: ask the left alone, or the right; ask only runs that name a
/// `load`. Each fails here.
#[test]
fn a_capture_of_two_runs_gives_no_verdict() {
    let one = loaded("first");
    let two = [one.clone(), loaded("second")].concat();
    let mut other = two.clone();
    find(&mut other, "residual.column")["payload"]["values"] = json!([[0.75, 0]]);
    let mut bare = two.clone();
    let mut seen = 0;
    bare.retain(|line| {
        seen += usize::from(line["kind"] == "load");
        line["kind"] != "load" || seen == 1
    });
    for (pair, side) in [
        ([&two, &other], "left"),
        ([&two, &two], "left"),
        ([&one, &other], "right"),
        ([&one, &bare], "right"),
        ([&other, &one], "left"),
    ] {
        let said = compare(pair.map(Vec::as_slice), &[]);
        let why = incomparable(&said);
        let holds = format!("the {side} capture holds the columns of run \"first\" and of run");
        assert!(why.contains(&holds), "{why}");
    }
}

/// **A position that landed twice gives no verdict**, in one run too: the later
/// column stood in the place of the earlier, whatever that one held.
///
/// Perturbations: ask the left alone, or the right. Each fails here.
#[test]
fn a_position_that_landed_twice_gives_no_verdict() {
    let one = loaded("r");
    let turn: Vec<Value> = one
        .iter()
        .filter(|line| line["turn"] == "t-1")
        .filter(|line| line["kind"] == "residual.column" || line["kind"] == "model.measurement")
        .cloned()
        .collect();
    let mut twice = one.clone();
    let end = twice.len() - 1;
    twice.splice(end..end, turn);
    numbered(&mut twice);
    find(&mut twice, "residual.column")["payload"]["values"] = json!([[0.75, 0]]);
    for (pair, side) in [([&twice, &one], "left"), ([&one, &twice], "right")] {
        let said = compare(pair.map(Vec::as_slice), &[]);
        let why = incomparable(&said);
        let holds = format!("the {side} capture holds two columns at position 0 in turn t-1");
        assert!(why.contains(&holds), "{why}");
    }
}
