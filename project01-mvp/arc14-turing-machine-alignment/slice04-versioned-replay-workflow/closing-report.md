# Arc14 / Slice04 CC execution report — proposed, independent review pending

Date: 2026-10-30. This is CC's implementation report, not slice acceptance.
All eight F rows remain open for CDC disposition. Arc14's all18 findings/all6
composition rows remain the governing denominator; no row was self-accepted.

## Candidate

The issued 271-line implementation prompt remained byte-identical at SHA-256
`978766638cbee5b5d4a7ff7fc063645d1b03f56b4a73a69fedddef36a73eab5f`, planning
issue `77bf754cbe3cc1ef370eb6bdaba4dae0b95f3a24`, after accepted03 planning
`fe3bd1f48e17029222813882ce9a898abfceec88`. Source began clean at
`91844b3b478753bc42c4c7369e4b910b8d9de74b` and was committed as
`7e9b5ba9a0c78a31df2a93278fa73ff4b37289f0` on
`codex/oxurack-module-behavior-installation`.

The six committed paths are exactly `Cargo.lock`, root `README.md`,
`crates/oxurack-core/src/rng.rs`, and Turing package `Cargo.toml`, `README.md`,
and `src/lib.rs`. Cargo reconciliation removed only the TM package's unused
serde edge. There is no algorithm, runtime, test, fixture, clock, port, MIDI,
seed, or checkpoint change. Core Patch RON and serde remain. The crate-root
checked example verifies seed42, physical length16, q.5, mixed Volts weights,
first register/DAC/noise/Volts values, and held read behavior. Current replay and
migration explanations identify mk2-v1, actual locked rand0.10.1 Xoshiro256++,
SplitMix expansion and draw mapping, reset/no-draw semantics, and measured
architecture limits. The root README provides the exercised corrected
rack-live/Scope/rewire/force/weight/rejection/save/fresh/cleanup sequence.

The ordinary source commit first hit `Operation not permitted` creating the
linked worktree's `.git/worktrees/.../index.lock`. Before the authorized narrow
host escalation, the cached index was verified empty of staged inputs and the
lock file absent. The exact-path commit then succeeded; no lock was removed.
Source is clean at the committed candidate. Initial source `git diff --check`
passed. Full pre-edit reads, extents, source-cited readback, query population,
and initial gaps are recorded in `ledger.md` before implementation.

## Gate results

All post-final-edit gates listed in the issued prompt ran. TM default, rack,
midi-io, all-features/all-targets, default/rack doctests, core all-features,
graph, facade all-targets default and no-default, and umbrella example builds in
both modes passed. Strict Clippy with `-D warnings`, rustdoc with
`RUSTDOCFLAGS='-D warnings'`, `make lint`, locked metadata/tree, and diff-check
passed. The checked TM doctest passed in both modes; the exact 16-step weighted
`mk2-core` and recording-sender `validated-midi` examples exited0. Metadata
shows TM features `default,midi-io,midir,rack`, no serde feature/direct
serde dependency. Both the former feature command and a copied unchanged locked
offline external consumer fail specifically because TM no longer provides
`serde`; these are explicit compatibility negative controls. Only TM's Cargo.lock
serde edge was removed. Existing public Patch save/load/replay tests pass.

The restricted `make test` attempt is retained at
`/tmp/arc14-slice04-cc-gates/make-test-restricted.{stdout,stderr}`: 146 passed,
4 failed, 3 ignored. All four are the expected restricted MIDI initialization
failures (`MidiInit` where `PortNotFound` was expected). The packet-authorized
single unchanged host retry completed successfully and ended with
`✓ All tests passed`, including `oxurack-rt` 150 passed, 0 failed, 3 ignored and
all doctests. That command's terminal output is the process receipt for session
71278; the tool wrote no raw file, so no fabricated log path is reported.

Fresh `mk2-core` release binaries were built for aarch64 and x86_64 Apple Darwin;
`file` confirmed both, and the x86_64 executable ran under Rosetta on the same
arm64 host. Across six representative controls and three Volts weight vectors,
all18 actual arm64/Rosetta CSV pairs were byte-identical (128 data rows,129 lines including each header). The independent
fixed-width primary oracle checked all4608 data rows: register, DAC, main/Volts
float bits, notes, velocity, RNG noise, gate, seven Pulses stages and four
conjunctions. It passed, including its frozen seed42 stream self-check. This is
one-host 64-bit evidence, not cross-host/32-bit or complete LFO replay evidence.

