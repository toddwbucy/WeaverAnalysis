# weaver-analysis / weaver-web - contract

**Status:** MERGED. In `main` and the source of truth. **Ratification is not
claimed by the act that lands this text.** Whether it has cleared its gates
is the operator's to say.

**Date filed:** 2026-09-05
**Document ID:** `weaver-analysis-web-contract`
**Editorial:** Per the Working Rules. ASCII, absolute dates.
**Landing PR:** #628

## Parties

- **`weaver-analysis`, the emitter and the only sender.** Its signals reader
  rides the shared drain of issue #408, needs no tap, no lens, and no
  weights, and pairs what every record already carries: the tokens drawn at
  each generated position, the entropy the generation measured, and the
  surprisal where that election stands. It decides what to send from the
  record's content and the elections the record declares, and asks nothing
  of the reader.
- **`weaver-web`, the reader and the only receiver.** It reaches each agent
  over admin-con, and on the ruling of 2026-12-02 it starts the emitter on its
  own host; it lands what crosses in its own store and draws from the store
  rather than from the wire. The browser is a display engine and holds no end of this
  seam. Since 2026-09-26 the crate and its charter live in a repository of their own,
  `toddwbucy/WeaverWeb`, on the operator's ruling of that date, and this page stays with
  its sender. **Every `weaver-web-PRD` and `weaver-web-Spec` citation on this page reads
  against `112bc65`**, the last `main` commit of `toddwbucy/WeaverTools-old2` holding them,
  per Working Process section 1:
  `git show 112bc65:docs/crates/weaver-web/weaver-web-Spec.md`, and
  `weaver-web-PRD.md` beside it.

No third party reaches this seam. **The agent holds no end of it**: the
emitter parses a finished record Weaver Web hands it, outside the agent, and
nothing on this seam reaches the harness, the SPU, or the model.

**This seam crosses a process boundary on the Weaver Web host**, on the Loop page
design the operator ratified on 2026-12-02. Weaver Web starts the emitter as its own
program on the Weaver Web host, **names the ask in its arguments and its copies by their
paths, or gives one copy on standard input**, and **the emitter answers on standard output**. The emitter never touches the
appliance. Earlier text had the emission leave over a socket the reader consumes, per
`weaver-web-Spec` section 3; the seam record, in `weaver-analysis-PRD` section 1, keeps its
`socket` tag, the graph
vocabulary holding `socket` and `link` alone, until the graph is maintained again at
release. It is the second of the reader's two seams, section 7.3's. What
separates it from the gate is what crosses: the gate carries this crate's
own turn out and the answer back, where this seam carries a finished
record of work the crate did not run. **And what separates it from the gate
in the graph is who signed.** Both parties to this page are crates and both
hold a `party` edge, so this pair is checkable from either end. The gate's
page names one crate and signs the world in prose, the graph carrying no
node for a principal outside the program, so as of 2026-09-16 it is the
`via` of no seam record and that boundary is a seam holding no seam edge.

**The emitter initiates and the reader never asks**, so this seam's record
runs `from: weaver-analysis`, corrected on 2026-09-05: it had run from the
reader, disagreeing with this contract's own name under the Document Format's
rule that the initiator is named first. Its tag was `stream`, which is
outside that document's seam vocabulary of `socket` and `link`.

**Neither party asks, so this page says which charter declares the seam.** The
Document Format's branch for a seam with one asking party has no unique answer
where there is none, exactly as it has none on an organ channel, and a question
its branches do not reach is settled here rather than reasoned around in a
charter, per that document's section 7. **The initiating side declares**, which
is where the corpus already puts the other seam this emitter holds, per
`weaver-agent-PRD` section 6 and `weaver-diagnostic-PRD` section 6. So the
record is `weaver-analysis-PRD` section 1's as of 2026-09-16, and the reader's
charter carries none. Nothing about the boundary moves with it: the parties,
the direction and the process boundary are what the sections below state.

```graph
node: weaver-analysis-web-contract
kind: document

edge: party
from: weaver-analysis-web-contract
to: weaver-analysis

edge: party
from: weaver-analysis-web-contract
to: weaver-web

node: weaver-web
kind: crate

edge: parent
from: weaver-web
to: WeaverTools
```

**The reader's node is declared here since 2026-09-26**, its charter having left this
repository with the crate for `WeaverTools_Project/weaver-web/` (destination commit
`f2f01d8`) on the operator's ruling of that date. A contract whose party lives outside
the repository declares that party's node and its one parent edge, per the Document
Format section 3: the crate's place in this graph's domain tree is a fact of this graph,
so the edge the charter carried stays here, and the party edge above and the seam edge
`weaver-analysis-PRD` section 1 draws point at a node a document declares rather than
dangling.

## Vocabulary

Every contract names the vocabulary it depends on, grouped by where it is
defined, and a group is stated even when empty.

**From `weaver-spu-Spec` section 6.** The **entropy** at a decode position
and the **surprisal** of the token drawn there, both in bits, defined there
and drawn here rather than restated. **The election** that decides whether a
surprisal is measured is the declaration's, per the same authority. The
**input** and **output token identifiers**, the turn's delta and the drawn
tokens, defined there since 2026-09-05.

**From `weaver-spu-Spec` section 3.** The **weights hash**, the record's
identity of the artifact, BLAKE3 over the canonical manifest that section
states, and its **sentinel**, the empty string a hash that could not be
computed reports.

**From `weaver-trace-PRD` section 3.1.** The **`model.measurement`** event
and its members, the output token identifiers, the entropies, the
generation's perplexity, and where their elections stand the surprisals.
The **`model.output`** event and its resident count and capacity as the
generation closed. **`model.field`** and its ranked candidates, which this
seam does not carry and which section 6 names as the other reader's.
**From `weaver-trace-PRD` section 2.1 and `weaver-trace-Spec` section 1**, the
**session**, the identity the runs share, carried on every line's envelope, and the
**run** and its ending at `unload` or at process death per that charter's section 4.3.

**From `weaver-trace-Spec` section 3.** The **`load`** event and the members of its
elections this seam carries: the **field** election's depth, the **lineage** with its
parent, its run and its `through`, which is a turn, and the **stack**, the organ
binaries admin started keyed by name with their sha256. The **`model.request`** event
and its **effective sampling**, which the reader's row splits into a seed and a sampler.

**Defined since 2026-09-05.** That section tables the measurement's members,
and the two section 3 reads were defined at issue #461: the token
identifiers by `weaver-spu-Spec` section 6 and the resident count by
`weaver-types-Spec` section 4.4 with that Spec's section 4 for why it
includes the terminator. This contract's first draft rested on the members'
names and asserted an arithmetic the records refuted, which is why the
definitions were asked before the ask was restated.

**From `weaver-analysis-PRD` section 3.** The **deposit**, what the operator keeps
beside a record, and the two members of it this seam reads: the **device model**, which
that section's licence clause already bounds a report's claims by, and the **code
identity**, its repository commit by hash, toolchain and driver by pinned version, and
engine libraries by sha256. **This group did not exist until 2026-09-09** and the
members crossed nothing before it.

**From `weaver-analysis-Spec`.** The **drain** of section 5, one for the
class with readers above it, and the **signals reader** that rides it.
**That reader's clause landed 2026-09-05 at issue #451**, and this contract
draws its behaviour from there rather than restating it. Section 8 carries
what this contract owes when that clause lands.

**From `weaver-web-Spec`.** The **position**, the **run**, and the **turn**
of section 2.1, which are the store's address, and the **recorded query** of
section 2.6.

**From `weaver-diagnostic-PRD` section 4.** The **certified** close of a
replay bracket, which is the licence a diagnostic reading needs and a
serving reading does not.

**Defined here.** Three nouns, since 2026-09-09. **The record's digest** of section 2.2,
sha256 over a run's own lines as the emitter drained them, and what makes a run whole
for it: no other document holds it, the trace charter's section 4.3 saying in as many
words that the record carries no checksum. **The seated prefix's length** of section
2.2, the resident length before the run's first turn's input as the emitter derives it
from the first generation: the SPU records the figure at open per its section 4.2 and no
event carries it, per the trace charter's section 3.1, so the derivation that recovers
it is this contract's. **The task's verdict** of section 2.2, the predicate the task
answered, whether it held, and the ratio over its denominator as its two terms, which
`weaver-trace`'s `score` kind carries since #707 on issue #523 and whose shape is fixed
here, amended 2026-09-26 when the reader first read it. This contract is the authority
for all three, and `weaver-analysis-Spec` section 5 and `weaver-web-Spec` section 2.2
cite them here. Every other term above has one authority already, and this contract
states what crosses of them and defines none.

## 1. What this contract governs

**The shape a front end graphs from.** The emitter's output today has a
command line's shape, points on one stream and summary on another, and a
shape a view may rely on is a fact between two crates rather than inside
one. This contract names it.

It governs one direction. The emitter sends and the reader receives, and
the reader never asks the emitter for anything: what it wants more of, it
gets by reading a different record or by an act on the emitter's own
charter. **Starting the program and handing it a copy is the invocation, not an
ask**: the reader chooses which reading to start and on which copy, and what the
emitter then writes is what this contract states, unchanged by anything the reader
sends. A mark is the one exception: a person's words go in with it and come back in its
line (section 2.8).

**What it asked the emitter for when it was written has landed**, named in section 3, each on
the summary stream: the two counts per generation, the weights hash, the record's session and
digest, and the seated prefix's length.

## 2. The traffic

**Two streams, and they stay two.** The per-position series and the
per-generation summary are separate, because they are indexed differently
and because a reader that wants one rarely wants the other at the same
grain.

### 2.1 The series

One entry per generated position, carrying:

```text
turn        the turn key, where the record carries one
ordinal     the position's index within its generation, zero-based
token       the drawn token's identifier
entropy     the distribution's entropy in bits, or absent
surprisal   the drawn token's surprisal in bits, or absent
```

**The position is not a member of this entry.** It is derived by the reader
from the summary's two counts, per section 3, and stored beside the entry
rather than carried on the wire.

**The token identifier crosses and its surface text does not.** Detokenizing
is the reader's, because the tokenizer that answers it is the artifact's and
this seam carries the artifact's identity, on the summary, and never the
artifact. **The text crosses at the grain the record holds it instead**, as of
2026-12-10 on this repository's issue #10. Each generation's text rides the summary as
`emission`, per section 2.2, and **the run's text rides the `transcript` reading**: each
message's `role` and `content` and each generation's `emission`, as the record spelled
them, one line each in landing order, each generation line carrying `generation`, its
index among the summary's entries for the run. A reader shows the turn's text above its
series by joining on the run and that index, with no alignment of tokens to characters.
As of 2026-12-22 a generation line also carries its measurement's `input_count`,
`prefill_ns` and `decode_ns`, and the context's `resident`, `resident_before` and
`residual`, printed and never judged (`weaver-analysis-Spec` section 5). The summary's
entries do not move. As of 2026-12-24 every line that names a turn that is not a loop's
carries `turn_kind`: `wind_down` for the turn the harness runs for itself at an unload,
and `unsettled` for a turn the record does not settle, which is a run's last turn where
the record does not say which of the two it is, and an earlier turn in the wind-down's
shape that another turn follows (`weaver-analysis-Spec` section 5). As of 2026-12-30 a turn
that names the request it was opened by is never `unsettled`. **Its absence means
a loop's turn, or a replay's, or a line that names no turn, or an emitter older than
this clause.** The `runs` reading tells the last apart: an entry of a serving run
carries `loop_turns`, `wind_down_turns` and `unsettled_turns` beside `turns`, always all
three, and they sum to it.
The record carries the drawn tokens as identifiers and each generation's text whole, and
this series gives no text of a token. Where the record holds each token's length,
`output_token_bytes`, `chat --unsure` and `replay-result` cut the text by it (section 2.8).

