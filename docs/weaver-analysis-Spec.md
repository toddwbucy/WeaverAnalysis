# weaver-analysis - Spec

**Status:** MERGED. Cut 2026-08-27, the second Spec of the diagnostic leg. Code is
written against it under the gates of Working Process section 6.

**Date filed:** 2026-08-27
**Document ID:** `weaver-analysis-Spec`
**Parent:** `weaver-analysis-PRD`
**Editorial:** Per the Working Rules.
**Landing PR:** #731

---

## 0. What this document is

The representation of the driver `weaver-analysis-PRD` charters: how it parses a
finished record, what it projects across the preload seam, and how it reads the
record a replay makes. It is written against that charter, against
`weaver-analysis-state-contract`, against `weaver-analysis-web-contract` for the
shape the signals reader's summary crosses in, and against `weaver-diagnostic-Spec`
for the record it reads, and it develops no rationale of its own.

**What the charter left here is named there.** Section 4's closing cell owes this
document the driver's shape and the parser's, and says the certification's
mechanics are not among them: that comparison belongs to the loop inside the run,
and what this document settles about it is only how this crate elects a null
replay and reads the outcome.

**One cell it owed closed before this document opened.** How a diagnostic-trace
says it ended settled in `weaver-diagnostic-Spec` section 3.3 on 2026-08-27, which
is what makes section 5's gate writable at all: a driver that could not tell a
finished record from a truncated one could hold this shape and not use it.

## 1. The crate

**The back end for every serving run, as of 2026-12-02**, per `weaver-analysis-PRD`
section 1 and the operator's ruling of that date. Its readers of a serving record take a
trace copy and write their readings as JSON lines for a Weaver Web front end to draw. The
claims below hold for that half unchanged: no internal dependency, no runtime or socket
crate, and no listener. The diagnostic half stands beside it as chartered and drives a
diagnostic load, below.

**Layout.** One module per obligation, re-exported at the root.

    src/main.rs       the verbs: what each takes, what it says, and what `preload` lost
    src/lib.rs        re-exports, and nothing else
    src/input.rs      the inputs a verb reads, by path or standard input, sections 1, 2, 5
    src/feed.rs       the feed's envelope, a run's file from Weaver Web's store, section 2
    src/record.rs     the parse of a serving record, section 2
    src/refusal.rs    the fixed word of a refused ask, section 5
    build.rs          the commit that the version names, section 5
    src/project.rs    the election and the projection, section 3
    src/selection.rs  the recorded rule and preflight, sections 3 and 4
    src/lineage.rs    the lineage chain an ordinary preload rebuilds along, section 4
    src/declare.rs    the declaration derived from the record, section 3
    src/preload.rs    the preload seam's sender, section 4
    src/reading.rs    the diagnostic-trace's parse and the gate, section 5
    src/lens.rs       the lens artifact, loaded and applied, section 5
    src/capture.rs    a capture's columns and their comparison, section 5
    src/source.rs     what loaded a replayed run, read from that run's record, section 5
    src/field.rs      a position's field, read from the record, section 5
    src/stream.rs     the drain, one road under every reader, section 5
    src/signals.rs    the per-position series, read on the drain, section 5
    src/dropped.rs    the members a record holds that the crate does not know, section 2
    src/exact.rs      a member with its numbers whole, for a comparison, section 5
    src/deposit.rs    the explicitly named device and code identity, section 5
    src/runs.rs       two serving runs compared, read on the drain, section 5
    src/inventory.rs  the runs a record holds, listed on the drain, section 5
    src/header.rs     the header every reading's first line carries, section 5
    src/transcript.rs one run's turns, messages and generations in order, section 5
    src/turns.rs      whose each turn is, the loop's or the unload's own, section 5
    src/acts.rs       the admin acts a record carries, with their times, section 5
    src/clear.rs      where a `state.clear` stands, section 8.3
    src/bar.rs        the bar judge, a harness run's replies against its bar, section 9
    src/failures.rs   the failure sort, a scored run's failed tasks by class, section 10
    src/cells.rs      the cells of an experiment, compared task by task, section 11
    src/stages.rs     a turn's stages toward a docs lookup, on the drain, section 12
    src/changes.rs    what came of a loop's change of a row, section 8.9
    src/chat.rs       a conversation, exchange by exchange over its runs, section 13
    src/page.rs       that conversation as a page for a person, section 13
    src/shown.rs      whether a found row stood before the model, section 13.1
    src/marks.rs      what a person says of a turn, tied to its record, section 14
    src/replay.rs     what a replay of one turn is fed and whether it can work, section 15
    src/lost.rs       where a run's state stopped receiving its events, section 16
    src/result.rs     what a replay of a marked turn came to, section 17
    src/unsure.rs     how unsure the model was in one turn, section 13.2
    src/calls.rs      a conversation thinned to the calls of one tool, section 13
    src/ran.rs        what each output of a turn ran on, section 13
    src/over.rs       a preload cut at a save point of its run, section 4
    src/branch.rs     a run that plays on beside the run it was cut from, section 13
    src/herobench.rs  one game of a benchmark, read from its messages, section 18

One row for `build.rs`, and one for each file of `src/`: `src/lib.rs`, the modules it declares
beside itself, and `src/main.rs` as the one bin target. **A test holds the listing to the
tree** (`tests/layout.rs`), as of 2026-12-31. The listing names existing files, per the convention
`weaver-coordinator-Spec` section 1 states. Sections 3 and 4 argue the selection and
preflight, and section 5 argues the deposit reader.

```graph
node: analysis-the-layout-names-each-file
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-the-layout-names-each-file
```

**The diagnostic half drives a diagnostic load.** Diagnostic mode is a mode of the same
agent, chosen at load: the gate is shut, and the agent's only input is its previous
trace, preloaded. The replay is what a diagnostic binding runs, re-executing a finished
record by the record and needing no loop file, per WeaverAgent's
`diagnostic-replay-loop` section 1. The harness refuses a loop file named under a
diagnostic binding and nothing more, so a Python-loop serving run's trace can be
replayed. The diagnostic declaration of `declare.rs`, the diagnostic projection of
`project.rs`, the diagnostic-trace that `reading.rs` gates, and the captures that
`capture.rs` reads all serve that load. **This crate drives the replay, and
playing on from a cut with a changed message**, as of 2026-12-30 (section 4). The cut at a
turn into a new session is a replay of a prefix. **The ordinary preload is
the driver half of the operator's offline save-point builder**, which rebuilds state
from a record through the same door and writes a save point a load restores, per
`weaver-state-Spec` section 3. It lands what a restore to the same position holds,
following the lineage the record names (section 4), save a declared table's rows, which
that section's rebuild does not stand in this act (section 8.3). So under a laid schema
the builder writes no save point a serving load restores until the preload seam carries
the schema, and a serving load refuses one that stands no declared table
`schema-mismatch` (`weaver-state-Spec` section 3). `weaver-analysis-state-contract` names
that builder.

**Where it runs, ruled 2026-12-02 and reached 2026-12-03.** On the same design, this
crate runs as its own program on the Weaver Web host, started by Weaver Web, records in
and readings out, and reaches the agent only through Weaver Web over admin-con. Every
verb that reads a record accepts it on standard input as `-`, but three. `lens` does not, its
reading running on the appliance by the same design (section 7), and `replay-plan` and
`replay-result` take paths alone (sections 15 and 17). `preload` writes its
stream to standard output for Weaver Web to carry, and **this crate dials nothing and
listens nowhere**. The road on to the agent is WeaverAgent's, and is built (section 4).

**Standard error may hold more than one line, and the first line keeps its meaning**, on
the planning seat's ruling of 2026-12-24. This holds for every verb. A verb's reading
goes to standard output. What a verb said on standard error before that date is still
the first line there: a refusal's typed line, `preload`'s report (section 4) and
`signals`' spikes (section 5) among them. A line added since comes after it, one JSON
object on a line of its own, told by its member, as the `dropped` line of section 2 is.
So a caller that reads the first line reads what it read before, and a caller that reads
the whole stream reads each line by its member and passes over one it does not know.

**The trace reaches this crate from Weaver Web's store, as of 2026-12-21.** Since version
11 of `weaver-admin-operator-contract` (section 8.5, the operator's approval of
2026-12-17), the agent's trace is no file on the agent's machine. The admin service
streams each line to Weaver Web, numbered and chained, and Weaver Web's catcher writes
one file per run, each line as it was received (`weaver-web-Spec` section 7.11). This
holds for a diagnostic binding's run as for a serving one, since both trace on the same
feed.

**Weaver Web passes one or more run files as path arguments, in feed order, opened
read-only**, on the answer of 2026-12-21. Whether a path names the store's own file or a
copy is Weaver Web's side. This crate never finds a file itself, reads no catalog and
opens no database.

**Which verbs take several files:**
- **One run's file:** `signals`, `field`, `read` and `derive`, each reading one run.
- **One capture, by path alone:** `lens`, which takes no `-`, wherever its reading runs
  (section 7).
- **One or more, in feed order, read as one record:** `runs`, `acts`, `transcript`,
  `chat`, `stages`, `branch`, `herobench`, `mark` and `preload`. `marks` and `replay-plan`
  take them after the path of the marks, and `replay-result` after the replay's own file.
  - A session's runs lie in several files, and `preload --through` cuts across them.
  - `preload`'s operands are its inputs and then `-`, the output: `preload <trace>...
    -`. Its last operand is the output, and every one before it an input. `-` as an
    input is standard input, and stands only as the sole input: `preload - -`.
  - Each file's envelope is checked on its own (section 2), and the events follow in
    the files' order.
  - Each file's lines are its own, as of 2026-12-21. A bare record whose last line has
    no newline ends that line at its file's end, and the next file opens a line of its
    own, so no two files' lines are read as one.
  - The reading verbs' header names each file in `records` and in `feeds`. `preload`
    writes no header, so its report on standard error carries `feeds`.
- **One or two:** `compare-runs` takes a run's file for each side, or one bare record
  holding both runs, as `two-loads.ndjson` does.
- **Two, and one or two beside them:** `compare`, a capture for each side, and after
  `--source` the record of the run that was replayed, one for both or one for each in their
  order (section 5, as of 2026-12-31).
- **None:** `bar` reads no record. It takes a manifest naming a harness run's replies
  and their scores (section 9). `failures` reads none either. It takes the path of one
  failure text (section 10). `compare-cells` reads none: each of its operands names
  a cell and its scoring file (section 11). `mark-kinds` takes no operand (section 14).

The usage line names these counts, as of 2026-12-21.

**A bare record is read on either road**: the recorder's lines with no feed envelope.
That covers this repository's fixtures, the evidence from before version 11, and the
measurement drivers' output.
- **A path** may name either form, and the first line of either form decides which
  (section 2).
- **Standard input** is read by the same rule, so its first line of either form decides,
  and it stands only as the sole input.

Section 2 states the feed's parse, and section 5 what a reading says of it.

**Edition and toolchain.** Edition 2024 on the pinned nightly, no nightly feature
used.

**The dependency set is five crates and no internal one.** `serde` with `derive`, and
`serde_json` with `raw_value`, which sections 2 and 3 elect for carrying a payload's
elected values as the record spelled them rather than re-encoding them, `safetensors`,
which section 5's reading elects to open the lens artifact and the weights its
unembedding needs, `sha2`, which the same section's identity check elects to recompute
the digest a manifest names, and `toml`, which section 3's derivation elects to write
the declaration the operator loads. **Neither of the first two additions is an engine**:
one maps a file and answers tensors, the other answers a digest, so what enters this
crate is a parser for the container section 3 elected and the arithmetic that checks an
identity, with no inference runtime - which is the whole reason that election named a
format both sides of the boundary can read. `safetensors` is the crate `weaver-spu`
links for the native backend's weights and `sha2` already stands in this workspace's
resolved tree, both vetted here rather than newly admitted. **The digest is not
hand-rolled**: an identity check written here would be this crate's approximation of a
standard, and a wrong one would refuse good artifacts or admit bad ones. **The
declaration is not hand-written either**: `toml` is the crate `weaver-types` parses the
declaration with, taken here with its writer and without its parser, so the derivation
builds a typed value, the crate writes every string's escaping, and no member crosses as
hand-written text. Its tests take the parser to read a derived declaration back.

**No `weaver-*` dependency at all, and the negative is the boundary in the
manifest.** This crate stands outside the agent, per the charter's section 1, and
both of its seams draw their whole vocabulary from documents rather than from
types: `weaver-analysis-state-contract` draws the election and the distillate from
`weaver-coordinator-state-contract` and the event names from `weaver-trace`, and every
one of those crosses this crate's wire as JSON the record already spells.
`weaver-analysis-web-contract` draws the same way from papers of its own, one of
them `weaver-types-Spec` section 4.4 for the resident count, and **a draw from a
floor crate's paper is a draw from a document**: what crosses is the number the
record spells and never that crate's type, which is why the floor draw is an
instance of this claim rather than the exception to it. Linking any of them would
make an outside consumer a compile-time dependent of the agent's interior, which is
the coupling the boundary exists to prevent, and would buy nothing: the parse shares
no code with the writer by the charter's own election.

```graph
node: analysis-no-internal-dependency
kind: assertion
tag: manifest

edge: asserts
from: weaver-analysis
to: analysis-no-internal-dependency

edge: grounds
from: analysis-no-internal-dependency
to: axiom-floor-is-vocabulary-behavior-is-socket
```

**No async runtime and no socket crate in the resolved tree, and no socket type named in
this crate's source**, the floor Specs' build-time `cargo tree` assertion read here for
a different reason, with a second instrument beside it. This crate opens no socket at
all, as of 2026-12-03: its preload writes to standard output and Weaver Web carries it,
so it needs no client, the standard library's or any other. **The different reason is
why this record carries no `grounds` edge where the floor's and `weaver-diagnostic-Spec`
section 1's do.** Theirs hold because a socket crate would be a capability those crates
must not have. This crate dialed the state port of section 3 itself until 2026-12-03, so
the pin was a dependency election over which client did the dialing, and an election
between two ways of doing the same permitted thing reads the same under every invariant.
The dial has since moved to Weaver Web, and the pin stays an election: what it guards is
that no socket capability returns by a dependency. `tests/manifest.rs` reads the
resolved tree for the crates, and its `the_source_names_no_socket_type` reads this
crate's own source for the standard library's socket types (`UnixStream`,
`UnixListener`, `UnixDatagram`, `TcpStream`, `TcpListener`, `UdpSocket`), which no crate
pin can reach.

```graph
node: analysis-no-runtime-no-socket-crate
kind: assertion
tag: manifest

edge: asserts
from: weaver-analysis
to: analysis-no-runtime-no-socket-crate
```

**No crate depends on this one, of any kind**, on the operator's condition of
2026-09-26, first stated for this crate staying in the monorepo when `weaver-web` left
it and kept when this crate left in turn on 2026-09-30. The claim above keeps the
interior out of this crate. This one keeps this crate out of the interior, so it stays
a leaf, which is what let it become its own repository without any member's build
changing. The crate is now the whole of its workspace, and the instrument reads that as
the fact it is: `tests/manifest.rs` asserts the workspace resolves to exactly this crate
at the repository root, and reads cargo's declared dependencies of every member rather
than a manifest's text, so a dependent that arrived by any route, normal, build or dev,
direct or renamed, target-qualified or optional, would be a refusal rather than a member
the read never saw. The record carries no `grounds` edge: the condition is the
operator's for where this crate lives, not an invariant of the agent.

```graph
node: analysis-no-crate-depends-on-it
kind: assertion
tag: manifest

edge: asserts
from: weaver-analysis
to: analysis-no-crate-depends-on-it
```

**It binds no listening port and holds no server.** The charter's section 2 has
this crate governing nothing inside the agent, with the harness holding no channel
to it and no behavior conditioned on its presence, and the absence of a listener is
what makes that true rather than merely asserted: a driver that listened would be
reachable, and a consumer the agent cannot reach is the structural claim this
crate's position rests on.

**The instrument is review, and what the manifest reaches is named beside it so
the two are not confused**, on the reason its sibling's compile-fail set gives: a
compile-fail doctest buys an absence from a crate's own surface,
naming a call that crate does not offer, and binding a listener is `std`'s call
rather than this crate's, so no doctest can refuse it. What the manifest reads is
that no socket crate stands in the resolved tree, which is the same assertion above
read for this claim's sake. **Since 2026-12-03 the residue is watched too**: binding a
listener means naming `UnixListener`, `TcpListener` or `UdpSocket`, and
`the_source_names_no_socket_type` refuses any of them in this crate's source. What stays
review's is a listener reached by some other road than those names, named here rather
than claimed as bought.

```graph
node: analysis-binds-no-port
kind: assertion
tag: review

edge: asserts
from: weaver-analysis
to: analysis-binds-no-port
```

## 2. The parse

**The read types are this crate's own and share no code with the writer.** The
charter's section 3 elects that separation and calls it the boundary working as
intended, so this crate spells the envelope and the payload members it reads rather
than importing them. **`weaver-trace-Spec` section 3 is authoritative for every
shape spelled here**, and a divergence is a defect against it per G5, which is the
same arrangement the charter states from its side.

**The parse is envelope-first and payload-lazy.** Every line yields its envelope
eagerly, that being what the projection groups and orders by, and a payload is held
as raw text until a key path is read out of it. That is what lets an elected value
cross this crate byte-identical to what the record spelled, per section 3, and it
is the same reason `weaver-trace`'s tee holds a payload as raw text on the other
side of the same wire.

**What is joined by place is joined within one generation**, as of 2026-12-30. The record does
not name the generation of a line, so a reader joins a request, an output and a measurement by
what stood last in the turn. A line may be missing though no break is said, since a decode that
failed leaves an output with no request and no measurement. So no reader joins an output to a
measurement over a `load` or a `model.request`, nor a request over a `load`, a second output or
a measurement, nor gives a decode an output that a request follows. What then has no line of
its own is absent or refused, and never another's:
- `replay-result`, `chat --unsure` and `chat`'s `ran_on` leave out the words or the names;
- `chat`'s `answer` names no `output`;
- `signals` gives an entry without the request's sampling, and refuses a late `load`;
- `compare-runs` refuses the pair, and a late `load`;
- `field` counts instead, since a generation's fields land before its request (section 5).

**Semantic readers skip unknown kinds and members.** Unknown content cannot
become a request or measurement, decide diagnostic pairing, or influence an
interpretation that does not read it. The record carries no version marker,
per `weaver-trace-PRD` section 6. This is the existing semantic-skip claim.

```graph
node: analysis-parse-skips-the-unknown
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-parse-skips-the-unknown
```

**An event line is one JSON object, as of 2026-12-24**, and so is every member this
crate reads into a struct of its own: a load's `lineage` and its `tee` with each entry
of `keys`, a `score`'s verdict with its `ratio`, each candidate of a `model.field`'s
`ranked`, and an `admin.act`'s record (section 5). A JSON array is none of them,
whatever it holds. Until that date a reader took one by position. Each envelope was a
derived struct, and `serde` reads a struct from a sequence as well as from a map,
element by element in the order the members are declared. So the line
`["2","s","r","t-9","turn.started",{}]` read under `runs` as an event of a run `r`, and
`runs` wrote a second run. Which array read so differed by reader, each envelope
declaring its own order: that of `src/inventory.rs` and `src/signals.rs`, and that of
`src/transcript.rs`. `src/record.rs` took none, since its envelope was flattened and a
flattened struct is read as a map. Each such type now asks its input for a map
(`object_only` in `src/record.rs`), wherever the type stands: at the top of a line, as
a member, or as an element of a list.

**An array line is a line that is not read, as a line that is not JSON is.** What a verb
does over one is what it does over any other (below), road by road:
- in a bare record no reader reads it, and it is not counted on the `dropped` line. A
  verb that compares refuses, and every other goes on and says the line was passed over;
- in a run's file an `event` body that is no object is an `unparsed` break, by the test
  `src/feed.rs` made of it before that date. So it is said, and a verb that reads no
  run across a break refuses.

So the readers and the `dropped` line agree that an array is no event.

**A line a verb's reader did not read is never passed over in silence, as of
2026-12-26**, on the Planner's ruling of that date (issue #62). Such a line is one that
is not one JSON object, or one whose envelope the reader does not take: a member it asks
for that is absent, that is not a string, or that is given twice, a `turn` that is
neither a string nor `null`, or a `payload` given twice. Until that date the line was
skipped with nothing said, so two runs that differed by a turn whose lines did not read
answered `identical` under `compare-runs`.
- **A verb that compares refuses**, naming the input, how many such lines it holds and
  the number of the first: `compare` and `compare-runs`. What the record says there is
  not known, so a match would be of what was left. It refuses before it counts or picks
  runs, since the line may be of any run, one `--runs` does not name among them. The
  refusal is an `analysis_refusal`, as `compare`'s over a break is.
- **Every other verb that reads a record goes on**, and says in one line on standard
  error, after its report and before the `dropped` line, each input that held one:

      {"passed_over":[{"input":"r.ndjson","lines":2,"first":7,"cut":19,"sentence":"..."}]}

  `lines` is how many and `first` the number of the first, both absent where the only
  one is a last line cut short, and `cut` is that line's number, absent where there is
  none. Those verbs are `derive`, `preload`, `read`, `runs`, `acts`, `transcript`,
  `chat`, `stages`, `signals`, `field`, `lens`, `branch`, `herobench`, `mark`, `marks`,
  `replay-plan` and `replay-result`. Standard output and the status are as they
  were, and a refusal says no such line, as it says no `dropped` one. A verb that stops
  before its input's end says the lines up to there.
- **A last line cut short is told apart**: the input has no newline at its end, and what
  stands of the line is the beginning of a JSON value and no whole one, or ends inside a
  character. The input "ends in the middle of a line", in those words from either kind
  of verb. A copy taken while the record was being written ends so. A record cut inside
  a character refused under every verb until that date, as not UTF-8, and one that holds
  other bytes that are not UTF-8 refuses still. A last line that is whole and has no
  newline reads as before.
- **A number is the line's place in the input**, counted from 1 over every line of it,
  the envelope's own among them in a run's file, as a break's position is.
- **A blank line is none of these**: it holds nothing. **Nor is a line of a run's file
  that its check did not hand on**, which is a break and is said as one.
- **What a line is asked is what its verb's reader asks.** An event with no `session`
  is read by `runs` and is a line not read under `compare-runs`, which refuses on it.
  Under a verb that goes on it is counted here and, by its kind, under `(no session)`.
- `bar`, `failures` and `compare-cells` read no record. Each has its own rule for a line
  it does not read (sections 9, 10 and 11).

**A member no verb reads never loses the line, as of 2026-12-26.** Each reader's envelope
names the members it reads and passes the rest by unparsed. That of `src/record.rs` was
flattened until that date, which makes `serde` hold every other member as a value first,
so a `wall_ms` of `1e999` lost the event; and it named a `subsystem` nothing read, which
lost the event where it was no string.

```graph
node: analysis-a-line-not-read-is-said
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-line-not-read-is-said
```

**What was skipped is said, as of 2026-12-24, in `src/dropped.rs`.** A verb that wrote its
reading says on standard error what its inputs held and this crate does not know, each by
its kind and its key path with a count, in one line after any other it writes there:

    {"dropped":[{"kind":"flush","path":"payload.extra","count":2}]}

Nothing of it is read, placed or interpreted, and nothing is written where nothing is
dropped. Standard output and the exit status are as they were.

**Known and not read is not dropped.** The list is the crate's and one for every verb,
`KNOWN` in `src/dropped.rs`, so a member `acts` does not read and `signals` does is
dropped by neither. It holds what some verb reads and what this Spec names and leaves
unread on purpose: the envelope's `subsystem`; `boot`, `command`,
`inputs` and `uid` of an `admin.act`; a load's `schema`; the `account.organ` of a `fault`;
and the whole of a `save_point` and a `tool.return_rejected`. A member an act begins to read, or decides not to, joins the
list in that act. A member this crate splices whole, or that a rebuild carries whole, is
known with all beneath it, but for a load's `composer`. **The composer is known by its
`binary`, its `file` and its `sha256`, and any other member of it is named**,
`payload.composer.runtime` say, as of 2026-12-26, on the Planner's ruling of 2026-12-24.
`runs` splices it whole and both comparisons hold every member of it to agree (section
5), but no verb knows what another member means, and one the agent adds should not pass
unseen. Until that date it was known whole.
**A load's `loops` joined the list on 2026-12-24**, in
the act that began to compare it (section 5, the laid-loop rule), **by the four members
the agent writes of an entry**, as of 2026-12-26: `loops[].name`, `loops[].file`,
`loops[].sha256` and `loops[].max_decodes`, where `[]` is the step to a list's elements.
So a member the agent adds to an entry is named, `payload.loops[].runtime` say, on the
Planner's ruling of 2026-12-24 that none should pass unseen. Both comparisons still hold
every member of an entry to agree. A `loops` that is no list is `payload.loops(shape)`,
and an entry that is no object `payload.loops[](shape)`. A key a record spells `loops[]`
is not that step, is not known, and is written `loops\[]` (below).

**A key that holds a `.` is not known, as of 2026-12-24.** A known path steps by `.` from
one object's key to the next, as every key path this crate reads does (`value_at` in
`src/record.rs`): `stop.max_tokens` is the `max_tokens` of `stop`. So a member spelled
`stop.max_tokens`, one key holding the `.`, is read by nothing, and it is named with what
is beneath it, as are members spelled `adapter.scale` and as the two `timings`. Until
that date the walk asked the list of the keys joined, and passed such a member over
without a word. The list is not asked of such a key at all, which is the rule a preload's
carried paths already kept (below). Such a member has a path of its own, told from the
nested one's by its escape (below).

**How each is named.** A path runs from the event's own members, so a payload's begins
`payload.`, and what is beneath a member that is not known is named too, four levels in
all, with `[]` for an element that is an object or an array. An event of a kind that is
not known is `(line)`, and its members are not named. The count is of occurrences over
the lines the reading drained, whichever run they are of. **The members of a run's
file's own envelope are not covered**: `feeds.unknown` counts its bodies of a kind not
known, and a member added to a known body is not said.

**A key is written so that it is never read as the path's own, as of 2026-12-24.** A
path steps by `.`, and its marks are `*`, `[]`, `(shape)`, `(line)` and `(no session)`.
A key of a record may be spelled as any of them, or hold a `.`. So a `\` is written
before each `\`, `.`, `*`, `[` and `(` that a key holds, and every other key is written
byte for byte as the record spelled it:

| The record's key | Its name in a path |
| --- | --- |
| `a.b` | `a\.b` |
| `*` | `\*` |
| `q[]` | `q\[]` |
| `r(shape)` | `r\(shape)` |
| `(line)` | `\(line)` |
| `back\slash` | `back\\slash` |
| `resident_before` | `resident_before` |

A reader of the line reads a path from its start: a `\` gives the character after it
as the key's own, and any other `.`, `*`, `[` or `(` is the path's. The line is JSON, so
each `\` of a path stands in it as JSON writes one, doubled. Until that date a key was
written as spelled. `{"a.b":1,"a":{"b":2}}` gave two rows of the one path `payload.a.b`
(this repository's issue #53), and members spelled `*`, `q[]`, `r(shape)` and `(line)`
gave rows that read as the names past a bound, an element, a shape not known and an
event of a kind not known (issue #54). Each choice, with its reason:
- **An escape, and not one reserved name for every such key.** The line is there to
  name what the writer added, and a key spelled with a mark is as likely a mistake as
  any other. One name for all of them would say that some such key stands and not which.
- **Every key holding one of the five is escaped, and not only a key that spells a
  whole mark.** The rule is then one sentence, a reader needs no list of the marks to
  read a path back, and a mark added later that opens as these do needs no new rule.
- **A `]` and a `)` are not escaped.** Each mark opens with `*`, `[` or `(`, so no mark
  is read where its opening is the key's own.
- **A key that is escaped is never a known member, and the list is not asked of it.**
  `KNOWN` spells a member by its keys joined with `.`, with `[]` after a key whose list
  it steps into (above), and none of its keys holds one of the five
  (`no_known_member_needs_the_escape`). Asked of the list, a key holding a `.` would
  spell another member's path, and one spelled `loops[]` the step to the entries of
  `loops`. A preload's carried paths are matched against the
  key as the record spelled it, since that is how `value_at` reads one: a member
  spelled `q[]` under an elected path `q[]` crossed and is not named.
- **The bound on a key's length counts the key and not its escapes** (below), so a key
  that was named before that date is named still.
- **A kind not known is written the same way in `kind`, but for its `.`**, which a kind
  holds by its form and which is no step there. A kind spelled `*` is `\*`, and is not
  the kinds past a bound.

**A key given twice in one object is one member, the last, as of 2026-12-24.** A reading
through a map keeps the last: a map read by `serde_json` holds the last value given under
a key, and `value_at` reads a key path through such a map. A reading into a struct
refuses a member of its own given twice, as a `load.tee` with two `all_kinds` is
malformed and a line with two `payload`s is no event. The walk keeps the last. So of
`{"novel":1,"novel":2}` the `2` is the member and the `1` is none, and the walk reads
each object so:
- the member is counted once, and what is named beneath it is the last value's;
- a member known beneath it is of the shape its last value has;
- under a path a preload carried, what crossed is the last, so where only an earlier
  value held the path's member, the last is named with what it holds;
- the member stands where its last value stands, the earlier ones being no members, so
  the order in which names are first read is the order of the members read;
- a member of the envelope that is not known and is given twice is one member too.

A verb that compares refuses a key given twice in what it compares (section 5).

Until that date the walk counted each, `payload.novel` with a count of 2 on one line,
and under a carried path took both as crossed where one did (issue #53). The line does
not say that a key stood twice.

**The kinds named `(line)` stay named, and none is left unread on purpose today**, on the
planning seat's ruling of 2026-12-24. An event of a kind `KNOWN` lacks is said each time
one lands, so a reader of the line sees what the record holds and no verb reads. The
kinds the trace contract names and this crate does not read yet, read from
`toddwbucy/WeaverAgent` at commit `acb26b1` on 2026-12-31:
- of the 41 kinds `weaver-trace-Spec` section 3 lists in `Kind`, five:
  `session.closed`, `classify.request`, `classify.output`, `model.unrecovered_call` and
  `state.filtered`;
- of the serving vocabulary that crate keeps apart until its cutover
  (`crates/weaver-trace/src/serving/registry.rs`, the registry `state-copy/1`), fourteen
  more, none of which `weaver-trace-Spec` names at that commit: `loop.instruction`,
  `sort.decision`, `state.sort.measurement`, `step.outcome`, `plan.event`, `plan.break`,
  `state.plan.measurement`, `state.mark`, `state.mark.position`, `state.placement`,
  `input.offered`, `state.flow`, `state.store.measurement` and `ste100.result`.

`KNOWN` holds the other 36 of the 41, and four that list lacks: `replay.opened`,
`replay.closed` and `residual.column`, which are the diagnostic record's, and
`tool.return_rejected`, which the serving vocabulary holds. A kind joins `KNOWN` in the
act that begins to read it, or that decides not to. `tool.call.started` and
`tool.call.completed` joined on 2026-12-26, when `stages` began to read them (section 12):
the start's `name` and `arguments`, and the completion's `outcome`, `content`, `reason`,
`detail`, `partial` and `by`. So no verb names them on this line any more.

**A member in a shape that is not the one known is named `(shape)`, as of 2026-12-24.**
The crate knows every payload as an object, and knows some members only by a path
beneath them: the three of a load's `composer`, `stop.max_tokens` of a
`model.request`, the six of a `fault`'s `account`, and `adapter.scale` and the two
`timings` of a `model.measurement`. A payload that is no object, or such a member that is
no object, holds none of what the crate reads there, so the value was passed over
whole. Until that date the walk named nothing of it. It is named by its own path as
spelled, closed by the mark with no `.` before it, as `[]` closes an element's:
`payload(shape)` and `payload.stop(shape)`. Each choice, with its reason:
- **The path is the member's own, and the mark says why it is named.** The bare path is
  the name of a member that is not known. This member is known, and what is not known is
  the shape this record gave it.
- **One mark, whatever the shape**: a number, a string, a boolean and a list alike. The
  line holds names and counts and no value, and a reader finds the shape at the path.
- **Nothing beneath it is named.** What stands there is a value and no member, and a
  list's elements are data.
- **A `null` is not marked.** It holds nothing that was passed over and reads as the
  member absent, which is how the record writes one: a measurement's `adapter` is `null`
  for a base-only load (`weaver-trace-Spec` section 3). An empty object is of the shape
  known and names nothing either.
- **A kind known whole is known as an object too**, since the whole of a payload is its
  members: a `loop.ask` whose payload is a number is `payload(shape)`. The projection
  reads a payload by its members as well (section 3), so a payload that is no object
  never crosses a preload, and it is named of an event that crossed as its envelope, one
  of a kind not known among them.

**A line is counted where it is a record's event**: one object whose `sequence`, `run`
and `kind` are strings, each given once. That is the form a bare line is read by
(`src/feed.rs`) and the part every reader's envelope shares, so a line some reading
reads is a line that is counted. A `session` is not asked for: `runs`, `signals`,
`transcript`, `stages` and `chat` read a record written before the envelope carried one, and
each says what such a record holds. So do the verbs that read through `chat`'s reader. One envelope is kept for every verb and not one for
each road, because readers of two envelopes share one drain, as `runs` does with the
header's reader, and because the line says what the inputs held, which the reader a verb
chose does not change. So a verb whose reader asks a `session` names the members of a
line it passed over for want of one. A line that is no event is not counted here: no
reader reads it, and it is said as a line passed over (above).

**An event passed over for want of a `session` is said, as of 2026-12-24.** The
envelope of `src/record.rs` holds a `session`, so the verbs that read through it read
no event without one: `derive`, `preload`, `read`, `compare`, `compare-runs`, `field`,
`lens` and `acts`. Until that date each passed such an event over without a word, and
`acts` counted no act of an `admin.act` it had not read. Where the verb's reader asks a
`session` (`asks_session` in `src/stream.rs`), an event of a kind the crate knows that
holds none is counted on the `dropped` line under `(no session)`, by its kind:

    {"dropped":[{"kind":"admin.act","path":"(no session)","count":1}]}

- **No `session` is what `src/record.rs` does not take for one**: none, a `null`, a
  value that is no string, or two.
- **The members of such an event are named beside the mark as before**, what the line
  held being no less for who read it.
- **An event of a kind not known is `(line)` with a `session` or without.** No reader
  reads it either way, and the one mark says so.
- **A verb whose reader asks none says no such row**: `runs`, `signals`, `transcript`,
  `stages`, `chat` and those that read through its reader take the line, so nothing was passed over, and what each answers and
  says is as it was. The header's `facts`, which are drained beside a reading through
  `src/record.rs` (section 5), are absent for a run whose events hold no `session`, as
  before, and the mark is not said for them.
- **A verb that refuses says no `dropped` line, so the mark stands only beside an
  answer.** Of a record none of whose events holds a `session`, `acts` and `preload`
  say so in the refusal itself (below). `read`, `compare-runs` and `field` refuse
  such a record on another ground: that it is no diagnostic-trace, that it holds lines
  that are not read (above), that it holds no `model.field` event. Those sentences do
  not name the `session`.
- **What `derive` answers is as it was**: of a record none of whose events holds a
  `session` it refuses naming the member, `MemberAbsent`.

**A record none of whose events holds a `session` is refused by that**, under `preload`
and under `acts`: "the record holds {n} events with no `session`, and {verb} reads no
event without one: it read none". A refusal names no dropped member (below), so the
sentence carries the count. Until that date `preload` answered "the record holds no
event" and `acts` "the record holds no run", of a record that holds both. The smallest
change is chosen, a word where there was none and a true sentence where there was a
false one. The envelope of `src/record.rs` asks what it asked, so no verb reads a line
it did not read before.

**It is bounded however long the record is**: one line, at most 32 names under one member
and about 256 in all, and a key past either, or longer than 64 bytes, is counted under
`*` in the member it stands in. So a map whose keys are data is 32 names and one `*`. The
names and their counts are all that is held. **The 64 bytes are the key's, as the
record spelled it**, and not its name's with the escapes, so a name is at most 128
bytes. The three marks, `*`, `(shape)` and `(no session)`, are no
key's name and stand under neither bound, a member holding at most one of each, which is
why the total is about 256. **A member the crate knows is no name either**: `payload`,
and a member known by a path beneath it, as `stop` and `adapter` are, are named by the
crate's own list and not by the record, so neither bound counts one. A mark beneath such
a member keeps the member's name however many keys not known stand beside it, and a
known member takes no name's place among the 32 or the 256.

**The names kept are the first seen, and a name once given is kept**, as of 2026-12-24.
Under one member the first 32 keys the lines hold, in the order the lines are read, stay
named with what is beneath them, and only the keys past them count under `*`. Until that
date the 33rd key folded all of them into `*`, the first 32 included, so 40 kinds not
known read as one row that named none. The total keeps its first names the same way.
First seen is chosen over the first in byte order, which is the line's own order, for
three reasons:
- a count that began under a name stays under it, so a reading of more of one record
  takes back no name a shorter reading gave;
- one rule serves both bounds, the total having no order but the order of reading;
- nothing is moved when a bound is met, so a line costs the same on either side of it.

**One input gives one line.** Its lines are read in one order, so the same names are kept
each time it is read. Within a line the envelope's members are read before the payload's,
and an object's in the order the record spelled them. Over several inputs each is counted
by itself, to its own bounds, and the counts are joined in the order the inputs were
given. A key past a later input's own bound counts under `*` though an earlier input
named it.

**A later input's names join in the one order it first read them, as of 2026-12-24**,
whatever kind or member each stands under. Each name holds the number of names its
input had given before it, and the join takes an input's names by that number. So the
names kept are exactly the first read over the inputs in their order, under one member
and in all. Until that date the join went kind by kind in byte order, and under a kind
member by member, each with all beneath it and a member the crate knows ahead of the
names beside it. A name read later could then take the last of the 256 from one read
before it: beside one free name, a measurement's `novel` read before its `adapter.new`
lost the place to it. The exact order is chosen over stating that one, with its
reasons:
- it is what "first seen" says, so the rule of one input and the rule of several are one
  rule, and no reader has to learn a second order;
- it costs a number on each name and one sort at a join, and what is held stays bounded
  as before;
- the bound under one member is not moved by it: a member's keys were joined in the
  order first read before, and still are.

A mark, `*`, `(shape)` or `(no session)`, and a member the crate knows are no names and
hold no number.
Each joins where the nearest name above it does, or first where none stands above it,
and takes no place. What an input counted under a member's `*` joins under that
member's `*`, and a name the join's bounds refuse counts under `*` with all beneath it.
A name beneath a `*` joins by its number as any name does. Until that date what stood
under a `*` joined after every name beside it. **The same join serves one input**, where
an event's members are gathered apart before they are counted in: a preload's event of a
kind not known that crossed (below).

**A preload names a member only if it did not cross.** A member that crossed went as the
record spelled it, known here or not (below), so it was not dropped, and a member that
is known is named nowhere, crossed or not. **What
crossed is the projection's own account, event by event**: each distillate says what of
its event's payload its pairs hold (`Carried` in `src/project.rs`), and `preload` counts
each line beside its own event's. No second reading of the election stands in
`src/dropped.rs`, so a rule added to the projection cannot leave the line behind. It
follows from the projection of sections 3 and 4, and from nothing restated here, that:
- an event that did not cross carried nothing, whatever was elected: a `save_point` and
  an `admin.act`, an event of a kind the election does not name, one after a cut, and one
  off the rebuild's chain. Its members are named as every verb names them;
- a payload that crossed whole names nothing: a `message.system` with no turn, a
  `message.restored`, and in an ordinary preload a `state.write`, a `state.clear`, a
  `state.append`, a `state.change`, a `state.remove` and a `conversation.set`. A turned `message.system` crosses by the
  election, so the two are told event by event and not by their kind's count;
- a payload that crossed by key paths names what stands at none of them and beneath
  none: the paths of the kind's first entry that the payload holds, and a keyed
  `turn.started`'s three members. A member above a path is named, since the pairs hold
  that part of it and not the member. A key that holds a `.` stands on no path;
- a `turn.path` and a `match` cross as their envelopes, so a path elected for either
  carried nothing;
- the envelope crosses as its five members, so another member of it is always named;
- an event of a kind not known that crossed is not `(line)`, which says an event was
  passed over. Its envelope went, so what of it did not is named member by member. Its
  members are gathered apart, so that an event that names nothing takes no name for its
  kind, and joined in the order they were read.

Each line of a preload's inputs is counted once, beside the projection, and not as it
is read and then again, so the count costs a preload what it cost before. The stream is
the bytes it was.

**A preload counts each input by itself too, as of 2026-12-24**, to its own bounds, and
joins the counts in the order given, by the rule above for every verb. Until that date
one count took every input's lines, so a key past a later input's own bound kept the name
an earlier input gave it, and `preload` named of two inputs what `runs` did not. **The
events are still numbered over the inputs as one record**, which is how the projection
read them (section 1), so each line is counted beside its own event's account whichever
input it stands in.

**A refusal names none**, its typed line standing alone, and a divergence, which is a
reading, names them. The line comes after any other a verb writes on standard error, by
section 1's rule for every verb, so `preload`'s report and `signals`' spikes stay the
first line there. `bar`, `failures` and `compare-cells` read no record and say none.

```graph
node: analysis-dropped-members-are-named
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-dropped-members-are-named
```

**Raw reconstruction retains unknown material.** The envelope-first parse keeps
each canonical event and its raw payload for election-driven reconstruction.
An all-kinds rule admits a future kind's envelope, and an elected unknown path
crosses verbatim. This new obligation belongs to
`analysis-reconstruction-follows-recorded-election` in section 3, not to the
existing semantic-skip instrument. The charter's section 4 makes the same
distinction.

**`tool.return_rejected`'s `raw_envelope` may be a string or an object, and the two
rules above cover both.** Since toddwbucy/WeaverAgent#312 the agent records it as an
escaped JSON string, and an earlier record could hold it as an embedded value. No
semantic reader here reads the event, so it is skipped, and raw reconstruction carries
an elected payload as the record spelled it, whichever shape that is.

**A member a record does not carry is absent and is never derived from the members
beside it.** That is the harder direction of the same rule, per the charter's
section 4 and `weaver-trace-PRD` section 6, and this crate is where it costs
something: a record written before the layer and forward counts existed omits them,
and deriving a layer count from the length of a norm array is exactly the
arithmetic those counts were added to retire. **No verb reads a layer count today**, and the
rule binds the one that will. What it binds now is the declaration: a record that lacks a
member `derive` needs is refused by the member's name.

```graph
node: analysis-derives-no-absent-member
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-derives-no-absent-member
```

**The feed's envelope comes first, as of 2026-12-21**, per `weaver-admin-operator-contract`
section 8.5.1, which is authoritative for every shape spelled in this part. Every rule
above binds the event inside it unchanged.

**Two forms are read, and the first line of either form tells them apart.**
- A feed line opens `{"n":`, and the input is a run's file from Weaver Web's store.
- A line whose envelope stands at the top level is a bare record, read as before. That
  is a line holding a `sequence`, a `run` and a `kind`, as the most lenient reader
  takes it: `signals` and `runs` read a record written before the envelope carried
  `session`, so the form asks for no `session` either.
- Lines of neither form before that line are what each form makes of them: a bare
  record holds them as lines not read, by the rules above, and a run's file
  says each as a break.
- **A bare record holding a feed line is neither form, and refuses**, naming the input
  and the feed line's position. A stray event before a run's file would otherwise make
  the input bare and skip every feed line after it without a word. The feed road says
  every foreign line, and the bare road refuses the one foreign line it cannot skip
  silently.
- **A line opening on whitespace is neither form**, as the edge stands: `{"n":` and the
  bare line's `{` are read at the line's first byte. A record written with leading
  whitespace on every line refuses as holding no line of either form, and one so
  written on some lines is decided by its first line that opens on `{`.
- An input holding no line of either form refuses, naming the input.
- Each input is read in its own form, and the header of section 5 names the form.
- The two forms are kept side by side on the operator's approval of 2026-12-21, so the
  evidence from before version 11 stays readable.

**Each feed line is checked on its bytes as received, without its newline.** A run's
file is read as bytes, split at each newline, and UTF-8 is judged line by line. So a line
whose bytes are not UTF-8 is a `not_feed` break, or a `partial` one where it is the last
line and has no newline. A copy cut inside a character, as a copy taken mid-write can
be, still reads to that line. A bare record cut inside a character reads to that line
too, as of 2026-12-26, by the rule above for a last line cut short.
- **Its shape:** it begins `{"n":`, a decimal integer from 1 with no leading zero,
  `,"prev":"`, 64 lowercase hexadecimal digits, `","`, the body's name and `":`, and it
  ends `}`. The service writes each line once with no whitespace and in that order, so a
  byte check is exact and no parse decides it.
- **Its hash:** the sha256 of those bytes.
- **The chain:** each line's `prev` is checked against the hash of the line before it.
  The first line's `prev` cannot be checked from inside a run's file, since the line
  before it stands in another file, so it is reported and not judged.
- **The numbering:** inside a run's file each `n` is one more than the line before. A
  run's lines are contiguous in the feed: an `on_full` that falls inside a run is in the
  run's file.
- **No `prev` is judged across a skip.** The line past a hole follows a line the copy
  does not hold, so its `prev` cannot be checked and is not, as `weaver-web-Spec`
  section 7.11 does after a `gone`. One missing run of lines is one `skip`, never a
  `skip` and a `chain`. The chain is checked again from that line on.

**The bodies, and what crosses from each.**
- **`event`:** its bytes are a slice of the line and are never re-encoded. They cross,
  with a newline, to the event parse above. The body is the worker's line byte for byte
  (section 8.5.1), so a run read from its file yields the same events in the same order
  as its bare record, and section 5's digest over them is the same digest.
- **`run`:** its `started`, `on_full` and `buffer` are reported.
- **`on_full`:** reported in its place.
- **`end`:** its `reason` (`closed`, `broken` or `stopping`) is reported, with the end's
  hash, the sha256 of the `end` line. That hash joins the hashes Weaver Web records at
  each unload.
- **`gap` and `malformed`:** the agent's own record that lines were not carried, said
  as breaks below.
- **`feed`:** stands in a feed's own file and never in a run's. A run's file holding one
  is a break.
- **A feed's own file and a suffix are told apart by the `feed` line.** A copy whose
  first feed line is a `feed` body is a feed's own file, and it refuses as holding no
  run. Any other copy without a `run` line is a run's suffix, whatever bodies it holds,
  and it is read as one. A copy of the feed form holding no feed line at all holds no
  run either, and refuses on the same ground.
- **A body this crate does not know** is kept in its place, checked in the chain and
  counted, and is read by no reader, as section 8.5.1 asks of a catcher. It is kept
  once it is one JSON value: one that is not, or a line carrying a second member past
  it, is `unparsed`.
- **A body that passes the shape check and does not parse is an `unparsed` break.**
  That covers a body that is not JSON, a `run`, `gap`, `end` or `on_full` lacking a
  member section 8.5.1 names, and an `event` body that is not one event with its
  envelope, by the same test a bare line's form takes, so both roads admit the same
  events. **It never falls to the bare record's rule for a line not read**: a silent
  skip of an unreadable event is the defect this part exists to end.
- **An `end` naming a reason this crate does not know** still ends the run. Its reason
  crosses as spelled, and it is counted with the unknown bodies. Section 8.5.1 adds a
  reason only by amendment, as it adds a body.

**A run's file opens with its `run` line and closes with its `end` line.**
- A copy whose first feed line is not a `run` holds a suffix of the run, and says so as
  a break. Lines before it that are not feed lines are `not_feed` breaks of their own,
  and never make the copy a suffix.
- A copy whose last line is not an `end` says the run's `end` was not in the copy: the
  run is still open, its `end` was never caught, or the copy was taken while it was
  being written.
- A last line with no newline is a partial line. It is said and never parsed.
- Closed runs are what the tabs read first, on the answer of 2026-12-21.

**Every break is said, and none is repaired or filled in**, as both `weaver-web-Spec`
section 7.11 and section 8.5.1 have it. A break is each of these, with the kind the
header spells it by:
- a line not a feed line, `not_feed`;
- a skip in the numbering, `skip`;
- a number standing twice, `repeat`, its first copy in order or out of it;
- a number below the next one expected that the copy does not already hold, `order`;
- a `prev` that is not the last line's hash, `chain`;
- a `feed` line in a run's file, `feed_line`;
- a `gap`, `gap`;
- a `malformed` line, `malformed`;
- a partial last line, `partial`;
- a copy whose first feed line is not its run's `run` line, `suffix`;
- a `run` line that is not the copy's first feed line, `run_line`;
- a body that passes the shape check and does not parse, `unparsed`;
- any line after the run's `end`, `after_end`;
- an event naming a run other than the one the file's first event named, `second_run`,
  said once for each such run, its events read on.

**A run's file holds one run.** Its `run` line names no run, so the events alone say
which, and a file whose events name two cannot vouch for either: each run read from it
is not whole, by the wholeness rule of section 5, since the file holds a break.

A `run_line` and an `after_end` are a copy holding more than one run's lines, or holding
lines past its run. Weaver Web closes a run's file at its `end`, and at a `run` line
that comes while the run is open. So neither shape is a run, and neither is read as one.
A `run` line past the copy's first feed line is a `run_line` whatever its number, so a
run from another instance's feed, numbered from 1 again, is one break. A byte-identical
copy of the run's own `run` line is a `repeat` and not a `run_line`: the service writes
each line once, so a held number whose bytes hash the same is the same line, whatever
its body. **Events past a `run_line`, or after the run's `end`, reach no reader.** The
run read is the lines before them, and the break says what was not read.

A copy without the run's `end` is said by the `end`'s absence and is not a break: a run
still open is not a fault of the copy.

**Each defect is said once.**
- **A line that is a feed line** is read as received wherever a break names it, and its
  hash counts toward the next line's `prev`.
- **A `repeat`** is the second copy of a number, and an `order` line is a number out of
  its place. Each is said, neither counts toward the chain or the numbering, and
  neither's body is read: the line after it is judged, on both its `n` and its `prev`,
  against the last line in order. That is the first copy of a repeated number, which
  stands, as `weaver-web-Spec` section 7.11 keeps the line held first.
- **A `not_feed` line** holds no number and no `prev` the check can trust, and it does
  not count toward the chain or the numbering. The feed line after it is judged on its
  `n` and its `prev` against the last line in order, as any line is. So a hole or a
  repeat just past it is still said. Where its `n` says a line is missing, the skip rule
  above holds, and its `prev` is not judged.
- **An `unparsed` line** passed the shape check, so its number and its bytes stand: it
  counts toward the chain and the numbering as any feed line does, and only its body is
  not read.
- **Lines after the run's `end`** are one `after_end` break, naming the first such line
  and how many follow. No other break is said of them: a `run` line or a partial line
  among them is part of that one break.

**Each break carries its `position`**, the line's place in the copy counted from 1, and
**its `line`**, the feed number, wherever the line holds one. It also carries its kind
and its sentence. **The sentences follow `weaver-web-Spec` section 7.11** where it says
the same thing, so that a tab and the catalog never say one loss two ways. The rest are
this crate's own, marked so below, since 7.11's sentences for a skip and a repeat speak
of what the service was asked and sent, which a copy cannot know.
- **`gap` under `mark_gap`** (7.11's): "the agent dropped {lines} lines ({bytes} bytes)
  while its buffer was full".
- **`gap` under `hold`** (7.11's): "the agent's service closed the run's intake, a flow
  line not taken within 10 seconds: {lines} lines ({bytes} bytes) read and not kept, and
  what the worker wrote after is lost".
- **`malformed`** (7.11's): "line {n} was not carried: the agent's line was {bytes}
  bytes and not one JSON object, or past the bound; its digest is {sha256}".
- **`chain`** (7.11's): "line {n} does not follow line {n-1}: the chain breaks here".
- **`skip`** (this crate's), naming the first line missing: "line {n} is not in this
  copy", or "lines {first} to {last} are not in this copy".
- **`repeat`** (this crate's), naming the second copy: "line {n} stands twice in this
  copy: the first stands".
- **`order`** (this crate's), naming the line: "line {n} stands out of its place, after
  line {m}".
- **`not_feed`** (this crate's), naming the position alone: "the copy's line at position
  {position} is not a feed line: it is not read".
- **`unparsed`** (this crate's): "line {n}'s {body} does not parse: it is not read".
- **`feed_line`** (this crate's): "line {n} opens a feed inside a run's file".
- **`partial`** (this crate's), naming the position alone: "the copy's last line, at
  position {position}, has no newline: it is not read".
- **`suffix`** (this crate's), naming the copy's first feed line: "the copy begins at
  line {n}, not at its run's `run` line".
- **`run_line`** (this crate's), naming the `run` line: "line {n} opens another run:
  what follows is not read".
- **`after_end`** (this crate's), naming the first line past the `end` and carrying
  `count`, the lines past it: "{count} lines follow the run's `end` at line {end}:
  they are not read", where `{end}` is the `end` line's own number.
- **`second_run`** (this crate's), naming the first event of the other run: "line
  {n}'s event names the run {run}, not {first}: a run's file holds one run, so no run
  of this file is whole", where `{first}` is the run the file's first event named.

**A `gap` is said by the setting its drop happened under**, as `weaver-web-Spec` section
7.11 says it as of 2026-12-21 (Weaver Web's answer of that day, on its catcher stack).
The window is the lines since the last kept worker line, a `run` line or an event, and
the `gap` itself:
- **`mark_gap`** wherever `mark_gap` stood in the window: the setting at that kept line,
  or any `on_full` after it. Section 8.5.4 writes a count still pending from `mark_gap`
  as its `gap` after an `on_full` naming `hold`, and those lines were dropped under
  `mark_gap`.
- **`hold`** where the setting was in the copy throughout the window and was never
  `mark_gap`.
- **Not in the copy** otherwise: where the copy holds no setting at the window's start,
  as a `suffix` can, or an `on_full` in the window does not parse, and `mark_gap` never
  stood. A `skip` leaves the setting and the window out of the copy, as of 2026-12-21:
  the lines it names may have held an `on_full` or a kept line, so a `gap` after it is
  said as `mark_gap` only where an `on_full` in the copy names `mark_gap` after it, and
  as `hold` only from a kept line after an `on_full` in the copy that names `hold`. The
  sentence, this crate's own, says so: "the agent's service did not carry {lines} lines
  ({bytes} bytes); the setting in force is not in this copy". An `on_full` that does not
  parse leaves the setting not in the copy until a later one that does.

So a tab and the catalog say one loss one way.

**This crate reports, and Weaver Web checks**, on the answer of 2026-12-21.
- **What is reported:** each file's first and last line, its first `prev`, its last
  line's hash, its `end`, and every break, all computed from the bytes.
- **What Weaver Web compares them against:** its catalog, and the hashes it records at
  each unload.
- **What is never judged here:** that two files join, or that two instances' feeds join.
  Section 7.11 says a join is Weaver Web's record of what it saw, and no tab needs this
  crate to judge one.

**A path that names no file refuses the whole reading, by name.** A dropped run's file is
removed and its catalog row kept (`weaver-web-Spec` section 7.11). A reading that skipped
the absent input would run on what remains and call it whole, so the absent input is
never skipped, on the answer of 2026-12-21. A reading across a dropped run, which would
need the run's catalog facts to check the chain around it, is a later act's.

```graph
node: analysis-feed-is-checked-on-its-bytes
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-feed-is-checked-on-its-bytes

node: analysis-feed-event-crosses-byte-for-byte
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-feed-event-crosses-byte-for-byte

node: analysis-feed-says-every-break
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-feed-says-every-break

node: analysis-feed-absent-input-refuses
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-feed-absent-input-refuses
```

## 3. The election and the projection

**Ordinary preload reconstructs under the recorded election.** It reads each included
run's governing `load.tee` under the representation defined by `weaver-trace-Spec`
section 3 and independently applies that rule to the canonical record. Required members
are not supplied by defaults. Missing or malformed evidence refuses before the opener,
as section 4 requires. Projection includes unknown elected kinds and paths and the
standing turnless-system exception from `weaver-trace-Spec` section 11, independently of
the tee implementation. **The tee's other three rules from that section hold here too**,
the first two as of 2026-12-11. A `state.write` crosses whole under every recorded
election, each member of its payload (`key`, `value` and, where they stand, `origin` and
`derived_from`) spelled as the record spelled it, because a value a loop or a seed put
into state is the holding a rebuild exists to land. A `save_point` never crosses, under
any election in either mode, because it is provenance about holdings, authored after
them, and a rebuild that landed it would hold what no restore holds. **An `admin.act`
never crosses either**, under any election in either mode, by the same refusal, as of
WeaverAgent #771 (merged 2026-12-12): it is admin's record of the agent, which the
agent's loop must never read back through a holding. **Nor does a `tool.files`**, as of
2027-01-01 on this repository's issue #179: the list of the files a call changed is for the
trace alone (`weaver-trace-Spec` section 3), and WeaverAgent's tee sends it to no state. Until
that date its envelope crossed with no members. Until 2026-12-12 an ordinary
preload landed it under `all_kinds`, which WeaverAgent's real records elect. Before
2026-12-11 an election naming no `state.write` preloaded none (a report of
`"preloaded":0` for a record holding one write), and WeaverAgent's real two-load record
sent both its `save_point` events. Section 8 adds the rules for the four kinds of
`state-management-spec-15`, written on 2026-12-16: a `state.clear` and a
`state.append` cross whole as a `state.write` does, and a `turn.path` and a `match`
cross by the election as envelopes only. A `state.change` and a `state.remove` cross
whole too, as of 2026-12-29 (section 8.9). The diagnostic election keeps its own ceiling
and carries no `state.write`, and nothing that a rule of the operator's reads. No new writer dependency is introduced. Recorded-rule
selection, including the effective rule comparison of section 4, is watched by
`tests/driver.rs`, separately from the fixed-election instrument below.

```graph
node: analysis-reconstruction-follows-recorded-election
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-reconstruction-follows-recorded-election
```

**What the operator's rules read crosses too, as of 2026-12-31** (#81), in an ordinary
preload and in one over a save point, as the tee sends it (`weaver-trace-Spec` section 11).
The recorded rule names it as `carried`, a list of kinds with their paths, which the agent
makes from the `[[rule]]` sections of its laid schema. Until that date an ordinary preload
left it out and said nothing, and one over a save point refused.

- **A line of a carried kind crosses whatever `all_kinds` and `keys` say.** What section 3
  holds back stays back: a `save_point`, an `admin.act` and a `tool.files` never cross, and a `turn.path` and
  a `match` cross as envelopes only.
- **`carried` stands after `pairs`**, with each path that the payload holds and `pairs` does
  not, as the record spells the value and in the byte order of the paths. A path that the
  payload lacks is in no member. A member that would be empty is absent.
- **`elided` names, in the rule's order, each path that was left out for its size**: a value
  past 61,440 bytes, one that would take the carried pairs past 131,072, or one that would
  take the whole line past 204,800 with its newline and the names of all that it may leave
  out. One left out stops none after it. A line whose envelope and pairs alone pass 196,608
  gains neither member.
- **The line is measured under the session that the record names.** A rebuild under another
  name leaves out what the tee left out, and no more.
- **The opener names `carried` where it holds something**, so the stream of an agent with no
  rule is to the byte what it was. Absent and empty are one rule.

```graph
node: analysis-the-rules-members-cross
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-the-rules-members-cross
```

**Diagnostic preload explicitly selects this crate's election.** Its election is
composed from what `diagnostic-replay-loop` reads: run and turn envelopes, each rendered
contribution and its identity, and the recorded measurements that certification
compares. The paragraphs below define that diagnostic election alone. It is not the
default reconstruction rule, and selecting it requires a different destination session
under section 4.

**The ceiling is the loop's reading and not this crate's judgment of size.** What
bounds the election from above is that a kind `diagnostic-replay-loop` never reads,
in its walk of section 2 or its certification of section 3, is a kind whose
holdings nothing would ask for. So the rule is checkable against that document
rather than against a preference of this one, and a step added there widens this
election in the act that adds it.

**`load` is elected, and naming it matters because the identity does not come from
the holdings alone.** Step one establishes the five re-feed items and the template
from the events it walks, and takes **the tee's election from the record's `load`
event**, which that step says outright it reads there and never from the holdings:
the holdings are what that rule produced, so recovering it from them would be
reading a projection to learn what did the projecting. Since this crate's election
decides what reaches the holdings at all, an election omitting `load` would land a
session whose certification cannot check the rule that built it, which is the failure
`weaver-agent-PRD` section 8 added the criterion to prevent. **The source's resident
edits, a fault's case and the recall are elected too**, as of 2026-09-26: `flush` with
`resident_before` and `resident_after`, and `elision` with `from`, `to` and both counts,
because `diagnostic-replay-loop` section 2's walk reproduces each where it fell and
holds the reproduction to them. `fault` is elected with its `case`, because the identity
step refuses a source whose open recorded `identity_prefix_unrecorded`. `recall` is
elected with `ask`, `returned`, `count` and, as of 2026-12-28, `seated`, the digests of
the prompt the run opened under, and, as of 2027-01-01, `omitted`, the count of the older turns
that did not fit in the answer, bounded to identities and counts, so the destination
carries what the source's post-flush input was drawn from and the identity step can
require a recall between each flush and the next request. **`load` is elected with
`turn_context` beside `tee`**, as of 2026-12-10 on this repository's issue #16, because
the identity step reads the run's turn-context election from the same `load`: under
`independent` the loop flushes the decode context to the identity prefix before every
turn and composes no re-entry, so a flush in such a run owes no recall, and a `load`
landed without the member would refuse that run at identity, naming its first flush. A
`load` written before the member existed lacks the path, and the projection skips an
elected path the source event lacks, so such a record projects as it did. **`model.output`
is elected with its `capacity` alone**, as of 2026-12-30: admin holds the context's size of
the agent's declaration to the one the source ran in, and refuses a replay where they
differ (WeaverAgent's `weaver-admin-operator-contract` section 8.21). The text of the
answer does not cross, since the recorded tokens do. **`model.measurement` is elected with
`engine.backend`, `engine.build.ggml_version` and `engine.build.ggml_commit` too, and
`loop.ask` with its `ask`**, as of the same day: the replay is held to the engine that drew
the tokens, and a loop that cleared the context and asked for no recall owes none. A record
that names no engine projects as it did. **`turn.closed` is elected with no
path**, as of 2026-12-31 on this repository's issue #79, so its envelope crosses and nothing
of its payload. The walk excuses a flush in the turn that a `state_lost` fault follows. The
fault names no turn, and that turn may have asked the model nothing. Without its close nothing
of it might cross, and the walk would take an earlier turn for it and excuse a flush that owes
its recall. The fault stands after the close of the turn that met the loss
(`weaver-coordinator-Spec` section 4). **So the stream names each closed turn**, one that asked
the model nothing too, and a count of the turns it names is not the count of those it feeds.

**This document is authoritative for the election's content**, per G5, and
`diagnostic-replay-loop` section 2's step 2 sketches it for a reader walking the
three acts rather than fixing it. A divergence there is a defect against this
section.

**The declared session is the destination the receiving load names**, per the
contract's section 2. Whole-record reconstruction retains the source name unless the
operator names a branch. A cut requires a nonempty source-distinct destination
before the opener, but for one over a save point, which keeps the source's name (section 4). Diagnostic projection requires a nonempty distinct
destination, and declaration derivation uses that same explicit name. Source run,
turn, and sequence remain recorded facts.

**The election names what the harness's open reads as well, as of 2026-09-06**, per
`weaver-state-PRD` section 4 and `weaver-coordinator-Spec` section 2: a session standing
from a preloaded record asks the store for its seated prefix and its conversation, the
`identity` and `recall` asks, and rebuilds each
message from
the `role` and `content` the distillate carried. So the election names the four
message kinds the store's `recall` serves, `message.system`, `message.user`,
`message.assistant`, and `message.tool_result`, each with `role` and `content`, beside
those the replay reads. **A restored message crosses whole instead**, as of
2026-09-26 (#697): it is always turnless, the rule the tee applies to the identity takes
it first, and an entry for it would never be read, so the store's `recall` serves it
beside the four without the election naming it. The ceiling widens with the asker rather
than moving from the rule: what bounds the election from above is what any party asks of
the preloaded holdings, and the harness's open is the second such party after the replay
loop. The diagnostic loop reads past those four kinds untouched. Ordinary reconstruction
uses the recorded rule even when that rule does not carry the same conversation pairs.
The driver never enriches a reconstruction to make it resemble a diagnostic projection.

**The existing fixed-election instrument checks that the stream follows the
analysis election.** It watches the diagnostic projection's selected kinds and
paths. The recorded-rule mode, turnless-system exception, and preflight refusals
have separate instruments in `tests/driver.rs`, listed in section 6.

```graph
node: analysis-election-declares-what-follows
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-election-declares-what-follows
```

**A distillate is the envelope whole and the elected pairs beside it, each value as
the record spelled it.** The shape is `weaver-coordinator-state-contract`'s, drawn by
this crate's own contract rather than restated, and the projection reaches it by
splicing raw payload text rather than re-encoding a parsed value. **That is what
makes the preload's indistinguishability claim true rather than approximate**: a
number the record spelled one way cannot reach the holdings spelled another, so a
holding cannot say by its own bytes whether a tee or this crate landed it.

```graph
node: analysis-projection-splices-verbatim
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-projection-splices-verbatim
```

**Every distillate carries all five envelope fields, in the record's sequence
order**, per the contract's section 3. An unattributable distillate is a defect in
this sender, and an out-of-order one is worse: the loop's pairing runs in landing
order, so a stream that reordered would pair a request with a measurement from
another generation and the replay would read a turn that never happened.

```graph
node: analysis-sequence-order-preserved
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-sequence-order-preserved
```

**The declaration is the third projection, and the record is its one source for every
source-run fact**, per the charter's section 3 as amended on issue #394. The derivation
reads members the record already spells and writes the declaration the operator loads,
so the diagnostic run is correct to the run and never to the analyst's memory. Each
derived member names its source: the source session from the envelope, the artifact from
`model.measurement`'s `model`, the seed from `model.request`'s `sampling.seed`, the
per-turn ceiling from that request's `stop.max_tokens`, and the context capacity from
`model.output`'s `capacity`, every string and number the value the record carries,
decoded from its JSON and written by `toml` as the declaration's TOML, per
`weaver-types-Spec` section 2. **The declaration carries no identity**, per that same
section's ruling that a diagnostic declaration carries none: the replay's identity is
the preloaded record's own, the open seating the record's `message.system` events from
the state member, in order and byte for byte, and the agent's parse refuses an identity
in the declaration by name. The seated prefix reaches the replay through the preload
alone, so the declaration and the holdings cannot disagree about it. **A member the record spells two ways
refuses the derivation naming the member**, disagreement being a question for the
operator and never a pick, **a derived member the record does not carry refuses the same
way** rather than defaulting, and **a member the record carries and the declaration
cannot refuses the same way**: a `null`, which TOML has no spelling for, and a number
past the declaration's integer, a seed past `i64::MAX` among them per
`determinism-matrix-Spec` section 4. **So does a number that is no integer**, as of
2026-12-26: the seed, the ceiling and the capacity are the numbers derived, each an
integer, and a float would be declared as the nearest value its type holds. Completeness
is claim-relative here exactly as it is at input identity, and the claim is the whole
declaration. The rule reaches the derived members alone - the fixed and analyst-supplied
members below come from no record and refuse on no absence.

```graph
node: analysis-declaration-derives-from-the-record
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-declaration-derives-from-the-record
```

**Three members are the analyst's inputs and two take fixed values.**
Device placement, the readers' elections, and the distinct diagnostic destination
arrive from the invocation, per the charter's three exceptions: `--devices <n,..>`; `--readout`,
`--field-depth <n>` and `--surprisal`; and `--as <session>`. `--out <path>` writes the
declaration to a file and not to standard output. **What the record does not let a
declaration say is refused as `derive_refusal`**, and any other refusal of the verb as
`analysis_refusal`. **No `trace-sink`
table is written**: the agent's trace streams out of its admin service to Weaver Web,
the declaration grammar dropped the table, and admin refuses a declaration naming it
(WeaverAgent act S, on its main since 2026-12-19). `derive` takes no sink argument
and refuses `--sink` by name.

**Two more refuse as of 2026-12-31:**
- `--out` naming the record itself, by its path, by another path to it, by a link of either
  kind, or as the file on standard input. The declaration was written over the record;
- a run that no replay goes back into, whole or cut, by the check of section 4 and its words,
  since `preload --diagnostic` refuses to feed it: `run_plays_on`, and `runs_overlap` for one
  that began inside another run and does not say what it is.

`binding-kind` is
`diagnostic` by construction and `tool-set` takes the empty list - the fixed values
for members the record does not carry and a run under this binding never reads,
stated here so the derivation writes a spelling rather than a guess. **No
`permission-mode` is written**: the agent retired the member on the operator's ruling
of 2026-10-16 (toddwbucy/WeaverAgent#29), the elected command set becoming the
permission, and its declaration parse refuses the key by name, so a derivation that
wrote it would be refused whole.

**`derive --through <run>:<turn>` declares the run as it stood at that turn**, as of
2026-12-28: the members are read from that run's events through the turn's close and
from nothing else, so a setting changed later does not refuse a replay that ends before
it, nor does another run in the same record. The cut is `preload`'s and refuses as it
does (section 4). **`derive --run <run>` declares one run whole**, as of 2026-12-30, out of a
record that holds many, as a real agent's does. Without either, a record of several runs is
refused as before, since which one is meant is the caller's to say.

**`derive` requires `--as <session>` for the diagnostic destination.** The name is
nonempty and differs from the one source session whose evidence is being derived. The
declaration's session is this destination, while every source-run input retains its
record-derived value. The same destination must be passed to diagnostic preload. Neither
command defaults the destination to the source name. Invalid names refuse before a
declaration is written or a preload is opened.

```graph
node: analysis-derive-uses-explicit-destination
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-derive-uses-explicit-destination
```

**The lens artifact's representation, per the charter's clauses of this
date.** The matrices are stored as safetensors, one tensor per source layer
named by its index, f32 - elected over the fitting tool's own torch
serialization because both sides of the boundary must read the artifact:
the fitting runs under the reference implementation and this crate reads
the artifact without it, and a pickle-bearing format would put the fitting
tool's runtime inside this crate's parse. The manifest is JSON beside the
matrices: `lens-manifest{tag}.json` beside the lens file, `{tag}` being what follows `bf16`
in the lens's own name, and nothing where the name holds none. Its members are the measured
shape: `lens` naming the sibling file, `fitted_for` with the model path,
its `model_safetensors_sha256`, and the dtype the fit ran in, `corpus`
with source, selection rule, and `prompts_sha256`, `estimator` with the
implementation, its revision, and its parameters, `environment`,
`fit_seconds`, and `lens_shape` with `d_model`, `source_layers`, and
`n_prompts`. **The weights digest takes the shape the model on disk takes**,
as of 2026-09-03: one digest for a model kept in one file, and for a sharded
model a map from each shard's file name to its digest, because the reader
recomputes against the files it opens and a single digest over a sharded
model would name a file that does not exist to hash. A reader handed a
directory follows the model's own index to the shards holding the head and
the final norm, opens those and nothing else, and verifies each under its
own name. A shard the map does not name is a file the fit never saw and
refuses as a wrong digest does, and a map naming no shard refuses as its own
case, an empty identity verifying nothing. **A reader
refuses before it reads**: a manifest naming another lens file, other
weights (the hash recomputed against each file the read opens, never
trusted from the name, and the identity's shape and the model's crossing
refusing before a byte is hashed), a width disagreeing with the loaded
matrices, or a `source_layers` set the tensor names do not match one for one
- a missing layer and an extra tensor alike - each refuse naming the member,
the identity discipline the first-light act exercised. The reading names
the files it verified, so a report rests on weights it can point to.

```graph
node: analysis-lens-refuses-other-weights
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-lens-refuses-other-weights
```

**The capture artifact takes no representation here** because it has one
already: a capture is a certified diagnostic record kept whole, per the
charter, and its shape is `weaver-diagnostic-Spec`'s. What this document
adds is only the reading side's rule, section 5's gate unchanged: a record
is a capture exactly where its bracket closed certified.

## 4. The preload

**Three things in one order, and the seam is owed nothing back.** The election
opens the channel, a distillate per elected event follows in sequence order, and
the seal ends it, per the contract's section 2. This crate asks nothing on this
seam and reads nothing from it.

**The seal is an empty JSON object on its own line**, `{}` canonically, and this
crate writes that spelling. A blank line is framing residue and not a seal, per the
contract, so a driver that emitted one would have closed without sealing and the
parked replay ask on the other door would never answer.

**The command selects its mode before writing an opener.** `preload <trace> -`
reconstructs under the recorded election, writing its stream to standard output. For a
whole record, `--as <session>` optionally names a branch without changing that election.
With `--through`, `--as` is required and must name a nonempty destination different from
the source, but for `--over-save-point` (below), which takes none. The driver refuses a bare cut or a source-equal destination before writing
an opener, even if admin has already checked its declaration. This is the resume/branch
boundary of `weaver-state-PRD` section 4 and `weaver-admin-Spec` section 4: the whole
record under its own name is a resume, never a rewind. `--diagnostic` instead selects
section 3's diagnostic election and requires `--as <session>` naming a nonempty
destination different from the source session. A selected prefix with multiple source
sessions refuses rather than merging their identities. Mode, destination, cut, and
election evidence are validated before any opener is written.

```graph
node: analysis-diagnostic-requires-distinct-destination
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-diagnostic-requires-distinct-destination
```

**The cut bounds the evidence used to choose the rule.** In ordinary mode, each run on
the lineage chain below needs a valid governing `load.tee` before its projected events.
An absent rule,
malformed rule, conflicting duplicate load, or event without its run's governing load
refuses naming the missing or conflicting evidence. A false `all_kinds` with no named
kinds is an explicit rule, not missing evidence. One preload has one opener, so runs on
the chain with different effective rules refuse, and a run off the chain neither lands nor
refuses. The recorded list retains the tee's
first-matching-kind semantics: for repeated
`keys` entries naming one kind, only the first entry elects that kind's paths.
Later entries are shadowed, never merged into a union. Resolve that precedence
before comparing effective rules. Afterward, order of distinct kinds and order
or repetition of paths within the effective entry do not change selection.
**In `carried` the order of an entry's paths does**, since the room of a line is spent in
it, so two runs whose rules differ in that alone refuse too.
`all_kinds` remains a distinct fact, never inferred from the events observed in
the selected prefix. Reversing conflicting duplicate-kind entries can therefore
change the rule and make an ordinary multi-run preload refuse. A rule change after the
cut does not invalidate
the earlier prefix. Diagnostic mode can use its own election across source runs, but
never fills in absent source evidence or waives the certification that requires it.

```graph
node: analysis-preload-validates-before-opener
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-preload-validates-before-opener
```

**An ordinary preload rebuilds along the lineage the record names, as of 2026-12-11**,
per `weaver-state-Spec` section 3 (WeaverAgent #758), so it lands what a restore to the
same position holds. **The one exception is a declared table's rows**: that section's
rebuild reproduces the event and field rows and no declared table's rows in this act, so
a restore holds every declared table's rows, the cleared tables' and every append's
among them, and a rebuild holds only the events that carried them (sections 8.3 and 8.5). The
position is the selected prefix's last event: with `--through` the cut's `turn.closed`, with
`--run` that run's last event, and without a cut the last event of the agent's own runs. The holdings at a position are those the `load` opening its
run held, then that run's own events up to the position. A `load` whose `lineage` names
a save point held what the record holds at that save point's `run` and `sequence`, found
the same way, and a `load` with no `lineage` held nothing, a seed's among them. So a run
on no load's chain lands nothing: a run before a seed's `load`, a seed refused before
its save point, and the named run's events past the sequence its save point covers.
**The named position is bounded by sequence, not found as an event**: the named run
contributes every event at or below that `sequence`, because a record need not carry an
event at that number, and WeaverAgent's real two-load record names 224 and jumps from 9
to 225. The chain's events cross in the record's landing order. **The chain refuses
before any opener where this record cannot follow it**, naming its ground: a `lineage`
naming a run the record does not hold, a run on the chain with no `load`, a `lineage`
or `changes` whose run's `load` does not stand before the `load` naming it (which also ends every
walk), a malformed `lineage`, and a bound run whose sequence is not a number. **A save
point built from another record (`built_from`) is refused by the first of these when its
run is not here and the rebuild is of the run that stands on it.** That is the current bound, because the merged text carries no chain
across records, and not a rule for all time. A diagnostic preload does not follow the
lineage: it is the replay's input, and the replay reads the record as recorded. With a
cut it carries one run and its prompt (section 15).

**A `load` after a crash names the changes it landed over its save point, and the rebuild
follows them**, as of 2026-12-29 (`weaver-state-Spec` section 3.1 of WeaverAgent, whose
code for it is WeaverAgent #971). Such a `load` holds `changes`, an object of `run`, `count` and
`sequence`: the run of the last change landed, how many landed of the whole file, and the
number of the last. It stands beside the `lineage`, or alone where no save point stood.

- **The state at that `load` is what the record holds at that `run` and `sequence`**, and the
  walk goes on from that run's own `load`. So after two crashes in a row both runs' finished
  turns are taken, and no half turn is. A `load` with no `changes` landed none, which every
  older one says rightly.
- **A record that ends before the `sequence` is refused**, for a `lineage`'s too, since the
  agent's own drive may hold more than the record received.
- **The changes must lead back to the save point named beside them.** A record where they do
  not is refused, and so is a `changes` that is `null`, lacks a member or does not read.
- **The `count` chooses nothing** and is compared with nothing.
- **One difference between the rules of a chain's runs is allowed**: a `turn.closed` named
  with no paths, on one side alone. An agent that keeps its changes adds it to every rule
  that does not name the kind. The rule that names it is the opener's, and a run whose own
  rule carried no close has none of its closes cross, since its state held none.
- **A crashed run's file may lack its `end`** (section 5).
- **A crashed run counts only as far as a later `load` names it.** Where none does, nothing
  of it is applied: it finished no turn, or the crash lost them, which can happen to a turn
  that ended within milliseconds of it. **Each such finished turn is said**, in the
  report's `turns_lost`: `run`, `turn`, the `sequence` of its close and a `note`. A turn past
  the last change that a later `load` names is said the same way. It is said of a run that
  holds no `unload`, in a bare record as in a run's file, where the rebuild reaches past the
  turn, and not of a cut before it.
- **A turn is said to be lost only where a later `load` names its run**, in `lineage`, `changes`
  or `reset`, which proves the run over. A run with neither an `unload` nor such a `load` may
  still be written, and a bare record given out of its order looks the same as a crash. The
  report then names the run in `runs_open`, with a `note`, and none of its turns in
  `turns_lost`: where the rebuild leaves finished turns of it out, and where the rebuild ends
  with the run's last event and its file holds no `end`.
- **The files of failed loads belong to the inputs**, as of 2026-12-30, each in its place in
  the order. After a crash a `load` can fail before the next good one stands. The good run's
  `reset` then names the failed run, and the failed run's own `load` names the run before it,
  so the names go back step by step to the run that crashed. With each failed run's file
  given, the crashed run is proved over and its lost turns are said. With one left out, the
  crashed run's file is refused where it holds no `end` (section 5), and a bare record of it
  is named in `runs_open`. **A step that no record holds stays open**: an agent that dies
  after admin moved its mark and before its first record leaves no `load` to read, and the
  refusal is right there. The failed run's own `reset` was read in WeaverAgent's code and
  not yet in a real record: the test's records are made up.
- **A run that plays on from another is none of the agent's own**, as of 2026-12-30. A person
  may cut a run at a turn and play on from there with a changed message, and the new run's
  `load` says so in `lineage.built_from` (`parent`, `run`, `through`). The agent went on
  without it, so that `load` proves no run over and no turn lost, whatever else it names. A
  rebuild with no cut ends with the last run of the agent's own, and the report names each
  run passed over in `runs_played_on`. A cut that names a turn of a played run rebuilds that
  run's state, and names the run in `runs_open` as any other where it may still be written. A
  record of played runs alone is read as before. **A rebuild goes through such a run only
  where nothing is left out in silence**, as of 2026-12-30. Its `load` names in `changes` what it
  landed over its save point, and the walk follows that. Where it names none, and the record
  does not show that it was cut where its save point stands, the turns between the two would be
  missing, and the rebuild refuses with `run_plays_on`. It is so for a run that went on from it
  after a crash too. **An agent's own play-on was read on 2026-12-31**: its `load` holds the
  member and `changes`, and the rebuild ended with the agent's own last run, named the play-on
  under `runs_played_on`, and held nothing of its changed line. The records of the tests are
  made up.
- **Two runs of one agent may stand open at once in one record**, as of 2026-12-31: the
  agent's own, and one that was cut from it while it goes on. Each is read by its own name, as
  if the other were not there, and the side run's `load` ends no run (`tests/two_open.rs`). No
  agent writes such a record yet. **It rests on two things that this crate cannot see to.**
  The side run's `load` says `built_from`. And each run has a file of its own, since a run's
  file holds one run (section 5).
- **A run that began while another was open, and does not say what it is, is refused**, as of
  2026-12-31, by the word `runs_overlap`. Read as the agent's own next run it would put its
  state in the place of the agent's: a rebuild of such a record ended with the side run,
  without the later turns of the agent's own, and answered 0. **It is seen by the order of the
  lines in one record alone**: the run's first line stands between two of the other's.
  - With no cut, one such run anywhere in the record refuses the rebuild, since which run is the
    agent's last is then this program's to find.
  - A cut names its run, so it is refused only where the rebuild stands on such a run, and
    `--over-save-point` likewise. A cut of the other run gives what it gave.
  - A run that says `built_from` leaves nothing in doubt. It passes, and so does the agent's
    own next run where it began while such a side run was still open.
  - **From two separate files it cannot be seen**, and the rebuild answers as before. The member
    in the `load` is the guard, and WeaverAgent's to write.
  - **A replay of such a run is refused too**, by the same word and the same check: in
    `preload --diagnostic`, of every run where it has no cut, in `replay-plan`, and beforehand
    in `chat`'s `no_replay` (section 13). The run's record would lack the turns it was fed.
  - Only runs of one session are held against each other.

**A real record that holds `changes` was read on 2026-12-29**, of a trial with a stand-in for
the model. Every test of it reads a made-up one.

```graph
node: analysis-rebuild-follows-the-lineage
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-rebuild-follows-the-lineage
```

```graph
node: analysis-a-side-run-ends-no-run
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-side-run-ends-no-run
```

```graph
node: analysis-a-run-that-does-not-say-is-refused
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-run-that-does-not-say-is-refused
```

**`--over-save-point` gives what a run landed over the save point it opened on**, as of
2026-12-30: the second stream of a play-on (`weaver-admin-operator-contract` section
8.21.1). The agent restores that save point itself, so the walk back ends there, and no
file from before it is asked for, but in the one case below. `src/over.rs` holds it.

- **It stands with `--through <run>:<turn>` alone**, the turn that is the last to be kept.
  Neither `--as` nor `--diagnostic` goes with it: the agent's state is found by the
  session's own name, so the stream keeps that name.
- **A save point that a run on the way names must be on the way too**, as in an ordinary
  rebuild, or that run held what the stream does not say. The save point under the stream was
  itself built from the runs behind it, so one that is not met on the way is looked for there.
  That alone may ask for a file from before the save point: without it the answer is
  `run_not_held`, and `other` where the way does not lead there.
- **What lands** is the run's own lines up to the turn's close. Where its `load` landed the
  changes of a crashed run, that run's lines come first, up to the last one landed. Where a
  run on the way had taken the save point itself, only its lines past it land.
- **The rule is the recorded one**, read as an ordinary rebuild reads it.
- **What would come out short is refused**, each by a word: `no_save_point`; `state_lost`,
  where a run on the way had lost events by then; and `run_not_held`, where an input
  is missing or ends too early. The agent would play on from less than its run held, and a
  different answer would be laid to the changed message.
- **The report's `over`** names the save point: `save_point`, `run` and `sequence`, as the
  `load` holds them. Its `mode` is `over_save_point`. **Its `change`** names the turn after the
  cut, `at`, and `from_sha256`, the digest of the source's own message there. It is `null` where
  the source holds no later turn, or the agent's own at its shutdown (section 5), whose message
  nobody wrote. A turn that is `unsettled` gives its digest. No page has to hold that rule. A message that does not read
  leaves the member out.
- **The count of lines that landed may be lower than the count sent.** The stream holds also
  what a table's schema refused in the run itself, and the agent passes over it uncounted. No
  rule here holds the two equal.
- **A run that plays on is not gone back into**, as of 2026-12-30, neither to replay it nor to
  play on from it: its record lacks the turns it was fed. The word is `run_plays_on`. **One
  check says it** (`src/lineage.rs`), for this stream and each run on its way back, for a
  diagnostic preload with a cut or without one, and for `replay-plan`, so that it opens in one
  place. `chat` says it beforehand under `no_replay` (section 13). The same check refuses a run
  that may play on and does not say so, by `runs_overlap`.

Read on 2026-12-30 on a real run that had been killed: through its last whole turn the
stream held as many lines, and ended at the same sequence, as the next `load` says of the
changes it landed. On 2026-12-31 the two streams were held against an agent's own play-on: the
`from_sha256` of the report is the one that the run's `replay.changed` holds, and the stream
held as many events, and ended at the same sequence, as its `load` says of the changes it
landed. The records of the tests are made up.

```graph
node: analysis-a-play-on-lands-over-its-save-point
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-play-on-lands-over-its-save-point
```

**A preload holds at most 268,435,456 bytes of record**, all its inputs together, as of
2026-12-30, since it holds them at once in about two and a half times the memory. More is
refused as `record_past_bound`: the files by their sizes before one is opened, and a pipe
once it has given more. The largest real run met is under a megabyte. A record of many runs
may pass the bound, and the run that is wanted is then given alone.

**The completed preload reports what it selected.** The report names mode, source
session, destination session, effective election, projected count, seal, and, as of
2026-12-30, the stream's own `bytes` and `sha256`, over every byte written, opener and seal
among them, so that whoever carries it on can say what it is before its first frame. It reports
the rule used rather than claiming the destination was unused. The wire still carries
only the existing opener, distillates, and seal, with no policy added to state.

```graph
node: analysis-preload-reports-effective-selection
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-preload-reports-effective-selection
```

**The preload takes a cut, as of 2026-09-04.** `preload` accepts `--through
<run>:<turn>`, a run of the record by its reference and a turn within it, and projects
every event of the record through that turn's close and none after it, the seal
following as before, so a session can stand on a prefix of a record rather than the
whole, under the distinct destination required above, per `weaver-state-PRD`
section 4 and issue #432. The cut is by turn because the
turn is the record's own unit and a cut inside one would land a generation without its
close. A run the record does not hold, or a turn that run does not hold, refuses before
anything is sent, naming it, and a turn named without its run is refused for the same
reason the floor's `Cut` carries one: a turn's number recurs across runs. `--as
<session>` lands the projection under another session name, every distillate's session
member rewritten as it crosses and run and sequence as recorded, which is what a branch
needs, because the member bounds every answer to the session its opener declared. For
the offline save-point builder this verb is the door's driver as it is under the
diagnostic binding, per `weaver-analysis-state-contract` section 1, and the operator runs
the two side by side in either. Under the binding admin names the door and dials it never,
and the load's enter parks until this verb's seal. **The cut is the named
turn's close event**, every event through it crossing and none after, and a turn the
record holds without its close refuses naming the turn, because a cut inside a
generation is what the cut-by-turn rule exists to refuse and a run that died mid-turn
holds exactly that. The rename touches the envelope's session member alone. The
perturbation is two-sided and each side names its removal: drop the cut and events
past the named turn cross, drop the rename and every distillate keeps the record's
session under an opener that declared another.

**`--run <run>` picks one run, whole**, as of 2026-12-30, for a record that holds many. It is a
cut that names no turn, so everything said of a cut holds for it, the distinct destination
too, and one cut is taken and not two. In ordinary mode the position is the run's last
event: the rebuild follows that run's lineage (above), and a run that began later lands
nothing and refuses nothing. In diagnostic mode what crosses is the run and the prompt it
opened under, as with a turn (section 15). **What follows its last close crosses too**, so a run
that ended inside a turn is fed with that half turn, which WeaverAgent's replay refuses:
`--through` names the last whole one.

```graph
node: analysis-preload-cuts-and-renames
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-preload-cuts-and-renames
```

```graph
node: analysis-seal-ends-the-preload
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-seal-ends-the-preload
```

**The preload writes its stream to standard output and mints no identity**, as of
2026-12-03. The claim is renamed from `analysis-dials-as-invoked`, whose name no longer
says what is true. `preload <trace> -` writes the opener, one distillate per elected event
and the seal to standard output, byte for byte what the sender writes to any writer, and
nothing else there: its report of what crossed goes to standard error, after the seal,
and the line of what the crate does not know, where there is one, after it (section 2). A
target other than `-` refuses before a byte is written, and so does every preflight
refusal, so a refusal leaves the channel empty. This crate opens no socket and presents no
credential.

**Weaver Web carries the stream, and the rest of the road is WeaverAgent's**, built as of
2026-12-30. The stream of a replay crosses admin-con in frames, under the ask `replay` of
`weaver-admin-operator-contract` section 8.21, and so does the second stream of playing on
(section 8.21.1). Both go through the root program to the worker, and neither comes to the
state member's own door. What still comes to that door is the preload of a load whose own
declaration is diagnostic, which the operator carries there by hand
(`weaver-analysis-state-contract`, Parties).

```graph
node: analysis-preload-writes-to-standard-output
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-preload-writes-to-standard-output
```

**One preload per standing of this driver.** The owing is the contract's and this
crate meets it by structure: a run of this crate opens one channel, sends one
preload, seals, and closes, so a second preload is a second run. **The member's
door outliving this driver is not this crate's concern**, per the contract's same
clause, and a retry is a new run of this crate rather than a second preload inside
one. The instrument is a compile-fail pin on the shape that would break it: no call
sends a second opener on a channel that carried one, the sender being consumed by
the seal.

```graph
node: analysis-one-preload-per-run
kind: assertion
tag: compile-fail

edge: asserts
from: weaver-analysis
to: analysis-one-preload-per-run
```

## 5. The reading, and the gate

**The diagnostic-trace's parse is the serving parse's sibling and answers to a
different authority.** The line is the same line and the envelope the same
envelope, per `weaver-diagnostic-Spec` sections 2 and 3.1, so section 2's rules
above bind here unchanged: skip unknown content in semantic interpretation,
derive nothing absent, and retain raw projection material. **What differs is the kind
set**, and `weaver-diagnostic-Spec` section 3.2 is
authoritative for it, a divergence being a defect against that document rather than this
one.

**Which record this crate holds is answered by the record.** A bracket opening with
`replay.opened` is a diagnostic-trace and one opening with `load` is a serving
record, per that Spec's section 4, so this crate reads the first event rather than
its invocation to know what it was pointed at. `read` refuses every record but a
diagnostic-trace, and `signals` reads as a serving record what is not one.

**The gate is the outcome the record states.** Per the charter's section 3 as
settled: this crate produces its reading where a bracket closed certified, `read` produces
the divergence of one that closed diverged beside a certified null pass, no verb produces
either where one closed abandoned, and **produces nothing for any unclosed bracket, on the same terms
whichever way it came to be unclosed**. A pass that died and a pass still running
leave one absence between them, and this crate does not try to tell them apart,
because treating the end of available bytes as the end of a run is exactly what the
marker exists to stop.

**The outcome is read as the string the close holds, as of 2026-12-24** (this
repository's issue #54). A close's `outcome.kind` is decoded as a JSON string before it
is matched, in `read` and in `lens`, as `signals` and the header's `bracket` decoded it
already, so a spelling with an escape, which JSON allows of any character, is the word
it spells: `"\u0063ertified"` is `certified`. Until that date `read` and `lens` matched
the raw text, so such a close stated no outcome under `read` and refused the reading
under `lens`, while the header of the same answer called the bracket certified. No
writer known escapes one, and the reading is of the string all the same. A kind that is
no string states no outcome, as before, a list holding the word among them, and `lens`
names it in its refusal as the record spelled it.

```graph
node: analysis-gates-on-the-stated-outcome
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-gates-on-the-stated-outcome
```

**The reading drains its input and keeps nothing but the report**, per the
charter's section 3 as amended on the operator's ruling of 2026-08-30. The stream
is read once in landing order, the report carries the evidence it rests on, and no
member of this crate retains the drained bytes. What is kept of a run is Weaver
Web's to decide: its store keeps every run until a person drops it
(`weaver-web-Spec` section 7.11). The charter
carries the licence, the certification's exactness per payload, and the
bound. **What the licence's members gate is the claim and never the drain**: the
report names the device model and the code identity the evidence came from -
both members of the charter's licence, at the precisions that clause states,
their source the deposit the operator holds until the record event that
clause names as owed lands - and a report that cannot establish either says
so and carries no reproducibility claim, the absent member otherwise reading
as one. **The `read` report still cannot establish either member.** Its output
carries the run, reader election, and outcome, and its invocation takes no deposit.
Only `signals` reads an explicitly named deposit through `src/deposit.rs`, under
the summary clause below. That reader does not discharge the reading report's
licence obligation.

**The null replay is elected by this crate's own procedure and not by its control
over the load.** The reader's election rides the declaration and is the operator's,
per apex section 8, so what this crate elects is the order it consumes outcomes in:
`read` takes a null pass's outcome first, and where no certified null pass stands in the
record it produces nothing regardless of what a reader pass beside it reported. **`signals`
and `lens` gate on the close of the bracket they read alone**, and do not ask that a null pass
stands. So whoever wants the rule whole runs `read` first. **A null pass is one whose opening
says `reader_elected` is `false`**, as of 2026-12-31. One that leaves the member out, or holds
no boolean there, was taken for the null pass until that date. It is none, and `read` gives it
as `null` beside a null pass that stands. **A readout from an uncertified replay is a
picture of an unknown run**, per `weaver-diagnostic-PRD` section 4, and the gate is
this crate's half of that rule.

```graph
node: analysis-null-replay-gates-the-rest
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-null-replay-gates-the-rest
```

**It writes no record and nothing it produces reaches a decoder.** What this crate
makes is a reading, held or written wherever the operator directs it, and its only
seam into the agent sends material rather than instruction, per the charter's
section 2. The instrument is the compile-fail absence of any write surface toward
either record: no call constructs a trace writer, and the preload's sender takes
distillates and never events.

```graph
node: analysis-writes-no-record
kind: assertion
tag: compile-fail

edge: asserts
from: weaver-analysis
to: analysis-writes-no-record
```

**The lens is loaded here and applied here, and the reading it produces is
the layer trajectory.** The artifact is section 3's: the manifest judged
whole before the file is opened, the header's tensor names answering
before any tensor's data materializes - which is what the format election
bought - and the matrices then held to the manifest one layer for one. The
application is the source's own arithmetic and this crate restates it
rather than inventing one: `unembed(J_l @ h)`, the transport at the layer
the column came from, then the model's own final norm and unembedding, per
`weaver-analysis-PRD` section 1's naming of the reading as this crate's.
**The weights this crate reads for that step are the artifact's own**, the
same safetensors the manifest's hash identifies, so the reading needs no
inference runtime: a matrix multiply, a norm, and a second multiply are
the whole of it. **The second multiply is applied across the cores by
disjoint row ranges**, as of 2026-09-03: the head is a hundred and fifty
thousand rows against one normalized residual, and each row's sum runs in
one thread in index order, so the logits are the single-thread reading's
to the bit and the exactness section 6's compare rests on is untouched by
the parallelism. The threads are the standard library's, scoped, because
section 1's dependency set is five crates and speed is not a reason to
make it six.

```graph
node: analysis-threaded-head-is-bit-identical
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-threaded-head-is-bit-identical
```

**The control precedes every reading and gates it.** At the final layer,
with no transport, the model's own unembedding must rank the token each
position drew at or within the reading's stated bar, and below the bar
this crate produces nothing and says the rate: the pairing, the layer
convention, and the numerics are what the control establishes, and a
trajectory printed over an unestablished pairing is a picture of an
unknown alignment. This is the no-reading-from-an-uncertified-replay rule
one level down, and it is the crate's own bar rather than the record's.

**The control passes only on scores that tell the tokens apart**, as of 2026-12-31:
- **a tie counts against the drawn token.** It ranks behind each other token that scores as
  it does. A final column of zeros scores all alike, and every token drawn was the first;
- **a column that gives a score that is no finite number is not read.** The control refuses
  and names the position, and a layer of it is under `skipped_layers`. Each comparison with
  such a score is false, so there too every token was the first. A value of `1e30` is enough,
  since its square is past an `f32`;
- **`--min-top5` is a rate from 0 to 1.** `nan` was taken, and no rate is below it.

```graph
node: analysis-control-gates-the-reading
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-control-gates-the-reading
```

**The reading's rendered form is Weaver Web's, settled 2026-12-30.** This crate writes the
reading as JSON lines and draws none of it. Section 4 of the charter, in the clause the
operator approved that day, says that Weaver Web builds every page from what this crate
emits and that this crate has no front end. So the form waits for no act here, the
instrument suite's among them.

**A capture's columns are paired by turn and by the measurement's own
order.** A record holds several brackets and positions repeat across them,
so a column is keyed by its turn beside its position, and a turn's
measurement consumes exactly the positions gathered for that turn - the
output order being the draws' own order, the same pairing the field's
realized rank encodes. `lens` holds no turn: there a measurement consumes the columns landed
since the one before it. A column that pairs with no drawn token is not read.
**A generation that drew nothing has no column and lost none**: its
`output_tokens` is empty, and `compare` and `lens` read the rest of the record
as if it were not there. Where a record drew no token at all there is nothing
to compare or to read, and both verbs refuse and say that, not that a column
is missing.

**A capture that lost a column is compared with nothing**, as of 2026-12-28. A
replay writes one column for each drawn token, so `compare` refuses a record
where a measurement's tokens and its columns differ in number, naming the side,
the turn and both counts, as `lens` does. Until that date two captures that lost
the same column agreed over the rest and were called identical, and that verdict
is what lets a capture be thrown away.

**Two captures compare exactly, and this is certification step 3's own
check performed where both records are held.** Per
`weaver-diagnostic-PRD` section 4 as measured: within one device model the
comparison is exact, so two captures of one source under one declaration
agree value for value or the comparison names the first disagreement with
its turn, position, and layer. **Cardinality is checked and never
truncated**: differing layer counts, differing widths, and an empty column
set each refuse rather than comparing what happens to align, an equal-and-
empty comparison being a verdict over no evidence. **This is what licenses
the discard**: a capture the comparison vouches for is derivable, per the
charter's section 3, and the licence is only as good as the check.

```graph
node: analysis-captures-compare-exactly
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-captures-compare-exactly
```

**`compare` gives no verdict over what is no capture, as of 2026-12-31**, since an identical
one licenses the discard. The refusal is `incomparable`, names the left or the right capture,
and stands before the loop, the member and every value:
- **a replay that did not close certified**: one that closed abandoned or diverged, or with an
  outcome that does not read, one that never closed, and one whose opening the record does not
  hold. The refusal says which. Until that date `compare` read no close, against section 3,
  by which a record is a capture only where its bracket closed certified, and against the
  gate above;
- **the columns of two runs.** A column is kept by its turn and position, so a second run's
  took the place of the first's, and two files whose first runs differed were identical;
- **two columns at one position of one turn**, for the same reason, in one run too.

Where the capture's source is given, the tie is asked first (below), so an outcome that this
program does not know is `source_differs` there. **A record that holds no part of a replay has
no close to ask**, and is compared as before by its own `load`: an older record of columns, and
none that a replay writes today.

```graph
node: analysis-only-a-capture-is-compared
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-only-a-capture-is-compared
```

**What composed a capture is read from the run it replayed, as of 2026-12-31**, in
`src/source.rs`. A replay's record holds no `load` (`weaver-diagnostic-Spec` section 3.2), and
the rule below asks one, so until that date `compare` refused every capture of a real agent as
older than the fact. The caller gives the record of the source after `--source`, one for both
captures or one for each, and the rule below reads the `load` of the source's run there, for a
capture that holds a `load` of its own too.

**A capture is tied to its source by what it holds, and before the `load` counts for anything:**
- by the run and the turn its `replay.identity` names, `replayed_run` and `through`. A capture
  that lacks one, as each whose holdings came by the preload door does, is `source_not_named`,
  since no record can be known to be its source's. A record without that run is `run_not_held`,
  and one where that turn did not close is `turn_not_held`;
- by the session, `replayed_session`;
- by every generation it holds: the turn, the model, the weights' digest, and each token that
  went in and came out, by the rule of `replay-result` (section 17). One that parts from the
  record otherwise than its own close says, or that shows no generation, is `source_differs`.

**`fed_sha256` is not held to.** It is of the stream that `preload` wrote, whose bytes follow the
version of the program that wrote it, so another version may write another stream of the same
turns. The tokens are what the model was fed, and they are compared one by one.

**A capture that names its source and holds no `load`, with none given, is `source_not_given`.**
Each of these is the `reason` beside the sentence, and a page asks none of them. A source with a
break in it, or a run's file with no `end`, refuses as a capture does. The verdict names under
`sources`, for the left and the right, the `run` and the turn it went `through`.

**No capture is dropped on the word of an older `compare`**: an identical verdict licenses the
discard only where both sides were tied so, or hold their own `load`.

```graph
node: analysis-a-capture-is-tied-to-its-source
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-capture-is-tied-to-its-source
```

**The comparison reads each record's `load` event before it reads a value**, as
of 2026-09-07 per the charter's section 3: the composer, by its binary and, where the
loop is a file, by the file's sha256, and whether the state member stood, both as
`weaver-trace-Spec` section 3 spells them on the payload. The file's path is read and,
as of 2026-12-24, not compared, and from that date every other member of the composer
is, one this crate does not know among them (the loop-file rule below). The loops the
`load` laid are compared after the composer (the laid-loop rule below). Two records
naming different composers, or one standing the member and one not, refuse as
incomparable with the differing fact named. **Only a record whose `load` names no
composer and does not say whether the member stood is older than the fact, and the
refusal that calls it so is said of no other**, on the Planner's ruling of 2026-12-26
(this repository's issue #56). A composer that names nothing at all names none here. A
`load` that says one of the two is a current record, and refuses for what it does not
say. One that names no composer refuses in the words of `compare-runs`, and so does one
that does not say whether the member stood, beside one that does. Where neither says it,
`compare` refuses the pair, which `compare-runs` compares, since a match here licenses a
discard. **The composer is read first, whether or not the member is said**, so a member
that is wrong in it is named and two composers that differ refuse as two loops'. Until
that date a `load` that did not say was called older than the fact before its composer
was read. **Where one record holds several `load` events, the one read is the last that
holds a composer that is not `null`, whatever it names, or that says whether the member
stood**, for both and for its loops. Only a `load` that holds neither is passed over. A
later one whose composer names nothing is read, and refuses: the record was loaded again
by a loop nobody named, and comparing the earlier composer could be a false match. A composer that names its
loop file and not the file's bytes is a current record, and refuses in the loop-file
rule's own words (below). **A composer's `file` and `sha256` are read whether or not a
`binary` stands, as of 2026-12-24** (this repository's issue #54). A composer that names
no `binary`, an empty one, or one that is no string is read for the two members as any
composer is, and a member that is wrong in it, a `sha256` that is no sum, a `file` that
is no string, or a `file` with no sum, refuses in the loop-file rule's words, as
`compare-runs`, which asks no `binary`, says it of the same composer. Until that date
the reading stopped at the missing `binary`, and such a composer was called a record
older than the fact.

**A composer that names a sum and no `binary` is compared by the sum, and only a
composer that names nothing at all is refused for that**, on the Planner's ruling of
2026-12-24: `compare-runs` is right, and `compare` reads as it does. A composer names
nothing where it holds no `binary` that is a string and not empty, no `file` and no sum.
`{}`, `{"binary":""}` and `{"binary":7}` name nothing, and so does a composer that
holds only a member this crate does not know: such a member names no loop. Two equal
composers that name nothing still compare in `compare-runs`, which is the one place the
two verbs part on a pair of composers: one that does not parse refuses in both (below).
Two composers that name one sum and no `binary` are compared, where until that date `compare` refused each as older than the
fact. **The `binary` member still has to agree over one sum, as it does in
`compare-runs`**: a `binary` on one side alone refuses as two composers', and so do two
spellings of what is no name, an absent one beside an empty one among them. A composer
that names a sum and no `binary`, beside a compiled loop, refuses as two loops' in the
sentence of 2026-09-07. **What is wrong in either composer is said before a composer
that names nothing is refused**, the left side's first, which is `compare-runs`'s order
and stands on the same ruling. A composer that names no `binary` and a member that is
wrong is never called older than the fact.

**A composer that is no object refuses in both verbs, named**, on the Planner's ruling
of 2026-12-24: a number, a boolean, a string or a list. `weaver-trace-Spec` section 3
writes the composer as an object, so nothing this crate knows wrote it, and it holds no
member to read. Both verbs say it in one sentence after the words that name the side:
"composer is {composer}, which is not an object, so it names no loop and is not one
this crate reads", the composer spelled by no more than 64 characters as a member that
is wrong is (the loop-file rule below). It is said ahead of any member, the left side's
first. Until that date `compare` called such a record older than the fact, and
`compare-runs` matched two of them whole, so two alike compared. **A `null` composer is
no composer**, as an absent one is, in both verbs.

Each of these refusals stands ahead of the token-path check, because a prompt assembled
by another loop diverges at the first token and the token-path refusal would report
that as two runs rather than as two loops. **The
instrument is perturbation**: drop the composer check and two records naming
different loops compare, drop the member check and a record standing the member
compares with one that did not, drop the mute rule and a record naming neither
compares as though it named the same.

```graph
node: analysis-compare-refuses-across-loops-and-members
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-compare-refuses-across-loops-and-members
```

**The reading is taken as the stream drains, and the drain is the class's
rather than the lens's.** `diagnostic-replay-loop` names the diagnostic
loop a class with an interchangeable reader, so what this crate builds is
one drain over the record's events with readers above it: a reader
consumes events as they land and holds only what its own reading needs.
The lens is the first such reader and sets no precedent the next one must
break.

**What a reading holds while it drains is bounded by one turn.** The
control needs each position's final-layer column against the token that
position drew, and the drawn tokens arrive with the turn's measurement
after its columns, so the final-layer columns of the turn in flight are
held until that measurement pairs them, the ranks are taken, and the
columns are dropped. The trajectory's own columns are held only for the
positions the analyst named. **So a reading costs one turn's final layers
and the named positions, never the record**, whether its path names a file or a stream
such as a FIFO, which is what makes the discard licence a live property rather than a claim about
storage.

**On a stream the analyst names the positions, and the default spread is the file's
alone.** A spread over the whole record cannot be chosen without the whole record, and a
reader that buffered to find one would have kept what a drain exists not to keep, so a
stream with no named positions refuses rather than silently retaining. **The file's
default spread is eight positions**, defined here since 2026-09-04 because the clause
named one and nothing defined it, which left the file branch refusing with an empty
list: the record's generated positions in order, the first and the last among the eight
and the rest evenly spaced between them by index, every position where the record holds
eight or fewer. The file is read twice to take it, once to learn its positions and once
to read, because a file can be, and the analyst's `--positions` replaces the spread
rather than adding to it. The control runs over every position in both cases.

**A reading is produced only where the record's own bracket closed
certified**, per the charter's section 3 and the gate above: the outcome
arrives at the end of the stream, so the reading accumulates while the
stream runs and is emitted after the close, and a bracket that closed
otherwise or did not close produces nothing. A readout from an
uncertified replay is a picture of an unknown run whether it was read from
a file or from a stream.

**What `lens` is asked and what it writes.** `--layers` names the layers read (2, 6, 10, 14,
18 and 22 where it is not given), `--topk` how many tokens of each (5), `--min-top5` the
control's bar (0.9) and `--rms-epsilon` the norm's (1e-6). Its first line is the control:
`control`, `weights`, `positions`, `top1`, `top1_rate`, `top5` and `top5_rate`. Under the bar
nothing follows it, and standard error holds `refusal`, `top5_rate` and `min_top5`. Over it
comes one line for each chosen position: `turn`, `position`, `drawn`, `trajectory` by layer,
and `skipped_layers` where a layer asked for could not be read.

**`read`, `compare` and `derive` drain too, as of 2026-12-30.** `read` keeps the record's brackets and
one entry of facts for each run, so a capture of any size is gated. `compare` keeps the
columns of its left record as numbers and none of their text, and judges each of the right's
as it lands, so of two captures it holds one. **It holds at most 2,147,483,648 bytes of
them**, and refuses more as `record_past_bound` where the bound is passed and not at the
record's end. The bound is of the columns and not of the file, since a record of any size
without them costs next to nothing. The largest real capture met, of 3.6 GB, holds about half
of it. **`derive` keeps of each run its first event and the first to hold each value
that the declaration reads**, and the events of the turn a cut names, since no other can
change its answer. Until that date all three held their inputs whole, and `read` died for want of memory
on a real capture of 2.5 GB. **An input that does not read, or is not UTF-8, is named** in the
refusal of every verb that drains, since a verb may take several.

```graph
node: analysis-reading-drains-within-a-turn
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-reading-drains-within-a-turn
```

**A position's field is read from the record on the same drain, one position at a
time and never the record.** The record already carries what else had mass at a
generated position: under the field election a `model.field` event stands at every
position the generation retained, per `weaver-trace-Spec` section 3, carrying the
position as the resident length at the draw, the ranked candidates with their
probabilities, and the rank the draw landed on. So the `field <record> --position
<turn>:<position> [--run <run>]` verb, added 2026-09-04 for the trace surface's click
on a spike, adds no reading of its own. Its reader drains a file or a stream as the
signals reader does, keeps the one `model.field` event whose turn and position match
the address, splices the ranked list as the record spelled it rather than parsing and
re-rendering a probability, and drops every other event as it lands, so twenty
thousand positions cost the read one position. **The drawn token is the candidate at
the realized rank** where that rank is within the list, and where the draw fell past
the reported depth it is the entry of the generation's `model.measurement`
`output_tokens` at the field's ordinal within that generation, the fields pairing with
the drawn tokens one for one in landing order because the stop token is neither
retained nor ranked, and where neither answers it is absent rather than invented. **It is
absent too where the measurement did not draw as many tokens as fields stand before it**, as of
2026-12-30, or a `load` stands between: the fields are then not all its own. A generation's
fields land before its `model.request`, so no request parts them. In every real
generation read for this rule the two numbers are equal. **Each run's fields are counted apart**,
since the lines of two may stand among each other. One
line answers per run holding the position, each naming its run, because turn keys
repeat across the runs of a serving record, and `--run` narrows the read to one run
and ends it when that run has answered. **It gates on no certified close**, unlike the
lens: the field is the record's own fact about a position and not a reading taken
over a replay, so a serving record and a diagnostic record answer alike, the
diagnostic bracket's close ending the read as it ends every reader's. Three refusals,
each typed as the others are. A record holding no `model.field` event at all refuses
as the field not having been elected, or as elected and unproduced where the `load`
carried a depth. A position the record does not hold at that turn refuses naming the
address. An address that is not `<turn>:<position>` refuses naming what was given.

**The per-position signals are read from the record on the same drain, as a
series, and this reader needs no tap, no lens, and no weights.** Every generation's
`model.measurement` carries the tokens it drew, the distribution's entropy at each
position unconditionally, the drawn token's surprisal where that election stands,
each paired position for position with the drawn tokens, and a `perplexity` for the
generation wherever a distribution was read, per `weaver-spu-Spec` section 6. So the
series a reader wants, where the model was uncertain and where the token it drew
surprised it, is in every record, serving and diagnostic alike, and this reader
pairs and emits it and derives nothing. It is the class's second reader, standing
since 2026-09-02 with the drain: it rides the road the lens rides and shares nothing with the
lens but the road. It keeps no line of the record, and holds the points and each generation's
entry until the end, since the summary goes first. **It refuses a run that holds an event after
its `unload`, a late or second `load`, an unreadable score or sampling, or two sessions,
declared samplings or weights hashes.** **A point is addressed by its
ordinal within its generation**, zero-based, which is what a series is drawn
against, **and not by the position the field read above addresses**, the resident
length at the draw. The record carries both coordinates for one drawn token, each
reader emits the one it reads by, and the conversion between them belongs to a
reader of the record, which holds the residency fact it needs, and never to a
consumer of the series, which does not. **Absent
stays absent.** A missing
vector is not invented and a vector shorter than the tokens is not stretched, so a
generation without the surprisal election carries an entropy at every point and a
surprisal at none, and a consumer that fills an absence with a zero is lying about
the election. **A spike is a rule and not a threshold**: the positions whose
surprisal exceeds the series' mean by `k` of its deviations, the caller naming `k`,
empty where fewer than two positions carry a surprisal, and which figure a view may
draw from is a contract's clause rather than this crate's. **The mean, the deviation and
the comparison are taken in f64**, as of 2026-12-24: a running f32 total rounds each
small surprisal it adds, so over a long run the bar drifts. On a real run of 871,040
points the f32 sums named 32,368 spikes and the rule names 32,372. **The perplexity is
held in f64 too**, since the record spells one: an f32 wrote `1.2345679` for a recorded
`1.2345678901234567`. It is read to the nearest f64, so the shortest spelling the record
gave it is the one the summary writes. **It gates only the
record that has a gate.** A serving record carries no bracket and none is owed, it
being an account of what happened rather than a claim that something was
reproduced, and a diagnostic record's series is produced only where its own bracket
closed certified, per the gate above and `weaver-diagnostic-PRD` section 4, the
close ending the read as it ends every reader's. **The summary carries, per
generation, what a store keyed by position converts from**, as of 2026-09-05 per
issue #461: the turn, the perplexity where the record holds one, the resident count
as the generation closed as `model.output` reported it, and the count of output
tokens, and this reader reports the two counts and derives nothing from them. The
counts are the record's own facts, the closing count including the terminator per
`weaver-types-Spec` section 4.4, with `weaver-spu-Spec` section 4 for why, and the
input identifiers being the turn's delta per that Spec's section 6, so the derivation
is the consumer's at ingest, subtracting the drawn
tokens and the terminator from the closing count, and a reader that reported the
previous closing count plus the delta in the resident's place would be wrong on
every first generation by the identity prefix. A generation whose `model.output`
the record does not hold carries no resident count, absent rather than derived.
**The summary carries the record's identity of the artifact too**, as of 2026-09-06
per issue #465 and `weaver-analysis-web-contract` section 3: the weights hash the
generation's measurement carries, per `weaver-spu-Spec` section 3, spelled as the
record spelled it, so the sentinel crosses as the empty string it is, a hash the SPU
could not compute being a fact of the record and not an absence, and the member is
absent only where the measurement carries none. This reader reports it and derives
nothing, and it is the source the run row of `weaver-analysis-web-contract` section 2.2
fills from, the row the web renders from its own repository since 2026-09-26. The
`signals <record> [<k>]` verb, `k` two deviations where none is named, renders the
summary first, one object naming the position count, how many carry an entropy and how
many a surprisal, and the generations by turn with those members, then one line per
point carrying turn, ordinal, token, entropy, and surprisal, and the spikes with their
bar on standard error. **An absent member is omitted from the object and never rendered
null**, on the record's own absent-not-empty rule, so a reader tells a member this verb
did not send from one it sent, and the sentinel is sent. A record holding no measured
generation refuses, typed as the others are.

```graph
node: analysis-signals-keep-absence
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-signals-keep-absence

node: analysis-summary-reports-residency
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-summary-reports-residency

node: analysis-summary-reports-the-record-identity
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-summary-reports-the-record-identity
```

**The summary names the record it was read from, twice**, as of 2026-09-09 per
`weaver-analysis-web-contract` section 2.2 and issue #521, per generation on the
wire and once per run in the reader's row on the weights hash's own rule. **The
record's session** is the envelope's `session`, spelled as the record spelled it,
absent only where a record predates the member. **The record's digest** is sha256
over the run's own lines, every line whose envelope names the run and no other, each
with its terminating newline, in the order this crate drained them, spelled as
lowercase hex. It is computed as the bytes pass and retained no longer than they are,
which is the drain's own rule above applied to a hash: the report carries the digest
and never the lines. **A run is whole when its `unload` landed and the drain began
at or before its `load`**, and the digest is absent otherwise. A run that died has no
`unload`, per `weaver-trace-PRD` section 4.3, and a reader that drained every line
that exists has still not drained the run, because the queue's forfeited tail is
part of what the run was and nobody can vouch past it. A drain that opened after the
run's first line saw a suffix, and a digest of a suffix would read as a digest of the
whole. **Absent says this crate could not vouch for the bytes, and never that it
vouched for the bytes it happened to see.**

**Read from a run's file, a run is whole only where the copy also holds both the run's
`run` line and its `end`, and no break of section 2 anywhere in that run's file**, as of
2026-12-21. A break after the `end` is the file holding more than its run, so a digest
over it would vouch for a copy section 2 does not read as a run. Where several files are
read as one record, a break in one file takes no other run's digest.
- A `gap` or a `malformed` line is the agent saying it did not carry lines.
- Every other break of section 2 is the copy saying it does not hold what was sent.
- In each case the digest is absent.

The digest stays sha256 over each `event` body whose envelope names the run and no
other, each with its newline, in order: the rule above, applied to the bodies. So a
whole run read from its file has the digest its bare record gives, and a store keyed by
digest keeps its keys across the change of road. One edge stands apart: a bare record
whose last line has no newline hashes that line without one, while the same event
crossing from a run's file carries its newline, so the two digests of that run differ.
The bare road is read as before, its digests unchanged. A reading that stops before the run's
end, as `signals` over a diagnostic record stops at the bracket's close, has no digest
on either road, as today: only a run opening with `load` is whole by the rule above.

```graph
node: analysis-summary-reports-the-record-session
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-summary-reports-the-record-session

node: analysis-summary-reports-the-record-digest
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-summary-reports-the-record-digest
```

**The summary carries the seated prefix's length on every generation's entry, the reader
holding it once per run**, as of 2026-09-09 per `weaver-analysis-web-contract` section
2.2 and issue #527: the resident length before the run's first turn's input, which this
crate derives from the run's first generation and from nothing later, the closing count
less the drawn tokens, less the terminator, less the count of that generation's input
identifiers, the input being the turn's delta with the prefix outside it per
`weaver-spu-Spec` section 6. **It is present only where the drain began at or before the
run's `load`**, since a drain that opened later would take a later turn's floor for the
prefix, and it is absent where the first generation carries no closing count or no
measurement, and where the run's `unload` has not landed. This crate derives it because no event carries it and the SPU's own record
of it, per its section 4.2, does not leave the SPU, and a reader with only the summary
could not form it, the first draw's position being the earliest the two counts alone
reach.

```graph
node: analysis-summary-reports-the-prefix-length
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-summary-reports-the-prefix-length
```

**The summary names the run and what it ran under, once per run**, as of 2026-09-09 per
`weaver-analysis-web-contract` section 2.2 and issue #532. The run identity is the
envelope's `run`, which this reader already holds to refuse a second run's close and
**rendered nowhere until this act**, so a store keyed by run took its key from nothing
this seam sent. Beside it ride the effective sampling of `model.request`, the field
election's depth and the lineage of the `load` event, and the task's verdict where the
record carries one, each spelled as the record spelled it and each absent on its own
terms.

**What the record does not hold this crate reads from a deposit the caller names.** The
record holds the organ binaries, the `load` event's `stack`, and the device model and
the rest of the code identity are the operator's, per the charter's section 3, which
already has this crate read the device model from a deposit to bound a licence.

**The record's runner crosses beside its `stack`, as of 2026-12-21.**
- **The member:** `runner`, on the operator's approval of 2026-12-21, is a member of
  the `load` event's elections, per `weaver-trace-Spec` section 3. It is present only where
  the agent has the runner, and it holds `interpreter` and `tree_sha256`.
- **Why it crosses:** it is code identity the record carries, as the organ binaries are.
- **How it crosses:** whole, as the record spelled it, in the summary's code identity
  beside `stack`, and absent where the record holds none.
- **Who reads it:** `lens` does not, and `derive` writes nothing of it. The replay runs
  by the record and needs no loop (section 1).
- **Before this act** every reader passed the member over, since none reads a member it
  does not name (section 2).
- **Its later name is `shell_con`**, as of 2026-12-30: WeaverAgent #1044, merged that day,
  renames the program and writes the same two facts under that name. Old records keep
  `runner`. Either is read, `shell_con` where both stand, and a `null` as none. It crosses
  as `runner` under both names, so no reader of the summary has two members to look for.

**The deposit is named by the invocation and never found beside the record.** **A rule
that looked beside the record would name nothing on standard input**, which section 1
keeps as the road for a bare record, and a run's file stands where Weaver Web's store
keeps it, which is no place a deposit is. So the caller names it or names none.
**The signals
invocation takes the deposit's path beside the record's**, which is the shape a caller
names one in, and `src/deposit.rs` reads it. The invocation accepts `--deposit`
for file and pipe input alike. `tests/driver.rs` watches a valid named deposit
and the named-none branch with both input shapes. Refusal of a named deposit that
cannot be read or parsed is watched with pipe input only. The corresponding
file-input refusal has no separate watch.

**The agreement rule reaches what a run can agree on.** The sampling's declared members
agree across a run and its derived per-generation seed does not, per `weaver-spu-Spec`
section 8.5, so this crate reports the block as the record spells it and never reads a
run of two generations as a run of two conditions. The task's verdict is authored at the
close and crosses on that generation's entry alone, read from the record's `score`
event as it spelled it. A record holding two refuses the run, and so does a scored run
whose closing generation produced no entry, the verdict then having nowhere true to
cross. **The end of the drain is the reader's other exit**: a scored record that stops
before its run's unload refuses naming the run, where the verdict would otherwise vanish
into a summary saying no score was taken.

**Where the caller names none, the device model crosses absent and the code identity
crosses carrying only what the record held.** This crate neither infers a device from a
driver version nor a library set from a binary it did not see, and a deposit reaches
these members alone.

**What the record carries of its conditions crosses spliced and stands in place of the
deposit, as of 2026-12-02.** A serving measurement now carries its `engine` (the backend,
its build with each library's sha256, and what was set and read back) and its `device`.
Each crosses on its generation's entry as the record spelled it, per generation because
each is the measurement's own. **The record is the authority for what it carries**, the
rule the organ binaries already cross under: where the measurement names a `device`, the
deposit's device model stands down, and where it names `engine.build.libraries`, the
deposit's engine libraries stand down. Each rule reaches its own member alone, so a
record naming one and not the other gets the deposit's answer for the other. The
deposit's commit, toolchain and driver, which no record carries, cross as before. A
`null` is a member the record did not fill and crosses absent. Nothing is read out of
either member: a device model is not picked from the device list, and a library map is
not re-keyed from the engine's list.

**The generation's text crosses as the record spelled it, as of 2026-12-02** (#10).
Each generation's entry carries `emission`, `model.output`'s text for that generation,
and `invalid_utf8`, its mark of the bytes the decode replaced, where the record holds
them. It is the generation's own text from the SPU, at the summary's own grain, and not
the turn's `message.assistant`: that is per turn and authored by the loop, which may
compose more than one generation or other content into it. **No per-point text
crosses**: the record carries no token's surface form, and recovering one needs the
artifact's tokenizer, which this crate never holds. A generation whose `model.output`
the record does not hold carries no text, absent rather than borrowed from another.
**The run's text with its messages is the `transcript` reading's**, below, which joins
the series on the run and the generation's index. `weaver-analysis-web-contract` section
2.1 names both carriers, as of 2026-12-10 on #10, and keeps the rule that the token
identifier crosses and its surface text does not.

**A reader that closes early ends every verb quietly, as of 2026-12-02** (#5). Every
write to the standard output goes through one function, but for `preload`'s stream, which ends
the same way. A write to a closed pipe ends
the process with status 141, the one a shell reports for a filter SIGPIPE ended, and
writes nothing to the standard error. The runtime ignores SIGPIPE, so without this the
write fails, the print panics, and the process ends with status 101 and a panic message.

**Nothing here is derived.** The sampling is spliced as the record spelled it, the depth
and the lineage are the load event's own, and a verdict is the task's. A member this
crate could compute and did not is the discipline section 2 states, applied to a wider
set.

```graph
node: analysis-summary-reports-the-run-and-its-conditions
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-summary-reports-the-run-and-its-conditions
```

**Two serving runs compare, as of 2026-12-02, in `src/runs.rs` under the verb
`compare-runs`.** The two are two loads in one record, or one run from each of two
records, and `--runs <left>,<right>` names them where a record holds others. It is the
serving record's counterpart of the capture comparison above and keeps that
comparison's discipline: **what was put in is read before what came out.**
- Each run's `load` names its `composer`, the loop that composed its prompts. A run
  with no `load`, or one naming no composer, refuses: its loop cannot be known. Two
  composers are one loop's by the loop-file rule below.
- Each run's `load` names the loops laid for it, in `loops`, where any is. Two loads laid
  one set of loops by the laid-loop rule below, as of 2026-12-24.
- **The state member stood for both runs or for neither**, as of 2026-12-26, on the
  Planner's ruling of 2026-12-24 (this repository's issue #56). A pair where it stood for
  one refuses in the words `compare` uses, after the composers agree, since one
  session's past reached a prompt the other's did not. Until that date `compare-runs`
  did not read the member, and such a pair could answer `identical`. A `load` that does
  not say, beside one that does, refuses as well: what the first did is not known. **Two
  that do not say compare as before**, where `compare` refuses them, on the Planner's
  ruling of 2026-12-26: neither record claims anything there,
  and refusing would end every comparison of two older records.
- Each run's measurements name one weights hash.
- Each generation's `model.request` carries the declared sampling (the block less
  its per-generation derived seed, per `weaver-spu-Spec` section 8.5) and the rendered
  prompt.

Runs that differ in any of these were asked different questions, so the comparison
refuses, naming what differs. **What no output can move is read for every generation
before any output is**: the loop, the weights, each paired generation's request and
measurement, its declared sampling, and whether it measured entropies on both sides,
as of CodeRabbit's review of #19 on 2026-12-02. **The rendered prompt is read at its own
generation**, after every earlier generation agreed. A later turn's delta can carry an
earlier generation's output back in, through a tool result or the loop's own
composition. A later prompt that differs after an earlier divergence is that
divergence's consequence, and refusing on it would hide the divergence it follows.

**Then the entropies compare as the record spelled them**, generation by generation
in landing order and position by position. Each value is held as its own JSON text and
never parsed, so two spellings are equal only where they are the same bytes: a parse
would fold two spellings of one value together, and a parse to `f32` would fold two
`f64` values together. At each position the entropy compares before the token drawn
there, since the draw follows the distribution. **Every drawn token is accounted
for**, those past the entropy vector too, so an identical verdict covers every token
the record holds. The first disagreement is named by
generation, turn, position, member and both spellings. The derived seed is compared as
an output, not an input: declared sampling that agrees and derived seeds that differ
is a divergence named `sampling.generation_seed`.

**Nothing is truncated and nothing is verdicted over no evidence.** A count of
generations is an output, so a divergence within the paired generations is named
first. Runs whose paired generations all agree and whose counts differ refuse, naming
both counts and the agreeing prefix. A
generation measured with entropies on one side only refuses, as do runs that measured
no entropy at all, and a run with a late or second `load`. A diagnostic record refuses: it
compares under `compare`, where its replay closed certified. `read` says that. `compare-runs` answers as `compare` does: identical on the standard
output with status 0, a divergence on the standard output with status 1, and a
refusal on the standard error with status 1.

**What it does not compare.** The prompt tuple and the deployment tuple of the
operator's ruling of 2026-11-29 are not on the record whole: no system-prompt
identity, Python version or runner digest is carried. So the comparison holds the
inputs the record does carry, and the rendered prompt is the one that carries the
system prompt into the model. It pairs no warm load with a cold one. The record does
not mark either, and today every load is cold.

**A member that is there and does not read refuses, as of 2026-12-24**, on the planning
seat's ruling of that date, in `compare-runs` and in `compare`: a false match is worse
than any refusal. A payload is held as raw text until a member is read out of it
(section 2), so a line stands though one member of it is JSON this crate's parser
refuses: a number past a float's range (`1e999`), a nesting past the parser's depth, a
string holding half of a surrogate pair, or a value of a shape the member does not
take. Until that date each such member read as absent, and two absences
compare, as equal or as not asked. So two runs whose composers named two binaries, each
beside such a number, were called identical, and so were two captures that each passed
over one column. The rule, each choice with its reason:
- **The members are those the two comparisons read.** In `compare-runs`: the `load`'s
  `composer`, as of 2026-12-26 its `state_member`, and its `loops`, a
  `model.request`'s `rendered` and `sampling`, and a `model.measurement`'s
  `weights_hash`, `entropies` and `output_tokens`. In `compare`: the `load`'s
  `composer`, `state_member` and `loops`, a `residual.column`'s `position` and `values`, and a
  `model.measurement`'s `output_tokens`. A `state_member` that is no boolean read, until
  that date, as a `load` that does not say whether the member stood, and where an
  earlier `load` of the record said so, the earlier one's composer stood and matched.
  And the payload of each of those events, where one of its own member names does not
  read or it is no object: until that date such a payload held no member at all. An
  entropy is compared as spelled and never parsed, so no spelling of one fails
  to read. Both verbs read by one reading (`read` in `src/capture.rs`). **A column's
  `values` are read whether or not it holds a `position`**, as of 2026-12-26: one with
  none is passed over, and until that date its values went unread and unsaid.
- **A `null` is absent, as before**, and so is a member the payload does not hold.
  Neither says anything, and what two absences come to is each comparison's own rule
  (above). **A column whose `position` or `values` is `null` is a lost column**, as of
  2026-12-28, so its record refuses by the count of its columns. A `null` composer names no composer in
  either verb, as before.
- **The pair refuses before anything is compared**: in `compare-runs` after a run with
  no `load` is refused and before one whose `load` names no composer, since a payload
  that does not read names none, and in `compare` first, in both the left side's before
  the right's. What the member holds is not known, so neither a match nor a
  difference past it is the two sides'. Until that date drawn tokens that did not read
  on one side alone were a divergence from `absent`, and a composer that did not read
  was, in `compare`, a record older than the fact. `compare-runs` asks the two runs it
  compares and no other run of the record.
- **The refusal names the member and the ground**, in one sentence for both verbs after
  the words that name the side, `run {run}'s` or `the left record's`: "{kind} in turn
  {turn} names the {member} {text}, which this crate could not read ({ground}), so the
  pair cannot be compared", with no turn where the event names none. It is of the first
  event, in the record's own order, that holds such a member, and within that event of
  the first one asked: the payload, then its members in the order listed above. The
  ground is the parser's own sentence, and
  the line and the column it names count within the member's text. It keeps the
  `incomparable` line on the standard error and status 1.
- **No more than 64 characters of the text are spelled**, the length of a sum, and past
  them the refusal says "(the first 64 of its {n} characters)" ahead of them, as of a
  member that is wrong (below), and one function cuts both (`bounded` in
  `src/capture.rs`). Nothing this crate knows wrote such a member, so nothing else
  bounds the refusal. The cut is between characters. The ground can quote the text, so
  it is bounded the same way, at 128.

```graph
node: analysis-member-not-read-refuses
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-member-not-read-refuses
```

**A key given twice in what is compared refuses, as of 2026-12-26**, on the planning
seat's ruling of that date, under `compare` and `compare-runs`. JSON does not say which
of the two is meant, and until that date the last was read with nothing said, so a laid
loop with `"max_decodes":3,"max_decodes":8` agreed with one of `8`, and one with two
`sha256` keys with a loop of the second sum.
- **It holds of each member listed above**, at any depth beneath it, and of the member
  itself where its payload gives it twice. Two spellings of one key are one key.
- **It is said as a member that does not read is**, by the one reading and in the same
  order, before anything is compared: "{kind} in turn {turn} names the {member} {text}
  and gives the key {key} twice, so which of the two is meant is not known and the pair
  cannot be compared". The text and the key are bounded the same way. A member that also
  does not read is said as that.
- **A key the payload holds twice and neither verb compares is no ground.** Nor does a
  verb that compares nothing refuse: there the last is the member, by section 2's rule.

```graph
node: analysis-a-key-given-twice-refuses
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-key-given-twice-refuses
```

**Numbers compare by their exact value, as of 2026-12-26**, on the planning seat's
ruling of 2026-12-24. `serde_json`'s value holds a number as a `u64`, an `i64` or the
float nearest it, so `18446744073709551616` and `18446744073709551617` were one value,
and a verb said same where the two records differ. A member that is compared is now held
with each number as the record spelled it, and two numbers are equal where their
spellings name one decimal value, with no float between (`src/exact.rs`). The rule, each
choice with its reason:
- **The spelling is no difference.** `1`, `1.0`, `1.00` and `10e-1` are one number, as
  `100` and `1e2` are. Which of them a writer chose says nothing of the run. A zero is a
  zero under any sign, as before.
- **It holds wherever this crate compares a number it reads as a value**: every member
  of a composer and every member of a laid loop beyond its three, in `compare` and in
  `compare-runs`, at any depth; `compare-runs`' declared sampling and its derived seed;
  and in `signals` the declared sampling a run's requests have to agree on.
- **What changes of a pair that differs in spelling alone.** A whole number beside the
  same one spelled with a point or an exponent, `1` and `1.0` or `100` and `1e2`, was
  two values and refused, since the parser holds an integer and a float as two kinds.
  It compares now. Two spellings with a point or an exponent, `1.0` and `1.00`, compared
  and still do.
- **A refusal and a divergence spell a number as the record did.** They wrote the value
  the parser held, which for the two integers above is one text. So `1e2` is said as
  `1e2`, where it was `100.0`.
- **What the parser refuses is refused as before**, in its words: a number past a
  float's range, `1e999`, is a member that does not read, though its value could be
  held. To take it would be another act.
- **One pair is said to differ that does not**: two spellings of one value whose
  exponent, as written or with the digits' offset added, is past 128 bits, which only a
  value below any float's least can be. It is a refusal and never a false match, and no
  writer known makes one.

**Where a number is compared otherwise, on its own ground**, each looked at on
2026-12-26 and left:
- **An entropy** compares as its text in `compare-runs`, so `0.5` and `0.50` part there.
  That is this section's election (above), stricter than a value and never a false
  match.
- **A `residual.column`'s values** compare in `compare` by the bits of the f32 each is
  read to. An f32 is what the engine measured and the emitter wrote, so the bar is the
  measurement's bits, by which `0.0` and `-0.0` part.
- **A transcript's `scale`** names a context by the f32 it narrows to, since the harness
  keys one so (`src/transcript.rs`).
- **`derive`'s agreement** on a member across a run's events, and an `admin.act` that
  stands twice, compare as text: a second spelling refuses.
- **Tokens, positions and a lineage's sequence** are integers read whole or not at all.
- **`bar`** compares the `card` and five members of two replies by `serde_json`'s value
  (section 9). A reply is the driver's and no record, and none of the six is a number
  that could stand past a float's precision. One that did would compare as one.

```graph
node: analysis-numbers-compare-exactly
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-numbers-compare-exactly
```

**A loop file is matched by its sha256 and never by its path, as of 2026-12-24**, on the
operator's approval of 2026-12-24, in `compare-runs` and in `compare`. Same bytes is the
stronger test, and the baseline ladder compares two agents of one loop, each of which
keeps the loop under its own folder. Until that date both verbs asked two composers to
agree in `file` too, so such a pair was refused as two loops', which was false of it. No
other verb matches one run's loop against another's: `runs` splices the composer as
spelled and judges nothing.

The rule, each choice with its reason:
- **Where both composers name a sum, the path is set aside and every other member has to
  agree, in both verbs.** `binary` has to, and so has a member this crate does not
  know. The path is where an agent keeps the file, a fact of the folder and not of the
  loop. Nothing says that of another member: `binary` is the worker that ran the loop
  (`weaver-trace-Spec` section 3), and what a member not known means is not known, so
  none is set aside on a guess. **One function decides it for `compare` and for
  `compare-runs`, as of 2026-12-24** (`parted` in `src/capture.rs`), on the Planner's
  rulings of that date: `compare` compares a composer as `compare-runs` does, and a
  match that is false is worse than a fault of wording. **This reverses a clause this
  section took earlier the same day** (pull request #51), that `compare` reads the
  `binary`, the `file` and the `sha256` "and no other member, as before". The clause
  kept what `compare` did and was wrong to: two composers that differed at another
  member, a `runtime` say, compared there and refused in `compare-runs`, under
  one `binary` and, from the ruling on a composer with none, under none. No writer this
  crate knows writes such a member: `weaver-trace-Spec` section 3 writes `binary`,
  `file` and `sha256` and no further member, so no pair of that writer's records
  answers otherwise than it did.
- **A member is matched by its value and not by its text**, in both verbs: the order of
  an object's keys decides nothing, and a number is its exact decimal value ("Numbers
  compare by their exact value", below). Until 2026-12-24 `compare` matched a `binary`
  that is no string by its text and `compare-runs` by its value.
- **The sums compare as the records spelled them.** A sum is a `sha256` that is a string
  of 64 characters, each of `0-9a-f`, in both verbs, which read the member by one reading
  (`Sum` in `src/capture.rs`). That is the digest as WeaverAgent's admin renders it, in
  lower-case hexadecimal (`hex_digest` in `crates/weaver-admin/src/loop_folder.rs` at
  commit `daa11927ede4506c7cd626cbcc6220df42b08b8c`), and the composer's `sha256` is the
  digest admin read (`weaver-trace-Spec` section 3). This crate holds no loop file and
  computes no sum.
- **An empty `sha256`, a `null` and an absent one name no sum.** None names bytes, so a
  `file` beside it is a file with no sum, and two empty ones are never matched as one
  loop. An empty `file` is a path as spelled: it decides nothing, so beside a sum the
  pair is matched by the sum, and beside none it refuses as any file with no sum does.
- **A `file` is a path only where it is a string, as of 2026-12-24**, on the executor's
  ruling of that date, in both verbs, which read the member by one reading (`File` in
  `src/capture.rs`), as they read the sum. An absent `file` and a `null` name no path.
  A `file` of any other shape, a number, a boolean, a list or an object, refuses the
  pair, named as its record spelled it, on either side, with a sum beside it or none:
  `weaver-trace-Spec` section 3 writes the path as a string, so nothing this crate knows
  wrote it, and the composer rule compares what it can read. It is not read as no path
  named, which would match such a composer by its sum as though it had said nothing.
  Until that date `compare-runs` took any `file` but a `null` for a path and `compare`
  took one that is no string for none, so a composer naming `7` and no sum refused under
  one verb and compared under the other, and beside a path under one sum
  `compare-runs` wrote the `7` into `loop_file` as a path and `compare` wrote none.
- **A `sha256` of any other shape is no sum, and the pair refuses naming it** as the
  record spelled it, as of 2026-12-24: a string of another length, one holding a
  character past `0-9a-f`, and a value that is no string, with a `file` beside it or
  none, on either side. Until that date any string that was not empty was a sum, so two
  composers naming `"abc"` were matched as one loop file on bytes nothing named. It is
  not read as no sum named either, which would let two such composers compare whole: the
  composer says a sum and the crate cannot read one, and that is said.
- **A refusal spells no more than 64 characters of a member that is wrong, and says how
  long the whole is, as of 2026-12-24** (this repository's issue #54), in both verbs,
  for a `sha256` that is no sum and for a `file` that is no string. Nothing this crate
  knows wrote such a member, so nothing bounds its length, and until that date it was
  spelled whole: a `sha256` of 5,000 characters made a refusal of more than 5,000. The bound
  is the length of a sum. A string of 64 characters or fewer is spelled whole, as JSON,
  as before, so the refusal of a short sum, or of an upper-case one, is the bytes it
  was. A longer string is spelled by its first 64 characters, quoted, and a longer
  member of another shape by the first 64 characters of its JSON text, each after the
  words "(the first 64 of its {count} characters)". **The count stands ahead of the
  part**, as of 2026-12-26: a string of 65 characters can open with 64 that are a sum's,
  and a reader who copies it has read first that it is a part. A string is counted and cut by its own
  characters, which is the count the sum's rule speaks of, and is quoted after the cut,
  so the part spelled is a whole JSON string and no cut falls inside an escape. A cut
  falls between characters and never inside the bytes of one. The bound is of the
  value's characters and not of the text printed: 64 control characters are written as
  escapes and take some 386 bytes. One reading spells the
  member for both verbs (`spelled` in `src/capture.rs`), so the two say it alike.
  The same reading spells a composer that is no object.
  **Every other refusal of the composer rule spells what it names whole**, on the Planner's
  ruling of 2026-12-24: a path, the two sums of two loops, a binary or what stands where
  none is named, a member of the composer or of the sampling that differs, a weights
  hash, a composer spelled whole, a run and a turn. Each is what the comparison matched
  one side's against the other's, and where two differ a cut could hide the place they
  part. Not every one is well formed: a `binary` that is a list, and a member this crate
  does not know, are matched and spelled as they stand. No bound is put on them.
- **The case is not folded.** An upper-case spelling is one of the other shapes, so it
  refuses, named. Folding it would be this crate's reading of a spelling no writer it
  knows makes. Comparing it as spelled would call one file two loops beside its
  lower-case twin, which is false of the bytes.
- **A `file` with no sum beside it refuses, on either side**, though both sides name one
  path: the bytes are not named, and a path does not stand for them. Both verbs name the
  side, the file and the missing sum, in one sentence: `compare-runs` the run, and
  `compare` the left or the right record. Until 2026-12-24 `compare` called that shape a
  record older than the fact, which was false of a current composer, and that sentence
  now stands only for a `load` that names no composer (above). No older rule is kept for
  such a record: `weaver-trace-Spec` section 3 has written the file with its digest
  since the `load` first named a composer, on 2026-09-03, so no vintage of record holds
  the one without the other, and no fixture here does. Under `compare-runs` two such
  composers equal member for member compared until this date, and refuse now.
- **A sum with no `file` beside it is matched by the sum, in both verbs.** Matching by
  the sum alone is the rule the operator approved on 2026-12-24, and the path decides
  nothing, named or not. `compare` read that shape as no loop named until that date and
  refused it, and matches it now as `compare-runs` does.
- **A pair that does not name a sum on both sides is matched whole, in both verbs**: two
  compiled loops, and a compiled loop beside a file loop. Nothing there says the two
  read one file's bytes, so every member has to agree. `compare-runs` did so before
  2026-12-24. `compare` matched such a pair by binary and sum until that date, so two
  compiled loops of one binary that differed at another member compared. A run naming
  no composer still refuses, and from 2026-12-24 so does one whose composer is no
  object (above).

**A refusal says what parted, and says two loops only where the bytes do.** Each keeps
its `incomparable` line on the standard error and its status 1:
- a `sha256` that is no sum names the side and the member as spelled, by its first 64
  characters where it is longer;
- a `file` that is no string names the side and the member as spelled, by its first 64
  characters where it is longer, in one sentence for both verbs after the words that
  name the side: "composer names the file {file},
  which is not a string, so it is not a path and the composer is not one this crate
  reads". It is said after a `sha256` that is no sum, of the same side, and before a
  `file` with no sum;
- a `file` with no sum names the side and the file;
- sums that differ are two loops', with both sums whole and each side's path, or that it
  names none;
- one sum under composers that differ elsewhere is two composers' over one loop file,
  with the member, the first by the order of the keys, and both spellings: `absent`
  where a side does not hold it, else its JSON text, a string quoted. Both verbs spell
  it so. `compare` spelled a `binary` bare until 2026-12-24, so a binary named `absent`
  read as none;
- a composer that is no object names the side and the composer as spelled, by its first
  64 characters where it is longer;
- a pair that names no sum on both sides keeps the sentence each verb wrote before:
  `compare-runs` spells both composers whole, and `compare` says each by its binary and
  its loop file, in the sentence of 2026-09-07. Where that sentence would say one thing
  of both, two compiled loops of one binary that differ at another member, `compare`
  spells both whole as `compare-runs` does, each as JSON with its members in the order
  of their names.

**A path is spelled as JSON, quoted, in both verbs' refusals**, as of 2026-12-24.
`compare-runs` splices the member as its record spelled it, and `compare` wrote the path
bare until that date, so an empty path, or one holding a space, did not read as one.

**A verdict over one loop file kept at two paths says so.** The verdict line of either
verb, identical or diverged, carries `loop_file`: the `sha256` both sides name, and
`left` and `right`, each side's `file` as its record spelled it, a string, a side that
names no path having no member. It rides the verdict line and not the header, whose
`facts` are each run's own and stand on every reading's first line. **It is absent where
the two sides name one path, or neither names a path, or no loop file**, and from an
emitter older than this date, so the standard output of every pair that compared before
and still does is the bytes it was (`weaver-analysis-web-contract` section 7).

```graph
node: analysis-loop-file-matches-by-its-sha256
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-loop-file-matches-by-its-sha256
```

**Every loop a load laid is compared, as of 2026-12-24**, on the planning seat's ruling of
that date on this repository's issue #52, in `compare-runs` and in `compare`. A `load`
names the loops laid for its run in `loops`, and until that date neither verb read the
member: two loads of one `composer` and a laid loop whose `sha256` differed were compared,
and answered `identical` where every value agreed. The composer names one of the laid
loops, and a turn runs under the loop its route names. So one composer over two sets of
laid loops is two runs whose turns two loops may have composed, and the pair refuses as
two composers do. This is the laid-loop rule.

**What the agent writes**, read from `toddwbucy/WeaverAgent` at commit
`daa11927ede4506c7cd626cbcc6220df42b08b8c`, and what each choice below rests on:
- `loops` stands on the `load` after `composer`: an array in name order, each loop an
  object of `name`, `file`, `sha256` and `max_decodes` (`weaver-trace-Spec` section 3;
  `LaidLoopIdentity` in `crates/weaver-trace/src/event.rs`). The harness copies each from
  the enter, in the enter's order (`crates/weaver-coordinator/src/lifecycle.rs`).
- The harness refuses an enter whose loops are more than 8, are out of name order, name
  one twice, or hold a name or a cap out of its grammar, a `sha256` that is not 64
  lower-case hexadecimal characters, or an empty `file` (`loops_admitted` in
  `crates/weaver-types/src/laid_loop.rs`). The order is ascending by the names' bytes.
- The member is not written where no loop is laid, as on every diagnostic run, so a
  record written before the member reads the same (`weaver-trace-Spec` section 3). The
  enter carries 1 to 8 loops, and none under a `Seeding` or a diagnostic binding
  (`weaver-types-Spec` section 4). The agent writes no empty list.
- `composer` names the loop the run composes with, `default` where it is laid and the
  first by name otherwise. From the loop seam's version 6 a turn's loop is its route's,
  which names it by name, and the harness counts a loop's `decode` and `translate` asks
  against that loop's `max_decodes`. Before that version the harness writes every laid
  loop and launches the composer's alone (`weaver-coordinator-Spec` section 2.5).
- Two records of the agent's held here carry the member: each of the two socket
  recordings (`tests/fixtures/recording-*.ndjson`) decodes to a run whose `load` lays
  one loop, of those four members and no other. Until this date the line of section 2
  named them of each, `payload.loops` and the five paths beneath it, and the pins of
  `tests/recordings.rs` moved by exactly those names.

The rule, each choice with its reason. The issue asked three questions, and the first,
the fifth and the sixth choices answer them:
- **The laid loops are matched by name, and a list that is out of name order or names
  one name twice refuses.** The issue asked whether the entries agree in order or as a
  set by name. For every list the agent writes the two are one reading: the list is in
  name order and no name stands twice. The name is what a route names a loop by, so it is
  the key, and a name given twice matches nothing. A list out of name order is one the
  agent's harness refuses at the enter, so nothing this crate knows wrote it, and it
  refuses, named, as a `sha256` of another shape does. Sorting it would be this crate's
  reading of a list no writer it knows makes. Names order byte by byte, as the agent
  orders them. **A name is not held to the agent's grammar**, nor a list to 8 loops: a
  name compares as spelled, whatever it spells.
- **A loop laid on one side alone refuses, and one file's bytes under two names are two
  loops laid.** A route reaches a loop by its name, so the same bytes under another name
  are reached by other turns.
- **Each laid loop is compared by its sha256, and its path decides nothing**, which is
  the loop-file rule above, entry by entry. Both verbs read an entry's `sha256` by `Sum`
  and its `file` by `File`, the readings the composer's are read by, and read the member
  whole by one reading (`Laid` in `src/capture.rs`). A `sha256` of another shape refuses,
  named as spelled, then a `file` that is no string, in the composer's order. A sum with
  no `file`, or a `null` one, is matched by the sum.
- **A laid loop with no sum refuses, with a `file` beside it or none.** An absent
  `sha256`, a `null` and an empty one name no sum. In a composer a sum and a `file` both
  absent is a compiled loop, which compares. No laid loop is compiled: each is a wire
  file admin read, so one with no sum is bytes not named, and a path does not stand for
  them.
- **Every other member of an entry has to agree, `max_decodes` among them.** The issue
  asked whether the cap has to. It is the bound the harness counts that loop's `decode`
  and `translate` asks against in a turn, so one file under two caps is two runs asked
  under two bounds, as two declared samplings are. A member this crate does not know has
  to agree too, as it has in a composer under `compare-runs`: what it means is not known,
  so it is not set aside on a guess. `compare` holds that here as well, since both verbs
  read the entry by one reading.
- **A load that names laid loops beside one that names none refuses.** The issue asked
  what a load with no `loops` means beside one that has them. The agent writes the member
  wherever a loop is laid, so the load without it laid none, or is a record older than
  the member. The record does not say which. A run that laid none did not lay the
  other's loops, and what an older record laid beyond its composer's loop is not in it.
  So neither is known to have laid the other's set, and the pair refuses, naming the side
  that names none and saying that it laid none or is older than the member. **So every
  serving record written before the agent wrote the member, on 2026-12-17, refuses beside
  one that names a loop**, and the sentence tells its reader why. Reading the older record as agreeing would match on what it does not
  say.
- **Two loads that name no laid loop compare as before.** Neither says more than its
  composer, which the composer rule has matched. The standard output of every pair that
  compared before this date and carries no `loops` is the bytes it was, the real two-load
  record's among them (`tests/fixtures/two-loads.ndjson`), whose loads name a compiled
  loop and no laid one.
- **An absent `loops`, a `null` and an empty list name no laid loop**, as an absent
  `sha256`, a `null` and an empty one name no sum. None names a loop. The agent writes
  the first of the three.
- **A `loops` of any other shape refuses, said as the record spelled it**: one that is
  no list, an entry that is no object, and an entry whose `name` is absent, `null` or no
  string. It is not read as no loop named, which would compare such a load as though it
  had said nothing. **A `loops` this crate cannot read as a value refuses as any member
  that is there and does not read does** (above), in that sentence, ahead of the
  composer: a number past a float's range such as `1e999`, lists nested past the depth a
  value is read to, or a string holding half of a surrogate pair.
- **A wrong member is spelled by no more than 64 characters**, on the planning seat's
  ruling of 2026-12-24: a refusal says what the record holds and does not carry it. That
  is a `loops` that is no list, an entry that is no object, a `name` that is no string, a
  `sha256` that is no sum and a `file` that is no string. A string of 64 characters or
  fewer is spelled whole, as JSON. A longer one is "(the first 64 of its {count}
  characters)" and then those 64, quoted as a JSON string, by the function that cuts a
  composer's member (`spelled` in `src/capture.rs`). A member that is no
  string is counted and cut by the characters of its compact JSON text, not quoted, and
  says the same. **A member that is well formed is said whole**: two sums that differ,
  a path, a name, and another member's two values.
- **Two sets of laid loops that differ refuse, and are not a divergence.** The loops are
  what was put in. Two runs that differ in what was put in were asked different
  questions, which is what the comparison says of two composers.
- **The composers are compared first**, so a pair the composer rule refused before this
  date refuses in the sentence it had, but where a `loops` does not read as a value,
  which is said ahead of both. The laid loops are read next: in `compare-runs` before
  the weights, and in `compare` before the member and the token path, for the composer's
  reason. A `loops` that is not read refuses before the two lists are compared, the left
  side's first.

**A refusal says what parted.** Each keeps its `incomparable` line on the standard error
and its status 1, and is one sentence for both verbs but for the words that name a side:
`compare-runs` names the run, or the left or the right run, and `compare` the left or
the right record:
- a `loops` that is not read names the side and what it holds, as spelled and by no
  more than 64 characters of a wrong member: the value that is no list, the entry that
  is no object, the name that is no string or that none is given, the name given twice,
  or the two names out of order; one that does not read as a value is said as any member
  that does not read is, by its first 64 characters and the parser's ground;
- a `sha256` that is no sum, a `file` that is no string and a loop with no sum each name
  the side, the loop and the member as spelled;
- a load that names laid loops beside one that names none names both sides, and says that
  the second laid none or is older than the member;
- a loop laid on one side alone names the loop and the side that lays it;
- sums that differ name the loop, both sums whole and each side's path, or that it names
  none;
- one sum under entries that differ elsewhere names the loop, the member and both
  values as this crate reads them, `absent` for a side that lacks it.

**A verdict over a laid loop kept at two paths says so.** The verdict line of either
verb, identical or diverged, carries `laid_loop_files`: a list, in name order, of one
object for each laid loop whose two sides name two paths, or one of which names a path
and the other none. The object holds the loop's `name`, the `sha256` both sides name,
and `left` and `right`, each side's `file` as its record spelled it, a string, a side
that names no path having no member. It stands beside `loop_file`, which says the same
of the composer's loop and is as it was: the composer's loop is one of the laid loops,
so two agents of one set of loops, each under its own folder, carry both. **It is absent
where every laid loop stands at one path on both sides, or names no path, or no loop is
laid**, and from an emitter older than this date (`weaver-analysis-web-contract`
section 7).

**What the rule does not do.** It does not ask that the composer's loop be among the
laid loops, or that its sum be the sum of the laid loop of its name: that is the agent's
to hold, and both are compared here, each by its own rule. It does not hold a cap to its
range. **It does not compare an entry's other members as spelled.** They compare by
value, a number by its exact one, as a composer's other members do, so two spellings of
one value agree. A key given twice in an entry refuses, as in a composer ("A key given
twice" above). It sets no bound on `laid_loop_files`, which holds one entry for each
laid loop at most, and the agent lays 8 at most. **The two lists are paired in one
pass**, each being in name order, so a record of many thousands of loops costs their sum
and not their product. `runs` does not splice `loops`. And it has no record of the
agent's to stand on in `compare`: at the commit above a diagnostic run lays no loop and
writes no `loops`, so the rule is held there by records built in the test, so that the
two verbs do not part on it.

```graph
node: analysis-laid-loops-match-by-their-sha256
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-laid-loops-match-by-their-sha256
```

**The runs a record holds are listed, as of 2026-12-02, in `src/inventory.rs` under the
verb `runs`.** It is the index every per-run reading selects from, and a front end's run
picker. One JSON line per run, in the order each run first landed:
- the envelope's `run` and `session`;
- the `load`'s `composer`, `declaration` digest and `lineage`, each spliced as the record
  spelled it and absent where the record lacks it or wrote `null`, and so its `changes`, as
  of 2026-12-29, which name the crashed run whose finished turns this one began with
  (section 4). `chat` gives them on its `run` line too, and there `built_from` beside them,
  as of 2026-12-30, where the run plays on from a turn of another, and `save_point`, the
  digest of the save point it opened on;
- `loaded` and `unloaded`;
- `whole`, and the run's `digest` when whole;
- the count of distinct `turns`, and beside it `loop_turns`, `wind_down_turns` and
  `unsettled_turns`, the three it is made of (below);
- the count of `generations`, each `model.measurement` whose drawn tokens read, which is
  each entry `signals` writes for the run.

**Whole means the drain holds the run from its `load` to its `unload`**: its first line
is its `load`, its `unload` landed, and no line of it came after. The digest is sha256
over the run's own lines as drained, each with its newline, the rule the `signals`
summary's digest follows, so the two agree on one record. A run that is not whole has
no digest, for the reason the summary's is absent: it cannot vouch for bytes it did not
see whole. **It refuses nothing a record can hold.** A record of several runs, a partial
run and a run written before a member existed are each listed as they are. Only a
record holding no run refuses.

**The unload's own turn is counted apart, as of 2026-12-24, in `src/turns.rs`.** At a
graceful unload the harness runs one turn of its own, the wind-down, which asks the
model where the work stands. It stands on the record as any turn does, and no loop was
asked for it. Three readings say which turn it is:
- `runs` keeps `turns`, the total, and splits it in three beside it: `loop_turns`,
  `wind_down_turns` and `unsettled_turns`. They sum to `turns`. `turns` keeps its
  meaning because a member is never repurposed (`weaver-analysis-web-contract` section
  7). `generations` still counts every entry `signals` writes, the wind-down's too, since
  the transcript joins the series on that index.
- `transcript` writes `turn_kind`, `wind_down` or `unsettled`, on every line that names
  such a turn, and `signals` writes it on the entry of such a turn's generation. **It is
  absent on a loop's turn**, and in a replay, whose turns are another run's: a replay
  carries none of the three counts either. **The mark is of the turn a line names**, so
  a line that names no turn carries none, though it counted for its bracket (below). The
  points and the spikes are as before.

`stages` writes the same `turn_kind` on a turn's line, says no stage of the turn and counts
it apart (section 12), and `chat` writes it on an exchange (section 13).
No other reader counts turns. `compare-runs` pairs generations, and the wind-down's is
compared as any other is: two loads of one seat run it alike.

**The rule reads the turn's shape and never its words.** The harness authors one
`loop.ask` for each ask of a loop, a decode that halted or failed among them, before the
loop hears the answer, and only a decode authors a turn's `message.user`. The wind-down
goes to the model with no loop between. So a turn is the wind-down's where all of these
hold:
- it is the run's last turn, since the harness runs none after it;
- its lines run from its `turn.started` to its `turn.closed` with no sequence missing;
- it holds a `message.user` and no `loop.ask`, and its start names no `source` and no
  `loop`;
- its close is `clean` with a null `reply` and it holds a `model.output`, or it is
  `stopped` for `unload`, `refused` or `fault`, the closes of a wind-down that was cut or
  failed, in a run that holds a `loop.ask` in some turn.

**The close is read as the strings it holds, as of 2026-12-24.** `close` and `reason`
are decoded as JSON strings before they are matched, so a spelling with an escape, which
JSON allows of any character, reads as the word it spells: `"\u0075nload"` is `unload`.
Until that date the raw text was matched, and such a close gave its turn to the loop or
left it unsettled. No writer known escapes one, and the reading is of the string all the
same. A member that is no string keeps the reading it had: such a `close` says nothing,
as an absent one does, and such a `reason` beside `stopped` is none of the wind-down's
three. A `reply` is asked only whether it is `null`, which has one spelling.

**A null `reply` alone does not tell it**, because a loop that ended its pass with no
reply writes the same close. That loop's turn holds its `loop.ask`, or holds no message
at all. A run a forced unload ended holds no wind-down, and neither does one whose worker
died before its leave.

**A turn holds what its bracket holds.** The harness writes each line of a turn with its
`turn`, and the rule does not rest on that: a `loop.ask`, a `message.user` or a
`model.output` that names no turn and lands between a `turn.started` and its
`turn.closed` counts for that turn. It holds for all three, because the rule reads the
absence of each: no `loop.ask` is the wind-down's mark, no `message.user` is a loop's,
and no `model.output` leaves a null reply unsettled. A line passed over for want of the
member would decide a turn against what the record holds, and a loop's last turn would
read as the wind-down. Outside any bracket such a line names no turn. The run's
`loop.ask`, the witness a stopped close asks for, is noted wherever one lands, in a turn
or out of one. **A bracket takes such a line only while it is open and whole.** Past a
missing line the turn's own close may be what was lost, so the line is given to no turn.
A start or a close that names no turn opens no bracket and ends the reach of the one
that stood: which turn it marks is not said, and the turn it ended keeps no close of its
own.

**A turn that names the request it was opened by is a loop's**, as of 2026-12-30:
`exchange` on its `turn.started` or its `turn.closed`, the crossing of the gate that the
request came by (`weaver-trace-Spec` section 3). The harness writes it on neither line of
the wind-down, which nobody asked for. So one line of the two settles a turn that never
closed or lacks a line. **Its absence proves nothing**, since a record from before
2026-12-29 names it on no turn, and such a turn is judged by the rule above.

**What the record does not settle is counted under its own name and never guessed.** The
last turn is `unsettled` where nothing in it says it is a loop's and the rule above does
not hold:
- it never closed, so the worker died in a loop's first decode or in the wind-down;
- a line of it is missing, by a `gap` or one that did not parse, and may have been its
  `loop.ask`;
- its close is `clean` with no `reply` member, as records before 2026-12-03 write it;
- it was stopped by an unload, a refusal or a fault in a run holding no `loop.ask`, which
  may be a record from before that kind.

An earlier turn with the wind-down's shape is `unsettled` too, since no harness writes
one. Section 7 says what would settle the rest of the first two.

**Whether the copy holds a turn whole is given to a reader that asks it**, as
`Turns::whole`, as of 2026-12-24: the turn's `turn.started` is the first line that
names it, its `turn.closed` landed, and no line of the run failed to follow the one
before it while the turn's bracket was the open one. It is the second condition of the
rule above with the close beside it, and no reading of this section changes by it.
`stages` reads it, since it too reads what a turn does not hold (section 12). **The
open bracket is the turn last started, until a close lands**, so a line lost is laid to
that turn alone. The harness runs one turn at a time, and on its records that is every
line from a turn's start to its close. A record that held two turns open at once is
checked for the later one: a line lost after the second start does not clear the first,
which may then read whole. No writer known writes such a record, and the check is not
widened here.

```graph
node: analysis-wind-down-turn-is-counted-apart
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-wind-down-turn-is-counted-apart
```

**One run's transcript is read, as of 2026-12-02, in `src/transcript.rs` under the verb
`transcript`.** It is the text a front end shows above the series: the run's turn
boundaries, messages and generations, one JSON line each, in the order the record landed
them, each with its envelope's `sequence`.
- A message line (any `message.` kind) carries `role` and `content`.
- A `turn.closed` line carries `close`.
- A generation line carries its `model.output`'s `emission`, `invalid_utf8` and `finish`.

All of these are spliced as the record spelled them. **The record carries no token's
surface form, and none is derived.**

**A generation line stands where its `model.output` landed**, and the measurement in the
same turn that closes it fills in `measured`, its own sequence, and, where its drawn
tokens read, `output_count` and `generation`. **`generation` is the index of the entry
`signals` writes for the run, counted as `signals` counts**: a measurement whose tokens
read is an entry and one whose tokens do not is not. So the transcript and the series
join on the run and that index, with no alignment of tokens to characters. An output no
measurement closed shows its text with no index. A measurement with no output before it
in its turn stands where it landed. **An output is a measurement's only where neither a
`load` nor a `model.request` stands between them**, as of 2026-12-30: one left unmeasured
before either would else give its text to a later answer.

**A generation line carries what its measurement prefilled and how long each phase took,
as of 2026-12-22**, for the bare harness baseline: `input_count`, the number of
identifiers in the measurement's `input_tokens`, and `prefill_ns` and `decode_ns`, its
`timings` spliced as the record spelled them, decimal strings. `input_tokens` is what the
generation prefilled, the turn's delta: the seam is append-only, and `model.request`'s
`rendered` is that delta (`weaver-coordinator-trace-contract`). So `input_count` is not the
context's size. The members ride the transcript and not the `signals` summary, because
the transcript line already carries `finish` and `output_count` and names its turn, and
the summary's members are the ones Weaver Web keys its rows on (web contract section
2.2). The lines are per generation. A turn of several generations is their sum, and the
reading sums nothing.

**The line also carries the context's resident chain, printed and never judged.**
`resident` is `model.output`'s count as the generation closed. `resident_before` is the
same context's count the record last stated before it: its previous generation's
`resident`, or the `resident_after` of a `flush` or an `elision` of that context,
whichever landed later. A cut that lands between an output and the measurement that
closes it is that generation's after and not its before: it is held until the generation
closes and stands after it. `residual` is `resident` less `resident_before`, `input_count`
and `output_count`, written wherever all four stand, a value below zero included.
- **The context** is the one the measurement's `adapter` names by its `scale`, and a
  `flush` or an `elision` names its context by its own `scale` (`weaver-trace-Spec`
  section 3, SCL-4 of 2026-12-15). The SPU holds one context for each scale, so a count
  at one scale says nothing of another's. A scale is keyed as the harness keys it, by
  the f32 the number narrows to, `-0` being `0` (SCL-3), so 0.699999988079071 and 0.7
  are one context.
- **A cut that names no scale cuts the load's context.** A base-only load's cut carries
  a `null` scale, and a cut from before that amendment, or from a diagnostic run, whose
  interim replay cuts the load's context alone, carries none. The load's context is the
  scale its `model.context` with no `prefix` (or a `null` one) names, or, where a measurement names no
  scale (a `null` or missing `adapter`, or an adapter with no `scale`), that
  measurement's own context, the one context of its load. **Until the record names the
  load's context, such a cut is held**, and a generation whose context's last count
  landed before it carries no `resident_before`, since the cut may have been its
  context's. Once the record names it, the held cut stands there only where it landed
  after that context's last statement, one that left no count standing included. A
  diagnostic record writes no `model.context` (`weaver-trace-Spec` section 3), so on an
  adapted diagnostic load each generation after a cut carries none: no count stands,
  rather than a count of the generation before the cut.
- **No count stands** at the run's `load`, a cut held inside an output from before it
  included, and the output stays unclosed, so a measurement after the load pairs with no
  output from before it; after an output no measurement closed, which
  changed some context's count by an amount the record does not state, in a context only
  a measurement names; after a measurement with no output before it, which states no
  `resident`; or across a break. A generation with no count before it carries no
  `resident_before` and no `residual`.
- **What the residual reads.** On every fixture and recording this crate holds, it is 1
  for each generation that has one: `serving-source.ndjson`'s second turn reads
  560 - 73 - 43 - 443 = 1, `two-loads.ndjson`'s generation after a flush to 0 reads
  97 - 0 - 95 - 1 = 1, and B05's seven read 1. That is the turn's terminator, appended
  to the context and not counted in `output_tokens`. WeaverAgent's account, relayed on
  2026-12-22, is that the terminator is decoded on every path that does not fault, a
  cut at `max_tokens` included, so 1 is expected there too. **Every one of those
  generations finished `completed`, and no fixture has a turn cut at `max_tokens`**, so
  that case is unmeasured here. Read the residuals grouped by `finish`. A residual other
  than 1 says the context's count moved by more or less than the turn's delta, its draws
  and its terminator. The reading reports it and refuses nothing on it.
- **What a residual of 1 does not show** is that a prompt was prefilled whole. It says
  the count grew by what the generation itself appended. Whether the generation reused
  a cached context or started from a cut one is read from `resident_before`: a
  generation with no cache reuse has `resident_before` equal to the count the cut before
  it left, its `resident_after`, and its `input_count` is then the whole prompt it
  prefilled.
- **What the record does not let this crate check** is that `input_count` equals the
  rendered prompt's token count. That count needs the tokenizer, which is inside the
  model file this crate never sees, and `input_tokens` is the SPU's own tokenization of
  that same `rendered`, so the two would not be independent.

**The run is named or is the record's only one.** `--run` names it. Without it, a record
holding a second run refuses, naming both, and `runs` lists them. A `--run` the record
does not hold refuses, naming it. A run the record holds with no turn, message or generation refuses
saying so, not that the run is absent.

**The admin acts a record carries are read, as of 2026-12-12, in `src/acts.rs` under the
verb `acts`.** WeaverAgent #771, merged that day, has every admin act but the four reads
leave one `admin.act` line on the agent's trace (`weaver-trace-Spec` section 3). Admin
composes the record when the act ends, and the harness writes it at a later load,
turnless and directly after `load`. So the line's envelope says when the harness wrote
it, and the payload says when the act ran. The reading is the history of what was done to
the agent and how long each act took, across the record's runs. It writes, in this
order:
- one `act` line per act, in landing order: its `act` and `verb`, its `answer` or
  `refused`, the `run` it stood or directed and its `save_point` where it names them,
  `carried_by` (the run whose load carried it) with that line's `sequence`, its
  `started_wall_ms` and `ended_wall_ms` as written, its `elapsed_ms`, and `stood`;
- one `verb` line per verb, in sorted order: its count of `acts`, how many were
  `answered` and `refused`, and the `min`, `max` and `total` of their `elapsed_ms`;
- one `total` line, the count of distinct `acts` and of `standings`.

**An act's time is its monotonic pair**, `ended_monotonic_ns` less
`started_monotonic_ns` in whole milliseconds rounded down, as the trace Spec tells a
reader to take it. The wall clock may step, so its two readings are reported and never
subtracted. **An act that stands twice is one act**: a load that wrote its records and
did not answer `Ready` hands them again, so it is reported once, at its first standing,
and `stood` counts its standings. Two standings of one `act` whose records are not the
same bytes refuse, naming both: the harness writes every record in the floor's one
rendering, so a record handed again is spelled again exactly, and a member this reader
does not know is compared without being parsed.

**An `admin.act` event whose payload is not an act record refuses**, naming its run and
sequence. The floor judged every record before the harness wrote it, so a malformed one
is a defect of the record. A line that is not an event at all is passed over and said by
section 2's rule, since without a parsed envelope no kind is known to have been
written. The reading requires a JSON object, since serde would
read a positional array into the record's members in order. The object holds `act` (16
lowercase hexadecimal characters), `verb`, exactly one of `answer` and `refused`, both
wall readings, and both monotonic readings, each the decimal spelling of an integer,
the end not before the start. A member it does
not know is passed over, by section 2's reader rule, and no list of verbs is checked, so
a verb admin gains later is read as any other. A record holding no run refuses, as
`runs` does. A record none of whose events holds a `session` refuses by that, and an
`admin.act` passed over for want of one is said (section 2). A record whose runs carry
no act answers its `total` alone. It takes one record or more and reads them as one: an act
that stands in two copies counts once in the total's `acts` and twice in its `standings`. The
act's person is the service's and Weaver Web's record and
never the agent's, so the reading names none.

```graph
node: analysis-admin-acts-are-read
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-admin-acts-are-read
```

**Every reading's first line carries one header, as of 2026-12-02, in `src/header.rs`**,
per `weaver-analysis-web-contract` section 2.4. The reading verbs are `signals`, `field`,
`runs`, `transcript`, `chat`, `branch`, `herobench`, `stages`, `mark-kinds`, `marks`,
`replay-plan`, `replay-result`, `acts`, `compare-runs`, `compare-cells`, `read`, `compare` and
`lens`. `derive` writes a declaration, `preload` a preload's report and `mark` the line of a
marks file, none of them a reading, and none carries it.

The header is the member `header`, put first on the verb's own first line. It is spliced
in front of the line's serialization, so every member the line carried crosses after it
byte for byte. It names:
- `verb`;
- `emitter`, the crate and its version, and the commit of the build where it is known;
- `records`, each input's sha256 and length;
- `runs`, the runs the reading covers, where the verb names them;
- `facts`, the record's own facts once per run, as of 2026-12-10 (#11).
- `feeds`, each input's form and what the feed's envelope showed, as of 2026-12-21
  (below).

**The version names its build**, as of 2026-12-30, since `0.1.0` was the same for every one.
`build.rs` asks `git` for the commit as the crate is built, and takes no crate for it: the
version is then `0.1.0+` and the commit's first twelve digits, more where twelve name two.
**`.changed` behind it says that what the program is built from is not the commit's**: `src`,
`build.rs`, the manifest, the lock or the toolchain. A changed document or test says nothing,
since the program is the same. **Outside a checkout of this repository the version is the
crate's alone**, as where there is no `git`, no commit, or an archive unpacked inside another
repository, whose commit is not this source's. A build is made again where `HEAD` moves, so
the name does not go stale. **One build folder is for one copy of the source**: cargo takes two
copies that share one for the same crate, and may give one's program, with its name, for the
other's. The program itself runs no other program.

```graph
node: analysis-a-build-names-its-commit
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-build-names-its-commit
```

**A refused ask says why by a fixed word beside its sentence**, as of 2026-12-30, in
`src/refusal.rs`: `reason` on the line of `analysis_refusal`, from the closed list that
`weaver-analysis-web-contract` section 2.8 holds. It is given by `mark-kinds`, `chat`, `branch`,
`herobench`, `mark`,
`marks`, `replay-plan` and `replay-result`, the asks of a page, by `preload` for each of its
refusals as of 2026-12-31, by `compare` for a record it cannot read, and by the program where it
knows no such verb. A run or a turn that is not held, and a turn that takes no mark, have the
words that a refused mark has (section 14). **A line of a marks file is `marks_line_not_known`
only where its member or its mark is unknown**, which a later version alone writes. A line
that is damaged is `other`, so that nobody is told to look for a newer program. A usage, a
mark's name among it, is `ask_not_known`. The other verbs give the sentence alone, as they
did.

```graph
node: analysis-a-refused-ask-says-its-word
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-refused-ask-says-its-word
```

**`records` is present only where every input was read to its end before the first
line.** The inputs drained from a stream pass through a counting reader that hashes what
its reader consumes and knows whether the reader reached the end; inputs read whole are
hashed whole. `field` answers as it drains, and `signals` over a diagnostic record stops
at the bracket's close, so neither can name an input it has not seen whole, and neither
does.

**`facts` carries each run's opening kind and bracket outcome**, per
`weaver-analysis-web-contract` section 2.3 as of 2026-12-10 (#11), so a reader tells a
serving run from a certified diagnostic one by what the record said rather than by
trusting that the gate above ran upstream. One entry per run the header names, in that
order, or per run drained where it names none, each carrying `run`, `opening` and
`bracket`:
- `opening` is the kind of the run's first drained event where that is `load` or
  `replay.opened`, and is absent where the drain began after the run's opening;
- `bracket` is the `outcome.kind` the run's first `replay.closed` stating a recognized
  one carried, `certified`, `diverged` or `abandoned`, and is absent where no drained
  close for the run stated one. A later close neither replaces nor clears it. That is
  the rule the gate fills a reading by, and `signals` and `lens` stop at the run's
  first close and refuse any but `certified`, so where a header is written the fact
  and the reading name one close. A `replay.opened` run with no `bracket` either never
  closed or closed stating no recognized outcome, and reads as not certified either way.
  A `load` run has none.

The facts are drained beside each verb's own reader, never deciding its answer, and are
read from the record held whole where the verb holds it whole. `field` writes its first
line before it has drained its input, so it carries none, on the same ground it names
no record. The gate itself is unchanged: `signals` still refuses an uncertified
diagnostic record before writing a line.

**The header names each input's form and what the feed's envelope showed**, as of
2026-12-21, per `weaver-analysis-web-contract` section 2.4, in a member of its own,
`feeds`. It holds one entry per input, in invocation order, each carrying:
- `form`: `feed` or `record`;
- for the feed form, `first` and `last`, the feed numbers of the copy's first and last
  feed lines, `first_prev`, the first's `prev`, and `last_hash`, the sha256 of that last
  feed line, whether or not it is an `end`. That is the last line in order: a
  `not_feed`, `repeat`, `order`, `run_line` or `partial` line past it is said as its
  break and is never the last, while an `unparsed` line, which counts toward the chain,
  can be;
- `end_hash` and `end_reason`, where the copy holds the run's `end`;
- the `run` line's `started`, `on_full` and `buffer`;
- `unknown`, the count of bodies this crate does not know;
- `breaks`, each with its position, its line where it names one, its kind and its
  sentence from section 2, and an `after_end` with its `count`.

A bare record's entry carries `form` alone, since it has no chain to vouch for.

**`feeds` rides the header where `records` does**, every input having been read to its
end before the first line. **Otherwise it rides a closing line of its own**, the
reading's last. That applies to `field`, which writes as it drains, and to `signals`
and `lens` over a diagnostic record, which stop at the bracket's close.
- **The closing line's one member is `feeds`.** It carries no `header`, so it is told
  from the reading's own lines by that member alone.
- **Each entry is the header's entry, with `drained`.** That is the last line number
  the reading drained of that input, absent where it drained the input to its end. A
  bare record's entry carries none, having no numbers, and an input the reading never
  reached, since it stopped in an earlier one, has an empty entry.
- **A refusal after the reading wrote closes what it wrote.** Where `field` refuses
  after its first answer left, the closing line is written before the refusal, its
  entries as far as the reading drained, and `lens` does the same. A refusal before
  any line was written writes nothing.

So no break a reading drained is left unsaid.

**A break is said in the reading's own lines where the reading has a place for it.**
- **`transcript`:** writes a line of its own at the break's place, carrying the run and
  the break, between the turns on either side, and never joins a turn across it.
  - The line is `{"kind":"break","run":...,"break":{...}}`, its `break` the entry the
    header's `feeds` carries for it. It has no `sequence`, since no event stood there.
  - Its place is where the check said it among the events. A break said before the
    file's first event waits for that event, since the run is not named until then. An
    `after_end` stands last, with its whole `count`.
  - The join made by place is not made across it: an output before a break is closed
    by no measurement after it, which stands as a measurement with no output before
    it. A join the record names, a match's `causal_parent`, stands, and the hold's
    table reads on, where the break took an event of the run (section 8.1).
  - A break in another run's file is not this run's, and a break in a file whose
    events named no run stands in no transcript: the header's `feeds` says it.
- **`signals` and `runs`:** the run is not whole, so its digest is absent (above).
  **The numbering of entries holds across a `gap` as it stands.** An entry is a
  measurement whose drawn tokens read.
  - A generation whose `model.measurement` a `gap` took has no entry, and its
    `transcript` line carries no index, as for any measurement that never landed.
  - One whose `model.request` a `gap` took keeps its entry, with the request's members
    absent by the absence rule of section 2.

  So `transcript`'s `generation` index still joins the summary's entry.
- **`compare-runs`:** answers incomparable where either run holds a break, naming the
  run and the line. Two runs that each lost lines are not two runs of equal evidence.
- **`acts` and `field`:** read what stands and carry the breaks in the header, or on the
  closing line where the header cannot. `field` already refuses a missing position by
  name.

**`read`, `compare`, `derive` and `preload` refuse over a run's file holding any break,
or missing its `end`**, naming the first break or the missing `end`, before anything is
written. The refusal names the input, the first break's kind and its sentence:
"the input {path} holds a break, and {verb} reads no run across one: its first is
{kind}: {sentence}", or "the input {path} holds no `end` for its run, and {verb} reads
closed runs only: a run still being written is not read". `compare-runs` names the run:
"run {run} holds a break at line {n} of {path}, its first, a {kind}: {sentence}", the
position standing for the line where the break holds no number, or "run {run}'s file
{path} holds no `end`: a run still being written is not compared". Each side is checked
in the input it was taken from, the one record or one of the two, never found by the
run's name, since two inputs may carry runs of one name. A copy without its
`end` may be a run still being written, and closed runs are what these verbs read. **An
ordinary `preload` takes a file with no `end` where a later `load` in its inputs names the
run**, as of 2026-12-29, by its `changes` or its `lineage`: the run is over then, and the
machine that went down with it wrote no `end`. **It is over too where a later `load` says so
in its `reset`**, whose `prior_run` names the run that ended with no clean unload
(`weaver-trace-Spec` section 3), and section 4 says what then counts. **A `load` with
`built_from` proves neither** (section 4). Neither the order of
the files nor their `started` is taken for proof, since a run still being written looks the
same as a crashed one, and a clock may be set back. Admin names the run from a mark that it
keeps on its own drive, so no clock decides it. Where the next run's file is not among the
inputs, the open file is refused, with the `reason` `record_open` as of 2027-01-01 on this
repository's issue #180, the word that `replay-plan` has for it. It was `not_ended`, which is
the cut's turn with no close. **The refusal then names the run that is missing**, as of
2026-12-30, where a `load` after the open run names in its `reset` a run that no input
holds, the first such `load` being read: ". The `load` of run {run} names run {prior} in its
`reset`, and no input holds that run: where this input's run is over, the file of run
{prior} may say so, given between the two". It is a hint and no proof, since that file may
name another run. A break in it is refused as before. A replay
asks for the `end` still. A
bare record has no `end` line, so the missing-end refusal is the feed form's alone.
`compare-runs` answers incomparable over the same. Each would otherwise be correct to a
run that never was:
- a certification gate read over lines the copy does not hold;
- two captures compared where either is missing lines;
- a replay composed from a run missing lines;
- a declaration composed from a run missing lines.

**`signals` and `lens` over a diagnostic record refuse as `read` does**, over any break
they drain before the bracket's close. Each gates on certification, as `read` does, and
a reading of a certified replay over lines the copy does not hold would picture a run
that never was. What follows the close they do not drain, so it is said on their
closing line only as far as they drained. Over a serving record `signals` reads what
stands, and the run loses its digest (above).

**`signals` refuses a run's file holding a break before its first event**, whichever
record it is. That break may have taken the run's opening, and a replay read without
its `replay.opened` reads as a serving run, ungated, so the copy cannot say whether the
series needs its bracket's gate. The refusal names the input and the first break, as
the gating verbs' does: "the input {path} holds a break before its first event, so
whether its run is a replay is not in the copy, and signals reads no series it cannot
gate: its first is {kind}: {sentence}".

```graph
node: analysis-a-break-stops-the-gating-verbs
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-break-stops-the-gating-verbs
```

**How the bytes reach this crate is Weaver Web's arrangement, and this document elects
nothing per road.** A path names a run's file Weaver Web opened for it, or a bare
record, and standard input carries a bare record. A reading drains either the same way,
in landing order, and keeps what its own reading needs. Under the program model of
section 1, the paths are run files from Weaver Web's store: a serving run's or a
diagnostic run's, since a diagnostic binding's trace streams on the same feed. The
readers that accept them are named in section 1.

## 6. What is enforced, and by which instrument

**Enforced by compile-fail tests, because the property is an absence.** No write
surface toward either record: **the buyable half is the sender's shape**, which takes
distillates and never events, a doctest that hands it an event failing to compile, and the
no-writer half is bought already by the absent dependency below. No second opener on one channel, the sender consumed by the seal.

**Enforced by the manifest.** No `weaver-*` dependency at all, read against the graph
under gate H2, this crate declaring two `seam` records, both tagged `socket`, and no
`floor-link`. No async runtime and no socket crate in the resolved tree, and no socket
type named in this crate's source (`the_source_names_no_socket_type`). No workspace
crate depending on this one, read from cargo's declared dependencies of every member.

**Requiring a perturbation-verified test.**

- The existing semantic-skip test keeps diagnostic grouping unchanged when
  invented kinds and members appear. It does not watch raw reconstruction.
- What is decoded as a record is one JSON object, as of 2026-12-24 (`tests/objects.rs`):
  - an array line is an event to no reader, in the order of each envelope, under
    `runs`, `transcript`, `chat`, `signals`, `stages`, `acts`, `derive` and `preload`, and
    is said as a line passed over. Watched to fail when the trait is derived as before
    on the envelope of `src/inventory.rs`, of `src/transcript.rs`, of `src/signals.rs` and of
    `src/stages.rs`. The verbs that read through `src/record.rs` stand there too, that
    envelope having taken no array before;
  - a `lineage`, a `tee` and an entry of its `keys`, a verdict and its `ratio`, and a
    candidate of `ranked` that is an array are each refused or passed over as malformed,
    each watched to fail when the trait is derived as before on its type.
- A line that is not read is never passed over in silence, as of 2026-12-26
  (`tests/unread.rs`):
  - a run with a turn the other does not hold is never `identical` to it, where the
    turn's lines hold a `wall_ms` no f64 holds, a `turn` that is a number or a `payload`
    given twice, and where a line is not JSON. Watched to fail when `compare-runs`
    refuses on no line, and when the envelope is flattened again;
  - `compare` refuses the same way on either side, watched to fail when it does not;
  - every verb that goes on says the count and the first line's number, watched to fail
    when a blank line is counted, when lines are counted from the first event, and when
    `runs` or `preload` says nothing;
  - a last line cut short is told apart, beside a character and inside one, watched to
    fail when every last line with no newline is taken for one, when none is, and when a
    cut character refuses;
  - a run's file's line is said by its place in the file, watched to fail when it is
    said by its place among the events;
  - each input is said by its own name, on both roads.
  `derive`, `read`, `field`, `lens`, `branch`, `herobench`, `mark`, `marks`, `replay-plan`
  and `replay-result` say it by the same call, and no test watches those.
- A key given twice in what is compared refuses under both verbs, as of 2026-12-26
  (`tests/unread.rs`): in a composer, beneath one, in a laid loop, in a sampling, in two
  spellings, and as a member its payload gives twice, on either side and on both alike,
  with a repeated key no comparison reads as the guard. Watched to fail when a member's
  own depth alone is searched, when a list is not, when the payload's own names are not,
  and when the key is compared as spelled.
- What the crate does not know is named, as of 2026-12-24 (`tests/dropped.rs`):
  - every verb that reads a record names it once and last with a count, `stages` among
    them, watched to fail when either road leaves a line
    uncounted, when a verb says nothing, and when a member not known is taken as known.
    `lens` says it by the same call, and no test watches that one, since its reading
    needs a lens and weights. Nor does one watch `branch`, `herobench`, `mark`, `marks`,
    `replay-plan` or `replay-result`;
  - a line with no `session` is counted and a line that is no event is not, watched to
    fail when a `session` is asked of it, when no `sequence` is, and when a member given
    twice is taken;
  - a member of a laid loop past its four is named, over every entry, with the shapes that
    are not known, watched to fail when `loops` is known whole, when only the first entry
    is walked, when a value of another shape is passed over, and when a key spelled
    `loops[]` is taken for the step;
  - a member of a composer past its three is named, and a composer that is no object is
    `payload.composer(shape)`, watched to fail when the composer is known whole;
  - a member known and not read is not named, watched to fail when one leaves the list,
    and nothing is said where nothing is dropped;
  - a map whose keys are data keeps its first 32 names and counts the rest under `*`,
    watched to fail when the 33rd key folds them all, when a member's keys are not
    bounded and when a long key is named;
  - the names kept are the first seen, over one input and over two, watched to fail when
    all are folded, when a name kept counts under `*` once the bound is met, and when a
    later input's names join in byte order; the names in all are bounded the same way,
    watched to fail when a name past the total is taken;
  - a join keeps the first names read, beside a member the crate knows, over two kinds,
    over two members and under a mark, watched to fail when the join goes member by
    member, each with all beneath it and a known member first, as it went until that
    date, when it goes kind by kind, and when a mark joins ahead of every name; a
    preload's event of a kind not known joins so too, watched to fail under the first of
    those changes;
  - a key holding a `.` is not known (`src/dropped.rs`), watched to fail when the known
    paths are asked of a key of any spelling;
  - a key is never read as a mark or as a step (`src/dropped.rs`): keys spelled as each
    mark, ending as one, and holding a `.` or a `\` each have a path of their own that
    reads back to the key, in the envelope and in a payload, and an ordinary key is
    written as it stands. Watched to fail when a key is written as spelled, when any
    one of the five characters is left out of the escape, and when a name is bounded by
    its bytes as written. A key spelled `*` is a name under the bound and a kind
    spelled `*` is a kind, each watched to fail when written as spelled. No known member
    needs the escape, watched to fail when one is added that does. Every verb writes
    the two issues' records so (`tests/dropped.rs`), watched to fail under the first of
    those changes;
  - a key given twice is one member, the last (`src/dropped.rs`): counted once, named
    beneath by its last value, of its last value's shape, crossed by its last value,
    and standing where that value stands. Watched to fail when every member given is
    walked, when the first is kept, and when the member keeps its first place;
  - an event passed over for want of a `session` is said where the reader asks one and
    nowhere else (`src/dropped.rs`), watched to fail when it is counted whatever the
    reader asks, when a `session` that is no string or one of two is taken for one, and
    when the count is left out of a join. `acts`, `derive` and `preload` say it and
    `runs`, `signals`, `transcript`, `chat` and `stages` do not (`tests/dropped.rs`), watched to
    fail when no reader's count asks and when every reader's does. A record with no
    `session` refuses by what it holds under `acts` and `preload`, each watched to fail
    when its refusal is as it was;
  - a member the crate knows stands under no bound, so a mark beneath it keeps its name
    beside 32 keys not known and it takes no name's place, watched to fail when a known
    member is bounded as a key is;
  - a member in a shape not known is named `(shape)`: a member known only beneath it, a
    payload of a kind known by its members and of one known whole, and in a preload a
    payload of an event that crossed as its envelope. Watched to fail when such a value
    is walked as an object, when the payload of a kind known whole is passed over, when
    a preload names it only where its event did not cross, and (`src/dropped.rs`) when
    what is beneath it is walked and when a `null` is marked;
  - a preload counts each input by itself, its events numbered over the inputs as one
    record, watched to fail when one count takes every input's lines and when the
    events are numbered from 0 at each input;
  - a preload names a member only if it did not cross: a path of a later entry
    of the kind, a `turn.path` and a `match`, a payload that crossed whole beside one of
    its kind that did not, a member under an elected path, an event that did not cross
    with one after a cut, one off the rebuild's chain and one of a kind not known, and
    the diagnostic mode. Watched to fail when what crossed is read from the election by
    kind, when every member is named, when every crossing payload is taken as whole, and
    when a crossed event of a kind not known is `(line)` or is not named;
  - each event's account is its own distillate's (`src/project.rs`), watched to fail
    when an event is found by what it says, when a plan out of order loses a place, and
    when a payload taken whole says paths; a planned event the record does not hold stops
    a build that checks, watched to fail when the assertion is dropped; a key holding a
    `.` stands on no carried path (`src/dropped.rs`), watched to fail when it is matched;
  - a refusal stands alone and a divergence names them, each watched to fail under its
    own change;
  - every elected path and every member the transcript shows from a table is on the list
    (`src/dropped.rs`), watched to fail when one is taken off;
  - a run's file names what its bare record does (`tests/store.rs`), and the recordings'
    lines are pinned (`tests/recordings.rs`).
- No absent member is derived: a record whose `load` or `model.output` lacks what a
  declaration needs refuses, naming the member (`tests/driver.rs`), watched to fail when a
  value is put in its place.
- The existing election instrument checks that the fixed diagnostic projection
  admits only its elected kinds and paths. It does not watch default mode selection.
- The projection splices verbatim: a value the record spelled in a way a
  re-encoding would change crosses byte-identical, watched to fail when the
  projection re-encodes a parsed value.
- Sequence order is preserved: distillates leave in the record's order, watched to
  fail when the projection sorts or groups before sending.
- The seal ends the preload: an empty JSON object follows the last distillate,
  watched to fail when a blank line or a close alone is substituted.
- The gate reads the stated outcome: a record whose bracket never closed produces
  nothing, watched to fail when the end of available bytes is read as an ending. The
  outcome is read as the string the close holds, as of 2026-12-24, an escaped spelling
  as the word, under `read` (`tests/reading.rs`) and in `lens`'s reader
  (`tests/stream.rs`), each watched to fail when the raw text is matched and when a
  kind that is no string is read otherwise than before.
- The null replay gates the rest: a reader pass's outcome produces nothing where no
  certified null pass stands in the record, watched to fail when the ordering is
  removed, and when an opening that does not say `reader_elected` as a boolean is taken
  for the null pass (as of 2026-12-31).
- The summary reports the residency: a generation's resident count is the one
  `model.output` carried, watched to fail when the reader derives it from the
  previous closing count and the delta, which the first generation refutes.
- The preload cuts and renames: a `--through` projects every event through the named
  turn's last event and none after, watched to fail when the cut is dropped, and a
  `--as` rewrites every envelope's session, watched to fail when the rewrite is
  dropped and a distillate keeps the record's name. A `--run` does it for a whole run, in
  `derive` as well, watched to fail when another run's events stay in, when the prompt is
  left out, and when a second cut is taken in silence
  (`one_run_is_picked_out_of_a_record_that_holds_many`, `tests/replay.rs`). These existing cut and rename
  mechanics do not watch the new mode, destination, or preflight refusals.
- A diagnostic cut at a turn that asked the model for nothing is refused as `not_asked` and
  writes no stream (`a_cut_at_a_turn_that_asked_nothing_is_refused`, `tests/replay.rs`), as of
  2026-12-30, watched to fail when the cut's turn is not asked about, when any line of it is
  taken for an ask, when another turn's ask is taken for its own, and when a turn is refused by
  its close.
- A context that the record does not tell is refused alike by `replay-plan`, `preload
  --diagnostic` with and without a cut, and `chat`
  (`a_context_that_is_not_told_is_refused_by_every_verb`, `tests/replay.rs`), as of 2026-12-31,
  watched to fail when any of them leaves the check out, when a fork with no `flush` passes, and
  when one is asked of a fork that kept the context or that had nothing to empty. As of
  2027-01-01 it holds what the loop's asks say of a flush too, watched to fail when they are not
  read, and when an ask from before the flush is taken for one after it.
- A turn that a further model was asked in, and each after it, is refused as `further_model` by
  the same three (`a_further_model_is_refused_by_every_verb`, `tests/replay.rs`), as of
  2027-01-01, watched to fail when either kind is left out and when `context_not_known` goes
  before it.
- The summary reports the record's identity as spelled: a measurement carrying the
  sentinel crosses as the empty string and one carrying no member crosses absent,
  watched to fail when the reader folds the sentinel into absence, and an absent
  member is omitted at the wire rather than rendered null, watched to fail when the
  verb renders the option directly.
- Absence stays absent in the series: a record without the surprisal election
  yields points carrying an entropy and no surprisal, watched to fail when the
  reader fills an absent vector with zero.

- The spike bar does not drift and the perplexity keeps its spelling (`tests/stream.rs`),
  as of 2026-12-24: over 200,000 generated points the spikes named are those a
  whole-number computation of the rule names, watched to fail when the sums are taken in
  f32, and a recorded perplexity is written as spelled, watched to fail when it is held as
  f32 and when `serde_json`'s default float parse, which can land one unit away, reads it.
- The summary names the record's session: a record whose envelope carries one
  crosses it per generation, watched to fail when the member is dropped or filled
  from the invocation rather than the envelope.
- The summary names the record's digest only for a whole run: a run lacking its
  `unload`, or drained from after its `load`, crosses with the digest absent, watched
  to fail when a digest over the lines that happened to be present is sent in its
  place, and watched to fail when two emitters over one file disagree, which is the
  delimiter or the newline rule being broken.
- The summary names the run it read: an emission carries the envelope's run once,
  watched to fail when the member is dropped, which is the state before 2026-09-09, and
  when it is taken from the invocation's path rather than from the envelope.
- The summary reports what the run ran under without deriving any of it: a record whose
  caller named no deposit crosses with the device model absent and the code identity
  carrying only the load event's stack, watched to fail when either is inferred from a
  driver version or a library this crate did not see, and a sampling crosses spliced,
  watched to fail when a re-encoding changes what the record spelled.
- The record's conditions stand in place of the deposit: a recorded `device` or
  recorded library digests stand the deposit's device model or engine libraries down,
  each alone, both crossing spliced, watched to fail when the deposit's member is kept
  beside the record's, when one rule suppresses the other's member, and when a splice
  is re-encoded (`tests/driver.rs`).
- The generation's text crosses as spelled: `emission` and `invalid_utf8` per entry,
  watched to fail when re-encoded, when a `null` crosses, and when a generation with
  no output borrows the previous entry's text (`tests/stream.rs`).
- Two serving runs compare inputs first and entropies as spelled
  (`tests/runs.rs`, on WeaverAgent's real two-load record copied byte for byte and
  held by its sha256):
  - an equal pair is identical, watched to fail when every pair refuses;
  - a different composer, weights hash, declared sampling member or rendered prompt
    refuses naming it, each watched to fail when its check is dropped;
  - a state member that stood for one run, and one said of one run alone, refuse, and two
    loads that do not say compare, watched to fail when the check is dropped, when only
    two that say are asked, and when two that do not say refuse;
  - a changed entropy is a divergence naming its turn and position, watched to fail
    when entropies compare as parsed floats, a second spelling of one value then
    answering identical;
  - a later generation's divergence, a token drawn differently and a longer vector
    are each named where they fall, watched to fail when only the first generation
    is compared, when the token check is dropped, and when the walk stops at the
    shorter vector;
  - unequal generation counts, a one-sided entropy absence and runs with no entropy
    refuse, watched to fail when the walk truncates, when the absence is skipped and
    when zero entropies verdict;
  - what no output can move is read for every generation first, and the rendered
    prompt at its own generation, watched to fail when the declared sampling, the
    one-sided check or the no-entropy check leaves the first pass, and when the
    rendered prompt joins it;
  - every drawn token is compared, watched to fail when tokens are compared only
    beside entropies; a divergence before a count difference is named, watched to
    fail when the count refuses before the walk.
- Numbers compare by their exact value, as of 2026-12-26:
  - over nineteen values in their several spellings, each spelling is equal to its own
    row's and to no other's (`src/exact.rs`), watched to fail when the texts are compared,
    when a float stands between, when a zero keeps its sign or its exponent, when the
    zeros at an end are kept, and when the point is counted from the wrong digit;
  - what the parser refuses is refused in its words, watched to fail when it is not
    asked first;
  - two integers that one float holds part, each as spelled, and two spellings of one
    value compare: a composer's member, one inside it, a compiled loop's and a laid
    loop's under both verbs (`tests/lens.rs`), the sampling, the derived seed and a laid
    loop's under `compare-runs` (`tests/runs.rs`), and a run's own sampling under
    `signals` (`tests/stream.rs`). Each watched to fail when read through a float and
    when compared as text;
- A member that is there and does not read refuses, as of 2026-12-24, under
  `compare-runs` (`tests/runs.rs`) and `compare` (`tests/lens.rs`), on records built in
  the test:
  - each member the comparison reads, and a payload, on both sides and on either alone,
    refuses naming its side, event, turn, spelling and ground, watched to fail when the
    refusal is dropped, when any one member is read as absent again, when a payload
    that does not read holds no member again, when the right side is asked first, and,
    in `compare-runs`, when the composer is asked before a payload that did not read;
  - a `null` is absent and the first member that does not read is the one named, watched
    to fail when a `null` rendered prompt, drawn tokens, position, values or
    `state_member` does not read, and when the last such member is kept;
  - a column's values that do not read refuse beside an absent and a `null` position,
    watched to fail when the column is passed over before its values are read;
  - a later `load` whose `state_member` is no boolean refuses under `compare`, watched to
    fail when it is read as a `load` that does not say;
  - the member is spelled by its first 64 characters and the ground by its first 128, and
    one of 64 characters whole, watched to fail when either is spelled whole, when the
    cut is at a byte, and when a text of 64 is cut.
- A loop file is matched by its sha256 and never by its path, as of 2026-12-24, under
  `compare-runs` (`tests/runs.rs`) and `compare` (`tests/lens.rs`), on records built in
  the test with invented sums and paths:
  - one sum at two paths compares and the verdict carries `loop_file`, watched to fail
    when the `file` is compared again, when the member is written for one path, and when
    a divergence leaves it off;
  - two sums refuse naming both whole, at two paths and at one, watched to fail when
    the sha256 is set aside as the path is, when one sum is left out of the sentence,
    when each is cut to its first characters, and, in `compare`, when a path is written
    bare;
  - a `file` with no sum refuses in both verbs naming the side and the file, a `null`
    and an empty sum among them, watched to fail when such a pair is matched whole, when
    the empty one is taken for a sum, when a `null` is read as a `sha256` of another
    shape, and, in `compare`, when the shape is read as no composer, whose sentence is
    kept for a `load` that names none;
  - a sum with no `file` is matched by the sum in both verbs, watched to fail when a
    `file` is asked beside the sum, in `compare` when the shape is read as no composer,
    and when `loop_file` is left off a pair one side of which names a path;
  - a `sha256` that is not 64 lower-case hexadecimal characters is no sum and refuses,
    named, in both verbs, watched to fail when any string is a sum, when the case is
    folded and when it is read as none named; the provenance holds each shape as spelled
    (`src/capture.rs`), watched to fail under the same changes;
  - a `file` that is no string refuses, named, in both verbs in one sentence, with a sum
    and with none, and a `null` names no path, watched to fail when one that is no
    string is read as none named, in either verb, and when a `null` is refused; the
    provenance holds each shape as spelled (`src/capture.rs`), watched to fail under the
    first of those changes;
  - the rest of the composer still agrees, watched to fail when the sums alone decide;
    two compiled loops are matched whole, watched to fail when a pair that names no sum
    is passed over;
  - the two verbs part two composers by one rule (`tests/lens.rs`): over every ordered
    pair of 243 composers, `compare` refuses wherever `compare-runs` does, the two
    compare the same pairs but two equal composers that name nothing, and where both
    refuse the sentence is one after the words that name the side. The count of pairs
    that compare is held. Watched to fail when
    the rule reads the `binary` and the `sha256` alone, when a member is matched by its
    text, when the `file` is held to agree, when every pair that names no sum is
    passed, when the sentence of 2026-09-07 is said of every such pair, and when a
    member that is a string is spelled bare;
  - a composer that is no object refuses, named and bounded, in both verbs in one
    sentence, ahead of any member, and a `null` is no composer (`tests/runs.rs`,
    `tests/lens.rs`, `src/capture.rs`), watched to fail when the check is dropped, in
    either verb, when a `null` is taken for a composer, in either verb, when the
    composer is spelled whole, when `compare-runs` asks it of the left run alone, and,
    in `compare`, when a member that is wrong is said first and when such a composer is
    read as an object that holds nothing;
  - a refusal spells no more than 64 characters of a `sha256` that is no sum or of a
    `file` that is no string, with the length of the whole ahead of the part, in both verbs
    (`src/capture.rs` too), watched to fail when the member is spelled whole, when the
    cut is at 63 or at 65, when the member is counted or cut by bytes, and when a string
    is cut and counted in its JSON text;
  - `compare` reads a composer's `file` and `sha256` whether or not a `binary` stands,
    and says a member that is wrong in the words `compare-runs` says of the same pair,
    which the test reads from that verb (`tests/lens.rs`, and the provenance in
    `src/capture.rs`), watched to fail when the reading stops where no `binary` stands,
    when a composer that names nothing is refused ahead of the members, its own or the
    other side's alone, and when it is not refused at all;
  - `compare` compares a composer that names a sum and no `binary` by the sum, with the
    verdict and the `loop_file` `compare-runs` gives the same pair, and refuses where
    the `binary` member differs in that verb's sentence (`tests/lens.rs`), watched to
    fail when every composer with no `binary` is refused as naming nothing, when the `binary`
    is left out of the members held to agree, when a member that is a string is spelled
    bare, and when a composer with no `binary` is said by its empty name;
  - `compare` reads the composer of a `load` that does not say whether the state member
    stood, as of 2026-12-26, and calls only one that says neither older than the fact
    (`tests/lens.rs`, and `Capture::of` in `src/capture.rs`), watched to fail when the
    composer is read only where the member is said, when a later `load` whose composer
    names nothing is passed over for an earlier one, when a `load` that says one of the
    two is called older, when the member is asked before the composer, and when two that
    do not say compare.
- Every loop a load laid is compared, as of 2026-12-24, under `compare-runs`
  (`tests/runs.rs`) and `compare` (`tests/lens.rs`), on records built in the test with
  invented names, sums and paths, each refusal held as its whole sentence. **The two
  verbs ask one function (`capture::same_laid`) and one reading (`capture::Laid`)**, so
  from 2027-01-02 every case below is watched under `compare-runs`, and under `compare`
  the cases that hold its own part: a loop of other bytes, a list this crate does not
  read, one that does not read as a value, one loop at two paths, and the order:
  - two loads that laid one set of loops compare, and no line names `loops` as dropped,
    watched to fail when every pair naming a laid loop refuses and when the member is
    taken from the known members of a `load`; two loads that name none compare, an absent
    member, a `null` and an empty list among them, watched to fail when an empty list or
    a `null` is another shape;
  - a laid loop of other bytes refuses naming the loop and both sums, at two paths, at
    one and at none, watched to fail when the composer alone is compared, when the laid
    loops are matched by their paths, and when the name or a sum leaves the sentence;
  - a loop laid on one side alone refuses naming it and the side, and one sum under two
    names does, watched to fail when only the loops both sides name are compared and
    when the sides are turned in the sentence;
  - a load that names laid loops beside one that names none refuses, watched to fail
    when the laid loops are compared only where both sides name them;
  - a `loops` that is no list, an entry that is no object, a name that is absent or no
    string, a name given twice and a list out of name order each refuse, named, on both
    sides in one spelling and on one, the left first, watched to fail when each is passed
    over, when a name that is no string is taken as spelled, and when the right side is
    read first;
  - a `loops` that does not read as a value refuses as a member that does not read, for a
    number past a float's range, lists nested 200 deep and half of a surrogate pair, on
    both sides and on one, watched to fail when such a member is read as none;
  - a wrong member is spelled by no more than 64 characters in each of the five
    sentences that spell one, and a name and a path that are well formed are said whole,
    watched to fail when any of the five is spelled whole and when a well-formed one is
    cut; the cut itself is watched with a composer's member (above);
  - two lists of 1,000 loops are compared, and their paths said, in 1,000 comparisons of
    names each, and two lists sharing no name are paired in one fewer than their sum
    (`src/capture.rs`), counted by the pairing itself and by no clock, watched to fail
    when either is done by a search for each name and when a pair of names is compared
    twice. A search put beside the walk is not counted and is held by no test;
  - a laid loop's `sha256` of another shape, its `file` that is no string and a loop with
    no sum each refuse, named, in that order, watched to fail when any string is a sum,
    when the case is folded, when either shape is read as none named, and when a loop
    with no sum is compared by its path or passed over;
  - a laid loop at two paths compares and the verdict carries `laid_loop_files`,
    identical and diverged, watched to fail when the `file` is compared, when every laid
    loop is listed, when the member leaves either verdict, and when a side that names no
    path is written; the list itself is watched in `src/capture.rs`;
  - the rest of an entry has to agree, `max_decodes` and a member not known, watched to
    fail when the name and the sum alone decide and when the cap alone joins them;
  - the composer is read before the laid loops, and in `compare` the laid loops before
    the member and the token path, watched to fail when either order is turned;
  - the reading holds each entry's name, sum, path and other members, and a capture holds
    the loops of the `load` its provenance is read from (`src/capture.rs`), watched to
    fail when the `file` is kept among the members compared, when the cap is left out of
    them, when the member is not read or is read from a `load` that names no composer,
    and when a copy of the capture leaves it behind.
- The index lists what the record holds (`tests/inventory.rs`):
  - both runs of the real two-load record are whole, each with its own lines' digest,
    watched to fail when every line is hashed into each digest, when the `lineage`
    splice is dropped, and when turns are counted per line;
  - only a whole run has a digest, watched to fail when the first-line, the `unload` or
    the after-`unload` check is dropped, and when every run gets one;
  - generations count as `signals` entries, a `null` is absent and splices keep the
    record's spelling, each watched to fail under its own change;
  - runs list in landing order and an empty record refuses, watched to fail when the
    entries are sorted and when an empty record lists as success.
- The unload's own turn is counted apart, as of 2026-12-24 (`tests/turns.rs`), on
  records built in the test:
  - `runs`, `transcript` and `signals` each say it, watched to fail when it is counted
    with the loop's turns and when either mark is dropped;
  - a loop that ended with no reply is a loop's turn, watched to fail when a null `reply`
    alone is taken as the mark and when a turn with no message is not read as a loop's;
  - a wind-down cut or failed is still apart, watched to fail when no stopped close is
    taken;
  - a turn the record does not settle is said so, watched to fail when a missing line is
    not looked for, when a stopped close asks for no `loop.ask` in the run, when a
    following turn is not looked for, and when an unsettled turn is read as a loop's;
  - a line that names no turn counts for the open bracket, watched to fail when it is
    passed over, when only a `loop.ask` is counted, when the run's `loop.ask` is noted
    only where it names a turn, when such a line outside a bracket is given to the last
    turn, when one is given to a bracket that is not whole, and when a bracket stays
    open past a close that names no turn;
  - a close is read as the strings it holds, an escaped spelling as the word, watched
    to fail when the members are matched as raw text and when a `reason` that is no
    string is read as none;
  - a start naming a source is a loop's and a replay sorts none, each watched to fail
    under its own change.
- One run's transcript reads in landing order and joins the series
  (`tests/transcript.rs`):
  - the real record's runs read as turn, messages, generation, message and close, with
    content as spelled and the generation's index and text those of its `signals`
    entry, watched to fail when the other run's lines are written, when the lines are
    sorted, when the content is re-encoded, and when the emission is dropped;
  - generations stand where they landed and index as `signals` counts, watched to fail
    when every measurement is indexed, when an unmeasured output moves later, when a
    `null` crosses, when an output is carried into another turn's measurement, and when
    messages other than the three conversation roles are dropped;
  - the run is never guessed, watched to fail when the first run is taken and when an
    unknown run lists as an empty success;
  - a generation carries its counts and timings as measured, on both real records,
    watched to fail when `output_tokens` is counted as the input, when the timings are
    written as numbers, when the two timings are swapped, and when no generation sets a
    count. The recordings' pins do not watch where `input_count` is read from, since
    every B05 and M06 generation prefills 1 and draws 1, so they are not counted here;
  - the resident chain is the record's own counts, one per context, as of 2026-12-22,
    watched to fail when the chain is kept across the `load`, when the flush or the
    elision is ignored, when every context is keyed as one, when the chain is kept past
    an unclosed output or past one carried into another turn's measurement, when a
    residual below zero is dropped, when a count is kept past a measurement with no
    output, when an output is kept over a `model.request`, when a cut inside a generation is applied before it closes, when a scale is
    keyed by its spelling, and when a `null` scale inside an adapter is keyed apart from a
    flush's;
  - a cut that names no scale cuts the load's context, as of 2026-12-22, watched to fail
    when it is filed under the base context, when the load's `model.context` is ignored,
    when a context with a `prefix` is taken as the load's, when scales key by the f64,
    when `-0` keys apart from `0`, when a held cut is read past, when a held cut shadows
    a later count, when a held cut is not placed once the load's context is named, when
    a `null` prefix is read as a prefix, when an open output or its cuts cross the
    `load`, and when a held cut is placed over a later statement of no count.
- The admin acts read with their times (`tests/acts.rs`, over
  `tests/fixtures/admin-acts.ndjson`, written by hand to `weaver-trace-Spec` section 3
  and pinned by its sha256 until a real record is pinned):
  - the acts come in landing order with the run that carried each, watched to fail when
    they are ordered by the wall clock;
  - an act's time is its monotonic pair rounded down, watched to fail when the wall pair
    is taken and when the time is rounded to the nearest millisecond;
  - an act that stands twice is one act, watched to fail when the acts seen are
    forgotten, and two standings that disagree refuse, watched to fail when the first is
    kept;
  - one summary per verb counts each act once, watched to fail when each standing is
    counted;
  - an `admin.act` whose record is malformed refuses naming its run and sequence, seven
    ways, a positional array among them, watched to fail when such a line is passed over
    and, for the array, when the object check is dropped;
  - a member the reader does not know is passed over whatever it holds, a number past a
    float's range standing twice reading once, watched to fail when the standings are
    compared as parsed values;
  - a record carrying no act answers its total, watched to fail when it is refused.
  - A guard that passes on main: `compare-runs` on the real two-load record with an act
    after each `load` still answers `identical`, as the replay identity sets the kind
    aside.
- Every reading's first line leads with its header (`tests/header.rs`):
  - for `signals`, `runs`, `compare-runs`, `read` and `compare`, the header comes first,
    the verb's own members ride the same line, and no later line carries one, watched to
    fail when it is written as a line of its own, after the verb's members, or on every
    line;
  - the digests are the inputs' own, watched to fail when the counting reader hashes
    nothing on consume, or hashes on `fill_buf` as well;
  - only an input read to its end is named, watched to fail when every input is named,
    which the diagnostic `signals` case refutes, and when `field` names a run it was
    not asked for;
  - each run carries the record's own facts, `load` and no bracket for a serving run,
    `replay.opened` with `certified` or `abandoned` for a closed replay, the first stated
    outcome where a later close follows, a recognized outcome over an unrecognized one
    before it, the opening alone for an unclosed replay or one closed stating no outcome,
    and no opening for a drain begun mid-run, watched to fail when `signals` drops the
    member, when the opening is taken from any first event, when the bracket is read
    from the close's whole outcome, when every close replaces the bracket, when any
    outcome kind is accepted, and when every drained run is described rather than the
    named ones.
- A closed reader ends the verb quietly: status 141 and an empty standard error,
  watched to fail when the summary is written with `println!` again, which panics
  with status 101 (`tests/stream.rs`). As of 2026-12-26 each verb the usage line names
  is held to it (`tests/closed_pipe.rs`), watched to fail when one verb's lines are
  written with `println!`, when `preload` ends its failed send as a refusal, and when a
  verb has no case.
- The summary carries the seated prefix's length only from a whole-from-the-start drain:
a run whose first generation the drain saw crosses with the length derived from that
generation, watched to fail when it is derived from a later generation or sent from a
drain that opened after the run's `load`, and watched to fail when the input identifiers
are not subtracted, which names the first draw and not the prefix.

**Recorded-election instruments.** `tests/driver.rs` watches the CLI wire and
refusals described below, with the remaining destination-agreement watch named
beside its obligation. The three-way comparison with an independent tee is a
separate live instrument in the state crate's preload-door suite. It is ignored by
default, stands on the embedded sqlite member and runs inside a user namespace, and
it drives an in-tree client written to the door's wire rather than this crate's
binary, since the operator's ruling of 2026-10-04 put this crate out of that
repository's concern. It cites state claims, not `analysis-reconstruction-follows-recorded-election`,
and is not that row's instrument. The tee is reached through state's test-only
trace dependency, rather than through a new link from this crate.

- Recorded reconstruction: compare the CLI wire with the fixture's expected
  elected material. Include unknown elected kinds and paths, all-kinds with no named
  kinds, a restrictive empty rule retaining turnless system messages, and an excluded
  ordinary event. Preserve first-match precedence for duplicate-kind entries.
  Restoring the fixed default, dropping unknown material, suppressing the system
  exception, or merging or sorting duplicates before selection must fail.
- The tee's floors (`a_state_write_crosses_whole_under_every_election`,
  `a_save_point_never_crosses`, `an_admin_act_never_crosses`,
  `a_tool_files_line_never_crosses`): a `state.write` crosses with both pairs, spelled as
  recorded, under an election naming nothing, one naming the kind with one path, and
  `all_kinds`, and none crosses a diagnostic preload. A `save_point` crosses under
  neither `all_kinds` nor an election naming it, nor from the real two-load record, and
  an `admin.act` and a `tool.files` cross under neither `all_kinds` nor an election naming
  them. Removing the write floor, or letting any of the three through, must fail.
- The lineage rebuild (`a_named_restore_after_a_seed_rebuilds_the_restored_holdings`,
  `a_refused_seed_lands_nothing`, `the_rebuild_refuses_a_lineage_the_record_does_not_hold`):
  a restore by name after a seed lands the named run through its sequence and the
  restoring run, nothing of the seed or of the named run past its sequence. A refused
  seed's run lands nothing. A chain of two hops is followed to its end, each hop under
  its own bound. The real two-load record rebuilds run 1 through 224, so its
  `unload` stays home. Each refusal of the chain writes nothing. Landing every run,
  landing from the newest seed's `load`, ignoring the named `sequence`, stopping the walk
  after the first named run, carrying the first hop's bound to the second, and accepting
  a run the record does not hold each fail. These are the driver's half of the three
  off-chain perturbations `weaver-state-Spec` section 5 owes with the widened seed's
  code act.
- The records of `state-management-spec-15`, section 8
  (`a_turn_path_and_a_match_cross_as_envelopes_only`,
  `a_state_clear_and_a_state_append_cross_whole_under_every_election`,
  `a_chain_through_a_tables_form_run_lands_its_restored_holdings`,
  `a_state_clear_out_of_place_refuses` and
  `a_state_write_origin_crosses_as_the_record_spells_it` in `tests/driver.rs`;
  `a_turn_path_shows_one_line_per_record`,
  `the_hold_refuses_what_its_state_table_cannot_hold`,
  `a_match_shows_its_pass_its_time_and_the_landing_it_names` and, as of 2026-12-24,
  `a_state_is_read_as_the_string_it_holds` in `tests/transcript.rs`):
  each holds a bullet of 8.7, watched to fail under the perturbations its comment names.
  The chain and the origin tests are guards that pass on main.
- A turn's keys and a channel's conversation, section 8.8
  (`a_conversation_and_a_turns_keys_cross_under_every_election` in `tests/driver.rs`;
  `a_conversation_shows_where_it_was_set` in `tests/transcript.rs`): each holds a
  bullet of 8.8, watched to fail under the perturbations its comment names.
  `the_measured_turn_records_preload_as_measured` in `tests/driver.rs` holds the
  preload of the three records 8.8's measurement used, its stream held by the sha256
  of the stream WeaverAgent's door landed.
- Preflight: absent or conflicting evidence, mixed source sessions, invalid cuts,
  and source-named cuts refuse without an opener and leave existing holdings intact.
  The CLI watch checks that the preload's standard output receives no byte, rather than
  querying a store after refusal. Reversing conflicting duplicate-kind entries
  across runs refuses, while reordering
  distinct kinds or effective paths does not. Moving validation after the opener or
  accepting a source-named cut must fail the preservation check.
- Diagnostic destination: missing, empty, or source-equal destinations refuse before
  the opener. Removing any of those checks must fail the refusal fixture.
- The control tells the tokens apart (`tests/lens.rs`, section 5), as of 2026-12-31, watched
  to fail when a tie is no rank, when the token counts itself, when a column's square or its
  scores are not asked to be finite, when an infinite score passes, and when any number is a
  bar.
- The options that no test asked for until 2026-12-31: `lens --topk` and `--rms-epsilon`
  (`tests/lens.rs`), and `derive --readout`, `--surprisal` and `--field-depth`
  (`tests/driver.rs`). Each is watched to fail when it is read and not obeyed.
- Declaration destination: `derive --as` writes the requested distinct destination
  while keeping source evidence unchanged. Dropping the rename or accepting an invalid
  destination must fail. A comparison of derive and preload destinations remains
  owed: the derive test reads its stdout alone.
- What `derive` and `preload` refuse as of 2026-12-31 (`tests/driver.rs`): `--out` over the
  record, watched to fail when the paths are compared as given, when the device and the
  inode are left out, and when standard input is not asked; a run that plays on, watched to
  fail when it is not asked, when it is asked of a cut or of a whole run alone, and when a
  `null` is taken for a run; a run that began inside another (`tests/replay.rs`), watched to
  fail when it is not asked and when the drain keeps no line that shows it; and an option as the session of `preload --as`, watched to fail
  when any word is taken.
- Selection report: mode, source and destination, effective rule, count, and seal
  match the invocation and sent projection. Removing or falsifying any member must
  fail its report comparison. The report rides standard error since 2026-12-03.
- The preload writes its stream to standard output and nothing else
  (`tests/driver.rs`): the opener first, distillates between, the seal last, the report
  on standard error, a piped trace writing the same bytes, and a target other than `-`
  refusing with the channel empty, watched to fail when the report returns to standard
  output and when a path is accepted as the target. Every preload watch above reads the
  stream from standard output.
- No socket type in the source (`tests/manifest.rs`), watched to fail when
  `UnixStream::connect` returns to `run_preload`.
- The field reads standard input (`tests/field.rs`): `field -` answers byte for byte
  what the same record answers from a file, watched to fail when `-` is refused again.
- The feed is checked on its bytes (`tests/feed.rs`), as of 2026-12-21: the strict shape,
  the hash over the bytes received, the numbering and the chain, watched to fail when
  the chain check is dropped, when a re-encoded line is hashed in place of its bytes,
  when a skip is accepted, and when a line with a leading zero in its number is
  accepted as a feed line. Each other rule of section 2's check, each body, each end
  of the run and each break kind with its sentence has its own test there, and each
  test is watched by a perturbation of its own.
- The event crosses byte for byte (`tests/store.rs`), as of 2026-12-21. Each fixture's
  runs, each wrapped as a run's file, give the readings, the run digests and the
  refusals of the bare record, apart from the header's `records` and `feeds` and the
  closing line. That covers `runs`, `acts`, `transcript`, `signals`, `field`, `read`,
  `derive`, `preload`, `compare` and `compare-runs`, `two-loads.ndjson` and
  `admin-acts.ndjson` as several files read as one record. Watched to fail when the
  body is re-encoded on the drain's road, and again on the road that holds a record
  whole. `lens` takes the drain's road and is not in the comparison, since no fixture
  here carries a lens and its weights.
- Every break is said (`tests/store.rs`, beside `tests/feed.rs` above): run files
  holding all fourteen kinds name each in the header's `feeds`, with its position and
  its sentence, and no run read across one is whole. Watched to fail when one kind is
  dropped from `feeds`. The closing line carries `feeds` for `field` and for
  diagnostic `signals`, with `drained` where the reading stopped, watched to fail when
  `field`'s closing line is dropped. `lens` writes it by the same code and has no test
  of its own over a run's file.
- A run is whole only from a clean file (`tests/store.rs`): a `gap` in one of
  `two-loads`'s two files takes that file's run's digest and leaves the other's, watched
  to fail when a break in one file takes every run's digest; and a file without its
  `end` gives no digest in `runs` or `signals`, watched to fail when the `end` is not
  asked for.
- An absent input refuses (`tests/store.rs`): a path naming no file refuses every verb
  by name and writes nothing, watched to fail when the input is skipped. Standard input
  beside another input refuses, watched to fail when the check is removed, and so does
  `compare-runs`, which opens both inputs before reading either, watched to fail when
  it opens them one by one. Each input is opened once, so a FIFO is read as a file is,
  watched for `field` over a FIFO to fail when it is opened twice, and to fail rather
  than wait when the verb exits before it opens the FIFO. **Every verb of the usage line is
  held to it as of 2026-12-29** (`tests/closed_pipe.rs`): each file of a call is given as a
  FIFO with a writer of its own, and the answer must be the file's within 30 seconds. The
  lens and the weights stay files. Until that date `replay-plan` and `replay-result` read
  their records twice and waited on a pipe for ever. `replay-plan` now reads each once and
  holds it, as it held it before, and `replay-result` gathers in one reading and holds
  neither record.
- Each input's lines are its own (`tests/store.rs`), as of 2026-12-21: `preload` over
  `two-loads`'s two runs as two bare files, the first with no newline after its last
  line, writes the stream and the report of the record read whole, watched to fail
  when the two files' lines are joined.
- A record written before the envelope carried `session` reads alike on both roads
  (`tests/store.rs`), watched to fail when the `event` body is held to the full event.
- A run's file whose events name two runs vouches for neither (`tests/store.rs`,
  `tests/feed.rs`): both runs are listed, neither whole, and `second_run` is said once,
  watched to fail when it is not said.
- A bare record holding a feed line refuses by name on both roads (`tests/store.rs`),
  watched to fail when either road's check is removed. A line opening on whitespace is
  neither form (`tests/feed.rs`), watched to fail when the first byte is not asked for.
- `field`'s refusal after its first answer writes the closing line first
  (`tests/store.rs`), watched to fail when it does not.
- A gap is said by the setting its drop happened under (`tests/feed.rs`), as of
  2026-12-21: a `gap` after an `on_full` naming `hold`, under `mark_gap` from before it,
  is said as a `mark_gap` drop, and one after an event kept under `hold` as a `hold`
  closure. Watched to fail when `mark_gap` named in the window is not kept, when a kept
  event does not close the window, when the setting at the `gap` is read in its place,
  and when an `on_full` that does not parse leaves the setting known. A `skip` leaves
  the setting and the window out of the copy, watched to fail when the skip keeps
  either, and an `on_full` in the copy after the hole names the setting again.
- What the operator's rules read crosses as the tee sends it (`tests/carried.rs`), as of
  2026-12-31, over WeaverAgent's two made-up files of one run of Chat, its trace and what
  its tee wrote of it, copied byte for byte and held by their sha256. A rebuild's lines are
  the tee's, the session's name apart, and those of a play-on up to each turn are the tee's
  up to that turn's close. Each of the four bounds is held by a line at its number and one a
  byte past it, two of them under a longer name of the session too. The rule's own part is
  held as well: its kind crosses under every election, what is held back stays back, the
  order of its paths tells two rules apart, and a replay is fed none of it. Each watched to
  fail when its part is taken out.
- The runner crosses under its member's name from a `load` that calls it `shell_con`, as of
  2026-12-30 (`tests/runner.rs`), watched to fail when one of the two names alone is read,
  when a `null` is taken for a value, and when the earlier name is taken first.
- The runner crosses whole (`tests/runner.rs`), as of 2026-12-21, over
  `load-runner.ndjson`: `two-loads.ndjson` with `runner` added to its first run's
  `load`, every other byte the real record's, and the tree digest a made one. The member
  rides the summary's code identity beside `stack`, spelled as the record spelled it,
  on the first run's entries and on no other, watched to fail when it is not read and
  when another member stands in its place. Every reading but that member is byte-equal
  with and without it: `runs`, `acts`, `transcript` of each run, `signals`,
  `compare-runs`, `preload`, the refusals of `read` and `field`, and `derive` over the
  first run, their standard output and their standard error alike, apart from the
  input's digest and length and the first run's digest. The member and its tree digest
  are counted in each reading before they are set aside: once on each of the first
  run's summary entries, and nowhere else. Watched to fail when reading the member moves
  another, and when it stands on an entry or in a reading it is not owed.
- A break stops the gating verbs (`tests/breaks.rs`), as of 2026-12-21: `read`,
  `compare`, `derive`, `preload` and diagnostic `signals` refuse over a run's file
  holding a break, naming its first, watched to fail when each verb's refusal is removed
  and when the last break is named in place of the first. The first four refuse over a
  run's file missing its `end`, watched to fail when the `end` is not asked for.
  Diagnostic `signals` reads past a break after the bracket's close and asks for no
  `end`, and a serving series reads across a break without its digest, each watched.
  `compare-runs` answers incomparable over a run with a break and one without its `end`,
  watched to fail when the check is removed, and checks each side in its own input where
  both carry a run of one name, watched to fail when the right side is looked for in the
  left input. Each side is watched: a break or a missing `end` in the left input, the
  right clean, fails when the left side's check is removed. `signals` refuses a break
  before a run's file's first event, watched to fail when the refusal is removed and
  when the count of breaks before the first event is not kept. `lens` makes the same
  refusal by the same code and has no test of its own, since no fixture carries a lens.
- The transcript says each break at its place (`tests/breaks.rs`): its line stands
  between an output and its measurement and the two are not joined, watched to fail
  when the line is dropped and when the join is made across it. A break before the
  file's first event leads, and an `after_end` stands last with its whole count, each
  watched. Only the run's own file's breaks stand, watched to fail when another run's
  stand too. The numbering of entries holds across a `gap` that took a measurement,
  watched to fail when the gap takes an index. No resident count crosses a break: a gap
  between two turns leaves the second turn's generation with no `resident_before`,
  watched to fail when the chain is kept across the break.
- The transcript reads on past a hold that lost a line, and refuses where nothing was lost
  there (`tests/breaks.rs`, section 8.1), as of 2026-12-31: the `held` lost, its end, or
  both, over one turn or two, watched to fail when the open hold or the ended ones stand on;
  and a break with no hole in the numbers, a hole with no break, a turn begun after the
  loss, a second end, and a bare record, watched to fail when either sign alone is enough,
  when a break counts for a hole further on, when no turn is told to have begun since, and
  when an end after the loss is not kept.
- A bare record held whole is held once (`tests/held_once.rs`, which counts the
  allocator's bytes): unwrapping 8 MiB grows the heap by less than a quarter of it,
  watched to fail when the bytes are copied into the text.
- `read`, `derive` and `compare` hold no text of their record (`tests/drained.rs`, which
  counts the allocator's bytes over 8 MiB): the first two stay under an eighth of it and the
  third under the whole, each watched to fail when the payloads are kept. The same file holds that an
  input that does not read is named, watched to fail when the name is left out.
- The real service output is read (`tests/recordings.rs`), as of 2026-12-21: two
  recordings of WeaverAgent's trace contract test, made live on 2026-12-20 with a stub
  model, copied byte for byte from its `tools/trace-catcher/fixtures/` at its main's
  `3c1fa48da040ec178f5573f08eb7d5bc2bb1fe22` and held by their sha256. B05 is a gap
  under `mark_gap`, and M06 a large event carried whole. A recording is a socket
  recording, not a store file, so four things in it are said rather than read past:
  - **The feed lines:** the trace connection is the one whose received lines are feed
    lines, and its received segments, decoded in order after the opening's one answer,
    are the lines a catcher received.
  - **Recorded patterns:** a large line is recorded as runs of the stub SPU's pattern,
    as the recording's writer at the same commit defines it. Each received line is
    rebuilt so and checked against its recorded length and sha256 before any line is
    read, and a line that does not rebuild to its digest is not used.
  - **Stood-in ids:** the recording stands in the machine's uids, pids and gids, so a
    line that carried one does not hash to the next line's `prev`. Those are expected
    `chain` breaks, named in the test by their lines, 4, 5 and 6, after the `load` and
    each `admin.act`. No other line breaks but B05's eight gaps, each named by its line
    and its bytes, and said as `mark_gap` drops.
  - **The whole feed:** a recording is the feed from its line 1, the `feed` line. The
    test splits it at the `run` line as the catcher does, and only the run's file is
    read as a run; the feed's own line refuses as no run's file.

  Each reading of each run's file is pinned: `runs`, `acts`, `transcript` and `signals`
  by the sha256 of their output, the line of what the crate does not know by its own, and
  the rest of their standard error as it reads, which for
  `read`, `derive` and `preload` is the refusal naming the first stood-in break. M06's
  1053329-byte request line is read with no break of its own. No reading emits a
  request's body, so its bytes are witnessed by the rebuild's digest alone. Neither
  recording reaches the run's `end`: no `end_hash` or `end_reason` is read from either,
  and they are witnessed by built fixtures alone until a run from a real model. Watched
  to fail when a recorded line is rebuilt to other bytes, when a stood-in break or a
  gap is not said or is said at another line, and when any reading moves.
- The bar judge judges by its bar (`tests/bar.rs`, section 9), as of 2026-12-23, over
  `s121`'s real scored file for configuration 1, held by its sha256, and replies written
  to the driver's shape, one for each task it scores:
  - the real file against itself has no flip, p = 1 in both passes and on the
    `base_status` line, and holds with status 0, watched to fail when whole lines are
    compared across the passes, when a concordant pair is counted, when a cut `s121`
    shares is listed, when an exit of 0 is a finding, and when a `null` card is counted
    as one card;
  - planted in it, flips each way, a pass 2 difference, a task on the same card twice, a
    cut where `s121` was not, a `gate_unreadable` close, and a send that exited 3 with
    its `.err` message are each found and named, the failures with their bar items,
    beside a clean configuration that holds, a cut with both statuses where neither
    side's is a flip, watched to fail when a member is dropped from the comparison, when
    pass 1 is compared with itself, when the same-card count is skipped, when the gate
    closes are dropped, when the named findings are dropped, and when a cut's status is
    dropped;
  - bar item 4 fails the bar and the rest only name: a `gate_ended` close fails, as
    does a send's exit of 1, 3 or 4, while an exit of 2, an `.err` not empty on an exit
    of 0, and a cut where `s121` was not each hold and are named, the cut with our
    status and `s121`'s apart, watched to fail when a close not answered holds, when an
    exit of 1, 3 or 4 holds, when every exit but 0 fails, when a cut or a named finding
    fails, and when a cut's two statuses are swapped;
  - six lost and none gained fails at p = 0.03125, five holds at 0.0625, six lost in
    pass 2 alone fails, and six gained and none lost fails, watched to fail when a lost
    task is counted as gained, when the bar moves off 0.05, when pass 1 is judged alone,
    and when only a loss fails;
  - a missing task fails the bar, a task our scored file alone holds included, and is
    counted once where its pass also holds other than `tasks` tasks, named apart; a
    task no scored file holds is excluded and does not, `s121`'s replies lacking it or
    alone holding it, unless one of our passes holds it and the other does not; watched
    to fail when the bar holds over a task with no reply, when it holds over a task with
    no score, when the scored files' tasks are left out of the set checked, when an
    excluded task is judged missing, when a short pass is counted with its missing
    task, when `s121`'s replies are read for an excluded task, and when an excluded
    task one pass alone holds is held;
  - a task twice in a file, and a `--json` naming an input by its path or by a hard
    link, refuse with status 2, and the input is not written over, watched to fail when
    the file's device and inode are not compared;
  - a scored file with no line refuses, each of the three by itself and all together, and
    so does a `task_id` that is no string, in a reply and in a scored line, as of
    2026-12-31, watched to fail when one of the three is not asked, when a blank line
    counts as one, and when a value is read by its spelling;
  - the exact p matches the table values 0.021484375, 0.0625 and 0.03125, and the tail
    computed exactly in integers to n = 120 within 1e-12, and stays finite at 1,116
    pairs, watched to fail when the tail is taken at the larger count and when the
    factor of two is left out.
- The failure sort sorts by its table (`tests/failures.rs`, section 10), as of
  2026-12-24, over records written for the tests in Python's grammar and its own
  message forms, with no line of a real failure text among them:
  - the answer is each task, each class, each row and a total, with every row of the
    tables under the class section 10 gives it, held as one list, watched to fail
    when a row takes another class, when a row that sorted nothing is left out, when a
    row's tracebacks are counted as its tasks, when another digest or another date is
    named, when the tasks are written in another order than the file's, and when a file
    holding no task or an empty line refuses;
  - a status row sorts by the status alone, watched to fail when the tracebacks are
    read under one, when any of the three syntax statuses is sorted by its traceback,
    when `killed:` is a limit, and when `exit:` is read only where it stands alone; and
    an `error:NAME` that is no syntax error is sorted by its traceback, watched to fail
    when the file's module level is read as the test's, when every `ImportError` is
    an `import-name`, and when the second of Python's two messages for it is dropped;
  - it refuses what it cannot read and answers nothing, each ground by its own words
    and its line, watched to fail when a task is written as it is sorted, when an
    absent `status` is a `fail`, when `tracebacks` absent is none, when `cut_bytes`
    absent is 0, when a task stands twice, when a `pass` is sorted, when the lines are
    counted from 0, when bytes that are not UTF-8 are replaced, when a refusal exits
    0, when a `task_id` of `null` is a task of that name, when a task named by a
    number refuses, when a number that is no whole number of 64 bits is written as
    the float it is read as, when a whole number below zero or one above the signed
    64 bits refuses, and when the first of two paths is taken;
  - each traceback row fits where the table says and nowhere before it, watched to
    fail under fourteen changes of order or reach (`os-error` before `answer-raised`,
    `signature` before `outside-answer` and before `none-value`, `value-type` before
    `test-double`, an operator form raised in a library read as `value-type`, a type
    matched by its last part, a `raise` in a library's frame read as the answer's,
    and seven more), under each of thirteen rows dropped in turn, and under each of
    the seventy-eight members of the five closed lists dropped in turn;
  - the block read is the failure and not the answer's word about it, watched to fail
    when the last block is read always, when the first is, when the earlier reading
    stands whatever the last block's source line is, from a `raise` in any frame,
    from a line of the answer's that is no `raise`, over a block that opens in a
    library's frame, and over a block that opens in any frame;
  - a second failure does not hide a wrong call, watched to fail when `two-failures`
    is dropped, when it is given after a block of any class, after one `unsorted` by
    any row, where the later block is a wrong call too, or where a test caught the
    earlier exception, when its line names the earlier block's type, when a chain
    that is `two-failures` is not kept so, when `SystemExit` is no word of the
    answer's or is one from the answer's own frame alone, and when the block before
    the answer's word is read by itself and not the chain to it;
  - a line is the answer's own `raise` where it names the exception, watched to fail
    when a `raise` is read only where it opens the line, when `raise` is taken before
    or after any letter, when the first `raise` of the line is read alone, when the
    word is read in a string or after a `#`, when a string ends at a quote behind a
    backslash or at the other quote, when the line is cut at a `#` inside a string,
    when the `raise` that stands alone, the one before a `;` or `raise(` is dropped,
    when any name after `raise` is the exception's, when the name or the type is
    held whole and not by its last part, when either older name of `OSError` is
    dropped or is taken for any type, when the name that is not called is dropped,
    and when a called name or a dotted name is taken for one;
  - a frame of the one file is the test's by its name or by standing below a test,
    watched to fail when every function that is no test by name is the answer's, when
    the least test line is taken from the one traceback, when a comprehension is the
    answer's always, when the test package is a library, when any of the five
    functions named is the answer's, when a frame of the runner's is a library's,
    when a function at the least test line is read as below it, and when the module
    level is read by the frame above it;
  - an answer's helper named as a test is the answer's, watched to fail when every
    function of such a name is the test's, when the least test line is taken from
    every such name, and when a comprehension or the module level ends the name rule;
    and one that catches its own exception is the answer's still, watched to fail
    when every block's names are read by itself, when the least test line is taken
    from blocks read so, when the later block's reading is carried wherever it holds
    the function, when a function it does not hold is no test by name, when the
    first frame of the function there is taken and not the last, and when the
    reading is carried to a block the module level or another file's frame opens;
  - a testing package the answer calls is a library, watched to fail when one is the
    test's always or a library's always, when only the frame directly under the
    answer's is a library's, when one under any library's frame is, when the
    standard library's test package under the answer is a library's or is no test
    package, under each of the two path parts dropped in turn, and when an
    `AssertionError` out of one under the answer is a `library-assertion`;
  - a test's double is named by a type and not by the word, watched to fail when the
    word is taken anywhere, under each of the twelve places dropped in turn, when a
    quoted name after `: ` is taken in any message, when the bare `not <name>` or the
    bare name before ` object has no attribute` is taken anywhere in a message, and
    when the name is the word alone and not the letters around it;
  - a name of the answer's own is no library's, watched to fail when `own-name` is
    dropped, under each of its forms dropped in turn (the callee under `<locals>`,
    the plain callee), when the callee is taken under a message of no signature
    form, when any callee under `<locals>` is the answer's, when a dotted callee is
    taken by its last part, when the functions seen are the one traceback's, when
    the test's functions or a `<lambda>` are among them, when the callee is taken
    whatever the line calls it on, when a call on `self` or on `cls` is a call on
    another thing, when a call on a `self` of another thing's is the answer's, and
    when a call inside a string or a comment is read; and an attribute asked of
    `self` is in no class, watched to fail when `attribute-of-self` is dropped or
    is wrong logic, when any attribute raised in the answer's frame is of `self`,
    when one asked of `self` in a library's frame is, when the attribute is part of
    a longer name, and when `self` ends a longer name or stands after a dot;
  - a source line is read as Python reads it, watched to fail when a string of three
    quotes closes on one, when the space before a `(` or beside a `.` is kept, when a
    tab is no space, when `self` is read from the line as it stands, when an f-string's
    fields are emptied with it, when a doubled brace opens a field, when any
    string's braces do, and when a field ends at the first brace that closes in it;
  - the runner's own word sorts nothing, watched to fail when every traceback is
    read and when a task with none read refuses;
  - the grammar is Python's and a text outside it is not guessed at, watched to fail
    when the text's last line is the exception line, when a mark line is the source
    line, when the repeated-line note or a frame with no function refuses, when
    frames are read under no header, when a text with no header in any block is
    read, when a cut text is parsed, when a block ends at a chain line with no empty
    line after it, when any line is an exception line, and when a text that ends
    inside a quoted part of a message is read;
  - a message that holds a traceback is not read as blocks, and no traceback that
    names the file leaves the count, watched to fail when a block's end after a
    header in a message is read as a chain's, when a traceback whose last block alone
    names no frame of the file is passed over, when the header is not seen in the
    exception line's own message or in a later line, and when a block ends at a
    chain line with no empty line before it;
  - the forms Python prints beside the plain one are read, watched to fail when a
    block with no header refuses, when the quoted part of a message is read as the
    text's own, when `<locals>` in a type refuses or opens one, when a letter outside
    ASCII refuses where a type's part opens or after, when a frame's path ends at the
    first `", line ` of its line, and when a block ends at a chain line that no
    header follows;
  - several tracebacks take one class under each order by the combining rows, and the
    lines count both, watched to fail when a wrong library call is first under `all` or
    last under `any`, when one order's class or count is given for the other's, when in
    either order environment comes before wrong logic, unsorted before environment or
    wrong logic before a limit, when the row is that of the last traceback of the class,
    when every task with several is `agreed`, and when a class is counted once;
  - an operating system's error the answer raises itself is its logic, and one a call
    raised first is `os-error`, by itself, under the answer's own `raise` over it and
    from a library's frame, watched to fail when `os-error` is tried first, when a
    chain is read at its last block always, and when a `raise` in a library's frame is
    the answer's;
  - no line carries text of the run, `base` is not sorted and `reply_reason` is
    carried, watched to fail when the message or the raising frame's path is carried,
    when `base` is sorted where it stands, and when a `null` `reply_reason` is
    carried.

  Nine rows sorted no task of the files section 10 was written against: `no-reply`,
  `killed`, `exit`, `memory`, `own-name`, `attribute-of-self`, `two-failures`,
  `traceback-cut` and `traceback-unread`. Built records alone hold them, and how a
  cut text looks is not known from those files. None of those files holds a message
  with a traceback in it, a block with no header, a type under `<locals>`, a `raise`
  after a colon, a wrong call with a second failure after it, a helper named as a
  test that catches its own exception, or a testing package called by the answer's
  own function either. The table's fit to real failures is no test's: it was read by
  eye over samples of nine files, which are not in the tree, by its writer and then
  twice by a second reader, who moved no task of the wrong-library-call class, found
  wrong calls the table sorts elsewhere, and built the records of Python's own
  tracebacks that the readings of a chain, of a `raise` and of a double were then
  written against.

  `s121`'s replies and the rate's token count are read by provisional readings, so the
  watches over them hold the judge's logic and not a real file's spelling.
- The cells of an experiment are compared (`tests/cells.rs`, section 11), as of
  2026-12-24, over scoring lines written in the test under invented task names, and
  over `s121`'s real scored file read as a cell:
  - the reading is the cells, the table, each pair and each cell, the table in the order
    each task first stands, a pair over the tasks both cells hold, and each file named
    in the header, watched to fail when the table is sorted by name, when a task one
    cell lacks is counted, when the two cells of a pair are swapped, and when the files
    are left off the header;
  - a verdict is the line's `first_status` where it holds one and its `status` where it
    holds none, and a task whose two members differ is named, watched to fail when
    `status` is read first, when no such task is named, and when one whose members agree
    is named;
  - only `pass` passes, each other verdict known is a fail under its kind, and a verdict
    of another spelling refuses, watched to fail when any verdict but `fail` passes,
    when a spelling not known is taken, and when a named kind with nothing but space
    after its `:` is taken;
  - a file that is no cell refuses with its name and the line: absent, not UTF-8, a line
    that is no JSON or no object, no `task_id` or one that is no string, no verdict
    member or one that is no string, a task twice, and no task at all, watched to fail
    when a `task_id` that is a number is read by its spelling, when a task twice is
    taken, when an empty file is read as a cell, and when the lines are counted from 0;
  - the operands name the cells and no name is fixed, watched to fail when an operand is
    split at its last `=`, when one cell is taken, when a name stands twice, and when a
    flag misspelled is taken as a cell;
  - every pair is tested where none is named, and the pairs named where some are, each
    in its direction, watched to fail when only the first pair is tested, when a named
    pair is turned to the cells' order, and when a pair stands twice;
  - two cells that hold no task in common are not compared: a pair named refuses, a pair
    not named says `p` `null` where another pair holds a task, a reading in which none
    does refuses, and one task in common is a pair, watched to fail when a pair over no
    task is tested, when a named pair over no task is let through, when a pair not named
    refuses as a named one does, when a reading in which no pair holds a task is
    written, and when the reading refuses where any pair holds none;
  - the exact p matches fifteen tables computed apart in exact fractions, the edges
    among them (no discordant pair, every one a gain, every one a loss, one task), within
    1e-12, and is exactly 1 where no pair is discordant, watched to fail when `gained`
    is tested against the tasks that fail in both cells, and, in `src/bar.rs`, when the
    tail is taken at the larger count, when the factor of two is left out, and when no
    discordant pair answers 0;
  - the p's logarithm matches the same tables and a pair of 1,200 gains, whose p no f64
    holds, and in `tests/bar.rs` eight tables computed apart in exact integers, and is
    exactly 0 where the p is 1, watched to fail when it is taken from the p itself, when
    the factor of two is left out and when it is the natural logarithm;
  - a pair's two rates are over the tasks both cells hold, and a cell's line names the
    cells whose tasks are not its own, watched to fail when the cells' own rates are
    written on the pair, when the two are swapped, when cells of as many tasks are read
    as holding the same, when the order of the tasks counts, and when no cell is named;
  - the Wilson interval matches sixteen counts computed apart in 60-digit decimals, the
    edges among them (no pass, every task a pass, one task), within 1e-12, and its exact
    ends are exactly 0 and 1, watched to fail when z is 1.96, when z^2/2n is left out of
    the centre, when z^2/4n^2 is left out from under the root, when either exact end is
    written as f64 gives it, and when the ends are swapped;
  - `s121`'s real scored file reads as a cell by its `status`, 143 of its 163 tasks
    passing, watched to fail when a `first_status` is asked of every line.

  The values computed apart are a script's that shares no code with the crate. It is
  not in this repository, and each table is written in the test.
- A turn's stages are counted from the trace (`tests/stages.rs`, section 12), as of
  2026-12-26, over records built in the test to `weaver-trace-Spec` section 3,
  `weaver-coordinator-loop-contract` section 2.2 and `weaver-gate-runner-contract` section 3.
  No real trace that holds a query or a tool call is read:
  - the three stages are read for each turn and totalled for the run, each by itself,
    and every such line says each stage's road, watched to fail when an answer with no
    row is found, when a failure is read from the outcome alone, when Found asks for
    Seen, when a turn's count is left out of the run's sum, when the road is left off,
    when the name is left off the first line, and when the header names no run;
  - Asked and Found have no member and no road where the docs search is not named, and
    the total names every query asked, watched to fail when either is written `false`,
    when a road is given, and when the names are left off the total;
  - Seen is read from how each call ended, over twenty-eight endings, watched to fail
    when a `result` passes whatever its exit, when a signal passes, when any kill is a
    failure, when a kill by the clock or for memory is unsaid, when `false` is said beside an errored
    call, when a refused one leaves Seen unsaid, when the shell's text is read as an
    answer, and when a real number is an exit;
  - a completion takes no name across a line lost or a tool line that names no turn,
    watched to fail when the name is kept across either, when the start is dropped with
    its name, and when a start after the gap names nothing;
  - a completion ends the call its turn started last, a start with none is counted, and
    a tool line that names no turn is given to none, watched to fail when a completion
    takes no name from its start, when such a start is passed over, when one call of
    two that cannot say is passed over, and when `false` is said beside a tool line that
    names no turn;
  - a `script` or a `translate` ask leaves Asked and Found unsaid and Seen said, watched
    to fail when Asked is said beside one, when Seen is not, when `translate` is left
    out, and when one that names no turn is passed over;
  - an ask is counted under one of four forms by its `value`, Asked holds whatever the
    form, and only an answer says anything of Found, watched to fail when a `null` is an
    answer, when a refusal is unread, when an unread ask is not counted, when Asked asks
    for an answer, when a row that is no list is taken, and when Found is `false` beside
    a refusal or a `null`;
  - a query ask is told by its `ask` and its query by its `arguments`' `name`, each as
    the string it holds, watched to fail when `ask` is read by its spelling, when any
    ask naming the query is read, when an ask naming none is not counted, when a query
    of another name counts for the docs search, and when the turns' unnamed asks are
    left out of the total;
  - a query ask that names no turn is given to none and counted, and no turn says
    `false` of Asked or Found beside it, watched to fail when it is not counted and when
    a turn of such a run says `false`;
  - an answer with no row says `false` of Found only where its `more` is `false`, watched
    to fail when a cut answer says `false`, when an absent `more` is read as `false`, and
    when a turn's counts are left out of the total;
  - a stage is `false` only where every line that may have shown it was read to its end,
    each stage on its own road, watched to fail when `false` is said beside an ask that
    cannot be read, beside a query that names none and beside an unread docs value, when
    nothing is said of a stage a line shows, and when an ask that cannot be read leaves
    Seen unsaid;
  - a total says of how many loop turns each stage is `true`, `false` and not said,
    watched to fail when a stage not said is counted `false` and when one stage's counts
    are written for another;
  - a turn that is the unload's own, or is not settled, says nothing of any stage and is
    counted apart, watched to fail when `turn_kind` is left off, when a stage of one is
    said, when one stands among a stage's three, and when either count is left out;
  - every run is read by itself, over one record, two inputs and standard input, a line
    with no `session` is read, and a record with no run refuses, watched to fail when
    a `session` is asked of a line and when a reading is written where no run stands;
  - a run whose file holds a `gap` or lacks its `end` is `unvouched` on its total, not
    whole and read as it stands, and a clean file reads as its bare record, watched to
    fail when nothing is said, when it is said of every run, and when such a run is
    called whole;
  - a `false` is written only of a turn the copy holds whole, over a record cut off
    inside a turn, a line lost inside one, a drain begun after a start and an input
    given twice, and the total says what `runs` says of each record, watched to fail
    when every turn is whole, when `false` is written of a turn that is not whole, when
    nothing is written of one, and when every turn is counted whole;
  - a diagnostic record refuses, the crate's certified fixture and a replay among
    serving runs, watched to fail when it is read as a serving record and when only a
    first run that is a replay refuses;
  - a serving run that holds no `loop.ask` has no Asked and no Found on a turn or on its
    total, WeaverAgent's real two-load record among them, and a run that holds the kind
    in any ask says `false`, watched to fail when `false` is said in a run that holds
    none, when either is counted on such a run's total, and when only a query is the
    kind;
  - a `loop.ask` whose ask cannot be read is counted, in a turn or in none, watched to
    fail when it is not counted, when only the asks that read are counted as
    `loop_asks`, and when the turns' counts are left out of the total;
  - every name and word is read as the string it holds, whatever its spelling and the
    space about it, on the line, in a payload and in a tool answer's `content`, watched
    to fail when a tool's name is trimmed and when an ask is told by its spelling;
  - a total counts turns and a tally counts answers and calls, watched to fail when an
    answer's rows are counted;
  - a verdict joins a turn at `Stages::finish` and nowhere else, and the verb joins
    none, watched to fail when the verdict is dropped and when `used` is written `false`
    where none joined;
  - the one flag is the docs search's name, at most once, watched to fail when a flag
    given twice is taken.

  The line of what the crate does not know is watched for `stages` in
  `tests/dropped.rs` with the other verbs, to fail when the verb says nothing and when a
  `session` is asked of a line.

**Enforced by review, one residue.** That this crate's own code binds no listener is
watched by `the_source_names_no_socket_type` as far as a listener must be named to be
bound, per section 1. A listener reached by some other road is the residue, and it is
review's and says so rather than borrowing the scan's coverage.

**Enforcement inventory.** Rows name their declared instrument and citation
locations. A citation locates a claim and does not establish the scope of its
watch. The instrument descriptions above state that scope for the claims they name. For the
others the claim's own section and the comments of its tests do.

| Claim | Instrument |
| --- | --- |
| `analysis-no-internal-dependency` | manifest: `Cargo.toml`, `tests/manifest.rs` |
| `analysis-no-runtime-no-socket-crate` | manifest and source scan: `Cargo.toml`, `tests/manifest.rs` |
| `analysis-no-crate-depends-on-it` | manifest: `Cargo.toml`, `tests/manifest.rs` |
| `analysis-the-layout-names-each-file` | perturbation: `docs/weaver-analysis-Spec.md`, `tests/layout.rs` |
| `analysis-binds-no-port` | source scan: `tests/manifest.rs`; review for the residue of section 1 |
| `analysis-parse-skips-the-unknown` | perturbation: `src/record.rs`, `src/inventory.rs`, `src/transcript.rs`, `src/signals.rs`, `src/lineage.rs`, `src/selection.rs`, `src/field.rs`, `tests/driver.rs`, `tests/objects.rs` |
| `analysis-a-line-not-read-is-said` | perturbation: `src/input.rs`, `src/record.rs`, `src/stream.rs`, `src/main.rs`, `tests/unread.rs`, `tests/dropped.rs`, `tests/objects.rs` |
| `analysis-a-key-given-twice-refuses` | perturbation: `src/capture.rs`, `tests/unread.rs` |
| `analysis-dropped-members-are-named` | perturbation: `src/dropped.rs`, `src/project.rs`, `src/input.rs`, `src/stream.rs`, `src/main.rs`, `tests/dropped.rs`, `tests/store.rs`, `tests/recordings.rs` |
| `analysis-derives-no-absent-member` | perturbation: `src/record.rs`, `tests/driver.rs` |
| `analysis-reconstruction-follows-recorded-election` | perturbation: `src/selection.rs`, `src/project.rs`, `tests/driver.rs` |
| `analysis-the-rules-members-cross` | perturbation: `src/selection.rs`, `src/project.rs`, `tests/carried.rs` |
| `analysis-rebuild-follows-the-lineage` | perturbation: `src/lineage.rs`, `src/selection.rs`, `src/main.rs`, `tests/driver.rs`, `tests/landed.rs` |
| `analysis-a-side-run-ends-no-run` | perturbation: `src/lineage.rs`, `tests/two_open.rs` |
| `analysis-a-run-that-does-not-say-is-refused` | perturbation: `src/lineage.rs`, `src/selection.rs`, `src/over.rs`, `src/replay.rs`, `src/chat.rs`, `tests/two_open.rs` |
| `analysis-branch-calls-nothing-a-difference` | perturbation: `src/branch.rs`, `src/runs.rs`, `src/main.rs`, `tests/branch.rs` |
| `analysis-a-play-on-lands-over-its-save-point` | perturbation: `src/over.rs`, `src/main.rs`, `tests/landed.rs` |
| `analysis-admin-acts-are-read` | perturbation: `src/acts.rs`, `src/main.rs`, `tests/acts.rs` |
| `analysis-spec-15-records-are-read` | perturbation: `src/clear.rs`, `src/project.rs`, `src/transcript.rs`, `tests/driver.rs`, `tests/transcript.rs` |
| `analysis-turn-keys-cross` | perturbation: `src/project.rs`, `src/transcript.rs`, `tests/driver.rs`, `tests/transcript.rs` |
| `analysis-election-declares-what-follows` | perturbation: `src/project.rs`, `tests/driver.rs` |
| `analysis-projection-splices-verbatim` | perturbation: `src/project.rs`, `tests/driver.rs` |
| `analysis-sequence-order-preserved` | perturbation: `src/project.rs`, `tests/driver.rs` |
| `analysis-declaration-derives-from-the-record` | perturbation: `src/declare.rs`, `tests/driver.rs` |
| `analysis-derive-uses-explicit-destination` | perturbation: `tests/driver.rs` |
| `analysis-lens-refuses-other-weights` | perturbation: `src/lens.rs`, `tests/lens.rs` |
| `analysis-diagnostic-requires-distinct-destination` | perturbation: `src/selection.rs`, `tests/driver.rs` |
| `analysis-preload-validates-before-opener` | perturbation: `src/selection.rs`, `tests/driver.rs` |
| `analysis-preload-reports-effective-selection` | perturbation: `tests/driver.rs` |
| `analysis-preload-cuts-and-renames` | perturbation: `src/project.rs` |
| `analysis-seal-ends-the-preload` | perturbation: `src/preload.rs`, `tests/driver.rs` |
| `analysis-preload-writes-to-standard-output` | perturbation: `src/main.rs`, `tests/driver.rs`, `tests/manifest.rs` |
| `analysis-one-preload-per-run` | compile-fail: `src/lib.rs` |
| `analysis-gates-on-the-stated-outcome` | perturbation: `src/reading.rs`, `tests/reading.rs` |
| `analysis-null-replay-gates-the-rest` | perturbation: `src/reading.rs`, `tests/reading.rs` |
| `analysis-writes-no-record` | compile-fail: `src/lib.rs` |
| `analysis-threaded-head-is-bit-identical` | perturbation: `src/lens.rs`, `tests/lens.rs` |
| `analysis-control-gates-the-reading` | perturbation: `src/lens.rs`, `tests/lens.rs` |
| `analysis-captures-compare-exactly` | perturbation: `src/capture.rs`, `tests/lens.rs` |
| `analysis-compare-refuses-across-loops-and-members` | perturbation: `src/capture.rs`, `tests/lens.rs` |
| `analysis-a-capture-is-tied-to-its-source` | perturbation: `src/source.rs`, `src/main.rs`, `tests/sources.rs` |
| `analysis-only-a-capture-is-compared` | perturbation: `src/capture.rs`, `tests/sources.rs` |
| `analysis-reading-drains-within-a-turn` | perturbation: `src/stream.rs`, `src/capture.rs`, `src/reading.rs`, `src/declare.rs`, `src/input.rs`, `tests/stream.rs`, `tests/drained.rs` |
| `analysis-signals-keep-absence` | perturbation: `src/signals.rs`, `tests/stream.rs` |
| `analysis-summary-reports-residency` | perturbation: `src/signals.rs`, `tests/stream.rs` |
| `analysis-summary-reports-the-record-identity` | perturbation: `src/main.rs`, `src/signals.rs`, `tests/stream.rs` |
| `analysis-summary-reports-the-record-session` | perturbation: `src/main.rs`, `src/signals.rs`, `tests/stream.rs` |
| `analysis-summary-reports-the-record-digest` | perturbation: `src/main.rs`, `src/signals.rs`, `tests/stream.rs` |
| `analysis-member-not-read-refuses` | perturbation: `src/capture.rs`, `src/runs.rs`, `tests/runs.rs`, `tests/lens.rs` |
| `analysis-numbers-compare-exactly` | perturbation: `src/exact.rs`, `src/capture.rs`, `src/runs.rs`, `tests/runs.rs`, `tests/lens.rs` |
| `analysis-loop-file-matches-by-its-sha256` | perturbation: `src/capture.rs`, `src/runs.rs`, `tests/runs.rs`, `tests/lens.rs` |
| `analysis-laid-loops-match-by-their-sha256` | perturbation: `src/capture.rs`, `src/runs.rs`, `tests/runs.rs`, `tests/lens.rs` |
| `analysis-summary-reports-the-prefix-length` | perturbation: `src/main.rs`, `src/signals.rs`, `tests/stream.rs` |
| `analysis-summary-reports-the-run-and-its-conditions` | perturbation: `src/main.rs`, `src/signals.rs`, `src/deposit.rs`, `tests/stream.rs`, `tests/driver.rs`, `tests/runner.rs` |
| `analysis-feed-is-checked-on-its-bytes` | perturbation: `src/feed.rs`, `tests/feed.rs`, `tests/recordings.rs` |
| `analysis-feed-event-crosses-byte-for-byte` | perturbation: `src/input.rs`, `src/main.rs`, `tests/store.rs` |
| `analysis-feed-says-every-break` | perturbation: `src/feed.rs`, `src/input.rs`, `src/header.rs`, `src/transcript.rs`, `tests/feed.rs`, `tests/store.rs`, `tests/breaks.rs`, `tests/recordings.rs` |
| `analysis-wind-down-turn-is-counted-apart` | perturbation: `src/turns.rs`, `src/inventory.rs`, `src/transcript.rs`, `src/signals.rs`, `src/stages.rs`, `tests/turns.rs`, `tests/stages.rs` |
| `analysis-chat-reads-exchange-by-exchange` | perturbation: `src/chat.rs`, `src/page.rs`, `src/calls.rs`, `tests/chat.rs`, `tests/calls.rs` |
| `analysis-a-change-is-told-with-what-came-of-it` | perturbation: `src/changes.rs`, `src/chat.rs`, `src/page.rs`, `src/transcript.rs`, `src/project.rs`, `tests/chat.rs`, `tests/transcript.rs`, `tests/driver.rs`, `tests/replay.rs` |
| `analysis-shown-says-only-what-the-record-proves` | perturbation: `src/shown.rs`, `src/chat.rs`, `src/page.rs`, `tests/chat.rs` |
| `analysis-turn-digest-is-its-own-lines` | perturbation: `src/chat.rs`, `tests/chat.rs`, `tests/breaks.rs` |
| `analysis-a-mark-is-tied-to-its-turn` | perturbation: `src/marks.rs`, `src/main.rs`, `tests/marks.rs`, `tests/a_page.rs` |
| `analysis-a-replay-is-planned-before-it-is-run` | perturbation: `src/replay.rs`, `src/selection.rs`, `src/main.rs`, `tests/replay.rs` |
| `analysis-a-context-not-told-is-refused` | perturbation: `src/replay.rs`, `src/selection.rs`, `src/chat.rs`, `tests/replay.rs` |
| `analysis-a-fork-is-shown-between-the-turns` | perturbation: `src/chat.rs`, `src/page.rs`, `src/dropped.rs`, `tests/two_open.rs` |
| `analysis-a-lost-state-is-said` | perturbation: `src/lost.rs`, `src/chat.rs`, `src/page.rs`, `src/transcript.rs`, `src/inventory.rs`, `src/runs.rs`, `src/main.rs`, `tests/lost.rs` |
| `analysis-a-replay-is-held-to-its-turn` | perturbation: `src/result.rs`, `src/main.rs`, `tests/result.rs` |
| `analysis-a-game-is-read-from-its-messages` | perturbation: `src/herobench.rs`, `src/main.rs`, `tests/herobench.rs` |
| `analysis-the-forms-of-a-fact-stand-in-one-table` | perturbation: `docs/weaver-analysis-Spec.md`, `src/herobench.rs` |
| `analysis-one-turn-says-how-unsure` | perturbation: `src/unsure.rs`, `src/chat.rs`, `src/main.rs`, `tests/unsure.rs` |
| `analysis-an-output-names-what-it-ran-on` | perturbation: `src/ran.rs`, `src/chat.rs`, `src/page.rs`, `tests/ran.rs` |
| `analysis-a-refused-ask-says-its-word` | perturbation: `src/refusal.rs`, `src/main.rs`, `src/marks.rs`, `src/chat.rs`, `tests/a_page.rs` |
| `analysis-a-build-names-its-commit` | perturbation: `build.rs`, `src/header.rs`, `tests/version.rs` |
| `analysis-feed-absent-input-refuses` | perturbation: `src/input.rs`, `tests/store.rs` |
| `analysis-a-break-stops-the-gating-verbs` | perturbation: `src/input.rs`, `src/main.rs`, `tests/breaks.rs`, `tests/recordings.rs` |

**Where the records sit.** Records remain beside their clauses. The selection, preflight, destination, report, and summary records
retain the scope their clauses declare. Their instruments are named above.

**Which invariant each claim serves.** The internal-dependency claim carries the
standing `grounds` edge to `axiom-floor-is-vocabulary-behavior-is-socket`. The other
claims are representation and carry no new grounds edge, per Document Format
section 4.

## 7. Open elections

**This section holds what is open and nothing else**, as of 2026-12-30. One that is settled
leaves it, and the section it belongs to says what was settled.

- **Where the lens reading runs, opened 2026-12-02.** On the Loop page design the
  operator ratified that day, the lens reading runs on the appliance, so the model's
  head and final-norm tensors, which section 5's reading needs, never come to the
  Weaver Web host. `src/lens.rs` stays as built and reads them from a path it is
  given. Where and how its reading runs on the appliance is open.
- **The bar judge's two provisional readings, opened 2026-12-23** (section 9):
  `s121`'s reply, read in the shape of ours, and the rate's token count, read at
  `gate.output_tokens`.
- **Whose a frame of `solution.py` is, opened 2026-12-24** (section 10). It is read from
  its function's name and its line, since the record does not say where the tests begin.
  A line of the scoring side's that says it would settle it.
- **A turn that says it is the unload's, opened 2026-12-24.** Section 5 tells the
  wind-down by what its turn does not hold, so a last turn that never closed, or one with
  a line missing, is `unsettled` where it names no `exchange`. **A person's turn names one
  since 2026-12-29**, which settles it from either end. The wind-down's own still cannot be
  told from a person's turn on an older record. A mark on its `turn.started` would settle
  that, and is WeaverAgent's to write.
- **Which member is a cell's verdict, opened 2026-12-24** (section 11). `first_status`
  where a line holds one, read from the failure-text step's files and its summary and
  from no document of WeaverTrain's. A statement of the four status members by
  WeaverTrain would settle it.
- **The docs search has no laid schema, opened 2026-12-24** (section 12). The search is a
  query the loop asks, whose name the caller gives. `find_docs` stands in the example
  schemas of `weaver-types-Spec` section 2.1 as read on 2026-12-30, and no schema laid for
  an agent is known to hold it, so no real record holds an ask of it.
- **Used and Flipped, opened 2026-12-24** (section 12). Both wait on the grader's
  verdict and its shape. The join of a turn to a task is by the driver's reply line,
  whose `gate` names the run and the turn (section 12).
- **The instrument suite**, per the charter's section 4: what this crate carries
  beyond the certification is named there as a sketch that does not exist in this
  tree, and nothing here is built against it.
- **The licence boundary** is the operator's, per the charter, and this document
  takes no position beyond noting that nothing here carries cut-and-recompute.

## 8. The records state-management Spec 15 adds

**WeaverAgent's `state-management-spec-15`, merged 2026-12-16, adds four kinds to the
serving trace, and WeaverAgent #810, merged the same day, writes their shapes**
(`weaver-trace-Spec` sections 3, 5 and 11, and `weaver-admin-operator-contract` sections
8.17 and 8.18). They are `turn.path`, one state of a turn's path; `match`, one match of
a pair and how it ended; `state.clear`, the clearing of Spec 15's section 8 tables
before a tables-form install lands their rows; and `state.append`, one row an action
appended to a declared table. WeaverAgent #810 also puts `origin` and `derived_from` in
a `state.write`'s payload. This section says what the readers show, how the rebuild of
section 4 treats each record, and what each refuses. Its questions to WeaverAgent and
their answers are in 8.6. **The harness writes `state.clear`, and `state.append` for a row
that a loop adds** (8.9). No build of WeaverAgent writes `turn.path`, `match` or an action's
append yet, as read on 2026-12-31. This crate's code for this section was written on 2026-12-16,
in `src/clear.rs`, `src/project.rs` and `src/transcript.rs`, and 8.7 names its
instruments.

**WeaverAgent #814, merged 2026-12-16, moves these records to the loop contract's
version 6**, the loops by source (`weaver-coordinator-loop-contract` section 2.5 and
`weaver-trace-Spec` section 3). A turn's loop is the one its source's route names, and
the record changes in five places. 8.1 and 8.3 state the changed shapes. The code that
reads them was written on 2026-12-16 in `src/clear.rs` and `src/transcript.rs`.
- `turn.started` carries `source`, the dialer, its groups and the matched route's
  position, and `loop`, the laid loop's name, both absent on Loop 0's own turn. The
  transcript shows them under the start's `record`, which is left off where neither
  stands, so an older record reads as before.
- `turn.path` retires `rephrase`; `untranslated` carries `tag`, the `translate` ask's
  tag; and `held` carries `by`, `tripwire` or `hold`, its `english` and `ste` now
  optional (8.1).
- `state.clear` names the routes table too: the nine, or `routes` alone (8.3).
- A `translate` ask's `loop.ask` carries `translate_ns`, and a `script` ask's carries
  `script_ns`. **No reader here reads either**: section 5's rule on turns reads only that a
  turn holds a `loop.ask`, `transcript` and `chat` read what came of a `change_state` (8.9),
  and `stages` reads a query ask's `ask`, `arguments.name` and `value`
  and counts the `script` and `translate` asks of a turn (section 12), as of 2026-12-26.
  The diagnostic vocabulary does not name the kind, so nothing changes. The contract's set-aside of the two (its section 6,
  step 1) is the replay comparison's, which this crate does not run. The preload
  carries `loop.ask` by the election, as before.
- `StopReason` gains `held`: a pass a hold ended without a release closes
  `Stopped { reason: held }`. The transcript splices a close as the record spelled it, so
  nothing changes there, and a guard holds that. **`src/turns.rs` reads one**, as of
  2026-12-24, and takes `held` as a loop's, and `chat`'s page says in words that the turn was
  held for a person.

**Every reader but `transcript`, the ordinary preload and `chat`, which shows a
`state.append`, reads them under section 2's rule.** A reader skips a kind it does not know and ignores a member it does not know. A
diagnostic-trace never carries them, since none is in the diagnostic vocabulary
(`weaver-trace-Spec` section 3) and the diagnostic converter refuses a kind outside it
(`weaver-trace-Spec-amendment` TRACE-ENVELOPE), so `read`, `compare` and a diagnostic
preload are unchanged. Three defects of the ordinary preload before that code against
these records are named below, at 8.2, 8.3 and 8.5, and the code fixed each. No record
held them, so none was met.

### 8.1 A turn's path

**The record.** `turn.path` is one kind for every state, its payload tagged by `state`:
- `untranslated`, with `tag`, the tag of the `translate` ask that could not put its
  text into STE. That ask's `loop.ask` follows it;
- `held`, with `by`, `tripwire` or `hold`, the ask that held the turn; `risky` (each
  row as `word` and `risky_verb`), empty for a `hold`; `english`, the text a tripwire
  read, and `ste`, where it read that text beside a translation, both absent for a
  `hold`; and `hold_ms`, `deadline_ns` and `deadline_wall_ms`;
- `released`, with `line` and `uid`;
- `refused`, with `cause` (`person`, `hold_ms`, `unload`, `stop` or `fault`), and
  `line` and `uid` for `person` alone;
- `withheld`, with `by`, the row that stopped the answer: a behaviour row as `side`,
  `verb` and `noun_kind`, or a supervisory rule as `id`;
- `answer_dropped`, with `of_turn` and `of_sequence`, the late answer's turn and match.

Every state is turned but `answer_dropped`, which is turnless, since no turn stands when
an unload drops the answer. It stands before the run's `save_point` and `unload`.
`rephrase` was retired by WeaverAgent #814 before any record held it: a loop that asks
the person to rephrase does so in its reply. The transcript no longer names its
`in_a_row`, and it ignores a member it does not name, so a record that held one would
not show it. **A `tripwire` or `hold` ask's own `loop.ask` stands after the hold's end**
(`weaver-coordinator-loop-contract` section 2.5, rows 14 and 15), so the hold's rule below
needs no change.

**What `transcript` shows.** One line per record, in landing order beside the run's
messages and generations, each with its envelope's `sequence`. A line carries the state
word and its members, all spliced as the record spelled them. A `held` line carries
`by`, the risky words, the English and the STE where they stand, and `deadline_wall_ms`, the time a caller shows
(section 8.17 there). That time is on the harness's wall clock and is approximate, so it
is reported as written and never judged against another reading. `deadline_ns` is the
deadline the harness keeps, on its monotonic clock, and the reading shows it beside the
wall time. A hold's end shows as its `released` or `refused` line. An `answer_dropped`
line stands at its run's level and names the turn and match it answered. **A `held` with
no end is shown as it stands.** The worker died: it wrote no end, and the run ends with
it. The next run's `load`, whose `reset` names the died run as `prior_run`, is shown
there too, since a reader of the trace alone has no other account of the end.

**What it refuses**, naming the run and the sequence, since the hold's state table says
the record cannot hold it:
- a `released` or `refused` naming a run and turn with no `held` before it for that run
  and turn;
- a second `released` or `refused` for one hold. An `answer_dropped` is no end of a
  hold, and is not counted;
- any record of the run between a `held` and its end but a `fault` or a turnless
  `conversation.set`. Nothing runs while a turn is held, and `weaver-trace-Spec` section
  3 names the three run-level records that may stand there, as of WeaverAgent #822: a
  `fault` the hold's `refused` then names by `causal_parent`, the recorder's own
  pressure `fault`, and a turnless `conversation.set` (8.8). One that names a turn is
  refused, since the kind is turnless. The operator's stop is no record of its own: the
  `refused` that names `stop` is its record, and admin's `admin.act` for it comes at the
  next load. So a record of a later turn of the run after a `held` with no end is
  refused by this rule too.

**Where the file shows that a line of the run was lost, the table reads on**, as of
2026-12-31. Until that date a hold whose `held` or whose end was lost refused the whole run,
against section 5, by which the hold's table reads on past a break. A loss is shown by two
signs together:
- **a break stands there** (section 5), whatever its kind; and
- **the events' `sequence` has a hole there.** The agent numbers a run's events from 0 with no
  hole (`weaver-trace-Spec` section 5).

After such a place no hold is open, and one end with no `held` before it is taken for each
turn that had begun by then. The `break` line stands in the place, and every other line as the
record spelled it. **Everywhere else the record itself is at fault, and it is refused as
above:**
- a break with no hole beside it took no event of the run;
- a hole with no break is the record's own;
- a `sequence` that is no number, that stands already or that goes back is no hole;
- a turn that began after the loss has its whole hold in the file;
- a bare record has no line for a break, so it is refused over a hole too.

**The `state` is read as the string it holds, as of 2026-12-24** (this repository's
issue #54). The hold's rule decodes a `turn.path`'s `state` as a JSON string before it
matches `held`, `released` or `refused`, so a spelling with an escape, which JSON allows
of any character, is the word it spells: `"h\u0065ld"` is `held`. Until that date the
raw text was matched. A `held` so spelled opened no hold, and nothing after it was
refused; a `released` or `refused` so spelled ended none, and after a `held` it was
itself refused as a record standing inside the hold. No writer known escapes one, and
the reading is of the string all the same, as section 5 reads a turn's close. **A
`state` that is no string is no state of a hold, as before**: a number, a `null` or a
list opens no hold and ends none, and this section names no refusal for it. Its line
shows it as the record spelled it. The `prior_run` of the next run's `load` is read the
same way: it is decoded and matched with the run asked for, where until that date its
raw text was matched with one spelling of that run.

**How the rebuild treats it.** `turn.path` crosses the state tee by the election, as an
envelope only (`weaver-trace-Spec` sections 3 and 11), and the preload does the same.
Under `all_kinds` true its envelope crosses, and under `all_kinds` false only where
`keys` names the kind, `answer_dropped` included. **No election carries a member of its
payload**, paths named for the kind included: a `held` record carries the person's
English, and state takes the world's text only through an action's save or append.
Before the code act the preload carried the envelope as the tee does, but carried the
paths a `keys` entry names. That is the first defect, and 8.2 names its fix for both
kinds. For `turn.path` it is read from the code, `src/project.rs`, which takes one path
for every kind without a floor. It was measured for a `match` (8.2).

### 8.2 A turn's pairs and the actions they fired

**The record.** `match` records one match once, at its end. Its `state` is `no_match`,
`failed`, `stopped` or `acted`. Its members:
- the pass: `side` (`gate_input`, `model_output`, `state_output` or `supervisory`), and
  for a `state_output` pass `answer_of`, the `acted` match whose answer the pass read;
- the pass's text, on the pass's first record alone: `text`, at most 61440 bytes and cut
  past that at the last character boundary within the bound, with `text_bytes` the whole
  length where it was cut. Where an external tool or a named query translates returns,
  `text` is the answer as returned, and `translation` is the STE the lookup read
  (`{"ste": ...}`) or `"untranslated"`, with `translate_ns`, the adapter decode's time;
- the pair's place: `at`, from 0 in its text's queue, and `pair` (`verb`, `noun` and
  `noun_kind`), absent where the text held no pair;
- the chain: `hop`, and `parent`, absent at hop 0;
- the row: `row` as in `withheld`, `action_kind` and `action`, all absent for
  `no_match`;
- a Stopped match's `bound`: `name` (`hop_budget`, `turn_actions`, `turn_bytes`,
  `turn_internal_ms` or `repeat`), `value`, and for `repeat` `earlier`, the match that
  ran the action first;
- a Failed match's `cause`: `timeout`, `digest`, `statement_bound`, `save_refused`,
  `append_refused`, `value_bound` or `unresolved`;
- the time: `started_ns`, and `script_ns` where a script ran.

Every pass writes at least one record, a `no_match` with no `pair` where its text held
none. An `acted` save or append names its `state.write` or `state.append` by
`causal_parent`, and so do the `save_refused` and `append_refused` matches. So the
record ties every landing and every refused landing to its match.

**What `transcript` shows**, under each turn, in landing order:
- each pass: its side, and for an answer the match whose answer it read; the text it
  read, with its whole length where the record cut it; and, for a translated answer,
  the STE the lookup read or that it went untranslated;
- each match: its pair and its place, its row and the row's `action_kind` and `action`,
  its chain's parent and hop, and how it ended, with the bound a Stopped match names,
  its value and the earlier match of a `repeat`, or the cause a Failed match names;
- under an `acted` or refused save or append, the `state.write` or `state.append` its
  `causal_parent` names (8.4 and 8.5);
- each supervisory rule that fired, by its `id`, and the one `no_match` of a pass where
  none fired.

**The lines' shape, as built.** A `turn.path`, `match`, `state.write` or `state.append`
line carries the members this section names for its kind under `record`, each spliced as
the record spelled it, a `null` included, and a member the trace Spec does not write is
ignored. A `turn.started` line carries `source`, `loop` and, from WeaverAgent #819,
`conversation` under `record` where any stands, and no `record` where none does (8.8).
A `match` line carries its envelope's `causal_parent`, and VB-TIME's figure as
`vb_time_ns`, absent where a reading is missing, is not a number, or would leave the
figure below zero. A save or an append that an `acted` match, or a `save_refused` or
`append_refused` match, names by `causal_parent` stands directly under that match, out
of its landing place, carrying `named_by`, the match's sequence, and `landing`, `landed`
or `refused`. A match that ended otherwise moves nothing, and a `causal_parent` that is
not a decimal string names nothing. **The match's `state` and `cause` are read as the
strings they hold, as of 2026-12-24** (this repository's issue #54): each is decoded as
a JSON string before it is matched with `acted`, with `failed`, and with `save_refused`
or `append_refused`, so `"\u0061cted"` is `acted`. Until that date the raw text was
matched, and a match so spelled moved nothing, so its landing was lost with no word. A
`state` or a `cause` that is no string matches none of them, as before, and moves
nothing. The line still shows each member as the record spelled it. An append no match names stands where it landed. A
write no match names is a loop's or an install's, which this section does not show, so a
record holding none of the new kinds reads as before. The next run's `load` shown beside
a `held` with no end carries its own `run` and its `reset`, and its `changes` where it has
them, under `record`, and is shown
only where `--run` names the died run, since without it the record holding two runs
refuses.

**It reports the queue and judges nothing of it.** A pair after a Failed one shows where
it ran. The reading does not check the FIFO order, the budget or the cycle check. Those
are the harness's, under Spec 15 section 10, and a reading that judged them would be a
second implementation of them.

**Time.** VB-TIME's figure for one match is read from the record alone: the envelope's
`monotonic_ns`, less `started_ns`, less `script_ns` and `translate_ns` where they stand
(`weaver-trace-Spec` section 3). For a translated pass's first record `started_ns` is
taken when the pass began, before the adapter's decode, so subtracting `translate_ns`
leaves the non-model time. The reading reports that figure per match, and judges it
against nothing, since VB-TIME is a measured figure, reported. It derives no time from
the wall clock.

**How the rebuild treats it.** `match` crosses as `turn.path` does, by the election and
as an envelope only. **The preload carries no pair for either kind under any election.**
Before the code act it carried the paths a `keys` entry names for them. The code act
carries the envelope by the election and no pair, as the tee does, and leaves every
other kind's election as section 3 says. **Three cases were measured for a `match`**, on
copies of `tests/fixtures/two-loads.ndjson`: a `keys` entry naming `match` with the path
`text` crosses it with that pair, `"pairs":{"text":...}`, which is the defect; under
`all_kinds` with no entry for the kind it crosses with `"pairs":{}`; and a narrow
election not naming it drops it. **For `turn.path` none was measured**: it is read from
the code, which takes the same path for both kinds.

### 8.3 `state.clear`, and the rebuild through an `install-tables` run

**The record.** An `install-tables` run is a `Seeding` run in the tables form
(`weaver-admin-operator-contract` section 8.18). It restores the save point the next
load would seat, and its `load` names that save point as its `lineage`, spelled as a
serving load's. It has no `message.system`. Directly after its `admin.act` records it
authors one turnless `state.clear`, whose payload is `tables`, the tables of
`state-management-spec-15` section 8 the laid schema declares, in their order, as of
WeaverAgent #814. That is one of two forms: the nine, `vocabulary`, `gate_input`,
`state_output`, `model_output`, `supervisory`, `risky_words`, `tools`, `settings` and
`routes`, or `routes` alone where the schema declares none of the eight vocabulary
tables. **Either is followed by `queries` where the schema declares that table**, as
WeaverAgent writes it since 2026-12-28 and this crate reads it since 2026-12-31. Until then a
rebuild and a play-on through such an install were refused. No other form stands: a laid schema declares all eight vocabulary tables or
none, and always `routes`, and `lay-schema` and the member at open refuse any other
(`state-management-spec-15` VB-TABLES). Then it authors one turnless `state.write` per table
entry, in the entries' order, and it opens no turn. Only a tables-form `Seeding` run
authors a `state.clear`. The record tells that run from a prompt-form or state-form
`Seeding` run by its `load`'s `lineage` and by the clear, since the other two name
neither (`weaver-trace-Spec` section 3).

**The rebuild carries the clear whole, under every recorded election, in its landing
place**, with one pair, `tables`. It crosses the tee whole whatever the election
(`weaver-trace-Spec` section 11), because it is a change of state and the store's event
rows must hold it whatever the operator elected, as they hold a write. It is section 3's
`state.write` floor extended to a second kind. **Before the code act the preload dropped
it or emptied it.** An election that does not name `state.clear` dropped it. Under
`all_kinds`, which WeaverAgent's real records elect, it crossed with `"pairs":{}`. Both
cases were measured on copies of the two-load record. That is the second defect. A
diagnostic preload carries no clear, as it carries no `state.write`.

**The rebuild follows the restore the tables-form run made, with no new code.** The
run's `load` names its `lineage`, and section 4's chain follows a `load`'s `lineage` as
it follows a serving load's. So a rebuild through the run sends the restored save
point's holdings, then the run's `state.clear` and its writes, and keeps every other
event and entry and the prompt, as the install does (`weaver-state-Spec` section 3).

**The clear empties no table in a rebuild.** A rebuild reproduces the event and field
rows, and no declared table's rows in this act (`weaver-state-Spec` section 3), and the
cleared tables are declared tables. A preload brings the state member no schema, so the member
drops the clear's line whole, its event row too (`weaver-state-Spec` section 4). The run's
writes land their rows, and no table stands to be emptied. This is the one
exception to section 4's claim that a rebuild lands what a restore to the same position
holds: a restore holds the cleared tables' rows, and a rebuild does not. The exception is
the same wherever a declared table's rows would land, and 8.5 meets it again.

**The run's own writes stay its own.** The rebuild keeps each event's run and sequence
as recorded (section 4), so the member can tell the run's writes from the restored
writes of the earlier laying, which often carry the same keys and values. In event and
field rows a second write of a key lands beside the first, as a loop's does. A restore
after the install holds both too, since the install keeps every event, so the rebuild
and the restore agree there. The harness's read-back tells them apart the same way
(section 8.18 there).

**A cut never falls inside the run.** A `Seeding` run opens no turn, and section 4's
cut is a turn's close, so no position lies between the clear and the run's last write.
This agrees with the harness, which takes no save point there. **A tables-form run whose
load the member refused publishes no save point.** No `load` then names it, and it
lands nothing, as section 4's refused seed lands nothing.

**What it refuses**, before any opener, naming the run and the sequence, since the
record of a tables-form install cannot hold any of these (`weaver-trace-Spec` sections 3
and 5):
- a `state.clear` in a turn;
- a second `state.clear` in one run;
- a `state.clear` that does not stand directly after its run's `load` and `admin.act`
  records, so one after a `message.system`, a `state.write` or any other record of its
  run is refused;
- a `state.clear` whose run's `load` names no `lineage`. A tables-form install always
  restores one, since `install-tables` refuses `NoSavePoint` where none stands (section
  8.18 there, step 4);
- a `state.clear` in a run that opens a turn;
- a `state.clear` whose `tables` is neither the nine above in that order nor `routes`
  alone, each with `queries` last or not at all, or whose payload is not an object holding `tables` as a list of strings. The
  eight of WeaverAgent #810's text are refused, as the recorder refuses them, and no
  harness wrote them.

**Which of the two forms a clear names is not judged here.** The record does not say
which the schema declares: the run's `load` names the schema's `sha256`, `version` and
`origin` only (`weaver-state-Spec` section 3), not its tables. So this check is the
recorder's, on the record alone (`weaver-trace-Spec` section 5), and the member judges
the clear against its schema, refusing a clear that names other than the schema
declares.

A clear carried whole from a run that is not a tables-form install would empty its
tables wherever the member stands them, so each of these is refused, not carried. **A
clear on the chain is judged against its whole run in the selected record**, not against
the chain alone: a later load's `lineage` bounds the run at its save point, and a turn
or a second clear past that bound still shows the run is no tables-form install.

### 8.4 The origin of what a state record holds

**The record.** A `state.write` names the origin of what it holds as `origin` in its
payload, spelled `operator`, `external`, `model`, `loop`, `tool` or `runtime`, and a
derived item or a copy names its sources as `derived_from`, a list of `run` and
`sequence` (`weaver-trace-Spec` section 3, on Spec 15 VB-ORIGIN). Every `state.write`
the harness authors from Spec 15's code act on carries `origin`, and an install's
turnless write carries `operator`. `derived_from` is absent on an original. Both are
absent on every record written before that act, and the absence means only that the
origin was not recorded. `state.append` carries both by the same rule. At the
foundation cutover the envelope carries `origin` too, and the payload's stays beside it.

**The rebuild carries both as the tee carries them, and today's preload already does.**
They cross the tee as the write's other members do, one pair each (`weaver-trace-Spec`
section 11), and section 3's floor carries every top-level member of a `state.write`'s
payload. Measured on a copy of the two-load record, a write with `"origin":"loop"`
crosses as `"pairs":{"key":"k","origin":"loop","value":"v"}` under `all_kinds` and
under an election naming no kind. The member keeps both with the write's event row, so a
save point holds them (`weaver-state-Spec` section 4). **The origin is never inferred**,
not from the content, the kind or the run's binding. That is the perturbation
TRACE-ENVELOPE names for itself. **A write the record wrote without an origin crosses
without one.** It is never given a default. A reader that needs an origin for such a
write takes the least trusted, `external` (`weaver-trace-Spec` section 3), but the
rebuild needs none, and it lands the write as recorded. Whether the preload's envelope
carries the envelope's `origin` after the cutover is that act's, since the payload's
crosses either way.

**What `transcript` shows.** Each save or append under the match that made it, with its
key or table, its `origin` and its `derived_from` as written, and no origin where the
record wrote none.

**It refuses nothing on the origin.** A loop's write and an action's save may stand in
one run, and a record written before the member existed carries it on none and reads
as before.

### 8.5 An append to a declared table

**The record.** An action row's append lands a row in one of the agent's declared tables
through a named append (Spec 15, VB-APPEND). The harness authors `state.append` before
it asks the member to run the append, so the record holds every append asked, a refused
one included. It is turned, and its payload is `table`, `append`, `values` (one object
of column to value, at most 61440 bytes spelled), `origin`, and `derived_from`, absent
where it is empty. An `acted` match names a landed append by `causal_parent`, and an
`append_refused` match names a refused one the same way. An append with neither was
asked by a worker that died before its match ended.

**The rebuild carries it whole, under every recorded election, in its landing place**,
one pair per top-level payload member, as the tee does (`weaver-trace-Spec` section 11),
so the store's event rows hold it. **Before the code act the preload dropped it or
emptied it**, as it did a clear. That is the third defect. It was not measured for an
append: it is read from the code, `src/project.rs`, which takes the clear's path for
every kind without a floor. **The rebuild stands no declared table's row from it, and
as of WeaverAgent #953 (merged 2026-12-29) lands no event row of it either**: a preload
brings the state member no schema, so the member drops the line whole (8.9). A rebuild reproduces no declared table's rows in this act
(`weaver-state-Spec` section 3), so a restore to a position after an append holds the
appended row and a rebuild to that position does not. That is 8.3's exception again, met
by every append, a loop's too (8.9). When WeaverAgent writes the rebuild of a declared table from these
records, in `weaver-state-Spec` section 3, it reads each `state.append` the record
holds, and the preload has already carried it.

**What `transcript` shows.** The append under its match: the table, the named append,
the origin and `derived_from`, the values as the record spelled them, and whether it
landed or was refused, by the match that names it. An append no match names is shown
as it stands.

**It refuses nothing on an append**, since the record ties each append to its end, and
an append with no end is the record of a worker that died.

### 8.6 What WeaverAgent answered

Each question was carried to WeaverAgent by the planning seat on 2026-12-16 and answered
by WeaverAgent #810, merged the same day. The verdict on each is conforms: the merged
text answers it, and this section was revised to the answer.
- **OPEN-S15-1. The kinds of the turn's path.** One kind, `turn.path`, tagged by
  `state`, turned but for `answer_dropped`, which records a late answer an unload
  dropped. Between a `held` and its end only a `fault` may stand (8.1).
- **OPEN-S15-2. Whether the turn's path crosses into state.** By the election, as an
  envelope only, `match` too. No election carries a payload member (8.1, 8.2).
- **OPEN-S15-3. The members of a match's record.** Written in full, with the pass's
  text once per pass, and a monotonic `started_ns` from which VB-TIME's figure is read
  (8.2).
- **OPEN-S15-4. The tables-form `load`'s lineage.** It names the save point it restored
  as `lineage`, spelled as a serving load's, and `weaver-state-Spec` section 3's rebuild
  follows it, so a chain through a tables-form run is rebuilt along it (8.3).
- **OPEN-S15-5. The `state.clear` payload.** `tables`, the eight in a fixed order, and
  the member refuses any other. WeaverAgent #814 then made it the tables the schema
  declares: the nine, or `routes` alone (8.3). The tables form is told by its `load`'s `lineage` and
  by the clear (8.3).
- **OPEN-S15-6. The origin on the tee's copy.** It rides the payload until the cutover,
  as `origin` with `derived_from`, crosses as the write's other members do, and is kept
  with the event row (8.4).
- **OPEN-S15-7. An append on the record, and in the store.** `state.append`, crossing
  whole. The rebuild of a declared table from the record is written in
  `weaver-state-Spec` section 3 when it lands. A chain holding an append is rebuilt,
  and neither the append's event row nor a declared table's row lands from it (8.5).
- **OPEN-S15-8. An append's refusal.** The `append_refused` match names the append by
  `causal_parent`, as an `acted` match names a landed one (8.2, 8.5).

Two findings of this seat's review of WeaverAgent #810 were also met before it merged: a
replay sets aside `match`'s `translate_ns` with the other clock values
(`weaver-coordinator-loop-contract` section 6, step 1), and VB-TIME's figure subtracts
`translate_ns`, with `started_ns` taken before the adapter's decode.

### 8.7 What the code act here must catch

Each claim above is held by a perturbation in the code act that writes it, in
`tests/driver.rs` and `tests/transcript.rs`. Each test fails on the main of that day and
passes on the act's branch, but those this list names as guards:
- `transcript` writes a line for each `turn.path` record, and the pass, match and
  landing lines of 8.2. Removing a line fails it.
- An end with no `held`, a second end, or any record but a `fault` between a `held` and
  its end is read rather than refused, and that fails. An `answer_dropped` counted as an
  end fails.
- VB-TIME's figure is read from the record. Leaving out `translate_ns` or `script_ns`
  where it stands, or reading the wall clock, fails.
- A `turn.path` and a `match` cross by the election as envelopes only. Carrying a path a
  `keys` entry names for either fails.
- A `state.clear` and a `state.append` cross whole under an election naming no kind and
  under `all_kinds`. Removing either floor fails.
- A chain through a tables-form run lands its restored save point's holdings, then the
  clear and the run's writes. Dropping the restored holdings fails. It is a guard that
  passes on main, since 8.3 needs no new code.
- A clear in a turn, a second clear, a clear not directly after its run's `load` and
  `admin.act` records, a clear whose run's `load` names no `lineage`, a clear in a run
  that opens a turn, or a clear whose `tables` is neither the nine in order nor `routes`
  alone is carried rather than refused, and that fails. Accepting #810's eight, or
  refusing `routes` alone, fails.
- A `turn.started` line shows `source` and `loop`, and a start naming neither carries no
  `record`. Dropping either member, or giving every start a `record`, fails.
- An `untranslated` line shows its `tag`, and `in_a_row` is no longer named. Dropping
  `tag`, or naming `in_a_row` again, fails.
- A `held` by a `hold` ask, with no English or STE, is shown and its hold is enforced. The
  ask's `loop.ask` after the end reads clean, and inside a hold with no end it is
  refused. Letting a `loop.ask` stand in a hold fails.
- A close `Stopped { reason: held }` is shown as the record spelled it. It is a guard
  that passes on main, since the transcript parses no close.
- A `state.write`'s `origin` and `derived_from` cross as the record spells them.
  Dropping them, defaulting the origin, or inferring it from the content fails. It is a
  guard that passes on main, since 8.4 needs no new code.
- A `state`, a `cause` and a `prior_run` are read as the strings they hold, as of
  2026-12-24. Matching the raw text of a match's `state` or `cause`, of a `turn.path`'s
  `state`, or of the `prior_run` fails, and so does reading a member that is no string
  by its text.

**Four cases are unruled, and the code act leaves them as they read.** The trace Spec's
recorder refuses each before the line takes a sequence, so no record should hold one,
but this section names no refusal for it:
- a `held` with no turn. It is shown, and opens no hold, so the hold's refusals do not
  reach the records after it;
- an `admin.act` standing before its run's `load`. The clear's check reads it as
  standing before the clear and refuses nothing for it;
- a `state.clear` with no `admin.act` before it in its run, directly after its `load`.
  It is carried;
- two `state.write` or `state.append` records sharing a sequence in one run. The
  transcript ties a match's `causal_parent` to the later of them, and leaves out every
  write that no match names, a line that stands twice among them (#176, 2027-01-01).

```graph
node: analysis-spec-15-records-are-read
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-spec-15-records-are-read
```

### 8.8 A turn's keys and a channel's conversation (WeaverAgent #819)

**The record.** WeaverAgent #819 (s110), merged with #815 on 2026-12-16, adds two
facts to the serving trace (`weaver-trace-Spec` sections 3 and 11, `weaver-state-Spec`
section 3, `weaver-admin-operator-contract` section 8.19):
- `turn.started` carries `conversation` beside `source` and `loop`: the one that the request's
  line names, as of 2026-12-29, else the channel's current one when the turn starts, `null`
  where none is set and on Loop 0's own turn. **No build writes the channel's setting or `null`
  yet**, as read on 2026-12-31. Absent and `null` are two values. **Its presence is the marker**: a
  `turn.started` that carries it was written once the store's `turn` table stood.
- `conversation.set`, the thirty-fifth kind, is a channel's current conversation as the
  operator set it: `channel`, the matched route's `position`; `conversation`, or `null`
  where the operator cleared it; and `uid`. No build writes it yet, as read on 2026-12-31. It is
  turnless, `subsystem` `admin`, and the harness is to author it: one per channel with a conversation at each serving run's opening,
  directly after the `admin.act` records, and one at each change a serving worker takes.
  A `Seeding` run serves no turn and authors none, so 8.3's check of a tables-form run,
  which admits only its `load` and `admin.act` records before its `state.clear`, is
  unchanged.

**The store's `turn` table is a store table**, one row per turn, keyed by run and turn,
holding `channel` (`source.route`), `dialer` (`source.dialer`), `conversation` and
`loop`. The member lands a row with each `turn.started` that carries `conversation`, in
the event row's transaction, and none for one without it. The row rebuilds from the
record alone. So **section 4's claim stands with no new exception**: a rebuild lands
the `turn` rows a restore to the same position holds, as long as the preload carries
the members the rows are built from. The current conversation of a channel is admin's
setting, not a store row, and is on the record as `conversation.set`.

**What the preload carries**, in an ordinary reconstruction, mirroring the tee's
floor:
- **a `conversation.set` crosses whole under every election**, one pair per payload
  member, as `state.write` does;
- **a `turn.started` holding any of `source`, `loop` and `conversation`, a `null`
  included, crosses under every election**, with those of the three it holds as pairs,
  and any pair the election names beside them. A `null` crosses as `null`, and an
  absent member crosses absent, so the member's reader keeps the two apart;
- **a `turn.started` holding none of the three crosses by the election alone**, as
  before.

This is the floor B3's tee builds (WeaverAgent #826, merged to WeaverAgent's act
branch on 2026-12-17): `distill` keys a start on any of the three and carries them
"wherever they stand", and `weaver-trace-Spec` section 11 says the same. Until
2026-12-17 this crate keyed on `conversation` alone. That reading was accepted on
2026-12-16, when no tee was built. It is revised by the planning seat's word of
2026-12-17, because the projection rebuilds what the tee carried, and the tee carries
a start holding `source` or `loop` without `conversation`. No record holding any of
the three was written without that floor. WeaverAgent #814 changed documents only. On
WeaverAgent's main at `5c0820f9` (2026-12-17) the record's `TurnStarted` holds
`request` alone. #826 adds the three members to the type and the floor to the tee in
one change, and no harness authors them until WeaverAgent's D1 to D5.
`conversation` stays the marker of `weaver-state-Spec` section 3, which decides only
whether a `turn` row lands: a start with `source` and `loop` and no `conversation`
crosses with its two pairs and lands no row.

A diagnostic preload is unchanged: it keeps its own election, and the replay reads no
`turn` row. **This crate lands no `turn` row itself.** The member builds the rows from
the preloaded `turn.started` pairs.

**What `transcript` shows.** A `turn.started` line carries `conversation` under
`record` beside `source` and `loop`, a `null` included. A `conversation.set` is a line
of its own at its run's level, carrying `channel`, `conversation` and `uid`, a `null`
included. **A turnless `conversation.set` may stand between a `held` and its end**,
and 8.1's rule reads it clean. One that names a turn is refused there, since the kind is
turnless. `weaver-admin-coordinator-contract` section 3 has the harness author one when it
takes a change "at rest or a turn in flight", and a held turn is in flight. It is the
channel's record, not the held turn's own, so "the turn authors nothing of its own"
stands. **The question is settled by WeaverAgent #822** (2026-12-16): its
`weaver-trace-Spec` section 3 names three run-level records that may stand inside a
hold, the third "`conversation.set` where admin's `set-conversation` reaches the worker
during the hold", which "is turnless and carries no turn". This crate's rule is that
list. Before #822 the section named only the two `fault` records, and the two
WeaverAgent texts disagreed.

**Measured on 2026-12-17: the rebuild's `turn` rows.** WeaverAgent's B9 (#827, merged
to its act branch at `8fe62b99`) lands one `turn` row per `turn.started` that carries
`conversation`. Its `weaver-state-Spec` section 3 says the row rebuilds from the record
for the keys `run` and `turn` and the values `channel`, `dialer`, `conversation` and
`loop`, and not `event_id`, the store's own row number. The measurement asks whether
this crate's preload stream, carried to WeaverAgent's real preload door, lands the same
rows.

- **The records.** WeaverAgent's own recorder at `8fe62b99` wrote three records,
  differing only in the `load`'s `tee` election: naming no kind, naming
  `turn.started` with `request`, and `all_kinds`. They stand in `tests/fixtures` as
  `turn-keys-none.ndjson`, `turn-keys-request.ndjson` and `turn-keys-all.ndjson`, held
  by their sha256. No harness authors the three members yet (WeaverAgent's D1 and
  D4b do), so no served record exists. Each record holds a turnless
  `conversation.set`, then four starts:
  - `t-1`, keyed on channel 2 with conversation `"billing"`;
  - `t-2`, on channel 0 with `null`;
  - `t-3`, Loop 0's own turn, with `conversation` `null` alone;
  - `t-4`, an older start holding none of the three. It is artificial in a run whose
    other starts carry the members, and stands only to test the marker.
- **The instrument.** It links WeaverAgent at `8fe62b99`, so it stands outside this
  repository, whose manifest test refuses any `weaver-*` dependency. It starts
  WeaverAgent's member as WeaverAgent's own preload-door instrument does, in a user
  namespace, and reads each member's rows from a save point it answers with. For each
  record it compares four sets of `turn` rows:
  - E, read from the record's `turn.started` payloads by section 3's rule;
  - L, a serving member fed every line through WeaverAgent's tee;
  - R, a member handed L's save point at its spawn;
  - B, a diagnostic member whose preload door received this crate's
    `preload <record> -` stream, byte for byte.
- **The result: E, L, R and B are equal for all three records.** Each has three rows:
  - `t-1`: channel 2, dialer 1000, conversation `"billing"`, loop `"gate"`;
  - `t-2`: channel 0, dialer 1001, conversation null, loop `"gate"`;
  - `t-3`: every value null.

  `t-4` lands no row. The event rows with their pairs are equal too, in L, R and B: 5,
  6 and 12 events. The door admitted the stream and sealed it. This was the first time
  this crate's stream met the real door since 2026-10-04, when WeaverAgent's
  instrument stopped driving this binary.
- **The instrument can fail.** Two altered streams each made B differ: one with
  `t-1`'s conversation altered, one with `t-2`'s `conversation` pair dropped.
- **What CI holds.** `the_measured_turn_records_preload_as_measured` in
  `tests/driver.rs` holds this crate's half. The preload of each fixture carries the
  keyed starts with exactly their members as pairs, and `t-4` by the election alone.
  Its whole stream's sha256 is the stream's the door landed, so a change that moves it
  means the measurement is run again.
- **The limits.** The measurement is against WeaverAgent's act branch, not its `main`,
  and against records its recorder wrote, not a served run. It is to be repeated
  through a served run once D1 and D4b land.

**What the code act holds**, each by a perturbation in `tests/driver.rs` and
`tests/transcript.rs`, failing on the main of 2026-12-16 and passing on the act's
branch:
- A `conversation.set` crosses whole under an election naming no kind. Removing it from
  the whole-line rule fails.
- A `turn.started` holding any of the three crosses with them under an election
  naming no kind and under `all_kinds`, and with an elected pair beside them under one
  naming a path. A start holding some of them crosses with those alone, never with a
  `null` for the others: `conversation` alone, `source` and `loop`, `source` alone and
  `loop` alone are each tested. Dropping the floor, keying on any one member alone,
  keying outside an ordinary reconstruction, or leaving `conversation` out of its
  pairs, fails. The cases of a start with no `conversation` were added on 2026-12-17
  and failed against the rule keyed on `conversation` alone.
- A `turn.started` holding none of the three crosses by the election alone. Taking
  every `turn.started` by the floor fails.
- The transcript shows a `conversation.set` line and a start's `conversation`, a
  `null` included. Dropping the line, or any of its members, fails.
- A turnless `conversation.set` inside a hold reads clean, one naming a turn is
  refused, and another turn's start after it is still refused. Refusing the turnless
  one there, or admitting one that names a turn, fails.

```graph
node: analysis-turn-keys-cross
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-turn-keys-cross
```

### 8.9 A loop's change of a row (WeaverAgent #953)

**A loop adds, changes or removes one row of the agent's declared tables** by the ask
`change_state`, as of WeaverAgent #953 (`weaver-trace-Spec` section 3 and
`weaver-coordinator-loop-contract` section 2.2). An add is recorded as a `state.append`, the
first that is written. The other two have a kind each, `state.change` and
`state.remove`, with one payload: `table`, `write`, the prepared write's name, `values`,
`before`, which is the whole old row, `origin`, and `derived_from`.

**The record stands before the change is made, so it is no proof that a row changed.**
The `loop.ask` that follows says what came of it. It names the record under `written`, by
`run` and `sequence`, the sequence a number where an envelope's is a string. **It has no
`landed` there**, which only a `read`'s ask has. Its value is `{"landed": true}`,
`{"refused": R}`, or `null` where it is not known. An ask that was refused before
anything was recorded has no `written`. `src/changes.rs` pairs the two, and each reader
that says what came of a change asks there: `landing` is `landed`, `refused` with the
word under `refused`, or `unknown`. It is absent where no ask of the run says it, as
where the worker died between the two.

- **`transcript`** shows each of the three where it landed, its members under `record`
  and `landing` beside them. The ask is no line. An append that a match names is shown as
  in 8.2.
- **`chat`** gives each as a step with its members and `landing`, and the ask as a step
  with `written`. **The page says in words what was added, what changed from what to what,
  or what was removed**, and where it was refused that nothing was changed. The new row is
  the old one with `values` laid over it. An ask that left no record is said too.
- **An ordinary `preload` carries the two kinds whole under every recorded election**, one
  pair per member, as the tee does (`weaver-trace-Spec` section 11). Until this date an
  election that did not name them dropped them, and `all_kinds` carried them empty.

**What a rebuild holds of them: nothing yet, and it says nothing of it.** The state
member runs a change only under a laid schema, and the preload's opener carries none, so
it drops each of the three lines whole, its event row too (`weaver-state-Spec` sections 3
and 4). So the rows a loop added, changed or removed are not in a state rebuilt from the
record. A restore of a save point does hold them. The lines cross all the same, whole, for
the rebuild that WeaverAgent has still to write.

**What a replay of such a turn holds: all that the model was shown.** A diagnostic
preload carries none of the three, and of the ask its envelope and its `ask` alone. A replay feeds each decode its recorded
request and token numbers, and reads no table, so a change before a decode, in the same
turn or an earlier one, alters nothing of it. The loop is not run, so **the change is not
made again and is not checked**: a certified replay says nothing of it. A turn that asked
the model for nothing has nothing to replay, and `replay-plan` refuses it as it does any
such turn. A loop may ask for a change and a decode in one turn, and that turn is
replayed.

```graph
node: analysis-a-change-is-told-with-what-came-of-it
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-change-is-told-with-what-came-of-it
```

## 9. The bar judge

**`bar` judges a harness run's benchmark replies against its pass bar, as of
2026-12-23**, on the operator's approval of that date, so the verdict comes out with the
scoring rather than after it. It is part of the scoring step and runs wherever the
scoring runs. It reads no trace, and none of the earlier sections' rules binds it: its
inputs are the replies a run's driver wrote, a scorer's results and the driver's error
files, and its verdict is the bar of the operator's approval of 2026-12-22.

**The run it judges.** A run is one or more configurations, each a benchmark at a cap
on the tokens of a reply. Every task runs twice, once in each pass, on a different card
each time: each card runs half the tasks in pass 1, and the halves swap in pass 2. The
baseline is an earlier run, `s121`, whose replies were scored by the same scorer as
ours, WeaverTrain's.

**The bar's items, as approved on 2026-12-22**, by which a verdict names a failure:
1. the pass rate, paired per configuration, by an exact McNemar test on the flips,
   holding at p >= 0.05;
2. every flip listed, both ways, with the task, both replies and both statuses;
3. our own determinism, a hard bar: pass 2, on swapped cards, gives the replies of
   pass 1 for every task;
4. no new failure kind: no `refused`, `stopped` or `ended` answer, no crash, every turn
   closed, and no turn past the driver's bound;
5. every cut at the cap that `s121` did not make, listed as a flip is;
6. recorded, not judged: the rate per card and the replies byte-identical to `s121`'s.

**The manifest names every input**, as one JSON object with `configurations`, each
holding:
- `name` and `cap`;
- `tasks`, optional: the count each pass must hold;
- `replies`: pass 1's file and pass 2's;
- `scored`: our scored results for pass 1 and for pass 2, both of which are scored;
- `baseline_scored`: `s121`'s scored results;
- `baseline_replies`, optional: `s121`'s replies, shown beside ours and compared with
  them;
- `baseline_tokens_per_second`, optional: `s121`'s rate, a fixed reference recorded
  beside ours (21.2, its decode median, for configuration 1);
- `sends`, optional: each send of the driver, by `name`, with its `exit`, as the
  runbook reads it from the unit's state, and its `.err` file.

A path that is not absolute stands beside the manifest. Each file is opened read-only,
and the judge writes nothing but its JSON. It refuses a manifest with no configuration,
two of one name, or a member it does not know. It refuses a file it cannot read, a line
that is no JSON object or names no `task_id`, a scored line with no `status`, and a task
standing twice in one file.
Each refusal names the file and the line.

**Two more refuse as of 2026-12-31**, both as `compare-cells` refuses them (section 11):
- **a scored file with no line**, ours or `s121`'s, which is what a scoring step that did
  not run leaves. Until that date three such files made every task an excluded one, and
  the bar held over nothing;
- **a `task_id` that is no string.** Until that date it was read by its spelling, so a
  `null` was paired with a task named `"null"`.

**A reply** is one JSON line per task per pass, as the bare baseline's driver writes it
(WeaverAgent `tools/bare-baseline/drive.py` at `daa11927`): `answer`, `budget`, `card`,
`config`, `content`, `failed`, `gate`, `prompt_sha256`, `reason`, `stop_type`,
`task_id`, `thinking_chars`, `truncated` and `wall_seconds`. `reason` is `null`,
`"empty"`, `"stop_limit"`, `"stop_capacity"` or `"gate_<kind>"`, the last for a close
that is not answered. `gate` is the close's members without its text.

**A scored line** is one JSON object per task, as WeaverTrain's scorer writes it, with
no line for a task it excludes: `task_id`, `status`, `rule`, `mode`, `code_sha256`,
`reply_reason`, `returncode`, `seconds`, `stdout_tail` and `stderr_tail`, and for
HumanEval+ `base_status` and four more `base_` members. `status` is `pass`, `fail`,
`error:NAME`, `timeout`, `killed:SIGNAL`, `exit:CODE` or `no_reply`. **A task passes
where `status` is `"pass"`**, the benchmark's own test. `base_status`, HumanEval+'s base
tests alone, is recorded and not judged. `reply_reason` `"stop_limit"` is a reply cut at
the cap. `tests/fixtures/s121-config1-scores.jsonl` is a real one: `s121`'s
configuration 1, pass 1.

**Two readings are provisional**, each one function in `src/bar.rs`:
- **`s121`'s reply** is read in the shape of ours, its `answer` alone used.
- **The rate's token count** is a number at `gate.output_tokens`. A close carries no
  token count today (`weaver-gate-world-contract` section 3), so the rate is not
  recorded until one is there.

**What it reports, per configuration:**
1. **Ours against `s121`, per pass.** Each task's status beside `s121`'s, and the exact
   McNemar test on the discordant pairs: `lost`, the tasks `s121` passed and we failed,
   and `gained`, the reverse. The two counts and p are printed. A pass holds at
   p >= 0.05. Where both sides carry `base_status`, the same test over it is printed on
   a second line, recorded and not judged.
2. **Every flip, both ways**, with the task, both statuses and both replies, `s121`'s
   where its replies are named.
3. **Pass 1 against pass 2, per task**, on `answer`, `reason`, `stop_type`, `truncated`
   and `failed`, member by member. A whole line is never compared, since `card` and
   `wall_seconds` differ by design. Every difference is named. The tasks that ran on
   the same card in both passes are counted, and named.
4. **Every task cut at the cap where `s121`'s was not**, read from the scorer's
   `reply_reason` on both sides, listed as a flip is: both replies and both statuses,
   since a cut that passes on both sides is no flip.
5. **Bar item 4: every close not answered**, a reply whose `reason` is `gate_<kind>`,
   `gate_ended` and `gate_unreadable` among them, and **every send's exit of 1, 3 or
   4**: the gate unanswered or its answer unreadable, a turn overdue past the driver's
   bound, and the agent stopped or refused. The driver writes no reply for a `stopped` or
   `refused` close: it exits 4, and the task has no reply in that pass. An `ended` close
   is written as `reason` `gate_ended`. So each answer item 4 names fails the bar by
   these, and no other member of a reply carries one. **Named, not judged:** any other
   exit but 0, named as not one the bar names, and every `.err` file not empty, listed
   whole.
6. **Recorded, not judged:** the tasks the scorer excluded; each card's rate, the median
   over its replies of tokens over wall seconds, beside `s121`'s; how many replies of
   each pass are byte-identical to `s121`'s, where its replies are named; and how many
   tasks the scorer ran identical code for, by `code_sha256`.

**A task the scorer excluded** is in no scored file, ours or `s121`'s. It is counted
and not judged: `s121`'s replies are not read for it, and a task they alone hold is no
task of ours. It is missing only where one of our passes holds it and the other does
not, since that is a turn that did not close whether or not it was scored. **A task
missing** is one that some input holds and another lacks, among the rest, named with
the input that lacks it. A pass holding other than `tasks` tasks is named apart, so a
reply absent is counted once as a task missing and the count is its own failure.

**The bar fails in a configuration**, on the Planner's reading of the approved bar's own
text of 2026-12-23, wherever:
- a pass's p is below 0.05 (item 1);
- a task is missing from the scores, ours or `s121`'s (item 1, since it cannot be
  paired), or from `s121`'s replies where they are named (item 2);
- pass 1 and pass 2 differ on a task, or a task ran on the same card twice (item 3);
- a task has no reply in a pass, or a pass holds other than `tasks` tasks, a close is
  not answered, or a send exited 1, 3 or 4 (item 4).

The verdict line names each failure with the item it breaks. **The test is two-sided**,
as the bar states it: the bar judges behaviour against `s121`, not improvement, so a pass
that gains significantly fails as one that loses does. A card a reply does not name,
`null` included, is no card a task ran on twice. **A flip, a cut, an exit the bar does
not name and an `.err` file not empty do not fail it**: a flip is weighed by the test,
and the rest are named in the verdict line, to be read. **The run holds where every
configuration holds.**

**The exact McNemar p** is twice the lower binomial tail at the smaller of the two
counts, n being their sum and each pair falling either way with probability one half:
p = min(1, 2 * P(X <= min(lost, gained))), X ~ Bin(n, 1/2), and p = 1 where n = 0. The
tail is summed in log space, so 1,116 pairs neither underflow nor lose their small
terms. **Its base-10 logarithm stands beside it, `log10_p`**, in the text and in the
JSON, as of 2026-12-26: a p below the least number an f64 holds is written `0.0`, and
the logarithm, taken from the same sum, still says its size (section 11). The bar is
judged by the p alone.

**The output.** The text goes to standard output: a block per configuration, then one
verdict line per configuration, then the run's. The same judgement goes as JSON to the
path `--json` names, which is refused where it names a file the manifest reads: by its
path, by the path resolved, or by its device and inode, so a hard link to an input is
refused too. The
status is 0 where the bar holds, 1 where it fails and 2 where the verb refuses, so a
scoring step tells a failed bar from an input it could not read.

## 10. The failure sort

**`failures` sorts a scored run's failed tasks by how each failed, as of 2026-12-24**,
on the operator's purpose of that date: to part a wrong library call from wrong logic,
so that an arm which looks a library's documents up can later be scored against the
sort. It reads no trace, and none of the earlier sections' rules binds it. Its input is
the failure text the scoring side writes, and it scores nothing and judges nothing:
the verdicts are the scorer's (section 9), and this reading says only how each failed
task failed.

**The rules are a closed table, written here before the code.** A rule reads the
status, the exception's type, the first line of its message by fixed forms, the frame
it was raised in, and whether the answer stood on the stack. No rule names a task, a
benchmark or a library, and none is fitted to one task's text. Every task gets one
class and the row that gave it, by the row's name, under each of two combining orders
(below). Where the text does not decide, the
class is `unsorted` and the row says why: an unsorted share that is honest is worth
more than a class that is guessed.

**The six classes:**
- `wrong-library-call`: the answer called a library by a name the library does not
  hold or a signature it does not take. The standard library is a library.
- `wrong-logic`: the answer ran and gave or did the wrong thing: a check failed, a
  value was wrong, or its own code refused.
- `malformed`: there was nothing to run.
- `environment`: the world the test built refused: the operating system, or a test's
  double that the answer met where the real thing was wanted.
- `limit`: a limit of the run was reached.
- `unsorted`: none of the above is shown.

**A failure text** is one JSON line per task that did not pass, written by a second run
of each scored reply, apart from the scoring, that keeps the text of each failure. The
reading takes:
- `task_id`;
- `status`, in the scorer's spelling (section 9);
- `tracebacks`, a list, each with its `text` and `cut_bytes`, the bytes cut from the
  text where it was longer than the run kept;
- `reply_reason`, where it is a string, carried to the answer and never read by a row.

Every other member is passed over: `stdout`, `stderr`, `returncode`, `seconds`,
`traceback_file_bytes`, a traceback's `where` and `bytes`, and `base`. **`base` is not
sorted.** It is HumanEval+'s base tests alone, a second result for the same answer,
which section 9 records and does not judge. A task fails by `status`, the benchmark's
own tests, and that failure is the one sorted. A traceback's `where` is not read
either, since its frames say what it says.

**It refuses**, naming the file and the line: a file it cannot read or that is not
UTF-8, a line that is no JSON object, a line with no `task_id` or with one that is
neither a string nor a number, a `task_id` that is a number and no whole number of 64
bits (from -9223372036854775808 to 18446744073709551615), since any other number is
read as a float and would be written back as another task's name, a task standing
twice, a `status` that is absent or no string, a `status` the table has no row for, `pass` among them, `tracebacks` absent
or no list, and a traceback that is no object or lacks a `text` that is a string or a
`cut_bytes` that is a count. A line is no JSON where any member's text holds half of
a surrogate pair by itself, in `stdout` as in a traceback, so one such text refuses
the whole file: the file is sorted whole or not at all. An empty line is passed over.
A file holding no task answers its counts alone.

**A traceback's grammar** is Python's own. The text is read line by line. It is one
or more blocks. A block is:
1. the line `Traceback (most recent call last):`;
2. its frames, outermost first. A frame is a line `  File "<path>", line <n>, in
   <function>`, or the same with no `, in <function>`, which is how a syntax error
   names its place. The path ends at the last `", line ` of the line. Each line after
   it that begins with four spaces is that frame's: the first is its source line and
   the rest are passed over. A line that begins `  [Previous line repeated ` is passed
   over;
3. the exception line, the first line that is neither: `<type>` alone, or `<type>:
   <message>`, cut at its first `: `. The type is a dotted name, each part an
   identifier of the language in any script, or `<locals>` after the first part,
   which is how Python names a class defined inside a function;
4. the rest of its message, passed over. Only the exception line's part is read.

**The text's first block may open with its exception line**, with no header and no
frames: Python prints so a cause that was built and never raised (`raise X from
KeyError(...)`), and a worker's exception carried from another process. The last
block is the exception that ended the test and has its header: a text that is one
block with no header is not in the grammar.

A block ends at the text's end, or where the next four lines are an empty line, one of
Python's two chain lines (`During handling of the above exception, another exception
occurred:` and `The above exception was the direct cause of the following
exception:`), an empty line, and the header. So a block with no header that stands
after another is passed over as lines of the message before it: it holds no frame
and no row reads it.

**A message can hold a traceback of its own.** An answer that raises with a formatted
traceback in its message, or with a child process's standard error, writes the header
line, and maybe a chain line between empty lines, inside one block's message. No mark
in the text parts that from a real chain. So where a block's message has held the
header line, in its first line or after, and a block's end as above follows in the
same message, the text is not in the grammar. Where no such end follows, the message
is passed over as any other and the block is read. One form is told and passed over
whole: the lines between a line of three double quotes and the next such line, which
is how the standard library writes a worker's traceback into a message. A text that
ends before the next such line is not in the grammar: the one line was a message's
own, and what was passed over after it may have been the blocks of the failure.

**A text that is not in this grammar is not guessed at**: it sorts `unsorted` by
`traceback-unread`. An exception group, which Python prints with its own marks at the
margin, is not in it. A text with `cut_bytes` above 0 sorts `unsorted` by
`traceback-cut` and is not parsed, since a cut can take the exception line or the
frames between.

**A frame is one of four kinds**, by its path and its function:
- `runner`: a path that begins `WORK/`, or `<call>`, the scorer's own program and the
  call it compiles;
- `test` or `answer`: the path `solution.py`, the one file that holds the answer and
  then the tests. In this order:
  1. a frame with no function, or the function `<module>`, is the answer's. The
     tests' own module level is the benchmark's and loads under a right answer;
  2. a function that begins `test`, or is `setUp`, `tearDown`, `setUpClass`,
     `tearDownClass` or `check`, is the test's, where no frame before it in its block
     stands in `solution.py` under a plain name this row does not give the test. A
     test is entered from outside the file or from the test's own frames. A function
     of such a name that the answer's frame calls is the answer's own helper, and
     rows 4 and 5 read it. The last block of a traceback is the whole stack and is
     read so by itself. An earlier block opens in the frame that caught its
     exception, with nothing above it, and the function it opens in still runs in
     the block after it: where the last frame of that function there is not the
     test's by this row, a frame stands before the earlier block's first as far as
     this row goes, and where that block holds no frame of the function the earlier
     block is read by itself;
  3. a function that begins `<`, a comprehension, a generator expression or a lambda,
     takes the kind of the nearest frame before it in its block that stands in
     `solution.py` and is none of these, and is the answer's where none stands;
  4. a function whose line is past the record's least test line is the test's. The
     least test line is the least line of any frame row 2 names, over every traceback
     of the record that parses. The tests stand after the answer in the file, so a
     function below a test is the test's own helper;
  5. any other is the answer's;
- `test` again: a path that holds `/unittest/`, the standard library's test package,
  whose doubles and assertion helpers are the test's wherever they stand, a double
  the answer calls among them;
- `test` or `library`: a path that holds `/testing/` or `/_testing/`, the testing
  packages libraries ship beside their code. Such a frame is a library's where the
  frame before it in its block is the answer's, or is such a frame that is a
  library's: the answer called the helper as it calls any library, and a keyword the
  helper does not take is a wrong call. Any other is the test's, a helper the test
  called. One under a library's other frame is read as the test's too, which is the
  limit of telling by the frame before;
- `library`: every other path, the standard library's among them.

**The record does not say where the tests begin**, so row 5 reads a test's helper
that is defined above every failing test as the answer's. A test's helper mostly holds
its checks, and a failed check is an `AssertionError`, which row `assertion` sorts the
same from either side, so the misreading moves a class only where a helper fails some
other way. The line the tests begin at, written in the record, would close it, and is
the scoring side's to write.

**Which traceback is read.** One that is cut or not in the grammar is sorted as above,
whatever it held. Any other is read where a frame of its last block stands in
`solution.py`. One with no such frame in any block is the runner's own word that a
failure was seen, its `assert` that the suite passed, and sorts nothing. One with
such a frame in an earlier block and none in the last is no traceback of a test as
Python prints one, since the last block is the whole stack from the test down: it is
a message's own text read as blocks, and it sorts `unsorted` by `traceback-unread`.
**No traceback that names the file leaves the count without a row.**

**Which block is read.** The last block is the exception that ended the test, and its
frames are the whole stack. **The answer stood on the stack** where any of a block's
frames is the answer's. An exception is caught in the frame its block opens in, so
where the block before the last opens in the answer's frame, the answer caught that
earlier exception, and the text holds two candidates for the failure. The chain that
ends at the earlier block is read first, by this same rule, and then:
1. the later block is **the answer's own word** about what it caught: the earlier
   reading stands, row and block. The answer's word is its own `raise` of the block's
   exception, in its own frame (below), or a `SystemExit` from whatever frame, which
   is the answer ending the run over what it caught;
2. it is not, the earlier reading is a wrong library call or is `two-failures`
   itself, and the later block's own row is of another class: the task is sorted by
   the row `two-failures`, in no class. The text shows a call the library does not
   hold and then a fault in the handler or the `finally` that followed it, an
   unbound name, a message built from the exception, a failed `assert`, and does not
   say which of them failed the task. **It is never the later one by default**: the
   later one alone would read as wrong logic and hide the wrong call, and the
   earlier alone would count a task whose handler was wrong too;
3. otherwise the later block is the failure: the answer went on after what it
   caught, a fallback, and failed anew, and what it caught is not a wrong call, or
   the fallback is one itself.

A block that opens in a library's frame was caught and said again by the library, and
a test's by the test, and there the later block is the one read. So a test that
catches the answer's exception and fails by its own word is read at the test's word,
whatever the answer's exception was. A guarded import whose handler then fails is
`two-failures` by step 2, since `import-name` is a wrong library call. **The raising
frame** is the last frame of the block read, and where the row is `two-failures` the
later block's. That block holds a frame: the last block is read only where one of its
frames stands in `solution.py`, and an earlier block only where it opens in the
answer's frame.

**A source line is the answer's `raise` of the exception** where the word `raise`
stands in it as code, wherever on the line, after a colon or a `;` as at its start,
and what follows the word is one of:
- nothing, or a `;`: a `raise` alone, which raises again what is being handled;
- a dotted name whose last part is the last part of the exception's type, after any
  opening parenthesis: `raise ValueError(...)`, `raise errors.NoRows(...)`. Where the
  type is `OSError`, `IOError` and `EnvironmentError` are that name too: Python keeps
  both for it and prints `OSError`. A name a module keeps for a type (`socket.error`)
  is not known;
- a name with no dot that is not called: a variable that holds an exception.

**Code** is the line with each string emptied and what follows a `#` outside a string
cut, so the word in a message or a comment is none, and a string that does not close
on the line is cut with the rest of it. One opened by three quotes closes on three, so
a single quote inside it is its text. **An f-string's fields are code** and are kept:
`f"{self.total}"` asks `self` for `total`. Space before a `(` and on either side of a
`.` is not read, as Python does not read it: `raise len ()` calls `len`, and
`tablekit.widen (rows)` calls `widen` on `tablekit`. Every rule here that reads a source
line for a `raise`, a call or an attribute reads its code. The word is whole: `raiser(` and `reraise`
are none. **A `raise` of any other name did not raise this exception.** The line
failed while it built what it meant to raise, and the rows read it as any other
line: `raise json.JSONDecodeError("bad")` that ends in a `TypeError` of missing
arguments is a `signature`, and `raise tablekit.NoRows(...)` that ends in an
`AttributeError` is an `attribute-of-module`. A name that is called and is not the
type, a function that builds the exception, is read so too, and so is a dotted name
that is not called, an attribute that holds one: the text does not say that they
raised what they returned.

**The status rows**, read first:

| Row | A `status` of | Class |
| --- | --- | --- |
| `timeout` | `timeout` | `limit` |
| `no-reply` | `no_reply` | `malformed` |
| `syntax` | `error:SyntaxError`, `error:IndentationError` or `error:TabError` | `malformed` |
| `killed` | `killed:SIGNAL` | `unsorted` |
| `exit` | `exit:CODE` | `unsorted` |

`fail`, and `error:NAME` with any other name, send the task to its tracebacks. Each
row's reason, in a sentence:
- `timeout`: the run's clock ended it, whatever its tests had said by then.
- `no-reply`: there was no reply to run.
- `syntax`: the file did not compile, so no test ran. The status says it, and the
  record's tracebacks are not read.
- `killed` and `exit`: no file this section was written against holds one, and what
  each means of the answer is the scorer's to state before a row sorts it.

**The traceback rows**, read in this order for the block read, the first that fits
giving the class:

| Row | Fits where | Class |
| --- | --- | --- |
| `library-assertion` | the type is `AssertionError`, the raising frame is a library's and of no testing package, and the answer stood on the stack | `unsorted` |
| `assertion` | any other `AssertionError` | `wrong-logic` |
| `memory` | the type is `MemoryError` | `limit` |
| `answer-raised` | the raising frame is the answer's and its source line is the answer's `raise` of the exception | `wrong-logic` |
| `os-error` | the type is one of the operating system's (below) | `environment` |
| `outside-answer` | the answer did not stand on the stack | `wrong-logic` |
| `test-double` | the message names a test's double (below) | `environment` |
| `double-raised` | the raising frame is the test's | `wrong-logic` |
| `import-name` | the type is `ImportError` or `ModuleNotFoundError` and the message begins `No module named ` or `cannot import name ` | `wrong-library-call` |
| `none-value` | the type is `TypeError` or `AttributeError` and the message holds `NoneType` | `wrong-logic` |
| `own-name` | the function miscalled is the answer's own (below) | `wrong-logic` |
| `attribute-of-self` | the attribute missing was asked of `self` in the answer's frame (below) | `unsorted` |
| `signature` | the type is `TypeError` or `AttributeError` and the message holds a signature form (below) | `wrong-library-call` |
| `attribute-of-module` | the type is `AttributeError` and the message begins `module '` and holds `' has no attribute ` | `wrong-library-call` |
| `attribute-of-type` | the type is `AttributeError` and the message begins `type object '` and holds `' has no attribute ` | `wrong-library-call` |
| `attribute-of-value` | the type is `AttributeError`, the message begins `'` and holds `' object has no attribute `, and the name between is one of the language's value types (below) | `unsorted` |
| `attribute-of-object` | the same form with any other name between | `wrong-library-call` |
| `attribute-unread` | the type is `AttributeError`, in none of these forms | `unsorted` |
| `value-type` | the type is `TypeError`, the raising frame is not a library's, and the message holds an operator form (below) | `wrong-logic` |
| `argument-type` | the type is `TypeError` | `unsorted` |
| `name-undefined` | the type is `NameError` or `UnboundLocalError` | `wrong-logic` |
| `value-in-library` | the type is one of the value types (below) and the raising frame is a library's | `wrong-logic` |
| `value-in-answer` | the type is one of the value types, raised elsewhere | `wrong-logic` |
| `unread-type` | any other type | `unsorted` |

One row more is given by the chain and not by a block, as "Which block is read" says:

| Row | Fits where | Class |
| --- | --- | --- |
| `two-failures` | the answer caught a wrong library call, or a chain that is this row already, and then failed in another class by no word of its own about it | `unsorted` |

A type is matched whole, so a library's `errors.ValueError` is no `ValueError`. Each
row's reason, in a sentence:
- `library-assertion`: a library's own `assert` failed on what the answer handed it.
  It is no check of the test's, and it does not say whether the answer called the
  library wrongly or carried it a wrong value.
- `assertion`: a check failed, the test's on what the answer gave or did, by its own
  frame or by a testing package's helper, whoever called the helper, or the answer's
  own `assert`. A failed check is a wrong value.
- `memory`: the run's memory bound was reached.
- `answer-raised`: the answer's own check refused what the test handed it, which is
  the answer's logic whatever type it chose to raise, an operating system's among
  them, on the Planner's ruling of 2026-12-24. **Where the traceback shows that a call
  raised first**, and the answer caught it and raised its own over it, the call's block
  is the one read (above), and an operating system's error there is `os-error`. A
  `raise ... from None` prints no earlier block, so the text shows none and the row is
  this one. Until 2026-12-26 `os-error` was tried first and took these too.
- `os-error`: the operating system refused a path or a call, and no text says whether
  the path was the answer's mistake or the test's world.
- `outside-answer`: the answer had returned, or was refused at its own signature, so
  what failed is what it gave back or left behind.
- `test-double`: a test's double reached an operation that wanted the real thing, so
  the answer took a road the test did not lay, and no document of the library's would
  have told it which road the test laid.
- `double-raised`: the test's double raised it, a fault the test planted, and the
  answer did not answer the fault as the test asked.
- `import-name`: the answer named a module, or a name in one, that the installed
  library does not hold.
- `none-value`: a `None` stood where a value was wanted, which is the answer's flow
  and not a call's form.
- `own-name`: the function miscalled is one the answer wrote itself, so no library's
  document names it.
- `attribute-of-self`: the object is of a class the answer wrote, and the text does
  not say whether the attribute was the answer's own to define, which is wrong
  logic, or one it took a library's class it extends to hold, which is a wrong call.
- `signature`: a call's arguments did not fit the callee's signature, by Python's own
  message for it.
- `attribute-of-module` and `attribute-of-type`: the answer asked a module or a class
  for a name it does not hold.
- `attribute-of-value`: the value in hand was a plain value of another type than the
  answer took it for, and no text says whether a library returned it, which is a wrong
  call, or the answer computed it, which is wrong logic.
- `attribute-of-object`: the answer asked an object for a name its type does not
  hold, or handed a library an object of the wrong type, and the type's documents say
  what it holds.
- `attribute-unread`: an `AttributeError` in a library's own words is not read.
- `value-type`: an operator or protocol of the language met a value of the wrong
  type in the answer's own frame, which is the answer's flow.
- `argument-type`: a callee refused the type of an argument, a library's frame or a
  callee with no frame of its own, a built-in or a compiled function. No text says
  whether the answer misread what the callee takes, which is a wrong call, or carried
  it a value of the wrong type, which is wrong logic, or handed it a test's double
  whose message does not say `Mock`. Read by eye over the files this section was
  written against, the row held more of the second and third than of the first.
- `name-undefined`: the answer used a name it never bound or imported, which is its
  own text and no library's.
- `value-in-library` and `value-in-answer`: an operation refused a value, a key or
  an index, which is the answer having computed or carried the wrong thing. The two
  rows part by frame so the library's can be read apart. Two wrong calls are sorted
  here because the type does not part them from a wrong value: a library that
  refuses the form of an argument with a `ValueError`, under `value-in-library`, and
  a library's return taken for another shape than it has, under `value-in-answer`,
  as where `not enough values to unpack` is raised on the answer's line that calls
  the library.
- `unread-type`: a type no row names, a library's own among them, says nothing this
  table reads.
- `two-failures`: two failures stand in the text and it does not decide between
  them. Sorting the later would hide a wrong call under wrong logic, and sorting the
  earlier would count a task that a mended call would leave failing.

**Five of these rows stay `unsorted`, closed 2026-12-30**: `argument-type`,
`attribute-of-value`, `attribute-of-self`, `library-assertion` and `two-failures`. The text
does not part a wrong call from wrong logic there, and `unsorted` says so.

**A test's double is named** where the message names a type whose name holds `Mock`,
in one of the places Python's own messages name a type. The name is the whole run of
letters, digits and underscores around the word, so a double a test wrote by hand
under such a name is read with the standard library's. The places, twelve:
- the name between single quotes, and after the closing quote ` object`
  (`'Mock' object is not subscriptable`);
- the name between single quotes, and before the opening quote one of `not `,
  `instances of `, ` and `, `type ` and `got ` (`not 'MagicMock'`, `object of type
  'Mock' has no len()`, `argument of type 'Mock' is not iterable`, `got
  'MagicMock'`);
- the name between single quotes after `: `, in a message that holds `operand type`
  (`bad operand type for unary -: 'Mock'`, `unsupported operand type(s) for +: 'Mock'
  and 'int'`);
- the bare name at the message's end after `not ` (`must be str, not MagicMock`);
- the bare name between `non-iterable ` and ` object`, and between `instance, ` and
  ` found` (`cannot unpack non-iterable Mock object`, `expected str instance,
  MagicMock found`);
- the bare name at the message's start before ` object has no attribute`, which is
  the double's own refusal of a name outside its specification;
- the bare name after `<` and before a space, a value's own text (`<MagicMock
  name=...>`).

The word anywhere else names no double: in a key (`KeyError: 'Mockingbird'`), in a
name a library was asked for (`has no attribute 'MockServer'`), or in a sentence.

**A name is the answer's own**, for `own-name`: the type is `TypeError` or
`AttributeError`, the message holds a signature form, and the callee it names is the
answer's. The callee is the name before the first `()` of the message, back to a
space. It is the answer's where it is a plain name that is the function of an
answer's frame in any traceback of the record, or where one of its parts stands
before `<locals>` and is such a function, which is how Python names a function
defined inside another. **It is not the answer's where the raising frame's line
calls the name after a dot on anything but `self` or `cls`**, read as code:
`statistics.mode(...)` inside the answer's own `mode` is the library's function,
whatever the answer named its own.

**An attribute is asked of `self`**, for `attribute-of-self`, where the type is
`AttributeError`, the message is of an object's attribute (`'<name>' object has no
attribute '<attribute>'`), the raising frame is the answer's, and its source line
asks `self` for that attribute: the object is of the class whose method is running.

**What the text does not say of a name.** A function the answer defines at the top of
its file and miscalls shows no frame of its own, so where no other traceback of the
record entered it, its plain name reads as a library's and the row is `signature`. A
class the answer defines is named in no frame, so its constructor miscalled, a
method of it miscalled (`Cart.add()`), or its attribute missing on any receiver but
`self`, reads as a library's too. The same holds for a function inside one that was
never on the stack. **A class of the answer's that extends a library's class cannot
be told from one that stands alone**: the text names the answer's class either way,
so a library's method or attribute it was taken to hold reads as the answer's class
does, by `signature`, `attribute-of-object` or `attribute-of-self`. And a library's
function that the answer imported under the name of a function of its own, and
calls with no dot, reads as the answer's own. These readings err both ways, and the
record's source of the answer, read beside the text, would close them.

**The closed lists.**
- The operating system's types: `OSError`, `IOError`, `EnvironmentError`,
  `FileNotFoundError`, `FileExistsError`, `NotADirectoryError`, `IsADirectoryError`,
  `PermissionError`, `BlockingIOError`, `ChildProcessError`, `ConnectionError`,
  `BrokenPipeError`, `ConnectionAbortedError`, `ConnectionRefusedError`,
  `ConnectionResetError`, `InterruptedError`, `ProcessLookupError` and `TimeoutError`.
- The value types: `ValueError`, `KeyError`, `IndexError`, `ZeroDivisionError`,
  `OverflowError`, `ArithmeticError`, `FloatingPointError`, `UnicodeError`,
  `UnicodeDecodeError`, `UnicodeEncodeError`, `UnicodeTranslateError`, `StopIteration`
  and `RecursionError`. `LookupError` alone is not among them: a library raises it
  for a resource it could not find.
- The language's value types, for `attribute-of-value`: `str`, `bytes`, `bytearray`,
  `int`, `float`, `complex`, `bool`, `list`, `tuple`, `dict`, `set`, `frozenset` and
  `range`.
- The signature forms, each a part of one of Python's own messages: `got an
  unexpected keyword argument`, `got multiple values for argument`, `got multiple
  values for keyword argument`, `required positional argument`, `required
  keyword-only argument`, `positional argument but`, `positional arguments but`,
  `takes no arguments`, `takes no keyword arguments`, `takes exactly`, `takes at
  most`, `takes at least`, `is an invalid keyword argument for`, `needs an argument`,
  `missing a required argument`, `too many positional arguments`, ` argument, got `
  and ` arguments, got `, the last two with the space before them.
- The operator forms, likewise: `unsupported operand type(s) for `, ` object is not
  subscriptable`, ` object is not iterable`, ` object is not callable`, ` object is
  not an iterator`, `cannot unpack non-iterable `, ` has no len()`, ` not supported
  between instances of `, ` indices must be integers`, ` object cannot be interpreted
  as an integer`, `can only concatenate `, `unhashable type: `, ` object does not
  support item assignment`, ` object does not support item deletion`, `can't multiply
  sequence by non-int` and `bad operand type for `, each with the spaces shown.

**A task with several tracebacks takes one class under each of two orders**, by the
combining rows, and the answer gives both side by side, on the Planner's ruling of
2026-12-24. **Neither is the headline alone**:
- `all`: the first of `limit`, `wrong-logic`, `environment`, `unsorted` and
  `wrong-library-call`, so a task is a wrong library call only where every traceback
  read is one. That is the task a lookup of the library's documents could turn by
  itself: any other failure leaves the task failing when every call is mended;
- `any`: the first of `wrong-library-call`, `limit`, `wrong-logic`, `environment` and
  `unsorted`, so a task is a wrong library call where any traceback read is one. That
  is the task whose answer called a library wrongly, whatever else it did.

| `combined` | Where | The task's class and row |
| --- | --- | --- |
| `status` | a status row sorted it | that row's |
| `none` | no traceback was read | `unsorted`, by the row `no-traceback` |
| `one` | one traceback was read | its own |
| `agreed` | several were read and sorted to one class | that class, by the row of the first of them |
| `precedence` | several were read and sorted to more than one class | the first class of the order that any of them holds, by the row of the first of them in that class |

The first is the first in the record's order. The two orders can part only under
`precedence`. Among the classes but the wrong call they are one: a limit reached comes
first, since it ended the run; a settled fault of the answer's logic comes before a
refusal of the test's world; and a failure that was read comes before one that was not.

**The answer goes to standard output as JSON lines**, as `acts` writes its own
(section 5), each told by its `line`:
- one `task` line per task, in the file's order: `task_id`, `status`, `combined`, `all`
  and `any`. A `task_id` is written as a string, a whole number as its digits. `all` and
  `any` are each an object, the task under that order: its `class` and its `rule`, and,
  where a traceback gave the row and was parsed, the exception's `type`, `raised_in`
  (`answer`, `test`, `library` or `runner`) and `in_answer`. Where tracebacks were read,
  the line carries `tracebacks`, their count, and `classes`, how many of them sorted to
  each class. It carries `reply_reason` where the record's is a string;
- one `class` line per class, all six, in the order above: its count of `tasks`, an
  object of the count under `all` and the count under `any`;
- one `rule` line per row, every row of the tables in their order, with
  `two-failures`, `no-traceback`, `traceback-cut` and `traceback-unread` last: its
  `class`, the `tasks` that name it under `all` and under `any`, and the `tracebacks` it
  sorted, so a row that sorts nothing or nearly everything is seen;
- one `total` line: `tasks`, `tracebacks` read, `table`, the date of this table, and
  `input`, the file's `sha256` and `bytes`.

**No line carries a message, a source line, a path or any output of the run.** A type
is a dotted name, one the answer defined among them, and the rest are this table's own
words, so the answer can be carried where the failure text cannot. Nothing is written
before the whole file is read, so a refusal writes no line of the answer. The status
is 0 where it answers and 1 where it refuses. The verb takes the file's path and
carries no header: it is no reading of a record, as `bar` is none.

**What the table does not read.** It reads no standard output and no standard error,
so a failed task whose run kept no traceback is `unsorted` by `no-traceback` even
where its output names an exception. It reads the first line of a message alone. It
does not know a library's own exception types. It cannot tell a missing path that is
the answer's mistake from one the sandbox lacks, nor a file the test looked for and
the answer never wrote: all are `environment`. And it reads no exception group.

**The wrong-library-call class is a floor under both orders, but for names of the
answer's own**, and a count of it is said so. A row gives it only where the text shows a
name or a signature that the thing named does not hold. A wrong call that arrives as a
refused value, a wrong shape or a library's own exception type is sorted `wrong-logic`
or `unsorted` by the rows above, and one a second failure followed is `two-failures`, so
the true count of wrong calls is at or above the class's, less the answer's own classes
and functions that "What the text does not say of a name" reads as a library's.

## 11. The cells of an experiment, compared

**`compare-cells` reads two or more scoring files, each one cell of an experiment, and
compares them task by task, as of 2026-12-24**, on the planning seat's request of that
date. It is the reader side of the docs lookup experiment, whose tasks will be judged
across four cells: bare, tools, a retry without docs hits, and a retry with them. It reads no
trace, and none of sections 2 to 8 binds it. **It judges nothing.** No bar is approved
for an experiment's cells, so it writes the table, each pair's counts with the test's p
and each cell's rate with its interval, and a reader decides.

**The cells are the caller's, and so are their names.** The operator approved the experiment's
four cells with its design on 2026-12-24 (#124), and one planned pair: the retry with hits
against the retry without hits, judged task by task with a sign test, which is the exact
test below. The verb fixes no cell's name all the same, and no count but the least, two, so
another experiment needs no act here.

**Each cell is an operand, `<cell>=<scores>`**: the name before the first `=` and the
file's path after it, so a path may hold an `=`. A name is not empty, holds no
`,` and does not begin with `--`, and a path is not empty. What begins with `--` is a
flag, so a flag misspelled, `--pair=a,b`, refuses and is never read as a cell. A name given twice refuses, as does one cell alone. One file
may stand under two names. **Arguments are chosen over the manifest `bar` takes**
(section 9): a cell is one file under one name, so the invocation holds the whole input
and no second file is written to name it. A configuration of `bar` has nine members,
each with a role.

**`--pair <first>,<second>` names a pair to test**, and may be given more than once.
Without it every pair of two cells is tested, in the order the cells were given, the
earlier cell first. A pair that names a cell not given, one cell twice, or a pair
already named refuses, as does a pair named whose cells hold no task in common (below).
**Each pair is its own test, and no p is corrected for the others.** The docs lookup has one
planned pair and names it here, so nothing is to correct. A reader of several pairs applies
its own correction.

**A scoring line** is one JSON object for each task, in one of two shapes:
- **a line of `statuses.jsonl`**, as WeaverTrain's failure-text step writes it:
  `task_id`, `status` and `first_status`, and for HumanEval+ `base_status` and
  `first_base_status`. The shape was read on 2026-12-24 from that step's real files,
  none of which is in this repository;
- **a scored line** of section 9, as WeaverTrain's scorer writes it, which holds
  `status` and no `first_status`. `tests/fixtures/s121-config1-scores.jsonl` is a real
  one.

**A cell's verdict on a task is the line's `first_status` where it holds one, and its
`status` where it holds none.** The failure-text step runs each task a second time,
apart from the scoring. `first_status` is the scoring's verdict and `status` that second
run's: the step's own summary names the scoring as the source of its verdicts, and in
the one real file read where the two members differ, on one task, `first_status` holds
the counts the summary gives for the scores and `status` the counts it gives for the
second run. A scored line holds `status` alone, and there it is the scoring's. So both shapes
are read by one rule, and a cell may be either. Each cell's line says how many
verdicts it read from each member. **A task whose `status` is not its `first_status` is
named on its cell's line**, as `rerun_differs`: it passed on one run and not on the
other, which a reader of a flip wants to know. `base_status` and `first_base_status`
are not read.

**A task passes where its verdict is `pass`**, the benchmark's own test, as in section 9.
**Every other verdict is a fail in the test**: `fail`, `timeout`, `no_reply`,
`error:NAME`, `killed:SIGNAL` and `exit:CODE`, which with `pass` are the seven spellings
section 9 lists. A task that timed out or raised is a task not solved, and the test has
two outcomes. None stands apart in the counts, and none is lost: the table carries each
verdict as spelled, and a cell's line counts each kind.

**A verdict of another spelling refuses**, naming the file, the line and the spelling:
one of the three named kinds with nothing but space after its `:`, and any other string. It may be
a pass spelled another way, or a task that should stand apart as an excluded one does,
and to count it as a fail would decide which. A spelling the scorer gains joins the list
in an act on this section.

**The verb refuses, naming the file and the line:**
- a file it cannot read, or whose bytes are not UTF-8;
- a line that is no JSON, or no object;
- a line with no `task_id`, or whose `task_id` is no string. A number and a string of
  its digits would otherwise join as one task across two cells;
- a line with no `first_status` and no `status`, or whose verdict member is no string;
- a task that stands twice in one file;
- a cell that holds no task. An empty file is what a scoring step that did not run
  leaves. Read as a cell it would pair with nothing, and a reading of it would say a
  comparison was made.

A line that is empty or all spaces is passed over, as `bar` passes it. **A member the
verb does not name is ignored**, so the scorer may add one.

**A task one cell holds and another lacks is not refused.** The table shows it, with
`null` for the cell that lacks it. A pair is over the tasks both of its cells hold, and
the tasks only one of them holds are named on the pair's line and stand in none of its
counts. A cell's own rate is over the tasks that cell holds. `bar` names a missing task
the same way and judges the rest (section 9). There a missing task fails the bar. Here
no bar stands, so nothing fails and the reader sees the count.

**Two cells that hold no task in common are not compared, and no reading says they
were.** The likely causes are a file of another benchmark and task names spelled another
way. A p of 1 over no task would read as no difference found, the reading the refusal of
an empty cell stops. So:
- **a pair named with `--pair` refuses**, naming the pair and how many tasks stand in
  each cell alone. The caller asked that test, and it cannot be made;
- **a pair taken because no pair was named carries `p` `null`**, beside its counts, each
  0, and the tasks each cell holds alone. Its logarithm and its rates are `null` with
  it. The caller did not ask that pair: cells of two
  benchmarks may stand in one call, where the pairs within each benchmark are tested
  and the table is written. A refusal there would make the caller name every pair to
  read any. `null` is no number, so no reader takes it for a p;
- **a reading in which no pair holds a task in common refuses.** It would compare
  nothing, and a status of 0 would say a comparison was made. Two cells of two
  benchmarks, given with no `--pair`, end here.

**The table's order is the order each task first stands**, the cells read as given: the
first cell's file order, then the tasks only a later cell holds, in that cell's order.
The order is the scorer's and the benchmark's. A sort by name would put task 10 before
task 2.

**The exact test is the bar judge's**, `exact` in `src/bar.rs`, by section 9's
formula: one function for both verbs, so the two cannot part on it. For a pair,
`gained` is the tasks that fail in the first cell and pass in the second, and `lost` the
reverse. The p is two-sided, twice the lower binomial tail at the smaller of the two
counts, at most 1. Tasks that pass in both cells or fail in both do not move it.
**Where the pair holds a task and no task is discordant the p is 1**: the test found
nothing against the two cells being alike, which is not a finding that they are alike.
Where the pair holds no task there is no p (above). **A p written `0.0` is not zero.**
The p is an f64, and past about 1,075 discordant tasks all one way the exact value is
below the least number an f64 holds, 5e-324, so `0.0` is what is written. A reader
states it as below that number and never as p = 0. **`log10_p` stands beside every p**,
its base-10 logarithm, on the planning seat's ruling of 2026-12-24. It is taken from the
sum in log space and not from the p, so it says the size of a p that is written `0.0`:
1,200 discordant tasks all one way is -360.93. It is `null` where the p is.

**A pair's line carries its own two rates**, `first_rate` and `second_rate`, on the same
ruling: the share of the pair's tasks each cell passed, over the tasks both hold, which
are the tasks the test is over. A cell's own `rate` is over all its tasks, and beside a
pair's p it would read as the rate the test was made on. Both are `null` where the pair
holds no task. **A cell's line names the cells whose tasks are not its own**,
`tasks_differ_from`, absent where every cell holds the same tasks in whatever order: two
cells' rates there are over different tasks, and the pair's are the ones to read beside
each other.

**A cell's interval is the Wilson score interval at 95 percent.** With k tasks passed
of n, p = k/n and z = 1.959963984540054, the 0.975 quantile of the standard normal:

    centre = (p + z^2 / 2n) / (1 + z^2 / n)
    half   = z * sqrt(p (1 - p) / n + z^2 / 4n^2) / (1 + z^2 / n)

and the interval is from centre - half to centre + half. It is chosen over the normal
interval because it stays inside 0 and 1 and keeps a width where no task or every task
passed, which a small cell can do. **It is computed in f64 and written unrounded**, as
the p is, so a reader rounds for itself. **An end that is exact is written exact**: the
low end is 0 where no task passed and the high end 1 where every task did. The formula
gives both in exact arithmetic, and f64 gives them only to within a rounding.

**The output is JSON lines on the standard output**, each told by its `line`:
1. **`cells`**, the first line, which carries the header of section 5: `cells`, the
   names in the order given, and `pairs`, each pair tested as its two names. The
   header's `records` names each file by its sha256 and its length, in the same order.
   It carries no `feeds`, `runs` or `facts`, since no input is a trace.
2. **`task`**, one for each task: `task`, `verdicts`, each cell's verdict as spelled in
   the order of `cells`, `null` where the cell lacks the task, and `passed`, `true`,
   `false` or `null` in the same order.
3. **`pair`**, one for each pair: `first`, `second`, `tasks`, the tasks both hold,
   `both_pass`, `both_fail`, `gained` and `lost`, which sum to `tasks`, `p`, `log10_p`,
   `first_rate` and `second_rate`, each a number or `null` where the pair holds no task,
   and four lists of task names in the table's
   order: `gains`, `losses`, `only_first` and `only_second`.
4. **`cell`**, one for each cell: `cell`, `tasks`, `passed`, `rate`, `wilson_95` as its
   low end and its high end, `verdicts`, the count of each kind, an `error:NAME` under
   `error`, `read`, the count of verdicts read from `first_status` and from `status`,
   `rerun_differs`, and `tasks_differ_from` where another cell's tasks are not its own.

**The status is 0 where the reading is written and 1 where the verb refuses**, a
refusal being one typed line on standard error, as for every reading verb. There is no
third status: no verdict is given. It reads no record, so it says no line of what the
crate does not know (section 2).

## 12. A turn's stages, counted from the trace

**`stages` counts, for each turn of a run, how far the turn went toward a docs lookup,
as of 2026-12-26**, on the planning seat's request of 2026-12-24 and its rulings of that
day. A stage is one step of that path:
- **Seen**: a tool call of the turn failed;
- **Asked**: the loop asks the docs search;
- **Found**: the search's answer holds a row.

Two more, **Used** and **Flipped**, need the grader's verdict and are not read yet
(below). **It has been run on no real trace that holds a query or a tool call**: none was
at hand. It was written against the agent's documents and records built to them.

**Each stage is read from one road, and every line that says a stage says which**,
`roads`: Seen from `tool.call.completed`, and Asked and Found from the `loop.ask` of
`query` that names the docs search. The docs search is a query the loop asks and never a
tool of the gate, on WeaverAgent's answer of 2026-12-24. A later design that put it on
another road would leave Asked `false` here, and `roads` says what that `false` is of: no
ask of that name on that road.

The shapes are read from `toddwbucy/WeaverAgent` at commit
`3d54fb6d0675735ac14ca38f3be41702b24bf8fd`:
- `ToolOutcome` in `crates/weaver-types/src/wire.rs`, which is a `tool.call.completed`'s
  payload: `outcome` is `result` with `content`, `refused` with `reason`, `errored` with
  `detail`, or `killed` with `partial` and `by`. The payload names no tool. The
  `tool.call.started` before it does, as `name`;
- `weaver-gate-runner-contract` section 3: a `run_python`'s `content` is one JSON object
  that holds `exit`, or `signal` in place of it, and a `write_file`'s holds `path` and
  neither;
- `weaver-trace-Spec` section 3: a `loop.ask`'s payload holds `ask`, the ask's name,
  `tag`, and the ask's `arguments` and `value`, each whole or, where the line would pass
  1 MiB, as a digest and a length. The recorder refuses one with no turn;
- `weaver-coordinator-loop-contract` section 2.2, row 10: a `query` ask's `arguments` are
  `name`, the name of a query the agent's laid schema declares, and `params`. Its `value`
  is `null` where the member did not answer or the pass had halted, `{"refused": r}`
  where the member refused, an unknown name among its grounds, and otherwise
  `{"columns": [s, ...], "rows": [[v, ...], ...], "more": b}`.

**The caller names the docs search**, `--docs <query>`, at most once and never empty.
WeaverAgent proposes `find_docs`, and no laid schema is known to hold it (section 7), so
the name is not fixed here. Where it is not given Asked and Found are not read: their
members and their roads are absent, never `false`. `stages <record>` alone still says
Seen, lists every turn, and names on each run's total every query the run's asks named,
which is where a caller finds the name. An ask's `params` are not read: the name
decides.

**A call is counted by how it ended, by a closed table**, the calls of a turn being
`calls`, and each in exactly one count:

| Count | The call | Seen |
|---|---|---|
| `passed` | a `run_python` whose `exit` is 0, a `write_file` whose answer holds a `path` and neither `exit` nor `signal` | did not fail |
| `failed` | a `run_python` whose `exit` is another integer, or that holds a `signal` in its place; any call `killed` by `clock` or by `memory` | **failed** |
| `refused` | `refused` | did not fail: nothing ran |
| `errored` | `errored` | cannot say |
| `killed` | `killed` by any other word | cannot say |
| `other_tool` | a `result` of a tool that is neither of the two | cannot say |
| `other_type` | an `exit` that is no integer, or a `signal` that is neither an integer nor a string | cannot say |
| `unread` | any other completion, and a `result` whose tool no start named | cannot say |
| `unanswered` | a `tool.call.started` no completion is known to answer | cannot say |

- **The outcome `result` alone is no success.** It says the program ran to its own end,
  and a program that failed did.
- **`killed` by `memory` is a failure whose end is not told**, as of 2026-12-30. WeaverAgent
  #1052, merged that day, writes the word where a process of the program was killed for
  passing the limit on its memory, or for the machine's own shortage. **The program itself
  may have gone on after a child of it was killed**, and may have exited 0. The answer gives
  no exit, so the count cannot tell the two apart. It is `failed` because a process of the
  program was killed for its memory, and WeaverAgent's own state document has the same row.
  The count does not hold the word. `chat` hands it on as the step's `by`, and
  `chat --text` says "The tool was stopped, or a part of it (killed, memory)" of it alone.
  Every other word keeps the sentence it had.
- **`refused` and `errored` are counted apart from a failure**, and the two part on what
  they say. A refused call ran nothing, so no program failed. An errored one may have:
  the gate answers `errored` for a runner it lost, whose program may have run part way
  (the runner contract's section 3). Parting them is this section's election.
- **The shell's `content` is its output**, which may be any text, an object that looks
  like the runner's among them, so it is never read as an answer. **A nonzero exit shows as
  the last line of that text**, `exit status: N`, or `exit status: killed by signal`, by
  WeaverAgent's `crates/weaver-gate/src/tools.rs` as read on 2026-12-30, and a success adds no
  line. **A command that succeeded may print the same line as its own last**, so the text
  proves neither, and the call stays `other_tool`. A member of the record's own that holds
  the status would settle it.
- **A completion ends the call its turn started last**, since the harness makes one call
  at a time. **It takes that start's name only where no line between them may have
  started another**: past a line of the run that does not follow the one before it, by
  section 5's rule, or a tool line that names no turn, the start is `unanswered` and the
  completion has no name. One call may so count as two, and neither is read by a name
  that may be another call's.
- `message.tool_result` holds what the model was shown of the same call and not its
  outcome, so it is not read. No column of a query's answer marks a failure either, on
  WeaverAgent's answer, so no query is read for Seen.

**A `false` is written only where the record can say no. This is the one rule for every
stage.** Of a loop's turn a stage is `true` where a line of the turn shows it. It is
`false` only where all of these hold, and otherwise it has no member:
1. **the copy holds the turn whole** (below);
2. **every line that may have shown the stage was read to its end**:
   - for Seen, every call of the turn passed or was refused, and no tool line of the run
     names no turn;
   - for Asked, no `loop.ask` of the turn has an ask that cannot be read, no query ask of
     it names no query, its arguments in the digest form among them, and none of the
     run's that cannot be read, or is a `query`, a `script` or a `translate`, names no
     turn. Any of those may have been the docs search;
   - for Found, the same, and **every ask of the docs search was answered with no row and
     a `more` of `false`**. A refusal, a `null` and a value that cannot be read, the
     digest form among them, are each no answer: the search did not say it found
     nothing. An answer with no row whose `more` is `true` was cut before its first row,
     so the search matched one the loop was not shown. One with no boolean `more` does
     not say whether it was cut;
3. **for Asked and Found, the run holds a `loop.ask`**, of any ask, in a turn or in none.

**Two grounds leave a stage unsaid whatever its lines show**, both on the planning seat's
rulings of 2026-12-24:
- **a turn that is not a loop's**, the unload's own or one the record does not settle by
  section 5's rule, says nothing of any stage. Its line carries `turn_kind`, `wind_down`
  or `unsettled`, and the run's total counts each apart. No loop ran there to go toward a
  lookup, or none is known to have;
- **a turn that holds a `script` or a `translate` ask** says nothing of Asked or Found. A
  script may look a thing up by a road this verb does not see. Its docs asks are counted
  all the same, and its line says how many such asks it holds, `script_or_translate`.
  Seen has its own road and is said.

What the first and the third conditions mean:
- **A turn is whole by section 5's turn rule** (`Turns::whole` in `src/turns.rs`): its
  `turn.started` is the first line that names it, its `turn.closed` landed, and no line
  of the run failed to follow the one before it while the turn's bracket was the open
  one. A record cut off inside a turn, a line lost inside one and a drain begun after a
  turn's start may each have taken the line that shows a stage. A line lost is laid to
  the open bracket alone, the turn last started, and section 5 says what that does not
  check: two turns open at once. Each turn's line says `whole`, and the run's total
  counts the whole turns, `whole_turns`, and carries **what `runs` says of the run, in
  its words**: `loaded`, `unloaded` and `whole`, read by `runs`' own reader
  (`src/inventory.rs`) over the same lines, and `whole` `false` where the run's file is
  not clean, as `runs` says it.
- **A serving run that holds no `loop.ask` says nothing of Asked or Found.** A record
  from before the kind holds none in any turn, as section 5's turn rule reads it, so no
  ask is not evidence that no loop asked. The two members are absent from each of its
  turns' lines and from its total, whose `loop_asks` is 0.
  `tests/fixtures/two-loads.ndjson`, WeaverAgent's real record, is one. **A run that
  holds a `loop.ask` anywhere, of any ask, says `false` of a whole turn that holds
  none**: the record writes the kind, and the turn asked nothing. Seen asks no such
  witness, since the trace has named the tool's two kinds as long as `turn.started`.
- **A diagnostic record refuses**, the run named: a run that holds `replay.opened`. The
  diagnostic vocabulary does not name `loop.ask`, and a replay has no tool call to author
  (`weaver-diagnostic-Spec` section 3.2), so no stage can be read from one. A replay
  among serving runs refuses the reading too, since no `--run` leaves it out.

**The rules of an ask, each closed:**
- **A `loop.ask` whose ask cannot be read is counted**, on its turn's line and on the
  run's total as `loop_asks_unread`: its payload is absent, `null` or no object, or its
  `ask` is absent or no string. It stands in no other count but `loop_asks`, which counts
  every `loop.ask` line of the run.
- **A query ask** is a `loop.ask` event that names a turn, whose payload is an object
  whose `ask` is the string `query`. It **names** the query N where its `arguments` is an
  object whose `name` is the string N. Both are read as the strings they hold and not by
  their spelling, as section 5 reads a close.
- **Its form** is one of four, by its `value`: **answered**, an object holding at `rows`
  a list whose every element is a list; **refused**, an object holding `refused` and no
  list at `rows`; **unanswered**, `null`; and **unread**, anything else.
- **Asked** is true of a turn that holds an ask of the docs search, whatever its form:
  the loop asked, an unknown name's refusal among the answers.
- **Found** is true of a turn that holds an answered one whose `rows` holds at least one
  element, cut or not.

**Each stage is counted by itself.** A turn may be Asked and not Seen, and the reading
does not ask that one line stand before another. The turn's line carries all three, so a
reader counts any chain of them.

**Every run the inputs hold is read, each by itself**, in the order each first landed,
as `runs` lists them. A record of several runs is not refused, and no `--run` picks one:
each line names its run. A record that holds no run refuses, as `runs` does. The inputs
are those of `runs`: one or more run files or a bare record, or `-`.

**The reading rules of sections 2 and 5 hold:**
- **A line that is no event is passed over**, as every reader passes it. A line with no
  `session` is read, as the other serving readers read it.
- **Every turn the run's lines name has a line**, in the order each was first named, as
  `runs` counts them, whatever it holds.
- **A line that names no turn is given to none.** A query, `script` or `translate` ask is
  counted on the run's total as `without_turn`, and a `tool.call.started` or
  `tool.call.completed` as `tool_lines_without_turn`. Section 5's turn rule gives such an
  ask to the open bracket, because that rule reads what a turn does not hold. This one
  reads what a turn holds, the recorder writes no such line, and the bracket would be a
  guess at the turn a stage is counted for.
- **A break is said in the header's `feeds`, and the run is read as it stands**, as
  `acts` reads. A run read from a run's file that is not clean carries `unvouched`
  `true` on its total, and its `whole` is `false`: the counts are of the lines the copy
  holds, and a line it lost may have shown a stage.
- **The line of what the crate does not know is said last on standard error**, by
  section 2's rule, and the first line carries the header with `records`, `feeds`,
  `runs` and `facts`.

**The output is JSON lines on the standard output**, each told by its `line`:
1. **`stages`**, the first line, which carries the header, and `docs`, the name given,
   absent where none was.
2. **`turn`**, one for each turn of a run: `run`, `turn`, `turn_kind` where the turn is
   not a loop's, `whole`, `loop_asks_unread`, `unnamed`, the query asks that name no
   query, `script_or_translate`, `roads`, and where the record can say `seen`, `asked`
   and `found`. It carries the counts behind them whether or not a stage has a member:
   `calls`, the table above, and where the docs search was named `docs`. That holds
   `asks`, `answered`, `refused`, `unanswered` and `unread`, the last four summing to the
   first, `with_rows`, the answers that hold a row, `empty`, those that hold none and say
   they were not cut, `more`, those that say they were cut, `more_and_no_row`, those of
   them that hold no row, and `more_unsaid`, those that hold no boolean `more`.
3. **`total`**, one for each run, after its turns: `run`, `loaded`, `unloaded`, `whole`,
   `turns`, `whole_turns`, `wind_down`, `unsettled`, `roads`, `loop_asks`,
   `loop_asks_unread`, the turns' own and those that name no turn, `seen`, `asked` and
   `found`, each an object of three counts (below), the last two absent where the run
   holds no `loop.ask`, `calls` and `docs` summed over every turn whosever it is,
   `queries`, each query name the run's asks named with its `asks`, in the order first
   asked, `unnamed`, `without_turn`, `tool_lines_without_turn`, `script_or_translate`,
   and `unvouched` where it holds.

**A total says of how many loop turns each stage is `true`, `false` and not said.**
`seen`, `asked` and `found` on a total are each `{"true": n, "false": n, "unsaid": n}`.
**The three, with `wind_down` and `unsettled`, sum to `turns`.** So a count of `true` has
its denominator beside it, the turns that said anything, and is never read against
`whole_turns`: a turn that is not whole may say `true`, and a whole turn may say nothing.

**A total counts turns and a tally counts answers and calls.** A turn that holds two
answers with rows is one turn found.

**`queries` is not bounded.** A query's name is at most 64 bytes and one the schema
declares (the loop contract's section 2.2), so the list is as long as the schema's
queries are many. A record that names more is written whole, as `transcript` writes a
record's messages whole.

**Used and Flipped are the grader's, and the seam for them is one join.** Both are said
of a turn's task: whether the reply used what the search found, and whether the task's
verdict flipped. What the grader writes is not known to this crate, so neither is
defined here. What is built:
- the `turn` line has three members that are absent today: `task`, `used` and
  `flipped`;
- `Stages::finish` in `src/stages.rs` takes the join, a function from a run and a turn
  to a verdict naming its task. The verb passes one that answers none. That is the one
  place a verdict joins a turn.

**The trace names no task on a turn, and the join is the driver's reply line's**, on the
planning seat's ruling of 2026-12-24. The bare baseline's driver keeps the gate's run and
turn in each reply's `gate` beside its `task_id` (section 9), so a reply line names both
ends. The sha256 it keeps of the text it sent is the check, against
`turn.started.request`. A task whose answer never came has no turn in its line, and joins
by that text alone, which fails where two tasks of a run send one text, as two of a
benchmark's are known to.

**The status is 0 where the reading is written and 1 where the verb refuses.** It
refuses its usage, an input it cannot read, a record that holds no run, and a record that
holds a replay.

## 13. A conversation, read exchange by exchange

```graph
node: analysis-chat-reads-exchange-by-exchange
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-chat-reads-exchange-by-exchange
```

```graph
node: analysis-turn-digest-is-its-own-lines
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-turn-digest-is-its-own-lines
```

**`chat <record>... [--run <run>] [--turn <turn>] [--brief] [--text] [--unsure]
[--tool <name> [--begins <text>]]` reads what was said and
what the agent was shown**, as of 2026-12-28, in `src/chat.rs`. It is what a person reads before they judge a turn, on the
operator's goal of that day. `transcript` is one run's lines in landing order and does
not change. `chat` takes every run of every input, a run after the run that landed before
it, and gives a turn as one line. A line's `line` says which it is:

- **`run`** opens each run: `run`, `session`, `wall_ms` of its first event, and `prompt`.
- **`exchange`** is one turn, below.
- **`between`** is a step that landed in no turn, under `step`. A run's `score` is one, with
  `predicate`, `passed` and `ratio`, as of 2026-12-30. So are the two lines of a fork, below.
- **`break`** is a break in a run's file at its place, one before the run's first event
  directly after the `run` line. The header's `feeds` alone says one of a file whose events
  named no run.

**A side talk is told in both runs**, as of 2026-12-31. An agent may set its run aside, let a
person talk on from one of its turns in a run of its own, and then go on (`weaver-trace-Spec`
section 3). The run that waited holds `fork.opened`, with the side `run` and the `source` it
was cut from, and `fork.closed`, with the side `run`, the `outcome` and how many lines of its
record were `lost`. Each is a `between` line, its members spliced. The side run's `run` line has
`beside`, its `load`'s own: the run that waited. `built_from` stands there as for any run that
plays on. A `flush` between the two lines says that the fork emptied the model's context, and
is shown as any other. No agent's record of it has been read yet, so the tests' are made up.

```graph
node: analysis-a-fork-is-shown-between-the-turns
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-fork-is-shown-between-the-turns
```

**An exchange carries** `run`, `turn`, `turn_kind` where it is not a loop's (section 5),
the sequences of its `turn.started` and `turn.closed` as `started` and `closed`, their
envelopes' `wall_ms` as `started_wall_ms` and `closed_wall_ms`, the start's `source`,
`loop`, `conversation`, `person` (as of 2026-12-29) and `request`, the close's `close` and
`reason`, and `whole`,
`turn_sha256`, `steps` and `answer`. `request` is what the person typed. What the record
does not hold is absent, and a `null` is spliced as one.

**`steps` are what happened in the turn, in landing order**, each with its `kind`, its
`sequence`, as of 2026-12-30 its envelope's `wall_ms`, and its payload's members spliced: the five message kinds, `model.request`
with `rendered`, which is what that ask put in front of the model anew, `model.output`, the two
tool kinds, `recall`, `flush`, `elision`, `fault`, `refusal`, the three records of a
changed row (section 8.9), and each `loop.ask` but a
`decode`, whose output and message stand already. A query's name, its words and the rows
it brought are its `arguments` and `value`. A turn's path, its matches and what they
saved are `transcript`'s. An event that names no turn while a turn is open is that
turn's.

**`rendered` is not all that the model was shown**, corrected 2026-12-30, since this section
said that it was. Where the turn's `model.measurement` labels it `turn-delta` in `blocks`, as
the real records read for this do, it is the part that was new. The standing instructions that
the run opened with then stand in front of it and in no `rendered`, the first turn's among
them, and `prompt` names them. What earlier asks put there, and what the model wrote,
may stand between the two. `chat` does not carry the label.

**`reply_end` is what became of the turn's reply**, as of 2026-12-29 (`weaver-trace-Spec`
section 3, `reply.ended`): the `sequence` of that event, its `end` and, where it has one, its
`report`, each spliced. The event stands after the close and names the turn in its payload,
so it is not in the turn's digest, and a mark's exchange (section 14) does not carry it. A
reply has at most one, and the first is taken. One whose turn the record does not hold is
passed over. **Absent, the record does not say**, and that is not that the reply failed: no
agent wrote the event before 2026-12-29. **A `refusal` carries its `case`** too, which at the
seam `world` says why a line that came in opened no turn.

**A `recall` carries `omitted` where the record has it**, as of 2027-01-01
(`weaver-trace-Spec` section 3): the older turns that did not fit in the answer, and their
events, as counts. `--text` tells such a recall, and how many turns were left out, and no
other, and one with a `count` of 0 as a newest turn too large.

**What went wrong crosses as it was recorded**, as of 2027-01-01 on this repository's issue
#185, since a page shows the recorded error. **A `fault` carries its whole `account`**, which is
the reporting part's own words (`weaver-types-Spec` section 4) and no closed shape, so no list
of its members stands here. Until that date only the `account` of `state_answer_past_bound`
crossed, with its `ask`, `bytes` and `bound`. **A `refusal` carries its `name`, `code` and
`detail`** where its seam has them, beside its `seam`, `asked`, `refusal` and `case`. The
numbers that name its place in the agent (`assembly_id`, `input_id`, `source_id`) say nothing
of what went wrong and do not cross. `--text` has each of them under its sentence, and tells
`state_answer_past_bound` and `state_lost` in words. **A sentence of its own hides no member**:
what it does not tell stands below it by its name and its value, such as the `memory` that
WeaverAgent adds where the state ended for want of it. `weaver-analysis-web-contract` section 2.5
says which may hold a path of the operator's machine.

**What was added is told from what was typed by place.** On a `message.user` step of a
turn that says its `request`, `around` lists the places in `content` of the blocks that
hold the whole typed line with more around it, `part` of those that are a part of it, and
`added` of every other block, one that does not read among them. A block that is the
typed line is in none, nor is an empty one. Texts are compared word by word, in letters of one case and without the marks at a
word's ends, since a loop may spell a command anew. So a short block may be a part of the
typed line by chance, which is why it is listed.

**`answer` is what the close says the reply was**, and is absent where the close does not
say. `by` is `model` with the number of the `decode` and its text, `loop` with the
`text_sha256` of the loop's own words, or `none`. **A loop's own words stand in the
close's `reply_text`**, as of 2026-12-28 (WeaverAgent's `weaver-trace-Spec` section 3),
and are given as `text` only where they are the digest's. Where they are not,
`text_unmatched` is `true` and they are not given. A record written before the member has
the digest alone, as has a text past its bound, and then `text` stands only where a
message of the turn holds words of that digest.

**A decode is counted among those the loop asked for, and not among the turn's outputs**,
as of 2026-12-29. One decode has an output for each round of its tools, and the harness
writes its `loop.ask` after all of them, so its answer is the last output that stands
between the ask of the decode before it and its own, where no `model.request` follows it.
`output` is that output's sequence.
The text is the first message's that follows the output, or the output's own where no
message with text does. A decode that failed is counted and has none, and an ask past the
loop's limit is not counted. **`output` and `text` are absent where the record does not say
which output it was**: where the turn is not whole, where it holds no such ask, and past
an ask that does not say what it asked. Until this date the outputs were counted, so the
words before a tool's call were given as the answer.

**`ran_on` says what the outputs ran on**, as of 2026-12-30, in `src/ran.rs`: a list with one
entry for each different setting, in the order used. Until this date `chat` gave neither the
model nor the temperature, so a front end read the trace itself. A loop may choose the
sampling and the scale of an adapter for each decode, so nothing is said of the turn as a
whole. An entry holds `outputs`, the sequences of the `model.output` steps it gave, and what
their own lines name: `temperature`, as the request's `sampling` spells it; `model`, the file
of the measurement less its folders, which are the appliance's; and `adapter`, of the request
or else of the measurement, with its `name`, less its folders too, and its `scale`. Only
these three are compared. **`adapter` is `null` where the record says that none was loaded,
and absent where it says nothing of one**, as a record from before the member does. Each of
the others is absent where the record does not name it. An output takes nothing of a line that
stands on the other side of a gap, of a `load`, or of another generation's `model.request`.
Each output of the turn before its close stands in one
entry, and `ran_on` is absent where there is none and with `--brief`.

```graph
node: analysis-an-output-names-what-it-ran-on
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-an-output-names-what-it-ran-on
```

**`capped` is the loop's limit of decodes in one turn, where the loop asked past it**, as
of 2026-12-28. WeaverAgent then runs nothing and answers that ask with `{"capped": n}`
and no other member (its `weaver-trace-Spec` section 3). Such an ask is no step and no
output, and takes no decode's number, so the exchange holds the `n` of the first one
that landed before the close. A turn that then gives no reply closes `stopped` with the
reason `capped`, and the page says the limit was reached and names it. **One that still
gave a reply closes `clean` and carries `capped` all the same**, and the page says that
the program gave an answer all the same, since the reply may be an earlier decode's. A turn
closed for `capped` is a loop's (section 5). The member is absent where no ask says so,
as where the record keeps the asks' values by digest alone.

**`prompt` lists the system prompt the run opened with**, each text with its `sha256`: the
digests the run's `recall` names under `seated`, or else its own `message.system` that
stands in no turn. A load authors no prompt text, so the text stands where any input
holds a system message of that digest, and is absent otherwise. A run that says of no
prompt carries no `prompt`.

**`runs_not_held` on the `run` line names the runs that would bring the missing words**, as of
2026-12-30: each other run that the `returned` of the run's first `identity` recall names and
that no input holds, once each. It is the list a refused plan gives (section 15), but that it
stands only where words are missing: a run whose `seated` digests all find their text needs
no other run to be read, though a replay of it does. A recall with no `seated` cannot say
that the words are at hand, so its runs are named.

**`turn_sha256` ties a reading to the record.** It is the sha256 over the run's lines from
the turn's `turn.started` to its `turn.closed` as they landed, each as the record spelled
it and ended with one newline, a line in the bracket that names no turn among them. So a
run's file and a bare record give one digest, and a turn has it before its run has
ended. It stands only where the copy holds the turn whole: the start is the first line
that names the turn, no sequence is missing, and no break of a run's file falls inside.
`whole` says the same. What names the turn after its close is a step and is not in the
digest. **A close whose next line breaks the chain loses the digest**, since a `chain`
break says the line before it may be altered. In a run's file still being written, the
last line has no next one to vouch for it, so a digest taken at a close that is the
copy's last line is taken again before it is relied on.

**An exchange says why it takes no mark, and where it shows by itself that it cannot be
replayed**, as of 2026-12-29. `no_mark` stands exactly where `turn_sha256` does not, with
the `reason` `not_ended` or `not_whole`. `no_replay` stands there too, and where
`model_asked` is `false`, as `not_asked`, and, as of 2026-12-30, on every turn of a run that
plays on from another, as `run_plays_on` (section 4). As of 2026-12-31 it stands also on every
turn of a run that began while another was open and does not say what it is, as `runs_overlap`
(section 4). As of the same day it stands on each turn that the model was asked in, or that
came later, after a context that the record does not tell, as `context_not_known` (section 15),
and, as of 2027-01-01, on the first turn in which a further model was asked and each after it, as
`further_model` (section 15).
Each has the `words` for a person beside its reason. An absent `no_replay` is no
promise: section 15 judges a replay.

**`--run` and `--turn` keep the answer to one run or one turn of it, and `--brief` leaves
out what a list does not show**, as of 2026-12-29: an exchange's `steps`, its `ran_on` and its
answer's `text`. Every input is read whole all the same, since a prompt's text may stand in another
run, and what is given is as the whole reading gives it. A run or a turn that the records
do not hold is refused.

**`--tool <name> [--begins <text>]` keeps the calls of one tool**, as of 2026-12-30, in
`src/calls.rs`, so a page can show what an agent did with it, as a game's moves beside its
board. The program knows no game: where a move is a shell command the asker names `bash` and
how the command begins, and a tool of its own needs its name alone. A call matches where its
`name` is the tool's and, with `--begins`, an argument begins with the text: a member that is
a string of the object that `arguments` holds, as a string or as itself, or the whole string
where it holds no object. **The two steps `tool.call.started` and `tool.call.completed` give the
record's own `exchange`**, the ID of the one execution that both tell of, unique in its run: on
every answer of `chat`, and absent on a call that was never sent and in a record from before
the member. **A `message.tool_result` names no call, so a call is matched with its result by order**
within a batch, the steps from one `model.request` to the next. Of a matching call stand its
`tool.call.started`, the `tool.call.completed` before the next call, its
`message.tool_result`, and the nearest `message.assistant` before it in its batch, or where
the batch has none the nearest `model.output`. **A batch with another number of results than
calls keeps all its results**, since which is whose cannot be told. A turn with no matching
call is dropped, as is a `between` line that is no `score`; `run` and `break` lines stand.
What was dropped is counted as `left_out` (the web contract, section 2.8), and every other
member is as it was, `turn_sha256` among them, which is of the whole turn. It goes with
`--run` and `--turn`, and with no `--brief`, `--text` or `--unsure`, and neither text may be
empty. No match is an answer,
since a page asks while a run still goes.

**`branch <record>... --run <run> [--brief]` gives a run that plays on beside the run it was
cut from**, as of 2026-12-30, in `src/branch.rs`, for a page that draws the two in columns.
Both runs stand among the inputs, in any order. The first line is the `branch` line, and
after it stand the lines that `chat` gives of the two, the first run's before the second's.

- **`from`** is the run's own `lineage.built_from`, and **`shared`** the first run's turns
  up to the cut, which both stand on.
- **`changed`** holds the two next lines, `first` and `second`, each a `turn` and its
  `request`. A run with no such turn has no such member, **and the agent's own turn at a
  shutdown is none**, since nobody typed its line. `same` is by the two digests of the run's
  `replay.changed`, or without them by the two lines as typed.
- **Nothing after the changed line is called a difference**, and no turn past it is paired
  with another: the two are two conversations.
- **What makes the two unlike for another reason is said** in `unlike`: `weights`,
  `sampling`, or `loop`, the composer's file and the loops laid beside it, each by its bytes.
  Else a reader lays to the message what the weights did. `not_known` holds those of the
  three that a run does not say enough of, as a loop's file with no sum of its bytes, and a run
  that has asked the model nothing yet
  has said nothing of the first two. **It holds all three where a `load` of either run stands
  after another or after a generation**, since what the run ran on is then of two.
- **`fed`** is the run's `replay.fed` as recorded, `tools` in it. With the tools off the model
  may answer otherwise, so a page has it to say.

It does not say that the changed line did what follows: a model draws, and only the same line
played again shows what chance does. An agent's own play-on was read beside its source on
2026-12-31. The tests' records are made up.

```graph
node: analysis-branch-calls-nothing-a-difference
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-branch-calls-nothing-a-difference
```

**`--text` writes the page instead**, in `src/page.rs`: the typed line, what else the
agent was shown apart from it, the searches and what each came back with, what the agent
wrote and which of it was the answer, the time in UTC and how the turn ended, in plain
words. It says nothing the lines do not say, and leaves off no text the agent was shown
in a message. **A message lands before the model is asked, so the page says "shown" only
where the turn asked the model something after it and before its close**, and
"written for the agent"
elsewhere. It says that a tool did not run where it was refused, and that what became of
it is not known where the gate died with it. An output that its limit of length cut off,
or a stop, is told so. A row of a change that the record does not hold is told as not
held, and never as empty. A `reply_end` is told as the answer delivered, or not sent.
A run with `built_from` is told as cut from another, and not as one after a crash, though
its `load` names `changes` as well, and one with `beside` as held while the other waited. A
fork's two lines are told where they stand, one whose context was kept as a talk that could
not be opened. It says that a person typed a line only of a turn that is a loop's: not of
one the system ran for itself, nor of one the record does not settle (section 5).
A search whose answer the record keeps by digest is not told as finding nothing. The
rendered prompt with its template's marks is on the lines and not on the page. **Control
characters and the marks that turn a text's direction are taken out**, since a record's
text would act on the terminal otherwise, and no text of a record begins a line of the
page, so none can write a heading of it. **A search for words is told with the time it
was bound to**, by its `since` and `until` as the record spells them, and as one day where
they are the two ends of one. The day is a day in UTC, and it is the day the conversation
was loaded and not the day a thing was said: the queries that take the two compare them
with the run's name, which begins with the time of its load in UTC. Where a search brought
as many entries as its `most`, the page says that it asked for no more. A value no reader here holds, as a number past
every f64, loses its own member on the page and nothing beside it. The page carries no
header.

**It gives no verdict**: not whether an answer is right, and not whether the model used
what it was shown.

**The status is 0 where the reading is written and 1 where the verb refuses.** It refuses
its usage, an input it cannot read, a record that holds no run, and one that holds a
replay, whose turns are another run's. A copy that lost its first lines may be a replay
and not say so: its header's `facts` then name no `opening`.

### 13.1 Whether a found row stood in front of the model

```graph
node: analysis-shown-says-only-what-the-record-proves
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-shown-says-only-what-the-record-proves
```

**A `query` step in a turn that brought rows carries `rows_shown`**, one entry per row in
their order, in `src/shown.rs`. A row's words are its text in the column named `text`,
`said` or `note`, the first such, and where no column is named so, its one text that is
no run's name and no time, which begin with a date and hold no space. `cell` is the place
in the row of what was looked for, so a reader sees which it was. The words are
looked for, less the white space at their ends, in the `rendered` of every
`model.request` that follows the search in its turn. An entry's `found` is one of:

| `found` | The record proves |
| --- | --- |
| `whole` | the words stand in the request whose sequence is `request`, the first such |
| `beginning` | no later request holds more of them than their first `characters`, which stand at `request` |
| `no` | neither, in any later request of the turn |
| `no_request` | the model was not asked after the search |
| `no_text` | the row has no words to look for |
| `unknown` | none of these |

**All but `whole` rest on what is not there, so they are said only where the record
settles it.** A copy that lacks a line of the turn or a request's words answers
`unknown`. So does a turn that did not close clean or that holds a `fault` or a
`refusal`: the harness records a request when its decode has answered, so a decode that
failed leaves none, and the model may have been asked all the same. So does an output
with no request of its own, and a row whose cells do not all read.

**Of a row with several such texts and no column named for its words, only what stands is
said**, as of 2026-12-28, since which of them the loop would show is not known. Each that
is long and that no other row holds is looked for: `whole` or `beginning` names by `cell`
the one that stands, the most of it where several do. Where none does the row is
`unknown` with no `cell`, or `no_request` where the model was not asked again, and never `no`.
A short one is not enough, since a word such as
who wrote the row may stand there by chance.

**`no` is not "not shown".** A loop may put a row in other words. `rendered` is what the
turn put before the model and not the whole of its context, so a row that an earlier turn
showed may stand there still. Neither is looked at, and the page says "after that".

**A text is long from 40 characters.** A long one is found wherever it stands. A shorter
one that stands only inside a longer word or number is `unknown`. A beginning counts from
40 characters, and is `unknown` where another row of the search begins alike and accounts
for it. A text that stands in the request for another reason, as where the person typed
the same, is found all the same: the claim is that it stood there and not why.

**An exchange carries `model_asked`**: `true` where it holds a `model.request` or a
`model.output`, `false` where it is whole, closed clean and holds neither, nor a `fault`
or a `refusal`, and absent otherwise.

**No member says that a row was used**, since no record can.

### 13.2 How unsure the model was in one turn

**`chat --run <run> --turn <turn> --unsure` says how unsure the model was as it wrote that
turn**, as of 2026-12-29, in `src/unsure.rs`. It needs no replay: each `model.measurement`
holds the `entropies`, one for each token drawn. The exchange then holds `unsure`, or
`no_unsure` with a `reason` and `words`: `not_asked` where the turn shows that the model was
not asked, else `not_measured`. It is given for one turn, and not with `--text`.

- **The number is the entropy in bits** of what the model held possible for the next token,
  before the settings of the draw changed it (`weaver-spu-Spec` section 6). 0 is one
  possibility alone. A choice between two equal ones is 1, between four 2, between eight 3.
  More is more unsure.
- **The limit is 1 bit, and rests on that definition and on no measurement.** A token drawn at
  it or past it counts as unsure. `limit_bits` names it.
- **`generations`** holds one entry for each measurement of the turn, in order: the
  sequence of its `output` in `steps`, its `pieces`, how many were `unsure`, and `bits`, the
  entropies as the record spelled them. Where the record does not hold one number for each
  token, that entry has neither of the last two, and the counts and the sentence leave it out
  and say that a part was not measured. An output that drew no token lost none, as of 2026-12-31:
  its entry has an empty `bits` and 0 `unsure`, and the sentence says nothing of it. Until that
  date it was told as not measured. A measurement after the turn's close is not read.
- **`written` on an entry names the words**, as of 2026-12-29: the `emission` of its output in
  the parts that its tokens wrote, by `output_token_bytes`, the length in bytes of each
  token's text (`weaver-spu-Spec` section 6). A part has its `text`, its first `token`,
  counted from 0 in `bits`, how many `tokens` it is of, and `unsure`, `true` where one of them
  counts as unsure and absent otherwise. **The parts joined are the whole text.** A part is one
  token's, but where a character is split across several: then they are one part, and no text
  is cut inside a character. A token that wrote nothing has an empty `text`.
- **No word is named by a guess.** Where `bits` stands and `written` cannot, `no_written` has a
  `reason` and `words`: `no_lengths` where the record holds no such member, `no_text` where it
  holds no output or no text for the measurement, an output before a later `model.request` or
  `load` being none of it, and `not_fitting` where the lengths do not
  read, are not one for each token, or do not add up to the text.
- **The surprisal is not read here.** It says how unlikely the token drawn was, and stands only
  where a run elected it. `signals` gives both.
- **It says nothing of right or wrong**, and `note` says that.

```graph
node: analysis-one-turn-says-how-unsure
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-one-turn-says-how-unsure
```

## 14. A mark on a turn

```graph
node: analysis-a-mark-is-tied-to-its-turn
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-mark-is-tied-to-its-turn
```

**What a person says of a turn is kept in a file of marks beside the record and never in
it**, as of 2026-12-28, in `src/marks.rs`. The file is JSON lines, added to and never
rewritten. One line is one mark:

| Member | What it is |
| --- | --- |
| `session` | the run's session, absent where the record names none |
| `run`, `turn` | the turn |
| `turn_sha256` | the digest of the turn's own lines (section 13), which ties the mark to them |
| `mark` | `correct`, `incorrect`, `should_have_looked` or `replay` |
| `withdrawn` | `true` where the line takes the mark back, absent otherwise |
| `note` | the person's words, absent where there are none |
| `right_answer` | on `incorrect` alone, what the answer should have been, added 2026-12-29 |
| `look_for` | on `should_have_looked` alone, what the agent should have looked for, added 2026-12-29 |
| `by` | who made it, as the caller named them, less the white space at the ends |
| `by_id` | the person's number, `pe-` and sixteen of `0` to `9` and `a` to `f`, added 2026-12-29 |
| `at_wall_ms` | when, by the clock of the machine that made it |

**A line with a member not in this table is no mark**, unlike a record's: a `withdrawn`
spelled wrong would else leave in force what a person took back. Nor is one with a text that
its mark does not take, or a line that takes a mark back and holds more than a `note`.

**A mark is a person's by `by_id` where it has one, and by the name where it has none**, and
the two are never one person. So a person whose name changed takes back their own marks, and
one who took over a name does not take back another's. The program holds the number to its
form and trusts the caller for the rest.

**A right answer and what to look for are kept apart from the note**, since a later reader
could not tell a remark from an answer. A mark points at its turn and copies nothing of it,
so the words of the turn are its record's, which must be kept.

**`mark <record>... --run <run> --turn <turn> --as <mark> --by <name> [--by-id <id>] [--note
<text> | --texts -] [--withdraw]` writes one such line** to the standard output, and the caller adds it to
the file. The verb writes no file. The name is the caller's: none is taken from the
machine or its account, and one left out is refused. **What follows `--by` or `--by-id` is
the name or the id, whatever it is**, as of 2026-12-30: a person chooses their own name, and
one such as `--withdraw` was refused before. No other value begins with `--`, so one that is
left out does not take the option after it. A turn that has not ended, or that
the records do not hold whole, has no digest and takes no mark.

**`--texts -` takes the person's words from standard input**, as of 2026-12-29, as one JSON
object of the mark's texts by their names. An argument can be read by other accounts of a
machine, and one that begins with `--` is taken for an option. Each text is at most 16,384
bytes, the input 262,144 and the name 1,024, and a refusal repeats none of the words. The
bounds are of a mark made and not of a file read.

**`mark-kinds` says which marks there are**, as of 2026-12-29, one line each: the name, the
words of its button, the marks it replaces and the texts it takes. A front end draws them and
holds no list of its own, on the operator's word of that day that it may be thrown away
without a change here. `weaver-analysis-web-contract` section 2.8 is what the two hold to,
and `tests/a_page.rs` goes its whole way through the program alone. A mark never leaves the
list, since old files hold it.

**`marks <marks> [<record>...]` holds a file of marks to the records.** The digest of each
turn is taken again from the records given. Each mark is one line, `line` being `mark`,
with `at` its line in the file, the `mark` as the file spelled it, and its `state`:

- **`standing`**: the records hold the turn with that digest. The line carries the turn
  under `exchange`, as `chat` writes it but for what named the turn after its close,
  which its digest does not hold: no such step is there, and `rows_shown` and
  `model_asked` are told without it. This is the join of marks and turns that a later
  export for training stands on, and no such export is made here.
- **`refused`**: the records hold no such run or turn, or do not hold it whole, or hold
  it with another digest or in another session, or the line takes back a mark that is
  not in force. A run given in two inputs is not whole. `why` says which, with both
  digests where they differ, and `reason` beside it is the ground's fixed word, as of
  2026-12-29: `run_not_held`, `turn_not_held`, `not_ended`, `not_whole`, `turn_changed`,
  `other_session` or `not_in_force`. A mark is never moved to a turn it was not made on.
- **`replaced`**: a later line of the same person, one that is not refused, answers the
  same question of the turn or takes this mark back.
  `correct` and `incorrect` answer one question, `should_have_looked` one of its own and
  `replay` one of its own, so `should_have_looked` stands beside either of the first two.
  Later is by the file's order and not by a clock. Two persons' marks stand side by
  side, and two spellings of a name are two persons.
- **`withdrawn`**: it took back the same person's earlier mark of the same name on that
  turn, one refused because its record changed among them. **It brings no earlier mark
  back**: after Wrong, then Right, then Right taken back, none is in force.
- **`unchecked`**: the mark is in force by the file, and no record was given.

**`marks <marks>` with no record says what the file alone says**, as of 2026-12-29, so the
marks on a conversation can be listed when its record is gone. No line is `standing` or
carries a turn, and `total` counts the `unchecked`. Which marks are in force may differ
from an ask with the record: there a later mark that is refused takes no mark's place, and
the file alone cannot tell that it would be.

**`--run <run>` judges the marks of one run alone**, as of 2026-12-29. A file holds all the
marks of an agent, and a caller may hand over a part of its runs, so the others are counted
as `elsewhere` on the `total` line and none is refused. `--brief` leaves out `exchange`.

A last line, `total`, counts them and names the file of marks by its `sha256` and
`bytes`. **A line that is refused changes nothing before it**: it takes no mark back and
takes no mark's place.

**A line of the file that is no mark refuses the whole file**, named by its number: a
judgement passed over in silence is one nobody misses.

**The status of `marks` is 0 where every mark that counts stands, and 1 where one is
refused**, with every line written. Where the verb itself refuses, its usage, a file or
an input it cannot read, no run or a replay, the status is 1 and nothing is on the
standard output.

## 15. A replay of a marked turn, planned

**A turn marked `replay` (section 14) is generated again by WeaverAgent's diagnostic
mode, from its run's first turn up to it**, as of 2026-12-28, in `src/replay.rs`. That
takes two calls here, `derive` for the declaration and `preload --diagnostic --through`
for the record, and a load of the agent between them.

**`replay-plan <marks> <record>... --as <session> --devices <n>[,<n>] [--run <run>] [--turn
<turn>]` says which calls, and whether they can work. It makes neither of them** and starts nothing. Each `replay`
mark in force is read, and each that is refused: one line per turn, however many persons
marked it, and one more for each ground, its word and its sentence, on which a mark on that
turn is refused. Its line is
`"line":"replay"` with `run`, `turn`, the lines of the file that asked under `marks`, and
a `state`:

- **`ready`**: with `session`, the name the replay takes, the `turns` and `generations`
  it holds, the `bytes` of the answer it is fed by, and `derive` and `preload`, each the
  call's arguments as a list. The name is the one given, and where there is more than
  one such line it is followed by `-1`, `-2` and on by the line's place, a session being
  one replay's. The
  readers' elections are the caller's to add to `derive`.
- **`refused`**: with `reason`, a fixed word, and `why`, the sentence. The mark itself may be
  refused, and then the word is the mark's (section 14), or the replay could not work.

**`reason`, as of 2026-12-30, is from the closed list that `weaver-analysis-web-contract`
section 2.8 holds**, since what a page can act on is a member and never in a sentence alone.
Two grounds carry a member more. `runs_not_held` names, once each, every run that the recall
of the prompt names and that no input holds, so that one ask more is enough for the prompt.
`last_turn` is the last turn whose replay is inside the bound, absent where none is. **A run
that is held and lacks the prompt is not said to be missing**: no further record would mend
it, so that ground goes before the missing runs. What of the record a replay refuses, and no
caller can mend, shares one word, `not_replayable`, and `why` says what it is.

**`--run`, and `--turn` with it, plan the marks of one run or one turn**, as of 2026-12-29,
and count the others as `elsewhere` (section 14). With `--turn` one replay at most can work,
so it takes the session as given, and a refused line beside it changes no name.

A last line, `total`, counts them, gives the `bound`, and names the file of marks as
`marks` does. The status is 0 where every one is ready, none among them, and 1 where one
is refused or the verb itself refuses.

**What a replay is fed is one run and its prompt.** A diagnostic preload with a cut
carries the cut's run through that turn's close, and of any other run only the prompt the
cut's run opened under: the turnless `message.system` events that the `returned` of its
`identity` recall names. A run whose prompt was entered by an earlier run is replayed
with it, and nothing else of another run crosses, since the replay refuses it. A prompt
the records given do not hold is refused, naming each run that is missing. A diagnostic
preload with no cut carries what it did, and `seated` with the recall (section 3).

**A replay that cannot work is refused before it is set up.** A marked turn that asked the
model for nothing has nothing to generate again. **`preload --diagnostic --through` refuses
such a turn too**, as of 2026-12-30, by the same word, `not_asked`, and writes no stream: the
turn holds no generation, so there is nothing of it to replay. What decides is the turn's
`model.request` and not its close. A turn that a person stopped while the model wrote has
one, and is fed. A turn that its loop answered alone has none, nor has one whose ask was
refused, though a line of either may cross. **Such a turn before the cut is passed over, and the
model lacks nothing by it**: WeaverAgent's engine judges an ask before it takes in a word of
it, so a refused one left nothing in the context, and a later turn that was told of it was
told in its own `rendered`, which is fed. This was read in WeaverAgent's code and not tried on
an agent. **Playing on from just after a turn that asked the model nothing is refused with it,
in the first version.** If a person needs it later, it is a word more on the ask, and this
check is not taken away for it. **A generation that drew no token is fed
again as it ran**, its input and the end mark, so an empty `output_tokens` is no refusal.
The rest is what WeaverAgent's replay
refuses of a record: a request and a measurement that do not pair, a member the replay
feeds again that is missing or is not of the type it is read as, an edit of the context
inside a generation or without its counts, a flush met by a request with no recall
between them where the run records recalls and is not `independent` (but for the loss of
state, section 16, and for a loop that asked for no recall, below), an open whose prompt
went unrecorded, a prompt that is not the one `seated` names by digest, and
a prompt of another run where the recall has no `seated`. Where the run holds a prompt
of its own beside another run's, its own is the one compared, as the replay does. An input with
a break or without its `end`, a run whose settings `derive` refuses, one that stands in more
than one input up to the turn, since `derive` reads one, one that names no session, and
an answer past the bound are refused too. **So are needed inputs that hold more together than a
preload reads** (section 4), as `record_past_bound`: the preload that the plan would name reads
them whole, whatever its cut.

**A context that the record does not tell is refused in one place**, as of 2026-12-31, by the
word `context_not_known`: in what a replay is fed, so that `replay-plan` and
`preload --diagnostic` give one answer, and beforehand in `chat`'s `no_replay` (section 13).
Until that date the preload passed what the plan refused. A preload with no cut is refused
where any run of the record is. It goes before the other grounds of this section that a
record may hold too. There are two such cases:

- **A flush met by a request with no recall between them**, as above. **Where the record holds
  the loop's asks (`loop.ask`), a flush owes a recall only if the loop asked for one after it**,
  as of 2027-01-01 on this repository's issue #178: a loop that asked for none put nothing
  back, so the record says what the model was shown. Section 3 said so and elects `loop.ask`
  for it, WeaverAgent's replay reads it so, and this check did not. A record with no
  `loop.ask` is read as before. **An ask that got no recall stands past a second flush**, since
  WeaverAgent's replay forgets it at the `recall` alone and would refuse what was offered here.
- **A fork that took the model's context and says no `flush`.** A replay would feed the turns
  after it onto the context from before it, which is gone, and `transcript` would count the
  context's tokens from the wrong place. WeaverAgent writes a `flush` between `fork.opened` and
  `fork.closed` where the fork emptied it. So the refusal stands where a turn asks the model
  after `fork.closed`, the run had asked before the fork, since its `load` or its last `flush`,
  and no `flush` stands between the two lines. **It is not owed where the `outcome` is
  `context_kept`**, a fork that failed before the context was dropped. A run that ends with the fork,
  unloaded or dead, asks nothing after it, so nothing is refused. An `outcome` of a word this
  crate does not know is taken for one that emptied the context. **A lost state excuses the
  recall and not this.**

**A run that asked a further model is refused as `further_model`**, as of 2027-01-01, by the
same check: in `replay-plan`, in `preload --diagnostic` and in `no_replay`, from the turn
that holds its first `consult.request` or `consult.output` on. WeaverAgent replays no agent
that has a further model, and refuses a stream that holds either line. **It refuses by the
agent's declaration and for any turn**, so an earlier turn without the word is not promised a
replay: what this check says is what the record holds. The election of
section 3 names neither, so the stream never holds one, and its refusal could not be met. It
goes before `context_not_known`.

```graph
node: analysis-a-context-not-told-is-refused
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-context-not-told-is-refused
```

**The bound is on the one answer that feeds the replay**, 16 MiB, and it stands in
`src/replay.rs` alone. It is WeaverAgent's number and this copy follows it. The size is
counted from the distillates themselves, and a refusal names the last turn that asked the
model and fits.

**A plan is no promise.** It does not see the machine, the model's files or the devices.

```graph
node: analysis-a-replay-is-planned-before-it-is-run
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-replay-is-planned-before-it-is-run
```

## 16. A run whose state lost events

**An agent's state may stop receiving its run's events while the record goes on**, as of
2026-12-28, in `src/lost.rs`. The harness says it once in a run at most, by a `fault` of
the case `state_lost` that names no turn, with an `account` of what was `lost`, `tee` or
`seam`, and of `first_missing`: the sequence of the first event that did not cross, or
`null` where nobody can tell. No save point follows it. From there on the state holds
less than the record does, so the agent may not find what stands in it.

**The fault stands where the loss was found and not where it began**, so turns before it
may have been short already. A turn was short, `yes`, where a line of it up to its close
stands past `first_missing`. Where that is not known, a turn that went on past the fault
was short, and every one before it is `unknown`. Of any other turn nothing is said. Where
the state member died, some events just before `first_missing` may be missing too, and
the record does not say so.

**`state_lost` names the loss**: the fault's `sequence`, `lost`, `first_missing` where it
is known, and `from_turn`, the first turn that was surely short. **`state_short` is `yes`
or `unknown`.** Each is absent where the record says of no loss, which is no proof that
there was none.

- **`chat`**: `state_lost` on the `run` line, and `state_short` on each exchange, so one
  read alone still says it, a marked one in `marks` too. The page says once where the
  memory began to be short and once where that was found, and of a search in such a turn
  that found nothing, that this does not say nothing was there.
- **`transcript`**: a line of the kind `state_lost` where the fault stands, and
  `state_short` on every line that names such a turn.
- **`runs`**: `state_lost` on the run's entry.
- **`replay-plan`**: a turn that was short is `ready` all the same, with `state_lost` and
  a `note` in words. A replay feeds again what the model was shown and reads no state, so
  the loss does it no harm. **A flush owes no recall in the turn that the fault follows,
  nor after it**, since a state that was lost answers none, as WeaverAgent's replay reads
  it. One in an earlier turn still owes one, and the turn the fault follows is the one
  the record named last, one that asked the model nothing among them (as of 2026-12-28).
  **What a replay is fed holds the fault with
  the turn it follows**, though it stands past the turn's close: a cut without it would be
  refused. A fault that lands after a later turn's start is not fed with the earlier one,
  whose flush is then refused.
- **`preload`**: its report lists under `state_lost` each run it carries from the first
  missing event on, or whose loss has no known beginning, with `run` and a `note`.
  Without `--diagnostic` the state that is rebuilt is fuller than the one that stood, and
  the note says so. It crosses all the same: refusing would mean that such a run is never
  carried on. `--over-save-point` refuses it as `state_lost` (section 4). The loss is read from the whole record, since a cut may leave out the fault
  that says it.
- **`compare-runs`**: `state_lost` on the verdict by side, `left` and `right`, and where
  the runs part in a turn that was short on either side, `state_short` with a sentence. A
  refusal over two rendered prompts says the same. No verdict moves with it.

`signals` and `stages` say nothing of it: they measure the model on what it was shown.

```graph
node: analysis-a-lost-state-is-said
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-lost-state-is-said
```

## 17. A replay's result, held to its turn

**`replay-result <replay> <record>... --run <run> --turn <turn>` says what a replay of a
marked turn came to**, as of 2026-12-29, in `src/result.rs`. It writes one line, whose
`line` is `replay_result`, and holds neither record whole.

**The two are held together by what they hold**, since a replay's session is a name that the
caller gave, and a record from before `replay.identity` had `replayed_run` and `through` names
neither the run nor the turn. The replay's
generations are the record's, from the run's first up to the turn's close and in order:
the turn's name, the `model`, the `weights_hash`, and the tokens that went in and came out,
each as `model.measurement` has them. **Where they are not, the verb refuses**, whatever
the replay's close says. A replay that certified holds them all, so one cut at another turn
is refused too.

**What the replay's record says of itself is asked first**, as of 2026-12-31 (#155):
`replay.identity` names the run, `replayed_run`, and the number of the last turn, `through`. A
replay of another run is refused as `other_run`, with that run under `replayed_run`, and one of
this run that goes through another turn, a later or an earlier one, as `other_turn`, with the
turn under `replayed_turn`, so a caller can ask again with it. **The name refuses and
proves nothing**: the tokens are held to the record's all the same. A `through` with no run
beside it is passed over, since each run has a turn of that number. The session it names is
not asked about.

- **`state`** is `followed`, `differed`, `stopped` or `not_ended`, after the close's
  `certified`, `diverged`, `abandoned` and no close at all, and `words` is the sentence for a
  person. A close with another outcome is refused.
- **`tied`** is `by_name` where the replay's record names the run and the turn, as of
  2026-12-31. Else it is `by_content` where a generation of the replay is the record's, and
  `not_shown` where none shows it: only the caller's own note of the session then says whose
  replay it is. A replay that refused the model after a generation, by `identity_refused`,
  may hold a last one that is not the record's, and that one shows nothing.
- **`differed`** says where: the `turn`, the `generation` in it and the `token` in that
  generation's `part`, `input` or `output`, each counted from 0, and from the close the
  `position`, the token `recorded` and the one `recomputed`. The close and the tokens must
  agree, and only the replay's last generation may differ. What stands past the place is
  not compared. A `layer` in place of the tokens says that every word was the same and the
  inside of the model was not. **Where one side had ended there**, its token is left out: the
  close writes 0 for it. **A close that names two tokens over a replay whose every token is
  the record's is refused**, since the agent writes a generation's tokens before it compares
  them.
- **`turns`**, as of 2026-12-30, holds each turn of the run up to the one asked for, in the
  order the record first names them, with its `state`: `not_asked` where the run holds no
  generation of it, `differed` for the one the replay parted in, `same` where every
  generation of it came out whole and equal, `not_whole` where the replay holds a part of
  it, and `not_reached`. The replay closes at the generation where it parted, so its last
  one is the place, also where a `layer` differed.
- **`parted`**, as of the same day, is that place in words: `what`, the `output` whose text it
  is, the `piece` of `pieces`, the recorded text `before` it, the `recorded` piece, and the
  one `replayed`. **The text is the record's**, cut by `output_token_bytes` as section 13.2
  cuts it and never inside a character, because WeaverAgent's replay feeds the recorded
  token after a difference and writes the recorded text. The piece it chose is read from the
  close's `recomputed_text` alone, and `recorded_text` stands in where the record cannot be
  cut (`weaver-admin-operator-contract` section 8.21). WeaverAgent writes those two since
  2026-12-30. The tests of them are made up. What is absent has a word for its reason, and no sentence:
  what a person reads is Weaver Web's. **An output is its measurement's only where neither a
  `load` nor a `model.request` stands between them.** One left unmeasured before either is no
  later answer's, whose words are then absent as `no_text`.
- **`reason`** on one that stopped is the close's own word, and `why` what stood beside it.
- **`generations` and `of`**: how many the replay holds, of how many the record holds up to
  the turn's close. `turn_sha256` is the turn's as `chat` gives it (section 13), and
  `replay_run`, `replay_session` and `reader_elected` are the replay's.

A turn that is not whole, or that stands after one that is not, one that asked the model
nothing, a replay's file with a break, a first input that is no replay's record or holds
two, and a record that is itself a replay are refused. A replay's file without its `end` is
read, since a replay that broke off is an answer. The last generation of one with no close
may be cut short. **The status is 0 where the line is written**, whatever it says.

**As of 2026-12-29 the verb has read real replays that followed, among them one cut at a
turn, real ones that differed in a word, and one that stopped.** It has read no real one
that differed in a layer, and none that broke off. Those two are held by made-up records
alone.

```graph
node: analysis-a-replay-is-held-to-its-turn
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-replay-is-held-to-its-turn
```

## 18. A game of a benchmark, read from its messages

**`herobench <record>... --run <run>` gives one game of HeroBench as the agent was told it**,
as of 2026-12-30, in `src/herobench.rs`, on the operator's approval of that day. The driver of
the game sends the agent its state as a message and takes one action from each reply, so the
record of the run holds the game. The verb reads those messages, holds no map, asks no server
and reads nothing the driver keeps. **It is the one verb here that knows a game**: it
stands in a file of its own and nothing else reads it. `weaver-analysis-web-contract` section
2.9 holds the lines.

- **A message is read whole or not at all.** It is what came of the last action, the state,
  the task, the places, and a fixed block on how to reply, each line of one form. The parts
  stand in one order, and the lines of the task on what is made, gathered, bought and worn in
  any. A turn whose message holds a line of no form is an `other` line, without its text,
  and spoils nothing beside it. The closing message is one line of its own.
- **The form is named by the digest of the block's fixed lines**, `form` on the `game` line.
  The two lines of the block's example are free, but the second begins `Action: `. **The messages carry no version**, since the
  agent would read it. A driver with another block writes another form, which is `other` until
  it is taught here. The two are held together by a file of messages that the driver's code
  wrote for a made-up task, `tests/fixtures/herobench-messages.ndjson`, held by its digest.
- **No reply is read for its action.** What an action came to is in the message after it, so
  the newest move `waits`. How a reply is read is the driver's rule, and a second copy could
  come to differ from it.
- **A tile that no line names was not told, and the verb says no more of it.** A tile is given
  as `named` by the task or as `stood` on, with what the message says is there. It is new until
  a turn that has its answer was told of it, so one told in a turn with no answer is given
  again. A flush takes no tile away: its line says when the agent's context was emptied.
- **A run that plays on from another holds the messages after its cut alone.** Those before
  it are read from the other run up to the cut, by the reading of section 13's `branch`, and
  each line names its run. A run cut from one that plays on itself is refused, as in section 4.
- **What a person put into the changed message stands apart**, in `beside`, also where it has
  the words of a fact. The message is held against the one that stood there, line by line, and
  one that changes a line of the state is `other`, since the driver plays on with no such. So
  is a closing message in the place of a state, which ends no game. A line of the fixed block
  that stands there a second time is a person's too.

**Each form of a fact line stands in this table**, as of 2026-12-31, and the lines before the
block on how to reply have these forms and no other. The rows stand in the order of a message.
The driver writes them (`facts()` and `last_line()` of its `play.py`), this verb reads them, and
the driver's check of a changed message refuses an added line that has the form of any, as of
2026-12-31 (#137). **A test holds the verb to the table and the table to the driver's own messages**: it reads
the two tables here, so a form is changed in both or the test fails.

| Line | Form | How often | Read as |
| --- | --- | --- | --- |
| last action | `A new game. Nothing is done yet.` | once | `last` |
| last action | `You did: ACTION. It worked.` | once | `last` |
| last action | `You did: ACTION. The game refused it: WORDS` | once | `last` |
| last action | `You did: ACTION. You lost the fight and stand at the start again.` | once | `last` |
| last action | `Your last reply held no action after the word Action:, so nothing was done.` | once | `last` |
| last action | `Your last reply held the word Action: with no action after it on its line, so nothing was done.` | once | `last` |
| last action | `Your last reply held N actions, so nothing was done.` | once | `last` |
| last action | `You asked for more than N at once, so nothing was done.` | once | `last` |
| last action | `Your last reply was cut off, so nothing was done.` | once | `last` |
| last action | `Your last turn ended without its reply, so nothing was done.` | once | `last` |
| last action | `You gave no reply, so nothing was done.` | once | `last` |
| where it stands | `You are at N,N. TILE. Health N. You hold: BAG.` | once | `at`, `seen`, `health`, `bag` |
| what it wears | `You wear: WORN.` | at most once | `worn`, `empty` |
| what it wears | `You wear: WORN. Empty: SLOTS.` | at most once | `worn`, `empty` |
| how it fights | `You attack with NUMBERS. Your damage bonus in percent: NUMBERS. You resist in percent: NUMBERS.` | at most once | `attack`, `bonus`, `resist` |
| the task | `Your task: craft 1 CODE.` | once | `goal` |
| the task | `Your task: win a fight against 1 CODE.` | once | `goal` |
| a monster | `CODE: health N, attacks with NUMBERS, resists in percent NUMBERS. If you win, it gives GIVES.` | any number | `monsters` |
| a recipe | `1 CODE needs NEEDS, made at the CODE workshop, level N.` | any number, mixed | `recipes` |
| what is gathered | `CODE is gathered, CODE level N.` | any number, mixed | `gathered` |
| what is bought | `CODE is bought at the Grand Exchange.` | any number, mixed | `bought` |
| what is worn or used | `CODE is a CODE from level N on, with COUNTS.` | any number, mixed | `items` |
| the levels | `Your levels: COUNTS.` | at most once | `levels` |
| the places | `Places: PLACES.` | once | `places`, `seen` |

The four that are `mixed` stand in one place, in any order among themselves. A word in capitals is
a piece that changes. Four of them are simple. `CODE` is a name of the game: a small letter, and
then small letters, digits and `_`. `N` is a whole number, with a `-` before it where it is
below 0. `ACTION` begins with one of the words `move`, `gather`, `craft`, `buy`, `equip`,
`unequip` and `fight`, and ends at the first stop that has a space behind it. `WORDS` is all to
the end of the line, in the game's own words. The others are made of these:

| Piece | One of | Two of them | Or alone |
| --- | --- | --- | --- |
| `TILE` | `Nothing is on this tile`, `On this tile: CODE`, `On this tile: the CODE workshop`, `On this tile: the Grand Exchange` | | |
| `BAG` | `CODE N` | `CODE N, CODE N` | `nothing` |
| `WORN` | `CODE CODE` | `CODE CODE, CODE CODE` | `nothing` |
| `SLOTS` | `CODE` | `CODE, CODE` | |
| `NUMBERS` | `CODE N` | `CODE N, CODE N` | `none` |
| `COUNTS` | `CODE N` | `CODE N, CODE N` | |
| `GIVES` | `1 CODE` | `1 CODE, 1 CODE` | `nothing` |
| `NEEDS` | `N CODE` | `N CODE and N CODE` | |
| `PLACES` | `CODE at N,N`, `CODE workshop at N,N`, `Grand Exchange at N,N` | `CODE at N,N. CODE at N,N` | |

Where two of a piece are shown, any number of them may follow each other so. The closing message
is a line of the last action with ` The task is done.` or ` The task is not done.` behind it, and
then ` The game is over, and no action is needed.`

**What it cannot say.** Not that the driver wrote a message, since a person can type the same
words: Weaver Web knows the sender. Not which build of the game it was. Not that a tile was
never told where the copy lost lines, so it writes each `break` in its place. Not what an
elision of the context took, which is only a part of it.

**No agent has played a real game yet.** The verb was tried on games of the driver against the
real server with a stand-in for the agent, and gave the state that the server gave.

```graph
node: analysis-a-game-is-read-from-its-messages
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-a-game-is-read-from-its-messages
```

```graph
node: analysis-the-forms-of-a-fact-stand-in-one-table
kind: assertion
tag: perturbation

edge: asserts
from: weaver-analysis
to: analysis-the-forms-of-a-fact-stand-in-one-table
```
