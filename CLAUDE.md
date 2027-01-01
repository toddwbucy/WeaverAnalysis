# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this repository is

**WeaverAnalysis is the back end of the WeaverTools suite for a Weaver Web front end**
(the operator's ruling of 2026-12-02), one crate at the repository root, outside the
agent's boundary. It reads serving runs and drives diagnostic mode. It is ruled to run
as its own program on the Weaver Web host, started by Weaver Web, records in and
readings out, reaching the agent only through Weaver Web over admin-con. Its diagnostic
half derives a replay, writes its preload, and reads the diagnostic-trace that comes
back; both halves write their readings toward WeaverWeb. The binary's usage line names
the verbs (`README.md` is empty until release, on the operator's ruling of 2026-11-27);
`docs/weaver-analysis-PRD.md` is the charter and `docs/weaver-analysis-Spec.md` the
Spec, and section 6 of the Spec is the table of what is enforced and by which
instrument.

**The diagnostic half drives a diagnostic load.** The replay is what a diagnostic
binding runs: it re-executes a finished record by the record and needs no loop file, so
a Python-loop serving run's trace can be replayed (`derive`, `preload --diagnostic`,
then `read`, `compare` on its captures). It also cuts a run for playing on
(`preload --over-save-point`) and reads the result (`branch`). By the ruling, the
`lens` reading runs on the appliance, so model weights never come to the Weaver Web
host; `lens.rs` stays as built, and where its reading runs is open (Spec section 7).
**The crate dials nothing**: `preload <trace> -` writes its stream to standard output
for Weaver Web to carry, its report goes to standard error, and `tests/manifest.rs`
refuses any socket type named in `src/`. The road that carries it on to the agent is
WeaverAgent's (Spec section 4).

The tree was `crates/weaver-analysis` in the WeaverTools monorepo (now
`toddwbucy/WeaverTools-old2`) until 2026-09-30, when the suite split into
WeaverAgent (then named WeaverAgents, renamed 2026-10-02), WeaverAnalysis, WeaverWeb
and a suite repository. The split's 44 commits
are on the local `seed-history` branch, which is **never pushed**, and in the monorepo.
This repository opens at its own root commit. The suite-level `CLAUDE.md` one directory
up describes the four repositories together.

## Hard boundaries

- **No `weaver-*` dependency, no async runtime, no socket crate.** Spec section 1;
  `tests/manifest.rs` reads `cargo tree` and refuses all three. Both seams draw their
  vocabulary from the contracts, not from shared types. A shared type is a compile-time
  dependency of the interior and is what this crate exists not to be.
- **No crate depends on this one, and the workspace is exactly this crate.** The same
  test holds it.
- **It never sees weights and never touches a device.** What reaches it is what the
  record carried.
- **Do not edit the interior from here.** A gap in what the record or a contract carries
  is an issue on `toddwbucy/WeaverAgent`, one per interface question: what was
  measured, what is asked, which document would move.

## Commands

Pinned to `nightly-2026-02-13`, edition 2024. Keep `--locked` on every cargo command
that resolves; `fmt` takes no flag.

```sh
cargo build --locked
cargo test --locked                       # every test
cargo test --locked --test manifest       # the four leaf pins
cargo test --locked <name_fragment>       # one test by substring
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --check
```

`.github/workflows/ci.yml` runs these on every pull request and on main, as the jobs
`lint` and `test`.

Fixtures under `tests/fixtures/` are pinned outputs: `derived-surrogate.toml` is what
`derive` writes from `serving-source.ndjson`, held byte for byte by the driver test.
One other tree reads it by path: the suite repository's determinism-matrix grammar test,
through `WEAVER_ANALYSIS_DIR`, else a sibling `../WeaverAnalysis` checkout. Changing it
changes that test too. WeaverAgent keeps its own copy and reads nothing from here, on
the operator's ruling of 2026-10-05.

**Weaver Web builds its own binary** from a commit of main that its
`install/weaver-analysis.sh` pins. No other tree looks for a built binary here.

To exercise the binary rather than its tests, `target/debug/weaver-analysis` with no
arguments prints the usage line; `read tests/fixtures/diagnostic-certified.ndjson`
answers `certified`; `derive tests/fixtures/serving-source.ndjson --as s --devices 0`
prints a declaration. A live serving trace from a WeaverAgent box is
refused by `read` (not a diagnostic-trace) and, when it holds several runs, by `derive`
(`MemberDisagrees` naming the two runs) until `--run <run>` picks one. Read a refusal before treating it as a defect:
each names its ground.
`compare-runs tests/fixtures/two-loads.ndjson` answers `identical`: it is WeaverAgent's
real two-load record, copied byte for byte and held by its sha256 in `tests/runs.rs`.
The two `chat-lines-*.ndjson` fixtures are WeaverAgent's, a made-up run of Chat and what
its tee wrote of it, copied byte for byte and held by their sha256 in `tests/carried.rs`.
The two `recording-*.ndjson` fixtures are socket recordings of WeaverAgent's trace
contract test, copied byte for byte and held by their sha256 in `tests/recordings.rs`,
which decodes each to a run's file; a recording is not itself a run's file, and every
verb refuses it as neither form.
`s121-config1-scores.jsonl` is WeaverTrain's scorer's real output for one configuration of
the baseline `bar` judges against, copied byte for byte and held by its sha256 in
`tests/bar.rs`.
`failures <failure-text>` sorts a scored run's failed tasks by class from a closed table
(Spec section 10). It has no fixture: every record in `tests/failures.rs` is written
for the tests, and no line of a real failure text enters the tree.

Cargo writes diagnostics to stderr, so pipe with `2>&1`; a crate that fails to compile
emits no `test result` line at all. Check the exit status where the answer matters.

## How we work

The Planner, one Executor for each repository and the operator (Todd) close every loop.
The Planner plans and reviews. The Executor writes each act as a small **draft**
against the base branch of a stack, and one draft carries the stack to `main`. The
Executor never undrafts or merges. The Planner merges a child into its base, and
undrafts the stack when it passes, which starts the outside review. Only the operator
merges to `main`. Nobody pushes to `main` after the root commit. Every pull request
body carries `Implements: <Spec> <sections>`, and each named section gets one verdict:
conforms, drifted, better way, or Spec gap. Where code and the Spec disagree, the same
act changes whichever is wrong.

Issue and pull request numbers in inherited code and documents (`#628`, `#545`, ...)
are `toddwbucy/WeaverTools-old2` numbers. Open issues were transferred to
`toddwbucy/WeaverAgent` on 2026-09-30; the old #515, which straddles the harness and
this crate, is WeaverAgent #13.

## Inherited documents, and what is unsettled

- The four documents at the top of `docs/` began as byte-identical copies of files that
  also stand in WeaverAgent under `docs/crates/weaver-analysis/` and
  `docs/crates/contracts/`. They have diverged since (#9): acts here edit this
  repository's copies only. **Which copy is authoritative was settled for the two
  contracts on 2026-12-30**: `weaver-analysis-web-contract` is this repository's, and
  `weaver-analysis-state-contract` is WeaverAgent's, whose copy the one here follows. For
  the PRD and the Spec it is not settled. Say in any act that edits one which it is.
- The Spec's `conforms:` headers and assertion records are kept and not maintained until
  release, per the suite's ruling of 2026-09-27. Files written to the Spec open with
  `//! conforms: analysis-<assertion>` lines naming the claims they are held to.
- House style: ASCII only, no em-dashes; absolute dates; each election's reasoning
  stated where it is made; superseded text removed, since git is the archive; commit
  subjects `code:`, `docs:`, `process:`. The canonical vocabulary is `trace` /
  `state management` / `memory`, on the operator's ruling of 2026-10-02.
- The repository is public. No commercial or strategy material and no single-operator
  versus multi-tenant distinction enters it.
