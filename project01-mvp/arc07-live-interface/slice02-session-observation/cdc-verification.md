# CDC independent verification — Arc07/Slice02

## Current verdict — 2026-10-29

**Accepted: Slice02 implementation is closed at source
`095494e54f6bb7b62e40563c8abb681f6515bce7`; SO-01–SO-05 are done.** This CDC
context inspected CC's actual correction02 and independently reproduced its
affected proof and every mandatory current native gate. Previously independent
evidence is retained only with the applicability assessment below, at its
original `4e450c0`/2026-10-15 identity. No product code was repaired by CDC.

Author/context: assigned CDC `cdc_slice02`, independent of the historical CC
that authored `095494e`. Duncan's 2026-10-29 authorization selects framework 3.0.1,
Two-Contributor Autonomous/Expedited Mode, OpenAI/Codex `gpt-6.1-sol`/high for
CDC and `gpt-6-luna`/high only for a necessary CC repair. These are requested
tool settings; unreported backend identity and the historical CC's model remain
unknown. No new CC context was assigned and no replacement implementer return
is invented. Correction budget remains **2 executed of 5**.

This is the active slice verdict under the
[recorded workflow transition](slice-plan.md#autonomous-mode-authorization--2026-10-29).
The preceding [CRC record](crc-verification.md#correction01-independent-review--2026-10-15)
remains an immutable historical review of `4e450c0`, including its changes-required
verdict, failed witnesses and two accepted rows. It is not a competing current
assessment of `095494e`. The [CDC retrospective](cdc-retrospective.md) is complete
and separate from acceptance.

**Closing follow-through boundary:** shared arc/project/status header
reconciliation is pending the other planning writer's ownership handoff. This
record contains the actual slice-to-arc bubble-up and exact accepted source.
No shared parent file is claimed updated by this closeout. Stop before Slice05,
Arc14 or any other slice; no merge, push, PR, deployment or endpoint operation.

## Assignment, roots and stable candidate

- R: `/Users/oubiwann/lab/oxur/oxurack`, protected main
  `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`, clean at intake/rechecks.
- S: R`/.worktrees/codex-oxurack-module-behavior-installation`, branch
  `codex/oxurack-module-behavior-installation`, clean and held stable/read-only
  at `095494e` throughout review; parent
  `4e450c06fe8af9813884ce05f74beb334ab6b310`.
- W: R`/.worktrees/planning`, branch `planning`; handoff/preflight `4e27515`,
  historical CC return `6f6af1f`. A separate writer committed eac9f4e during intake;
  its Arc14/sequencing changes are preserved and are not this review's work.
  Only Slice02-owned records were mutated here. Protected untracked
  `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/` was not read,
  edited, staged or removed. Shared parent paths were held after the conflict
  was detected and reported. Index was empty before this closeout's staging.
- Current preserved assignment: [cc-prompt-iteration02.md](cc-prompt-iteration02.md),
  all 209 lines; SHA256
  `77a6f9e9e7ee3c5e5ddb3ad1975118a79b997928a435ee49294db1123b7ffa7e`.
  Original and iteration01 prompts also remain byte-identical. Directive14
  D1–D3, the five original criteria and original non_exhaustive/musical
  requirements govern; D4/D5 and new audit alignment are outside this work.

The committed delta is exactly two permitted files, 115 insertions/2 deletions:
`crates/oxurack/src/observation.rs` and
`crates/oxurack/examples/rack_live/control.rs`. Inspected
`git diff 4e450c0..095494e -- <both paths>` and the complete affected definitions
and tests. No fixture, dependency/lock, producer, graph, engine, lifecycle,
persistence, Scope, playback, docs or successor source changed.

Required review intake included the full current prompt, slice plan, ledger and
CC closing report; dated correction01 review/specimen; directive14 D1–D3;
original public shapes/enum policy and exact three-way musical recipe; current
project/arc direction; framework 3.0.1's role/Autonomous contract; PM README,
layout/filename, closing/bubble-up and change rules; work-verification entrypoint
and all five guides; Rust 2.0.0 with EH-01, TD-07 and CLI-27; testing gates; and
methodology stewardship. Framework/Rust broad-read clips were recovered before
source review. The initially clipped historical status middle was recovered
later; the visible current header governed intake. Historical and current
reading limits are disclosed in the retrospective, not backdated.

## Independent source and behavioral assessment

1. **SO-03 terminal state and enums.** The sole writer
   `Journal::mark_unavailable` uses `get_or_insert`; all terminal callers now
   preserve the first cause. The inline regression drives actual sequence
   exhaustion through `publish`, then actual staged CableId failure and a
   direct StagePosition report; the exact error remains Sequence. Existing
   first-staging-error mapping and WrongFacade-before-exhaustion/cursor
   immobility tests also pass. Exactly PatchOrigin, ObservationStart,
   ObservationCounter and TagMatch receive the prescribed attributes. Both
   external SessionView matches add explicit `<unknown-origin>` fallbacks;
   File/InMemory/None branches retain their behavior. Both downstream/example
   feature builds pass. EH-01's typed recoverable errors and original TD-07
   policy are satisfied without changing successful rack mutations.
2. **SO-04 production gap recovery.** Actual `flush_watch` still reads at most 32
   records. Its exact half-open gap now explains missing history cannot be
   reconstructed, offers `status`, `cables`, `label get <target> <kind>`, and
   retains watch off/on resume-at-now instructions. The real LFO fixture test
   starts Now, performs 1025 accepted alternating Clock BPM writes, and verifies
   `[base,base+1)`, retained sequence `base+1`, exactly 32 lines, sample and running
   immobility. It calls the real facade and watcher, rather than constructing
   a page/formatter. Diagnostic output stays separate from MIDI stdout.
3. **SO-05 real musical variant.** At sample 200, CLI subject and direct live
   control both set TM write_probability 0.25 alongside Clock 90, LFO 1, metadata
   and the Affine 0.25 cable edit. Both getters are asserted; saved RON and fresh
   getters also assert 0.25. The independent reference edits the original Patch,
   not the subject's saved file. Full nonempty MIDI/Scope comparisons remain
   for the next 1000 samples and fresh 2000-sample replay; the untouched control
   must differ in both MIDI and Scope. All assertions execute in both feature
   matrices. No TM production defect or hardware/listening result is claimed.

The all-target logs explicitly contain passing
`first_terminal_failure_is_preserved_across_later_failures`,
`watch_gap_reports_current_state_recovery_without_advancing_music`, and
`scope_and_save_leave_live_control_continuous_and_replay_matches_for_2000_samples`.
This is selected, nonvacuous proof. Existing observation integration, native
owner/Scope/cleanup and mutation-after-exhaustion tests execute afresh too.

## Current native commands and results

Run in S at the stable candidate, rustc 1.99.1
`58cf8f9c3`/cargo 1.99.1 `5f94df478`. Native Cargo/Make gates ran serially.
Scratch logs: `/tmp/oxurack-cdc-slice02-20261029/`; results below preserve the
actual selected populations and failures. No source adjustment occurred between
the restricted attempt and host retry.

| Command | Exit / independent result |
| --- | --- |
| `cargo test --locked -p oxurack-core --all-features` |0;452 unit+5 integration+9 seeded+2 doctests =468 passed,4 groups |
| `cargo test --locked -p oxurack-graph` |0;68 unit+1 integration =69 passed,3 groups including empty doctest group |
| `cargo test --locked -p oxurack --all-targets` |0;238 passed,21 groups;50 rack-live tests |
| `cargo test --locked -p oxurack --all-targets --no-default-features` |0;236 passed,21 groups;50 rack-live tests |
| `cargo build --locked -p oxurack --examples` |0 |
| `cargo build --locked -p oxurack --examples --no-default-features` |0 |
| `make lint` |0;workspace Clippy and rustfmt check pass |
| `cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings` |0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps` |0 |
| restricted `make test` |2;RT146 passed/4 CoreMIDI init failures/3 ignored; not a passing full workspace gate |
| unchanged, authorized host-access `make test` |0;36 groups/1070 passed/0 failed/3 ignored, including RT150/0/3; Make reports all tests passed |
| `git diff --check` |0 |
| `git diff --check 4e450c0..095494e` |0;committed candidate delta checked as well |

Restricted failures are exactly
`midi_io::tests::test_list_input_ports`, `test_list_output_ports`,
`test_open_input_nonexistent_returns_error`, and
`test_open_nonexistent_port_returns_error`. The listings report
`MidiInit("MIDI support could not be initialized")`; nonexistent-port tests
receive that initialization error instead of PortNotFound. The unchanged host
retry passes; this does not erase the restricted failure or establish physical
timing/soak acceptance. Existing `block v0.1.6` future incompatibility and
no-default `cables.rs:255` unused-mut diagnostics remain visible and unsuppressed.

Fresh headless executions of the existing, freshly built example also passed:

| Command from S | Exit / rows / SHA256 of complete stdout |
| --- | --- |
| `./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000` |0 /13 / `98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b` |
| `./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-lfo.ron --samples 10000` |0 /70 / `988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c` |

Complete stdout was counted with `splitlines()` and hashed with SHA256; both
full hashes and exact 13/70-row counts were asserted. No MIDI-output option was
used. CC had retained old finite receipts despite the prompt's fresh-run gate;
these are actual new CDC executions, resolving that check omission without
pretending CC ran them or consuming another implementation correction.

## Retained independent evidence and applicability

Retain the **2026-10-15 CRC evidence at `4e450c0`**, not as a rerun here:

- SO-01's literal 21 owned payloads/envelopes, independent Bevy readers and core
  setter without optional staging, from the preserved correction01 specimen,
  results matrix and observations. The actual delta changes no core producer,
  payload, typed message/reader, dependency, fixture or normal publication path.
  The sole journal behavior change is after terminal exhaustion. Current core,
  graph and facade gates additionally pass. Nothing undermines the prior oracle
  after its explicitly retained PatchLoaded stem correction.
- SO-02's independent original regression/candidate/lifecycle/removal/parallel-ID
  evidence. No lifecycle identity, private candidate, envelope, stable cable
  staging or cleanup implementation changes. Relevant native regressions also
  pass now; the pinned CRC archive's distinct observations retain their original
  date/source and are not re-created or relabeled.
- SO-03's prior independent boundary/overflow proofs, SO-04's actual stdin-open
  default/no-graph sessions, EOF/SIGINT and 1100-Clock/1024-record final backlog,
  and SO-05's unchanged metadata/query obligations. The delta changes no parser,
  owner scheduling, input termination, Scope, cleanup, query or retention policy;
  current native integration suites pass. Watch text and musical setup changed
  and were therefore rerun through their actual production paths, as above.

All six historical supporting artifacts in this slice's `artifacts/` remain:
initial and correction01 regression patches, initial and correction01
observations, `crc-validation-results.tsv`, and `crc-correction01-results.tsv`.
Their accessible source/method/results and the actual narrow diff support this
retention. No prior CC-only attestation is promoted by retention. Historical
initial/correction01 failures, CRC's corrected test-oracle mistake, formatting
attempts and post-edit intake recoveries remain recorded. No new durable support
artifact is needed: exact commands/results are here, executable tests are in the
pinned candidate and scratch logs/traces remain in `/tmp`. The two new CDC Markdown
files are canonical first-class records, not supporting-artifact payloads.

## Current row walk and bubble-up check

| Row | Final disposition | Independent basis |
| --- | --- | --- |
|SO-01|done|Retain CRC4e450c0/2026-10-15 literal 21/typed-reader/no-staging proof with the explicit unaffected-path rationale; current producer/graph/facade gates pass.|
|SO-02|done|Retain CRC4e450c0/2026-10-15 transition/candidate/cable evidence with the explicit unaffected-path rationale; native regressions pass at `095494e`.|
|SO-03|done|Fresh first-cause regression, source attributes and downstream builds; current cursor/gap/counter/exhaustion native suites plus applicable prior independent boundary proof.|
|SO-04|done|Fresh real 1025-write watcher/recovery proof and current 50-test owner suite; retain unchanged real CLI/EOF/SIGINT/backlog evidence at its date/source.|
|SO-05|done|Fresh three-way TM.25 continuous 1000/fresh 2000 nonempty MIDI/Scope comparison and untouched negative control, fresh full finite hashes; current metadata/query suites.|

Five opening IDs, five final done rows, zero deferred/no-op/open rows. Original
criterion/Verify/significance/origin cells remain unchanged. The existing CC
return and its limits were reviewed; no new CC return was manufactured.
Scoped planning checks pass: compare all five original criterion/Verify/
significance/origin cells against eac9f4e; check historical ledger text and the
complete CC report remain byte-preserved; check all three prompt hashes and
historical CRC record; resolve local Markdown link targets; `git diff --check`.

Against Arc07's executable plan, Slice02 supplies the assigned session-observation,
runtime/current metadata/tag/watch capability through the existing rack-live
entrypoint on the accepted source branch. Positive preservation includes the
same MIDI owner and cleanup, successful mutation/playback after observation
failure, exact cursors/gaps, Scope boundaries, seeded examples and legacy
full-list notes. Source acceptance is distinct from main integration.

**Silent-drop diff:** no assigned Slice02 capability remains missing. D4 note
identity/authorship/history and D5 terminal completion were explicitly outside02;
03 controller/config,04 external transport, Arc13 catalog/checkpoints and Arc08
physical timing/coverage/resources/soak/final acceptance retain their owners.
Both A-07-01/A-07-02 and P-01–P-06 remain open; accepted prior arcs, Slice01 and
P-07 remain accepted. This child does not establish arc/project composition.

**Arc-plan decision:** this implementation review discovers no architecture,
scope or sequencing amendment. The separately authored eac9f4e successor plan
is preserved without audit integration or technical assessment here. Current
parent headers still need a routine status update from 'CDC review next / three
SO rows open' to this accepted source/review/retrospective and explicit pause.
That update is pending ownership coordination, not an unresolved source defect.
This D-only record provides the complete bubble-up for the receiving owner.

The closing commit contains only `slice-plan.md`, `ledger.md`,
`closing-report.md`, `cdc-verification.md`, and `cdc-retrospective.md` in this
slice; its actual hash is returned at handoff. Preserve unknown-owner files and
stop at the Operator's 2026-10-29 boundary. No successor prompt was issued.
