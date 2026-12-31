//! The watches of `bar`, the bar judge, per `weaver-analysis-Spec` section 9
//! as of 2026-12-23.
//!
//! `tests/fixtures/s121-config1-scores.jsonl` is real: WeaverTrain's scorer's
//! results for `s121`'s configuration 1, pass 1, carried by the Planner on
//! 2026-12-23, copied byte for byte and held by its sha256 below. The reply
//! lines are written here to the shape the bare baseline's `drive.py` writes
//! (WeaverAgent `tools/bare-baseline/drive.py` at `daa11927`), one for each
//! task the real file scores.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const S121: &str = include_str!("fixtures/s121-config1-scores.jsonl");
const S121_SHA256: &str = "40a0705b465e09a8ff8e22f4442bda6f498f42a3f39e148702f2ba1603967b5d";

/// A directory of the test's own, empty, removed when the test ends, pass
/// or fail.
struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn dir(name: &str) -> Scratch {
    let path =
        std::env::temp_dir().join(format!("weaver-analysis-bar-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    Scratch(path)
}

fn write(dir: &Path, name: &str, lines: &[Value]) {
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    std::fs::write(dir.join(name), text).unwrap();
}

/// One reply as `drive.py` writes it, by its `reason`: an answered close
/// (`null` or `stop_limit`) or a close the driver could not read.
fn reply(task: &str, answer: &str, card: u64, reason: Option<&str>) -> Value {
    let (stop_type, truncated, failed, gate) = match reason {
        None => (
            json!("eos"),
            false,
            false,
            json!({"kind": "answered", "run": "r", "turn": "t"}),
        ),
        Some("stop_limit") => (
            json!("limit"),
            true,
            false,
            json!({"finish": "length", "kind": "answered", "run": "r", "turn": "t"}),
        ),
        Some(_) => (Value::Null, false, true, json!({"raw": "not a close"})),
    };
    json!({
        "answer": answer, "budget": 1024, "card": card, "config": 1, "content": answer,
        "failed": failed, "gate": gate, "prompt_sha256": "0", "reason": reason,
        "stop_type": stop_type, "task_id": task, "thinking_chars": 0,
        "truncated": truncated, "wall_seconds": 2.0 + card as f64,
    })
}

/// The real file's lines.
fn real() -> Vec<Value> {
    S121.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// A pass's replies to the scored tasks, each cut where its score says it
/// was, on card `i % 2` in pass 1 and the other card in pass 2.
fn passes_of(scores: &[Value]) -> [Vec<Value>; 2] {
    let pass = |second: bool| -> Vec<Value> {
        scores
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let task = line["task_id"].as_str().unwrap();
                let card = (i % 2) as u64 ^ u64::from(second);
                reply(
                    task,
                    &format!("reply to {task}"),
                    card,
                    line["reply_reason"].as_str(),
                )
            })
            .collect()
    };
    [pass(false), pass(true)]
}

/// A configuration whose every input agrees: our pass 1 and pass 2 are
/// scored as `s121`'s real file is, and the replies agree across the passes.
fn clean(dir: &Path, name: &str) -> Value {
    let [first, second] = passes_of(&real());
    write(dir, &format!("{name}-pass1.jsonl"), &first);
    write(dir, &format!("{name}-pass2.jsonl"), &second);
    for file in ["scored1", "scored2", "s121"] {
        std::fs::write(dir.join(format!("{name}-{file}.jsonl")), S121).unwrap();
    }
    std::fs::write(dir.join(format!("{name}-card0.err")), "").unwrap();
    json!({
        "name": name, "cap": 1024, "tasks": 163,
        "replies": [format!("{name}-pass1.jsonl"), format!("{name}-pass2.jsonl")],
        "scored": [format!("{name}-scored1.jsonl"), format!("{name}-scored2.jsonl")],
        "baseline_scored": format!("{name}-s121.jsonl"),
        "baseline_tokens_per_second": 21.2,
        "sends": [{"name": "pass 1 card 0", "exit": 0, "err": format!("{name}-card0.err")}],
    })
}

fn judge(dir: &Path, configurations: &[Value]) -> (Output, String, Option<Value>) {
    let manifest = dir.join("manifest.json");
    std::fs::write(
        &manifest,
        json!({"configurations": configurations}).to_string(),
    )
    .unwrap();
    let written = dir.join("judgement.json");
    let _ = std::fs::remove_file(&written);
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("bar")
        .arg(&manifest)
        .arg("--json")
        .arg(&written)
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout.clone()).unwrap();
    let json = std::fs::read_to_string(&written)
        .ok()
        .map(|t| serde_json::from_str(&t).unwrap());
    (out, text, json)
}

