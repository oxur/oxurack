# Arc14 / Slice04 — versioned replay and complete workflow

Version1.4 —2026-10-30. Status: all eight F rows independently accepted on
95d5085,2/5 corrections executed. Whole-Arc14 Two-Contributor authoritye248ad5 governs:
CDC gpt-6.1-sol/high designs/reviews; CC gpt-6-luna/high implements. Backend
identities beyond requested settings unknown. Accepted input91844b3b478753bc42c4c7369e4b910b8d9de74b,
Slice03 planningfe3bd1f48e17029222813882ce9a898abfceec88. At opening, fourteen
findings were done and TM15–18/all6arc rows were open. Current child acceptance
completes all18 software findings; higher-scale status is in the [arc ledger](../ledger.md). Directive15 acknowledged against accepted095494e/e9a1fe9;
its old staffing/pause wording is superseded by whole-arc authorization, not scope.

## Usable result and boundaries

Consumers get an honest feature surface, a runnable checked public quickstart,
precise versioned replay/migration instructions and a tested corrected-instrument
live/watch/edit/save/fresh/cleanup recipe. This completes already working01–03
increments; it does not defer their first wiring or replace their oracles. Source
is a reviewable implementation-branch candidate, never implicitly main/released.
No algorithm, sound, public method, port, fixture, scheduler, MIDI duration,
checkpoint, global RNG policy or module-catalog change. No new investigation.

## Binding decisions under the approved arc plan

- **Withdraw the unsupported TM serde feature**, optional dependency and claim;
  do not invent serialized engine/readout/checkpoint semantics. Arc plan/audit
  explicitly permit this choice. Crate stays0.2.0, engine marker mk2-v1. Preserve
  core's real Patch RON serialization and every rack getter/save contract.
  A consumer explicitly asking for TM/serde must now get an unknown-feature
  resolution error; metadata exposes no serde feature/direct dependency.
- Cargo manages the lock update: after removing the manifest entries, one offline
  unlocked check may reconcile the removed TM dependency edge. Then inspect the
  entire lock diff and use --locked gates. No dependency version/checksum update,
  global serde removal or manual lock surgery. Existing optional rack/midi-io and
  dependency-light default remain intact.
- **Replay mk2-v1** retains rand0.10.1 named Xoshiro256++ with wrapping SplitMix64
  expansion into four LE u64 words, first draw low16 initial register, exactly two
  draws/tick or move, top24 decision versus floor(q*2^24), second top7 sampled
  noise. Force still consumes decision; reads/rejections/reset draw none; reset
  preserves stream. Fixed f32 arithmetic order/normalization is unchanged. Explain
  version/seed/finite ordered controls and actual clock-event sequence. Document
  the actual locked dependency, not a false exact-version manifest pin.
- Rack derives the module seed through unchanged FNV domain
  `oxurack.module-seed.v1\0`, LE master/UTF8-byte-length/name. Whole rack/LFO replay
  additionally requires the same locked build/dependencies/platform; save is
  configured seeded restart, not running register/RNG/phase/pending checkpoint.
  Generic core SmallRng helper remains unchanged; clarify its version AND target
  architecture limit in docs only. Do not substitute it for TM's named stream.
- Fixed-width construction/goldens are distinct from measured runtime evidence:
  fresh actual arm64 and Rosetta x86-64 execution on this one host, not32-bit,
  cross-host or universal full-LFO playback. No portability deferral is selected:
  the approved named algorithm/fixed mapping is implemented and verified, with
  claims limited honestly to those contracts and measurements.
- Preserve old unversioned rejection/manual migration, p→q one-step-only mapping,
  old7/8→physical6/7 and explicit old10→8or12 choice, dual p+q rejection, old marked
  missingweights→ones and older-loader rejection of new unknown weight fields.
  Old13/70 and current15/78 traces keep their source/lock/date; no same-sound claim.
- Finish current explanations: omit unnecessary exact electrical/part-number
  claims (README still says DAC0808/0–5V although pinned primary names DAC0800).
  Correct digital-clock/clock-mask/sample-noise diagram text while retaining useful
  teaching, examples, tables and explicit software extensions. Preserve historical
  analysis/audit bytes. Add a meaningful checked pure public doctest.
- Ship the actual corrected musical-use command sequence in root README using
  the existing expander fixture. Remove LFO CV before claiming q0/q1 locks; show
  real pulse gate rewiring, ForceZero/One, Volts weight edit/rejection, watch,
  played save/fresh and pause/quit cleanup. Wait for observed Scope/sample progress,
  not a fixed wall delay. Default no endpoint; Duncan chooses any listening output.

## Source-grounded pre-fix and representative checks

