//! The cells of an experiment, compared task by task, per
//! `weaver-analysis-Spec` section 11 as of 2026-12-24, on the planning
//! seat's request of that date.
//!
//! **It reads scoring files and nothing else.** Each cell is one file of
//! JSON lines, one line for each task, as WeaverTrain's failure-text step
//! writes `statuses.jsonl` or as its scorer writes a scored line (section
//! 9). Each is opened read-only by path, and none is a trace: this reading
//! stands outside the drain of `stream.rs`, as `bar.rs` does.
//!
//! **It judges nothing.** No bar is approved for an experiment's cells, so
//! the reading is the table, each pair's counts with the exact test's p, and
//! each cell's rate with its interval. The exact test is the bar judge's own
//! function, [`crate::bar::exact`], so the two verbs cannot part on it.
//!
//! **No cell is named here.** Which cells an experiment has is the
//! operator's ruling, asked on 2026-12-24 and not made, so every name is the
//! caller's.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::bar::exact;
use crate::header::RecordRead;

/// The 0.975 quantile of the standard normal, to the sixteen digits an f64
/// holds: the z of a two-sided interval at 95 percent.
pub const Z_95: f64 = 1.959963984540054;

/// The one verdict that is a pass.
pub const PASS: &str = "pass";

/// The verdicts known whole, beside those known by what stands before a
/// `:`, [`NAMED`].
pub const WHOLE: [&str; 4] = [PASS, "fail", "timeout", "no_reply"];

/// The verdicts that name what happened after a `:`, as `error:NAME`,
/// `killed:SIGNAL` and `exit:CODE`.
pub const NAMED: [&str; 3] = ["error", "killed", "exit"];

/// **The Wilson score interval at 95 percent for `passed` of `tasks`**, per
/// section 11: with p the rate, n the count and z [`Z_95`], the centre is
/// (p + z^2/2n) / (1 + z^2/n) and the half width
/// z * sqrt(p(1-p)/n + z^2/4n^2) / (1 + z^2/n). It is computed in f64 and
/// written unrounded. **The end that is exact is written exact**: the low
/// end is 0 where no task passed and the high end 1 where every task did,
/// which the formula gives in exact arithmetic and f64 gives to within a
/// rounding. No count gives no interval.
pub fn wilson(passed: u64, tasks: u64) -> Option<(f64, f64)> {
    if tasks == 0 || passed > tasks {
        return None;
    }
    let n = tasks as f64;
    let p = passed as f64 / n;
    let z2 = Z_95 * Z_95;
    let under = 1.0 + z2 / n;
    let centre = (p + z2 / (2.0 * n)) / under;
    let half = Z_95 * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / under;
    let low = if passed == 0 {
        0.0
    } else {
        (centre - half).max(0.0)
    };
    let high = if passed == tasks {
        1.0
    } else {
        (centre + half).min(1.0)
    };
    Some((low, high))
}

/// The kind of a verdict this crate knows: the verdict itself, or what
/// stands before its `:` where something but space stands after it.
fn kind_of(verdict: &str) -> Option<&str> {
    if WHOLE.contains(&verdict) {
        return Some(verdict);
    }
    let (kind, named) = verdict.split_once(':')?;
    (NAMED.contains(&kind) && !named.trim().is_empty()).then_some(kind)
}

/// One task of a cell.
#[derive(Debug, Clone, PartialEq)]
struct Task {
    task: String,
    /// The verdict as the file spelled it.
    verdict: String,
    passed: bool,
}

/// One cell: a name the caller gave and the tasks its file holds, in the
/// file's order.
#[derive(Debug)]
pub struct Cell {
    pub name: String,
    /// The file as read: its sha256 and its length.
    pub record: RecordRead,
    tasks: Vec<Task>,
    at: HashMap<String, usize>,
    /// How many verdicts were read from each member.
    read: BTreeMap<&'static str, usize>,
    /// The tasks whose `status` is not their `first_status`.
    rerun_differs: Vec<String>,
}

impl Cell {
    fn get(&self, task: &str) -> Option<&Task> {
        self.at.get(task).map(|at| &self.tasks[*at])
    }

    /// Whether the two hold the same tasks, in whatever order.
    fn same_tasks(&self, other: &Self) -> bool {
        self.tasks.len() == other.tasks.len()
            && self
                .tasks
                .iter()
                .all(|task| other.at.contains_key(&task.task))
    }
}

