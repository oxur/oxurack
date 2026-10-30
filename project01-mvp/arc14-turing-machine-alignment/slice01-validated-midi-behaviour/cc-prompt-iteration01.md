# CC correction01 — complete existing MIDI-validation proof and docs

Issued2026-10-30 by CDC `/root/cdc_slice02`. Current assignment:
`arc14-turing-machine-alignment/slice01-validated-midi-behaviour/cc-prompt-iteration01.md`.
Predecessor cc-prompt.md is immutable, SHA2563fed813788f17fffcfaec91eb6c873b69ef5368532df0f26e905980006045582.
Review01 in cdc-verification.md independently reproduces current native gates but
leaves V-01/03/07/08/09 open; V-02/04/05/06 accepted at382827d.
This is the first correction,0/5 executed at issuance; executing it consumes1/5.
No new scope, architecture, hardware model or inquiry. No source repair by CDC.

## Authority, roots and ownership

Duncan's2026-10-29 whole-Arc14 authorization e248ad5, framework3.0.1,
Two-Contributor Autonomous/Expedited Mode. CC requested OpenAI/Codex gpt-6-luna/high;
CDC gpt-6.1-sol/high; no fallback/other model. Actual backend beyond configured
settings is unknown. Parent transport is not a third technical contributor.

R=/Users/oubiwann/lab/oxur/oxurack
S=R/.worktrees/codex-oxurack-module-behavior-installation
W=R/.worktrees/planning; P=W/project01-mvp
A=P/arc14-turing-machine-alignment; D=A/slice01-validated-midi-behaviour
K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills

S clean382827d7fc1b529d1009735b8beb30ce18e8c3b3, same branch; main protected
cd3119ca7ca3884d4a6705904cb1dc42f9d87bad. W745422d plus the committed CDC review/
correction packet. Recheck actual HEADs/dirty/staged paths and prompt identity.
Original untracked P/artifacts/turing-machine-deep-dive-2026-10-28 remains read-only.
CC owns S/index and ONLY the W execution-note interval explicitly transferred at
dispatch; CDC does not mutate W or inspect changing source until return. No other
writers. Unknown drift must be protected/reported, never reset or blanket-stage.
No merge/push/PR/deploy/notification/endpoint or next-slice assignment.

## Current required reading before dependent edits

Read each exact scope in contiguous bounded chunks; inspect outputs and recover
clips before dependent work. Record actual extents/pins/gaps and a source-cited
readback in D/ledger.md before edits. No required data query. This correction
manifest replaces the initial execution-intake manifest for this bounded pass;
the initial prompt's behavior/exclusions/gates remain binding. Earlier intake is
history, not your own received text. Do not backdate another context's reading.

| Input | Scope / purpose |
| --- | --- |
| W/AGENTS.md; this prompt; D/slice-plan.md; D/ledger.md; D/cdc-verification.md; D/closing-report.md | Required-full; exact authority,9rows, independent findings and preserved history |
| D/cc-prompt.md | Required-full binding behavior/compatibility and mandatory gates; do not edit |
| A/arc-plan.md; A/ledger.md; P/cdc-directive15.md | Required-full; whole-arc authority/all18/6 and current boundary |
| P/project-plan.md | Required-section: active authorization and current direction through Working rules; no new compatibility permission gate |
| K/collaboration-framework/SKILL.md; K/rust-guidelines/SKILL.md; K/engineering-methods/guides/07-implementation-prompt-authoring.md | Required-full current framework/domain/execution rules |
| K/project-management/guides/README.md;04-closing-slices.md; K/work-verification/SKILL.md and guides/03-row-closure.md,05-independent-verification.md; K/testing/SKILL.md and guides/03-validation-gates.md | Required-full; current return, per-row proof, inventory/bubble-up and retention |
| K/rust-guidelines/guides/03-error-handling.md EH-01/03/04;05-type-design.md TD-02/03/07;02-api-design.md API-02/04;14-cli-tools/04-output-and-ux.md CLI-27 | Required-section complete applicable patterns/rationale; same prior guidance |
| S/crates/oxurack/tests/turing_machine.rs | Required-full current935line file including helpers/new tests/existing fresh-child protocol; real facade infrastructure |
| S/crates/oxurack-mod-turingmachine/src/quantizer.rs | Required-section complete production plus existing/new boundary and tie tests; note_from_dac uses its own nearest search |
| Same crate/src/rack.rs | Required-section consume_turing_machine_inputs, effective candidate validation/application; tests DeepObservation/parameters/app_with_tm/set_input/module_input/output_value/deep_observation, non_finite_held_cv test and called helper definitions |
| Same crate/src/engine.rs,write_knob.rs,shift_register.rs,error.rs,outputs.rs | Required-section complete production before cfg(test); probability/tap/current-StepOutputs docs and unchanged runtime bodies |
| Same crate/README.md and examples/validated-midi.rs | Required-full; preserve working teaching/example, no feature expansion |
| P/artifacts/turing-machine-deep-dive-2026-10-28/03-rust-audit.md | Required-section TM-08–14,TM-18 and coherence; existing bugs only. Other hardware/VCV inputs reference-only |

