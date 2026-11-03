# Reedline integration research

Status: open, v1.0,2026-11-02. Research delivery, not production Slice06.

## Authority, question and endpoint

Duncan approved ONE dedicated Reedline integration/PoC research slice, after selecting Reedline for all REPL work. Conditional second timing-isolation slice is NOT authorized. This inquiry supplies CDC/Operator with an executable, source-grounded06 design recommendation and the evidence needed to decide whether playback isolation needs a separate proposal. Do not reopen library selection.

Existing03/04/05/06 IDs stay intact.07 is the smallest unused ID after the reserved06; place this explicitly approved research slice before06. This is an authorized exception to normal usable-increment delivery, not a new arc or a placeholder. Success is a runnable isolated PoC, durable focused tests and honest decisions/limits, not all experimental conditions passing.

Hard shared budget: immutable `/tmp/oxurack-reedline-research-20261102-df0rhu0q/budget.json`. Start2026-11-03T02:00:48.084733Z (Nov2local), monotonic4878208.7603835; deadline4883608.7603835 /03:30:48.084733Z.5400seconds TOTAL includes planning, intake, setup, inspection, compile, repairs, experiments and independent review. No reset/extension. Stop early when decision-supported; at cap stop experiments and report unresolved claims. Re-entry or another slice needs actual Operator authority. Aim CC stable return with1200seconds left for independent review, without extending the original deadline.

## Current preflight and ownership

R=/Users/oubiwann/lab/oxur/oxurack; rootmain5bca1aa2d76ec7d39f6e0975474b4f5bfe77061c protected/clean. S=.worktrees/codex-oxurack-module-behavior-installation remains accepted9b593c2/protected/clean. I=.worktrees/codex-main-integration-2026-10-31 is clean5bca1aa on codex/main-integration-2026-10-31; reuse it by creating codex/reedline-integration-poc before source writes. W=.worktrees/planning, planning branch, entryd121ea3; original audit folder is protected untracked/read-only. No merge/push/endpoint/release, production runtime or root dependency/lock changes.

Autonomous Two Contributors, framework3.0.1. CDC /root/cdc_slice02 = tool-selected gpt-6.1-sol/high, independent review/planning; fresh CC = gpt-6-luna/high with fork_turns none. Actual backend identity beyond tool settings unknown. Fresh CC is justified by the old reused context's recorded stale05/D16 task confusion, not extra parallel authorship. Parent is dispatch/status transport. No fallback model. CDC owns W until issuance; then CC solely owns I/source/index plus W writes limited to this slice's execution notes, proposed ledger, closing report and artifacts. CDC will not inspect mutable I or write W until explicit stable handback. CDC then reviews stable source and owns W. Current verification is cdc-verification.md; retrospective separate. Five correction cap,0/5 executed; budget never resets.

## Scope and usable result

Create ONLY `tools/reedline-poc/` in I: isolated `[workspace]` consumer with own manifest/lock, Rust PoC, focused tests, real PTY harness and README. Path-depend on actual rack/modules; reuse actual rack-live controller functions and playback Session with a recording sender, no native MIDI connection. Existing production source, fixtures, root manifest/lock, accepted evidence remain unchanged. Durable observations needed for independent reproduction live in this slice's artifacts, not copied old probe conclusions.

Q1: can Reedline worker, rack owner and explicit output ownership preserve MIDI-only stdout, stderr human UI, immutable owned completion snapshots, actual sample progress while partial input/watch is active?
Q2: which output/backpressure/queue/shutdown limits are actually observed, and do they justify proposing a separate playback-isolation slice? Slow I/O need not pass; quantify limits without a hardware jitter guarantee.

Pinned Reedline0.46.0 is the locally cached primary-source version inspected for this inquiry, chosen to avoid a broad version survey and leave reproducibility headroom. It is not claimed latest, same as every sibling, or representative of all versions. Local xrepl nested workspace b865b3137e841269f9218d978817cc243e6b9278, crates/xrepl-core/src/input.rs:1–75 and workspace Cargo.toml:1–35 show dedicated blocking editor ownership/turn-gating at0.38; useful ownership reference, not proof of watch-while-editing or current Oxur/Cayrn audit. Operator reports existing oxur/xrepl/cayrn, planned Lykn, possible fangorn/treebeard; only this small xrepl reference inspected. No external repo mutation/audit.

## Hypotheses and predeclared proof

H1: removing session-long stderr lock and routing owner diagnostics through Reedline's bounded ExternalPrinter using nonblocking enqueue permits editing/watch while actual controller samples advance. Counterexample: worker cannot prompt, human bytes leak to stdout, partial buffer lost, no sample progress, stale snapshot after mutation.
H2: same owner still synchronously writes MIDI trace, so controlled slow stdout can stall sample progress; slow stderr isolated behind nonblocking UI bridge can cause explicit drops/queue saturation but should not itself block rack owner. These are hypotheses, not a requirement to obtain this result.
H3: full command queue can release on receiver drop/cancellation; idle editor cancellation after owner/output failure may be unsupported by pinned public API. Test, record bounded/unbounded behavior; no detach-with-success or watchdog cleanup claim.

Complete method, exact cases and gates are in immutable cc-prompt.md. Research rows measure delivered evidence, including falsification; they do not declare production06 accepted. All Arc07/project composition rows remain open. Timing-isolation design,06 production implementation, or another probe requires new authority.

## Author readiness

CDC inspected current main rack-live startup/control/input, actual owner_turn_with_watch, playback/workbench, current Arc07/D14D5, local Reedline0.46 engine/external printer and small xrepl reference. Applied Rust CLI-27 (MUST stream separation), CA-01/04/07/09 (SHOULD joins/short locks/channels/cancel counters), OB-17 (SHOULD scoped guards), EH-01 (MUST propagate operational errors), AP-03/50 (cross-thread error ownership/no async blocking). Scientific controls/measures distinguish output latency from command pressure and raw observation from inference. Exact isolated crate, inclusion-based actual controller adapter and falsifiable PTY/queue experiments are specified. No production API/design choice is delegated. Exploratory results may contradict hypotheses without opportunistic architecture repair. Online docs access failed; pinned local primary source is governing, no claim online version survey succeeded.

Intake disclosure: initial framework read clipped and was recovered in bounded relevant extents before handoff; broad historical status output clipped, then current status scope was explicitly bounded to top active paragraphs, not claimed fully read. Future CC intake must record actual extents/readback, not copied full-read claims.

## Assignment history

-2026-11-02 initial `cc-prompt.md`, predecessor none, issued after open-set commit; fresh Luna/high CC executes research then stable handback to CDC.0/5 corrections. Active path: arc07-live-interface/slice07-reedline-integration-research/cc-prompt.md.
