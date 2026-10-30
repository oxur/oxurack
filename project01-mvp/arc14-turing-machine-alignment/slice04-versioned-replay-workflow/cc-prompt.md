# CC implementation — Arc14/04 versioned replay and complete workflow

Issued2026-10-30 by CDC /root/cdc_slice02 under whole-Arc14 authoritye248ad5.
Exact project-relative path:
`arc14-turing-machine-alignment/slice04-versioned-replay-workflow/cc-prompt.md`.
Initial assignment, all8 F rows open,0/5 corrections. Explicit approved OpenAI/Codex
CC gpt-6-luna/high; CDC gpt-6.1-sol/high. Backend identity beyond settings unknown;
no fallback/model/role change. Parent is dispatch/status transport. Execute the
implementation/gates and return for independent CDC review, not self-acceptance.

R=/Users/oubiwann/lab/oxur/oxurack
S=R/.worktrees/codex-oxurack-module-behavior-installation
W=R/.worktrees/planning; P=W/project01-mvp
A=P/arc14-turing-machine-alignment; D=A/slice04-versioned-replay-workflow
T=S/crates/oxurack-mod-turingmachine; X=S/crates/oxurack; C=S/crates/oxurack-core
K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills

Accepted S clean91844b3b478753bc42c4c7369e4b910b8d9de74b, branch
codex/oxurack-module-behavior-installation. Previous03 close planning
fe3bd1f48e17029222813882ce9a898abfceec88 plus this author packet. Main protected
clean cd3119ca7ca3884d4a6705904cb1dc42f9d87bad. Recheck roots/HEAD/index/dirty paths,
prompt identity and current assignment before edits; protect/report unknown drift.
Original untracked P/artifacts/turing-machine-deep-dive-2026-10-28/ is READ input,
never modify/stage/delete. Fourteen findings TM01–14 done, TM15–18/all6arc rows open.

User task: finish honest serialization/replay/docs and a real playable corrected
instrument workflow. Existing01–03 already supply wiring and primary oracles.
This is a small source feature/docs delivery, not an investigation or another
hardware audit. No runtime algorithm/port/fixture/clock/MIDI-duration/global-RNG/
checkpoint/module change. No main/merge/push/PR/deploy/notification/endpoint or
Arc07/05. Local exact-path commits and identical authorized host test retry allowed.

## Required reading before dependent work

Read complete declared extents in bounded chunks, inspect output and recover every
clip before use. Record actual source/extents/gaps and source-cited contract
readback in D/ledger.md execution notes BEFORE edits, not an unearned 'all read'.
Hashes/headings/another context's receipt do not establish loading/comprehension.
Normal compaction/recovery is allowed; revalidate/reload unreliable contracts,
do not invent a no-compaction gate or silently skim. Reconcile contradictions
before affected work, otherwise proceed under existing authority without asking.