TM15 independently reproduced on accepted91844b3 at
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre04-current-xpcg63ag/`:
enabled-serde consumer requires Serialize/Deserialize for Scale/StepOutputs,
exit101/four E0277. All10 workspace manifests inspected, only facade dev request
TM/rack, no TM/serde caller; TM src has no serde use. Lock has only the unused TM
direct edge to remove; global serde remains used by core.
TM16's original095494e SmallRng implementation conflicts with historical design
709–711 across-platform claim; exact published rand0.10.1 small.rs1–128 explicitly
selects128++ on16/32-bit and256++ on64-bit and disclaims portability. This is a
source-contract reproduction, not an invented old cross-architecture experiment.
TM17 old-law/tap/pulse/Volts escapes and independent repairs are in accepted02/03
reviews; preserve integration comparisons as integration, not musical oracles.
TM18 remaining component/noise diagram claims were checked against pinned XML;
original direct example/CD4015 defects and repairs retain01/02 provenance.

The checked public quickstart was compiled externally on91844b3: seed42,
length16/q.5/mixedweights→firstd13f/DAC63/noise125/rawVolts.5; low read preserves
word/raw and lowers gate. Full no-endpoint runbook rehearsal at
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc04-runbook-author-mosyem0b/`
uses actual watch/controls/rewires/weight rejection/save/fresh,70/10 generated,
sent0, full-register raw.5 before edit/.3 afterward and fresh376On55/79.
First rehearsal j3_7aqpv missed16 force clocks under a fixed wall delay; preserved,
replaced by actual sample-progress barriers, no source repair. Early nonexistent
live_session/session_observation filename lookups were corrected using rg --files;
actual integration homes are observations.rs and rack_live/control.rs. No skipped
source obligation is hidden by those failed lookups.

## Verification, ownership and artifacts

[Eight-row ledger](ledger.md) and [initial prompt](cc-prompt.md) govern. All required
native/feature/default/no-default/examples/lint/strictdocs/host gates run fresh at
the final candidate; former serde positive gate becomes explicit feature-withdrawal
negative plus metadata/real Patch round trip, not silently skipped. Fresh production
architecture/literal/finite/live/save/fresh/MIDI cleanup proof complements retained
component evidence at original source/date after applicability review. No generic
verifier/test platform, redundant raw archive or product test-hook is required.

Artifacts: none durable expected. CC records preflight/readback, actual commands/
raw /tmp paths/results/retained evidence and failures in this ledger's execution
notes and closing-report.md. No new artifact directory/copy without a concrete
unmet need agreed with CDC. CDC owns W/index until serial handoff; CC then owns S
and ONLY D ledger/slice-plan execution notes/closing-report. No simultaneous W
writers. CDC receives explicit clean committed return before source review, authors
cdc-verification.md and separate retrospective. Local exact-path --only commits
authorized, narrow linked-index host escalation if needed. Original audit/main
protected; no endpoint, merge/push/PR/deploy/notification or Arc07/05.

## Exit and remaining arc gates

All eight rows need independent CDC disposition, then close/bubble-up/retrospective.
TM15/16/17/18 can close only with their full evidence walk; all6arc rows still need
CDC assembly and a named fresh independent Sol/high context (did not implement or
assemble) recorded before dispatch in arc plan. Duncan's corrected musical witness
is separately reserved; tested runbook/template precedes request. Pending witness
keeps A14-05/arc closure open while useful software/composition work continues.
Downstream project/Arc07/Arc13-roadmap/Arc08 reconciliation remains CDC-owned, without
executing successor work. Stop at Arc14; main integration/release remain separate.

## Assignment history / author readiness

- 2026-10-30: initial cc-prompt.md issued after accepted03;0/5 corrections.
  Prompt271lines/SHA256978766638cbee5b5d4a7ff7fc063645d1b03f56b4a73a69fedddef36a73eab5f; exact issue commit supplied at dispatch, content immutable.

CDC read current source/actual caller manifests/lock projection, relevant test
helpers and accepted proofs, full author guide07/template and PM01–03 after README,
CargoCG-B05/BS01–03 and RustDC08/09/17; prior relevant Rust/verification/testing
guides remain applicable. Six-file doc/feature delta is coherent with headroom;
required shared sections are bounded. Design has no unresolved behavior or new
Operator question. Actual external consumer and full workflow rehearsal establish
executable/falsifiable examples; source/reading/expected populations and retention
limits are explicit. Normal compaction/recovery allowed; no invented prohibition.
Readback is attestation, never substitute for implementation/independent review.

## CC implementation receipt — proposed, CDC review pending