fn contains_all(text: &str, named: &[&str]) {
    for named in named {
        assert!(text.contains(named), "{named:?} not in:\n{text}");
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// **The real file reads as the Planner's note counts it**, and is the
/// bytes carried: 163 tasks, 143 passing, 6 failing whose base tests pass,
/// 12 failing both, 2 `error:SyntaxError`, and 5 replies cut at the cap.
#[test]
fn the_real_s121_file_is_the_one_carried() {
    use sha2::Digest;
    assert_eq!(hex(&sha2::Sha256::digest(S121.as_bytes())), S121_SHA256);
    let lines = real();
    assert_eq!(lines.len(), 163);
    let count = |status: &str, base: &str| {
        lines
            .iter()
            .filter(|l| l["status"] == status && l["base_status"] == base)
            .count()
    };
    assert_eq!(count("pass", "pass"), 143);
    assert_eq!(count("fail", "pass"), 6);
    assert_eq!(count("fail", "fail"), 12);
    assert_eq!(count("error:SyntaxError", "error:SyntaxError"), 2);
    assert_eq!(
        lines
            .iter()
            .filter(|l| l["reply_reason"] == "stop_limit")
            .count(),
        5
    );
}

/// **Where pass 1 equals pass 2 and ours equals s121, no flip stands, p is
/// 1 and the bar holds**, over the real file scored against itself. The
/// verdict lines stand last, one per configuration and then the run's, and
/// the status is 0. `base_status` is recorded on its own line, and the five
/// replies cut where `s121`'s were are no cut the bar lists. No close
/// carries a token count, so the rate is not recorded, beside the 21.2 the
/// manifest names. A task whose card is `null` in both passes is no task
/// on the same card.
///
/// Perturbations: compare whole lines across the passes, so `card` and
/// `wall_seconds` differ; count a concordant pair as discordant; list a cut
/// `s121` shares; read an exit of 0 as a finding; count a `null` card as
/// one card. Each fails here. Watched
/// under each.
#[test]
fn the_real_file_against_itself_holds_with_p_of_one() {
    let dir = dir("clean");
    let configuration = clean(&dir, "1");
    // HumanEval/5 names no card in either pass: no card ran it twice.
    for name in ["1-pass1.jsonl", "1-pass2.jsonl"] {
        let mut lines: Vec<Value> = std::fs::read_to_string(dir.join(name))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let at = lines
            .iter()
            .position(|l| l["task_id"] == "HumanEval/5")
            .unwrap();
        lines[at]["card"] = Value::Null;
        write(&dir, name, &lines);
    }
    let (out, text, json) = judge(&dir, &[configuration]);
    assert_eq!(out.status.code(), Some(0), "{text}");
    contains_all(
        &text,
        &[
            "pass 1 against s121: lost 0, gained 0, p = 1.000000, log10_p = 0.000, holds\n",
            "pass 1 base_status against s121's, recorded, not judged: lost 0, gained 0, p = 1.000000, log10_p = 0.000\n",
            "pass 2 against s121: lost 0, gained 0, p = 1.000000, log10_p = 0.000, holds\n",
            "pass 1 against pass 2: 0 differences in answer, reason, stop_type, truncated, failed, 0 tasks on the same card in both passes\n",
            "cut at the cap of 1024 where s121 was not: 0\n",
            "gate closes not answered (bar item 4): 0\n",
            "sends: 1, 0 exited 1, 3 or 4 (bar item 4), 0 named to read\n",
            "  tokens per second, card 0, the median per reply: not recorded (s121 21.2)\n",
            "  code the scorer ran identical to s121's, pass 2: 163 of 163\n",
            "  replies byte-identical to s121's: not read, no s121 replies named\n",
        ],
    );
    assert!(!text.contains("flip"), "{text}");
    assert!(
        text.ends_with("configuration 1: the bar holds\nrun: the bar holds (configurations 1)\n"),
        "{text}"
    );
    let json = json.expect("the JSON beside the text");
    assert_eq!(json["holds"], true);
    let one = &json["configurations"][0];
    for pass in 0..2 {
        assert_eq!(one["against_baseline"][pass]["p"], 1.0);
        assert_eq!(one["against_baseline"][pass]["log10_p"], 0.0);
        assert_eq!(one["against_baseline"][pass]["base_status"]["log10_p"], 0.0);
        assert_eq!(one["against_baseline"][pass]["flips"], json!([]));
    }
    assert_eq!(one["pass_differences"], json!([]));
    assert_eq!(one["same_card"], json!([]));
    assert_eq!(one["cuts"], json!([]));
    assert_eq!(
        one["recorded"]["code_identical_to_baseline"],
        json!([163, 163])
    );
}

/// **Each planted fault is found and named**, planted in the real file and
/// replies to it:
/// - a flip each way, HumanEval/0 lost and HumanEval/10 gained;
/// - a pass 2 difference, HumanEval/2's answer;
/// - HumanEval/4 on the same card in both passes;
/// - HumanEval/1 cut at the cap where `s121` was not, in both passes;
/// - HumanEval/3 a `gate_unreadable` close in both passes;
/// - a send that exited 3 with its `.err` message.
///
/// A second configuration agrees everywhere. The planted one fails, naming
/// each failure with the bar item it breaks, and the clean one holds; the
/// run fails, and the status is 1. A flip and a cut print both replies,
/// `s121`'s from its replies, and both statuses: HumanEval/1 passes on both
/// sides, so no flip shows its cut's statuses. The flips are one
/// each way, so their p is 1: a flip is weighed by the test, never a
/// failure by itself.
///
/// Perturbations: drop a member from the comparison of pass 1 with pass 2;
/// compare pass 1 with itself; skip the same-card count; drop the gate
/// closes; drop the named send findings; drop a cut's status. Each fails
/// here. Watched under each.
#[test]
fn every_planted_fault_is_found_and_named() {
    let dir = dir("planted");
    let mut planted = clean(&dir, "1");
    let mut scores = real();
    let at = |task: &str| real().iter().position(|l| l["task_id"] == task).unwrap();
    scores[at("HumanEval/0")]["status"] = json!("fail");
    scores[at("HumanEval/10")]["status"] = json!("pass");
    scores[at("HumanEval/1")]["reply_reason"] = json!("stop_limit");
    write(&dir, "1-scored1.jsonl", &scores);
    write(&dir, "1-scored2.jsonl", &scores);
    let [mut first, mut second] = passes_of(&scores);
    write(&dir, "1-s121-replies.jsonl", &passes_of(&real())[0]);
    second[at("HumanEval/2")]["answer"] = json!("another reply");
    second[at("HumanEval/4")]["card"] = first[at("HumanEval/4")]["card"].clone();
    for pass in [&mut first, &mut second] {
        let card = pass[at("HumanEval/3")]["card"].as_u64().unwrap();
        pass[at("HumanEval/3")] = reply("HumanEval/3", "", card, Some("gate_unreadable"));
    }
    write(&dir, "1-pass1.jsonl", &first);
    write(&dir, "1-pass2.jsonl", &second);
    std::fs::write(
        dir.join("1-card1.err"),
        "HumanEval/7: no answer within 632 seconds\n",
    )
    .unwrap();
    planted["baseline_replies"] = json!("1-s121-replies.jsonl");
    planted["sends"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "pass 2 card 1", "exit": 3, "err": "1-card1.err"}));

    let (out, text, json) = judge(&dir, &[planted, clean(&dir, "3")]);
    assert_eq!(out.status.code(), Some(1), "{text}");
    contains_all(
        &text,
        &[
            "pass 1 against s121: lost 1, gained 1, p = 1.000000, log10_p = 0.000, holds\n",
            "  flip, lost: HumanEval/0 ours \"fail\" s121 \"pass\"\n    ours:  \"reply to HumanEval/0\"\n    s121:  \"reply to HumanEval/0\"\n",
            "  flip, gained: HumanEval/10 ours \"pass\" s121 \"fail\"\n",
            "pass 1 against pass 2: 1 differences in answer, reason, stop_type, truncated, failed, 1 tasks on the same card in both passes\n",
            "  differs: HumanEval/2 answer: pass 1 \"reply to HumanEval/2\", pass 2 \"another reply\"\n",
            "  same card: HumanEval/4 on ",
            "cut at the cap of 1024 where s121 was not: 2\n",
            "  cut: pass 1 HumanEval/1 ours \"pass\" s121 \"pass\" (s121's reply_reason null)\n    ours:  \"reply to HumanEval/1\"\n    s121:  \"reply to HumanEval/1\"\n",
            "  cut: pass 2 HumanEval/1 ",
            "gate closes not answered (bar item 4): 2\n  gate_unreadable: pass 1 HumanEval/3\n  gate_unreadable: pass 2 HumanEval/3\n",
            "sends: 2, 1 exited 1, 3 or 4 (bar item 4), 1 named to read\n  exit 3, bar item 4: pass 2 card 1\n  .err of pass 2 card 1, 1 lines:\n    | HumanEval/7: no answer within 632 seconds\n",
            "  replies byte-identical to s121's, pass 2: 161 of 163\n",
            "configuration 1: the bar fails (item 3: 1 pass differences; item 3: 1 on the same card; item 4: 2 closes not answered; item 4: 1 sends exited 1, 3 or 4), with 2 cuts and 1 send findings to read\n",
            "configuration 3: the bar holds\nrun: the bar fails (configurations 1)\n",
        ],
    );
    let json = json.expect("the JSON beside the text");
    assert_eq!(json["holds"], false);
    let one = &json["configurations"][0];
    assert_eq!(one["holds"], false);
    assert_eq!(json["configurations"][1]["holds"], true);
    let flips = &one["against_baseline"][1]["flips"];
    assert_eq!(flips[0]["task"], "HumanEval/0");
    assert_eq!(flips[0]["way"], "lost");
    assert_eq!(flips[1]["task"], "HumanEval/10");
    assert_eq!(flips[1]["way"], "gained");
    assert_eq!(
        one["pass_differences"],
        json!([{"task": "HumanEval/2", "member": "answer",
                "pass_1": "reply to HumanEval/2", "pass_2": "another reply"}])
    );
    assert_eq!(one["same_card"][0]["task"], "HumanEval/4");
    assert_eq!(one["cuts"].as_array().unwrap().len(), 2);
    for cut in one["cuts"].as_array().unwrap() {
        assert_eq!(cut["ours_status"], "pass");
        assert_eq!(cut["baseline_status"], "pass");
    }
    assert_eq!(one["gate_closes"][0]["reason"], "gate_unreadable");
    assert_eq!(one["sends"][1]["finding"], "exit 3, bar item 4");
    assert_eq!(one["sends"][1]["fails"], true);
}

