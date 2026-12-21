# Brief: Weaver Analysis reads the trace from Weaver Web's store

Act `act/trace-store`. Brief from the Planner on 2026-12-21, at the operator's request of
that date. The plan was accepted, with its answers, on 2026-12-21.

## The goal

**The trace file is gone.** Since version 11 of `weaver-admin-operator-contract` (section
8.5, the operator's approval of 2026-12-17), the agent's admin service streams each trace
line out over admin-con, numbered and hash-chained, and Weaver Web is its one customer.

**Weaver Web's catcher writes one file per run**, with the lines exactly as received
(`weaver-web-Spec` section 7.11). It keeps a catalog of feeds, runs and breaks in its
database.

**The operator's goal for the trace ends with the Weaver Analysis tabs reading that
store.** This act shapes this crate's side of it.

## What was found first

**Today every feed line is skipped without a word.** A feed line is
`{"n":..,"prev":..,"event":{...}}`. The event parse expects the envelope at the top level,
so it answers nothing for a feed line, and the drain skips the line as malformed. Every
reading over a run's file would come back empty and report no fault. The act fixes this
first.

## What is ruled (2026-12-21)

- **The input.** Weaver Web passes one or more run files as path arguments, in feed
  order, opened read-only.
  - Whether a path is the store's own file or a copy is Weaver Web's side.
  - This crate never finds a file itself.
  - Standard input stays for a bare record.
- **Both forms are read.** The feed form is a run's file. The bare form is the recorder's
  lines with no feed envelope: the fixtures, the evidence from before version 11, and the
  measurement drivers' output. The first line tells them apart.
- **Report only.** This crate reports what it computed from the bytes: each file's first
  and last line, its first `prev`, its last line's hash and `end`, and every break.
  Weaver Web checks those against its catalog.
- **A dropped run refuses the whole reading, by name.** A dropped run's file is removed
  and its catalog row kept. A path that does not exist is never skipped.
- **Joins across instances stay Weaver Web's.** No tab needs this crate to judge one.
- **Closed runs first.** An open copy is read to its end, saying the run's `end` was not
  in the copy. A partial last line is said and never parsed.
- **`runner` is carried as a record fact beside `stack`.** This is the load's new
  Elections member, `{"interpreter":..,"tree-sha256":..}`. `lens` leaves it out, and
  `derive` carries nothing of it.
- **The owed rewrite of the sink passages folds into the Spec child.**

## The sub-acts, in order

- **A. docs:** the Spec's sections 1, 2, 5 and 6; the web contract's sections 2.2, 2.3 and
  2.4; and the owed rewrite of every passage that assumes a trace file or a sink.
  There is no code in it.
- **B. code:** the feed's parse and check, not wired into any verb. It checks the strict
  shape, the numbering, and the chain over the bytes received, reads each body, and says
  each break.
- **C. code:** every verb reads the feed form. It adds the header's `feed` member, the
  wholeness rule's feed conditions, and the refusal of an absent file. Each fixture
  wrapped as a run's file gives the same readings and run digests as its bare form.
- **D. code:** breaks in each reading's output.
  - `transcript` writes a break line in place.
  - `compare-runs` is incomparable across a break.
  - `read`, `derive` and `preload` refuse over one.
- **E. code:** `runner` carried as a record fact.
- **F. code:** fixtures from real service output. These are two of WeaverAgent's trace
  contract test recordings, made live on 2026-12-20 with a stub model and public on its
  main: a gap under `mark_gap`, and a large event carried whole. Each is pinned by its
  sha256 and names its source. A run from a real model comes after the first walk.

## The scope boundary

These are outside the act:
- a reading across a dropped run;
- a feed's files merged by line number;
- judging a join between instances;
- the memory a long run's file costs the verbs that read their whole input (#41).

This crate reads no catalog and no database. It dials nothing, as before.