| Order | Material | Required scope / purpose |
| --- | --- | --- |
| 1 | This prompt, D/slice-plan.md, D/ledger.md; P/cdc-directive15.md | Required-full. Current scope/decisions/rows; directive's old staffing/pause superseded by active whole-arc authorization, not sequence/criteria. |
| 2 | W/AGENTS.md; P/project-plan.md | Required-section: active Arc14 override/current receipt; project metadata, Active execution authorization, Current direction, roadmap and Working rules (current1–145). Historical later snapshots reference-only. |
| 3 | A/arc-plan.md; A/ledger.md | Required-section: current header, full Autonomous execution authorization, Target relationships/compatibility, Four runnable delivery slices, Verification carried with delivery, Exit/downstream reconciliation; ledger full all18/all6 tables/current bubble-up. Preserve18-ID denominator and fresh higher-scale/Duncan gates. |
| 4 | K/collaboration-framework/SKILL.md and K/engineering-methods/guides/01-engineering-methodology.md | Entrypoint full; canonical Roles/shared invariants, workflow transitions, Two-Contributor, Autonomous/mandatory model selection sections full. Approved roles/settings remain, no inferred CRC. |
| 5 | K/project-management/SKILL.md, its guides/README.md then 02-canonical-planning-worktree.md,03-planning-top-down.md,04-closing-slices.md,05-closing-arcs.md in that guides directory | Entrypoints/README full;02 existing records, per-slice docs, verification by workflow, retrospective, filename compatibility and iteration preservation;03 per-slice open set/implementation-ready/issuing-executing iteration;04 full closing-slice;05 full arc/bubble-up boundary. No new planning layout. |
| 6 | K/work-verification/SKILL.md and its five guides; K/testing/SKILL.md and guides/03-validation-gates.md; K/engineering-methods/guides/07-implementation-prompt-authoring.md and K/engineering-methods/templates/cc-implementation-prompt.md | Required-full applicable verification/authoring contracts, after their entrypoints. Intake is attestation; actual meaningful current commands and independent review still govern. |
| 7 | K/rust-guidelines/SKILL.md; guides/15-cargo/01-cargo-basics.md CG-B-05,guides/15-cargo/02-cargo-build-system.md CG-BS-01–03; guides/13-documentation.md DC-08/09/17 | Entrypoint full, named patterns complete. Cargo-managed lock, honest optional feature surface, meaningful checked executable docs. Existing EH-01/EH-04,TD-05/TD-07,CLI-27 remain constraints if editing their affected surfaces; no new error/data type or parser required. |
| 8 | Original P/artifacts/turing-machine-deep-dive-2026-10-28/README.md,01-understanding-the-instrument.md,02-sources-and-software-comparison.md,03-rust-audit.md,04-alignment-recommendations.md | Required-full original706 lines across five files, read-only governing evidence. TM15–18 are this delivery, established pre-fix/primary provenance retained, no new inquiry/analogue inference. |
| 9 | A/slice03-faithful-expanders/cdc-verification.md Review02; A/slice02-faithful-core-readout/cdc-verification.md Review04; A/slice01-validated-midi-behaviour/cdc-verification.md current review02 | Required-section complete current verdict/row walk/results/retention for actual accepted source and reusable evidence; preceding failed/historical reviews reference-only unless needed to explain a retained failure. |
| 10 | T/Cargo.toml,T/src/lib.rs,T/README.md,S/README.md,C/src/rng.rs; T/src/replay_rng.rs and T/examples/mk2-core.rs | Required-full named source/docs plus replay_rng/mk2 consumer. Cargo.lock required-data: TM package direct edge and actual pinned rand, inspect entire resulting lock diff; all workspace manifests query every TM dependency/feature request. |
| 11 | T/src/engine.rs; X/tests/expanders.rs; X/tests/turing_machine.rs; X/tests/lifecycle.rs; X/examples/rack_live/control.rs | Required-section: engine build/tick/reset/move and step_inner/outputs/frozen-seed vectors (76–153,478–580,860–931); expanders helpers and complete failed-public-weight/saved-expander-replay tests (1–141,371–791); public_load_rejection/manual migration full1145–1485; lifecycle helpers1–122 and reset/pending-cleanup149–312; control help/play/pause/reset/get/set440–530 plus called set parser. These actual paths prove the public workflow and distinguish stop from CLI cleanup. Other unchanged tested bodies reference-only unless a failure needs bounded reading. |

Required-data projection covers all10 workspace manifests, not a sample: list each
TM dependency and any feature string asking for TM/serde. Baseline only facade dev
dependency requests rack. Metadata after edit must show no TM serde feature/direct
dependency; all other features/versions/edges unchanged. No full-repository audit.
Conditional primary XML: if retaining a specific hardware part/range claim, inspect
its actual pinned schematic part/net first; recommended omit unnecessary exact
part/electrical claims instead. No physical source, waveform or Stellare claim.

## Source-grounded decisions and implementation sequence

Binding choices here and D/slice-plan Binding decisions agree; no Operator answer
is pending. Local prose/helper organization is CC discretion; an observable API,
runtime, scope, replay/migration change needs CDC before edit.

