//! conforms: analysis-summary-reports-the-record-session
//! conforms: analysis-summary-reports-the-record-digest
//! conforms: analysis-summary-reports-the-prefix-length
//! conforms: analysis-summary-reports-the-run-and-its-conditions
//! conforms: analysis-preload-writes-to-standard-output
//! conforms: analysis-summary-reports-the-record-identity
//! conforms: analysis-dropped-members-are-named
//!
//! The invocation's composition root, and nothing else, per
//! `weaver-analysis-Spec` section 1: the verbs, each a subcommand that
//! the usage line names, each reading what its invocation names or gives on
//! standard input, and answering on standard output but where it is told a file
//! to write. It dials nothing: the preload's stream goes to standard output for
//! Weaver Web to carry, and no identity is minted, per Spec section 4.
//!
//! The signals summary carries recorded run conditions and an explicitly
//! named deposit, with absent members omitted and raw values spliced.

use weaver_analysis::refusal::{RECORD_IS_REPLAY, RECORD_OPEN, Refusal};
use weaver_analysis::{AnalystInputs, Gated};

/// The one line of a refused ask, and its status.
fn refuse(why: Refusal) -> std::process::ExitCode {
    eprintln!("{}", why.line());
    std::process::ExitCode::FAILURE
}

/// Every write to the standard output goes through here, the line form
/// adding the newline.
macro_rules! outln {
    ($($argument:tt)*) => { emit(format_args!($($argument)*), true) };
}
macro_rules! out {
    ($($argument:tt)*) => { emit(format_args!($($argument)*), false) };
}

/// **A reader that closed early ends this process quietly**, as a Unix
/// filter ends on SIGPIPE (#5): no panic and nothing on the standard error.
/// The Rust runtime ignores SIGPIPE, so a write to a closed pipe returns an
/// error instead of ending the process, and `println!` panics on that error.
/// The status is 141, the one a shell reports for a filter SIGPIPE ended
/// (128 and the signal's 13), because the output was not all delivered and
/// an exit of 0 would say it was. Any other write failure refuses, naming it.
fn emit(text: std::fmt::Arguments<'_>, newline: bool) {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    let written = stdout
        .write_fmt(text)
        .and_then(|()| {
            if newline {
                stdout.write_all(b"\n")
            } else {
                Ok(())
            }
        })
        .and_then(|()| stdout.flush());
    drop(stdout);
    match written {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(141),
        Err(error) => {
            refuse(format!("the standard output failed: {error}").into());
            std::process::exit(1);
        }
    }
}

/// **What the inputs held that the crate does not know, in one line on
/// standard error**, per `weaver-analysis-Spec` section 2 as of 2026-12-24.
/// It is the last thing a verb says and only a verb that wrote its reading
/// says it, a divergence included: a refusal read nothing for a caller to
/// act on, and its one typed line stays alone. A standard error that takes
/// no line loses this one and changes no status, the reading being written.
///
/// **The lines passed over are said just before it**, in a line of their own,
/// per the same section as of 2026-12-26, so what the inputs held is said in
/// one place and the `dropped` line stays the last.
fn say_held(inputs: &weaver_analysis::input::Inputs, names: &[weaver_analysis::dropped::Name]) {
    use std::io::Write;
    if let Some(line) = inputs.passed_over() {
        let _ = writeln!(std::io::stderr(), "{line}");
    }
    if let Some(line) = weaver_analysis::dropped::said(names) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }
}

fn main() -> std::process::ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.split_first().map(|(v, rest)| (v.as_str(), rest)) {
        Some(("derive", rest)) => run_derive(rest),
        Some(("preload", rest)) => run_preload(rest),
        Some(("read", [trace])) => run_read(trace),
        Some(("compare", rest)) => run_compare(rest),
        Some(("signals", rest)) => signals_arguments(rest),
        Some(("lens", rest)) => run_lens(rest),
        Some(("field", rest)) => run_field(rest),
        Some(("compare-runs", rest)) => run_compare_runs(rest),
        Some(("runs", records)) if !records.is_empty() => run_runs(records),
        Some(("acts", records)) if !records.is_empty() => run_acts(records),
        Some(("transcript", rest)) => run_transcript(rest),
        Some(("chat", rest)) => run_chat(rest),
        Some(("branch", rest)) => run_branch(rest),
        Some(("herobench", rest)) => run_herobench(rest),
        Some(("mark-kinds", [])) => run_mark_kinds(),
        Some(("mark", rest)) => run_mark(rest),
        Some(("marks", rest)) => run_marks(rest),
        Some(("replay-plan", rest)) => run_replay_plan(rest),
        Some(("replay-result", rest)) => run_replay_result(rest),
        Some(("bar", rest)) => run_bar(rest),
        Some(("failures", [text])) => run_failures(text),
        Some(("compare-cells", rest)) => run_compare_cells(rest),
        Some(("stages", rest)) => run_stages(rest),
        _ => refuse(Refusal::ask(
            "usage: weaver-analysis derive <trace> --as <session> --devices <n,..> \
             [--run <run>|--through <run>:<turn>] [--readout] [--field-depth <n>] [--surprisal] \
             | read <diagnostic-trace> | compare <capture> <capture> [--source <record>]... \
             | preload <trace>... - [--run <run>|--through <run>:<turn>] [--as <session>] \
             [--diagnostic|--over-save-point] \
             | signals <record> [spike-bar] [--deposit <path>] \
             | lens <capture> --lens <path> --weights <path> [--layers 2,6,..] \
             [--positions p,.. (a file defaults to a spread of eight)] [--topk 5] \
             [--min-top5 0.9] [--rms-epsilon 1e-6] \
             | field <record> --position <turn>:<position> [--run <run>] \
             | compare-runs <record> [<record>] [--runs <left>,<right>] \
             | runs <record>... | transcript <record>... [--run <run>] \
             | chat <record>... [--run <run>] [--turn <turn>] [--brief] [--text] [--unsure] \
             [--tool <name> [--begins <text>]] \
             | branch <record>... --run <run> [--brief] \
             | herobench <record>... --run <run> \
             | mark-kinds \
             | mark <record>... --run <run> --turn <turn> --as <mark> --by <name> \
             [--by-id <id>] [--note <text>] [--texts -] [--withdraw] \
             | marks <marks> [<record>...] [--run <run>] [--brief] \
             | replay-plan <marks> <record>... --as <session> --devices <n>[,<n>] \
             [--run <run> [--turn <turn>]] \
             | replay-result <replay> <record>... --run <run> --turn <turn> \
             | acts <record>... \
             | bar <manifest> [--json <path>] | failures <failure-text> \
             | compare-cells <cell>=<scores> <cell>=<scores>... [--pair <first>,<second>]... \
             | stages <record>... [--docs <query>] \
             (each <record> or <trace> a run's file from Weaver Web's store or a bare record)",
        )),
    }
}

/// Whether a verb that writes `out` would write over `input`: by path, by the
/// path resolved, and by the file itself, since a hard link to an input has a
/// path of its own and the input's device and inode. The crate is built for
/// Unix only (`is_fifo` below reads `FileTypeExt` with no fallback), so the
/// third check has no other branch.
fn same_file(input: &std::path::Path, out: &std::path::Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let resolved = |path: &std::path::Path| std::fs::canonicalize(path).ok();
    let file = |path: &std::path::Path| {
        std::fs::metadata(path)
            .ok()
            .map(|meta| (meta.dev(), meta.ino()))
    };
    let (written, same) = (resolved(out), file(out));
    input == out
        || (written.is_some() && resolved(input) == written)
        || (same.is_some() && file(input) == same)
}

/// **The bar judge**, per `weaver-analysis-Spec` section 9: the judgement's
/// text to the standard output and its JSON to the path `--json` names.
/// The status is 0 where the bar holds, 1 where it fails and 2 where the
/// verb refuses, so the scoring step tells a failed bar from an input it
/// could not read. The JSON is never written over a file the manifest names.
fn run_bar(rest: &[String]) -> std::process::ExitCode {
    let refused = |why: &str| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::from(2)
    };
    let (manifest, json) = match rest {
        [manifest] => (manifest, None),
        [manifest, flag, path] | [flag, path, manifest] if flag == "--json" => {
            (manifest, Some(std::path::Path::new(path)))
        }
        _ => return refused("usage: weaver-analysis bar <manifest> [--json <path>]"),
    };
    let manifest = std::path::Path::new(manifest);
    if let Some(out) = json {
        let inputs = match weaver_analysis::bar::inputs(manifest) {
            Ok(inputs) => inputs,
            Err(why) => return refused(&why),
        };
        if inputs.iter().any(|input| same_file(input, out)) {
            return refused(&format!(
                "--json {} names a file the manifest reads",
                out.display()
            ));
        }
    }
    let judgement = match weaver_analysis::bar::judge(manifest) {
        Ok(judgement) => judgement,
        Err(why) => return refused(&why),
    };
    out!("{}", judgement.text());
    if let Some(out) = json {
        let mut text = serde_json::to_string_pretty(&judgement.json()).expect("a value");
        text.push('\n');
        if let Err(error) = std::fs::write(out, text) {
            return refused(&format!("{}: {error}", out.display()));
        }
    }
    if judgement.holds() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

/// **The failure sort**, per `weaver-analysis-Spec` section 10 as of
/// 2026-12-24: one `task` line per failed task with its class and the row
/// that gave it, then one line per class, one per row and a total, on the
/// standard output, as `acts` writes its own counts after its lines. The
/// whole file is sorted before a line is written, so a refusal writes none
/// of the answer. The status is 0 where it answers and 1 where it refuses:
/// there is no verdict here for a status of its own, as `bar` has.
fn run_failures(text: &str) -> std::process::ExitCode {
    match weaver_analysis::failures::sort(std::path::Path::new(text)) {
        Ok(sorting) => {
            for line in sorting.lines() {
                outln!("{line}");
            }
            std::process::ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
            std::process::ExitCode::FAILURE
        }
    }
}

/// **The cells of an experiment, compared**, per `weaver-analysis-Spec`
/// section 11 as of 2026-12-24: JSON lines on the standard output, the cells
/// named first, then the table, each pair and each cell. Each cell is an
/// operand, its name before the first `=` and its file after it, and no name
/// is fixed here: the cells are the operator's to rule. An operand that begins
/// with `--` is a flag and never a cell, so a flag misspelled refuses. The status is 0 where
/// the reading is written and 1 where the verb refuses. It judges nothing, so
/// no status says a verdict. Cells that hold no task in common are not
/// compared: `cells::compare` says which of them refuse.
fn run_compare_cells(rest: &[String]) -> std::process::ExitCode {
    const USAGE: &str = "compare-cells takes <cell>=<scores> <cell>=<scores>... \
                         [--pair <first>,<second>]..., a cell's name holding no comma \
                         and not beginning with --";
    let refuse = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut names: Vec<String> = Vec::new();
    let mut paths: Vec<&str> = Vec::new();
    let mut named: Vec<(String, String)> = Vec::new();
    let mut arguments = rest.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--pair" => match arguments.next().and_then(|pair| pair.split_once(',')) {
                Some((first, second))
                    if !first.is_empty() && !second.is_empty() && !second.contains(',') =>
                {
                    named.push((first.to_string(), second.to_string()));
                }
                _ => return refuse(USAGE.into()),
            },
            other if other.starts_with("--") => return refuse(USAGE.into()),
            other => match other.split_once('=') {
                Some((name, path))
                    if !name.is_empty() && !name.contains(',') && !path.is_empty() =>
                {
                    if names.iter().any(|held| held == name) {
                        return refuse(format!("the cell {name} is given twice"));
                    }
                    names.push(name.to_string());
                    paths.push(path);
                }
                _ => return refuse(USAGE.into()),
            },
        }
    }
    if names.len() < 2 {
        return refuse(USAGE.into());
    }
    let pairs = match weaver_analysis::cells::pairs_of(&names, &named) {
        Ok(pairs) => pairs,
        Err(why) => return refuse(why),
    };
    let mut cells = Vec::new();
    for (name, path) in names.iter().zip(&paths) {
        match weaver_analysis::cells::read(name, std::path::Path::new(path)) {
            Ok(cell) => cells.push(cell),
            Err(why) => return refuse(why),
        }
    }
    let header = weaver_analysis::header::Header::new("compare-cells")
        .records(cells.iter().map(|cell| Some(cell.record.clone())).collect());
    let compared = match weaver_analysis::cells::compare(&cells, &pairs, !named.is_empty()) {
        Ok(compared) => compared,
        Err(why) => return refuse(why),
    };
    for (index, line) in compared.lines().iter().enumerate() {
        if index == 0 {
            outln!("{}", header.first(line));
        } else {
            outln!("{line}");
        }
    }
    std::process::ExitCode::SUCCESS
}

/// **A turn's stages toward a docs lookup**, per `weaver-analysis-Spec`
/// section 12 as of 2026-12-26: what the caller named first, then for each
/// run a line for each turn and the run's total. Seen is read from the
/// tool's own events. The docs search is the caller's to name, and where it
/// is not named Asked and Found have no member. A `false` is written only
/// where the record can say no, by the one rule of that section. A record
/// holding no run refuses, and so does one holding a replay.
fn run_stages(rest: &[String]) -> std::process::ExitCode {
    const USAGE: &str = "stages takes <record>... [--docs <query>]";
    let refuse = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut paths: Vec<&str> = Vec::new();
    let mut docs: Option<String> = None;
    let mut arguments = rest.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--docs" => match arguments.next() {
                Some(name) if docs.is_none() && !name.is_empty() => docs = Some(name.clone()),
                _ => return refuse(USAGE.into()),
            },
            other if other == "-" || !other.starts_with("--") => paths.push(other),
            _ => return refuse(USAGE.into()),
        }
    }
    if paths.is_empty() {
        return refuse(USAGE.into());
    }
    let mut stages = weaver_analysis::stages::Stages::new(weaver_analysis::stages::Asked { docs });
    let mut facts = weaver_analysis::header::Facts::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader: &mut stages,
    };
    let (drained, inputs) = weaver_analysis::input::drain(&paths, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        return refuse(why);
    }
    let runs = stages.runs();
    if runs.is_empty() {
        return refuse("the record holds no run".into());
    }
    // **A diagnostic record refuses**, per section 12: its vocabulary does
    // not name `loop.ask`, so a stage read from it would be a `false` of a
    // record that cannot hold the kind.
    if let Some(run) = stages.replay() {
        return refuse(format!(
            "the run {run} is a replay: a diagnostic record's vocabulary does not name \
             `loop.ask`, so no stage can be read from it"
        ));
    }
    let header = weaver_analysis::header::Header::new("stages")
        .inputs(&inputs)
        .runs(runs)
        .facts(&facts);
    let opening = serde_json::to_string(&stages.opening()).expect("an opening serializes");
    outln!("{}", header.first(&opening));
    // **A run read from a run's file that is not clean is said so on its
    // total, and is not whole**, per section 5's rule for `runs`: the counts
    // are of the lines the copy holds, and a line it lost may have been an
    // ask.
    let unvouched = inputs.unvouched();
    // **No verdict joins a turn today**: Used and Flipped are the grader's,
    // and this is the one place its verdicts will be handed in.
    for mut run in stages.finish(&|_run, _turn| None) {
        if unvouched.contains(&run.total.run) {
            run.total.unvouched = Some(true);
            run.total.whole = false;
        }
        for turn in &run.turns {
            outln!(
                "{}",
                serde_json::to_string(turn).expect("a turn serializes")
            );
        }
        outln!(
            "{}",
            serde_json::to_string(&run.total).expect("a total serializes")
        );
    }
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// The inputs a verb read whole, as the header names them: each by the bytes
/// as read, and by what its envelope showed.
fn wholes_read(wholes: &[weaver_analysis::input::Whole]) -> weaver_analysis::input::Inputs {
    weaver_analysis::input::Inputs {
        entries: wholes.iter().map(|whole| whole.entry.clone()).collect(),
        records: wholes
            .iter()
            .map(|whole| Some(whole.record.clone()))
            .collect(),
    }
}