/// **Bar item 4 fails the bar, and item 5 and the `.err` files only name**,
/// on the Planner's reading of the approved bar's own text, 2026-12-23.
/// Each case changes one thing in the real file's clean configuration:
/// - a close not answered, `gate_ended`, fails, item 4;
/// - a send that exited 1, 3 or 4 fails, item 4;
/// - a send that exited 2 holds, named as not one the bar names;
/// - a send that exited 0 with an `.err` not empty holds, its file listed
///   whole and named;
/// - a cut where `s121` was not holds, listed and named, with our status
///   and `s121`'s apart.
///
/// Perturbations: let a close not answered hold; let a send's exit of 1, 3
/// or 4 hold; fail every exit but 0; fail a cut or a named finding; swap a
/// cut's two statuses. Each fails here. Watched under each.
#[test]
fn bar_item_4_fails_and_a_cut_or_an_err_only_names() {
    let dir = dir("item-4");
    let at = |task: &str| real().iter().position(|l| l["task_id"] == task).unwrap();
    let judged = |configuration: &Value| {
        let (out, text, _) = judge(&dir, std::slice::from_ref(configuration));
        (out.status.code(), text)
    };

    let configuration = clean(&dir, "1");
    let [mut first, mut second] = passes_of(&real());
    for pass in [&mut first, &mut second] {
        let card = pass[at("HumanEval/3")]["card"].as_u64().unwrap();
        pass[at("HumanEval/3")] = reply("HumanEval/3", "", card, Some("gate_ended"));
    }
    write(&dir, "1-pass1.jsonl", &first);
    write(&dir, "1-pass2.jsonl", &second);
    let (code, text) = judged(&configuration);
    assert_eq!(code, Some(1), "{text}");
    contains_all(
        &text,
        &[
            "  gate_ended: pass 1 HumanEval/3\n",
            "configuration 1: the bar fails (item 4: 2 closes not answered)\n",
        ],
    );

    for exit in [1, 3, 4] {
        let mut configuration = clean(&dir, "1");
        configuration["sends"][0]["exit"] = json!(exit);
        let (code, text) = judged(&configuration);
        assert_eq!(code, Some(1), "{text}");
        contains_all(
            &text,
            &[
                &format!("  exit {exit}, bar item 4: pass 1 card 0\n"),
                "configuration 1: the bar fails (item 4: 1 sends exited 1, 3 or 4)\n",
            ],
        );
    }

    let mut configuration = clean(&dir, "1");
    configuration["sends"][0]["exit"] = json!(2);
    let (code, text) = judged(&configuration);
    assert_eq!(code, Some(0), "{text}");
    contains_all(
        &text,
        &[
            "  exit 2, not one the bar names: pass 1 card 0\n",
            "configuration 1: the bar holds, with 0 cuts and 1 send findings to read\n",
        ],
    );

    let configuration = clean(&dir, "1");
    std::fs::write(dir.join("1-card0.err"), "a warning\nand its second line\n").unwrap();
    let (code, text) = judged(&configuration);
    assert_eq!(code, Some(0), "{text}");
    contains_all(
        &text,
        &[
            "  .err of pass 1 card 0, 2 lines:\n    | a warning\n    | and its second line\n",
            "configuration 1: the bar holds, with 0 cuts and 1 send findings to read\n",
        ],
    );

    // A cut that fails where s121's reply passed: one loss, p = 1, and the
    // cut names our status and s121's apart.
    let configuration = clean(&dir, "1");
    let mut scores = real();
    scores[at("HumanEval/1")]["reply_reason"] = json!("stop_limit");
    scores[at("HumanEval/1")]["status"] = json!("fail");
    write(&dir, "1-scored1.jsonl", &scores);
    write(&dir, "1-scored2.jsonl", &scores);
    let [first, second] = passes_of(&scores);
    write(&dir, "1-pass1.jsonl", &first);
    write(&dir, "1-pass2.jsonl", &second);
    let (code, text) = judged(&configuration);
    assert_eq!(code, Some(0), "{text}");
    contains_all(
        &text,
        &[
            "cut at the cap of 1024 where s121 was not: 2\n",
            "  cut: pass 1 HumanEval/1 ours \"fail\" s121 \"pass\" (s121's reply_reason null)\n",
            "configuration 1: the bar holds, with 2 cuts and 0 send findings to read\n",
        ],
    );
}

