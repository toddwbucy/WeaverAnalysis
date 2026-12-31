//! The bar judge, per `weaver-analysis-Spec` section 9 as of 2026-12-23: a
//! harness run's benchmark replies judged against a baseline's on the same
//! tasks, by the bar of the operator's approval of 2026-12-22.
//!
//! **It reads files the scoring step names, and nothing else.** A manifest
//! names each configuration's reply files, one for each pass, the scored
//! results of each pass and of the baseline, optionally the baseline's
//! replies, and each send's exit and `.err` file. Each is opened read-only by
//! path, and none is a trace: this reading stands outside the drain of
//! `stream.rs`.
//!
//! **The shapes are the run's own**: a reply line as the bare baseline's
//! `drive.py` writes it (WeaverAgent `tools/bare-baseline/drive.py` at
//! `daa11927`), and a scored line as WeaverTrain's scorer writes it, read
//! from a real file of `s121`'s. Two readings stay provisional, each one
//! function here: the baseline's reply, read in the shape of ours, and the
//! token count of the rate, which no close carries yet.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value, json};

/// The bar holds at an exact McNemar p at or above this, per the operator's
/// approval of 2026-12-22.
pub const ALPHA: f64 = 0.05;

/// The baseline the bar names.
pub const BASELINE: &str = "s121";

/// The members of a reply that pass 1 and pass 2 must agree on. `card` and
/// `wall_seconds` differ by design and are never compared, and neither is
/// the whole line.
pub const COMPARED: [&str; 5] = ["answer", "reason", "stop_type", "truncated", "failed"];

/// The exits of a send that fail the bar, its item 4: 1, the gate
/// unanswered or its answer unreadable; 3, a turn overdue past the driver's
/// bound; 4, the agent stopped or refused a turn.
pub const EXITS: [i64; 3] = [1, 3, 4];

/// The scorer's `reply_reason` for a reply cut at the cap.
pub const CUT: &str = "stop_limit";

/// **The exact two-sided McNemar p on the discordant pairs, and its base-10
/// logarithm**: `lost` tasks the baseline passed and we failed, `gained` the
/// reverse. Under the null each discordant pair falls either way with
/// probability one half, so the p is twice the lower binomial tail at the
/// smaller count, at most 1, and 1 where no pair is discordant. The tail is
/// summed in log space, so a count of a thousand pairs neither underflows nor
/// loses its small terms.
///
/// The logarithm is taken from the same sum and not from the p: a p below the
/// least number an f64 holds is written `0.0`, and its logarithm still says
/// how small it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exact {
    pub p: f64,
    pub log10_p: f64,
}

/// The test itself, [`Exact`].
pub fn exact(lost: u64, gained: u64) -> Exact {
    let n = lost + gained;
    if n == 0 {
        return Exact {
            p: 1.0,
            log10_p: 0.0,
        };
    }
    let k = lost.min(gained);
    let ln_whole = n as f64 * std::f64::consts::LN_2;
    let mut ln_choose = 0.0f64;
    let mut terms = Vec::with_capacity(k as usize + 1);
    for i in 0..=k {
        if i > 0 {
            ln_choose += ((n - i + 1) as f64).ln() - (i as f64).ln();
        }
        terms.push(ln_choose - ln_whole);
    }
    let top = terms.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = terms.iter().map(|term| (term - top).exp()).sum();
    let ln_tail = top + sum.ln();
    let p = (2.0 * ln_tail.exp()).min(1.0);
    // A p of 1 has the logarithm 0 and no rounding of the sum beside it.
    let log10_p = if p == 1.0 {
        0.0
    } else {
        (ln_tail + std::f64::consts::LN_2) / std::f64::consts::LN_10
    };
    Exact { p, log10_p }
}

/// The p alone.
pub fn mcnemar(lost: u64, gained: u64) -> f64 {
    exact(lost, gained).p
}