The fresh plain finite runs matched retained accepted-source hashes exactly:
MIDI 2000/15 lines `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`;
LFO 10000/78 lines `0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`;
expander 1000/2 lines
`5f992af1ea71a24d96ab9fed04d86adcdd6e85aedc395164c0a45eeb5bdfccb3`.
An additional selected expander Scope capture has 5003 lines, zero overwritten
rows, SHA-256 `cc4788ee8f316487b666d2409e409a861096461f8603d607f382b54d6bee4914`.

The actual full interactive live rehearsal used readiness and observed sample
progress barriers, not fixed-delay assumptions. It disconnected LFO CV before
q tests; rewired and restored the MIDI gate; exercised force modes and valid/
invalid weight edits; inspected Scope; paused, saved configuration and Scope;
then loaded that saved RON in a separate process and verified restored values,
routes, sample-zero startup and first generated event. Played/fresh sessions
exited0 with 72/12 MIDI rows, no endpoint, sent0, overwritten0. The played run
completed at sample10743 and retained 85944 selected Scope signal rows plus72
MIDI rows; its 86017-line CSV SHA-256 is
`779ef0391920265a7369febc7832c9307dc992d1a173dda726beee96f3486e1a`. The fresh
Scope CSV has7348 signal rows (7349 lines), SHA-256
`ccba854c03c773713cd22ee8e8c871105a09d41762a2218ab902060f91a91f2f`. The played
saved RON SHA-256 is `2bc02138851f172b2f0cc043119c86e944b57975393e984902aaf288fa17a0e0`.
The played run retained raw Volts0.5 before weight edit and0.3 after weight1=0;
rejected1.1 left the getter at0. Fresh output begins `376|90 37 4F`. CLI pause emitted panic cleanup; no physical listening claim is
made. Duncan's corrected musical witness remains reserved.

## Evidence and limits

Actual command argv/stdout/stderr/exit files are under
`/tmp/arc14-slice04-cc-gates/`. Architecture CSVs, run metadata, byte equality,
and independent-oracle result are under `/tmp/arc14-slice04-cc-architecture/`.
The live commands receipt, stdout/stderr, both Scope CSVs and played saved RON
are under
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/arc14-slice04-cc-live-y6us5zi4/`.
The isolated copy of the unchanged old serde consumer is under
`/tmp/arc14-slice04-cc-serde-consumer/`. No repository archive or new product
artifact was added. The independent oracle's first invocation had a retained
harness filename mismatch (`.stdout` vs required `.csv`); byte-identical actual
stdout files were placed at the expected names, after which all rows passed.
The previously failed CDC fixed-delay rehearsal remains at its original
historical path and is not replaced or erased.

CC proposes all F01–F08 as implementation-complete for independent review, while
keeping every ledger row open. In particular, F08 only means scoped records and
candidate are ready for CDC: CDC must independently review source/evidence, walk
TM15–18, assemble all18 findings/all6 Arc14 rows, close and retrospect, and
record the fresh independent Sol/high review assignment. Higher-scale replay and
Duncan's corrected musical witness are unproven and remain open. No main
integration, successor arc, release, endpoint, or external delivery is included.

Sole CC planning writes were `ledger.md`, `slice-plan.md`, and this report. Source
commit `7e9b5ba9a0c78a31df2a93278fa73ff4b37289f0` and planning closeout commit
are to be returned to CDC with S and W clean. The sole original untracked W audit
input remains untouched. After the planning receipt commit, CC explicitly hands
back both worktree/index ownerships; CDC's independent review begins only then.


## Correction01 execution — 2026-10-30; proposed, CDC review pending

CC committed the two-README correction as
`8e6055d522d8f58d4b13030010a6a02d2d6e42f4`. The main-gate diagram now includes
newest-bit AND sampled clock-high before `StepOutputs::gate`, names
`read_outputs(false)`, and states rawVolts remains unchanged. The root runbook
now has separate sample-clock phases, explicit sample barriers, no-paste-all
instruction, fresh output path guidance and save-success checks, exact restored
marker/mode/weight expectations, and a full fresh `rack-live` launch/run/save.
No runtime, test, fixture, manifest, lockfile, feature or version changed.

Fresh after-final-edit gates all exited0: `make lint`; strict four-package
all-feature/all-target Clippy; warning-denying four-package docs; default and
rack TM doctests; umbrella example builds with default and no-default features;
`git diff --check`. The existing Cargo `block v0.1.6` future-incompatibility
notice remains. Fresh finite traces exactly matched retained hashes: MIDI
2000/15, LFO 10000/78, expander 1000/2. Full argv and output receipts are
listed in the ledger under the correction02 live receipt's `gates/` directory.

The final actual live recipe used the fixture, eight Scope selectors, capacity
200000, no MIDI endpoint, observed readiness/status, and eight sample-relative
barriers. The played process exited0 at sample10527 with72 generated rows,
84216 retained Scope signal rows, sent0 and overwritten0; expected force-mode,
Volts/note, q, rewire/restore, watch, rejected-value/getter, and panic-cleanup
observations are retained. Both save commands reported success. The fresh process
reported sample0, mk2-v1/force_one/weight1=0, restored `pulse_2_4` route, ran to
sample852, and exited0 with10 generated rows beginning `376|90 37 4F`, sent0 and
zero Scope overwrites. The saved and both Scope files' paths/hashes, complete
streams, ordered commands, barriers, CSVs and receipts are in
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-correction02-live-eu6o72mi/`.
Earlier harness mistakes and the exit0 file-collision attempt are preserved and
explicitly excluded as final fresh evidence under the correction01 path; the
final run uses unique output paths. Detailed chronology and gate commands are
in `ledger.md`.