**A break in a run's file is a `transcript` line of its own, as of 2026-12-21.** It
stands at the break's place, carrying `run` and `break`: the break as the header's
`feeds` names it (section 2.4). Its `kind` is `break`, and it has no `sequence`, since
no event stood there. No line joins a turn across it. The numbering of section 2.2's
entries holds across a `gap` as it stands. A generation whose `model.measurement` a
`gap` took has no entry, and its line no `generation`, as for any measurement that never
landed. One whose `model.request` a `gap` took keeps its entry, with the request's
members absent. So `generation` still joins the two readings. Its absence means a copy
with no break, a bare record, or an emitter older than 2026-12-21. **After one, a held
turn's `released` or `refused` line may stand with no `held` line before it, or a `held` with
no end**, as of 2026-12-31: that line was lost. Until that date the run was refused.

### 2.2 The summary

**One entry per measured generation, in landing order**, carrying its turn
where the measurement names one, its perplexity where the record holds one, **the
resident count at the generation's close beside the count of output tokens**, which are what
section 3's conversion reads, and **the weights hash the generation's
measurement carries**, the record's identity of the artifact per
`weaver-spu-Spec` section 3, spelled as the record spelled it. As of 2026-12-24 an entry
carries `turn_kind` too, on the terms of section 2.1's transcript line.

**The weights hash is per generation on the wire and once per run in the
reader's row.** A run admits one artifact, so its generations agree. **The emitter refuses
the whole reading of a run whose generations disagree** on the weights hash, the session or
the declared sampling, and names the run. **The sentinel crosses as the empty string it is**:
a hash the SPU could not compute is a fact of the record, distinct from a
measurement carrying no member, which crosses absent, and a reader that
folded the two together could not tell a failed identity from an older
record.

**The record's session and the record's digest cross the same way: per
generation on the wire and once per run in the reader's row.** The session is
the envelope's `session` every line of the record carries, per
`weaver-trace-Spec` section 1, spelled as the record spelled it, and it is
the identity the run's session shares with the runs before and after it,
which `weaver-web-Spec` section 2.2 stores so a session's runs are readable
as a family. The digest is sha256 over the bytes of the run's own lines as
the emitter drained them, each line with its terminating newline, in the
order they were read, spelled as lowercase hex, so a reader holding the
record can recompute it and a row can be checked against the record it
descends from. **Every line names a run, and a line belongs to the digest
of the run it names**, the envelope's `run` being a required member per
`weaver-trace-Spec` section 1, so two emitters over one file agree. **A
run's generations
agree on both, and a run whose generations disagree is a defect the reader
names.** **The digest is present only for a whole run, and a run is whole
when its `unload` landed and the drain began at or before its `load`.** A
run that ended at process death has no `unload`, per `weaver-trace-PRD`
section 4.3, its queue's tail forfeited, and an emitter that drained every
line that exists has still not drained the run, and a drain that opened
after the run's first line saw a suffix. In both the digest is absent, so an
absent digest says the emitter could not vouch for the bytes rather than
vouching for the bytes it happened to see, and the reader's refusal on a
mismatch never reads a digest of a truncated record as a digest of the
whole. The session is absent where the record predates the envelope's
session member and never otherwise.

**Read from a run's file in Weaver Web's store, a run is whole only where the copy also
holds both its `run` line and its `end`, and no break anywhere in that run's file**, as of
2026-12-21
(`weaver-analysis-Spec` sections 2 and 5).
- **The breaks:** any the header's `feeds` names (section 2.4), a `gap` and a
  `malformed` line among them.
- **The digest's bytes:** each `event` body whose envelope names the run and no other,
  each with its newline. Those are the worker's lines byte for byte. So a whole run's
  digest is the one its bare record gives, and a row keyed by it keeps its key across
  the change of road. One edge stands apart: a bare record whose last line has no
  newline hashes that line without one, while the same event from a run's file carries
  its newline, so the two digests of that run differ.

**The seated prefix's length crosses the same way: on every generation's entry, and once
per run in the reader's row.** It is the resident length before the run's first turn's
input, the position that turn's input begins at, which `weaver-spu-Spec` section 4.2 has
the open record and no event carries as a member, per `weaver-trace-PRD` section 3.1.
**The emitter derives it from the run's first generation and from nothing later**: the
closing count less the drawn tokens, less the terminator, less the count of that
generation's input identifiers, the input being the turn's delta with the prefix outside
it per `weaver-spu-Spec` section 6, so what remains is the prefix and only the prefix.
**It is present only where the drain began at or before the run's `load` and the run's
`unload` landed**, the first because a
drain that opened later would take some later turn's floor for the prefix and name a
wrong position with a right-looking number, and it is absent where the first generation
carries no closing count or no measurement, each member absent on its own terms. A
restoring run's prefix includes what the load restored, per `weaver-coordinator-Spec`
section 8, and the figure says so by being larger, which is what a whole-run arm's
branch position needs it to say. Every entry repeats it as every entry repeats the
weights hash, so a run's generations agree on it as they do on the session, and a run
whose entries disagree is the defect the reader names.

**The run identity crosses, and it is the one member every row the reader writes is
keyed by.** It is the envelope's `run`, which every line of the record carries per
`weaver-trace-Spec` section 1 and which the emitter already reads to refuse a second
run's close. Until 2026-09-09 the emitter held it and rendered it nowhere, so a reader
keyed every row by a run the wire never named.

**An absent run identity is an emitter older than 2026-09-09 and never a run without
one**, per section 7's rule for an added member. Every record carries the member on
every line, so the emitter cannot fail to find it, and a reader meeting an emission
without it is meeting the emitter that did not send it. **Such an emission is not
ingestible and the reader says so naming the emitter**, because the run identity keys
every row it would write and there is nothing to key them by. **An absent effective
sampling is the same case at a lower cost**: the reader writes no run row for that run,
the sampler being a condition the row is not a row without.

**What the run ran under crosses beside it, per generation on the wire and once per run
in the reader's row**, which is the weights hash's own rule at the head of this section
and the rule the record's session, its digest and the seated prefix's length already
cross under. Every entry repeats every member it has, and **a run whose entries disagree
is the defect the reader names** rather than a run with two conditions, exactly as for
the four before them. **The rule reaches what a run can agree on and no more**, and two
of these cannot.

**The effective sampling agrees on its declared members and never on the derived seed.**
`weaver-spu-Spec` section 8.5 has each generation draw from a seed derived from the
declared one, the turn's reference and the ordinal, and `model.request` records that
derived value per generation, so **every run of more than one generation disagrees on
the sampling block by construction**. The reader compares the declared members and takes
the derived seed for what it is, a per-generation fact riding a per-run member.

**The task's verdict is authored at the run's close and agrees with nothing.** Every
generation but the last has none to repeat, so the agreement rule would name a defect on
exactly the runs the member exists for. **It crosses on the entry for the generation the
close names**, once, and a second entry carrying one is the defect instead. Each member
is absent on its own terms and never defaulted:

- **the effective sampling**, as `model.request` carries it per `weaver-trace-Spec`
  section 3, spelled as the record spelled it, from which the reader takes both the
  sampler and the seed it names
- **the field election's depth**, the `load` event's `field` election, absent where the
  election did not stand
- **the lineage**, the `load` event's parent session, the run the cut falls in and
  `through`, the turn the holdings stop at, present only where the session stood from a
  record. **`through` is a turn and never a position**, per `weaver-trace-Spec` section
  3, so a reader that wrote it where a branch position is expected would name a place in
  the parent's tape that the number does not mean
- **the device model**, which the operator's deposit names per `weaver-analysis-PRD`
  section 3 and which the licence clause already bounds this emitter's claims by
- **the code identity**, which has two sources and the reader's row joins them into what
it calls the engine at build grain. **The record holds the organ binaries**, the `load`
event's `stack` keyed by binary name with its sha256, which `weaver-trace-Spec` section
3 put there so a record is sufficient for its own conditions without a deposit beside
it. **The deposit holds the rest**, the repository commit by hash, the toolchain and the
driver by pinned version, and the engine libraries by sha256, per `weaver-analysis-PRD`
section 3. **The record is the authority for the organ binaries** where both name them,
the `load` event carrying them since 2026-09-06 for this reason, and that charter's own
list moves with this act. **The record's runner rides beside them, as of 2026-12-21**:
the `load` event's `runner`, `interpreter` and `tree_sha256`, crosses whole as the
record spelled it, in the code identity as `runner`, present only where the record
carries one. The member is the operator's approval of 2026-12-21. WeaverAgent writes
it, and `weaver-trace-Spec` section 3 carries it. Its absence means a run with no runner, or an emitter older
than 2026-12-21. **A `load` that calls it `shell_con` crosses as `runner` too, as of
2026-12-30**: the program's later name for the same two facts. An emitter from before that
date leaves the member out for such a record
- **the task's verdict** where the record carries one, the predicate the task answered,
  `passed`, whether it held, and `ratio`, the run's `measured` count over the task's
  `denominator`, per issue #523. **The ratio crosses as its two terms and never as a
  quotient**, as the record carries it, so no rounding enters between the record and
  the store, and a task that supplies no denominator sends no ratio

Added 2026-12-02, each optional at the read per section 7 and spliced as the record
spelled it:

- **`engine`** and **`device`**, the generation's `model.measurement` members of those
  names: the backend with its build and each library's sha256, and the devices the
  generation ran on. **Where the record carries them they stand in place of the
  deposit**: a recorded `device` stands the deposit's device model down, and recorded
  `engine.build.libraries` stand the deposit's engine libraries down, each alone. Their
  absence means the measurement did not carry them, which is every record written
  before the SPU named them, and the deposit then answers as below.