Readback explains why saved-file-versus-itself cannot validate saved meaning,
why Scale::quantize tie tests do not cover Quantizer's new loop, how to normalize
only the intentionally different CV input, and which unchanged bodies/evidence
remain valid. Read copied/helper definitions before using them. No new investigation.

## Source-grounded repair recipe — binding outcome

1. `quantizer.rs` tests, V-01. Extend the actual checked Quantizer suite, not
   only Scale::quantize: Cmajor/root0/range60..=61 has an out-of-scale upper61;
   all256 DAC inputs must return60. Cmajor/root0/range62..=64/DAC128 maps raw63
   and must choose62 on the tie. Keep existing61..64 all256/lower-bound and zero/
   invalid-state tests. These reject final-clamp upper61 and an upper-first nearest
   search, respectively. No quantizer production-body change is needed or allowed.
2. `rack.rs` test `non_finite_held_cv_preserves_prior_modulation_and_still_handles_clock_edge`,
   V-03. Parameterize fresh subject/control apps over NaN,+infinity,-infinity.
   Hold CV0.25 at base0.5, inject each nonfinite at a rising clock, and compare
   DeepObservation including pending/register/count/effective/base/ports against
   the untouched held0.25 control. Assert actual differing input is the intended
   write_modulation; normalize only that named pair before comparison, not the
   entire inputs vector. Then send a finite CV−0.25 to both, a low then new high
   clock as appropriate, and prove effective0.25/finite recovery plus identical
   continuing state and no lost/extra edge (step_count2 after second rise).
   Reuse existing helpers; preserve all other observations. Runtime guard unchanged.
3. `tests/turing_machine.rs`, V-07. Extend the actual zero-note save test:
   retain an independent Patch built from the original MIDI fixture and explicit
   intended edits (chromatic/root0/range0..0/write0.25/fastClock). It must NOT be
   derived from live.snapshot_patch(), saved bytes or reloaded saved getters.
   Save this separately as a reference input. Compare complete nonempty actual
   MidiOut traces and exact terminal cleanup from saved replay against that
   independent configuration. Keep explicit positive-velocity Note On for key0.
   A saved wrong range/root/probability must differ or fail explicit expected
   getters; do not hide all configuration behind note0's deliberately flat pitch.
   Assert intended range/scale/root/write values on the fresh saved reader too.
   Do not compare two saved-file loads as the only reference.
4. Same test file: add a fresh-child actual MIDI check for this edited saved
   configuration, using the existing Command::new(current_exe), --exact test,
   explicit environment mode/path, --nocapture and bounded trace-marker pattern
   shown by `fresh_process_replays_canonical_trace_twice`. Use existing fixture/
   real Clock/TM/MidiOut installation and per-sample drain. Helpers may be shared
   locally/top-level with specific names; no public API/test controls or generic
   verifier. Parent invokes child twice and compares full sample+bytes and cleanup
   against the independent original-Patch reference, not just another child.
   Child must execute a selected test and expose nonempty trace; failed/zero-test
   child is not pass. Preserve the original existing fresh-process test.
5. Same file's rejection/embedded-root test: explicitly assert its continuing
   MIDI window is nonempty before equality; compare full trace and keep Scope/
   snapshot/getter/sample/no-queued-MIDI assertions and actual note61/root1 case.
   No fixed1000sample requirement is added here; the existing fastClock windows
   are adequate when demonstrably nonempty. Keep untouched control configuration.