On2026-10-30 CC completed the six-file allowlisted implementation from accepted
source91844b3b478753bc42c4c7369e4b910b8d9de74b and committed it as
`7e9b5ba9a0c78a31df2a93278fa73ff4b37289f0`. All eight F rows remain open until
CDC review. The actual lock update removes only TM's unused serde edge. The checked
front-page example, corrected consumer/replay documentation, and live runbook are
in the committed source. See `ledger.md` for precise commands, counts, raw paths,
the retained restricted failure, actual host retry receipt, and per-row proposal.
No runtime/test/fixture files changed. One actual authorized no-endpoint live/fresh
run passed sample-progress barriers; Duncan's listening witness and higher-scale
Arc14 assembly remain distinct open gates.

## Review01 amendment / correction01 —2026-10-30

Initial implementation7e9b5ba/CCplanning537a74f independently reproduced. Six
Frows accepted; F06/F08 remain because the main-gate diagram omits sampledclock
and shipped rehearsal lacks actionable phase waits/freshinteractive commands.
[Current review](cdc-verification.md) preserves full evidence/failures;
[correction01](cc-prompt-iteration01.md) assigns only two README repairs. No arc
scope/architecture change: this fulfils existing delivery. Version1.1 records
precise unchangednative proof retained at7e9b5ba/date and affected freshdoc/build/
lint/fullrecipe gates. Initialprompt/historyimmutable,0→1of5 on execution.


### Correction01 execution notes — 2026-10-30

CC completed the one authorized correction at source commit
`8e6055d522d8f58d4b13030010a6a02d2d6e42f4`, changing only the root and TM
READMEs. The final post-last-edit docs/lint/build/doctest/finite gates and the
actual two-process recipe are recorded in `ledger.md` with raw receipt paths.
All passed; exact finite hashes match retained accepted evidence. Three prior
harness attempts include a preflight mismatch, an assertion-format mismatch,
and an exit0 `Scope save failed: File exists` collision; none is presented as
fresh pass evidence. The final unique-path run asserts explicit save success and
passes the full fresh process. Scope overwrite/sent counts remain zero. F06/F08
are proposed corrected only; all row and arc disposition remains CDC-owned.
No runtime/dependency proof was relabeled. CDC receives ownership only after the
exact source and planning commits and clean status/index checks below.

## Review02 amendment / correction02 —2026-10-30

Source8e6055d/W8398b7c delivered clockdiagram/actionablephase/fresh fixes and
independently green affectedgates, but boundedfinite alternative still namesold
file. Version1.2 records one-line [correction02](cc-prompt-iteration02.md), explicit
retention at7e9b5ba/8e6055d/date, freshliteralfinite/lint/diff checks. No newruntime
scope/gate/model; count1→2of5 onlyonexecution, originalprompt/history preserved.

### Correction02 execution notes — 2026-10-30

CC executed the single finite `--patch` filename correction at source
`95d50851d07dd9cbcf0c2150c6dd03431db6a9ff`; it changes only root `README.md`.
The finite command now uses the same existing saved patch path as save/fresh
launch. Fresh literal finite replay exited0 with nine rows beginning
`376|90 37 4F`, raw Volts0.3/note55, sent0 and Scope overwrites0; the actual input
RON hash was unchanged. Root README path consistency, `git diff --check`, and
`make lint` passed. Exact argv, stream hashes, and raw capture path are in
`ledger.md`. No full phase/native/host gate was repeated for a Markdown-only path
argument; prior source/date proofs and earlier failed/collision attempts remain
retained. This is correction2/5, proposed only: CDC disposition, six row statuses,
all18 findings, and all6 composition rows remain higher-gate work.

## Accepted closeout / Version1.3 —2026-10-30

[Review03](cdc-verification.md) accepts95d50851d07dd9cbcf0c2150c6dd03431db6a9ff,
all8F, after CCreturn5c4f341. Six row claims retain7e9b5ba/date, affected docs/full
phases8e6055d/date, final finite/lint/pathcheck fresh95d5085; no runtime changes.
[Closeout](closing-report.md) and [retrospective](cdc-retrospective.md) complete
this child. All18 software findings done; higher-scale freshcomposition/Duncan
witness/downstream/arc-retro remain, no arc/main/release/Arc07 successor claim.

## Version1.4 record clarification —2026-10-30

Label initial91844b3/fourteenfindings paragraph as openinghistory, preserving
its actual acceptedinput. No source/row/acceptance change; currentall8F/all18
software result and higher fresh5done/A14-05humanpending are explicit in arc
report/ledger. CDC planning clarification after reviewerhandback, not CC repair
or correctioncount reset. StopArc14, no formal arcclosure/Arc07advance.
