# CC initial execution record

**Status:** implementation and bounded execution complete; source receipt prepared for independent CDC reproduction. No ledger row is independently accepted.

## Authority and repository pins

- Immutable assignment: `cc-prompt.md`, 272 lines, SHA-256 `b0dd65e6b72c6cf93db15883d8f0110093edba50fdedd1e568e9f79c16d8578d`.
- Planning worktree W: branch `planning`, commit `7f6cd5ce8ce438db308cb5ed2ae020f3227fff2a`.
- Implementation worktree S: branch `codex/oxurack-module-behavior-installation`, commit `0d5259e3e511bbeb6487044c373cd70e2a16a60c` (verified clean before edits).
- Protected main: `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad` (verified clean).
- W contains only the pre-existing untracked `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/`; it is protected and untouched.

## Governance and implementation contract readback

Read the complete CC packet, Slice03 plan and ledger, W `AGENTS.md`, active Arc14 plan and ledger, project plan authority/current direction, CDC directive, Slice02 plan, and Slice02 verification review04. The assignment authorizes only the fixed Slice03 allowlist and named bounded W records, exact-path local commits, and proposed-done evidence; CDC retains independent acceptance. No source edits or new investigation have occurred.

The fixed output contract adds a non-exhaustive `PulsesOutputs` with seven clock-masked physical pulse stages/four AND terms, while retaining six old adjacent-bit software pulse outputs unchanged. It adds a raw five-weight Volts sum and optional note readout. Weights default to ones, persist across reset, validate finite inclusive `[0,1]` atomically in index order, and never affect the old two-draw engine stream, register, or main/secondary outputs. The facade adds 14 outputs (51 total ports) and five saved Float parameters (16 canonical parameters, 17 getter/setter registrations including the legacy alias); fixture/MIDI, bounded live/saved behavior, old fixtures and frozen traces retain their agreed contracts. Exact formulas, stage selection, default/reset semantics, typed errors, transport publication phase, fixture literals, cleanup MIDI vectors, compatibility hashes, host matrix and gate commands remain as frozen in `cc-prompt.md`.

## Source and evidence preflight

Read all allowed engine sources (`lib.rs`, `outputs.rs`, `error.rs`, `engine.rs`, `quantizer.rs`, `replay_rng.rs`, `shift_register.rs`, `rack.rs`) and the complete `mk2-core.rs` example. In the engine, reviewed the full production path, frozen seed-42 rows, checked updates, invalid-value and reset behavior; quantizer boundary/tie/range evidence; fixed DAC exhaustive proof; RNG draw contract; and adapter schema, spawn/candidate/atomicity/accessor/publication/lifecycle test sections. Reviewed the complete facade `tests/turing_machine.rs` helper/oracle, seeded trace, snapshot/save/replay, scope and lifecycle sections that will need additive readouts while preserving exact extant populations. Read core `rng.rs`, clock production, MIDI sink schema and bounded cleanup path.

Read the full module README, root README including MIDI/live/Scope/save/replay/lifecycle instructions, and complete MIDI, LFO and test RON fixtures. Existing MIDI/LFO fixture content and historical test fixture bytes are to be preserved except for the prompt-authorized new fixture construction. Current fixture contracts confirm seed 42, normal mode, the existing MIDI path, and LFO change-CV route.

Read the complete original audit README, instrument tutorial, source comparison, Rust audit and alignment recommendations (read-only). Read the required main and Pulses/Volts source-to-net documents; independently parsed required XML pin records. Main hardware confirms the staged shift-register chain, B8 as newest, and four two-input clocked AND gates feeding the PULSE paths. Pulses hardware resolves the fixed 1&2, 2&4, 4&7, and combined four-input AND paths. Volts hardware resolves five pot wipers into a grounded equal-value summing path and inverting op-amp output stages. These observations support the frozen mapping; they do not enlarge Slice03 into a hardware re-audit.

Loaded the complete required collaboration, Autonomous Mode, planning, work-verification, testing, implementation-prompt-authoring and Rust-guideline instruction set. Some combined terminal outputs clipped at command limits; every clipped section needed for this preflight was recovered with bounded reads. No whole-allowlist reading requirement was imposed, and untouched unrelated source remains uninspected.