fn run_derive(rest: &[String]) -> std::process::ExitCode {
    let mut trace = None;
    let mut inputs = AnalystInputs {
        destination: String::new(),
        devices: Vec::new(),
        readout: false,
        field_depth: None,
        surprisal: false,
    };
    let mut out: Option<String> = None;
    let mut cut: Option<(String, Option<u64>)> = None;
    let refused = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut it = rest.iter();
    while let Some(argument) = it.next() {
        match argument.as_str() {
            // **A numeric token that does not parse refuses naming it**,
            // never a silent discard: a device list that dropped a
            // malformed entry, or a field depth that quietly became no
            // election, would run a diagnostic the analyst did not ask
            // for.
            "--devices" => {
                let Some(value) = it.next() else {
                    return refused("--devices takes a value".to_string());
                };
                match devices_of(value) {
                    Ok(devices) => inputs.devices = devices,
                    Err(why) => return refused(why),
                }
            }
            "--as" => {
                let Some(value) = it.next().filter(|v| !v.starts_with("--")) else {
                    return refused("--as takes a destination".to_string());
                };
                inputs.destination = value.clone();
            }
            // **A retired sink argument refuses by name, wherever it
            // stands.** The declaration carries no `trace-sink` table
            // (WeaverAgent act S), and a caller still naming one is told so
            // rather than having its token taken for the trace or its path
            // dropped without a word.
            retired @ ("--sink" | "--sink-kind") => {
                return refused(format!(
                    "{retired} is retired: the declaration carries no trace-sink table, the trace streaming to Weaver Web"
                ));
            }
            option @ ("--through" | "--run") if cut.is_none() => match cut_of(option, it.next()) {
                Ok(picked) => cut = Some(picked),
                Err(why) => return refused(why),
            },
            "--through" | "--run" => return refused(ONE_CUT.to_string()),
            "--readout" => inputs.readout = true,
            "--surprisal" => inputs.surprisal = true,
            "--field-depth" => {
                let Some(value) = it.next() else {
                    return refused("--field-depth takes a value".to_string());
                };
                match value.parse() {
                    Ok(depth) => inputs.field_depth = Some(depth),
                    Err(_) => {
                        return refused(format!("--field-depth is not a depth: {value}"));
                    }
                }
            }
            "--out" => {
                let Some(value) = it.next().filter(|v| !v.starts_with("--")) else {
                    return refused("--out takes a path".to_string());
                };
                out = Some(value.clone());
            }
            other if trace.is_none() => trace = Some(other.to_string()),
            other => {
                eprintln!(
                    "{}",
                    serde_json::json!({"analysis_refusal": format!("unknown argument {other}")})
                );
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    let (Some(trace), false) = (trace, inputs.devices.is_empty()) else {
        eprintln!(
            "{}",
            serde_json::json!({"analysis_refusal": "derive takes <trace> and --devices"})
        );
        return std::process::ExitCode::FAILURE;
    };
    // **The declaration is not written over the record**, as of 2026-12-31, as
    // `bar` writes over none of its inputs. A shell may hand a file on as
    // standard input, and that is the record too.
    let read = if trace == "-" { "/dev/stdin" } else { &trace };
    if let Some(path) = &out
        && same_file(read.as_ref(), path.as_ref())
    {
        return refused(format!(
            "--out {path} is the record that derive reads, and it is not written over"
        ));
    }
    // **The record is drained and not held**: what is kept decides the cut and
    // the declaration as the whole of it would.
    let turn = cut
        .as_ref()
        .and_then(|(run, turn)| Some((run.as_str(), (*turn)?)));
    let mut gathered = weaver_analysis::declare::Gathered::through(turn);
    let drained = weaver_analysis::input::open_all(&[trace.as_str()])
        .and_then(|mut sources| drain_input(&trace, sources.remove(0), &mut gathered));
    let held = match drained {
        Ok(held) => held,
        Err(why) => return refused(why),
    };
    // **No run is read across a break, nor from a run's file without its
    // `end`**, per `weaver-analysis-Spec` section 5 as of 2026-12-21.
    if let Some(why) = held.refusal("derive", true) {
        return refused(why);
    }
    let mut events = gathered.events;
    // **A run that no replay goes back into is not declared for one**, as of
    // 2026-12-31, by the one check and the words of `preload --diagnostic`, which
    // refuses to feed it: a run that plays on from another, and one that may and
    // does not say so. With no cut it is asked of the one run: a record of
    // several refuses below, by what they do not share.
    let asked = match &cut {
        Some((run, _)) => Some(run.clone()),
        None => events.first().map(|first| first.envelope.run.clone()),
    };
    let alone = |run: &String| events.iter().all(|event| event.envelope.run == *run);
    if let Some(run) = asked.filter(|run| cut.is_some() || alone(run))
        && let Err(why) = weaver_analysis::lineage::can_go_back(&events, &run)
    {
        return refuse(why);
    }
    // **A cut declares one run, whole or as it stood at a turn**, per
    // `weaver-analysis-Spec` section 3 as of 2026-12-30, so a setting changed
    // after it does not refuse the derivation, nor another run beside it.
    if let Some((run, turn)) = &cut {
        let prefix = match turn {
            Some(turn) => weaver_analysis::cut_through(&events, run, *turn),
            None => weaver_analysis::cut_run(&events, run),
        };
        match prefix.map(<[_]>::len) {
            Ok(held) => events.truncate(held),
            Err(why) => return refused(why.to_string()),
        }
        events.retain(|event| event.envelope.run == *run);
    }
    let dropped = held.dropped().names();
    match weaver_analysis::derive(&events, &inputs) {
        Ok(declaration) => match out {
            Some(path) => match std::fs::write(&path, declaration) {
                Ok(()) => {
                    say_held(&held, &dropped);
                    std::process::ExitCode::SUCCESS
                }
                Err(_) => {
                    eprintln!(
                        "{}",
                        serde_json::json!({"analysis_refusal": "the declaration does not write"})
                    );
                    std::process::ExitCode::FAILURE
                }
            },
            None => {
                out!("{declaration}");
                say_held(&held, &dropped);
                std::process::ExitCode::SUCCESS
            }
        },
        Err(refusal) => {
            eprintln!(
                "{}",
                serde_json::json!({"derive_refusal": format!("{refusal:?}")})
            );
            std::process::ExitCode::FAILURE
        }
    }
}

/// The bytes of record that a `preload` holds at once, 256 MiB: it needs about
/// two and a half times as much memory, and no real run of an agent comes near.
const PRELOAD_BOUND: u64 = 256 << 20;

const ONE_CUT: &str = "one cut is taken: --run <run>, or --through <run>:<turn>, which names \
                       its run itself";

/// The cut an option names: a whole run, or `<run>:<turn>`.
fn cut_of(option: &str, value: Option<&String>) -> Result<(String, Option<u64>), String> {
    if option == "--run" {
        let run = value.filter(|run| !run.is_empty() && !run.starts_with("--"));
        let run = run.ok_or("--run takes <run>")?;
        return Ok((run.clone(), None));
    }
    let cut = value.ok_or("--through takes <run>:<turn>")?;
    let (run, turn) = cut
        .rsplit_once(':')
        .ok_or_else(|| format!("the cut is <run>:<turn>, and {cut:?} carries no colon"))?;
    let turn = turn
        .parse()
        .map_err(|_| format!("the cut's turn {turn:?} is not a number"))?;
    Ok((run.to_string(), Some(turn)))
}

/// The devices a caller names, a comma between two.
fn devices_of(value: &str) -> Result<Vec<u32>, String> {
    let device = |token: &str| {
        token
            .parse()
            .map_err(|_| format!("--devices holds a token that is not a device ordinal: {token}"))
    };
    value.split(',').map(device).collect()
}

/// The preload, per `weaver-analysis-Spec` section 4: `preload <trace> -
/// [--run <run>|--through <run>:<turn>] [--as <session>] [--diagnostic]`,
/// the stream on standard output and the report on standard error, the cut
/// projecting the record through the named run or turn and the rename landing it under
/// another session name, both refusing before anything is written.
fn run_preload(rest: &[String]) -> std::process::ExitCode {
    // **Every refusal here has its `reason`**, as `weaver-analysis-web-contract`
    // section 2.7 says as of 2026-12-31: a page starts this verb to play on.
    let usage = |why: String| refuse(Refusal::ask(why));
    let mut positionals: Vec<&str> = Vec::new();
    let [mut diagnostic, mut over_save_point] = [false; 2];
    let mut cut: Option<(String, Option<u64>)> = None;
    let mut as_session: Option<String> = None;
    let mut it = rest.iter();
    while let Some(argument) = it.next() {
        match argument.as_str() {
            "--diagnostic" if !diagnostic => diagnostic = true,
            "--over-save-point" if !over_save_point => over_save_point = true,
            option @ ("--through" | "--run") if cut.is_none() => match cut_of(option, it.next()) {
                Ok(picked) => cut = Some(picked),
                Err(why) => return usage(why),
            },
            "--through" | "--run" => return usage(ONE_CUT.to_string()),
            "--as" if as_session.is_none() => {
                let Some(name) = it.next().filter(|name| !name.starts_with("--")) else {
                    return usage("--as takes <session>".to_string());
                };
                as_session = Some(name.clone());
            }
            other if other.starts_with("--") => {
                return usage(format!("unknown or repeated preload option {other}"));
            }
            other => positionals.push(other),
        }
    }
    // **The stream goes to standard output and nowhere else**, per
    // `weaver-analysis-Spec` section 4 as of 2026-12-03: Weaver Web starts
    // this program and carries what it writes, and the crate dials nothing.
    // **The last operand is the output and every one before it an input**,
    // per `weaver-analysis-Spec` section 1 as of 2026-12-21: a session's runs
    // lie in several run files, read in feed order as one record.
    let (Some((&"-", traces)), false) = (positionals.split_last(), positionals.len() < 2) else {
        return usage(
            "preload takes <trace>... - [--run <run>|--through <run>:<turn>] [--as <session>] [--diagnostic|--over-save-point], and writes its stream to standard output".to_string(),
        );
    };
    // **A play-on's stream keeps the run's own session**, by which the agent's
    // state is found, so it takes no other name; and it ends at a turn.
    let over_at = match (&cut, over_save_point) {
        (_, false) => None,
        (Some((run, Some(turn))), true) if !diagnostic && as_session.is_none() => {
            Some((run.as_str(), *turn))
        }
        _ => {
            return refuse(Refusal::ask(
                "--over-save-point takes --through <run>:<turn>, and neither --as nor --diagnostic",
            ));
        }
    };
    // **The lines are counted below, beside the projection**, and so not as
    // they are read: what a preload dropped of a line is what its distillate
    // did not carry.
    let mut wholes = match weaver_analysis::input::read_all_uncounted(traces, PRELOAD_BOUND) {
        Ok(wholes) => wholes,
        Err(why) => return refuse(why),
    };
    // **No run is read across a break, nor from a run's file without its
    // `end`**, per `weaver-analysis-Spec` section 5 as of 2026-12-21. The
    // missing `end` is asked for below, where the events say which run is over.
    if let Some(why) =
        weaver_analysis::input::refusal(wholes.iter().map(|whole| &whole.entry), "preload", false)
    {
        return refuse(why.into());
    }
    let feeds: Vec<weaver_analysis::input::FeedsEntry> = wholes
        .iter()
        .map(|whole| whole.entry.feeds_entry())
        .collect();
    // **The inputs are one record, in the order given**, and each input's
    // lines are its own, per `weaver-analysis-Spec` section 1 as of
    // 2026-12-21: a bare record whose last line has no newline ends that line
    // at its input's end.
    let mut events = Vec::new();
    // For each input, which of its lines are events of the record.
    let mut marks = Vec::new();
    for whole in &mut wholes {
        let (own, marked) = whole.events();
        events.extend(own);
        marks.push(marked);
    }
    // **A crashed run's file may lack its `end`**, as of 2026-12-29: a later
    // `load` that names the run proves it over, by what it took of it or by the
    // `reset` it recorded. A replay asks for the `end`.
    let over = |run: &String| {
        weaver_analysis::lineage::is_over(&events, run)
            || weaver_analysis::lineage::is_reset(&events, run)
    };
    for entry in wholes.iter().map(|whole| &whole.entry) {
        if !diagnostic && !entry.runs.is_empty() && entry.runs.iter().all(over) {
            continue;
        }
        let Some(mut why) = entry.refusal("preload", true) else {
            continue;
        };
        // **The run that a later `reset` names and no input holds is said**, as
        // of 2026-12-30: its file may be the one that proves this run over.
        let not_held = entry
            .runs
            .iter()
            .filter(|run| !diagnostic && !over(run))
            .find_map(|run| weaver_analysis::lineage::not_held_after(&events, run));
        if let Some((by, prior)) = not_held {
            why += &format!(
                ". The `load` of run {by:?} names run {prior:?} in its `reset`, and no input \
                 holds that run: where this input's run is over, the file of run {prior:?} may \
                 say so, given between the two"
            );
        }
        return refuse(Refusal::of(RECORD_OPEN, why));
    }
    let inputs = wholes_read(&wholes);
    // **A record whose events hold no `session` is refused for that**, per
    // `weaver-analysis-Spec` section 2 as of 2026-12-24, and not as holding
    // no event: the inputs are of a form, so they hold events, and this
    // verb's reader passed each over. The refusal says how many.
    if events.is_empty() {
        let mut held = weaver_analysis::dropped::Dropped::asking_session();
        let lines = wholes.iter().flat_map(|whole| whole.text.lines());
        lines.for_each(|line| held.line(line));
        if let Some(why) = held.none_read("preload") {
            return refuse(Refusal::record(why));
        }
    }
    let (plan, under) = if let Some((run, turn)) = over_at {
        match weaver_analysis::over::over(&events, run, turn) {
            Ok((plan, under)) => (plan, Some(under)),
            Err(why) => return refuse(why),
        }
    } else {
        match weaver_analysis::selection::preflight(
            &events,
            diagnostic,
            as_session.as_deref(),
            cut.as_ref().map(|(run, turn)| (run.as_str(), *turn)),
        ) {
            Ok(plan) => (plan, None),
            Err(why) => return refuse(why),
        }
    };
    let projection = weaver_analysis::project::project_beside(
        &events,
        plan.events.iter().copied(),
        Some(plan.destination),
        &plan.election,
        plan.mode,
    );
    let distillates = &projection.distillates;
    let mut told = weaver_analysis::preload::Told::new(std::io::stdout().lock());
    let outcome = (|| {
        let mut sender =
            weaver_analysis::preload::open_with(&mut told, plan.destination, &plan.election)?;
        for distillate in distillates {
            sender.send(distillate)?;
        }
        sender.seal()
    })();
    match outcome {
        // **The report goes to standard error**, after the seal: standard
        // output carries the stream and nothing else, so the bytes Weaver Web
        // carries are exactly the opener, the distillates and the seal, and
        // the report of what crossed still reaches whoever started the run.
        Ok(()) => {
            let mut report = serde_json::json!({
                    "preloaded": distillates.len(),
                    "session": plan.destination,
                    "source_session": plan.source,
                    "destination_session": plan.destination,
                    "mode": match plan.mode {
                        weaver_analysis::selection::Mode::Diagnostic => "diagnostic",
                        weaver_analysis::selection::Mode::Recorded => "recorded",
                        weaver_analysis::selection::Mode::OverSavePoint => "over_save_point",
                    },
                    "election": plan.election,
                    "sealed": true,
                    "bytes": told.bytes,
                    "sha256": told.sha256(),
                    "feeds": feeds,
            });
            if let Some(under) = under {
                report["over"] = serde_json::json!(under);
                if let Some((run, turn)) = over_at {
                    report["change"] =
                        serde_json::json!(weaver_analysis::over::change(&events, run, turn));
                }
            }
            let lost = lost_in(&events, &plan);
            if !lost.is_empty() {
                report["state_lost"] = lost.into();
            }
            let left = left_out(&events, &plan, &wholes);
            for (member, lines) in [
                ("turns_lost", left.lost),
                ("runs_open", left.open),
                ("runs_played_on", left.played_on),
            ] {
                if !lines.is_empty() {
                    report[member] = lines.into();
                }
            }
            eprintln!("{report}");
            // **Each line is counted beside what its own event carried**, per
            // `weaver-analysis-Spec` section 2 as of 2026-12-24: a line that
            // is no event of the record's parse, and an event the plan or the
            // projection left out, carried nothing.
            //
            // **Each input is counted by itself, to its own bounds, and the
            // counts are joined in the order given**, by the same section,
            // as the inputs of every other verb are (`input.rs`): until
            // 2026-12-24 one count took every input's lines, so a key past a
            // later input's own bound kept the name an earlier input gave it,
            // and `preload` named of two inputs what `runs` did not. **The
            // events are numbered over the inputs as one record**, which is
            // how the projection read them, so `event` runs on from one
            // input to the next.
            let mut dropped = weaver_analysis::dropped::Dropped::default();
            let mut event = 0;
            for (whole, marks) in wholes.iter().zip(&marks) {
                let mut own = weaver_analysis::dropped::Dropped::asking_session();
                for (line, marked) in whole.text.lines().zip(marks) {
                    let crossed = marked.then(|| {
                        event += 1;
                        projection.carried(event - 1)
                    });
                    own.line_past(line, crossed.flatten());
                }
                dropped.take(own);
            }
            say_held(&inputs, &dropped.names());
            std::process::ExitCode::SUCCESS
        }
        // A reader that closed early ends this verb as it ends every verb.
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(141),
        Err(error) => refuse(format!("the preload died: {error}").into()),
    }
}

/// One opened input of `derive`, `read` or `compare`, drained to its end.
fn drain_input(
    path: &str,
    source: Box<dyn std::io::BufRead>,
    reader: &mut dyn weaver_analysis::Reader,
) -> Result<weaver_analysis::input::Inputs, String> {
    match weaver_analysis::input::drain_opened(&[path], vec![source], reader) {
        (weaver_analysis::Drained::Refused(why), _) => Err(why),
        (_, inputs) => Ok(inputs),
    }
}

fn run_read(trace: &str) -> std::process::ExitCode {
    // **The record is drained and not held**: the gate keeps its brackets and
    // the facts one entry per run.
    let mut facts = weaver_analysis::header::Facts::default();
    let mut gate = weaver_analysis::reading::Gate::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader: &mut gate,
    };
    let drained = weaver_analysis::input::open_all(&[trace])
        .and_then(|mut sources| drain_input(trace, sources.remove(0), &mut both));
    let inputs = match drained {
        Ok(inputs) => inputs,
        Err(why) => {
            eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
            return std::process::ExitCode::FAILURE;
        }
    };
    // **No run is read across a break, nor from a run's file without its
    // `end`**, per `weaver-analysis-Spec` section 5 as of 2026-12-21.
    if let Some(why) = inputs.refusal("read", true) {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        return std::process::ExitCode::FAILURE;
    }
    match gate.gated() {
        Gated::Produces { passes } => {
            let header = weaver_analysis::header::Header::new("read")
                .inputs(&inputs)
                .runs(passes.iter().map(|p| p.run.clone()).collect())
                .facts(&facts);
            for (index, pass) in passes.iter().enumerate() {
                let line = serde_json::json!({
                        "run": pass.run,
                        "reader_elected": pass.reader_elected,
                        "outcome": match &pass.outcome {
                            Some(weaver_analysis::Outcome::Certified) => "certified".to_string(),
                            Some(weaver_analysis::Outcome::Diverged { detail }) =>
                                format!("diverged {detail}"),
                            Some(weaver_analysis::Outcome::Abandoned { detail }) =>
                                format!("abandoned {detail}"),
                            // Unreachable by the gate's own filter, kept
                            // total for the enum.
                            None => "not ended".to_string(),
                        },
                })
                .to_string();
                if index == 0 {
                    outln!("{}", header.first(&line));
                } else {
                    outln!("{line}");
                }
            }
            say_held(&inputs, &inputs.dropped().names());
            std::process::ExitCode::SUCCESS
        }
        Gated::Nothing { why } => {
            eprintln!("{}", serde_json::json!({"nothing_produced": why}));
            std::process::ExitCode::FAILURE
        }
    }
}

/// The bytes of columns that `compare` holds at once, 2 GiB. The largest real
/// capture met, a file of 3.6 GB, has about half of it.
const COLUMNS_BOUND: usize = 2 << 30;

const COMPARE: &str = "compare takes <capture> <capture> [--source <record>]..., one source for \
     both captures or one for each in their order, and only a capture may be standard input";

/// Two captures differenced, per `weaver-analysis-Spec` section 5: this is
/// certification step 3's own check performed where both records are held,
/// and what it licenses is the discard.
///
/// **What composed a capture is read from the run it replayed**, as of
/// 2026-12-31 (`source.rs`): a replay's record holds no `load`.
fn run_compare(rest: &[String]) -> std::process::ExitCode {
    // **Neither record is held whole, and of the two captures the left's
    // columns alone**: each of the right's is judged as it lands. The header's
    // facts run over the left and then the right.
    use weaver_analysis::capture::Gathering;
    use weaver_analysis::source::{Replayed, SOURCE_NOT_GIVEN};
    use weaver_analysis::stream::Beside;
    let mut facts = weaver_analysis::header::Facts::default();
    let mut inputs = weaver_analysis::input::Inputs::default();
    let mut paths: Vec<&str> = Vec::new();
    let mut given: Vec<&str> = Vec::new();
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        match argument {
            "--source" => match arguments.next() {
                Some(path) if !path.starts_with('-') => given.push(path),
                _ => return refuse(Refusal::ask(COMPARE)),
            },
            option if option.starts_with("--") => return refuse(Refusal::ask(COMPARE)),
            path => paths.push(path),
        }
    }
    let (&[left, right], true) = (paths.as_slice(), given.len() < 3) else {
        return refuse(Refusal::ask(COMPARE));
    };
    paths.extend(&given);
    let mut gather = |path, source, gathering: &mut Gathering<'_>, replayed: &mut Replayed| {
        let mut beside = Beside {
            reader: &mut *gathering,
            gathers: replayed,
        };
        let mut both = weaver_analysis::header::Both {
            facts: &mut facts,
            reader: &mut beside,
        };
        let drained = drain_input(path, source, &mut both);
        let one = drained.map_err(|why| gathering.past().unwrap_or(Refusal::record(why)))?;
        inputs.entries.extend(one.entries);
        inputs.records.extend(one.records);
        Ok(())
    };
    let mut sources = match weaver_analysis::input::open_all(&paths) {
        Ok(sources) => sources.into_iter(),
        Err(why) => return refuse(Refusal::record(why)),
    };
    let mut next = || sources.next().expect("a source for each path");
    let mut replayed = [(); 2].map(|()| Replayed::read(!given.is_empty()));
    let mut held = Gathering::within(COLUMNS_BOUND);
    if let Err(refusal) = gather(left, next(), &mut held, &mut replayed[0]) {
        return refuse(refusal);
    }
    let left = held.capture();
    let mut beside = Gathering::beside(&left);
    if let Err(refusal) = gather(right, next(), &mut beside, &mut replayed[1]) {
        return refuse(refusal);
    }
    let right = beside.capture();
    // **A source is read by what its capture names**, so after both. One given
    // for the two captures is read once.
    let mut runs = Vec::new();
    if !given.is_empty() {
        for (side, own) in ["left", "right"].into_iter().zip(&replayed) {
            match own.source(side) {
                Ok(run) => runs.push(run),
                Err(refusal) => return refuse(refusal),
            }
        }
    }
    if let [of_left, of_right] = runs.as_mut_slice() {
        let mut read = |path, reader: &mut dyn weaver_analysis::Reader| {
            let one = drain_input(path, next(), reader)?;
            inputs.entries.extend(one.entries);
            inputs.records.extend(one.records);
            Ok::<_, String>(())
        };
        let done = match given.as_slice() {
            [first, second] => read(first, of_left).and_then(|()| read(second, of_right)),
            _ => {
                let mut both = Beside {
                    reader: of_left,
                    gathers: of_right,
                };
                read(given[0], &mut both)
            }
        };
        if let Err(why) = done {
            return refuse(Refusal::record(why));
        }
    }
    // **No run is read across a break, nor from a run's file without its
    // `end`**, per `weaver-analysis-Spec` section 5 as of 2026-12-21.
    if let Some(why) = inputs.refusal("compare", true) {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        return std::process::ExitCode::FAILURE;
    }
    // **Nor over a line it did not read**, per section 2 as of 2026-12-26.
    if let Some(why) = inputs.unread_refusal() {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        return std::process::ExitCode::FAILURE;
    }
    if given.is_empty() {
        for ((side, own), capture) in ["left", "right"]
            .into_iter()
            .zip(&replayed)
            .zip([&left, &right])
        {
            if !capture.loaded && own.names_its_source() {
                let why = format!(
                    "the {side} capture is a replay's and holds no `load`, so what composed its \
                     run is not known: give the record of the run it replayed after --source"
                );
                return refuse(Refusal::of(SOURCE_NOT_GIVEN, why));
            }
        }
    }
    // **What composed each side**: its source's `load`, or its own where no
    // source was given.
    let (mut named, mut of_sources) = (Vec::new(), Vec::new());
    for ((side, own), run) in ["left", "right"].into_iter().zip(replayed).zip(runs) {
        named.push(run.named());
        match run.tied(side, own) {
            Ok(loaded) => of_sources.push(loaded),
            Err(refusal) => return refuse(refusal),
        }
    }
    let loaded = match of_sources.as_slice() {
        [of_left, of_right] => [of_left, of_right],
        _ => [&left, &right],
    };
    let header = weaver_analysis::header::Header::new("compare")
        .inputs(&inputs)
        .facts(&facts);
    // **A verdict over one loop file kept at two paths says so**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-24: `loop_file`, absent
    // where the two records name one path or no loop file.
    let loop_file = weaver_analysis::capture::loop_file(loaded[0], loaded[1]);
    // **So does one over a laid loop kept at two paths**, as of the same
    // date: `laid_loop_files`, absent where no laid loop is.
    let laid_files = weaver_analysis::capture::laid_loop_files(&loaded[0].laid, &loaded[1].laid);
    let said = |mut verdict: serde_json::Value| {
        if let (Some(object), Some(member)) = (verdict.as_object_mut(), loop_file.clone()) {
            object.insert("loop_file".into(), member);
        }
        if let (Some(object), Some(member)) = (verdict.as_object_mut(), laid_files.clone()) {
            object.insert("laid_loop_files".into(), member);
        }
        if let (Some(object), [left, right]) = (verdict.as_object_mut(), named.as_slice()) {
            object.insert(
                "sources".into(),
                serde_json::json!({"left": left, "right": right}),
            );
        }
        verdict
    };
    match weaver_analysis::capture::compare_from(&left, &right, loaded) {
        weaver_analysis::Comparison::Identical { positions, values } => {
            let verdict = said(serde_json::json!({
                "verdict": "identical", "positions": positions, "values": values,
            }));
            outln!("{}", header.first(&verdict.to_string()));
            say_held(&inputs, &inputs.dropped().names());
            std::process::ExitCode::SUCCESS
        }
        weaver_analysis::Comparison::Diverged {
            turn,
            position,
            layer,
            left,
            right,
        } => {
            let verdict = said(serde_json::json!({
                "verdict": "diverged", "turn": turn, "position": position,
                "layer": layer, "left": left, "right": right,
            }));
            outln!("{}", header.first(&verdict.to_string()));
            say_held(&inputs, &inputs.dropped().names());
            std::process::ExitCode::FAILURE
        }
        weaver_analysis::Comparison::Incomparable { detail } => {
            eprintln!("{}", serde_json::json!({"incomparable": detail}));
            std::process::ExitCode::FAILURE
        }
    }
}