/// The manifest the scoring step writes. Paths that are not absolute stand
/// beside the manifest.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    configurations: Vec<Configuration>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    name: String,
    cap: u64,
    /// The task count the configuration names, checked against each pass.
    #[serde(default)]
    tasks: Option<usize>,
    /// Pass 1's replies and pass 2's.
    replies: [PathBuf; 2],
    /// Our scored results for pass 1 and for pass 2.
    scored: [PathBuf; 2],
    baseline_scored: PathBuf,
    #[serde(default)]
    baseline_replies: Option<PathBuf>,
    /// The baseline's rate, a fixed reference recorded beside ours.
    #[serde(default)]
    baseline_tokens_per_second: Option<f64>,
    #[serde(default)]
    sends: Vec<Send>,
}

/// One send of the driver: its exit, as the runbook read it from the unit's
/// state, and its `.err` file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Send {
    name: String,
    exit: i64,
    #[serde(default)]
    err: Option<PathBuf>,
}

/// A scorer's line, as WeaverTrain's scorer writes it: the task passes
/// where `status` is `"pass"`, the benchmark's own test. `base_status`,
/// HumanEval+'s base tests alone, is recorded and not judged.
struct Scored {
    passed: bool,
    status: Value,
    base: Option<bool>,
    reply_reason: Option<Value>,
    code: Option<Value>,
}

fn scored(row: &Map<String, Value>) -> Result<(String, Scored), String> {
    let task = task_of(row)?;
    let status = row
        .get("status")
        .cloned()
        .ok_or("the line carries no `status`")?;
    Ok((
        task,
        Scored {
            passed: status == "pass",
            status,
            base: row.get("base_status").map(|base| base == "pass"),
            reply_reason: row.get("reply_reason").cloned(),
            code: row.get("code_sha256").cloned(),
        },
    ))
}

/// **The baseline's reply, provisional**: read in the shape of ours, its
/// `answer` shown beside ours and compared with it.
fn baseline_reply(row: &Map<String, Value>) -> Result<(String, Map<String, Value>), String> {
    Ok((task_of(row)?, row.clone()))
}

/// **A reply's token count, provisional**: a number at `gate.output_tokens`.
/// The close `gate` holds names none today (`weaver-gate-world-contract`
/// section 3), so the rate is not recorded until one is there.
fn tokens(row: &Map<String, Value>) -> Option<f64> {
    row.get("gate")?.get("output_tokens")?.as_f64()
}

fn ours(row: &Map<String, Value>) -> Result<(String, Map<String, Value>), String> {
    Ok((task_of(row)?, row.clone()))
}

/// A task is named by a string alone, as `compare-cells` reads it: by its
/// spelling a `null` would be the task named "null".
fn task_of(row: &Map<String, Value>) -> Result<String, String> {
    match row.get("task_id") {
        Some(Value::String(task)) => Ok(task.clone()),
        Some(other) => Err(format!("`task_id` is no string: {other}")),
        None => Err("the line carries no `task_id`".to_string()),
    }
}

/// A file of JSON lines, each an object, by its task: a task twice, or a
/// line that is no object, refuses, naming the file and the line.
fn lines<T>(
    path: &Path,
    shown: &Path,
    read: impl Fn(&Map<String, Value>) -> Result<(String, T), String>,
) -> Result<BTreeMap<String, T>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", shown.display()))?;
    let mut rows = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let at = || format!("{} line {}", shown.display(), index + 1);
        let value: Value =
            serde_json::from_str(line).map_err(|error| format!("{}: {error}", at()))?;
        let object = value
            .as_object()
            .ok_or_else(|| format!("{}: the line is no object", at()))?;
        let (task, row) = read(object).map_err(|why| format!("{}: {why}", at()))?;
        if rows.insert(task.clone(), row).is_some() {
            return Err(format!("{}: task {task} stands twice", at()));
        }
    }
    Ok(rows)
}