## Pre-edit boundary

Implementation is limited to the Slice03 allowlist in S and the bounded execution records in W. The ten ledger rows begin open; CC can provide proposed-done evidence only. No fixture redesign, consequential contract choice, unrelated investigation, external action, push, merge, PR, notification or endpoint access is authorized. Before a genuinely unlisted path is changed, CC must request a concrete scope decision. The next work is implementation and focused independent-oracle tests against the already fixed packet.

## Intake sequencing correction (recorded after recovery)

The earlier “pre-edit boundary” and “No source edits ... have occurred” statements describe an intake checkpoint that was not complete and are superseded by this correction; they must not be read as a claim that the lifecycle helper had been preflighted before implementation. Before the first source edit, I had read the assignment and authority records, the hardware/audit material, the listed engine sources and core example, the crate facade integration test, and the existing README/fixture material described above. The first production edits were to `outputs.rs`, `error.rs`, `engine.rs`, and `rack.rs`; the corresponding public re-export and focused core tests followed. At that point, I had not yet read the exact lifecycle test `edited_live_snapshot_restart_matches_independent_expected_trace_and_scope` or its shared helpers.

After the omission was identified, I read that lifecycle test and its helper implementations, along with the facade's persistence, cable-edit, lifecycle, and `lib.rs` paths. This later read supports the planned continuation because it shows the actual live-edit publication boundary: an already pending snapshot can publish once, then the next Consume captures changed runtime settings; it also supplies the existing continuation/save/fresh-process comparison structure, independent original-Patch baseline, Scope assertions, and removal-time MIDI cleanup path. The new proof will follow those helpers and add target-specific literals without weakening or substituting for the existing population. This recovery is chronology, not retrospective preflight; the receipt is not acceptance, and no ledger row is self-accepted.

## CDC-authorized existing-oracle expectation update

CDC authorized the exact one-test extension to the source allowlist: `crates/oxurack/tests/lifecycle.rs`, limited to the independent expected-TM parameter construction in `edited_live_snapshot_restart_matches_independent_expected_trace_and_scope`. The full all-target invocation `cargo test --locked -p oxurack --all-targets` initially exited 101: that test compared the saved snapshot with the old LFO fixture-derived Patch and failed because the new required snapshot contained five `volts_weight_* = Float(1.0)` canonical defaults absent from that old expected Patch. No source or witness behavior was changed to work around the persistence contract. The independently constructed expected Patch now explicitly adds all five typed defaults; it does not read them from the subject snapshot. The preserved exact MIDI vectors, sample-600 cleanup, full Scope population, 79-event count, continuation, and fresh-rack comparisons remain intact. Focused rerun `cargo test --locked -p oxurack --test lifecycle edited_live_snapshot_restart_matches_independent_expected_trace_and_scope -- --exact` exited 0 (1 passed, 10 filtered out). This exception is test-oracle maintenance only, not a design or semantic scope change.


## Implementation and verification receipt

The source change is confined to the original Slice03 allowlist plus the precise
CDC-authorized `tests/lifecycle.rs` expected-configuration adjustment above. It
adds seven clock-masked pulse stages and four conjunctions while preserving the
six old adjacent-bit outputs and original two-draw engine stream; five checked
weights feed the fixed normalized Volts sum and optional existing quantizer
readout. Rack schema, saved parameters, production trace output, fixture, tests,
and both READMEs were updated together. The new fixture and tests exercise literal
seed-42 musical events, live weight and cable edits, invalid-edit atomicity,
cleanup, defaults, persistence, continuation, and fresh-process replay. This is
a CC proposed candidate only.

Focused verification after the final source edits passed:

- `cargo test --locked -p oxurack-mod-turingmachine` (133 passed), with `--features rack` (158), `--features midi-io` (142), `--features serde` (133), and `--all-features --all-targets` (167).
- `cargo test --locked -p oxurack-core --all-features` (452 unit, 5 integration, 9 seeded-spawn); `cargo test --locked -p oxurack-graph` (68 unit, 1 integration).
- `cargo test --locked -p oxurack --all-targets` and `--no-default-features` passed after the expected-Patch update. The latter reports the pre-existing `unused_mut` warning at `crates/oxurack/src/cables.rs:414`.
- Both default-feature and `--no-default-features` `cargo build --locked -p oxurack --examples` passed. `make lint`, strict all-feature/all-target Clippy (`-D warnings`), strict no-deps rustdoc (`-D warnings`), and `git diff --check` passed.
- The pure `mk2-core` executable accepted the mixed weights and emitted the appended fields; a malformed four-weight value was rejected. The `validated-midi` example completed 16 ticks/32 recorded messages without opening an endpoint. `cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features` confirms the core-only dependency boundary.

The required `make test` command was attempted three times with the same argv
`make test`. Attempt 1 used the normal restricted sandbox and exited nonzero:
RT146 passed, four CoreMIDI initialization-dependent tests failed, and three
were ignored. Attempt 2 was an identical retry still under the restricted
sandbox (no host escalation was requested); it reproduced the same four
CoreMIDI initialization failures. Attempt 3 used the identical argv with the
tool call explicitly requesting `sandbox_permissions: require_escalated`; this
was the authorized host-access retry and exited 0 (RT150 passed, 0 failed,
3 ignored). Thus the two restricted failures are retained evidence, and the
third result is genuinely the escalated run, not mislabeled restricted output.

Compatibility witnesses were rerun: original MIDI output remained 15 rows with
SHA-256 `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`;
original LFO output remained 78 rows with SHA-256
`0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`. The
original MIDI and LFO fixture hashes remain respectively
`d433a9b413c1f1c090c389dfd9377565603fa1a31a643245a172b12698699715` and
`903aa2de6fa370fad2a91613fff7ada07c89908d8692ccc20a199cfcbb0bc744`.

The alternate-architecture witness is an executed same-host arm64/x86_64
comparison. A direct `arch -x86_64 cargo` launch failed with `Bad CPU type`
because the installed Cargo executable is arm64; the x86_64 Rust target was
installed, so the example was cross-built then actually run under Rosetta. Native
and x86_64 baseline CSVs matched byte-for-byte (SHA-256
`00dea37e5be8aa113968d3b9bb176744ff7421b991f2da7ada990033eb2d8b44`). A
bounded independent verifier checked 15 control/weight combinations on each
architecture and all 480 clock-high/low rows for stages, conjunctions, ordered
f32 sums, DAC interpolation, and notes. Its initial run failed because the
verification harness incorrectly treated the interpolated DAC as a direct MIDI
note; the harness was corrected from the quantizer contract and the rerun passed.
This is same-host two-architecture evidence, not a second-host portability claim.

The new-fixture bounded live run used no MIDI endpoint. It confirmed stopped
sample-0 readiness, changed `tm_main.write_mode` and a Volts weight through the
public command interface, played/watched/paused, read Scope, saved, inspected
status, then quit. Exit was 0: 719 completed samples, 8 generated MIDI events,
0 sent events, 2,157 raw Scope signals plus 8 MIDI records, no overwrites; the
save retained the typed force-one mode and all five typed weights. A fresh
1,000-sample run loaded that save and produced 8 nonempty MIDI events plus 3,000
raw Scope signals. The live command's first two automation attempts failed
before issuing play because the harness assumed startup text was on stderr;
the corrected combined-stream harness completed the bounded sequence. The
ordinary finite new-fixture run was also checked (600 samples, 6,000 Scope
signals, zero generated/sent MIDI in normal mode); nonempty generated MIDI is
shown by the ForceOne live and fresh runs above.

## Proposed row evidence and disposition