/// **A line's verdict is its `first_status` where it holds one, and its
/// `status` where it holds none**, per section 11. The failure-text step
/// runs each task a second time, apart from the scoring: `first_status` is
/// the scoring's verdict and `status` that second run's. A scored line holds
/// `status` alone, and there it is the scoring's.
fn verdict_of(row: &serde_json::Map<String, Value>) -> Result<(&'static str, &str), String> {
    for member in ["first_status", "status"] {
        match row.get(member) {
            None => continue,
            Some(Value::String(verdict)) => return Ok((member, verdict)),
            Some(other) => return Err(format!("`{member}` is no string: {other}")),
        }
    }
    Err("the line carries no `first_status` and no `status`".to_string())
}

/// Read one cell's file. Each refusal names the file, and the line where one
/// is at fault.
pub fn read(name: &str, path: &Path) -> Result<Cell, String> {
    let shown = path.display();
    let bytes = std::fs::read(path).map_err(|error| format!("{shown}: {error}"))?;
    let record = RecordRead::of_bytes(&bytes);
    let text = String::from_utf8(bytes).map_err(|_| format!("{shown}: the file is not UTF-8"))?;
    let mut cell = Cell {
        name: name.to_string(),
        record,
        tasks: Vec::new(),
        at: HashMap::new(),
        read: BTreeMap::new(),
        rerun_differs: Vec::new(),
    };
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let at = || format!("{shown} line {}", index + 1);
        let value: Value =
            serde_json::from_str(line).map_err(|error| format!("{}: {error}", at()))?;
        let row = value
            .as_object()
            .ok_or_else(|| format!("{}: the line is no object", at()))?;
        // **A task is named by a string.** A number and a string of its
        // digits would otherwise be joined as one task across two cells.
        let task = match row.get("task_id") {
            Some(Value::String(task)) => task.clone(),
            Some(other) => return Err(format!("{}: `task_id` is no string: {other}", at())),
            None => return Err(format!("{}: the line carries no `task_id`", at())),
        };
        let (member, verdict) = verdict_of(row).map_err(|why| format!("{}: {why}", at()))?;
        // **A verdict of a spelling not known refuses.** It may be a pass
        // spelled another way, or a task that should stand apart, and to
        // count it as a fail would decide which.
        if kind_of(verdict).is_none() {
            return Err(format!(
                "{}: `{member}` {verdict:?} is no verdict this crate knows",
                at()
            ));
        }
        if member == "first_status" && row.get("status").is_some_and(|status| status != verdict) {
            cell.rerun_differs.push(task.clone());
        }
        *cell.read.entry(member).or_default() += 1;
        if cell.at.insert(task.clone(), cell.tasks.len()).is_some() {
            return Err(format!("{}: task {task} stands twice", at()));
        }
        cell.tasks.push(Task {
            task,
            passed: verdict == PASS,
            verdict: verdict.to_string(),
        });
    }
    // **A cell that holds no task refuses.** An empty file is what a scoring
    // step that did not run leaves, and read as a cell it would pair with
    // nothing and answer p = 1, which reads as no difference found.
    if cell.tasks.is_empty() {
        return Err(format!("{shown}: the cell {name} holds no task"));
    }
    Ok(cell)
}

/// The reading's first line: the cells in the order given, which is the
/// order of the header's `records` and of every task line's lists, and the
/// pairs tested.
#[derive(Debug, Serialize)]
pub struct Named {
    /// Always `cells`.
    pub line: &'static str,
    pub cells: Vec<String>,
    pub pairs: Vec<[String; 2]>,
}

/// One task of the table: its verdict in each cell, in the cells' order,
/// `null` where a cell lacks the task.
#[derive(Debug, Serialize)]
pub struct Row {
    /// Always `task`.
    pub line: &'static str,
    pub task: String,
    /// Each cell's verdict as its file spelled it.
    pub verdicts: Vec<Option<String>>,
    /// Whether each verdict is a pass.
    pub passed: Vec<Option<bool>>,
}

/// One pair, the first cell against the second, over the tasks both hold.
#[derive(Debug, Serialize)]
pub struct Pair {
    /// Always `pair`.
    pub line: &'static str,
    pub first: String,
    pub second: String,
    /// The tasks both cells hold: the four counts below sum to it.
    pub tasks: usize,
    pub both_pass: usize,
    pub both_fail: usize,
    /// Tasks that fail in the first cell and pass in the second.
    pub gained: usize,
    /// Tasks that pass in the first cell and fail in the second.
    pub lost: usize,
    /// The exact two-sided sign test on `gained` against `lost`, and `null`
    /// where the cells hold no task in common: no test was made, and a 1
    /// there would read as no difference found.
    pub p: Option<f64>,
    /// The p's base-10 logarithm, `null` where `p` is: a p below the least
    /// number an f64 holds is written `0.0`, and this still says its size.
    pub log10_p: Option<f64>,
    /// **The two cells' rates over the tasks both hold**, which are the tasks
    /// the test is over, and `null` where there are none. A cell's own line
    /// gives its rate over its own tasks.
    pub first_rate: Option<f64>,
    pub second_rate: Option<f64>,
    pub gains: Vec<String>,
    pub losses: Vec<String>,
    /// Tasks the first cell holds and the second lacks, which are in no
    /// count above.
    pub only_first: Vec<String>,
    pub only_second: Vec<String>,
}

