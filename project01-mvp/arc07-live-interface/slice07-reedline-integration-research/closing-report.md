# Current CDC research disposition —2026-11-02local/Nov3UTC

**Accepted/closed as research: all8RR at7f0ab22,2/5 corrections.** [Signed independent review](cdc-verification.md) and [retrospective](cdc-retrospective.md) govern. Runnable PoC is in I/tools/reedline-poc/ on codex/reedline-integration-poc; main5bca1aa remains protected. Research supports ownership separation and actual livewatch/edit/completion, while CtrlC-only and closedstderr remain failed cleanup capabilities, lossy display policy unresolved and stdout synchronous/timing-sensitive. No production06/secondresearch/merge/push/endpoint authority.

The author report below is preserved historical proposed evidence, with later corrections/independent dispositions explicit. Closedstderr afterexit termios differed in authorruns but equaledbaseline in CDC run; no universal restoration conclusion or upstreamcause is assigned. Exact commands/pins/retention and current mode results are in signed review; original reports/bytes remain.

# Arc07 Slice07 Reedline integration research — CC proposed closeout

**Disposition:** author-complete, proposed evidence only, pending CDC independent review. This closes the bounded research execution, not the production Slice06 acceptance criteria. The immutable timer from `2026-11-03T02:00:48.084733Z` remains the only budget; no reset or extension occurred. Stable commit IDs and final remaining time are recorded after commits in this file.

The isolated PoC pins released Reedline `0.52.1`, gives the editor worker exclusive ownership of the actual Reedline instance and its external-printer receiver, and calls the existing rack-live owner turn and controller handler on the rack thread. It uses the actual manual rack and playback `Session` with a recording sender, not hardware MIDI. No production source, root manifest/lock, or fixture content changed.

The positive result is bounded but concrete: the real PTY showed active sample progress while `sta` remained unsubmitted; the prospective one-shot sample-300 mutation produced the actual watch `ParameterChanged` record while the buffer was live, and Reedline re-rendered `sta` before the harness submitted `status`. Tab completion, corrected editing, 8-entry history, and completion refresh after `remove lfo_main` also worked. Strict classification of captured nonempty stdout rows found only valid MIDI trace rows; the PTY stream contained no MIDI trace row. The 250ms stderr-lock control showed no terminal bytes in its first 80ms after editor spawn and prompt after release; unguarded comparison was not blocked by that lock.

The limits affect the design decision. The chosen capacity-32 lossy display policy dropped UI lines during ordinary status/watch operation; the dropped line class is unknown and must remain an explicit open issue. A delayed stdout writer (250ms per write/flush) limited sample progress to 1→5 during an 831ms partial interval and raised maximum owner gap to 257425µs, showing the remaining synchronous trace path is still owner-sensitive. Closing the independent stdout pipe produced the expected owner BrokenPipe, retained its cleanup errors, and cancelled the editor with the partial `sta` preserved outside the command path. Full termios equality was sampled after join while the process remained alive in the successful lifecycle and closed-stdout cases. A separate worker-driven batch admitted and audited 128 actual getters in their specified alternating order; it also observed five command queue-full attempts and 193 lossy UI drops. In paired stderr pressure, the verified full 65,536-byte pipe was held for 757ms while samples progressed 29→429; the identical unfilled-pipe baseline progressed 28→428 over 760ms. Both returned through editor join and restored full termios while alive. Immediate stderr closure instead exited 101 before post-join metrics, with termios still different at exit; the cause is unassigned and this is a failed cleanup observation.

Not established: what caused the closed-stderr exit 101, cleanup after that abrupt failure, non-TTY EOF, or general behavior outside the tested pinned 0.52.1 configurations. The closed-stderr harness did capture its receipt but returned exit 1 with `cleanup_capability_pass=false`; its private-PTY restoration attempt also remained unequal before that fixture was closed. This failure is not part of the passing formatting/build/test/lint gates. The initial nominal raw-PTY burst admitted only six commands and yielded one getter response; that failed stimulus remains recorded separately from the later successful worker-driven batch. The one-shot active-watch and finite pressure stimuli were explicitly recorded method refinements within the research adapter; they introduced no product feature or second producer.