/// A scorer's file. **One with no line refuses**, as an empty cell does in
/// `compare-cells`: it is what a scoring step that did not run leaves, and
/// where all three are such, every task would stand as the scorer's exclusion.
fn scores(path: &Path, shown: &Path) -> Result<BTreeMap<String, Scored>, String> {
    let rows = lines(path, shown, scored)?;
    if rows.is_empty() {
        return Err(format!(
            "{}: the file holds no scored task, so nothing was scored",
            shown.display()
        ));
    }
    Ok(rows)
}

/// One configuration's judgement.
pub struct Judged {
    pub name: String,
    pub holds: bool,
    pub json: Value,
    pub text: String,
    pub verdict: String,
}

/// The run's judgement: each configuration's, then the run's verdict.
pub struct Judgement {
    pub configurations: Vec<Judged>,
}

impl Judgement {
    pub fn holds(&self) -> bool {
        self.configurations.iter().all(|c| c.holds)
    }

    pub fn verdict(&self) -> String {
        let named = |holding: bool| {
            self.configurations
                .iter()
                .filter(|c| c.holds == holding)
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        if self.holds() {
            format!("run: the bar holds (configurations {})", named(true))
        } else {
            format!("run: the bar fails (configurations {})", named(false))
        }
    }

    pub fn text(&self) -> String {
        let mut text = format!(
            "bar judge: each configuration against {BASELINE}, by the bar of the operator's \
             approval of 2026-12-22 (exact McNemar on the discordant pairs of each pass, \
             holding at p >= {ALPHA})\n"
        );
        for judged in &self.configurations {
            text.push('\n');
            text.push_str(&judged.text);
        }
        text.push('\n');
        for judged in &self.configurations {
            text.push_str(&judged.verdict);
            text.push('\n');
        }
        text.push_str(&self.verdict());
        text.push('\n');
        text
    }

    pub fn json(&self) -> Value {
        json!({
            "bar": {
                "approval": "the operator's approval of 2026-12-22",
                "baseline": BASELINE,
                "test": "exact two-sided McNemar on the discordant pairs of each pass",
                "alpha": ALPHA,
            },
            "configurations": self.configurations.iter().map(|c| c.json.clone()).collect::<Vec<_>>(),
            "holds": self.holds(),
            "verdict": self.verdict(),
        })
    }
}

/// The files a manifest names, as they will be opened: a caller that writes
/// beside them checks it writes over none.
pub fn inputs(manifest: &Path) -> Result<Vec<PathBuf>, String> {
    let (base, parsed) = manifest_of(manifest)?;
    let mut paths = vec![manifest.to_path_buf()];
    for c in &parsed.configurations {
        paths.extend(c.replies.iter().map(|p| base.join(p)));
        paths.extend(c.scored.iter().map(|p| base.join(p)));
        paths.push(base.join(&c.baseline_scored));
        paths.extend(c.baseline_replies.iter().map(|p| base.join(p)));
        paths.extend(c.sends.iter().flat_map(|s| &s.err).map(|p| base.join(p)));
    }
    Ok(paths)
}

fn manifest_of(manifest: &Path) -> Result<(PathBuf, Manifest), String> {
    let text = std::fs::read_to_string(manifest)
        .map_err(|error| format!("{}: {error}", manifest.display()))?;
    let parsed: Manifest =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", manifest.display()))?;
    if parsed.configurations.is_empty() {
        return Err(format!("{}: no configuration", manifest.display()));
    }
    let mut names = BTreeSet::new();
    for c in &parsed.configurations {
        if !names.insert(c.name.clone()) {
            return Err(format!(
                "{}: configuration {} stands twice",
                manifest.display(),
                c.name
            ));
        }
    }
    let base = manifest.parent().map(Path::to_path_buf).unwrap_or_default();
    Ok((base, parsed))
}

/// Judge the run a manifest names.
pub fn judge(manifest: &Path) -> Result<Judgement, String> {
    let (base, parsed) = manifest_of(manifest)?;
    let configurations = parsed
        .configurations
        .iter()
        .map(|c| judge_one(&base, c))
        .collect::<Result<_, _>>()?;
    Ok(Judgement { configurations })
}

/// A JSON value on one line, as the text shows a reply or a member.
fn shown(value: Option<&Value>) -> String {
    value.map_or_else(|| "(absent)".to_string(), Value::to_string)
}

/// The baseline's reply as the text shows it, or why it is not shown.
fn their_reply(
    replies: &Option<BTreeMap<String, Map<String, Value>>>,
    answer: Option<&Value>,
) -> String {
    match replies {
        Some(_) => shown(answer.filter(|v| !v.is_null())),
        None => format!("(no {BASELINE} replies named)"),
    }
}

/// The lost and gained counts of one side against the baseline, and its
/// flips with whether the baseline passed, over the tasks both scored.
fn against(
    ours: &BTreeMap<String, Scored>,
    theirs: &BTreeMap<String, Scored>,
    read: impl Fn(&Scored) -> Option<bool>,
) -> (u64, u64, Vec<(String, bool)>) {
    let (mut lost, mut gained, mut flips) = (0, 0, Vec::new());
    for (task, row) in ours {
        let (Some(ours), Some(theirs)) = (read(row), theirs.get(task).and_then(&read)) else {
            continue;
        };
        if ours == theirs {
            continue;
        }
        if theirs {
            lost += 1;
        } else {
            gained += 1;
        }
        flips.push((task.clone(), theirs));
    }
    (lost, gained, flips)
}

fn judge_one(base: &Path, c: &Configuration) -> Result<Judged, String> {
    let open = |path: &PathBuf| (base.join(path), path.clone());
    let mut passes = Vec::new();
    for path in &c.replies {
        let (path, as_named) = open(path);
        passes.push(lines(&path, &as_named, ours)?);
    }
    let mut scored_passes = Vec::new();
    for path in &c.scored {
        let (path, as_named) = open(path);
        scored_passes.push(scores(&path, &as_named)?);
    }
    let baseline = {
        let (path, as_named) = open(&c.baseline_scored);
        scores(&path, &as_named)?
    };
    let baseline_replies = match &c.baseline_replies {
        Some(path) => {
            let (path, as_named) = open(path);
            Some(lines(&path, &as_named, baseline_reply)?)
        }
        None => None,
    };
    let their_answer = |task: &str| {
        baseline_replies
            .as_ref()
            .and_then(|r| r.get(task))
            .and_then(|r| r.get("answer"))
            .cloned()
    };

    let mut text = format!("== configuration {} (cap {})\n", c.name, c.cap);
    let mut fails: Vec<String> = Vec::new();

    // **Every task stands in every input but where the scorer excluded
    // it**: a task no scored file holds is the scorer's exclusion, counted
    // and not judged, and a task any input holds that another lacks is
    // missing. The bar does not hold over a set it cannot see whole.
    let mut every: BTreeSet<&String> = baseline.keys().collect();
    for pass in &passes {
        every.extend(pass.keys());
    }
    for scored in &scored_passes {
        every.extend(scored.keys());
    }
    if let Some(replies) = &baseline_replies {
        every.extend(replies.keys());
    }
    let mut missing = Vec::new();
    let mut excluded = Vec::new();
    for task in &every {
        // An excluded task is judged only where one of our passes holds it
        // and the other does not, a turn that did not close: `s121`'s
        // replies are not read for it, and a task they alone hold is no
        // task of ours.
        let scored_anywhere =
            baseline.contains_key(*task) || scored_passes.iter().any(|s| s.contains_key(*task));
        let ours_anywhere = passes.iter().any(|pass| pass.contains_key(*task));
        if scored_anywhere || ours_anywhere {
            for (index, pass) in passes.iter().enumerate() {
                if !pass.contains_key(*task) {
                    missing
                        .push(json!({"task": task, "from": format!("pass {} replies", index + 1)}));
                }
            }
        }
        if !scored_anywhere {
            excluded.push(json!(task));
            continue;
        }
        if let Some(replies) = &baseline_replies
            && !replies.contains_key(*task)
        {
            missing.push(json!({"task": task, "from": format!("{BASELINE} replies")}));
        }
        for (index, scored) in scored_passes.iter().enumerate() {
            if !scored.contains_key(*task) {
                missing.push(json!({"task": task, "from": format!("pass {} scored", index + 1)}));
            }
        }
        if !baseline.contains_key(*task) {
            missing.push(json!({"task": task, "from": format!("{BASELINE} scored")}));
        }
    }
    let mut counts = Vec::new();
    if let Some(tasks) = c.tasks {
        for (index, pass) in passes.iter().enumerate() {
            if pass.len() != tasks {
                counts.push(json!({"pass": index + 1, "holds": pass.len(), "named": tasks}));
            }
        }
    }
    // A task with no reply in a pass is a turn that did not close (bar
    // item 4), and so is a pass holding other than `tasks` tasks, named
    // apart so one reply absent is not counted twice; a task a score lacks
    // cannot be paired (item 1); a task `s121`'s replies lack cannot be
    // listed with both replies (item 2).
    let from = |m: &Value, side: &str| m["from"].as_str().is_some_and(|f| f.ends_with(side));
    let unreplied = missing
        .iter()
        .filter(|m| from(m, " replies") && !from(m, &format!("{BASELINE} replies")))
        .count();
    let unscored = missing.iter().filter(|m| from(m, " scored")).count();
    let unlisted = missing
        .iter()
        .filter(|m| from(m, &format!("{BASELINE} replies")))
        .count();
    if unreplied > 0 {
        fails.push(format!("item 4: {unreplied} missing from our replies"));
    }
    for m in &counts {
        fails.push(format!(
            "item 4: pass {} holds {} of {} tasks",
            m["pass"], m["holds"], m["named"]
        ));
    }
    if unscored > 0 {
        fails.push(format!("item 1: {unscored} missing from the scores"));
    }
    if unlisted > 0 {
        fails.push(format!(
            "item 2: {unlisted} missing from {BASELINE}'s replies"
        ));
    }

    // **1 and 2: ours against the baseline, per pass, each its own test.**
    let mut tests = Vec::new();
    for (index, scored) in scored_passes.iter().enumerate() {
        let pass = index + 1;
        let (lost, gained, flipped) = against(scored, &baseline, |s| Some(s.passed));
        let Exact { p, log10_p } = exact(lost, gained);
        let holds = p >= ALPHA;
        text.push_str(&format!(
            "pass {pass} against {BASELINE}: lost {lost}, gained {gained}, p = {p:.6}, log10_p = {log10_p:.3}, {}\n",
            if holds { "holds" } else { "fails" }
        ));
        let mut flips = Vec::new();
        for (task, theirs_passed) in flipped {
            let flip = json!({
                "task": task,
                "way": if theirs_passed { "lost" } else { "gained" },
                "ours_status": scored[&task].status,
                "baseline_status": baseline[&task].status,
                "ours_answer": passes[index].get(&task).and_then(|r| r.get("answer")),
                "baseline_answer": their_answer(&task),
            });
            text.push_str(&format!(
                "  flip, {}: {task} ours {} {BASELINE} {}\n    ours:  {}\n    {BASELINE}:  {}\n",
                flip["way"].as_str().unwrap_or_default(),
                flip["ours_status"],
                flip["baseline_status"],
                shown(flip.get("ours_answer").filter(|v| !v.is_null())),
                their_reply(&baseline_replies, flip.get("baseline_answer")),
            ));
            flips.push(flip);
        }
        if !holds {
            fails.push(format!("item 1: pass {pass} p = {p:.6}"));
        }
        // HumanEval+'s base tests, where both sides carry them: recorded on
        // a line of their own, never judged.
        let base = if scored.values().any(|s| s.base.is_some())
            && baseline.values().any(|s| s.base.is_some())
        {
            let (lost, gained, _) = against(scored, &baseline, |s| s.base);
            let Exact { p, log10_p } = exact(lost, gained);
            text.push_str(&format!(
                "pass {pass} base_status against {BASELINE}'s, recorded, not judged: \
                 lost {lost}, gained {gained}, p = {p:.6}, log10_p = {log10_p:.3}\n"
            ));
            json!({"lost": lost, "gained": gained, "p": p, "log10_p": log10_p})
        } else {
            Value::Null
        };
        tests.push(json!({
            "pass": pass, "lost": lost, "gained": gained, "p": p, "log10_p": log10_p,
            "holds": holds,
            "flips": flips, "base_status": base,
        }));
    }

    // **3: pass 1 against pass 2, member by member.**
    let mut differences = Vec::new();
    let mut same_card = Vec::new();
    for (task, first) in &passes[0] {
        let Some(second) = passes[1].get(task) else {
            continue;
        };
        for member in COMPARED {
            if first.get(member) != second.get(member) {
                differences.push(json!({
                    "task": task, "member": member,
                    "pass_1": first.get(member), "pass_2": second.get(member),
                }));
            }
        }
        // A card the reply does not name, `null` included, is no card the
        // task ran on twice.
        if let (Some(a), Some(b)) = (first.get("card"), second.get("card"))
            && !a.is_null()
            && a == b
        {
            same_card.push(json!({"task": task, "card": a}));
        }
    }
    text.push_str(&format!(
        "pass 1 against pass 2: {} differences in {}, {} tasks on the same card in both passes\n",
        differences.len(),
        COMPARED.join(", "),
        same_card.len(),
    ));
    for d in &differences {
        text.push_str(&format!(
            "  differs: {} {}: pass 1 {}, pass 2 {}\n",
            d["task"].as_str().unwrap_or_default(),
            d["member"].as_str().unwrap_or_default(),
            shown(d.get("pass_1").filter(|v| !v.is_null())),
            shown(d.get("pass_2").filter(|v| !v.is_null())),
        ));
    }
    for s in &same_card {
        text.push_str(&format!(
            "  same card: {} on {}\n",
            s["task"].as_str().unwrap_or_default(),
            s["card"]
        ));
    }
    if !differences.is_empty() {
        fails.push(format!("item 3: {} pass differences", differences.len()));
    }
    if !same_card.is_empty() {
        fails.push(format!("item 3: {} on the same card", same_card.len()));
    }

    // **4: cut at the cap where the baseline was not**, read from the
    // scorer's `reply_reason` on both sides.
    let cut = |row: Option<&Scored>| {
        row.and_then(|r| r.reply_reason.as_ref())
            .is_some_and(|reason| reason == CUT)
    };
    let mut cuts = Vec::new();
    for (index, scored) in scored_passes.iter().enumerate() {
        for (task, row) in scored {
            if cut(Some(row)) && baseline.contains_key(task) && !cut(baseline.get(task)) {
                cuts.push(json!({
                    "task": task, "pass": index + 1,
                    "ours_status": row.status,
                    "baseline_status": baseline[task].status,
                    "baseline_reply_reason": baseline[task].reply_reason,
                    "ours_answer": passes[index].get(task).and_then(|r| r.get("answer")),
                    "baseline_answer": their_answer(task),
                }));
            }
        }
    }
    text.push_str(&format!(
        "cut at the cap of {} where {BASELINE} was not: {}\n",
        c.cap,
        cuts.len()
    ));
    for cut in &cuts {
        text.push_str(&format!(
            "  cut: pass {} {} ours {} {BASELINE} {} ({BASELINE}'s reply_reason {})\n    ours:  {}\n    {BASELINE}:  {}\n",
            cut["pass"],
            cut["task"].as_str().unwrap_or_default(),
            cut["ours_status"],
            cut["baseline_status"],
            shown(cut.get("baseline_reply_reason")),
            shown(cut.get("ours_answer").filter(|v| !v.is_null())),
            their_reply(&baseline_replies, cut.get("baseline_answer")),
        ));
    }

    // **5: bar item 4, no new failure kind**: every close not answered,
    // read from the reply's `reason`, and every send that exited 1, 3 or 4
    // fails the bar. Any other exit but 0, and every `.err` not empty, is
    // named to read.
    let mut gates = Vec::new();
    for (index, pass) in passes.iter().enumerate() {
        for (task, row) in pass {
            if let Some(Value::String(reason)) = row.get("reason")
                && reason.starts_with("gate_")
            {
                gates.push(json!({"task": task, "pass": index + 1, "reason": reason}));
            }
        }
    }
    text.push_str(&format!(
        "gate closes not answered (bar item 4): {}\n",
        gates.len()
    ));
    if !gates.is_empty() {
        fails.push(format!("item 4: {} closes not answered", gates.len()));
    }
    for g in &gates {
        text.push_str(&format!(
            "  {}: pass {} {}\n",
            g["reason"].as_str().unwrap_or_default(),
            g["pass"],
            g["task"].as_str().unwrap_or_default(),
        ));
    }
    let mut sends = Vec::new();
    let (mut exited, mut named) = (0, 0);
    for send in &c.sends {
        let failing = EXITS.contains(&send.exit);
        let exit = match send.exit {
            0 => None,
            code if failing => Some(format!("exit {code}, bar item 4")),
            code => Some(format!("exit {code}, not one the bar names")),
        };
        let err = match &send.err {
            Some(path) => {
                let (path, as_named) = open(path);
                let bytes = std::fs::read(&path)
                    .map_err(|error| format!("{}: {error}", as_named.display()))?;
                Some(String::from_utf8_lossy(&bytes).into_owned())
            }
            None => None,
        };
        let err = err.filter(|text| !text.is_empty());
        exited += usize::from(failing);
        named += usize::from(exit.is_some() && !failing) + usize::from(err.is_some());
        sends.push(json!({
            "name": send.name, "exit": send.exit, "fails": failing,
            "finding": exit, "err": err,
        }));
    }
    text.push_str(&format!(
        "sends: {}, {exited} exited 1, 3 or 4 (bar item 4), {named} named to read\n",
        c.sends.len()
    ));
    if exited > 0 {
        fails.push(format!("item 4: {exited} sends exited 1, 3 or 4"));
    }
    for s in &sends {
        let name = s["name"].as_str().unwrap_or_default();
        if let Some(finding) = s["finding"].as_str() {
            text.push_str(&format!("  {finding}: {name}\n"));
        }
        if let Some(err) = s["err"].as_str() {
            text.push_str(&format!(
                "  .err of {name}, {} lines:\n",
                err.lines().count()
            ));
            for line in err.lines() {
                text.push_str(&format!("    | {line}\n"));
            }
        }
    }

    // **6: recorded, not judged.**
    text.push_str("recorded, not judged:\n");
    if !excluded.is_empty() {
        text.push_str(&format!(
            "  excluded by the scorer, in no scored file: {}\n",
            excluded.len()
        ));
    }
    let mut cards: BTreeMap<String, (Vec<f64>, bool)> = BTreeMap::new();
    for pass in &passes {
        for row in pass.values() {
            let entry = cards
                .entry(shown(row.get("card")))
                .or_insert((Vec::new(), true));
            match (tokens(row), row.get("wall_seconds").and_then(Value::as_f64)) {
                (Some(tokens), Some(seconds)) if seconds > 0.0 => entry.0.push(tokens / seconds),
                _ => entry.1 = false,
            }
        }
    }
    let reference = c
        .baseline_tokens_per_second
        .map_or_else(|| "not named".to_string(), |r| r.to_string());
    let mut rates = Map::new();
    for (card, (mut each, whole)) in cards {
        let rate = (whole && !each.is_empty()).then(|| {
            each.sort_by(f64::total_cmp);
            let middle = each.len() / 2;
            if each.len() % 2 == 1 {
                each[middle]
            } else {
                (each[middle - 1] + each[middle]) / 2.0
            }
        });
        rates.insert(card.clone(), json!(rate));
        text.push_str(&format!(
            "  tokens per second, card {card}, the median per reply: {} ({BASELINE} {reference})\n",
            rate.map_or_else(|| "not recorded".to_string(), |r| format!("{r:.1}"))
        ));
    }
    let mut identical = Vec::new();
    let mut same_code = Vec::new();
    for (index, pass) in passes.iter().enumerate() {
        if let Some(replies) = &baseline_replies {
            let same = pass
                .iter()
                .filter(|(task, row)| {
                    let theirs = replies.get(*task).and_then(|r| r.get("answer"));
                    theirs.is_some() && row.get("answer") == theirs
                })
                .count();
            identical.push(json!(same));
            text.push_str(&format!(
                "  replies byte-identical to {BASELINE}'s, pass {}: {same} of {}\n",
                index + 1,
                pass.len()
            ));
        }
        let scored = &scored_passes[index];
        let same = scored
            .iter()
            .filter(|(task, row)| {
                let theirs = baseline.get(*task).and_then(|r| r.code.as_ref());
                theirs.is_some() && row.code.as_ref() == theirs
            })
            .count();
        same_code.push(json!(same));
        text.push_str(&format!(
            "  code the scorer ran identical to {BASELINE}'s, pass {}: {same} of {}\n",
            index + 1,
            scored.len()
        ));
    }
    if baseline_replies.is_none() {
        text.push_str(&format!(
            "  replies byte-identical to {BASELINE}'s: not read, no {BASELINE} replies named\n"
        ));
    }
    if !missing.is_empty() || !counts.is_empty() {
        text.push_str(&format!("missing: {}\n", missing.len()));
        for m in &counts {
            text.push_str(&format!(
                "  pass {} holds {} tasks, the configuration names {}\n",
                m["pass"], m["holds"], m["named"]
            ));
        }
        for m in &missing {
            text.push_str(&format!(
                "  {} from {}\n",
                m["task"].as_str().unwrap_or_default(),
                m["from"].as_str().unwrap_or_default()
            ));
        }
    }

    let holds = fails.is_empty();
    let noted = cuts.len() + named;
    let verdict = format!(
        "configuration {}: the bar {}{}{}",
        c.name,
        if holds { "holds" } else { "fails" },
        if holds {
            String::new()
        } else {
            format!(" ({})", fails.join("; "))
        },
        if noted == 0 {
            String::new()
        } else {
            format!(
                ", with {} cuts and {named} send findings to read",
                cuts.len()
            )
        },
    );
    let json = json!({
        "name": c.name,
        "cap": c.cap,
        "holds": holds,
        "fails": fails,
        "verdict": verdict,
        "against_baseline": tests,
        "pass_differences": differences,
        "same_card": same_card,
        "cuts": cuts,
        "gate_closes": gates,
        "sends": sends,
        "missing": missing,
        "counts": counts,
        "excluded": excluded,
        "recorded": {
            "tokens_per_second": rates,
            "baseline_tokens_per_second": c.baseline_tokens_per_second,
            "byte_identical_to_baseline": baseline_replies.as_ref().map(|_| &identical),
            "code_identical_to_baseline": same_code,
        },
    });
    Ok(Judged {
        name: c.name.clone(),
        holds,
        json,
        text,
        verdict,
    })
}