- **`emission`**, the generation's text as its `model.output` spelled it, and
  **`invalid_utf8`**, that event's mark of the bytes the decode replaced, so a reader
  without the tokenizer can show what the generation said (WeaverAnalysis#10). It is
  per generation and is not the turn's `message.assistant`. Its absence means the
  generation's `model.output` is not in the record, or the emitter predates
  2026-12-02. No text of a single position crosses on this stream.

**The names on the wire**, written down on 2026-12-31. The line holds `positions`, how many
points the series has, `with_entropy` and `with_surprisal`, how many of them carry each, and
`generations`, the entries. Every entry holds `output_count` and `run`, and `turn` where its
measurement names one. Each of the others is absent on its own terms:

| Member of an entry | What it is |
| --- | --- |
| `turn_kind`, `perplexity`, `weights_hash`, `session`, `lineage` | as named above |
| `resident` | the resident count at the generation's close |
| `digest` | the record's digest, of a whole run |
| `prefix_length` | the seated prefix's length |
| `effective_sampling`, `field_depth` | the generation's sampling as its request spelled it, and the depth of the field |
| `device_model` | the deposit's device model |
| `code_identity` | `stack` and `runner` from the record, and `commit`, `toolchain`, `driver` and `engine_libraries` from the deposit |
| `engine`, `device`, `emission`, `invalid_utf8` | as named above |
| `verdict` | `predicate`, `passed`, and `ratio` with `measured` and `denominator` |

A deposit is one JSON object with `device_model`, `commit`, `toolchain`, `driver` and
`engine_libraries`, a digest for each library's name.

**What the record does not hold is read from a deposit the caller names**, on the
operator's ruling of 2026-09-09. The device model is the deposit's whole, and the code
identity is the deposit's but for the organ binaries the record carries. **The deposit
is named by the invocation and never inferred from the record's path**: a bare record
arrives on standard input with no filesystem sibling to look beside, and a run's file
stands where Weaver Web's store keeps it. So a rule that said beside the record would
name nothing on the one road and the wrong place on the other.

**Where the caller names no deposit the device model is absent and the code identity
carries only what the record held.** A run whose silicon nobody recorded is a real run
and the store holds it saying so, which is why the reader's columns for both are
nullable. A default would say the run ran on hardware nobody observed, and a refusal
would make every record drained without a deposit unreadable, including every record
written before deposits were kept.

**The task's verdict has a producer since #707 and a reader since this act**,
2026-09-26. `weaver-trace` carries it as the `score` event, authored at the run's close
by the task through the seat, and the emitter reads that event and places it on the
entry for the generation the close names. **This clause fixed the shape before the
producer existed and is amended by the act that first read it**: the trace carries
whether the predicate held beside its name, which the earlier words "the predicate the
task answered" held in reading and did not spell, and the ratio as its two terms rather
than a quotient. No emitter had sent the member in its earlier reserved shape, so no
reader meets the change, and a record written before #707 carries no verdict. The web
half of this change, the store's reading of the member, is the web repository's since
#689.

**The entry does not depend on the perplexity.** A generation whose record
carries none still carries its counts, because the residency is what a store
keyed by position converts from and it is owed whether or not a perplexity
was taken. **Each member is absent on its own terms**: a perplexity the
record does not hold, a resident count no `model.output` reported. An entry
keyed to any one member's presence would drop the others where they are
still wanted, which is the same absent-not-empty rule section 3 states for
the series applied one grain up.

**An absent resident count costs the reader its positions and not its
entry.** The entry still lands, carrying the turn, the output count, and
the perplexity where one was taken, and what the reader cannot do is form
the address section 4 requires for that generation's points. The summary
says what the record held either way, and a consumer reading it can tell a
generation it could not address from one that was never measured.

**No entry is ever synthesized from the series.** The output count is the
generation's drawn tokens as the record spells them and not the length of
what this seam happened to carry, so a truncated or partially ingested
series never changes what a summary entry says.

### 2.3 The record's own facts ride beside both

**The opening kind and the bracket outcome**, which are how a record says
which record it is and whether its bracket closed certified. **They cross once per run,
as the header's `facts` member of section 2.4**, as of 2026-12-10 on this repository's
issue #11, so they ride the first line beside the summary and ahead of the series. Each
entry carries:

- **`run`**, the run it describes;
- **`opening`**, the kind of the run's first event as the reading drained it, where that
  is an opening kind: `load` for a serving run and `replay.opened` for a diagnostic one.
  Absent where the drain began after the run's opening and so saw no opening;
- **`bracket`**, the `outcome.kind` the run's first `replay.closed` stating a recognized
  one carried, `certified`, `diverged` or `abandoned`, where that close was drained. A
  later close for the run neither replaces nor clears it, which is the close a reading
  of the run answers by. Absent otherwise: a run opening with `load` has no bracket, and
  a run opening with `replay.opened` and naming no `bracket` either never closed or
  closed stating no recognized outcome. The reader treats both as not certified.

Section 5 states what the reader owes on them.

### 2.4 The header rides every reading's first line

Added 2026-12-02, optional at the read per section 7. **The first line of every reading
the emitter writes carries one member more, `header`, first in its object.** No other
line carries it. For `signals`, that line is the summary of section 2.2, so the series
and the summary keep every member they had, and a reader built to the earlier wire reads
them where they were. The header carries:

- **`verb`**, the reading that wrote the lines.
- **`emitter`**, `weaver-analysis/` and the crate's version. As of 2026-12-30 the version
  names its build: behind it stand a `+` and the first twelve or more digits of the commit it
  was built from, and `.changed` after them where the sources were not that commit's. **With
  no `+` the build knows no commit**: it was made outside a checkout of this repository, as
  from an archive, or by an older emitter. A reader compares it whole, as the name of a
  build, and takes no order from it.
- **`records`**, one entry per input in invocation order, each its `sha256` and its length
  in `bytes`. Present only where every input was read to its end before the first line:
  a reading that writes as it drains, or stops before its input ends, cannot vouch for
  bytes it had not seen. A reader that needs the copy's identity then takes it from the
  copy it holds.
- **`runs`**, the runs the reading covers, where it names them.
- **`facts`**, as of 2026-12-10, the record's own facts of section 2.3, one entry per run
  the header names, in that order, or per run the reading drained where it names none.
  Present on every reading of a record but `field`, which writes its first line before it has
  drained its input. Its absence means an emitter older than 2026-12-10, or a `field`
  reading.
- **`feeds`**, as of 2026-12-21, one entry per input in invocation order, naming its form
  and what the feed's envelope showed (`weaver-analysis-Spec` sections 2 and 5):
  - `form`, `feed` for a run's file from Weaver Web's store or `record` for a bare
    record. A bare record's entry carries nothing more.
  - `first` and `last`, the feed numbers of the copy's first and last feed lines,
    `first_prev`, the first's `prev`, and `last_hash`, the sha256 of that last feed
    line, whether or not it is an `end`. That is the last line in order: a line past it
    that is no feed line, a repeat, out of its place, another run's or partial is said
    as its break and is never the last.
  - `end_hash` and `end_reason`, the sha256 of the run's `end` line and its `reason`,
    where the copy holds the `end`.
  - `started`, `on_full` and `buffer`, as the run's `run` line names them.
  - `unknown`, the count of bodies the emitter does not know.
  - `breaks`, each with its `position` in the copy, its `line` where the line holds a
    feed number, its `kind` and its `sentence`, and an `after_end` with its `count`. The
    kinds are `not_feed`, `skip`, `repeat`, `order`, `chain`, `feed_line`, `unparsed`,
    `gap`, `malformed`, `partial`, `suffix`, `run_line`, `after_end` and `second_run`,
    as `weaver-analysis-Spec` section 2 names them and spells their sentences. A copy
    whose run's `end` was not in it says so by `end_reason`'s absence, not by a break.

  Present where `records` is. Where it is not, the same member rides a closing line of
  its own, the reading's last, whose one member is `feeds` and which carries no
  `header`. Each of its entries adds `drained`, the last line number the reading drained
  of that input, absent where it drained the input to its end. The reader compares these
  against its own catalog: the emitter reports and judges no join. Its absence means an
  emitter older than 2026-12-21.

Its absence means an emitter older than 2026-12-02. A reader may refuse an emitter it
does not know by `emitter`; the contract does not require it to.

### 2.5 A conversation, exchange by exchange

Added 2026-12-28. **The `chat` reading gives a conversation as one line per turn, over
every run it is given**, for a page that shows a chat and lets a person mark it. Its
shape is `weaver-analysis-Spec` section 13: each line's `line` is `run`, `exchange`,
`between` or `break`, and a reader passes over one it does not know. The members of a
record are spliced as the record spelled them.

- **A turn is named by `run` and `turn`, and tied to its record by `turn_sha256`**, which
  is absent where the copy does not hold the turn whole.
- **Each of the `steps` says when it was**, added 2026-12-30: `wall_ms`, the envelope's own,
  in milliseconds since 1970 as the record spelled it. It is when the event was recorded, by
  the clock of the agent's machine, which may be set back, so `sequence` and not the time
  gives the order. **Absent, the record holds no time for that step**, or the emitter is older
  than the member, and never that it took none. A `between` line has its `wall_ms` beside its
  `step` and not in it.
- **Look a recalled line up by `returned` of the `recall`, never by the `loop.ask`**, added
  2026-12-31. `returned` names the run that wrote each line and its `sequence` there. The `value` of
  the `loop.ask` holds what the loop was given, and in a run that plays on it has the new run's
  name beside the source's `sequence`, so that pair names no line, or another one.
- **`omitted` on a `recall` step, added 2027-01-01, says that the loop was not given all of the
  conversation**: `{"turns":n,"events":n}`, the older turns that did not fit and their events.
  `count` and `returned` tell of what came. A `count` of 0 with `omitted` beside it is a newest
  turn too large and not an empty conversation. **Absent, nothing was left out**: an agent
  from before the member gave the whole answer or none. A page that shows what the loop was given says so,
  since a cut history otherwise looks like a short one.
- **A `fault` step has the `account` that the record holds, whole, added 2027-01-01.** It is
  what the part of the agent that met the fault said of it. Its members differ by `case` and by
  agent, so a page shows one that it does not know by its name and its value. The ones to look
  for, each absent where the record does not hold it:

  | Member | What it says |
  | --- | --- |
  | `organ`, `name` | the part that failed, and which one where there are several |
  | `reason`, `why`, `death`, `service-ended`, `failure`, `detail` | what went wrong, in the agent's words |
  | `last_word` | the last line that a part wrote before it ended: a text, or an object |
  | `ask`, `bytes`, `bound` | on `state_answer_past_bound`: what the agent's state was asked for, the size of the answer and the most that fits. That ask had no answer, and the fault is not that state was lost |
  | `lost`, `first_missing` | on `state_lost`, as `state_lost` on the `run` line |

- **A `refusal` step has `name`, `code` and `detail` too, added 2027-01-01**: `name` is the
  further model that refused, on the seam `consult`; `code` is the word of a refused
  `placement`; `detail` is the agent's sentence on the seams `placement`, `input`,
  `recall_request`, `protocol_repair` and `instruction`. On the other seams the reason is in
  `refusal`, which a page reads as it did.
- **Which of them can hold a path of the operator's machine.** On a fault, any text in `account`
  can, and `last_word` and `reason` are the likely ones, since a program that broke often names
  its own file. The `account` of `state_answer_past_bound` and of `state_lost` cannot. On a
  refusal, `detail` can, and so can a text inside `refusal` on the seam `lifecycle`. `case`,
  `seam`, `code` and `name` cannot. The program takes no path out. A page that others than the
  operator read hides these texts from them.
- **What was typed is `request`**, by a person where the line carries no `turn_kind`. The
  steps' `added`, `around` and `part` say which blocks of a user message are not it.
- **An absent `text` in `prompt` means the inputs do not hold the words**, and not that
  there were none. **In `answer` it means that, or that the turn is not `whole`**, where
  the output the close names cannot be told and the words may stand among the `steps`.
- **`runs_not_held` on the `run` line, added 2026-12-30, names the runs to hand over for the
  words that `prompt` lacks**: a list, each run once, as on a refused plan (section 2.8). It
  stands where a text is missing and the record names the run that holds it, and so it may
  stand where the line has no `prompt`. Absent where a `text` is missing, the record names no
  run, the run it names was given and lacks the words, or the emitter is older than the
  member.
- **`rendered` on a `model.request` step is what that ask put in front of the model anew**, told
  here 2026-12-30, and not all that it was shown. It is so where the record labels it
  `turn-delta`, as the real records read for this do. The standing instructions then stand in
  front of it and are named by `prompt` on the `run` line, and what earlier turns of the run
  said may stand between. **A page cannot build all that the model was shown from one turn
  alone**: from the `prompt` of the `run` line and each `rendered` of the turn's `steps` it can
  show the instructions and what this turn added, and it says that earlier turns may stand
  there too.
- **`output` in `answer`, added 2026-12-29, is the sequence of the `model.output` step that
  is the answer**, where the model gave it. `decode` counts what the loop asked for and not
  the steps: a decode that used tools has several outputs. A page finds the answer among
  the steps by `output` and never by counting to `decode`. Absent, the record does not say
  which it was, or the emitter is older than the member.
- **`ran_on` on an exchange, added 2026-12-30, says what the model's outputs ran on**: a list
  with one entry for each different setting, in the order used. `outputs` holds the sequences
  of the `model.output` steps that it gave. **The answer's entry is the one whose `outputs`
  hold `answer.output`**, and not the first: a loop may choose anew for each ask. With no
  `answer.output` no entry is the answer's. Beside it stand:
  - `model`, the name of its file without its folders, with its ending;
  - `temperature`, as the record spelled it. It is a number of 32 bits written out as one of
    64, so 0.7 may stand as 0.699999988079071;
  - `adapter`, with its `name` and its `scale`. **`null`, the record says that no adapter was
    loaded. Absent, the record says nothing of one**, which is not that there was none. At a
    `scale` of 0 the base model alone wrote, though an adapter was loaded.

  Each absent, the record does not name it. `ran_on` itself is absent where the turn holds no
  output, with `--brief`, or where the emitter is older than the member.
- **A `flush` step is a cut of the model's working memory by the loop**, told here 2026-12-30,
  and the record gives no cause. `resident_before` and `resident_after` are the tokens that
  stood before and after, so a page says that it was cleared only where `resident_after` is 0.
- **A side talk is told in both runs, added 2026-12-31.** An agent may set its run aside, let a
  person talk on from one of its turns in a run of its own, and then go on.
  - **On the side talk's `run` line stands `beside`**, the name of the run that waited, with
    `built_from` as on any run that plays on. Absent, no run is said to have waited, or the
    emitter is older than the member. A run with `built_from` and no `beside` was played on by itself.
  - **In the run that waited stand two `between` lines.** The `step` of the first has the `kind`
    `fork.opened`, with `run`, the side talk's, and `source`, the `session`, `run` and `through`
    that it was cut from. The second has the `kind` `fork.closed`, with `run`, `outcome` and
    `lost`. `through` is a number, and the turn it names is `t-` and that number.
  - **`outcome` has a `kind`**: a word of `replay.fed`'s `outcome`, as `certified`, or
    `stopped`, or `context_kept`, which means that the side talk could not be opened and that
    the agent still had its context. A page shows a word it does not know as it stands.
  - **`lost` is the number of lines of the side talk's record that were not kept.** Where it is
    not 0, the page says so, since the side talk's own copy may then lack its end.
  - A `flush` step between the two says that the agent's context was emptied for the side talk.
  - `fork.opened` with no `fork.closed`: the agent's process ended while the talk stood, or it
    still stands.

  ```
  {"line":"run","run":"<side>","built_from":{"parent":"<session>","run":"<own>","through":2},"beside":"<own>",...}
  {"line":"between","run":"<own>","wall_ms":1797758101000,"step":{"kind":"fork.opened","sequence":"16","run":"<side>","source":{"session":"<session>","run":"<own>","through":2}}}
  {"line":"between","run":"<own>","wall_ms":1797758102000,"step":{"kind":"flush","sequence":"17","resident_before":812,"resident_after":61}}
  {"line":"between","run":"<own>","wall_ms":1797758163000,"step":{"kind":"fork.closed","sequence":"18","run":"<side>","outcome":{"kind":"certified"},"lost":0}}
  ```
- **`text_unmatched` in `answer`, added 2026-12-28, is `true` where the close holds words
  for a loop's reply that are not its digest's**, and absent otherwise. The words are not
  given: a page says so and shows none.

- **`rows_shown` on a `query` step and `model_asked` on an exchange** say what the record
  proves of what the model was shown (`weaver-analysis-Spec` section 13.1). `no` means
  not found after the search, and not that a row was not shown. An entry has no `cell`
  where the row holds several texts and none is known to be the one shown.

- **`state_short` on an exchange, added 2026-12-28, is `yes` or `unknown`** where the
  agent's state lacked events of its record while the turn ran, or may have, and
  `state_lost` on the `run` line names the loss (`weaver-analysis-Spec` section 16).
  **Its absence means that nothing says so**, or an emitter older than the member. A page
  should show it beside such a turn, since a search that found nothing there does not say
  that nothing was there.

- **A row of the agent's tables that its loop added, changed or removed is a step, added
  2026-12-29**: `state.append`, `state.change` or `state.remove`, with `table`, `values`
  and, for the last two, `before`, the whole old row. **`landing` says what came of it**:
  `landed`, `refused` with the word under `refused`, or `unknown`. A page must not show a
  change as made by its step alone, since the record stands before the change is tried.
  Absent, the record does not say. `transcript` carries the same `landing` and `refused`
  on its lines of these kinds (`weaver-analysis-Spec` section 8.9).
- **`capped` on an exchange, added 2026-12-28, is the number of times the agent's loop may
  ask the model in one turn**, where it asked once more and was turned away. The turn's
  `reason` is `capped` where it then gave no reply, and its `close` is `clean` where it
  gave one. Absent, nothing says that the limit was met.

- **`no_mark` and `no_replay` on an exchange, added 2026-12-29**, say why a turn takes no
  mark, and where the turn itself shows that it cannot be replayed. Each holds a `reason`
  (`not_ended`, `not_whole` or, for a replay alone, `run_plays_on`, `not_asked` or, as of
  2026-12-31, `runs_overlap` or `context_not_known`, or, as of 2027-01-01, `further_model`) and the `words` for a person. `no_mark` stands exactly where
  `turn_sha256` does not. Both absent, nothing on the turn speaks against either, or the emitter is older than the members.
- **`--run`, `--turn` and `--brief`, added 2026-12-29**, ask for one run, for one turn of it,
  and for a list: with `--brief` an exchange carries no `steps` and no `ran_on`, and its
  `answer` no `text`.
  `steps` stands on every other exchange, so its absence means `--brief`.

It is a new reading, and no line, member or status of an earlier one moves with it.
`--text` writes a page for a person at a terminal, with no header. Its wording is not
this contract's and may change.

### 2.6 A person's marks

Added 2026-12-28. **A file of marks is the reader's to keep, and the emitter writes one
line of it and holds the whole to the records** (`weaver-analysis-Spec` section 14). A
page that lets a person mark a turn calls `mark` for the line and adds it as it stands
(section 2.8). A line with a member section 14 does not name refuses the file. Lines are
added and never changed.

- **`marks` says what became of each**: `standing`, `refused`, `replaced` or
  `withdrawn`, and gives one that stands beside its turn.
- **Its status is 1 where a mark is refused**, with its lines written, so a reader reads
  the lines and not the status alone. Where nothing is on the standard output the verb
  itself refused.
- **`by` is the name the page gives.** The emitter takes none from its machine. **`by_id`,
  added 2026-12-29, is the person's number**, `pe-` and sixteen of `0` to `9` and `a` to
  `f`, given with `--by-id`. Where a mark has one it is that person's under any name. One
  without is its name's, and the two are never taken for one person.
- **`right_answer` on `incorrect` and `look_for` on `should_have_looked`, added
  2026-12-29**, hold the person's words apart from the `note`. `mark --texts -` takes all
  three from standard input, as one JSON object, and no refusal repeats them.
- **`marks --run <run>`, added 2026-12-29, judges one run's marks** and counts the others as
  `elsewhere` on the `total` line, which is there only then. `--brief` leaves out `exchange`.
- **`marks` with no record, added 2026-12-29, says what the file alone says.** A mark in
  force is `unchecked`, a state of its own and never `standing`, and `total` counts them in a
  member that is there only then.
- **`reason` on a refused mark, added 2026-12-29, is a fixed word beside `why`**:
  `run_not_held`, `turn_not_held`, `not_ended`, `not_whole`, `turn_changed`, `other_session`
  or `not_in_force`. Absent on a refused mark, the emitter is older than the member.
- **A mark taken back brings no earlier one back.** After Wrong, then Right, then Right taken
  back, nothing is in force.

### 2.7 A replay, planned

Added 2026-12-28. **`replay-plan` turns the `replay` marks into the two calls that set a
replay up**, and makes neither (`weaver-analysis-Spec` section 15). A `replay` line that
is `ready` carries `derive` and `preload`, each a list of arguments to give the emitter as
they stand, and the `session` that both name. One that is `refused` carries `reason`
(section 2.8) and `why`, which is a sentence for a person. Its status is 1 where one is
refused, with its lines written.

- **`preload --diagnostic --through` now carries one run**, the cut's, and the prompt it
  opened under from an earlier run. Its election names `recall`'s `seated` too,
  and, as of 2027-01-01, its `omitted`.
- **It refuses a turn that asked the model for nothing, as of 2026-12-30**, with the `reason`
  `not_asked`, the word that `replay-plan` has for it, and writes no stream. An emitter from
  before writes one that ends at an earlier turn and answers 0. A turn that was stopped while
  the model wrote is fed as any other. A play-on through such a turn is refused by this, its
  first stream. `--over-save-point` does not refuse it.
- **It refuses a context that the record does not tell, as of 2026-12-31**, with the `reason`
  `context_not_known`, as `replay-plan` does and by the same check (section 2.8). With no
  `--through` one such turn in any run of the record refuses the whole. An emitter from before
  writes the stream and answers 0. **So it does a run that asked a further model, as of
  2027-01-01**, with the `reason` `further_model`.
- **`derive` takes `--through <run>:<turn>`**, added.
- **`derive` and `preload` take `--run <run>`, added 2026-12-30**, in place of `--through`, for a
  run whole out of a record that holds many. `replay-plan` answers with `--through` as before.
- **`preload <record>... - --through <run>:<turn> --over-save-point`, added 2026-12-30**, gives
  the second stream of a play-on, what the run landed over the save point it opened on. It
  goes with no `--as` and no `--diagnostic`. It needs the run's file, and after a crash those
  of the runs whose changes its `load` landed, and once in a while one from before the save
  point, asked for by `run_not_held`. The report's `over` names the save point:
  `save_point`, `run`, `sequence`. A refusal has a `reason`: `no_save_point`, `state_lost`,
  `tables_carried`, `run_plays_on`, `runs_overlap`, `run_not_held`, `turn_not_held`,
  `not_ended`, `record_open`, `ask_not_known`, or `other`.
- **`tables_carried` is said by an older emitter alone, as of 2026-12-31.** It refused each
  play-on of an agent whose schema has rules that copy lines into tables. What those rules
  read is in the stream now, and in an ordinary rebuild's too, which had left it out without
  a word. **After a play-on the end of the last kept reply is not known**: `reply.ended`
  stands behind the close that the stream ends with, so a table of what crossed the gate has
  no row for that one end.
- **`preload --diagnostic` with a cut has three more words.** With `--run` or `--through` it
  reads the run by the check that `replay-plan` reads it by (section 2.8), and says
  `prompt_run_not_held`, `prompt_not_known` or `not_replayable` as that verb does. **It names the
  run of the prompt in `analysis_refusal` alone**: `runs_not_held` is a member of `replay-plan`'s
  line, and a page that wants the run's name asks there. A run or a turn that no file given
  holds is `not_replayable` too, and not `run_not_held`.
- **Every refusal of `preload` has a `reason`, as of 2026-12-31.** Beside the words above, a file
  with no `end` for its run is `record_open`, a line lost in a file is `other`, and a cut or an option
  that this program does not know is `ask_not_known`. Until that date these three gave the
  sentence alone, and the clause above did not say so.
- **`record_open` is a new `reason` of `preload`, added 2027-01-01**: "A trace that was given has no
  end, so its run may still be going on." `replay-plan` has the word already, for the same cause
  (section 2.8). Until that date `preload` said `not_ended` for it, which is now the turn of the
  cut alone: "The turn to go back to has no end in the trace." The two are mended in different
  ways. The first wants the whole file of a run that is over, and the second an earlier turn.
- **`runs_overlap` is a new `reason` of `preload`, added 2026-12-31**, for a rebuild, for
  `--over-save-point` and for `--diagnostic`, and `replay-plan` and `no_replay` have it too
  (section 2.8). A run began while another was still open, and its `load` does not say in
  `lineage.built_from` that it plays on from one. Until that date the rebuild took it for the
  agent's own next run, and could answer 0 with the wrong state. With no cut, one such run in the
  record refuses. With a cut, only an ask that stands on it does, so the other run can still
  be asked for by `--run` or `--through`. **It is seen only where one record holds the lines of
  both, in the order they came. From two separate files, which is how a page gives them, it
  cannot be seen**, and nothing is said. There `lineage.built_from` in the side run's `load` is the
  guard. A side run that says it is not refused by this.
- **The same report's `change` names what a play-on changes, added 2026-12-30**: `at`, the
  number of the turn after the cut, and `from_sha256`, the digest of the source's own message of
  that turn, over its text's UTF-8 bytes. It is `null` where the source holds no later turn, or
  only the agent's own at its shutdown (`wind_down`), whose message nobody wrote. It is absent
  where the message does not read. With `over`, `bytes` and `sha256` a sender has every digest
  that the `go_on` of `weaver-admin-operator-contract` section 8.21.1 asks for.
- **`preloaded` in that report is the count of lines sent, and fewer may land.** The agent passes
  over a line that a table's schema refuses, and does not count it. So the `count` that the new
  run's `load` gives under `changes` may be lower, and that is no fault. A page that shows both
  says which is which.
- **A run that plays on from another is not gone back into, as of 2026-12-30**: `preload` with
  `--diagnostic` or with `--over-save-point` refuses it with the `reason` `run_plays_on`, as
  `replay-plan` does (section 2.8). Its record holds only the turns after its cut. Its next
  message is typed at the open gate. `--over-save-point` gives the same word for a run that went
  on from one after a crash. A rebuild with neither option gives it only where the run's `load`
  does not name what it landed. This may open later.
- **What a large record costs in memory**, measured 2026-12-30. `derive` and `read` stay under
  64 MiB at any size met, the largest a capture of 2.5 GB. `compare` holds the columns of
  its left record as numbers, about a third of the size of a capture's file, and refuses more
  than 2,147,483,648 bytes of them. **`preload` holds its record**, at about two and a half
  times its size, and refuses more than 268,435,456 bytes of it, all its inputs together.
  **Files are refused by their sizes, before one of them is read. A pipe has no size to ask**, so
  it is refused once it has given more, and a file named before it may have been read by then.
  Both refusals have the `reason` `record_past_bound`. An input of either that does not open or
  read has `record_not_read`. `replay-plan` refuses what `preload` would refuse for its size,
  with the same word (section 2.8). No other verb refuses a record for its size.
- **`replay-plan` takes `--run`, and `--turn` with it, added 2026-12-29**, and plans the
  marks of that run or turn alone. `total` then counts the others as `elsewhere`, and the
  one replay of a `--turn` has the `--as` session as its own.

### 2.8 What a page asks, and what it is told

Added 2026-12-29, on the operator's word of that day that the front end may be thrown away
without a change to this program. **The program holds every rule about a conversation, a mark
and a plan. A page draws what it is told and holds none of them.** The program has no page
and opens no connection, and no ask of this section writes a file: it is started once for each
ask, as every reading is. An "ask" here is such a start, and section 1 stands.

**The asks.** `<record>...` is the copies of one agent's conversation, a run's file each.

| Ask | What it gives |
| --- | --- |
| `mark-kinds` | the marks there are, one line each |
| `chat <record>... [--run <run>] [--turn <turn>] [--brief] [--unsure]` | the conversation, or one run or turn of it |
| `chat <record>... [--run <run>] [--turn <turn>] --tool <name> [--begins <text>]` | the same, thinned to the calls of one tool |
| `branch <record>... --run <run> [--brief]` | a run that plays on, beside the run it was cut from |
| `mark <record>... --run <run> --turn <turn> --as <mark> --by <name> [--by-id <id>] [--texts -] [--withdraw]` | one line for the marks file |
| `marks <marks> [<record>...] [--run <run>] [--brief]` | what became of each mark, or with no record what the file alone says |
| `replay-plan <marks> <record>... --as <session> --devices <n>[,<n>] [--run <run>] [--turn <turn>]` | whether a replay can work, and its calls |
| `replay-result <replay> <record>... --run <run> --turn <turn>` | what the replay of a turn came to |

- **Each ask names one agent's conversation**, and nothing in an answer speaks of another's.
  A page that sets several agents beside each other makes one ask for each.
- **`--run` keeps an answer to one run, and `--turn`, which needs `--run`, to one turn.**
  `chat` then gives that run's lines alone, or the `run` line and the one exchange. A run or
  a turn the records do not hold is refused. `marks` and `replay-plan` pass over the marks
  of other runs, count them as `elsewhere` on the `total` line, and refuse none of them: a
  marks file holds all of an agent's marks, and an ask hands over a part of its runs.
- **A run given alone may lack its standing instructions**, since they are entered once and
  later runs open under them. Its `run` line then names the runs to give beside it, as
  `runs_not_held` (section 2.5, added 2026-12-30). With them given too and `--run` as before,
  the answer is the same run's with the words in it.
- **`mark` takes what follows `--by` and `--by-id` as it stands**, as of 2026-12-30, so a person
  may be called `--withdraw`. An emitter from before refuses a name that begins with `--`.
- **`--brief` is for a list.** On `chat` an exchange carries no `steps` and no `ran_on`, and
  its `answer` no `text`. `steps` stands on every other exchange, so its absence means `--brief`. On `marks`
  no line carries `exchange`.

**`--tool` thins the answer to the calls of one tool**, added 2026-12-30, with which calls
match and what stands of one as `weaver-analysis-Spec` section 13 says. Each `exchange` then
has `left_out`, the number of steps dropped from `steps`, and each `run` line has `left_out`
as `{"turns": n, "between": n}`, the turns and the `between` lines dropped of what would have
been answered. All are there when 0, and absent without `--tool`. A `score` and a `break`
stand. A `message.tool_result` names no call, so a call and its result are matched by order, and
where that cannot be told more results stand than calls. `answer.output` and `ran_on` may name a
sequence whose step is left out. No match is an answer and not a refusal.

**A call that was sent has an ID**, given since 2026-12-30 with `--tool` or without: `exchange` on
the steps `tool.call.started` and `tool.call.completed`, as the record spells it,
`{"opener":"harness","ordinal":5}`. Both steps of one call hold the same, and no other call of the
run does. It is absent on a call that was never sent, and in a record from before the member.

**`branch` gives two runs of which the second plays on from a turn of the first**, added
2026-12-30. The first line's `line` is `branch`, and `chat`'s lines of the two follow, the first
run's before the second's:

| Member | What it holds |
| --- | --- |
| `run` | the run that plays on |
| `from` | `parent`, `run` and `through`: the session, the run and the number of the last turn kept |
| `shared` | the names of the turns that both stand on |
| `changed` | `first` and `second`, each a `turn` and its `request`, absent where that run has no such turn, or only the agent's own at its shutdown, which nobody typed; `same`, absent where it cannot be told; `recorded`, the run's `replay.changed` |
| `unlike` | what else is not the same: `weights`, `sampling`, `loop` |
| `not_known` | those of the three that the records do not say enough of, and all three where a `load` stands out of its place |
| `fed` | the run's `replay.fed`, absent where the record holds none. Its `tools` is `off` for now, and this will likely change, so a page reads it each time |

**A page may not call an answer after the changed line a difference or a fault, nor say that
the line caused it**: a model draws, and the same line played again shows what chance does.
Two words of a refusal are this ask's, `plays_on_from_none` and `other_session` (below), and
`run_not_held` stands where either run was not given. An agent's own play-on was read by this
ask on 2026-12-31.

**`mark-kinds` says which marks there are**, in the order a page shows them. Each line's
`line` is `mark_kind`:

- `mark`, the name that `--as` takes and that a mark's line holds;
- `words`, what the button says;
- `replaces`, the names of the marks whose place it takes when the same person makes it on
  the same turn, its own among them. The others stand beside it;
- `texts`, the words a person may give with it, each with its `member`, which is its name in
  `--texts`, and `words`, what to call the box. None is ever required.

As of this date:

| `mark` | `words` | `replaces` | `texts` |
| --- | --- | --- | --- |
| `correct` | Right | `correct`, `incorrect` | `note` |
| `incorrect` | Wrong | `correct`, `incorrect` | `note`, `right_answer` |
| `should_have_looked` | Should have looked | itself | `note`, `look_for` |
| `replay` | Replay | itself | `note` |

**A mark never leaves this list.** One that is given up gets the member `retired`, which is
`true`, and keeps its `words`, since old files hold it. A page offers no button for it and
shows it where it stands. `mark` makes none, and may take one back. No mark is retired as of
this date, and the absence of `retired` means that.

**A turn says why it takes no mark.** `no_mark` stands on an exchange exactly where
`turn_sha256` does not, and `no_replay` where the turn itself shows that it cannot be
replayed. Each holds a `reason`, a fixed word, and `words`, the sentence for a person:

| `reason` | On | `words` |
| --- | --- | --- |
| `not_ended` | both | This turn has not ended. |
| `not_whole` | both | Part of this turn is missing from the record. |
| `run_plays_on` | `no_replay` | This conversation was cut from another, and it is not yet possible to go back in it. |
| `runs_overlap` | `no_replay` | This conversation began while another was still open, and the record does not say whether it was cut from it, so it is not possible to go back in it. |
| `context_not_known` | `no_replay` | The agent's working memory was emptied, and the record does not say what the model was shown after that, so it is not possible to go back here. |
| `further_model` | `no_replay` | The agent asked a second model, and it is not yet possible to go back in the conversation of an agent that has one. |
| `not_asked` | `no_replay` | The model was not asked anything here. |

**An exchange says who sent the message**, added 2026-12-29: `person` is the name that the
client's line gave. The account that sent the line, the `dialer` in `source`, answers for it,
and the agent did not check it. Absent, the line named nobody, or the record is from before
the member. It is not the `by_id` of a mark, though a page may give both one name.

**An exchange says what became of its reply**, added 2026-12-29: `reply_end`, with the
`sequence` of the record's line, its `end` and, on one that was reported, the `report`, the
exchange of the line that said so. The words for a person are the page's.

| `end` | What it means |
| --- | --- |
| `delivered` | The caller said that it holds the reply. No part of the agent saw it arrive. |
| `failed` | The agent could not hand the reply on, so it never left. |

**Absent, the record does not say.** It never means "not delivered": the caller may not
report, the agent may have stopped first, or the record is from before the member. A page
shows an `end` that it does not know as not known.

**A `refusal` whose `seam` is `world` is a line that came in and opened no turn**, added
2026-12-29. It stands on a line of its own, `between`, and its `case` says why:

| `case` | What it means |
| --- | --- |
| `unreadable` | The line was not a request. |
| `load_refused` | The agent's load was refused and was being undone. |
| `no_model` | The run had no model. |
| `no_loop` | The run had no loop to take the request. |
| `other_run` | The line was meant for another run than the one that serves. Added to this table 2027-01-01. |
| `prompt_hole` | The agent's prompt had a hole, which the fault beside this names. |
| `report_other_run` | A report named a reply of another run. |
| `report_unknown` | A report named no reply that its sender may report now. |
| `more` | The run keeps no more of these. This line, and each later one, was answered and is not in the record. |

A page shows a `case` that it does not know by its word. No refusal holds the line's text.

**A replay's own text is the recorded text, so no page shows it as a second answer.** A replay
feeds the model the recorded piece whatever it chose, also after a difference.

**A replay's result is asked with the replay's record beside the conversation's**, added
2026-12-29. The page keeps the replay's record with the run, the turn and the session that
the plan was made for, and gives no two replays one session. The one line has a `state` and
its `words`:

| `state` | `words` |
| --- | --- |
| `followed` | The replay followed the record, word for word. |
| `differed` | The replay came out differently from the record. |
| `stopped` | The replay stopped before its end. |
| `not_ended` | The replay's record has no end. |

A replay of another turn is refused, by what the two records hold. **`tied` is `by_name` where
the replay's own record names the run and the turn**, added 2026-12-31, as each agent's of
today does. Where it does not, `tied` is `not_shown` where nothing that the replay generated
shows whose it is, so that only the page's own note says it, and `by_content` otherwise. A page
says so beside `not_shown` alone.

**A replay that names another run or another turn is refused with that name**, added
2026-12-31: `reason` is `other_run` with `replayed_run`, or `other_turn` with `replayed_turn`,
each beside `analysis_refusal`. **A page can ask again with the name.** A replay of a later turn
goes through the one asked for as well, so its answer holds that turn in `turns`. A refusal by
the tokens alone keeps the `reason` `other`. `differed` holds the
place: always the `turn`, `generation`, `part` and `token` where the words differed, and none
of the four where a `layer` did. `recorded` or `recomputed` is absent where that side had ended.
`reason` and `why` say why one stopped, and `turn_sha256` is the turn's, as its mark holds
it. Nothing is added to the marks file. The members are in `weaver-analysis-Spec` section 17.

**Was each answer the same? `turns` says it**, added 2026-12-30: one entry for each turn of the
run, in order, up to the one asked for, with its `turn` and its `state`. The words that a person
reads are the page's:

| `state` in `turns` | What it means |
| --- | --- |
| `same` | Every piece of the turn came out the same. |
| `differed` | The replay parted here. At most one turn has it, and `parted` stands with it. |
| `not_whole` | The replay ended inside this turn, and what it holds of it is the same. |
| `not_reached` | The replay ended before it compared anything of this turn. |
| `not_asked` | The model was asked nothing in this turn, so there was nothing to replay. |

**`parted` is the place, for a page to draw**, added 2026-12-30, with one `turns` entry that
`differed`:

- `turn`, and `what`: `answer` where the model chose another piece, `input` where the same words
  were cut into other pieces before the model saw them, and `inside` where every piece was the
  same and a number inside the model was not. An `inside` holds its `layer`, and an `input`
  its `piece` and `pieces`, and neither holds words.
- `output`, on an `answer`: the `sequence` of the `model.output` step in `chat`.
- `piece`, from 0, of `pieces`. It counts in the same row as `token` in `written`.
- `before`, the recorded text up to the place, and `recorded`, the piece that stood there. Where
  several pieces share one character, `recorded` is that character.
- `replayed`, the piece that the replay chose, where its record says it.
- `ended`: `recorded` or `replayed`, the side that had no piece left there. That side's piece is
  then absent.
- **Each lack has its `reason`.** `no_words` stands where `before` does not: `no_lengths`,
  `not_fitting` or `no_text`, as in `no_written` below. `no_replayed` is `not_in_record`: the
  replay's record holds only the number of the piece it chose, or that piece is no text alone.

Both members absent, the emitter is older than they are.

**Any record may be given as a pipe**, held for every verb as of 2026-12-29, such as a run
that is unpacked as it is read. Each has a writer of its own, since all the records are opened
before the first is read. The calls that `replay-plan` answers with name the paths it was
given, so a pipe must stand there anew when they are made.

**No `no_replay` is no promise.** `replay-plan` alone says that a replay can work, and gives
its reason under `why`. Its absence, and `no_mark`'s beside an absent `turn_sha256`, also
mean an emitter older than the member.

**A refused plan says why by a `reason`**, added 2026-12-30: a fixed word on each `replay` line
that is `refused`, beside `why`. **A page acts on the members and never reads the sentence.**
The list is closed as of this date. A mark that is refused gives its own word, from the list
below for a refused mark, and else it is one of these:

| `reason` | What it means for a page | Member beside it |
| --- | --- | --- |
| `prompt_run_not_held` | the run opened under a prompt that stands in a run which was not given: the page asks again with it | `runs_not_held` |
| `prompt_not_known` | the record does not show which prompt the run opened under | |
| `run_plays_on` | the run plays on from a turn of another, as in `no_replay`, added 2026-12-30: no further record mends it, and the run it was cut from can be replayed | |
| `runs_overlap` | the run began while another was still open and its `load` does not say that it plays on, as in `no_replay`, added 2026-12-31: no further record mends it, and the other run can be replayed. A page that gives each run's file by itself never meets it | |
| `not_asked` | the model was not asked anything in this turn, as in `no_replay` | |
| `context_not_known` | the record does not say what the model was shown after its context was emptied, as in `no_replay` as of 2026-12-31. A side talk that emptied it and left no `flush` is such a case as of the same date. No further record mends it, and a turn before the place can be replayed. As of 2027-01-01 a loop that emptied the context and asked for no recall is no such case, where the record holds the loop's asks | |
| `further_model` | the agent asked a further model in this turn or before it, as in `no_replay`, added 2027-01-01. No further record mends it. **A turn before the first such ask does not have this word, and that is no promise**: the record alone does not stand in the way there, and WeaverAgent refuses every replay, of any turn, as long as the agent's declaration names a further model (`weaver-admin-operator-contract`, `ConfigInvalid` naming `spu-instruction.consults`) | |
| `too_long` | a replay up to this turn is past the bound | `last_turn` |
| `record_open` | a file that the replay needs has no `end` | |
| `record_broken` | a file that the replay needs holds a break | |
| `run_in_pieces` | the run stands in more than one of the files given | |
| `record_past_bound` | the files that the replay needs hold more together than `preload` reads (section 2.7): the run given alone, out of a file of many, may fit | |
| `not_replayable` | the record holds something that a replay refuses, and `why` says what | |

- **`runs_not_held` is a list and names every run of the prompt that is missing**, each once. So
  one ask more, with all of them, is enough for the prompt. That ask may still be refused, for
  another reason. The run that is missing is often the agent's first, since a prompt is
  entered once and later runs open under it.
- **`last_turn` is a turn's name in the run that was asked for**, the last one that can be
  replayed to. A page takes its time from `chat`: `started_wall_ms` on the exchange whose
  `run` and `turn` are these. Absent beside `too_long`, no turn of the run fits.
- **A page that gives the marked run alone, and then what `runs_not_held` names**, reads no more
  of a history than the plan needs.
- **A page that meets a `reason` it does not know shows `why` as it stands and offers no
  second ask**, so a later word breaks nothing. Absent on a refused line, the emitter is
  older than the member.

**How unsure the model was is asked for one turn**, added 2026-12-29: `chat <record>...
--run <run> --turn <turn> --unsure`, whose exchange then holds `unsure` or `no_unsure`
(`weaver-analysis-Spec` section 13.2). No replay is needed. **A page shows `words` and `note`
as they stand, together**, and holds no limit and no sentence of its own.

- **A piece is a token**: a word, a part of one, or a mark. `pieces` counts those the model
  wrote in the turn, and `unsure` those at `limit_bits` or past it.
- **One number of `bits` is how open the choice of one piece was.** 0 is no choice at all, 1 is
  as between two equal choices, 2 as between four, 3 as between eight. **More is more
  unsure.** The limit is 1, by that meaning.
- **`generations`** holds each time the model wrote, with `output`, the `sequence` of its step
  in `steps`, absent where the record does not hold that step. One that wrote no piece has 0
  `pieces` and an empty `bits` and `written`, as of 2026-12-31.
- **A page can mark** an answer as a whole, draw the numbers of a generation in their order,
  and, where `written` stands, the words.
- **`written`, added 2026-12-29, is the text of a generation in parts**, each with its `text`,
  its first `token`, how many `tokens` it is of, and `unsure`, `true` where the model was
  unsure there and absent otherwise. **Joined, the parts are the `emission` of the step that
  `output` names, letter for letter**, so a page draws them one after the other and marks
  those with `unsure`. It cuts and joins nothing itself. A part is a piece and not always a
  word. One of several tokens holds a character that they share. A `text` may be empty.
- **The text is what the model wrote, and not always what the answer shows.** It may hold the
  call of a tool. Where `answer` names the same `output` and its `text` is the joined parts, a
  page may mark the answer itself. Else it marks the step.
- **`no_written`, added 2026-12-29, says why no word is named**, where `bits` stands and
  `written` does not. **A page then guesses no place, by proportion or otherwise.** Both
  absent beside `bits`, the emitter is older than the members.

| `reason` in `no_written` | `words` |
| --- | --- |
| `no_lengths` | The record does not say which words these pieces are. |
| `not_fitting` | The lengths in the record do not fit the text, so no word is named. |
| `no_text` | The record does not hold the text that these pieces wrote. |

- **The `token` that `replay-result` gives for a difference in an `output`** counts in the same
  row, from 0, as `token` in `written` does.
- **Where the record holds none**, `no_unsure` has a `reason` and the `words` to show:

| `reason` | `words` |
| --- | --- |
| `not_measured` | The record does not say how unsure the model was here. |
| `not_asked` | The model was not asked anything here. |

An emitter older than the option refuses it.

**A person's words cross on standard input and never as an argument**, since other accounts
of a machine can read a program's arguments, and a word that begins with `--` is taken for an
option. `--texts -` reads one JSON object from standard input, each member one of the
mark's `texts` and each value a string. A member the mark does not take is refused, and an
empty text is as one not given. No record is then read from standard input. A mark taken
back takes a `note` alone. `--note` stays for a person at a terminal, and is not given beside
`--texts`.

**A later mark takes the whole place of the one before it, its words among them.** So a
second press of the same button would lose a note with no word said. **A page sends the
standing mark's texts again, but for those the person changed**, and so it adds a right
answer to an old mark too. It reads them from `marks`: each line's `mark` is the line of the
file as it was made, every text in it, with `--brief` as without. A mark that `replaces`
another kind, as Right does Wrong, takes over the texts that the new one takes, and a page
asks the person before it drops the others.

**A mark taken back leaves nothing in its place.** After Wrong, then Right, then Right taken
back with `--withdraw`, no mark is in force, and Wrong does not come back.

**The marks of a conversation can be listed when its trace is gone, or before it is opened.**
`marks <marks>` with no record gives each line of the file with its run, turn, texts and
person. One in force is `unchecked`, which says that no record was asked, and none is
`standing`. A page shows such a mark as not checked. It finds how many marks a conversation
has by counting them by their `run`, in one ask for all. With the record, a mark whose turn
has changed is refused and takes no other's place, so what is in force may differ there.

**A refused mark carries a `reason`, a fixed word, beside `why`, the sentence:**

| `reason` | What it means for a page |
| --- | --- |
| `run_not_held` | the run was not handed over, which is no fault: with `--run` it does not arise |
| `turn_not_held` | the run was handed over and has no such turn |
| `not_ended`, `not_whole` | as `no_mark` on the turn |
| `turn_changed` | the turn's lines are not the ones that were marked: a warning |
| `other_session` | the run names another session than the mark: a warning |
| `not_in_force` | the line takes back a mark that was not there |

**Who marked is `by`, the name to show, and `by_id`, the person.** `by_id` is `pe-` and
sixteen of `0` to `9` and `a` to `f`, and another form is refused. The program trusts the
caller that the person is that one. **Where a mark has a `by_id` it is that person's under
any name.** One without is its name's, and the two are never taken for one person.

**A new version only adds, and the marks file is strict. Both hold, since each speaks to
another reader.**

- **Answers are read by a page, and only grow** (section 7). A page passes over a line whose
  `line` it does not know and a member it does not know. It shows a `reason` it does not know
  by its `words`, or by `why` on a mark, and a mark it does not know by the `words` of
  `mark-kinds`. So a new kind of mark, a new text and a new reason need no new page.
- **The marks file is read by this program alone.** A page keeps it, adds the line that `mark`
  gave as it stands, and takes every fact about marks from `marks`. It never writes a line of
  its own. Section 2.6 let it until this date, and no page did.
- **A newer program reads every older marks file.** What a line without a member means is
  fixed by the act that adds the member.
- **An older program refuses a newer file whole**, by the line and the member it does not
  know, and changes nothing. A judgement passed over in silence is one nobody misses. So a
  page says that the program is older than its marks. Nothing is lost: the newer program reads
  the file again.

**Keeping the marks file is the page's.** One file for each agent, one writer at a time, and
a line is added whole with its newline and synced before the page says that it is saved. The
first ask of an agent with no marks is given an empty file. **A file whose last line has no
newline was cut while it was written**: the page removes that part line before it adds, since
the program would refuse the file or join two lines.

**Bounds.** The program holds the first four and refuses past them. The caller holds the
last two, by ending the program, which has written nothing that must be undone.

| What | Bound |
| --- | --- |
| Each text of a mark | 16,384 bytes of UTF-8 |
| What `--texts -` reads | 262,144 bytes |
| `by` | 1,024 bytes |
| One line of `mark` | follows from the three |
| Time | 30 seconds |
| An answer | 64 MiB |

`--brief`, `--run` and `--turn` are how a page stays far inside the last two. On the largest
record at hand, 65 MB and 1,259 whole turns, `chat` took 0.6 seconds and gave 16 MB, and one
turn's plan took 1.3 seconds. A plan of every turn of it did not end in 100 seconds, so a page
plans by `--turn` or for a few.

**What a failure looks like.**

| Standard output | Status | What it means |
| --- | --- | --- |
| lines | 0 | the answer |
| lines, `total` last | 1 | the answer, and `marks` or `replay-plan` refuses a mark or a plan in it |
| nothing | 1 | the program refuses the ask: standard error holds one line, `{"analysis_refusal": "...", "reason": "..."}` |
| anything | any other, or a signal | the program failed: the page uses nothing of it |

**A refused ask says why by a `reason`**, added 2026-12-30: a fixed word beside the sentence in
`analysis_refusal`. **A page acts on the word and never reads the sentence.** The list is
closed as of this date:

| `reason` | What it means for a page |
| --- | --- |
| `ask_not_known` | the program knows no such ask, option or mark, or the ask lacks a part. Where the page asks as this section says, the program is older than the page |
| `marks_line_not_known` | a line of the marks file holds a member or a mark that this program does not know: the program is older than its marks, and nothing is lost |
| `run_not_held` | no record given holds the run that was asked for |
| `turn_not_held` | the run was given and has no such turn |
| `not_ended`, `not_whole` | on `mark` and `replay-result`, as `no_mark` on the turn |
| `record_not_read` | a record cannot be opened or read, or holds no run. In `replay-result` it may be the replay's, which may hold a break |
| `record_is_replay` | a record given as the conversation is a replay's, whose turns are another run's |
| `other_run` | on `replay-result`, the replay names another run as the one it replayed, which stands beside the word as `replayed_run`. Added 2026-12-31 |
| `other_turn` | on `replay-result`, the replay names another turn of the run as its last, which stands beside the word as `replayed_turn`. Added 2026-12-31 |
| `plays_on_from_none` | on `branch`, the run is one of the agent's own and was cut from no other |
| `other_session` | on `branch`, the run that was cut is given and is of another session than the one named |
| `other` | any other ground, and the sentence says which |

- **A marks file that is damaged is `other`** and not `marks_line_not_known`, as a line that was
  cut, so a page does not say of it that the program is too old.
- **A page that meets a word it does not know shows the sentence as it stands**, as for `other`,
  so a later word breaks nothing. Absent, the emitter is older than the member.
- **The word is given for the asks of this section, and for an ask that the program does not
  know at all.** For its other verbs nothing is promised, `derive` among them, and of `preload` only what section 2.7 says.

An answer that holds no last newline was cut, and is not used. Standard error may also hold
`{"dropped": [...]}`, which is no failure. An ask that an older program does not know is
refused as its usage, so **a page asks `mark-kinds` first, and one refused is too old for
this section**.

**Every string of an answer is data**: what a person typed, what the model wrote, a found row,
a run's name, and a refusal's sentence, which may quote them. A page shows it as text. It
runs none of it, reads no markup in it, follows no link and loads nothing it names. It makes
control characters and marks that turn a text's direction harmless, which the lines carry as
the record holds them. It starts the program by a fixed path with a list of arguments and
through no shell. A `ready` plan's `derive` and `preload` are such lists too.

### 2.9 A game of a benchmark, from its messages

Added 2026-12-30. **`herobench <record>... --run <run>` gives one game of HeroBench as the agent
was told it**, one JSON line for each thing in the record's order, and data alone. It is an ask
as in section 2.8, with that section's bounds, failures and `reason` words, and two words more:
**`no_game`**, no message of the run is one that this program can read, and `run_plays_on`. For a run that plays on
from a turn of another, the other run's record is given too. Without it the ask is refused by
`run_not_held`, and by `run_plays_on` where the other plays on from a third.

Each line has `line`, `run`, and `turn` as `chat` spells it, absent on what landed in no turn.

| `line` | What it holds |
| --- | --- |
| `game` | the first line, and again where a message tells of another task: `form`, `goal`, `places`, `recipes`, `gathered`, `bought`, `items`, `monsters` |
| `state` | one message of the game: `last`, `at`, `health`, `bag`, `seen`, `answered`, `waits`, `beside`, and `worn`, `empty`, `attack`, `bonus`, `resist`, `levels` where the message tells of them |
| `flush` | the agent's context was emptied here |
| `other` | a turn whose message is none of the game's, or whose words the record does not hold. No text is given |
| `end` | the closing message: `reached`, whether the task is done, and `last` |
| `break` | the copy lost lines here, as `chat` says it in `break` |

- **A name with a number is a pair**, `["copper_ore", 3]`, in `bag`, `needs`, `effects`,
  `levels`, `attack`, `bonus` and `resist`. `worn` holds `[slot, item]`, and `empty` the free slots.
  What was 0 is left out by the message, so an empty list says that each is 0.
- **`goal`** is `{"do": "craft", "what": ...}` or `fight` in its place. A place is
  `[x, y, what]`. `what` is a code of the game, `<skill> workshop` or `Grand Exchange`.
- **`seen` holds `[x, y, what, how]`**, the tiles that this message told of and no answered
  turn before it: `how` is `named` by the task or `stood` on, and `what` is `null` where the
  message says that nothing is there. **A tile counts from a line whose `answered` is true**,
  and a page draws none as seen from another. `answered` is absent where the record does not
  say. **A tile in no `seen` was not told**, unless a `break` stands before.
- **`last.what`** is `new`, `taken`, `refused`, `lost_fight` or `nothing_done`. The three in
  the middle have the `action`. On `refused`, `why` is the game's own words. On
  `nothing_done` it is one of `no_action`, `no_action_after_the_word`, `more_than_one_action`
  with their number in `actions`, `too_many_at_once`, `cut_off`, `stopped` and `no_reply`.
  **It is the last action that the game knows of, and may be told twice**: after a message
  that was lost, and at the end of a game that the agent said was done. A page counts no
  actions by it.
- **`waits` is true on the newest `state`** where the reply is there and no message says yet
  what came of it, and is absent everywhere else.
- **`beside`** holds the lines that a person put into the message a run was played on with,
  absent where there are none. **A page shows them as that person's words and not as the
  game's.**

**What a page asks of others.** That the driver wrote the messages, Weaver Web knows by their
sender, since a person can type the same words. The map is the page's own file, named by the
build of the game: where a told tile differs from it, it is another map, and the page draws
the told tiles alone. The agent's own words of a turn are `chat`'s.

## 3. What the emitter owes

**The series is addressed by the ordinal and the store by the position, and
the summary carries what converts between them.** The two are different
coordinates: the ordinal is the index within a generation, which is what a
series is drawn against, and the position is the resident length at the
draw, which is what `weaver-web-Spec` section 2.1 keys on and what the field
read addresses. **A consumer that treats them as one word addresses the
wrong token.**

**The emitter therefore carries, per generation, the resident count as the generation
closed and the count of output tokens**, beside the perplexity on the summary stream,
**and the record's session and digest per section 2.2**, the emitter being the party
that drained the bytes and the only one that can name them, **and the seated prefix's
length per the same section**, derived from the first generation once per run, **and per
section 2.2 the run identity, the effective sampling, the field election's depth, the
lineage, the device model, the code identity and the task's verdict**, the device model
and the deposit's half of the code identity read from a deposit the invocation names,
never from one looked for beside the record, and the verdict only where the record
carries one. **The output count is the length of that generation's `model.measurement`
`output_tokens` sequence**, the drawn tokens with the terminator outside them per
`weaver-spu-Spec` section 6, and not a separate scalar the record carries. **A
generation whose measurement holds no readable `output_tokens` produces no summary entry
and no points at all**, so `O` is never absent from an entry that exists and a consumer
never meets a half-formed one. Both are facts the record already holds, on
`model.output` and `model.measurement`, so the emitter reports them and derives nothing,
which is the property `weaver-analysis-Spec` section 5 argues for.

**The two counts landed at PR #462 and #463 on 2026-09-05**, with the
definitions the members wanted, and the emitter carries them today.

**The emitter also carries, per generation, the weights hash the
measurement holds**, as of 2026-09-06 per issue #465, so that the run row
of `weaver-web-Spec` section 2.2 has a source on the wire: a reading without
its artifact is a reading of an unnamed compound, and the identity is the
recorded half's fact rather than the declaration's, a declaration naming a
path and being editable after the run. The emitter reports the member as
the record spelled it and derives nothing, per section 2.2.

**The conversion is exact and was measured rather than reasoned.** Where `R`
is the resident count at the generation's close, `O` the count of output
tokens, and `j` the ordinal:

```text
position = (R - O - 1) + j
```

The `- 1` is the turn terminator, which the SPU makes resident before the
answer returns. **It is one token, measured** across three records on the
2026-09-05 hub, nine generations, two precisions, and two finish kinds,
checked against the position `model.field` reports directly. The obvious
alternative, the previous generation's resident count plus the turn's input
delta, is exact from the second generation and wrong on the first by the
session prefix, which the first turn's delta does not carry.

**The arithmetic belongs to the reader and the facts to the emitter.** The
reader derives once at ingest, per `weaver-web-Spec` section 2.7, a value
derived at ingest and stored being one a second reader can reproduce and a
value computed in the interface being one nobody can.

**Absence crosses as absence.** An entropy the generation did not measure
and a surprisal whose election did not stand are absent, never zero. A
vector shorter than the tokens is not stretched and a missing one is not
invented, which is what the emitter does today.

**The elections are the record's and the emitter reports them.** The emitter
does not decide whether a surprisal exists. It reports what the record
carries, and the record carries what the declaration elected.

## 4. What the reader owes

**It draws a spike against an absolute bar in bits.** A bar computed as
`mean + k * deviation` over the series drifts with the body of the
distribution, so a session whose median entropy falls fourfold across its
length manufactures spikes late where none stand. Run 3 of the depth series
is the measurement: the median falls fourfold while tokens above six bits
hold both their rate and their height. **The absolute figure is the one that
held still.**

The series-relative spike rule stays what it is, a rule whose caller
names its `k`, and this clause governs which figure a view may graph from
rather than what the emitter may compute.

**A rarity reference rides beside any spike view.** Surprisal measures
rarity and not wrongness. The OCR ground truth is the measurement: flagged
artifacts clear the page's p95 at 1.2 to 1.7 times the rate of the honest
null, and legitimate words occur once in a whole book. A view that shows a
spike without the means to tell a rare name from damage is inviting the
reader to read damage into a proper noun.

**It plots an absence as an absence.** A view that draws a missing surprisal
as zero is lying about the election, and the ordinary posture of a serving
agent is that the election did not stand. Entropy rides every generation
unconditionally and surprisal does not, so a timeline carrying both will
routinely hold one series and not the other.

**It records what it read.** A reading a second person reruns is a reading
whose query was stored, per `weaver-web-Spec` section 2.6, and the reader
that served it is named there by name and version. This seam is one such
reader.

**It stores what it receives and draws from the store.** A value that must
be derived is derived once at ingest and stored, per `weaver-web-Spec`
section 2.7, so nothing on a screen is computed from the wire.

## 5. The licence, and which records answer

**A serving record has no gate and a diagnostic one does.** A series read
from an uncertified replay is a picture of an unknown run, exactly as a
readout is, per `weaver-diagnostic-PRD` section 4.

The emitter reports the record's opening kind and its bracket outcome on the header's
`facts`, per section 2.3, and also applies the gate itself: `signals` over a diagnostic
record whose bracket did not close certified writes no line and refuses naming the
outcome. **The reader still owes the judgment**, reading it from `facts` rather than
trusting that the gate ran upstream: a run whose `opening` is `replay.opened` and whose
`bracket` is not `certified`, or is absent, is not drawn, and the refusal names the
outcome rather than rendering an empty view.

This gate is `weaver-analysis-Spec` section 5's and is not restated here.

## 6. What neither party may do

**Neither derives a value the record does not carry.** Not a stretched
vector, not an interpolated position, not a perplexity computed from the
series when the record holds none.

**Neither reads the field through this seam.** The ranked candidates at a
position are `model.field`'s and are addressed by `<turn>:<position>`
through the other reader, per `weaver-analysis-Spec` section 5. A series
carrying the alternatives would put twenty thousand positions' worth of
ranked lists on a stream whose whole point is that it is cheap.

**Neither party reaches the agent.** The emitter parses a finished record
and the reader draws from its own store.

**The reader does not present a forced trajectory as a sampled one.** Where
the record says a token was forced, per `weaver-web-PRD` section 3.5, the
series through it is not quotable as one the model produced on its own.

## 7. Change protocol

**The wire shape is versioned and grows additively**, per the compatibility
discipline of issue #338. An added member is optional at the read, and **the
act that adds it says what its absence means**, because a reader meeting an
older emitter must be able to tell a member that was never sent from one
sent empty.

A member is never repurposed and never narrowed in place. A member whose
meaning changes is a new member beside the old, and the old one's retirement
is its own act.

**The header of section 2.4 is an added member under this rule**, first on its line and
beside every member the line already carried, never in place of one, and so is its
`facts` member of 2026-12-10. So are its `feeds` member and the code identity's `runner`
of 2026-12-21, the closing line that carries `feeds` where the header cannot, and the
`transcript` line that carries a `break` (section 2.1). So is `loop_file` on the verdict
line of `compare-runs` and of `compare`, as of 2026-12-24: the sha256 two sides' loop
files share and the path each side kept it at, a string, a side that names no path
carrying none (`weaver-analysis-Spec` section 5). A composer whose `file` is neither a
string nor `null` is refused and reaches no verdict, so `left` and `right` are never of
another shape. **Its absence means the two sides name one path, or neither names a path,
or no loop file, or an emitter older than that date.**

**So is `sources` on the verdict line of `compare`, as of 2026-12-31**: for `left` and `right`,
the `run` that the capture replayed and the turn it went `through`, where the caller gave the
sources' records (`weaver-analysis-Spec` section 5). Absent, none was given or the emitter is
older.

**So are the word `by_name` of `tied` in `replay-result`, the reasons `other_run` and
`other_turn`, and `replayed_run` and `replayed_turn` beside them, as of 2026-12-31** (section
2.8). `by_content` and `not_shown` mean what they meant. A replay that was refused with `other`
for its number of answers has now one of the two reasons where its record names the run and the
turn. Absent, its record does not, or the emitter is older.

**So is `laid_loop_files` on the same two verdict lines as `loop_file`, as of 2026-12-24**: a list, in
name order, of the loops both sides' loads laid under one sha256 and kept at two paths,
each an object of the loop's `name`, the `sha256`, and `left` and `right`, the path each
side kept it at, a string, a side that names no path carrying none
(`weaver-analysis-Spec` section 5, the laid-loop rule). The list is never empty, and a
laid loop whose `file` is neither a string nor `null` is refused and reaches no verdict.
**Its absence means every laid loop stands at one path on both sides, or names no path,
or no loop is laid, or an emitter older than that date.** `loop_file` is as it was and
stands beside it.

**So is all that section 2.8 names, as of 2026-12-29**: `mark-kinds`, the options `--run`,
`--turn` and `--brief`, `no_mark` and `no_replay` on an exchange, `marks` with no record and
its `unchecked`, `replay-result`, `reason` on a refused mark, `elsewhere` on a `total` line,
and `right_answer`, `look_for` and `by_id` in a line of a marks file. Section 2.8 says what
the absence of each means. The marks file alone is strict, since only the emitter reads it.

**So are `state_lost` and `state_short`, as of 2026-12-28** (`weaver-analysis-Spec`
section 16): `state_lost` on a `runs` entry, on a `replay` line that is `ready` with a
`note` beside it, on the verdict of `compare-runs` by side, and as a list in `preload`'s
report on standard error; `state_short` on a `transcript` line, and as a sentence on a
`compare-runs` verdict. A `transcript` line of the kind `state_lost` is added too. Their
absence means that the record says of no loss, or an emitter older than that date.

**So is `changes`, as of 2026-12-29** (`weaver-analysis-Spec` section 4), on a `runs` entry
and on `chat`'s `run` line: `run`, `count` and `sequence` as the run's `load` spelled them.
**It means that the run began with the finished turns of a crashed one, which `run` names**,
and that no save point held them. A page should say so where the run begins. Its absence
means that nothing was landed, or an emitter older than that date. An ordinary `preload`
takes such a crashed run's file without its `end`, where the file of the later run is given
after it.

**So is `turns_lost`, as of 2026-12-29** (`weaver-analysis-Spec` section 4), a list in the
report that an ordinary `preload` writes to standard error: each finished turn of a crashed
run that no later run began with, by `run`, `turn` and `sequence`, with a `note`. The rebuild
leaves it out, since the agent went on without it. Its absence means that no turn is known
to be lost, or an emitter older than that date.

**`runs_open`, as of 2026-12-29, stands beside it**: each run of which the record does not say
that it is over, by `run`, with a `note`. It holds no `unload`, and no later `load` names it,
so it may still be written. The `note` says whether the rebuild left finished turns of it out
or holds what there is of it. A run that was unloaded is in neither, though a later run
may have begun from an older save point.

**`runs_played_on`, as of 2026-12-30, stands there too**: the names of the runs that play on
from a turn of another and that the rebuild passed over, since they are none of the agent's
own. **The report of every `preload` also holds `bytes` and `sha256`**, the size and the digest
of the whole stream it wrote to standard output.

**So is `built_from` on `chat`'s `run` line, as of 2026-12-30** (`weaver-analysis-Spec` section
4): `parent`, `run` and `through` as the run's `load` spelled them. **It means that a person
cut the named run at that turn and played on from there**, so the run is no part of the
agent's own line of runs, and a page must show it apart. **Such a run's `load` holds `changes`
too, with no crash behind them**, so a page that finds `built_from` says nothing of a crash.
Its absence means a run of the agent's own. An agent's own record of it was read on 2026-12-31.