6. Rustdoc only, V-08, in engine.rs/quantizer.rs/write_knob.rs/shift_register.rs/
   error.rs/outputs.rs. State legacy invalid setter no-op and checked counterpart;
   WriteKnob::new nonfinite default0.5; invalid tap legacy false/zero fallback.
   Correct ShiftRegister's four-IC statement to two dualfour-bit CD4015 packages.
   Velocity is Some1..127 on an engine step even when gatefalse; None is an absent/
   default snapshot value, not proof that a musical step is silent. MIDI Error is
   the device-send error; validation is separately fallible even in pure builds.
   Do not change unfinished DAC/pulse/probability hardware semantics or claim
   Arc14/02/03/04 work complete. README/example stay useful and unchanged unless
   a directly related clarification is necessary within its existing subject.
7. `D/closing-report.md`, V-09. Preserve initial report/failures as dated history;
   add actual correction source/commands/per-row proposed evidence and explicit
   supporting-artifact inventory (none if none; canonical root records excluded).
   Add named **Bubble-up to the arc** answering assigned usable capability and
   actual candidate/integration state; unanticipated scope/sequence/dependencies
   or explicit none; complete scope-as-specified versus delivered with pending
   V rows/next owner. All18/6 ownership remains intact, TM-18 partial beyond01.
   Carry the initial focused test failure (incorrect chromatic61 assumption) and
   initial facade compile mismatch (engine Scale versus oxurack::Scale) from
   actual earlier observations into canonical failure history; record only known
   commands/exits, never invent missing receipts. Initial lint/stall/Git/host
   history stays. Do not author CDC acceptance or erase review01.

Local helper shape/refactoring is CC discretion within the test files. Public
production behavior/signature/state changes are NOT authorized: stop and give CDC
exact evidence if unexpectedly needed. This is a bounded completion of already
required proof/docs, not a new architecture or stronger arbitrary acceptance bar.

## Gates, retention and exact return

Run the FULL initial prompt native matrix fresh on final correction source,
including feature suites, shipped example, core/graph/facade alltargets default/
no-default, both examplebuilds, make lint, strictClippy and warning-denying docs,
make test with preserved restricted failure/unchanged authorized host retry,
pure tree, finite13/70historical hashes and diff-check. Explicitly run/select the
new or changed quantizer/CV/facade/fresh-child tests; report real populations.
No waiver, suppression or new device endpoint. Preserve all failed/stalled/
retried commands; final tests must include last edits. Existing block0.1.6 and
no-default unused_mut stay visible. Legacy expected hashes remain initial values.

CDC proposes retaining V-02/04/05/06 at382827d after body/input/dependency diff
review; accepted evidence stays at its original source/date. New V-01/03/07/08/09
checks need fresh independent proof. Do not promote old CC receipts into acceptance.

Only source paths allowed: same crate/src/{quantizer,rack,engine,write_knob,
shift_register,error,outputs}.rs (production edits rustdoc ONLY; tests as prescribed),
optional directly related README.md clarification, and crates/oxurack/tests/turing_machine.rs.
No Cargo/dependency/lock/fixture/other source changes. W writes only D/ledger.md,
D/slice-plan.md execution notes, D/closing-report.md and necessary named D/artifacts
with concrete need. Issued prompts/review and originals are immutable to CC.
Commit S and W separately, exact actual named paths via git commit --only; narrow
Git escalation is authorized if shared index is sandbox-protected. No blanket add.
Return exact source/planning/prompt SHA, source body preservation check, current
commands/results/failures, row proposals, artifact/bubble-up and explicit S/W
ownership return; V open rows remain for CDC. Stop, no next slice.

## CDC author readiness

Source-grounded: inspected full382827d delta, called application/DeepObservation
and child-process facilities, and independently ran all current native/host gates.
Design-complete: no musical/API changes; independent reference provenance, full
trace/cleanup, child protocol, recovery and exact numeric oracles resolved above.
Guideline-applied: EH-01/03/04 and TD-02/03/07 preserve validated-state/error contracts;
API-02/04 keep production borrowed sender; testing rejects tautological references;
PM04 requires actual inventory/bubble-up; CLI-27 data/diagnostics stay separate.
Executable: existing actual facade/Command helpers provide a viable route; all
sketches here are uncompiled, source-derived recipes, not drop-in patches.
Falsifiable: upper61 versus60, tie64 versus62, ignored finite recovery, corrupted
saved config and changed fresh-child bytes each have an explicit discriminant.
Coherent/portable: nine-row denominator and4accepted/5open disposition preserved;
incremental current intake estimated25–40k tokens (fresh full context55–80k),
plus implementation headroom; report inability to fit rather than skim. No
new inquiry, tool/model/Operator gate or next-slice dependency is invented.