**Recommendation for CDC/Operator:** the evidence supports the editor-owner / rack-owner separation and same-owner watch integration as a viable Slice06 candidate direction. Carry the UI line-drop policy and synchronous stdout sensitivity forward as explicit design risks. This evidence alone does not accept production06, authorize a timing-isolation slice, or establish endpoint readiness. Keep all eight research ledger rows open until CDC records independent disposition.

## Proposed delivery and validation

- I source: `tools/reedline-poc/` only, branch `codex/reedline-integration-poc`; commit is recorded below.
- W changes: this slice plan's execution notes, proposed ledger, this report, and copied raw receipts under `artifacts/reedline-poc/`; preexisting deep-dive artifact untouched; commit is recorded below.
- `cargo fmt --manifest-path tools/reedline-poc/Cargo.toml --check`: passed.
- `cargo test --manifest-path tools/reedline-poc/Cargo.toml --locked --offline`: passed 52/52 after final source edits.
- `cargo clippy --manifest-path tools/reedline-poc/Cargo.toml --all-targets --locked --offline -- -D warnings`: passed after scoped PoC lint annotations and local cleanup; an initial run exposed four local warnings plus one warning in the included unmodified production example, all retained in execution notes.
- `cargo build --manifest-path tools/reedline-poc/Cargo.toml --locked --offline`: passed.
- `python3 -m py_compile tools/reedline-poc/pty_probe.py`: passed; generated cache removed.
- `git diff --check`: passed in I. W's unfiltered staged check sees expected spaces in byte-preserved terminal `.tty.bin` receipts; the scoped staged text check over Markdown, JSON, metrics, and SHA manifests passed.
- README normal-surface and scheduled-watch harness commands: executed successfully; raw results are in `artifacts/reedline-poc/`.
- The artifact manifest records every copied receipt; source file hashes are recorded in the execution record.
- The bounded closed-stderr capability probe wrote its receipt then returned exit 1; this is a known experimental failure, not a validation gate pass.

All findings remain CC proposed, not independent verification. Original timer remaining at final handback is recorded below. Ownership returns to CDC after the exact stable source and planning commits are recorded here; no source changes follow handback.

## Stable handback

- I source commits: `269d867442702445ff7cce3eba5f344206dc5912` (isolated PoC) and `276492e36b83e0c093ae4bf50586b2d0c9c966f6` (explicit cleanup verdict/README follow-up); branch `codex/reedline-integration-poc`, working tree clean.
- W planning commit: `c331a863c700ac505366ddb83bf513e3ea7d8e3a`; only the enumerated slice plan, ledger, closeout, and `artifacts/reedline-poc/` evidence were committed. The older Turing-machine deep-dive artifact remains untracked and untouched.
- Immutable timer check at `2026-11-03T02:48:26Z`: 2542.92 seconds remained until `2026-11-03T03:30:48.084733Z`; no reset or extension. This preserves more than the requested 1200 seconds for independent review.


## Correction01 addendum — proposed, pending CDC

Correction01 repairs probe truthfulness and corrects the guarded-run attribution; it does not repair the two observed cleanup capabilities. The fresh scheduled-watch nominal passes with valid JSONL, separate join/linger timing, actual joined-editor marker, and full termios equality after join while the child remained alive. Fresh closed-stderr capture still exits101 before join/final metrics, has unequal termios, and returns nonzero with `cleanup_capability_pass=false`; cause remains unassigned. Fresh Ctrl-C-alone sends no quit, waits at most4s after signal, then watchdog-kills the still-live child (-9), with no join marker or termios equality; it also returns nonzero. Both are captured failures, not accepted regression passes. See the appended execution note, correction record and receipt hashes for exact commands and bytes.