/// **The bar fails at p below 0.05 and holds at or above it**: six tasks
/// lost and none gained is p = 0.03125 and fails; five is p = 0.0625 and
/// holds. **Each pass is its own test, and the bar holds only if both
/// do**: the same six lost in pass 2 alone fails it too. **The test is
/// two-sided**: six gained and none lost fails as six lost does.
///
/// Perturbations: count a lost task as gained; move the bar off 0.05; judge
/// pass 1 alone; fail only a loss. Each fails here. Watched under each.
#[test]
fn the_bar_falls_where_the_p_does() {
    for (lost, failing, mirrored, code, p) in [
        (
            6,
            [true, true],
            false,
            1,
            "0.031250, log10_p = -1.505, fails",
        ),
        (
            5,
            [true, true],
            false,
            0,
            "0.062500, log10_p = -1.204, holds",
        ),
        (
            6,
            [false, true],
            false,
            1,
            "0.031250, log10_p = -1.505, fails",
        ),
        (
            6,
            [true, true],
            true,
            1,
            "0.031250, log10_p = -1.505, fails",
        ),
    ] {
        let dir = dir(&format!("p-{lost}-{}-{mirrored}", failing[0]));
        let tasks: Vec<String> = (0..8).map(|i| format!("t/{i}")).collect();
        let rows = |passed: &dyn Fn(usize) -> bool| -> Vec<Value> {
            tasks
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    json!({"task_id": t, "status": if passed(i) { "pass" } else { "fail" }})
                })
                .collect()
        };
        let pass =
            |card: u64| -> Vec<Value> { tasks.iter().map(|t| reply(t, "x", card, None)).collect() };
        write(&dir, "p1.jsonl", &pass(0));
        write(&dir, "p2.jsonl", &pass(1));
        // Mirrored, s121 fails the tasks ours passes, so each is a gain.
        write(&dir, "s.jsonl", &rows(&|i| !mirrored || i >= lost));
        for (index, fails) in failing.iter().enumerate() {
            let scored = if *fails && !mirrored {
                rows(&|i| i >= lost)
            } else {
                rows(&|_| true)
            };
            write(&dir, &format!("o{}.jsonl", index + 1), &scored);
        }
        let (out, text, _) = judge(
            &dir,
            &[json!({
                "name": "5", "cap": 1280,
                "replies": ["p1.jsonl", "p2.jsonl"], "scored": ["o1.jsonl", "o2.jsonl"],
                "baseline_scored": "s.jsonl",
            })],
        );
        assert_eq!(out.status.code(), Some(code), "{text}");
        contains_all(
            &text,
            &[
                &if mirrored {
                    format!("pass 2 against s121: lost 0, gained {lost}, p = {p}")
                } else {
                    format!("pass 2 against s121: lost {lost}, gained 0, p = {p}")
                },
                "  tokens per second, card 0, the median per reply: not recorded (s121 not named)\n",
            ],
        );
    }
}