1. **Withdraw empty serde surface (F01).** TM Cargo.toml12/21 advertises optional
   serde but src has no serde traits. Delete only that dependency and feature.
   Do not leave `serde=[]`, add checkpoint serialization, or remove core serde.
   Keep crate0.2.0/mk2-v1/default[],rack,midi-io unchanged. Let Cargo reconcile lock
   via one `cargo check --offline -p oxurack-mod-turingmachine` without --locked;
   inspect the whole diff (only TM's serde edge expected), no version/checksum
   refresh/manual lock edit. Then all normal gates --locked. Actual old consumer
   now fails specifically for unavailable serde feature, not E0277/build failure.
   Copy unchanged consumer Cargo.toml/Cargo.lock/src from
   /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre04-current-xpcg63ag/serde-consumer/
   to your own /tmp project before locked/offline check; preserve CDC evidence.
2. **Usable checked public docs (F06).** lib.rs front page adds a runnable pure
   checked example using ? (hidden Result main if doctest), no endpoint/deps:
   with_seed42; try_set_physical_length16; try_set_inversion_probability.5;
   try_set_volts_weights([1,.5,.25,.75,0]); tick→wordd13f,DAC63,noise125,
   volts.to_bits3f000000. read_outputs(false) lowers gate/preservesword/raw.
   These exact calls/literals were externally compiled/run by CDC on91844b3.
   State explicit unsupported serde/configured Patch RON versus checkpoint scope.
   No new public accessor/type/test-hook or runtime source changes are needed.
3. **Accurate current TM teaching/replay (F02/F03/F06).** Preserve quickstart,
   live-coding and real validated-midi examples/tables. Remove empty feature claim,
   explain intentional unreleased0.2 withdrawal. Fix intro's alleged hardware
   clock divisions, diagram's unmasked main gate and `rng.random() &0x7F` (actual
   second draw >>57), and DAC0808/0–5V/unnecessary exact part attributions. Pinned
   TuringFront XML U$2 is DAC0800; do not invent analogue voltage/noise simulation.
   Use verified digital relationships, software note/velocity/sample-noise,
   dividers/legacy six pairs/secondary quantizer extensions. Do not rewrite old
   design or audit into a more accurate past.
4. **Precise replay contract, unchanged algorithm (F02).** Document mk2-v1 named
   rand0.10.1 Xoshiro256++/wrapping SplitMix64, LE fourword expansion, first low16,
   two draws/step, top24 threshold floor(q*2^24), second top7, force consumption,
   no read/reject/reset draw and stream-preserving reset. Manifest allows compatible
   rand updates; identify actual locked0.10.1 rather than falsely calling it an
   exact manifest pin. Keep fixed f32 sum order and version/seed/finite ordered
   controls/clock events. Show seed42 first four word/DAC/noise literals from
   independent current vectors d13f/3f/7d,a27f/7f/65,44ff/ff/10,89fe/fe/1a.
   Distinguish named fixed-width construction/goldens from measured actual
   arm64/Rosetta64 on one host; no32-bit/cross-host/full-LFO promise. Root and
   TM README agree on configured restart versus checkpoint and whole-rack exact
   locked-build/dependency/platform envelope. Core rng.rs DOCS ONLY clarifies
   generic derive_module_rng SmallRng is version AND architecture bound; preserve
   derivation/global algorithm/code/tests. TM uses derive_seed then its named RNG.
5. **Complete shipped root live recipe (F03–F06).** Use actual expander fixture,
   rack-live --patch and repeatable --scope-port flags, scope capacity200000 for
   this longer rehearsal. No --samples/--live flags for rack-live, no endpoint
   selection by default. Explain actual status/startup readiness, base vs heldq,
   observed Scope/sample progress, generated vs sent, and cleanup semantics.
   Concrete command/expected sequence below was exercised, not a speculative UI.
6. **Current verification and return (F07/F08).** Run mandatory matrix after the
   LAST source edit; preserve failures/actual counts/argv/env/exits/raw log paths.
   Derive facts from actual consumed bytes/anchored summaries, not old narrative
   counts. Review source/doc diff preserves useful teaching and all18/all6 scope.
   Commit exact source paths, finish allowed W notes/commit, explicitly hand back
   both ownerships with no late edits. All evidence remains proposed for CDC.

## Actual composed command recipe / discriminating checks

Startup command from S: cargo run --locked -p oxurack --example rack-live --
--patch crates/oxurack/examples/patches/turing-machine-expanders.ron
--scope-capacity 200000, with repeated --scope-port for tm_main.register_bits,
tm_main.inversion_probability,tm_main.pulse_2_4,tm_main.pulse_stage_7,tm_main.volts,
tm_main.volts_note,tm_main.volts_note_valid,midi_main.gate. Wait for actual paused
sample0 owner banner/status before play. Interactive sequence:

```text
watch on
status
get tm_main engine_version
get tm_main volts_weight_1
unpatch lfo_main bipolar_out tm_main change_modulation 0
set tm_main write_mode normal
set tm_main inversion_probability 0
play
set tm_main inversion_probability 1
set tm_main inversion_probability 0.5
unpatch tm_main pulse_2_4 midi_main gate 0
patch tm_main pulse_stage_7 midi_main gate
unpatch tm_main pulse_stage_7 midi_main gate 0
patch tm_main pulse_2_4 midi_main gate
set tm_main write_mode force_zero
set tm_main write_mode force_one
scope
set tm_main volts_weight_1 0
get tm_main volts_weight_1
set tm_main volts_weight_1 1.1
get tm_main volts_weight_1
pause
status
scope
save /tmp/oxurack-arc14-corrected.ron
scope-save /tmp/oxurack-arc14-corrected.csv
quit
```

Do not paste without waits: allow observed1200 samples after q0play,2200 afterq1,
600 afterq.5 and early gate rewire,200 after restoration,2200 each force mode,
600 after weight0. Query status sample=N running=true to bound progress; human
docs may say inspect Scope until register0/65535 rather than a brittle wall delay.
Keep typed weight getters1→0, reject1.1 with no successful watch record or ack
tick, actual cable observation/target gate/Scope and nonempty MIDI. ForceOne full
wordffff with original mixedweights gives raw.5/note60; weight1=0 gives raw.3/
note55. ForceZero eventually clears all stages and gate. Preserve pulse-low
distinction. Pause stops+CoreCommand::Panic/drains at current sample, no rewind;
facade stop ALONE preserves voice. Save actual configured controls/cables/all5
weights/marker/seed; no engine/RNG/phase checkpoint. Fresh NEW process on saved
file starts sample0; ForceOne/editedweights first376On55/79, not continuation.
Then play/observe/pause/quit and verify generated cleanup/no endpoint/sent0.

CDC rehearsal scripts/evidence: /tmp/oxurack-arc14-cdc04-runbook-author-v2.py and
mosyem0b directory named in plan. It uses observed progress barriers, exact argv/
ordered commands/raw streams/savedRON/Scope,70/10 generated and raw.5/.3 witnesses.
The first fixed-delay j3_7aqpv attempt completed software but failed its own
full-register assertion, fresh not run; preserve. Reuse these as recipes, not
fresh CC proof. No further rehearsal harness is a product/platform deliverable.

Permanent current tests remain unweakened: expanders failed-public-weight six
cases after400/1000 continuation, played-save1000 continuation15417 Scope and
freshchild2000/22025 Scope/25 MIDI with independent original-Patch and untouched
negative; actual early rewire and600 NoteOff/CC123/CC120. Full public marker/
manual migration/rejected-load preservation and lifecycle/failing sender tests
run in both relevant modes. Existing exhaustive65536×8×2 recurrence/fixedDAC,
256 high/low main/Pulses, one-weight/multi-weight/old-model negatives remain the
independent musical oracle; engine-versus-adapter comparisons stay integration.

## Mandatory after-last-edit gates, coverage and failures

From S, capture actual argv/env/exit/stdout/stderr/anchored populations and dates:

- cargo test --locked -p oxurack-mod-turingmachine; separately --features rack and
  --features midi-io; --all-features --all-targets; default and rack doctests.
- Former --features serde is now EXPECTED missing-feature failure (not skipped),
  plus actual unchanged enabled-feature external consumer resolution rejection;
  cargo metadata --locked --no-deps --format-version 1 TM full feature/dependency
  projection proves withdrawal. Core actual Patch RON save/load positive remains.
- cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi
- cargo run --locked -p oxurack-mod-turingmachine --example mk2-core -- --seed 42 --steps 16 --length 16 --inversion 0.5 --mode normal --volts-weights 1,0.5,0.25,0.75,0
- cargo test --locked -p oxurack-core --all-features; cargo test --locked -p oxurack-graph
- cargo test --locked -p oxurack --all-targets, again --no-default-features
- cargo build --locked -p oxurack --examples, again --no-default-features
- make lint; make test restricted first, retain actual RT146/4CoreMIDI-init/3ignored
  if unchanged; then ONE actual unchanged require_escalated host retry150/0/3.
  Preserve process handles/terminal results; a lost handle is not unfinished work.
- cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings
- RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps
- cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features;
  git diff --check. Pure closure still no rack/midir/serde.
- Actual arm64 and Rosetta x86-64 mk2-core executions: six preserve-short/long,
  fair/invert/forcezero/forceone cases×default/mixed/one-weight,64 steps high/low,
  byte equality AND independent primary arithmetic for all4608 rows. Existing
  /tmp/oxurack-arc14-cdc03-architecture-oracle.py is a one-off useful reference,
  inspect its precise current property coverage before use; source marker/metadata
  must be current, not inherited proof relabeled. Record actual target/host/lock.
- Fresh original MIDI2000 15rows SHAa92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe;
  LFO10000 78rows SHA0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8;
  expander1000 2rows SHA5f992af1ea71a24d96ab9fed04d86adcdd6e85aedc395164c0a45eeb5bdfccb3.
- Execute shipped composed live/save/fresh recipe with actual readiness/progress,
  complete selected raw/MIDI Scope/nonempty generated/sent0/zerooverwrite and
  exact saved typed getters/routes. Default and no-default existing full workflow
  tests stay green. Current root doctest/example/tutorial values must compile/run.

Existing block0.1.6/no-default unused_mut notices remain. Zero-selected tests,
failed compiler startup, timeout or cross-build without runtime are not passes.
Retain unaffected01/02/03 proof only at actual source/date and unchanged dependency
rationale; no new acceptance claimed by reusing their records. Do not reconstruct
absent logs or silently replace failed attempts. Fresh final counts may differ
because of the new doctest; derive them from anchored summaries, never this packet.

## Applied guidance / ownership / return

CG-B-05 MUST: Cargo manages exact lock; no incidental upgrades. CG-BS-01 MUST
additivity and02 SHOULD optional deps: retain useful feature combinations, remove
unsupported feature explicitly under approved compatibility choice. DC-17 MUST
front-page meaningful public example; DC-08 SHOULD and09 MUST checked ? examples
teach actual use and compile. CLI-27 MUST preserves data stdout/diagnostics stderr;
no parser changes needed. Accepted EH/TD ownership/error/private-state invariants
stay unchanged. Testing/work-verification require real paths/independent oracles,
proportionate existing checks and honest retained/fresh distinctions.

Source allowlist ONLY: S/README.md, T/Cargo.toml, T/README.md, T/src/lib.rs,
S/Cargo.lock (exact removed edge), C/src/rng.rs (DOCS ONLY). No engine/rack/test/fixture/runtime repair or unrelated doc rewrite.
If actual source mismatch/required product defect appears, report concrete source/
failing check to CDC before expanding. This is not authorization for broad hardening.

CC owns S/index during implementation; CDC holds source stable/read-only after
explicit return. W mutation allowance ONLY D/ledger.md and slice-plan.md execution
notes, closing-report.md after work; CDC pauses all W edits during that interval.
No new artifacts expected; raw /tmp paths inventoried in existing records, no new
archive/copy/verification file/current-parent status edit. Preserve prompt/audit/
prior witnesses. Stage/commit exact actual paths with git commit --only; report
unknown staged inputs before any index mutation. Authorized narrow linked-index
host escalation if ordinary local commit denied; never remove unknown locks.

Return exact prompt/source/planning commits, changed paths, actual preflight/readback,
per-F-row proposed evidence, commands/results/raw inventory/failed attempts/retention,
all four TM15–18 software dispositions and honest higher-scale/Duncan gap. Source
commit AFTER final source edit/gates; finish allowed W records/commit before full
ownership handback, no late edits. No self-acceptance or successor opening. CDC
independently reviews, closes/retrospects, assembles all18/all6 and records fresh
Sol/high review assignment before dispatch. Duncan's listening witness remains
reserved; a no-endpoint generated trace or recording sender cannot replace it.
Stop at Arc14, never Arc07/05/main integration/release by inference.
