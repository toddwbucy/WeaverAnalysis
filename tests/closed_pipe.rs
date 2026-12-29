//! A reader that closes early ends every verb quietly, per
//! `weaver-analysis-Spec` section 5 as of 2026-12-02 (#5): status 141, the
//! one a shell reports for a filter SIGPIPE ended, and nothing on the
//! standard error. `tests/stream.rs` holds it for `signals` over a pipe, and
//! this file for each verb the usage line names.

use std::path::Path;
use std::process::{Command, Output, Stdio};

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
    let digest = weaver_analysis::sha256_hex(&model);
    let weights = scratch.file("model.safetensors", model);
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
    let none = scratch.file("marks.jsonl", "");
    let run = "2026-08-29T21:50:19.925Z-karl-93ebb51980edc046".to_string();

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
        ],
        vec!["field", &capture, "--position", "t-1:3"],
        vec!["compare-runs", &loads],
        vec!["runs", &loads],
        vec!["transcript", &serving],
        vec!["chat", &serving],
        vec![
            "mark", &serving, "--run", &run, "--turn", "t-1", "--as", "correct", "--by", "Robin",
        ],
        vec!["mark-kinds"],
        vec!["marks", &none, &serving],
        vec![
            "replay-plan",
            &none,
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
