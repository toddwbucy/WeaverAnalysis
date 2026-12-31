//! A reader that closes early ends every verb quietly, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-02 (#5): status 141, the
//! one a shell reports for a filter SIGPIPE ended, and nothing on the
//! standard error. `tests/stream.rs` holds it for `signals` over a pipe, and
//! this file for each verb the usage line names.

use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir =
            std::env::temp_dir().join(format!("weaver-analysis-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        Scratch(dir)
    }

    /// A file of this scratch holding the text, by its path.
    fn file(&self, name: &str, text: impl AsRef<[u8]>) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).expect("a file written");
        path.to_str().expect("a path in UTF-8").to_string()
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .to_str()
        .expect("a path in UTF-8")
        .to_string()
}

fn run(arguments: &[String], stdout: impl Into<Stdio>) -> Output {
    Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs")
        .wait_with_output()
        .expect("the binary ends")
}

/// A certified capture of one turn, invented: two columns of two layers, two
/// wide, the measurement that drew at them and one position's field.
fn capture() -> String {
    [
        r#"{"session":"s","run":"r","sequence":"0","kind":"load","payload":{"composer":{"binary":"worker"},"state_member":true}}"#,
        r#"{"session":"s","run":"r","sequence":"1","kind":"replay.opened","payload":{}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"2","kind":"model.field","payload":{"position":3,"ranked":[{"token":1,"probability":0.5}],"realized":0}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"3","kind":"residual.column","payload":{"position":3,"values":[[0.5,0.25],[1.5,2.5]]}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"4","kind":"residual.column","payload":{"position":4,"values":[[0.75,0.125],[3.5,4.5]]}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"5","kind":"model.measurement","payload":{"output_tokens":[1,2]}}"#,
        r#"{"session":"s","run":"r","turn":"t-1","sequence":"6","kind":"turn.closed","payload":{}}"#,
        r#"{"session":"s","run":"r","sequence":"7","kind":"replay.closed","payload":{"outcome":{"kind":"certified"}}}"#,
    ]
    .join("\n")
        + "\n"
}

/// One safetensors file of f32 tensors.
fn tensors(held: &[(&str, Vec<usize>, Vec<f32>)]) -> Vec<u8> {
    use safetensors::tensor::{Dtype, TensorView};
    let bytes: Vec<Vec<u8>> = held
        .iter()
        .map(|(_, _, values)| values.iter().flat_map(|v| v.to_le_bytes()).collect())
        .collect();
    let views = held.iter().zip(&bytes).map(|((name, shape, _), data)| {
        let view = TensorView::new(Dtype::F32, shape.clone(), data).expect("a view");
        (*name, view)
    });
    safetensors::serialize(views, None).expect("a tensor file")
}