/// One cell's own counts, over the tasks it holds.
#[derive(Debug, Serialize)]
pub struct Summary {
    /// Always `cell`.
    pub line: &'static str,
    pub cell: String,
    pub tasks: usize,
    pub passed: usize,
    pub rate: f64,
    /// The Wilson interval at 95 percent: its low end and its high end.
    pub wilson_95: [f64; 2],
    /// The verdicts by kind, `error:NAME` under `error`.
    pub verdicts: BTreeMap<String, usize>,
    /// How many verdicts were read from `first_status` and how many from
    /// `status`.
    pub read: BTreeMap<&'static str, usize>,
    /// The tasks whose `status` is not their `first_status`.
    pub rerun_differs: Vec<String>,
    /// The other cells whose tasks are not this cell's, by name. Absent
    /// where every cell holds the same tasks. Where it stands, this line's
    /// rate and that cell's are over different tasks: the pair's rates are
    /// the two to read beside each other.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tasks_differ_from: Vec<String>,
}

/// The reading whole.
#[derive(Debug)]
pub struct Compared {
    pub named: Named,
    pub rows: Vec<Row>,
    pub pairs: Vec<Pair>,
    pub cells: Vec<Summary>,
}

impl Compared {
    /// The reading's lines in the order they are written: the cells, the
    /// table, each pair and each cell.
    pub fn lines(&self) -> Vec<String> {
        fn line<T: Serialize>(value: &T) -> String {
            serde_json::to_string(value).expect("a line serializes")
        }
        let mut lines = vec![line(&self.named)];
        lines.extend(self.rows.iter().map(line));
        lines.extend(self.pairs.iter().map(line));
        lines.extend(self.cells.iter().map(line));
        lines
    }
}

/// The pairs a caller named, by the cells' places, or every pair of two
/// cells in the order given where it named none, the earlier cell first.
/// A pair that names a cell not given, one cell twice, or a pair already
/// named refuses.
pub fn pairs_of(
    cells: &[String],
    named: &[(String, String)],
) -> Result<Vec<(usize, usize)>, String> {
    if named.is_empty() {
        return Ok((0..cells.len())
            .flat_map(|first| (first + 1..cells.len()).map(move |second| (first, second)))
            .collect());
    }
    let place = |name: &String| {
        cells
            .iter()
            .position(|cell| cell == name)
            .ok_or_else(|| format!("--pair names the cell {name}, which is not given"))
    };
    let mut pairs = Vec::new();
    for (first, second) in named {
        let pair = (place(first)?, place(second)?);
        if pair.0 == pair.1 {
            return Err(format!("--pair names the cell {first} twice"));
        }
        if pairs.contains(&pair) {
            return Err(format!("--pair {first},{second} is given twice"));
        }
        pairs.push(pair);
    }
    Ok(pairs)
}