Erratum: the retained `prompt-guard-control` file was guarded (`guard_ms=250` and first80ms terminal bytes zero); its256.587ms prompt observation follows guard release. Available unguarded observations are `surface-final` and `ctrlc-final` (0.012ms/0.011ms) from distinct runs. These values measure harness observation latency only; they are not editor-start-to-paint latency or a paired performance comparison. Historical raw bytes remain unchanged.

The corrected source-scoped gates passed: format,52 isolated tests, Clippy with warnings denied, build, Python syntax, and I diff-check. Capability failures above are independent and remain visible. All8 RR rows remain proposed/open pending CDC review; this addendum does not accept any production06 criterion.


## Correction01 stable return — 2026-11-03 03:00:55Z

- I/source commit: `b68877d1760a1d0ab62371611190538ba27021da`, branch `codex/reedline-integration-poc`, clean after commit. Changes are limited to `tools/reedline-poc/`.
- W/planning work starts from `4dab92adf0095a8174739dc946bbdcabde288842`, branch `planning`; this correction changes only this slice's `slice-plan.md`, `ledger.md`, `closing-report.md`, and `artifacts/reedline-poc-correction01/`. The pre-existing `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/` remains untouched.
- Correction01 captured fresh nominal success plus closed-stderr and Ctrl-C-alone capability failures, all in raw receipts with checksums. Exact findings and scoped gates appear in the correction record. Historical records/receipts are not rewritten. All RR-01 through RR-08 remain CC proposed/open for CDC.
- Timer check: UTC `2026-11-03T03:00:55Z`; monotonic `4881803.164337166`; deadline remains `4883608.7603835` / `03:30:48.084733Z`; about 1805.60 seconds remained. No reset or extension.
- W commit identifier is the stable planning commit produced for this correction and is reported in the final handback message; source commit above is fixed. Ownership returns to CDC now for independent reproduction/review. No further CC edits or experiments follow.


## Correction02 addendum — proposed, pending CDC

The existing surface mode now gates every named completion/edit/history/lifecycle boolean and the actual completion-menu marker; its fresh capture passed all. The worker-flood mode now has a dedicated audit oracle instead of inheriting intentionally false ordinary watch/partial predicates: fresh capture admitted/audited exactly128 replies in the specified alternating order, advanced samples0→496 and recorded6 MIDI events/18 bytes. Both captures had valid JSONL, split streams, joined cleanup, exit0 and aggregate pass. Small direct predicate checks rejected a false surface field, missing marker, reversed flood order and zero MIDI evidence. Ordinary successful modes require child exit0; the expected closed-stdout error remains code1 under its specific BrokenPipe/cancel/partial/cleanup predicate.

Only the Python PTY harness changed. Syntax and source diff checks passed; prior b688 Rust gates and critical0/1/1 receipts remain at their original pins. CDC's independent closed-stderr capture with post-exit termios equality and CC's earlier differing observation remain distinct runs. All8 RR remain proposed/open pending CDC review; lossy UI output and absence of hardware timing guarantees remain limitations.

## CDC bubble-up and endpoint

All8researchrows done, executable7f0ab22; finalsurface/flood independently0/pass, b688criticalnominal0/pass and closedstderr/CtrlC1/failedcapability retained atactualsource/date. Native52tests/fmt/Clippy/build pass atb688, applicableunchangedRust; finalPythononlysyntax/diff/modes fresh. Main5bca1aa/S9b593c2 unchanged; no main integration ofPoC. BothArc07 composition rows/P01–06open. ParentProjectv3.72/Arc07v3.11/status reconcile this research outcome; production06 remains held for explicit authorized design/implementation, not editor selection. Conditional timing-isolation work needs new Operator authority. Original shared90min budget not extended; actual closure checkpoint and receipt manifest are in CDCartifacts.