/// **A task an input lacks is missing, and the bar does not hold over it**,
/// whichever input holds it: a reply pass short of one, and a task only
/// our scored file holds. A pass that holds fewer tasks than the
/// configuration names is missing too, named apart, so one reply absent is
/// counted once. **A task no scored file holds is the scorer's
/// exclusion**, counted and not judged: `s121`'s replies are not read for
/// it, and a task they alone hold is no task of ours. It is missing only
/// where one of our passes holds it and the other does not.
///
/// Perturbations: let the bar hold over a missing task; leave the scored
/// files' tasks out of the set checked; judge an excluded task missing;
/// count a pass short of `tasks` with its missing task; read `s121`'s
/// replies for an excluded task; judge an excluded task one pass alone
/// holds as held. Each fails here. Watched under each.
#[test]
fn a_missing_task_fails_the_bar_and_an_excluded_one_does_not() {
    let dir = dir("missing");
    let mut configuration = clean(&dir, "1");
    let [mut first, mut second] = passes_of(&real());
    write(&dir, "1-pass2.jsonl", &second[..162]);
    let (out, text, _) = judge(&dir, std::slice::from_ref(&configuration));
    assert_eq!(out.status.code(), Some(1), "{text}");
    contains_all(
        &text,
        &[
            "  pass 2 holds 162 tasks, the configuration names 163\n",
            "  HumanEval/99 from pass 2 replies\n",
            "configuration 1: the bar fails (item 4: 1 missing from our replies; item 4: pass 2 holds 162 of 163 tasks)",
        ],
    );

    write(&dir, "1-pass2.jsonl", &second);
    let mut scores = real();
    scores.push(json!({"task_id": "HumanEval/999", "status": "pass"}));
    write(&dir, "1-scored1.jsonl", &scores);
    let (out, text, _) = judge(&dir, std::slice::from_ref(&configuration));
    assert_eq!(out.status.code(), Some(1), "{text}");
    contains_all(
        &text,
        &[
            "  HumanEval/999 from pass 1 replies\n",
            "  HumanEval/999 from pass 2 scored\n",
            "  HumanEval/999 from s121 scored\n",
            "configuration 1: the bar fails (item 4: 2 missing from our replies; item 1: 2 missing from the scores)",
        ],
    );

    std::fs::write(dir.join("1-scored1.jsonl"), S121).unwrap();
    first.push(reply("HumanEval/164", "x", 0, None));
    second.push(reply("HumanEval/164", "x", 1, None));
    write(&dir, "1-pass1.jsonl", &first);
    write(&dir, "1-pass2.jsonl", &second);
    configuration["tasks"] = json!(164);
    // `s121`'s replies lack HumanEval/164, which the scorer excluded, and
    // hold HumanEval/165, which nothing else holds.
    let mut theirs = passes_of(&real())[0].clone();
    theirs.push(reply("HumanEval/165", "x", 0, None));
    write(&dir, "1-s121-replies.jsonl", &theirs);
    configuration["baseline_replies"] = json!("1-s121-replies.jsonl");
    let (out, text, json) = judge(&dir, std::slice::from_ref(&configuration));
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        text.contains("  excluded by the scorer, in no scored file: 2\n"),
        "{text}"
    );
    assert_eq!(
        json.unwrap()["configurations"][0]["excluded"],
        json!(["HumanEval/164", "HumanEval/165"])
    );

    // An excluded task pass 2 lacks is still a turn that did not close.
    write(&dir, "1-pass2.jsonl", &second[..163]);
    let (out, text, _) = judge(&dir, &[configuration]);
    assert_eq!(out.status.code(), Some(1), "{text}");
    contains_all(
        &text,
        &[
            "  HumanEval/164 from pass 2 replies\n",
            "configuration 1: the bar fails (item 4: 1 missing from our replies; item 4: pass 2 holds 163 of 164 tasks)",
        ],
    );
}