/// The runs a record holds, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-02: one JSON line per run, in the order each first landed. A
/// record holding no run refuses; anything else lists.
fn run_runs(records: &[String]) -> std::process::ExitCode {
    let refuse = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let paths: Vec<&str> = records.iter().map(String::as_str).collect();
    let mut inventory = weaver_analysis::inventory::Inventory::default();
    let mut facts = weaver_analysis::header::Facts::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader: &mut inventory,
    };
    let (drained, inputs) = weaver_analysis::input::drain(&paths, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        return refuse(why);
    }
    let mut entries = inventory.finish();
    if entries.is_empty() {
        return refuse("the record holds no run".into());
    }
    // **A run read from a run's file that is not clean is not whole**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-21: its digest would
    // vouch for lines the copy does not hold as sent.
    let unvouched = inputs.unvouched();
    for entry in &mut entries {
        if unvouched.contains(&entry.run) {
            entry.whole = false;
            entry.digest = None;
        }
    }
    let header = weaver_analysis::header::Header::new("runs")
        .inputs(&inputs)
        .runs(entries.iter().map(|e| e.run.clone()).collect())
        .facts(&facts);
    for (index, entry) in entries.iter().enumerate() {
        let line = serde_json::to_string(entry).expect("an entry serializes");
        if index == 0 {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    }
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// The admin acts a record carries, per `weaver-analysis-Spec` section 5 as
/// of 2026-12-12: one line per act in landing order, one summary per verb,
/// and a total last. A record holding no run refuses; a record whose runs
/// carry no act answers its total alone. **A record whose events hold no
/// `session` refuses for that**, per section 2 as of 2026-12-24: this
/// reader's envelope asks one, so it read none of them, and the record holds
/// a run all the same.
fn run_acts(records: &[String]) -> std::process::ExitCode {
    let refuse = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let paths: Vec<&str> = records.iter().map(String::as_str).collect();
    let mut acts = weaver_analysis::acts::Acts::default();
    let mut facts = weaver_analysis::header::Facts::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader: &mut acts,
    };
    let (drained, inputs) = weaver_analysis::input::drain(&paths, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        return refuse(why);
    }
    if acts.runs.is_empty() {
        let unread = inputs.dropped().none_read("acts");
        return refuse(unread.unwrap_or_else(|| "the record holds no run".into()));
    }
    let header = weaver_analysis::header::Header::new("acts")
        .inputs(&inputs)
        .runs(acts.runs.clone())
        .facts(&facts);
    let mut lines: Vec<String> = acts
        .acts()
        .iter()
        .map(|act| serde_json::to_string(act).expect("an act serializes"))
        .collect();
    lines.extend(
        acts.summaries()
            .iter()
            .map(|summary| serde_json::to_string(summary).expect("a summary serializes")),
    );
    lines.push(serde_json::to_string(&acts.total()).expect("a total serializes"));
    for (index, line) in lines.iter().enumerate() {
        if index == 0 {
            outln!("{}", header.first(line));
        } else {
            outln!("{line}");
        }
    }
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// One run's transcript, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-02: its turn boundaries, messages and generations in landing
/// order. `--run` names the run; without it the record must hold one run.
fn run_transcript(rest: &[String]) -> std::process::ExitCode {
    let refuse = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut paths: Vec<&str> = Vec::new();
    let mut asked: Option<String> = None;
    let mut arguments = rest.iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--run" if asked.is_none() => match arguments.next() {
                Some(run) => asked = Some(run.clone()),
                None => return refuse("transcript takes <record>... [--run <run>]".into()),
            },
            other if other == "-" || !other.starts_with("--") => paths.push(other),
            _ => return refuse("transcript takes <record>... [--run <run>]".into()),
        }
    }
    if paths.is_empty() {
        return refuse("transcript takes <record>... [--run <run>]".into());
    }
    let mut transcript = weaver_analysis::transcript::Transcript::new(asked.clone());
    let mut facts = weaver_analysis::header::Facts::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader: &mut transcript,
    };
    let (drained, inputs) = weaver_analysis::input::drain(&paths, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        return refuse(why);
    }
    transcript.finish();
    if let Some(second) = &transcript.second {
        return refuse(format!(
            "the record holds more than one run ({} and {second}): name one with --run, and `runs` lists them",
            transcript.run.as_deref().unwrap_or_default()
        ));
    }
    let Some(run) = transcript.run.clone() else {
        return refuse("the record holds no run".into());
    };
    if !transcript.seen {
        return refuse(format!("the record holds no run {run}"));
    }
    if transcript.lines.is_empty() {
        return refuse(format!("run {run} holds no turn, message or generation"));
    }
    let header = weaver_analysis::header::Header::new("transcript")
        .inputs(&inputs)
        .runs(vec![run])
        .facts(&facts);
    for (index, line) in transcript.lines.iter().enumerate() {
        let line = serde_json::to_string(line).expect("a line serializes");
        if index == 0 {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    }
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// The conversation of the records, as `chat`, `mark` and `marks` read it.
struct Conversation {
    lines: Vec<weaver_analysis::chat::Line>,
    runs: Vec<String>,
    inputs: weaver_analysis::input::Inputs,
    facts: weaver_analysis::header::Facts,
}

fn conversation(
    paths: &[&str],
    verb: &str,
    unsure_of: Option<(&str, &str)>,
) -> Result<Conversation, Refusal> {
    let mut chat = weaver_analysis::chat::Chat::default();
    chat.unsure_of = unsure_of.map(|(run, turn)| (run.to_owned(), turn.to_owned()));
    let sources = weaver_analysis::input::open_all(paths).map_err(Refusal::record)?;
    conversation_of(paths, sources, verb, chat, None)
}

/// [`conversation`] over inputs already opened, with what else gathers from
/// them in the same reading.
fn conversation_of(
    paths: &[&str],
    sources: Vec<Box<dyn std::io::BufRead + '_>>,
    verb: &str,
    mut chat: weaver_analysis::chat::Chat,
    gathers: Option<&mut dyn weaver_analysis::Reader>,
) -> Result<Conversation, Refusal> {
    let mut facts = weaver_analysis::header::Facts::default();
    let mut beside;
    let reader: &mut dyn weaver_analysis::Reader = match gathers {
        Some(gathers) => {
            beside = weaver_analysis::stream::Beside {
                reader: &mut chat,
                gathers,
            };
            &mut beside
        }
        None => &mut chat,
    };
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader,
    };
    let (drained, inputs) = weaver_analysis::input::drain_opened(paths, sources, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        return Err(Refusal::record(why));
    }
    if let Some(run) = &chat.replay {
        return Err(Refusal::of(
            RECORD_IS_REPLAY,
            format!(
                "run {run} is a replay, whose turns are another run's: {verb} reads the run it \
                 replayed"
            ),
        ));
    }
    let runs = chat.runs().to_vec();
    if runs.is_empty() {
        return Err(Refusal::record("the record holds no run"));
    }
    Ok(Conversation {
        lines: chat.finish(),
        runs,
        inputs,
        facts,
    })
}