/// Each verb under arguments it answers, writing to the standard output.
fn calls(scratch: &Scratch) -> Vec<Vec<String>> {
    let capture = scratch.file("capture.ndjson", capture());

    let model = tensors(&[
        (
            "lm_head.weight",
            vec![3, 2],
            vec![1.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        ),
        ("model.norm.weight", vec![2], vec![1.0, 1.0]),
    ]);
    let weights = scratch.file("model.safetensors", model);
    let digest = weaver_analysis::sha256_hex_of_file(weights.as_ref()).unwrap();
    let lens = scratch.file(
        "jacobian_lens_m-bf16.safetensors",
        tensors(&[("0", vec![2, 2], vec![1.0, 0.0, 0.0, 1.0])]),
    );
    scratch.file(
        "lens-manifest.json",
        format!(
            r#"{{"lens":"jacobian_lens_m-bf16.safetensors","fitted_for":{{"model":"/m","model_safetensors_sha256":"{digest}"}},"lens_shape":{{"d_model":2,"source_layers":[0]}}}}"#
        ),
    );

    let scores = "{\"task_id\":\"inv/1\",\"status\":\"pass\"}\n";
    let (one, two) = (scratch.file("one", scores), scratch.file("two", scores));

    let scored = fixture("s121-config1-scores.jsonl");
    scratch.file("replies.jsonl", "");
    scratch.file("sends.err", "");
    let manifest = scratch.file(
        "manifest.json",
        serde_json::json!({"configurations": [{
            "name": "invented", "cap": 1024, "tasks": 163,
            "replies": ["replies.jsonl", "replies.jsonl"],
            "scored": [&scored, &scored],
            "baseline_scored": &scored,
            "baseline_tokens_per_second": 21.2,
            "sends": [{"name": "pass 1", "exit": 0, "err": "sends.err"}],
        }]})
        .to_string(),
    );
    let failures = scratch.file("failures.jsonl", "");
    let played = scratch.file(
        "played.ndjson",
        concat!(
            r#"{"session":"s","run":"one","sequence":"0","kind":"load","payload":{}}"#,
            "\n",
            r#"{"session":"s","run":"one","turn":"t-1","sequence":"1","kind":"turn.started","payload":{}}"#,
            "\n",
            r#"{"session":"s","run":"two","sequence":"0","kind":"load","payload":{"lineage":{"built_from":{"parent":"s","run":"one","through":1}}}}"#,
            "\n",
        ),
    );
    let messages = std::fs::read_to_string(fixture("herobench-messages.ndjson")).unwrap();
    let message: serde_json::Value =
        serde_json::from_str(messages.lines().next().unwrap()).unwrap();
    let game = scratch.file(
        "game.ndjson",
        serde_json::json!({"session": "s", "run": "one", "turn": "t-1", "sequence": "0",
            "kind": "turn.started", "payload": {"request": message["text"]}})
        .to_string(),
    );
    let run_name = "2026-08-29T21:50:19.925Z-karl-93ebb51980edc046".to_string();
    let mark = [
        "mark",
        &fixture("serving-source.ndjson"),
        "--run",
        &run_name,
        "--turn",
        "t-2",
        "--as",
        "replay",
        "--by",
        "Robin",
    ];
    let mark = run(&mark.map(str::to_string), Stdio::piped());
    assert!(mark.status.success());
    let marks = scratch.file("marks.jsonl", mark.stdout);
    let run = run_name;

    let (serving, loads) = (
        fixture("serving-source.ndjson"),
        fixture("two-loads.ndjson"),
    );
    [
        vec!["derive", &serving, "--as", "s", "--devices", "0"],
        vec!["read", &fixture("diagnostic-certified.ndjson")],
        vec!["compare", &capture, &capture],
        vec!["preload", &serving, "-"],
        vec!["signals", &loads],
        vec![
            "lens",
            &capture,
            "--lens",
            &lens,
            "--weights",
            &weights,
            "--layers",
            "0",
            "--min-top5",
            "0",
            // A lens over a pipe asks to be told them.
            "--positions",
            "3,4",
        ],
        vec!["field", &capture, "--position", "t-1:3"],
        vec!["compare-runs", &loads],
        vec!["runs", &loads],
        vec!["transcript", &serving],
        vec!["chat", &serving],
        vec!["branch", &played, "--run", "two"],
        vec!["herobench", &game, "--run", "one"],
        vec![
            "mark", &serving, "--run", &run, "--turn", "t-1", "--as", "correct", "--by", "Robin",
        ],
        vec!["mark-kinds"],
        vec!["marks", &marks, &serving],
        vec![
            "replay-plan",
            &marks,
            &serving,
            "--as",
            "again",
            "--devices",
            "0",
        ],
        vec![
            "replay-result",
            &fixture("diagnostic-certified.ndjson"),
            &serving,
            "--run",
            &run,
            "--turn",
            "t-2",
        ],
        vec!["acts", &fixture("admin-acts.ndjson")],
        vec!["bar", &manifest],
        vec!["failures", &failures],
        vec![
            "compare-cells",
            &format!("one={one}"),
            &format!("two={two}"),
        ],
        vec!["stages", &loads],
    ]
    .map(|call| call.into_iter().map(str::to_string).collect())
    .to_vec()
}

/// **Each verb the usage line names ends with status 141 and says nothing
/// where its reader has closed**, and writes where its reader stands, so no
/// case passes on a verb that had nothing to write. The pipe's read end is
/// closed before the child starts, so the first write fails every time. The
/// verbs are read from the usage line, so one added with no case here fails.
///
/// Perturbations: write any one verb's lines with `println!` again and its
/// case ends with status 101; end `preload`'s failed send as a refusal and
/// its case ends with status 1; take a case out of the list and the verbs
/// disagree. Each watched.
#[test]
fn a_reader_that_closed_early_ends_every_verb_quietly() {
    let usage = String::from_utf8(run(&[], Stdio::null()).stderr).expect("UTF-8");
    let (_, named) = usage
        .split_once("usage: weaver-analysis ")
        .expect("the usage line");
    let named: Vec<&str> = named
        .split(" | ")
        .map(|call| call.split_whitespace().next().expect("a verb"))
        .collect();

    let scratch = Scratch::new("closed-pipe");
    let calls = calls(&scratch);
    let mut held: Vec<&str> = calls.iter().map(|call| call[0].as_str()).collect();
    let mut verbs = named.clone();
    held.sort_unstable();
    verbs.sort_unstable();
    assert_eq!(held, verbs, "a case for each verb of the usage line");

    for call in &calls {
        let open = run(call, Stdio::piped());
        assert!(
            !open.stdout.is_empty(),
            "{} writes nothing: {}",
            call[0],
            String::from_utf8_lossy(&open.stderr)
        );
        let (read_end, write_end) = std::io::pipe().expect("a pipe");
        drop(read_end);
        let closed = run(call, write_end);
        let stderr = String::from_utf8_lossy(&closed.stderr);
        assert_eq!(closed.status.code(), Some(141), "{}: {stderr}", call[0]);
        assert!(stderr.is_empty(), "{}: {stderr}", call[0]);
    }
}

/// Each file of a call in a named pipe of its own, with the program that
/// writes it, and the call that names the pipes.
fn over_pipes(call: &[String], scratch: &Scratch) -> (Vec<String>, Vec<Child>) {
    let mut writers = Vec::new();
    let mut before = "";
    let mut piped = Vec::new();
    for argument in call {
        // A cell names its file after its own name.
        let (name, path) = match argument.split_once('=') {
            Some((name, path)) => (format!("{name}="), path),
            None => (String::new(), argument.as_str()),
        };
        // The lens and the weights are no records: each is read by its place in
        // the file, beside a manifest found by its path.
        let record = Path::new(path).is_file() && !["--lens", "--weights"].contains(&before);
        before = argument;
        if !record {
            piped.push(argument.clone());
            continue;
        }
        let fifo = scratch.0.join(format!("{}-{}", call[0], piped.len()));
        let made = Command::new("mkfifo").arg(&fifo).status();
        assert!(made.expect("mkfifo runs").success());
        // One process, so ending it ends a writer whose pipe nobody opened.
        let writer = Command::new("tee")
            .arg(&fifo)
            .stdin(std::fs::File::open(path).expect("the file opens"))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        writers.push(writer.expect("tee runs"));
        piped.push(format!("{name}{}", fifo.to_str().expect("UTF-8")));
    }
    (piped, writers)
}

/// **Every verb reads a named pipe as it reads a file, and none waits for
/// ever**: a pipe gives its bytes once, so a verb that opens an input again
/// would wait for a writer that is gone. Each call has 30 seconds. The verbs
/// are the ones the test above holds to the usage line.
///
/// Perturbation: let any verb open one of its inputs twice, and it is stopped at
/// the bound and named. `replay-plan` and `replay-result` did so until
/// 2026-12-29.
#[test]
fn every_verb_reads_a_pipe_as_it_reads_a_file() {
    let scratch = Scratch::new("named-pipe");
    for call in calls(&scratch) {
        let verb = &call[0];
        let file = run(&call, Stdio::piped());
        let (piped, writers) = over_pipes(&call, &scratch);
        assert!(!writers.is_empty() || verb == "mark-kinds", "{verb}");
        let out = scratch.0.join("out");
        let mut child = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
            .args(&piped)
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(&out).expect("a file"))
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary runs");
        let begun = Instant::now();
        let mut ended = None;
        while ended.is_none() && begun.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(5));
            ended = child.try_wait().expect("the child is asked");
        }
        let _ = child.kill();
        let _ = child.wait();
        for mut writer in writers {
            let _ = writer.kill();
            let _ = writer.wait();
        }
        let ended = ended.unwrap_or_else(|| panic!("{verb} waits on a pipe: {piped:?}"));
        assert_eq!(ended.code(), file.status.code(), "{verb}");
        // The two differ in the paths alone, and in the time a mark is made.
        let mut said = std::fs::read_to_string(&out).expect("UTF-8");
        for (pipe, path) in piped.iter().zip(&call).filter(|(pipe, path)| pipe != path) {
            said = said.replace(pipe.as_str(), path);
        }
        let same = |text: &str| -> Vec<serde_json::Value> {
            let lines = text.lines().map(|line| match serde_json::from_str(line) {
                Ok(value) => value,
                Err(_) => serde_json::Value::from(line),
            });
            let mut lines: Vec<serde_json::Value> = lines.collect();
            if verb == "mark" {
                lines[0]["at_wall_ms"].take();
            }
            lines
        };
        let file = String::from_utf8(file.stdout).expect("UTF-8");
        assert_eq!(same(&said), same(&file), "{verb}");
    }
}
