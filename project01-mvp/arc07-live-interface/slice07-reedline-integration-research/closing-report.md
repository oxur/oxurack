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