CC proposes E01-E10 done for independent review, with all ten rows remaining
open until CDC reproduces the stable source commit and records its own disposition.
E01-E05 are grounded in `src/engine.rs` and `src/rack.rs` unit tests, including
the exhaustive public truth oracle, literal floating-point bit checks, invalid
bulk/index updates, rack schema/registry and full failure-state controls. E06 is
grounded in `tests/expanders.rs` literal fixture, live edit, rewire, negative
control and cleanup witnesses. E07 is grounded in that integration test plus
`tests/lifecycle.rs`, retaining full MIDI and Scope comparisons against the
independent original-Patch reference. E08 uses `tests/turing_machine.rs`, the
versioned production trace and executed native/Rosetta controls above. E09 uses
the checked `mk2-core` command, executable examples, offline fixture run, and the
two READMEs. E10 uses the feature, package, host, lint, strict Clippy/doc,
architecture, live, compatibility and source-diff gates in this receipt.

Failed attempts are retained above rather than folded into the successful
retry. The two initial live automation errors and the corrected architecture
verifier false start are harness mistakes, not product failures; their corrected
runs are reported with their scope. No endpoint access, push, merge, PR,
notification or unrelated path edit occurred. Exact source and planning commit
IDs and final-tree receipts are recorded in the closing report and ledger after
the commits are made.

## Correction01 execution receipt — 2026-10-30

This appended receipt supersedes conflicting implementation, evidence, command,
and commit claims above where they refer to the first CC attempt. Those earlier
claims and their chronology are retained as historical records. Correction01
ran against the immutable packet (193 lines, SHA-256
`71ead76d1d35adb9a1ac2f2491a846cc84ab6f88c78b0ad69913d09a96ae2466`), from the
clean S commit `f96c7855b92def9b105007e86ca5c8539cf7a193`; the corresponding W
base was `3312be334991000ae9d8b2a41cf2bcfe2fd9029f`. The frozen, unchanged CDC
public consumer is `/tmp/oxurack-arc14-cdc03-public-probe.rs`, SHA-256
`0de6a479a058ec394bb3ffd746c9be32ac085788887bc45ef2a6c511cb3a5877`, and reads
all four `and_*` fields. An exact-byte copy was run as an independent external
consumer from `/tmp/oxurack-slice03-correction01-public-consumer/`; its source
hash matches. `cargo run --offline --manifest-path
/tmp/oxurack-slice03-correction01-public-consumer/Cargo.toml` passed, covering
512 high/low rows, 11 output fields, 40 one-weight states, and 32 rejected
cases with complete 64-step output/RNG continuation. The separate CDC
`public-consumer/src/main.rs` that reads `pulse_*` is an intentional alternate
projection, not the frozen contract; it was not modified.

The public Rust fields are now exactly `and_1_2`, `and_2_4`, `and_4_7`, and
`and_1_2_4_7`; rack ports and CSV identifiers remain `pulse_*`. Rustdoc and
module/root README references were corrected. No arithmetic, RNG, dependency,
fixture, phase, or port behavior changed. The failed-weight facade witness now
uses the actual public facade after 400 played samples, rejects six invalid
candidate values with paired controls, compares complete state and observations,
then proves 1000 edit-free continuation samples with 16 MIDI events and all
15,417 Scope records (15,400 signal and 17 MIDI records), without overwrites.
The saved replay witness now saves the running subject at sample 400 after its
weight edit, uses an independently built original-LFO Patch and all three
rewires, continues for 1000 samples, then loads the actual saved bytes in a
fresh child at sample 0 and compares a full 2000-sample result. Its continuation
has 16 MIDI events and 15,417 Scope records; the fresh replay has 25 MIDI events
and 22,025 Scope records (22,000 signal and 25 MIDI records). Positive and
untouched negative controls distinguish the intended route. Existing lifecycle
and facade populations remain; the exact authorized lifecycle expected-default
formatting is included. `cargo fmt --all -- --check` and `git diff --check` pass
after the last edit.

The source commit is `91844b3b478753bc42c4c7369e4b910b8d9de74b`
(`fix(turing-machine): name Pulses conjunction fields precisely`), exact-path
9-file commit. S was clean at that commit on return. The ordinary linked-index
commit attempt failed with `Operation not permitted` creating its index lock;
the packet-authorized narrow host escalation of that exact local commit
succeeded. No push, merge, PR, endpoint, or main-branch action occurred.

