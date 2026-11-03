# Arc07/07 pre-execution amendment — exact Reedline0.52.1

Initial assignment cc-prompt.md remains immutable (0135088, SHA35d9ada0c356f6ec4532d639487ac46fe0ecd589b78f33367fa26faff353e6af). This is cc-prompt-iteration01.md, prospectively superseding ONLY version-dependent assumptions/API instructions before source implementation or experiments. No failed runtime result/correction is invented: CC's pause return says I is clean and its attempted apply_patch did not apply; only initial intake notes exist.0/5 corrective executions remains. Same approved fresh Luna/high CC and Sol/high CDC, serial ownership, sourcebranch codex/reedline-integration-poc in I. No new context/restart or budget reset.

## Why this changes and what stays

Parent surfaced an already relevant published0.52.1 with_break_signal; CDC independently verified official docs and exact released crate. Cache convenience0.46 was an inadequate prospective choice for testing a supported cancellation design.0.46 remains read-only historical source reconnaissance, NOT an executed experimental baseline or library-wide limitation. Use exact `reedline = "=0.52.1"` with external_printer in isolated PoC only. Root dependencies/lock/runtime remain unchanged. No version survey or editor-selection task.

All eight RR rows, actual rack/controller/recording sender paths, bounded snapshots/history/queues, separate stimuli/negative control, focused gates, artifacts, no endpoint/push/production06/conditional second slice and return contract from initial prompt remain binding. Original timer start4878208.7603835/deadline4883608.7603835 (5400seconds total, ALL setup/authoring/review) continues. CC pause reported4776.73seconds remaining; that is history, not a reset. Aim stable handback with1200seconds review headroom; stop early decision-supported or cap.

## Required delta intake BEFORE editor implementation

Read this amendment and updated sibling slice-plan in full, ledger unchanged. Retain unchanged required initial inputs at actual loaded extents; no unnecessary reread/restart. If initial required-full material was only partially loaded, recover the missing portions or disclose/reconcile before dependent work; do not backdate the qualified intake note as a full-read attestation. Append compact amended source-cited contract readback in existing slice-plan execution notes, then proceed.

Exact primary crate downloaded by CDC to `/tmp/oxurack-reedline-research-20261102-df0rhu0q/reedline-0.52.1/`, archive sibling `reedline-0.52.1.crate`, SHA256cc0282eb061a7d039435f10075f22988e0dd7468901ee247a803021786afc662 from https://static.crates.io/crates/reedline/reedline-0.52.1.crate. Required sections in this actual package (not presumed matching GitHub line numbers):
- engine.rs create; with_break_signal (around875); read_line and read_line_helper; input_needs_polling (1051); with_external_printer/with_poll_interval; completion/history/edit/menu APIs actually used.
- painting/painter.rs65–95 W::terminal = buffered stderr. Do not enable optional cursor-config stdout Drop path. No process descriptor redirection.
- external_printer.rs FULL: now std::mpsc sync_channel/SyncSender, not0.46 crossbeam. sender().try_send remains nonblocking; receiver is editor-owned, sender owner-only. Exact std TrySendError handling for Full/Disconnected.
- completion/base.rs CompletionResult (around75–180), Completer187–240 and Suggestion244–280. `Completer::complete(&mut self,line:&str,pos:usize)->CompletionResult`; synchronous result `CompletionResult::fresh(Vec<Suggestion>)` (verify signature in actual source). Snapshot remains owned/short-lock; no new async completer architecture.
- enums.rs Signal::ExternalBreak current definition; actual FileBackedHistory::new/menu/keybindings examples as necessary.
Published docs verified: https://docs.rs/reedline/0.52.1/reedline/struct.Reedline.html#method.with_break_signal . Official source says flag consumed/reset tofalse and current buffer returned. Online docs wording for poll trigger is less complete than package input_needs_polling; actual compiled package determines tested behavior. Load actual resolved source and compare version/checksum in isolated lock. No broad API survey.

## Binding shutdown/data-flow delta

Use TWO separate Arc<AtomicBool> flags:
1. persistent owner cancellation/stop flag (existing controller observes it), never reset by editor;
2. Reedline break flag passed to `.with_break_signal(Arc::clone(&break_flag))`, consumed/reset by library.

Editor polling interval20ms is recommended for bounded probe observations (not a scheduling guarantee). On owner exit/error, set persistent cancellation FIRST, set break flag, drop command receiver, join editor and report actual latency/outcome. Worker `Signal::ExternalBreak(buffer)` checks persistent cancellation and exits, storing the unsubmitted partial buffer in result/evidence; NEVER execute it as a command or clear owner cancellation because Reedline reset its break flag. On regular user quit/EOF/Ctrl-C preserve original command/control cleanup and visible result. Completed commands accepted before cancel keep order; account admitted/unadmitted. Fatal/cleanup errors retained out-of-band even if display drops.

This supported public break hook is what the revised H3 tests; no fake key injection, detached success, workaround service or production/runtime redesign. It polls between editor operations and may still be obstructed by blocked terminal output; slow/closed-output experiment must observe that honestly, not claim universal<=500ms cleanup. If package/API fetch or compatibility actually blocks, retain exact failure and stop affected work/source-grounded report within original budget, no silent return to0.46 or further version search.

## Finite test delta and return

All initial experiment families apply at0.52.1. In closed stdout/owner-error test leave actual partial input in editor; assert/record owner stop flag remains true after ExternalBreak, editor result contains partial buffer, it was not delivered as a command, joined/restored or explicit failure/watchdog. Full-queue deterministic cancellation remains distinct. Same normal editing/watch/music, guard negative/control and separated slowstdout/slowstderr/flood evidence, no expanded scenario platform.

Keep original CC intake (0.46 source reading) and amendment chronology. Return all8 rows with raw observations, genuine failures/unrun, exactsource/planningpins and timer. Same exact allowlist and focused fmt/test/Clippy/diff/harness gates. Do not claim0.46 runtime evidence or general Reedline absence. Current prompt is this iteration01; source repairs/proofs remain proposed pending CDC independent review.