/// **The marks there are**, per `weaver-analysis-Spec` section 14: one line for
/// each, so a page that draws the buttons holds no list of its own.
fn run_mark_kinds() -> std::process::ExitCode {
    let header = weaver_analysis::header::Header::new("mark-kinds");
    for (at, kind) in weaver_analysis::marks::kinds().iter().enumerate() {
        let mut line = serde_json::json!(kind);
        line["line"] = "mark_kind".into();
        let line = line.to_string();
        if at == 0 {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    }
    std::process::ExitCode::SUCCESS
}

const MARK: &str = "mark takes <record>... --run <run> --turn <turn> --as <mark> --by <name> \
                    [--by-id <id>] [--note <text>] [--texts -] [--withdraw]";

/// **One mark made**, per `weaver-analysis-Spec` section 14: its line to the
/// standard output, for the caller to add to a file of marks. Nothing here
/// writes a file, and the name is the caller's and never the machine's.
fn run_mark(rest: &[String]) -> std::process::ExitCode {
    use weaver_analysis::marks::{
        BY_BOUND, INPUT_BOUND, Mark, PERSON_ID, Says, Turns, Words, is_person_id, text_of, words,
    };
    let mut paths: Vec<&str> = Vec::new();
    let [
        mut run,
        mut turn,
        mut says,
        mut by,
        mut by_id,
        mut note,
        mut texts,
    ] = [const { None::<&str> }; 7];
    let mut withdrawn = false;
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        let place = match argument {
            "--run" => &mut run,
            "--turn" => &mut turn,
            "--as" => &mut says,
            "--by" => &mut by,
            "--by-id" => &mut by_id,
            "--note" => &mut note,
            "--texts" => &mut texts,
            "--withdraw" if !withdrawn => {
                withdrawn = true;
                continue;
            }
            other if other == "-" || !other.starts_with("--") => {
                paths.push(other);
                continue;
            }
            _ => return refuse(Refusal::ask(MARK)),
        };
        // **A name is whatever follows its option**, as of 2026-12-30: a
        // person chooses their own, and it may begin as an option does.
        let named = matches!(argument, "--by" | "--by-id");
        match (place.is_none(), arguments.next()) {
            // Any other word that begins an option is one, and no value left
            // out before it takes it.
            (true, Some(value)) if named || !value.starts_with("--") => *place = Some(value),
            _ => return refuse(Refusal::ask(MARK)),
        }
    }
    let (Some(run), Some(turn), Some(says), Some(by)) = (run, turn, says, by) else {
        return refuse(Refusal::ask(MARK));
    };
    if paths.is_empty() {
        return refuse(Refusal::ask(MARK));
    }
    let Some(mark) = Says::named(says) else {
        return refuse(Refusal::ask(format!(
            "{says} is no mark: a mark is {}",
            Says::NAMES
        )));
    };
    let by = by.trim();
    if by.is_empty() {
        return refuse(
            "a mark names who made it, and --by is empty"
                .to_owned()
                .into(),
        );
    }
    if by.len() > BY_BOUND {
        return refuse(
            format!(
                "--by is {} bytes, past the {BY_BOUND} that a name may be",
                by.len()
            )
            .into(),
        );
    }
    if by_id.is_some_and(|id| !is_person_id(id)) {
        return refuse(format!("--by-id is {PERSON_ID}").into());
    }
    let given = match texts {
        None => match note.map(|note| text_of("note", note)).transpose() {
            Ok(note) => Words {
                note: note.flatten(),
                ..Words::default()
            },
            Err(why) => return refuse(why.into()),
        },
        Some(value) if value != "-" => {
            return refuse(Refusal::ask(
                "--texts takes - alone, which is the standard input",
            ));
        }
        Some(_) if note.is_some() => {
            return refuse(Refusal::ask("--note is not given beside --texts"));
        }
        Some(_) if paths.contains(&"-") => {
            return refuse(Refusal::ask(
                "--texts - reads the standard input, so no record is -",
            ));
        }
        Some(_) => {
            use std::io::Read;
            // One byte past the bound says that it was passed.
            let mut input = Vec::new();
            let most = INPUT_BOUND as u64 + 1;
            if let Err(why) = std::io::stdin().take(most).read_to_end(&mut input) {
                return refuse(
                    format!("the standard input of --texts does not read: {why}").into(),
                );
            }
            match words(&input, mark, withdrawn) {
                Ok(given) => given,
                Err(why) => return refuse(why.into()),
            }
        }
    };
    let read = match conversation(&paths, "mark", None) {
        Ok(read) => read,
        Err(why) => return refuse(why),
    };
    let (session, sha) = match Turns::of(&read.lines).held(run, turn) {
        Ok((_, session, sha)) => (session, sha),
        Err(ground) => return refuse(ground.into()),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64);
    let line = Mark {
        session: session.map(str::to_owned),
        run: run.to_owned(),
        turn: turn.to_owned(),
        turn_sha256: sha.to_owned(),
        mark,
        withdrawn,
        note: given.note,
        right_answer: given.right_answer,
        look_for: given.look_for,
        by: by.to_owned(),
        by_id: by_id.map(str::to_owned),
        at_wall_ms: now,
    };
    outln!(
        "{}",
        serde_json::to_string(&line).expect("a mark serializes")
    );
    say_held(&read.inputs, &read.inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// **A file of marks held to the records**, per `weaver-analysis-Spec` section
/// 14: each mark with what became of it, one that stands beside its turn, and
/// a total. The status is 1 where a mark is refused. `--run` keeps to one
/// run's marks and passes the others over, and `--brief` leaves the turns out.
fn run_marks(rest: &[String]) -> std::process::ExitCode {
    use weaver_analysis::marks::{State, Turns, judge, read as read_marks};
    let usage = "marks takes <marks> [<record>...] [--run <run>] [--brief], and <marks> is a path";
    let mut files: Vec<&str> = Vec::new();
    let mut run = None::<&str>;
    let mut brief = false;
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        match argument {
            "--run" => match (run, arguments.next()) {
                (None, Some(value)) if !value.starts_with("--") => run = Some(value),
                _ => return refuse(Refusal::ask(usage)),
            },
            "--brief" if !brief => brief = true,
            other if other == "-" || !other.starts_with("--") => files.push(other),
            _ => return refuse(Refusal::ask(usage)),
        }
    }
    let (file, paths) = match files.split_first() {
        Some((file, paths)) if *file != "-" => (*file, paths),
        _ => return refuse(Refusal::ask(usage)),
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(why) => return refuse(format!("the marks {file} do not read: {why}").into()),
    };
    let mut marks = match read_marks(&text) {
        Ok(marks) => marks,
        Err(why) => return refuse(why),
    };
    // With no record the file is read alone, so a page can list the marks of
    // a conversation whose trace is gone.
    let read = match paths {
        [] => None,
        _ => match conversation(paths, "marks", None) {
            Ok(read) => Some(read),
            Err(why) => return refuse(why),
        },
    };
    let turns = read.as_ref().map(|read| Turns::of(&read.lines));
    let mut elsewhere = None;
    if let Some(run) = run {
        if let Some(Err(ground)) = turns.as_ref().map(|turns| turns.named(run, None)) {
            return refuse(ground.into());
        }
        elsewhere = Some(pass_over(&mut marks, run, None));
    }
    let mut judged = judge(&marks, turns.as_ref());
    if brief {
        judged.iter_mut().for_each(|mark| mark.exchange = None);
    }
    let count = |state: State| judged.iter().filter(|mark| mark.state == state).count();
    let refused = count(State::Refused);
    let mut total = serde_json::json!({
        "line": "total",
        "marks": judged.len(),
        "standing": count(State::Standing),
        "refused": refused,
        "replaced": count(State::Replaced),
        "withdrawn": count(State::Withdrawn),
        "file": weaver_analysis::header::RecordRead::of_bytes(text.as_bytes()),
    });
    if read.is_none() {
        total["unchecked"] = count(State::Unchecked).into();
    }
    if let Some(elsewhere) = elsewhere {
        total["elsewhere"] = elsewhere.into();
    }
    let mut header = weaver_analysis::header::Header::new("marks");
    if let Some(read) = &read {
        header = header
            .inputs(&read.inputs)
            .runs(run.map_or_else(|| read.runs.clone(), |run| vec![run.to_owned()]))
            .facts(&read.facts);
    }
    let lines = judged.iter().map(|mark| {
        let line = serde_json::to_string(mark).expect("a mark serializes");
        format!("{{\"line\":\"mark\",{}", &line[1..])
    });
    for (index, line) in lines.chain([total.to_string()]).enumerate() {
        if index == 0 {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    }
    if let Some(read) = &read {
        say_held(&read.inputs, &read.inputs.dropped().names());
    }
    if refused == 0 {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

/// The marks of one run, or of one turn of it, kept in their places, and how
/// many were passed over.
fn pass_over(
    marks: &mut Vec<(usize, weaver_analysis::marks::Mark, &str)>,
    run: &str,
    turn: Option<&str>,
) -> usize {
    let all = marks.len();
    marks.retain(|(_, mark, _)| mark.run == run && turn.is_none_or(|turn| mark.turn == turn));
    all - marks.len()
}

const REPLAY_RESULT: &str = "replay-result takes <replay> <record>... --run <run> --turn <turn>, \
                             and each of its files is a path";

/// **A replay's result beside the turn it replayed**, per
/// `weaver-analysis-Spec` section 17: one line, or a refusal where the two do
/// not belong together.
fn run_replay_result(rest: &[String]) -> std::process::ExitCode {
    use weaver_analysis::chat::Line;
    let mut files: Vec<&str> = Vec::new();
    let [mut run, mut turn] = [const { None::<&str> }; 2];
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        let place = match argument {
            "--run" => &mut run,
            "--turn" => &mut turn,
            other if other != "-" && !other.starts_with("--") => {
                files.push(other);
                continue;
            }
            _ => return refuse(Refusal::ask(REPLAY_RESULT)),
        };
        match (place.is_none(), arguments.next()) {
            (true, Some(value)) if !value.starts_with("--") => *place = Some(value),
            _ => return refuse(Refusal::ask(REPLAY_RESULT)),
        }
    }
    let (Some(run), Some(turn), true) = (run, turn, files.len() > 1) else {
        return refuse(Refusal::ask(REPLAY_RESULT));
    };
    // **Each input is opened and read once**, so one may be a pipe.
    let mut sources = match weaver_analysis::input::open_all(&files) {
        Ok(sources) => sources,
        Err(why) => return refuse(Refusal::record(why)),
    };
    let records = sources.split_off(1);
    let mut recorded = weaver_analysis::result::Recorded::of(run, turn);
    let gathers = Some(&mut recorded as &mut dyn weaver_analysis::Reader);
    let chat = weaver_analysis::chat::Chat::default();
    let mut read = match conversation_of(&files[1..], records, "replay-result", chat, gathers) {
        Ok(read) => read,
        Err(why) => return refuse(why),
    };
    let sha = match weaver_analysis::marks::Turns::of(&read.lines).held(run, turn) {
        Ok((_, _, sha)) => sha.to_owned(),
        Err(ground) => return refuse(ground.into()),
    };
    // A replay goes through every turn before the marked one, so one that
    // lost a part would be told as a replay of another turn.
    let before = read.lines.iter().filter_map(|line| match line {
        Line::Exchange(held) if held.run == run => Some(held),
        _ => None,
    });
    if let Some(short) = before
        .take_while(|held| held.turn != turn)
        .find(|held| !held.whole)
    {
        let why = format!(
            "turn {} of run {run} is not whole in the records, and a replay of turn {turn} goes \
             through it",
            short.turn
        );
        return refuse(why.into());
    }
    // **Neither record is held whole**: a replay that kept the inside of the
    // model is far larger than what is read of it here.
    let mut replay = weaver_analysis::result::Replay::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut read.facts,
        reader: &mut replay,
    };
    let (drained, mut inputs) =
        weaver_analysis::input::drain_opened(&files[..1], sources, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        return refuse(Refusal::record(why));
    }
    // A replay with no end is an answer and no refusal, so only a break is.
    if let Some(why) = inputs.refusal("replay-result", false) {
        return refuse(Refusal::record(why));
    }
    let held = match weaver_analysis::result::held(replay, recorded) {
        Ok(held) => held,
        Err(refused) => return refuse(refused),
    };
    inputs.entries.extend(read.inputs.entries);
    inputs.records.extend(read.inputs.records);
    let header = weaver_analysis::header::Header::new("replay-result")
        .inputs(&inputs)
        .runs(vec![held.replay_run.clone(), run.to_owned()])
        .facts(&read.facts);
    let mut line = serde_json::json!(held);
    line["line"] = "replay_result".into();
    line["run"] = run.into();
    line["turn"] = turn.into();
    line["turn_sha256"] = sha.into();
    outln!("{}", header.first(&line.to_string()));
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

const REPLAY_PLAN: &str = "replay-plan takes <marks> <record>... --as <session> --devices <n>[,<n>] \
                           [--run <run> [--turn <turn>]], and each of its files is a path";

/// **The replays a file of marks asks for**, per `weaver-analysis-Spec`
/// section 15: for each turn marked `replay`, whether a replay up to it can
/// work, and the arguments of the two calls that set it up. It makes neither.
fn run_replay_plan(rest: &[String]) -> std::process::ExitCode {
    use weaver_analysis::marks::{Says, State, Turns, judge, read as read_marks};
    use weaver_analysis::replay::Refused;
    let mut files: Vec<&str> = Vec::new();
    let [mut session, mut devices, mut only_run, mut only_turn] = [const { None::<&str> }; 4];
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        let place = match argument {
            "--as" => &mut session,
            "--devices" => &mut devices,
            "--run" => &mut only_run,
            "--turn" => &mut only_turn,
            "-" => return refuse(Refusal::ask(REPLAY_PLAN)),
            other if !other.starts_with("--") => {
                files.push(other);
                continue;
            }
            _ => return refuse(Refusal::ask(REPLAY_PLAN)),
        };
        match (place.is_none(), arguments.next()) {
            (true, Some(value)) if !value.is_empty() && !value.starts_with("--") => {
                *place = Some(value)
            }
            _ => return refuse(Refusal::ask(REPLAY_PLAN)),
        }
    }
    let (Some((file, paths)), Some(session), Some(devices)) =
        (files.split_first(), session, devices)
    else {
        return refuse(Refusal::ask(REPLAY_PLAN));
    };
    if paths.is_empty() || (only_turn.is_some() && only_run.is_none()) {
        return refuse(Refusal::ask(REPLAY_PLAN));
    }
    let ordinals = match devices_of(devices) {
        Ok(ordinals) => ordinals,
        Err(why) => return refuse(why.into()),
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(why) => return refuse(format!("the marks {file} do not read: {why}").into()),
    };
    let mut marks = match read_marks(&text) {
        Ok(marks) => marks,
        Err(why) => return refuse(why),
    };
    // **Each record is read once and held**, so one may be a pipe: the plan is
    // made on the record whole, as `preload` reads it.
    let held = weaver_analysis::input::open_all(paths).and_then(|sources| {
        let each = paths.iter().zip(sources);
        each.map(|(path, source)| weaver_analysis::input::bytes_of(path, source))
            .collect::<Result<Vec<Vec<u8>>, String>>()
    });
    let held = match held {
        Ok(held) => held,
        Err(why) => return refuse(Refusal::record(why)),
    };
    let sources = held.iter().map(|bytes| Box::new(&bytes[..]) as _).collect();
    let chat = weaver_analysis::chat::Chat::default();
    let read = match conversation_of(paths, sources, "replay-plan", chat, None) {
        Ok(read) => read,
        Err(why) => return refuse(why),
    };
    let turns = Turns::of(&read.lines);
    let mut elsewhere = None;
    if let Some(run) = only_run {
        if let Err(ground) = turns.named(run, only_turn) {
            return refuse(ground.into());
        }
        elsewhere = Some(pass_over(&mut marks, run, only_turn));
    }
    let wholes = paths.iter().zip(held);
    let wholes: Result<Vec<_>, String> = wholes
        .map(|(path, bytes)| weaver_analysis::input::unwrap_uncounted(path, bytes))
        .collect();
    let mut records = match wholes {
        Ok(wholes) => Records::of(wholes),
        Err(why) => return refuse(Refusal::record(why)),
    };
    // One plan per turn, however many persons marked it, in the order the
    // turns were first marked.
    let mut asked: Vec<(&str, &str, Vec<usize>, Option<Refused>)> = Vec::new();
    for (judged, (at, mark, _)) in judge(&marks, Some(&turns)).into_iter().zip(&marks) {
        if mark.mark != Says::Replay || !matches!(judged.state, State::Standing | State::Refused) {
            continue;
        }
        // A mark that stands and one refused on the same turn are two lines:
        // the refused one is of a turn the records no longer hold.
        let ground = judged
            .why
            .map(|why| Refused::of(judged.reason.unwrap_or("not_replayable"), why));
        let held = asked.iter_mut().find(|(run, turn, _, why)| {
            (*run, *turn) == (mark.run.as_str(), mark.turn.as_str()) && *why == ground
        });
        match held {
            Some((_, _, lines, _)) => lines.push(*at),
            None => asked.push((&mark.run, &mark.turn, vec![*at], ground)),
        }
    }
    // One turn holds one replay that can work, so an ask of one turn takes
    // the name as given.
    let several = asked.len() > 1 && only_turn.is_none();
    let mut ready = 0;
    let mut lines = Vec::new();
    for (place, (run, turn, at, why)) in asked.iter().enumerate() {
        let planned = match why {
            Some(why) => Err(why.clone()),
            None => {
                let name = if several {
                    format!("{session}-{}", place + 1)
                } else {
                    session.to_string()
                };
                records.plan(run, turn, name, devices, &ordinals)
            }
        };
        let mut line = serde_json::json!({"line": "replay", "run": run, "turn": turn, "marks": at});
        let more = match planned {
            Ok(mut more) => {
                ready += 1;
                // **A turn whose state was short is replayed and says so**,
                // per section 16: the pass reads no state.
                if let Some(loss) = lost_at(&read.lines, run, turn) {
                    more["state_lost"] = serde_json::json!(loss);
                    more["note"] = loss.of_a_replay().into();
                }
                more
            }
            Err(refused) => {
                let mut more = serde_json::json!({
                    "state": "refused", "reason": refused.reason, "why": refused.why,
                });
                if !refused.runs_not_held.is_empty() {
                    more["runs_not_held"] = refused.runs_not_held.into();
                }
                if let Some(turn) = refused.last_turn {
                    more["last_turn"] = turn.into();
                }
                more
            }
        };
        let (line_of, more) = (line.as_object_mut(), more);
        if let (Some(line), serde_json::Value::Object(more)) = (line_of, more) {
            line.extend(more);
        }
        lines.push(line.to_string());
    }
    let mut total = serde_json::json!({
        "line": "total",
        "replays": asked.len(),
        "ready": ready,
        "refused": asked.len() - ready,
        "bound": weaver_analysis::replay::ANSWER_BOUND,
        "file": weaver_analysis::header::RecordRead::of_bytes(text.as_bytes()),
    });
    if let Some(elsewhere) = elsewhere {
        total["elsewhere"] = elsewhere.into();
    }
    let header = weaver_analysis::header::Header::new("replay-plan")
        .inputs(&read.inputs)
        .runs(only_run.map_or(read.runs, |run| vec![run.to_owned()]))
        .facts(&read.facts);
    for (index, line) in lines.into_iter().chain([total.to_string()]).enumerate() {
        if index == 0 {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    }
    say_held(&read.inputs, &read.inputs.dropped().names());
    if ready == asked.len() {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

/// The loss of a run, where it reached the turn or may have.
fn lost_at(
    lines: &[weaver_analysis::chat::Line],
    run: &str,
    turn: &str,
) -> Option<weaver_analysis::lost::Loss> {
    use weaver_analysis::chat::Line;
    let short = lines.iter().any(|line| {
        matches!(line, Line::Exchange(held)
            if held.run == run && held.turn == turn && held.state_short.is_some())
    });
    lines.iter().filter(|_| short).find_map(|line| match line {
        Line::Run {
            run: name,
            state_lost,
            ..
        } if name == run => state_lost.clone(),
        _ => None,
    })
}

/// Each run's events in the record's order. **The record is walked once for
/// all its runs**, as of 2026-12-30, and not once for each: a record may hold
/// thousands of runs.
fn by_run(
    events: &[weaver_analysis::Event],
) -> std::collections::HashMap<&str, Vec<&weaver_analysis::Event>> {
    let mut runs: std::collections::HashMap<_, Vec<_>> = Default::default();
    for event in events {
        let run = event.envelope.run.as_str();
        runs.entry(run).or_default().push(event);
    }
    runs
}

/// What a preload's report says of each run it carries past a loss of state,
/// per `weaver-analysis-Spec` section 16. **The loss is looked for in the whole
/// record**, since a cut may leave out the fault that says it.
fn lost_in(
    events: &[weaver_analysis::Event],
    plan: &weaver_analysis::selection::Prepared,
) -> Vec<serde_json::Value> {
    let mut carried: std::collections::BTreeMap<&str, Option<u64>> = Default::default();
    // The fault itself is fed with the turn it follows, and is no sign that
    // what crosses reaches past the loss.
    let is_loss = |event: &&weaver_analysis::Event| {
        weaver_analysis::lost::is_loss(&event.envelope.kind, event.payload.as_deref())
    };
    for event in plan.events.iter().filter(|event| !is_loss(event)) {
        let last = carried.entry(&event.envelope.run).or_default();
        *last = (*last).max(event.envelope.sequence.parse().ok());
    }
    let runs = by_run(events);
    let said = |(run, last): (&str, Option<u64>)| {
        let own = runs.get(run)?.iter().copied();
        let loss = weaver_analysis::lost::Losses::of(own).loss()?;
        loss.reached(last).then(|| {
            let mut line = serde_json::json!(loss);
            line["run"] = run.into();
            line["note"] = match plan.mode {
                weaver_analysis::selection::Mode::Diagnostic => loss.of_a_replay().into(),
                weaver_analysis::selection::Mode::Recorded
                | weaver_analysis::selection::Mode::OverSavePoint => loss.of_a_rebuild().into(),
            };
            line
        })
    };
    carried.into_iter().filter_map(said).collect()
}

/// What a rebuild says of the runs that hold no `unload`.
#[derive(Default)]
struct LeftOut {
    /// The finished turns that a crash lost.
    lost: Vec<serde_json::Value>,
    /// The runs of which the record does not say that they are over.
    open: Vec<serde_json::Value>,
    /// The runs that play on from another, which are none of the agent's.
    played_on: Vec<serde_json::Value>,
}

/// Each run that holds no `unload`, as far as the rebuild reaches past it.
/// **Its turns are lost only where a later `load` proves it over**, by naming
/// it, and the rebuild carries nothing of them. Where none does, the run may
/// still be written, given out of its order, and that is said in place of a
/// loss. So is it of the run the rebuild ends with, but where its file holds an
/// `end`. **The form of the input proves nothing else**: a bare record has no
/// `end` to lack, and a file may hold one though the agent crashed.
fn left_out(
    events: &[weaver_analysis::Event],
    plan: &weaver_analysis::selection::Prepared,
    wholes: &[weaver_analysis::input::Whole],
) -> LeftOut {
    use weaver_analysis::lineage;
    let mut left = LeftOut::default();
    let (Some(last), weaver_analysis::selection::Mode::Recorded) = (plan.events.last(), plan.mode)
    else {
        return left;
    };
    let reached = events
        .iter()
        .position(|event| std::ptr::eq(event, *last))
        .unwrap_or(events.len());
    let held = by_run(events);
    let mut runs: Vec<&str> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for event in events {
        let run = event.envelope.run.as_str();
        if event.envelope.kind == "load" && seen.insert(run) {
            runs.push(run);
        }
    }
    let apart = lineage::played_on(events);
    for run in runs {
        let own = || held[run].iter().copied();
        // One that the cut picked is told of as any other run is.
        if apart.contains(&run) && !plan.events.iter().any(|event| event.envelope.run == run) {
            left.played_on.push(run.into());
            continue;
        }
        if own().any(|event| event.envelope.kind == "unload") {
            continue;
        }
        let before = |close: &str| {
            let of = |event: &weaver_analysis::Event| {
                event.envelope.run == run && event.envelope.sequence == close
            };
            events[..reached].iter().any(of)
        };
        let carried = |turn: &str| {
            let of = |event: &&weaver_analysis::Event| {
                event.envelope.run == run && event.envelope.turn.as_deref() == Some(turn)
            };
            plan.events.iter().any(of)
        };
        let passed: Vec<_> = lineage::lost_turns(events, run)
            .into_iter()
            .filter(|lost| before(&lost.sequence) && !carried(&lost.turn))
            .collect();
        if lineage::is_over(events, run) || lineage::is_reset(events, run) {
            left.lost.extend(passed.into_iter().map(|lost| {
                let mut line = serde_json::json!(lost);
                line["note"] = format!(
                    "run {run} finished turn {}, and no later run began with it, so the agent \
                     went on without it and this rebuild leaves it out",
                    lost.turn
                )
                .into();
                line
            }));
            continue;
        }
        let closed = wholes.iter().any(|whole| {
            let report = whole.entry.report.as_ref();
            whole.entry.runs.iter().any(|held| held == run)
                && report.is_some_and(|report| report.end.is_some())
        });
        let note = if !passed.is_empty() {
            "this record does not say that the run is over, and no later load names it. This \
             rebuild leaves its finished turns out, and does not know whether they were lost"
        } else if own()
            .next_back()
            .is_some_and(|end| std::ptr::eq(end, *last))
            && !closed
        {
            "this record does not say that the run is over, so it may still be written. This \
             rebuild holds what the record holds of it"
        } else {
            continue;
        };
        left.open
            .push(serde_json::json!({"run": run, "note": note}));
    }
    left
}

/// The records a plan is made over: the events as one record, and for each
/// input its place among them.
struct Records {
    wholes: Vec<weaver_analysis::input::Whole>,
    events: Vec<weaver_analysis::Event>,
    /// Where each input's events end.
    ends: Vec<usize>,
    /// The bytes that a preload reads at once, [`PRELOAD_BOUND`] but in a test.
    bound: u64,
}

impl Records {
    fn of(mut wholes: Vec<weaver_analysis::input::Whole>) -> Self {
        let mut events = Vec::new();
        let mut ends = Vec::new();
        for whole in &mut wholes {
            events.extend(whole.events().0);
            ends.push(events.len());
        }
        Self {
            wholes,
            events,
            ends,
            bound: PRELOAD_BOUND,
        }
    }

    /// What a plan's line says of a replay that can work, or why it cannot.
    fn plan(
        &mut self,
        run: &str,
        turn: &str,
        session: String,
        devices: &str,
        ordinals: &[u32],
    ) -> Result<serde_json::Value, weaver_analysis::replay::Refused> {
        use weaver_analysis::replay::{ANSWER_BOUND, Refused, fed, fits};
        let number: u64 = turn
            .strip_prefix("t-")
            .and_then(|number| number.parse().ok())
            .filter(|number| format!("t-{number}") == turn)
            .ok_or_else(|| format!("a cut is by a turn's number, and {turn} has none"))?;
        let fed = fed(&self.events, run, number)?;
        // The inputs that hold what is fed, in the order given.
        let holders = |own: bool| -> Vec<usize> {
            let mut start = 0;
            let mut held = Vec::new();
            for (at, end) in self.ends.iter().enumerate() {
                let input = self.events[start..*end].as_ptr_range();
                let holds = |event: &&weaver_analysis::Event| {
                    (event.envelope.run == run) == own
                        && input.contains(&std::ptr::from_ref(*event))
                };
                if fed.iter().any(holds) {
                    held.push(at);
                }
                start = *end;
            }
            held
        };
        let [own] = holders(true)[..] else {
            return Err(Refused::of(
                "run_in_pieces",
                format!(
                    "run {run} stands in more than one of the inputs up to turn {turn}, and \
                     derive reads one: give the run as one record"
                ),
            ));
        };
        let mut needed = holders(false);
        needed.push(own);
        needed.sort_unstable();
        needed.dedup();
        for at in &needed {
            use weaver_analysis::input::Flaw;
            let entry = &self.wholes[*at].entry;
            let reason = match entry.flaw(true) {
                Some(Flaw::Break(_)) => "record_broken",
                Some(Flaw::NoEnd) => RECORD_OPEN,
                None => continue,
            };
            let why = entry.refusal("a replay", true).unwrap_or_default();
            return Err(Refused::of(reason, why));
        }
        // The preload named below reads these inputs whole, whatever the cut.
        let read = needed.iter().map(|at| &self.wholes[*at]);
        weaver_analysis::input::within(read, self.bound)
            .map_err(|refusal| Refused::of(refusal.reason, refusal.why))?;
        if fed
            .iter()
            .any(|event| event.envelope.session != fed[0].envelope.session)
        {
            return Err("the prompt's run and the marked run are of two sessions".into());
        }
        if fed[0].envelope.session.is_empty() {
            return Err("the run names no session, and a preload needs its name".into());
        }
        let fits = fits(&fed, turn, &session, ANSWER_BOUND)?;
        let inputs = AnalystInputs {
            destination: session.clone(),
            devices: ordinals.to_vec(),
            readout: false,
            field_depth: None,
            surprisal: false,
        };
        let own_events: Vec<&weaver_analysis::Event> = fed
            .iter()
            .copied()
            .filter(|event| event.envelope.run == run)
            .collect();
        weaver_analysis::derive(&own_events, &inputs)
            .map_err(|why| format!("no declaration can be derived: {why:?}"))?;
        let path = |at: &usize| self.wholes[*at].entry.path.clone();
        let cut = format!("{run}:{number}");
        let derive = [
            "derive",
            &path(&own),
            "--through",
            &cut,
            "--devices",
            devices,
            "--as",
        ]
        .map(str::to_string);
        let mut preload = vec!["preload".to_string()];
        preload.extend(needed.iter().map(path));
        preload.extend(["-", "--diagnostic", "--through", &cut, "--as"].map(str::to_string));
        let mut derive = derive.to_vec();
        derive.push(session.clone());
        preload.push(session.clone());
        Ok(serde_json::json!({
            "state": "ready",
            "session": session,
            "turns": fits.turns,
            "generations": fits.generations,
            "bytes": fits.bytes,
            "derive": derive,
            "preload": preload,
        }))
    }
}

const BRANCH: &str = "branch takes <record>... --run <run> [--brief]";

/// **A run that plays on, beside the run it was cut from**, per
/// `weaver-analysis-Spec` section 13: the `branch` line, then the lines that
/// `chat` gives of the two.
fn run_branch(rest: &[String]) -> std::process::ExitCode {
    let Some((paths, run, brief)) = records_and_run(rest) else {
        return refuse(Refusal::ask(BRANCH));
    };
    let mut gathered = weaver_analysis::branch::Gathered::default();
    let chat = weaver_analysis::chat::Chat::default();
    let read = weaver_analysis::input::open_all(&paths)
        .map_err(Refusal::record)
        .and_then(|open| conversation_of(&paths, open, "branch", chat, Some(&mut gathered)));
    let read = match read {
        Ok(read) => read,
        Err(why) => return refuse(why),
    };
    let (branch, mut lines) = match weaver_analysis::branch::branch(read.lines, gathered, run) {
        Ok(both) => both,
        Err(why) => return refuse(why),
    };
    if brief {
        lines
            .iter_mut()
            .for_each(weaver_analysis::chat::Line::brief);
    }
    let header = weaver_analysis::header::Header::new("branch")
        .inputs(&read.inputs)
        .runs(vec![branch.from.run.clone(), branch.run.clone()])
        .facts(&read.facts);
    let first = serde_json::to_string(&branch).expect("a line serializes");
    outln!("{}", header.first(&first));
    for line in &lines {
        outln!(
            "{}",
            serde_json::to_string(line).expect("a line serializes")
        );
    }
    say_held(&read.inputs, &read.inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// The records, the one run asked for and whether `--brief` stood there.
fn records_and_run(rest: &[String]) -> Option<(Vec<&str>, &str, bool)> {
    let mut paths: Vec<&str> = Vec::new();
    let (mut run, mut brief) = (None, false);
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        match argument {
            "--run" if run.is_none() => {
                run = Some(arguments.next().filter(|value| !value.starts_with("--"))?);
            }
            "--brief" if !brief => brief = true,
            path if path == "-" || !path.starts_with("--") => paths.push(path),
            _ => return None,
        }
    }
    let run = run.filter(|_| !paths.is_empty())?;
    Some((paths, run, brief))
}

/// **One game of a benchmark, as its messages told it**, per
/// `weaver-analysis-Spec` section 18.
fn run_herobench(rest: &[String]) -> std::process::ExitCode {
    let Some((paths, run, false)) = records_and_run(rest) else {
        return refuse(Refusal::ask("herobench takes <record>... --run <run>"));
    };
    let mut gathered = weaver_analysis::branch::Gathered::default();
    let chat = weaver_analysis::chat::Chat::default();
    let read = weaver_analysis::input::open_all(&paths)
        .map_err(Refusal::record)
        .and_then(|open| conversation_of(&paths, open, "herobench", chat, Some(&mut gathered)));
    let read = match read {
        Ok(read) => read,
        Err(why) => return refuse(why),
    };
    let game = match weaver_analysis::herobench::read(read.lines, gathered, run) {
        Ok(game) => game,
        Err(why) => return refuse(why),
    };
    let header = weaver_analysis::header::Header::new("herobench")
        .inputs(&read.inputs)
        .runs(game.runs)
        .facts(&read.facts);
    for (at, line) in game.lines.iter().enumerate() {
        let line = serde_json::to_string(line).expect("a line serializes");
        if at == 0 {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    }
    say_held(&read.inputs, &read.inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

const CHAT: &str = "chat takes <record>... [--run <run>] [--turn <turn>] [--brief] [--text] \
                    [--unsure] [--tool <name> [--begins <text>]], --turn with --run, --brief \
                    without --text, --unsure with --turn and without --text, --begins with \
                    --tool, and --tool without --brief, --text or --unsure";

/// **A conversation read**, per `weaver-analysis-Spec` section 13: one JSON
/// line per run, exchange and thing between them, or with `--text` the page a
/// person reads. `--run`, `--turn` and `--brief` keep an answer small, per
/// `weaver-analysis-web-contract` section 2.8.
fn run_chat(rest: &[String]) -> std::process::ExitCode {
    let mut paths: Vec<&str> = Vec::new();
    let [mut run, mut turn, mut tool, mut begins] = [const { None::<&str> }; 4];
    let [mut brief, mut text, mut unsure] = [false; 3];
    let mut arguments = rest.iter().map(String::as_str);
    while let Some(argument) = arguments.next() {
        let place = match argument {
            "--run" => &mut run,
            "--turn" => &mut turn,
            "--tool" => &mut tool,
            "--begins" => &mut begins,
            "--unsure" if !unsure => {
                unsure = true;
                continue;
            }
            "--brief" if !brief => {
                brief = true;
                continue;
            }
            "--text" if !text => {
                text = true;
                continue;
            }
            other if other == "-" || !other.starts_with("--") => {
                paths.push(other);
                continue;
            }
            _ => return refuse(Refusal::ask(CHAT)),
        };
        match (place.is_none(), arguments.next()) {
            (true, Some(value)) if !value.starts_with("--") => *place = Some(value),
            _ => return refuse(Refusal::ask(CHAT)),
        }
    }
    if paths.is_empty()
        || (turn.is_some() && run.is_none())
        || (brief && text)
        || (unsure && (turn.is_none() || text))
        || (begins.is_some() && tool.is_none())
        || (tool.is_some() && (brief || text || unsure))
        // An empty name names no tool, and every argument begins with nothing.
        || [tool, begins].contains(&Some(""))
    {
        return refuse(Refusal::ask(CHAT));
    }
    let unsure_of = run.zip(turn).filter(|_| unsure);
    let Conversation {
        lines,
        runs,
        inputs,
        facts,
    } = match conversation(&paths, "chat", unsure_of) {
        Ok(read) => read,
        Err(why) => return refuse(why),
    };
    let (mut lines, runs) = match run {
        Some(run) => match weaver_analysis::chat::only(lines, run, turn) {
            Ok(lines) => (lines, vec![run.to_owned()]),
            Err(why) => return refuse(why),
        },
        None => (lines, runs),
    };
    if brief {
        lines
            .iter_mut()
            .for_each(weaver_analysis::chat::Line::brief);
    }
    if let Some(tool) = tool {
        lines = weaver_analysis::calls::of_tool(lines, tool, begins);
    }
    if text {
        outln!("{}", weaver_analysis::page::page(&lines).trim_end());
    } else {
        let header = weaver_analysis::header::Header::new("chat")
            .inputs(&inputs)
            .runs(runs)
            .facts(&facts);
        for (index, line) in lines.iter().enumerate() {
            let line = serde_json::to_string(line).expect("a line serializes");
            if index == 0 {
                outln!("{}", header.first(&line));
            } else {
                outln!("{line}");
            }
        }
    }
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// Two serving runs compared, per `weaver-analysis-Spec` section 5 as of
/// 2026-12-02: two loads in one record, or one run from each of two
/// records, chosen by `--runs <left>,<right>` where a record holds other
/// runs. Identical answers on the standard output with status 0, a
/// divergence on the standard output with status 1, and a refusal on the
/// standard error with status 1, as `compare` answers.
fn run_compare_runs(rest: &[String]) -> std::process::ExitCode {
    let refuse = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut records: Vec<&str> = Vec::new();
    let mut named: Option<(String, String)> = None;
    let mut arguments = rest.iter();
    while let Some(argument) = arguments.next() {
        if argument == "--runs" {
            let Some(pair) = arguments.next() else {
                return refuse("--runs requires <left>,<right>".into());
            };
            let Some((left, right)) = pair.split_once(',') else {
                return refuse(format!("--runs names two runs as <left>,<right>: {pair}"));
            };
            if named.is_some() {
                return refuse("--runs was named twice".into());
            }
            named = Some((left.to_string(), right.to_string()));
        } else {
            records.push(argument);
        }
    }
    // **Every input is opened before either is read**, per
    // `weaver-analysis-Spec` section 2 as of 2026-12-21: an absent second
    // input refuses before the first is drained, and standard input stands
    // only as the sole input.
    let mut opened = match weaver_analysis::input::open_all(&records) {
        Ok(sources) => sources.into_iter(),
        Err(why) => return refuse(why),
    };
    // Each input's read, in invocation order, for the header.
    let read = std::cell::RefCell::new(weaver_analysis::input::Inputs::default());
    let facts = std::cell::RefCell::new(weaver_analysis::header::Facts::default());
    let collect = |path: &str,
                   source: Box<dyn std::io::BufRead>|
     -> Result<weaver_analysis::runs::Collector, String> {
        let mut collector = weaver_analysis::runs::Collector::default();
        let mut facts = facts.borrow_mut();
        let mut both = weaver_analysis::header::Both {
            facts: &mut facts,
            reader: &mut collector,
        };
        let (drained, inputs) =
            weaver_analysis::input::drain_opened(&[path], vec![source], &mut both);
        // **No run is compared from an input holding a line that was not
        // read**, per `weaver-analysis-Spec` section 2 as of 2026-12-26, asked
        // before its runs are counted: the line may be of any run of it.
        let unread = inputs.unread_refusal();
        let mut read = read.borrow_mut();
        read.entries.extend(inputs.entries);
        read.records.extend(inputs.records);
        match drained {
            weaver_analysis::Drained::Refused(why) => Err(why),
            _ => unread.map_or(Ok(collector), Err),
        }
    };
    let names = |c: &weaver_analysis::runs::Collector| {
        c.runs
            .iter()
            .map(|h| h.run.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let take = |c: weaver_analysis::runs::Collector, run: &str, path: &str| {
        c.runs
            .into_iter()
            .find(|h| h.run == run)
            .ok_or_else(|| format!("the record {path} holds no run {run}"))
    };
    let pair = match (records.as_slice(), named) {
        ([one], named) => {
            let collector = match collect(one, opened.next().expect("one input opened")) {
                Ok(collector) => collector,
                Err(why) => return refuse(why),
            };
            match named {
                Some((left, right)) if left == right => {
                    return refuse(format!("--runs names {left} twice"));
                }
                Some((left, right)) => {
                    let mut runs = collector.runs;
                    let mut pick = |run: &str| {
                        runs.iter()
                            .position(|h| h.run == run)
                            .map(|at| runs.remove(at))
                            .ok_or_else(|| format!("the record {one} holds no run {run}"))
                    };
                    match (pick(&left), pick(&right)) {
                        (Ok(l), Ok(r)) => (l, r),
                        (Err(why), _) | (_, Err(why)) => return refuse(why),
                    }
                }
                None if collector.runs.len() == 2 => {
                    let mut runs = collector.runs.into_iter();
                    (runs.next().unwrap(), runs.next().unwrap())
                }
                None => {
                    return refuse(format!(
                        "the record {one} holds {} runs ({}), and compare-runs reads two: name them with --runs <left>,<right>",
                        collector.runs.len(),
                        names(&collector)
                    ));
                }
            }
        }
        ([left_path, right_path], named) => {
            let (left_source, right_source) = (
                opened.next().expect("two inputs opened"),
                opened.next().expect("two inputs opened"),
            );
            let (left, right) = match (
                collect(left_path, left_source),
                collect(right_path, right_source),
            ) {
                (Ok(l), Ok(r)) => (l, r),
                (Err(why), _) | (_, Err(why)) => return refuse(why),
            };
            match named {
                Some((l, r)) => match (take(left, &l, left_path), take(right, &r, right_path)) {
                    (Ok(l), Ok(r)) => (l, r),
                    (Err(why), _) | (_, Err(why)) => return refuse(why),
                },
                None => {
                    for (collector, path) in [(&left, left_path), (&right, right_path)] {
                        if collector.runs.len() != 1 {
                            return refuse(format!(
                                "the record {path} holds {} runs ({}): name one from each record with --runs <left>,<right>",
                                collector.runs.len(),
                                names(collector)
                            ));
                        }
                    }
                    (
                        left.runs.into_iter().next().unwrap(),
                        right.runs.into_iter().next().unwrap(),
                    )
                }
            }
        }
        _ => return refuse("compare-runs takes one record or two".into()),
    };
    let (left, right) = pair;
    // **A run holding a break, or read from a run's file without its `end`,
    // is incomparable**, per `weaver-analysis-Spec` section 5 as of
    // 2026-12-21: two runs that each lost lines are not two runs of equal
    // evidence.
    // Each side's input by its place: the one record, or one of the two.
    let sides = [(0, &left.run), (records.len() - 1, &right.run)];
    for (at, run) in sides {
        if let Some(detail) = read.borrow().run_flaw(at, run) {
            eprintln!("{}", serde_json::json!({"incomparable": detail}));
            return std::process::ExitCode::FAILURE;
        }
    }
    let inputs = read.into_inner();
    let header = weaver_analysis::header::Header::new("compare-runs")
        .inputs(&inputs)
        .runs(vec![left.run.clone(), right.run.clone()])
        .facts(&facts.borrow());
    // **A verdict over one loop file kept at two paths says so**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-24: `loop_file`, absent
    // where the two runs name one path or no loop file.
    let loop_file = weaver_analysis::runs::loop_file(&left, &right);
    // **So does one over a laid loop kept at two paths**, as of the same
    // date: `laid_loop_files`, absent where no laid loop is.
    let laid_files = weaver_analysis::capture::laid_loop_files(&left.laid, &right.laid);
    let said = |mut verdict: serde_json::Value| {
        if let (Some(object), Some(member)) = (verdict.as_object_mut(), loop_file.clone()) {
            object.insert("loop_file".into(), member);
        }
        if let (Some(object), Some(member)) = (verdict.as_object_mut(), laid_files.clone()) {
            object.insert("laid_loop_files".into(), member);
        }
        // **A run that lost state says so in any verdict**, per section 16.
        let mut lost = serde_json::Map::new();
        for (side, held) in [("left", &left), ("right", &right)] {
            if let Some(loss) = held.losses.loss() {
                lost.insert(side.into(), serde_json::json!(loss));
            }
        }
        if let (Some(object), false) = (verdict.as_object_mut(), lost.is_empty()) {
            object.insert("state_lost".into(), lost.into());
        }
        verdict
    };
    match weaver_analysis::compare_runs(&left, &right) {
        weaver_analysis::RunComparison::Identical {
            generations,
            entropies,
        } => {
            let verdict = said(serde_json::json!({
                "verdict": "identical", "left_run": left.run, "right_run": right.run,
                "generations": generations, "entropies": entropies,
            }));
            outln!("{}", header.first(&verdict.to_string()));
            say_held(&inputs, &inputs.dropped().names());
            std::process::ExitCode::SUCCESS
        }
        weaver_analysis::RunComparison::Diverged(d) => {
            let mut verdict = said(serde_json::json!({
                "verdict": "diverged", "left_run": left.run, "right_run": right.run,
                "generation": d.generation, "member": d.member,
                "left": d.left, "right": d.right,
            }));
            let object = verdict.as_object_mut().expect("an object");
            let short = weaver_analysis::runs::short_there(
                (&left, d.turn.as_deref()),
                (&right, d.right_turn.as_deref().or(d.turn.as_deref())),
            );
            if let Some(short) = short {
                object.insert("state_short".into(), short.into());
            }
            if let Some(turn) = d.turn {
                object.insert("turn".into(), turn.into());
            }
            if let Some(turn) = d.right_turn {
                object.insert("right_turn".into(), turn.into());
            }
            if let Some(ordinal) = d.ordinal {
                object.insert("ordinal".into(), ordinal.into());
            }
            outln!("{}", header.first(&verdict.to_string()));
            say_held(&inputs, &inputs.dropped().names());
            std::process::ExitCode::FAILURE
        }
        weaver_analysis::RunComparison::Incomparable { detail } => {
            eprintln!("{}", serde_json::json!({"incomparable": detail}));
            std::process::ExitCode::FAILURE
        }
    }
}

/// A capture read through the lens, per Spec section 5: the control first
/// and the trajectories only above its bar.
fn run_lens(rest: &[String]) -> std::process::ExitCode {
    let refused = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut record = None;
    let mut lens_path = None;
    let mut weights = None;
    let mut layers: Vec<u32> = vec![2, 6, 10, 14, 18, 22];
    let mut positions: Option<Vec<u64>> = None;
    let mut topk = 5usize;
    let mut min_top5 = 0.9f64;
    let mut epsilon = 1e-6f32;
    let mut it = rest.iter();
    while let Some(argument) = it.next() {
        let mut value = |name: &str| -> Option<String> {
            it.next()
                .filter(|v| !v.starts_with("--"))
                .cloned()
                .or_else(|| {
                    eprintln!(
                        "{}",
                        serde_json::json!({"analysis_refusal": format!("{name} takes a value")})
                    );
                    None
                })
        };
        match argument.as_str() {
            "--lens" => match value("--lens") {
                Some(v) => lens_path = Some(v),
                None => return std::process::ExitCode::FAILURE,
            },
            "--weights" => match value("--weights") {
                Some(v) => weights = Some(v),
                None => return std::process::ExitCode::FAILURE,
            },
            "--layers" => match value("--layers") {
                Some(v) => {
                    let mut held = Vec::new();
                    for token in v.split(',') {
                        match token.parse() {
                            Ok(layer) => held.push(layer),
                            Err(_) => return refused(format!("--layers holds {token}")),
                        }
                    }
                    layers = held;
                }
                None => return std::process::ExitCode::FAILURE,
            },
            "--positions" => match value("--positions") {
                Some(v) => {
                    let mut held = Vec::new();
                    for token in v.split(',') {
                        match token.parse() {
                            Ok(position) => held.push(position),
                            Err(_) => return refused(format!("--positions holds {token}")),
                        }
                    }
                    positions = Some(held);
                }
                None => return std::process::ExitCode::FAILURE,
            },
            "--topk" => match value("--topk").map(|v| v.parse()) {
                Some(Ok(k)) => topk = k,
                Some(Err(_)) => return refused("--topk is not a count".to_string()),
                None => return std::process::ExitCode::FAILURE,
            },
            "--min-top5" => match value("--min-top5").map(|v| v.parse()) {
                Some(Ok(rate)) if (0.0..=1.0).contains(&rate) => min_top5 = rate,
                Some(_) => return refused("--min-top5 is not a rate".to_string()),
                None => return std::process::ExitCode::FAILURE,
            },
            "--rms-epsilon" => match value("--rms-epsilon") {
                Some(v) => match weaver_analysis::rms_epsilon(&v) {
                    Some(e) => epsilon = e,
                    None => {
                        return refused(format!(
                            "--rms-epsilon is not a finite positive number: {v}"
                        ));
                    }
                },
                None => return std::process::ExitCode::FAILURE,
            },
            // The capture is a path, so a token wearing a flag's shape is a
            // mistyped flag rather than a positional: taking it would run
            // the reading against a file named `--lense`.
            other if record.is_none() && !other.starts_with('-') => {
                record = Some(other.to_string())
            }
            other => return refused(format!("unknown argument {other}")),
        }
    }
    let (Some(record), Some(lens_path), Some(weights)) = (record, lens_path, weights) else {
        return refused("lens takes <capture>, --lens, and --weights".to_string());
    };
    // **On a stream the analyst names the positions**, per Spec section 5:
    // a spread over the whole record cannot be chosen without the whole
    // record, and a reader that buffered to find one would keep what a
    // pipe exists not to keep.
    let streaming = record == "-" || is_fifo(&record);
    if streaming && positions.is_none() {
        return refused(
            "a streamed record needs --positions: the default spread wants a whole \
             record, and holding one would keep what the pipe exists not to keep"
                .to_string(),
        );
    }
    // **The file's default spread is eight positions**, per Spec section 5
    // as of 2026-09-04, taken by a first read that learns the record's
    // positions and keeps nothing else, because a file can be read twice
    // and a pipe cannot. The analyst's own list replaces it.
    let mut first_read_identity: Option<(u64, std::time::SystemTime)> = None;
    if !streaming && positions.is_none() {
        first_read_identity = file_identity(&record);
        let mut held = weaver_analysis::capture::Positions::default();
        if let (weaver_analysis::Drained::Refused(why), _) =
            weaver_analysis::input::drain(&[record.as_str()], &mut held)
        {
            return refused(why);
        }
        positions = Some(weaver_analysis::capture::spread(&held.held, DEFAULT_SPREAD));
    }

    // The identity, judged before anything large is read.
    let lens_file = std::path::Path::new(&lens_path);
    let manifest = match weaver_analysis::read_manifest(lens_file) {
        Ok(manifest) => manifest,
        Err(refusal) => return refused(format!("{refusal:?}")),
    };
    // **The identity is judged against the files the read will open**, each
    // digest recomputed in bounded chunks and never trusted from a name: one
    // file for a model kept whole, each index-named shard for a sharded one.
    let verified = match weaver_analysis::verify_weights(std::path::Path::new(&weights), &manifest)
    {
        Ok(verified) => verified,
        Err(weaver_analysis::LensRefusal::WeightsDisagree {
            file,
            held,
            manifest,
        }) => {
            eprintln!(
                "{}",
                serde_json::json!({
                    "analysis_refusal": "the weights are not the ones the lens was fitted for",
                    "file": file,
                    "held": held,
                    "manifest": manifest,
                })
            );
            return std::process::ExitCode::FAILURE;
        }
        Err(refusal) => return refused(format!("{refusal:?}")),
    };
    let lens = match weaver_analysis::Lens::open(lens_file, &manifest) {
        Ok(lens) => lens,
        Err(refusal) => return refused(format!("{refusal:?}")),
    };
    let unembedding =
        match weaver_analysis::Unembedding::open(std::path::Path::new(&weights), epsilon) {
            Ok(unembedding) => unembedding,
            Err(refusal) => return refused(format!("{refusal:?}")),
        };
    if unembedding.width() != lens.d_model() {
        return refused(format!(
            "the weights are {} wide and the lens is {}",
            unembedding.width(),
            lens.d_model()
        ));
    }

    // **The reading is taken as the stream drains**, per Spec section 5:
    // the control's rank is computed at the moment a position pairs with
    // the token it drew, and the column is dropped there. What is held is
    // one turn's final layers and the named positions.
    // **The second read reads the file the first read chose over.** A
    // file that moved between them would have its spread taken over one
    // record and its reading over another, so the two reads are held to
    // one length and one modification time and a change refuses.
    if first_read_identity.is_some() && file_identity(&record) != first_read_identity {
        return refused(
            "the record changed between the read that chose the spread and the read".to_string(),
        );
    }
    let mut facts = weaver_analysis::header::Facts::default();
    let mut ranks: Vec<usize> = Vec::new();
    let mut faults: Vec<String> = Vec::new();
    let mut drawn: std::collections::BTreeMap<weaver_analysis::capture::Key, u32> =
        std::collections::BTreeMap::new();
    let outcome;
    let tokens;
    let kept;
    let inputs;
    {
        let mut pair = |key: &weaver_analysis::capture::Key, column: &[f32], token: u32| {
            drawn.insert(key.clone(), token);
            match unembedding.logits(column) {
                Some(logits) => {
                    match weaver_analysis::Unembedding::rank_of(&logits, token as usize) {
                        Some(rank) => ranks.push(rank),
                        None => faults.push(format!("token {token} is outside the vocabulary")),
                    }
                }
                None if column.len() != unembedding.width() => {
                    faults.push("a column is not the model's width".to_string());
                }
                None => faults.push(format!(
                    "the final layer at position {} gives no finite score",
                    key.1
                )),
            }
        };
        let mut reader = weaver_analysis::capture::Streaming::new(
            positions.clone().unwrap_or_default(),
            &mut pair,
        );
        let mut both = weaver_analysis::header::Both {
            facts: &mut facts,
            reader: &mut reader,
        };
        let (drained, read) = weaver_analysis::input::drain(&[record.as_str()], &mut both);
        if let weaver_analysis::Drained::Refused(why) = drained {
            return refused(why);
        }
        // **A lens reading refuses as `read` does over a break it drained
        // before the bracket's close**, per `weaver-analysis-Spec` section 5
        // as of 2026-12-21.
        if let Some(why) = read.refusal("lens", false) {
            return refused(why);
        }
        inputs = read;
        outcome = reader.outcome.clone();
        tokens = reader.tokens;
        kept = std::mem::take(&mut reader.kept);
    }
    if let Some(fault) = faults.first() {
        return refused(fault.clone());
    }
    if ranks.is_empty() {
        return refused(
            match tokens {
                Some(0) => "the record drew no token, so there is no column to read",
                _ => {
                    "no column pairs with a drawn token: the record holds columns or \
                     measurements, not both"
                }
            }
            .to_string(),
        );
    }
    // **A reading is produced only over a certified close**, per the
    // charter: a readout from an uncertified replay is a picture of an
    // unknown run, however it was read.
    match outcome.as_deref() {
        Some("certified") => {}
        Some(other) => {
            return refused(format!(
                "the record's bracket closed {other}, not certified"
            ));
        }
        None => {
            return refused(
                "the record's bracket did not close: nothing is produced for an \
                 unclosed replay"
                    .to_string(),
            );
        }
    }
    let top1 = ranks.iter().filter(|r| **r == 0).count();
    let top5 = ranks.iter().filter(|r| **r < 5).count();
    let top5_rate = top5 as f64 / ranks.len() as f64;
    let header = weaver_analysis::header::Header::new("lens")
        .inputs(&inputs)
        .facts(&facts);
    // **What the header could not carry rides the reading's last line**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-21: a lens reading stops
    // at the bracket's close, before its input's end.
    let close = || {
        if !inputs.ended() {
            outln!("{}", inputs.closing_line());
        }
    };
    outln!(
        "{}",
        header.first(
            &serde_json::json!({
                "control": "unembed(h_final) vs the drawn token",
                "weights": verified.iter().cloned().collect::<std::collections::BTreeMap<_, _>>(),
                "positions": ranks.len(),
                "top1": top1,
                "top1_rate": (top1 as f64 / ranks.len() as f64 * 1e4).round() / 1e4,
                "top5": top5,
                "top5_rate": (top5_rate * 1e4).round() / 1e4,
            })
            .to_string()
        )
    );
    if top5_rate < min_top5 {
        close();
        eprintln!(
            "{}",
            serde_json::json!({
                "refusal": "the control is below the bar",
                "top5_rate": (top5_rate * 1e4).round() / 1e4,
                "min_top5": min_top5,
            })
        );
        return std::process::ExitCode::FAILURE;
    }

    let chosen: Vec<&weaver_analysis::capture::Key> = kept.keys().collect();
    // **A reading of nothing is a refusal, not a success.** A position the
    // capture does not hold names no column, and exiting zero over an empty
    // selection would report silence as a reading.
    if chosen.is_empty() {
        close();
        return refused(format!(
            "no chosen position is in the capture: {:?}",
            positions.unwrap_or_default()
        ));
    }
    for key in chosen {
        let column = &kept[key];
        let mut trajectory = serde_json::Map::new();
        // **A layer that answers nothing is named**, so an invalid layer
        // request is distinguishable from a layer the lens declines: a
        // silent skip would read as a lens that had nothing to say there.
        let mut skipped: Vec<u32> = Vec::new();
        for layer in &layers {
            let read = column
                .get(*layer as usize)
                .and_then(|residual| lens.transport(*layer, residual))
                .and_then(|transported| unembedding.logits(&transported));
            match read {
                Some(logits) => {
                    trajectory.insert(
                        layer.to_string(),
                        serde_json::json!(weaver_analysis::Unembedding::top_k(&logits, topk)),
                    );
                }
                None => skipped.push(*layer),
            }
        }
        if trajectory.is_empty() {
            close();
            return refused(format!(
                "no requested layer reads at position {}: the capture holds {} \
                 layers and the lens fits {:?}",
                key.1,
                column.len(),
                lens.source_layers()
            ));
        }
        let mut line = serde_json::json!({
            "turn": key.0,
            "position": key.1,
            "drawn": drawn.get(key),
            "trajectory": trajectory,
        });
        if !skipped.is_empty() {
            line["skipped_layers"] = serde_json::json!(skipped);
        }
        outln!("{line}");
    }
    close();
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// The per-position signal series, drained from any record - serving or
/// diagnostic, file or pipe - per `weaver-analysis-Spec` section 5's
/// class. Needs no lens, no weights, and no tap: the entropies ride every
/// generation and the surprisals ride their election.
fn signals_arguments(arguments: &[String]) -> std::process::ExitCode {
    let refuse = |why: &str| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let Some((record, mut rest)) = arguments.split_first() else {
        return refuse("signals requires a record path or -");
    };
    let mut bar = None;
    let mut deposit = None;
    while let Some((argument, tail)) = rest.split_first() {
        rest = tail;
        if argument == "--deposit" {
            let Some((path, tail)) = rest.split_first() else {
                return refuse("--deposit requires a path");
            };
            if deposit.replace(path.as_str()).is_some() {
                return refuse("--deposit was named twice");
            }
            rest = tail;
        } else {
            if bar.is_some() {
                return refuse("signals accepts one spike bar");
            }
            match argument.parse::<f64>() {
                Ok(value) if value.is_finite() => bar = Some(value),
                _ => return refuse(&format!("the spike bar is not a finite number: {argument}")),
            }
        }
    }
    run_signals(record, bar.unwrap_or(2.0), deposit)
}

fn run_signals(record: &str, spike_bar: f64, deposit: Option<&str>) -> std::process::ExitCode {
    // The input is opened before the deposit is read, and once.
    let sources = match weaver_analysis::input::open_all(&[record]) {
        Ok(sources) => sources,
        Err(why) => {
            eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
            return std::process::ExitCode::FAILURE;
        }
    };
    let deposit = match deposit
        .map(weaver_analysis::deposit::Deposit::read)
        .transpose()
    {
        Ok(deposit) => deposit.unwrap_or_default(),
        Err(why) => {
            eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
            return std::process::ExitCode::FAILURE;
        }
    };
    let mut reader = weaver_analysis::Signals::with_deposit(deposit);
    let mut facts = weaver_analysis::header::Facts::default();
    let mut both = weaver_analysis::header::Both {
        facts: &mut facts,
        reader: &mut reader,
    };
    let (drained, inputs) = weaver_analysis::input::drain_opened(&[record], sources, &mut both);
    if let weaver_analysis::Drained::Refused(why) = drained {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        return std::process::ExitCode::FAILURE;
    }
    // **A diagnostic series refuses as `read` does over a break it drained
    // before the bracket's close**, per `weaver-analysis-Spec` section 5 as
    // of 2026-12-21; its `end` lies past the close, so it is not asked for.
    // A serving series reads what stands, its run without its digest.
    if reader.diagnostic()
        && let Some(why) = inputs.refusal("signals over a diagnostic record", false)
    {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        return std::process::ExitCode::FAILURE;
    }
    // **A break before a run's file's first event refuses the series**: it
    // may have taken the run's opening, and a replay read without its
    // `replay.opened` would read as a serving run, ungated.
    if let Some(entry) = inputs.entries.iter().find(|e| e.before_event().is_some())
        && let Some(first) = entry.before_event()
    {
        let why = format!(
            "the input {} holds a break before its first event, so whether its run is a replay \
             is not in the copy, and signals reads no series it cannot gate: its first is {}: {}",
            if entry.path == "-" {
                "standard input"
            } else {
                entry.path.as_str()
            },
            first.name(),
            first.sentence()
        );
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        return std::process::ExitCode::FAILURE;
    }
    // **A run read from a run's file that is not clean has no digest**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-21.
    let unvouched = inputs.unvouched();
    for generation in &mut reader.series.generations {
        if unvouched.contains(&generation.run) {
            generation.digest = None;
        }
    }
    // **A diagnostic record's series is gated on its own bracket**, per
    // `weaver-diagnostic-PRD` section 4: a series read from an
    // uncertified replay is a picture of an unknown run exactly as a
    // readout is. A serving record carries no bracket and no gate is
    // owed - it is a record of what happened rather than a claim that
    // something was reproduced.
    if !reader.licensed() {
        eprintln!(
            "{}",
            serde_json::json!({
                "analysis_refusal": match reader.outcome.as_deref() {
                    Some(other) => format!("the record's bracket closed {other}, not certified"),
                    None => "the record's bracket did not close".to_string(),
                }
            })
        );
        return std::process::ExitCode::FAILURE;
    }
    let series = &reader.series;
    if series.generations.is_empty() {
        eprintln!(
            "{}",
            serde_json::json!({"analysis_refusal": "the record holds no measured generation"})
        );
        return std::process::ExitCode::FAILURE;
    }
    let with_entropy = series.points.iter().filter(|p| p.entropy.is_some()).count();
    let with_surprisal = series
        .points
        .iter()
        .filter(|p| p.surprisal.is_some())
        .count();
    #[derive(serde::Serialize)]
    struct Summary<'a> {
        positions: usize,
        with_entropy: usize,
        with_surprisal: usize,
        generations: &'a [weaver_analysis::signals::GenerationSummary],
    }
    // Serialize the typed report directly: a JSON Value in between would
    // parse and re-encode the raw sampling and load members.
    let summary = serde_json::to_string(&Summary {
        positions: series.points.len(),
        with_entropy,
        with_surprisal,
        generations: &series.generations,
    })
    .expect("summary serializes");
    let mut runs: Vec<String> = Vec::new();
    for generation in &series.generations {
        if !runs.contains(&generation.run) {
            runs.push(generation.run.clone());
        }
    }
    let header = weaver_analysis::header::Header::new("signals")
        .inputs(&inputs)
        .runs(runs)
        .facts(&facts);
    outln!("{}", header.first(&summary));
    for point in &series.points {
        outln!("{}", render_point(point));
    }
    // A diagnostic record's series stops at the bracket's close, before the
    // input's end, so what its header could not carry rides the last line.
    if !inputs.ended() {
        outln!("{}", inputs.closing_line());
    }
    // **The spikes are named rather than left to the reader's eye**: the
    // bar is the caller's, stated in deviations, and what clears it is
    // where a series turned.
    let spikes = series.spikes(spike_bar);
    eprintln!(
        "{}",
        serde_json::json!({
            "spike_bar_deviations": spike_bar,
            "spikes": spikes.iter().map(|p| serde_json::json!({
                "turn": p.turn, "ordinal": p.ordinal, "token": p.token,
                "surprisal": p.surprisal,
            })).collect::<Vec<_>>(),
        })
    );
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// One point as the wire carries it, on the same rule: an entropy the
/// generation did not measure and a surprisal whose election did not stand
/// are omitted, never null and never zero.
fn render_point(p: &weaver_analysis::signals::Point) -> serde_json::Value {
    let mut object = serde_json::Map::new();
    if let Some(turn) = &p.turn {
        object.insert("turn".into(), serde_json::Value::String(turn.clone()));
    }
    object.insert("ordinal".into(), serde_json::json!(p.ordinal));
    object.insert("token".into(), serde_json::json!(p.token));
    if let Some(entropy) = p.entropy {
        object.insert("entropy".into(), serde_json::json!(entropy));
    }
    if let Some(surprisal) = p.surprisal {
        object.insert("surprisal".into(), serde_json::json!(surprisal));
    }
    serde_json::Value::Object(object)
}

/// A position's field, per `weaver-analysis-Spec` section 5 as of
/// 2026-09-04: the one `model.field` event at the asked turn and position,
/// drained from any record - serving or diagnostic, file or pipe - and
/// spliced as the record spelled it. Gated on no certified close, because
/// the field is the record's own fact about a position rather than a
/// reading taken over a replay.
fn run_field(rest: &[String]) -> std::process::ExitCode {
    let refused = |why: String| {
        eprintln!("{}", serde_json::json!({"analysis_refusal": why}));
        std::process::ExitCode::FAILURE
    };
    let mut record = None;
    let mut position = None;
    let mut run = None;
    let mut it = rest.iter();
    while let Some(argument) = it.next() {
        match argument.as_str() {
            "--position" => match it.next().filter(|v| !v.starts_with("--")) {
                Some(v) => position = Some(v.clone()),
                None => return refused("--position takes <turn>:<position>".to_string()),
            },
            "--run" => match it.next().filter(|v| !v.starts_with("--")) {
                Some(v) => run = Some(v.clone()),
                None => return refused("--run takes a run".to_string()),
            },
            other if record.is_none() && (other == "-" || !other.starts_with('-')) => {
                record = Some(other.to_string())
            }
            other => return refused(format!("unknown argument {other}")),
        }
    }
    let (Some(record), Some(position)) = (record, position) else {
        return refused("field takes <record> and --position <turn>:<position>".to_string());
    };
    let address = match weaver_analysis::Address::parse(&position) {
        Ok(address) => address,
        Err(why) => return refused(why),
    };
    let sources = match weaver_analysis::input::open_all(&[record.as_str()]) {
        Ok(sources) => sources,
        Err(why) => return refused(why),
    };
    // **Each answer leaves as it completes**, so what the read holds is
    // never more than the one position it was asked for.
    // The first answer leaves before the drain has seen the input's end, so
    // the header names no record: a digest of part of an input names none.
    let mut header = weaver_analysis::header::Header::new("field");
    if let Some(run) = &run {
        header = header.runs(vec![run.clone()]);
    }
    let mut first = true;
    let mut emit = |answer: &weaver_analysis::Answer| {
        let line = serde_json::to_string(answer).expect("an answer renders");
        if std::mem::take(&mut first) {
            outln!("{}", header.first(&line));
        } else {
            outln!("{line}");
        }
    };
    let mut reader = weaver_analysis::FieldReader::new(address.clone(), run.clone(), &mut emit);
    let (drained, inputs) =
        weaver_analysis::input::drain_opened(&[record.as_str()], sources, &mut reader);
    match drained {
        // A refusal after the first answer left closes what it wrote, with
        // `feeds` as far as the reading drained, per `weaver-analysis-Spec`
        // section 5 as of 2026-12-21.
        weaver_analysis::Drained::Refused(why) => {
            if reader.answered > 0 {
                outln!("{}", inputs.closing_line());
            }
            return refused(why);
        }
        weaver_analysis::Drained::Exhausted => reader.finish(),
        weaver_analysis::Drained::Stopped => {}
    }
    // **A missing election and a missing position are two refusals**, told
    // apart by whether any field landed at all: the record says which.
    if !reader.seen_field {
        return refused(match reader.elected_depth {
            Some(depth) => format!(
                "the record elected the field at depth {depth} and holds no model.field event"
            ),
            None if reader.diagnostic() => {
                "the record holds no model.field event: the field was not elected for the \
                 replay"
                    .to_string()
            }
            None => "the record holds no model.field event: the field was not elected at its \
                     load"
                .to_string(),
        });
    }
    if reader.answered == 0 {
        return refused(match run {
            Some(run) => format!(
                "the record holds no field at {}:{} in run {run}",
                address.turn, address.position
            ),
            None => format!(
                "the record holds no field at {}:{}",
                address.turn, address.position
            ),
        });
    }
    // **The field's header is written before its input's end**, so what the
    // envelope showed rides a closing line, per `weaver-analysis-Spec`
    // section 5 as of 2026-12-21.
    outln!("{}", inputs.closing_line());
    say_held(&inputs, &inputs.dropped().names());
    std::process::ExitCode::SUCCESS
}

/// The file's default spread, per Spec section 5 as of 2026-09-04.
const DEFAULT_SPREAD: usize = 8;

/// A file's length and modification time, the identity the two reads of
/// the default spread are held to, or nothing where the path does not stat.
fn file_identity(path: &str) -> Option<(u64, std::time::SystemTime)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
}

/// Whether a path names a FIFO, which is how a reading learns it is
/// draining rather than reading a record that stands still.
fn is_fifo(path: &str) -> bool {
    use std::os::unix::fs::FileTypeExt;
    std::fs::metadata(path)
        .map(|m| m.file_type().is_fifo())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use weaver_analysis::signals::{GenerationSummary, Point};

    /// **No preload is named that would refuse its inputs for their size**,
    /// and an input that the replay does not need is not counted.
    ///
    /// Perturbation: ask nothing of the sizes, or count every input, and this
    /// fails.
    #[test]
    fn a_plan_names_no_input_that_a_preload_would_refuse() {
        const RECORD: &str = include_str!("../tests/fixtures/serving-source.ndjson");
        let run = "2026-08-29T21:50:19.925Z-karl-93ebb51980edc046";
        let other = RECORD.replace(run, "r-other");
        let whole = |path, text: &str| {
            weaver_analysis::input::unwrap_uncounted(path, text.as_bytes().to_vec()).unwrap()
        };
        let mut records =
            super::Records::of(vec![whole("a-run", RECORD), whole("another", &other)]);
        assert_eq!(records.bound, super::PRELOAD_BOUND);
        let mut plan = |bound| {
            records.bound = bound;
            records.plan(run, "t-2", "again".to_owned(), "0", &[0])
        };
        let size = RECORD.len() as u64;
        assert_eq!(plan(size).unwrap()["state"], "ready");
        let refused = plan(size - 1).unwrap_err();
        assert_eq!(refused.reason, "record_past_bound");
        let why = format!("the input a-run holds {size} bytes");
        assert!(refused.why.contains(&why), "{}", refused.why);
    }

    /// **An absent member is omitted at the wire and the sentinel is sent**,
    /// per `weaver-analysis-web-contract` sections 2.2 and 7: a reader tells
    /// a member never sent from one sent empty, which null would blur.
    ///
    /// Perturbation: render the option directly, so `None` becomes null,
    /// and the omission assertions fail. Watched under exactly that change.
    #[test]
    fn absent_members_are_omitted_and_the_sentinel_is_sent() {
        let sent = serde_json::to_value(&GenerationSummary {
            turn: Some("t-1".into()),
            perplexity: None,
            resident: Some(107),
            output_count: 11,
            weights_hash: Some(String::new()),
            ..GenerationSummary::default()
        })
        .unwrap();
        assert_eq!(sent["weights_hash"], "", "the sentinel crosses as sent");
        assert!(sent.get("perplexity").is_none(), "no perplexity, no member");
        assert_eq!(sent["resident"], 107);

        let older = serde_json::to_value(&GenerationSummary {
            turn: None,
            perplexity: Some(2.0),
            resident: None,
            output_count: 2,
            weights_hash: None,
            ..GenerationSummary::default()
        })
        .unwrap();
        assert!(older.get("weights_hash").is_none(), "never sent, no member");
        assert!(older.get("resident").is_none());
        assert!(older.get("turn").is_none());

        let point = super::render_point(&Point {
            turn: Some("t-1".into()),
            ordinal: 3,
            token: 40,
            entropy: Some(1.5),
            surprisal: None,
        });
        assert!(point.get("surprisal").is_none(), "unelected, no member");
        assert_eq!(point["entropy"], 1.5);
    }
}