/// Compare the cells: the table, each pair by its places in `cells`, and
/// each cell's own counts. `named` says the caller named the pairs.
///
/// **Two cells that hold no task in common are not compared, and no reading
/// says they were.** The likely causes are a file of another benchmark and
/// task names spelled another way, and a p of 1 over no task would read as
/// no difference found, the reading an empty file's refusal stops:
///
/// - a pair the caller named refuses, since the caller asked that test and
///   it cannot be made;
/// - a pair taken because no pair was named carries a `null` p beside its
///   counts, since the caller did not ask it: cells of two benchmarks may
///   stand in one call, and the pairs within each are still tested;
/// - a reading in which no pair holds a task in common refuses, since it
///   would compare nothing.
pub fn compare(cells: &[Cell], pairs: &[(usize, usize)], named: bool) -> Result<Compared, String> {
    // **The table's order is the order each task first stands**, the cells
    // read as given: the first cell's file order, then the tasks only a later
    // cell holds, in its order. A sort by the task's name would put task 10
    // before task 2.
    let mut seen: HashMap<&str, ()> = HashMap::new();
    let mut order: Vec<&str> = Vec::new();
    for cell in cells {
        for task in &cell.tasks {
            if seen.insert(task.task.as_str(), ()).is_none() {
                order.push(task.task.as_str());
            }
        }
    }
    let rows = order
        .iter()
        .map(|task| Row {
            line: "task",
            task: (*task).to_string(),
            verdicts: cells
                .iter()
                .map(|cell| cell.get(task).map(|held| held.verdict.clone()))
                .collect(),
            passed: cells
                .iter()
                .map(|cell| cell.get(task).map(|held| held.passed))
                .collect(),
        })
        .collect();
    let paired: Vec<Pair> = pairs
        .iter()
        .map(|&(first, second)| pair(&order, &cells[first], &cells[second]))
        .collect();
    if named && let Some(apart) = paired.iter().find(|pair| pair.tasks == 0) {
        return Err(format!(
            "--pair {},{}: the two cells hold no task in common ({} tasks stand in the first \
             alone and {} in the second alone)",
            apart.first,
            apart.second,
            apart.only_first.len(),
            apart.only_second.len()
        ));
    }
    if paired.iter().all(|pair| pair.tasks == 0) {
        return Err(
            "no two of the cells hold a task in common, so no pair is compared".to_string(),
        );
    }
    let summaries = cells
        .iter()
        .map(|cell| {
            let passed = cell.tasks.iter().filter(|task| task.passed).count();
            let tasks = cell.tasks.len();
            let (low, high) =
                wilson(passed as u64, tasks as u64).expect("a cell holds a task, by `read`");
            let mut verdicts: BTreeMap<String, usize> = BTreeMap::new();
            for task in &cell.tasks {
                let kind = kind_of(&task.verdict).expect("a verdict known, by `read`");
                *verdicts.entry(kind.to_string()).or_default() += 1;
            }
            Summary {
                line: "cell",
                cell: cell.name.clone(),
                tasks,
                passed,
                rate: passed as f64 / tasks as f64,
                wilson_95: [low, high],
                verdicts,
                read: cell.read.clone(),
                rerun_differs: cell.rerun_differs.clone(),
                tasks_differ_from: cells
                    .iter()
                    .filter(|other| !cell.same_tasks(other))
                    .map(|other| other.name.clone())
                    .collect(),
            }
        })
        .collect();
    Ok(Compared {
        named: Named {
            line: "cells",
            cells: cells.iter().map(|cell| cell.name.clone()).collect(),
            pairs: pairs
                .iter()
                .map(|&(first, second)| [cells[first].name.clone(), cells[second].name.clone()])
                .collect(),
        },
        rows,
        pairs: paired,
        cells: summaries,
    })
}

/// **A pair is over the tasks both cells hold.** A task one of them lacks
/// cannot be paired, so it is named and stands in no count, as the bar judge
/// names a task it cannot pair (section 9). Nothing fails for it here, there
/// being no bar.
fn pair(order: &[&str], first: &Cell, second: &Cell) -> Pair {
    let mut pair = Pair {
        line: "pair",
        first: first.name.clone(),
        second: second.name.clone(),
        tasks: 0,
        both_pass: 0,
        both_fail: 0,
        gained: 0,
        lost: 0,
        p: None,
        log10_p: None,
        first_rate: None,
        second_rate: None,
        gains: Vec::new(),
        losses: Vec::new(),
        only_first: Vec::new(),
        only_second: Vec::new(),
    };
    for task in order {
        match (first.get(task), second.get(task)) {
            (Some(a), Some(b)) => {
                pair.tasks += 1;
                match (a.passed, b.passed) {
                    (true, true) => pair.both_pass += 1,
                    (false, false) => pair.both_fail += 1,
                    (false, true) => {
                        pair.gained += 1;
                        pair.gains.push((*task).to_string());
                    }
                    (true, false) => {
                        pair.lost += 1;
                        pair.losses.push((*task).to_string());
                    }
                }
            }
            (Some(_), None) => pair.only_first.push((*task).to_string()),
            (None, Some(_)) => pair.only_second.push((*task).to_string()),
            (None, None) => {}
        }
    }
    // **No p stands over no task.** Where the pair holds tasks and none is
    // discordant the exact test answers 1, which says the test found nothing
    // against the cells being alike and not that they are alike.
    if pair.tasks > 0 {
        let test = exact(pair.lost as u64, pair.gained as u64);
        pair.p = Some(test.p);
        pair.log10_p = Some(test.log10_p);
        let over = |passed: usize| Some(passed as f64 / pair.tasks as f64);
        pair.first_rate = over(pair.both_pass + pair.lost);
        pair.second_rate = over(pair.both_pass + pair.gained);
    }
    pair
}