**So is `save_point` on the same line, as of 2026-12-30**: the digest of the save point that the
run opened on, as its `load` spelled it. A play-on from the run needs that save point to be
there still, so a page holds it against the `sha256` of the agent's save points before a person
chooses the cut. Its absence means that the run opened on none, and then nothing can play on
from it, or an emitter older than that date.

**So is `beside` on the same line, as of 2026-12-31**, the run whose model a side talk used while
that run waited, and two kinds of `step` on a `between` line, `fork.opened` and `fork.closed`
(section 2.5). A reader that passes over a kind it does not know reads what it read. No agent's
record of them has been read yet.

**So are `reason` beside `analysis_refusal` and `runs_not_held` on `chat`'s `run` line, as of
2026-12-30** (sections 2.8 and 2.5). `analysis_refusal` is the sentence that it was and stands
first on its line. A reader that knows neither member reads what it read. **The version in
`emitter` names the commit of its build as of the same date** (section 2.4). It is the
version of the emitter as before, and a reader that compared it whole now tells two builds
apart. The absence of each is told in its section.

**The files of failed loads belong to what an ordinary `preload` is given**, as of 2026-12-30
(`weaver-analysis-Spec` section 4), each in its place in the order. After a crash a `load` can
fail before the next good one, and only the failed run's own file then names the run before
it. So the reader gives every run's file from the crashed run on, one that holds nothing but
its `load` among them. Where one is missing, the refusal of a file with no `end` names the run
that no input holds. That sentence is for a person, and no member carries the name.