The post-edit gate matrix contains 17 successful commands in
`/tmp/oxurack-slice03-correction01-gates/results.json`; stdout/stderr for
commands 01–17 are the paired numbered `.stdout`/`.stderr` files in that same
directory. It includes the feature matrix, all-feature package tests, examples,
core/graph/facade suites in default and no-default modes, strict Clippy,
strict rustdoc, dependency-tree, `make lint`, formatting, and diff checks. Test
summaries include TM 133/158/142/133 and all-features 167; core 452 unit plus 5
integration and 9 seeded-spawn; graph 68 unit plus 1 integration; facade
all-targets 248 passed and no-default-features 246 passed. Both default and
no-default example builds, the `validated-midi` example, and weighted `mk2-core`
invocation passed.

The three actual `make test` attempts used identical argv. Restricted attempt 1
was captured fully at `18.stdout`, `18.stderr`, and `18.json` under
`/tmp/oxurack-slice03-correction01-gates/`; it exited 2 with 146 passing, four
CoreMIDI initialization failures and 3 ignored. Restricted attempt 2 was an
accidental redundant retry after the first wrapper handle was mistaken as lost;
it also exited 2 on the same four CoreMIDI initialization tests, with 146
passing and 3 ignored. Its output was only retained in the direct tool result,
which was truncated; there is no full raw stdout/stderr file for that attempt.
The chronology and difference in capture coverage are retained rather than
reconstructed. The single unchanged elevated host retry is the actual command
`make test` with `sandbox_permissions: require_escalated`; it exited 0 with 150
passed, 0 failed and 3 ignored. Its raw logs are
`/tmp/oxurack-slice03-correction01-gates/19-escalated.stdout`,
`19-escalated.stderr`. No separate metadata JSON was retained for this
attempt. No further `make test` replay was made.

The architecture directory beneath that same `/tmp` root retains both target
build logs, 36 native/Rosetta CSVs and per-run stderr, plus `architecture/results.json`.
Eighteen paired inputs produced byte-identical CSVs across arm64 and Rosetta
x86_64; this is same-host dual-architecture evidence only. Compatibility
receipts are in `compat/`: exact MIDI 2000 and LFO 10000 run streams match
15-row SHA-256 `a92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe`
and 78-row SHA-256
`0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`.
The unrelated 15/78-sample smoke runs under `finite/legacy-*` had no MIDI rows
and are not represented as compatibility evidence. `finite/expanders-1000.*`
retains the 1000-sample run, CSV and stderr. `live/` retains actual command
inventory, output/error streams, played save, Scope CSV and fresh 1000-sample
output; no endpoint was opened. The live run generated 8 events, sent 0, and
recorded 5,856 signal plus 8 MIDI Scope records (5,865 CSV lines including
header), with 0 overwrites. Fresh output contains 9 nonempty MIDI lines and
8,009 Scope records (8,010 lines including header), without overwrites.

Two restricted `make test` results and the previous correction archive choice
are part of the audit trail. I briefly copied `/tmp` gates and the unchanged
consumer into the newly created untracked
`D/artifacts/correction01/` directory and inventoried inherited CDC paths
there. Parent bounded-recovery direction was to keep raw evidence at its
existing `/tmp` locations and write the exact inventory into this already
authorized record; I removed only my own copied `D/artifacts/correction01/`
path before staging. The original `/tmp` raw evidence remains intact, as do all
CDC evidence files under
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc03-20261030-ntvjyc8f/`;
no CDC file was changed or deleted. The earlier CC raw log inventory was
absent from its original record and is not silently backfilled. The second
restricted attempt has tool-result-only/truncated coverage as stated above.

E01, E05, E07, E09 and E10 are proposed for CDC review on this source receipt;
E02, E03, E04, E06 and E08 remain the CDC-accepted f96 claims subject to
correction applicability. All ten ledger entries remain open for CDC's
independent correction review, and all six Arc14 composition rows remain open.
This is correction 1 of 5, not acceptance, slice closure, or authorization to
open Slice04. The exact matching W execution-note commit is recorded in the
ledger and closing report.