/// **What the judge cannot read refuses, with status 2**: a task twice in
/// one file, and a `--json` naming a file the manifest reads, by its path or
/// by a hard link to it, which is never written over.
///
/// Perturbations: drop the device and inode check from the guard. The hard
/// link is written over and the status is 0. Watched.
#[test]
fn what_it_cannot_read_refuses() {
    let dir = dir("refuse");
    let configuration = clean(&dir, "1");
    let mut doubled = S121.to_string();
    doubled.push_str("{\"task_id\": \"HumanEval/0\", \"status\": \"pass\"}\n");
    std::fs::write(dir.join("1-s121.jsonl"), &doubled).unwrap();
    let (out, _, json) = judge(&dir, &[configuration]);
    assert_eq!(out.status.code(), Some(2));
    assert!(json.is_none());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("1-s121.jsonl line 164: task HumanEval/0 stands twice"),
        "{stderr}"
    );

    let configuration = clean(&dir, "1");
    std::fs::write(
        dir.join("manifest.json"),
        json!({"configurations": [configuration]}).to_string(),
    )
    .unwrap();
    let before = std::fs::read(dir.join("1-pass1.jsonl")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("bar")
        .arg(dir.join("manifest.json"))
        .arg("--json")
        .arg(dir.join("1-pass1.jsonl"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(std::fs::read(dir.join("1-pass1.jsonl")).unwrap(), before);

    // A hard link has a path of its own, and resolving it does not reach
    // the input's: only the file's identity names it.
    std::fs::hard_link(dir.join("1-pass1.jsonl"), dir.join("link.json")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_weaver-analysis"))
        .arg("bar")
        .arg(dir.join("manifest.json"))
        .arg("--json")
        .arg(dir.join("link.json"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("names a file the manifest reads"),
        "{stderr}"
    );
    assert_eq!(std::fs::read(dir.join("1-pass1.jsonl")).unwrap(), before);
}

/// **A scored file with no line refuses**, each of the three by itself and all
/// of them together, as `compare-cells` refuses an empty cell: it is what a
/// scoring step that did not run leaves. With all three empty every task stood
/// as the scorer's exclusion, and the bar held over nothing.
///
/// Perturbations: ask it of our two files alone, of `s121`'s alone, or only
/// where all are empty; count a blank line as a line. Each fails here.
#[test]
fn a_scored_file_with_no_line_refuses() {
    let dir = dir("unscored");
    let files = ["1-scored1.jsonl", "1-scored2.jsonl", "1-s121.jsonl"];
    let each = files.iter().map(std::slice::from_ref);
    for (emptied, held) in each.chain([&files[..]]).zip(["", "\n", "", " \n\n"]) {
        let configuration = clean(&dir, "1");
        for file in emptied {
            std::fs::write(dir.join(file), held).unwrap();
        }
        let (out, text, json) = judge(&dir, &[configuration]);
        assert_eq!(out.status.code(), Some(2), "{emptied:?}: {text}");
        assert!(json.is_none() && text.is_empty(), "{emptied:?}: {text}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        let why = format!("{}: the file holds no scored task", emptied[0]);
        assert!(stderr.contains(&why), "{emptied:?}: {stderr}");
    }
}

/// **A `task_id` that is no string names no task**, in a reply and in a scored
/// line, as `compare-cells` reads it. A `null` was read as the word "null" and a
/// number as its digits, so either paired with a task of that name.
///
/// Perturbations: take a value that is no string by its spelling, and a `null`
/// alone as no name. Each fails here.
#[test]
fn a_task_id_that_is_no_string_refuses() {
    let dir = dir("no-name");
    for (wrong, spelled) in [(json!(null), "null"), (json!(5), "5"), (json!([]), "[]")] {
        for file in ["pass1", "scored2", "s121"] {
            let configuration = clean(&dir, "1");
            let path = dir.join(format!("1-{file}.jsonl"));
            let mut held = std::fs::read_to_string(&path).unwrap();
            held.push_str(&json!({"task_id": wrong, "status": "pass"}).to_string());
            std::fs::write(&path, held).unwrap();
            let (out, text, json) = judge(&dir, &[configuration]);
            assert_eq!(out.status.code(), Some(2), "{file} {wrong}: {text}");
            assert!(json.is_none(), "{file} {wrong}");
            let stderr = String::from_utf8_lossy(&out.stderr);
            let why = format!("1-{file}.jsonl line 164: `task_id` is no string: {spelled}");
            assert!(stderr.contains(&why), "{file} {wrong}: {stderr}");
        }
    }
}

/// **The exact McNemar p is the table's.** Each case is checked against the
/// two-sided binomial tail computed exactly in integers, which holds to
/// n = 120, and against the table values 0.021484375 (1 and 9), 0.0625 (0
/// and 5) and 0.03125 (0 and 6). At the largest configuration's 1,116
/// tasks the p stays finite and within (0, 1], and is symmetric; 1,000
/// pairs all one way is 2^-999, which does not underflow.
///
/// Perturbations: take the tail at the larger count; leave out the factor
/// of two. Each fails here. Watched under each.
#[test]
fn the_exact_mcnemar_p_is_the_table_s() {
    let mcnemar = |lost, gained| weaver_analysis::bar::exact(lost, gained).p;
    assert_eq!(mcnemar(0, 0), 1.0);
    assert_eq!(mcnemar(5, 5), 1.0);
    for (lost, gained, table) in [(1, 9, 0.021484375), (0, 5, 0.0625), (0, 6, 0.03125)] {
        assert!(
            (mcnemar(lost, gained) - table).abs() < 1e-15,
            "{lost} {gained}"
        );
        assert!(
            (mcnemar(gained, lost) - table).abs() < 1e-15,
            "{gained} {lost}"
        );
    }
    let exact = |lost: u64, gained: u64| -> f64 {
        let n = lost + gained;
        let k = lost.min(gained);
        let mut choose: u128 = 1;
        let mut tail: u128 = 0;
        for i in 0..=k {
            if i > 0 {
                choose = choose * u128::from(n - i + 1) / u128::from(i);
            }
            tail += choose;
        }
        (2.0 * tail as f64 / 2f64.powi(n as i32)).min(1.0)
    };
    for (lost, gained) in [(40, 60), (3, 17), (12, 30), (55, 65), (1, 119), (0, 120)] {
        let (got, want) = (mcnemar(lost, gained), exact(lost, gained));
        assert!(
            ((got - want) / want).abs() < 1e-12,
            "{lost} {gained}: {got} against {want}"
        );
    }
    for (lost, gained) in [(500, 616), (558, 558), (0, 1000), (520, 596)] {
        let p = mcnemar(lost, gained);
        assert!(p > 0.0 && p <= 1.0 && p.is_finite(), "{lost} {gained}: {p}");
        assert_eq!(p, mcnemar(gained, lost));
    }
    assert!(mcnemar(520, 596) < 0.05);
    assert!(mcnemar(530, 586) >= 0.05);
}

/// **The p's logarithm says its size where the p cannot.** Past 1,075
/// discordant pairs all one way the p is below the least number an f64 holds
/// and is `0.0`, and the logarithm stands. Each value is computed apart in
/// exact integers and 60-digit decimals. It is exactly 0 where the p is 1,
/// and is the logarithm of the p where an f64 holds it.
///
/// Perturbation: take the logarithm of the p itself; leave out the factor of
/// two; answer the natural logarithm. Each fails this. Watched under each.
#[test]
fn the_logarithm_says_the_size_of_a_p_too_small_to_write() {
    use weaver_analysis::bar::exact;
    for (lost, gained, log10) in [
        (1, 9, -1.667_877_275_817_605_8),
        (0, 6, -1.505_149_978_319_906),
        (40, 60, -1.244_979_840_966_239_8),
        (520, 596, -1.606_944_985_127_701),
        (0, 1000, -300.728_965_668_317_2),
        (0, 1076, -323.607_245_338_779_8),
        (0, 1200, -360.934_964_801_113_45),
        (100, 1400, -293.038_663_402_203_6),
    ] {
        for read in [exact(lost, gained), exact(gained, lost)] {
            let off = (read.log10_p - log10).abs();
            assert!(off <= 1e-10, "{lost} {gained}: {}", read.log10_p);
            if read.p > 1e-300 {
                assert!((read.p.log10() - read.log10_p).abs() <= 1e-10);
            }
        }
    }
    assert_eq!(exact(0, 1200).p, 0.0, "below the least f64");
    for (lost, gained) in [(0, 0), (5, 5), (0, 1), (558, 558)] {
        let read = exact(lost, gained);
        assert_eq!((read.p, read.log10_p), (1.0, 0.0), "{lost} {gained}");
    }
}