CC proposes F06/F08 corrected, not accepted. F01–05/F07 retain their original
CDC disposition and source/date. Every row remains open to CDC authority; the
all18/all6 walk, independent Sol/high review, corrected Duncan listening witness,
Arc14 closure, and downstream work remain pending. No endpoint, main integration,
successor, release, push, PR, deploy or notification occurred. This correction is
execution1/5; the `correction02` temp filename is only the final unique run
label, not a second correction. The worktree remains at the one correction
commit with exact scoped paths; final W commit and clean handback are recorded
below after they occur.

## Correction02 execution — 2026-10-30; proposed, CDC review pending

CC committed the sole authorized root README finite-command path correction as
`95d50851d07dd9cbcf0c2150c6dd03431db6a9ff`. The finite example now points at
the same actual saved correction02 RON as the save/fresh instructions. The
literal command exited0 with nine MIDI rows beginning `376|90 37 4F`; Scope
reported 1,000 samples, 2,000 signals, raw Volts0.3/note55, sent0 and
zero overwrites. The existing saved RON's SHA-256 was unchanged before/after.
`make lint`, `git diff --check`, and the save/fresh/finite reference check passed.
Exact command and raw receipt are recorded in `ledger.md`. The previous
correction01 failed assertions and non-fresh file collision remain preserved and
excluded. Correction execution is 2/5. F06/F08 are proposed corrected only;
CDC review and all higher gates remain pending. No full phase/host/native rerun,
endpoint, push, PR, deployment, notification, or successor occurred.

## CDC acceptance and bubble-up —2026-10-30

[Independent review03](cdc-verification.md) accepts all8F on95d5085,2/5
corrections; CC final receipt5c4f341. Exact current vs retained commands/revisions,
restricted/host failures, temporary inventories and historical record limits are
in that review. Six native/runtime claims retain7e9b5ba/date; affected docs/full
phases8e6055d/date; final finite/lint/diff/path proof fresh95d5085. This is CDC's
acceptance, distinct from the preserved CC proposals above.

The assigned final increment is delivered: actual unsupported-feature withdrawal,
working configuration serialization, precise named replay/version/migration,
checked public example and actionable current instrument instructions. TM15–18
now close; all18 software findings have dispositions, no drop/no-op/deferral.
No new structural arc scope was discovered; the two corrective doc iterations
fulfil the existing promise. No durable supporting artifact was produced;
first-class prompts/close-set plus inventoried original temporary logs suffice.
[CDC retrospective](cdc-retrospective.md) is complete and separate.

All6arc rows still require composition/fresh independent review and Duncan's
corrected musical witness. CDC now assembles/reconciles that work; this child
is not arc closure, main integration, release or Arc07/05 authorization.