**A change to what the emitter emits is a documents act through this
contract**, not a code act that the contract follows. That is the direction
of the ask in section 3, which is why it is named there rather than
performed here.

## 8. Conformance

**This contract is cited by both parties.** `weaver-web-Spec` section 7.3
took it with the act that landed this text, and `weaver-analysis-Spec`
section 0 names it among what that document is written against as of
2026-09-06, the citation having been owed since the signals reader's clause
landed at issue #451.

**Section 3's asks have landed and the wire tells the states apart.** The
two counts landed at PR #462 and #463 and the weights hash with issue #465,
each an additive member per section 7. A reader meeting an older emitter
finds the counts absent and cannot key its store, whose primary key is the
run, the turn and the position, so it stores what crosses and addresses by
ordinal within a run and turn, converting nothing. A reader finding the
counts and no weights hash can key its store and cannot join the run to
the catalog. Each state is a fact on the wire rather than a version to
negotiate.

**What this contract asserts is asserted in the parties' Specs and not
here.** A contract carries no assertion records of its own, per the
Document Format, and the clauses above trace to `weaver-web-Spec` section 9
on the reader's side, which gains the rows for the derivation at ingest and
the uncertified refusal with the act that lands this text, and to
`weaver-analysis-Spec` section 5 on the emitter's, whose clause for the
signals reader landed 2026-09-05 at issue #451.
