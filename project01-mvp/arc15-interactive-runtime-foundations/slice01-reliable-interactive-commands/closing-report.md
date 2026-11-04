# Arc15/01 correction01 — CC proposed return

Date: 2026-11-03. Implementer: `/root/cdc_slice02/arc15_slice01_cc`, configured `gpt-6-luna/high`; actual backend identity beyond settings is unknown. Current issued prompt: `cc-prompt-iteration01.md`, SHA256 `a78146ef422ae966af8791ff6c8afdf9121fe67536152dd89526345dd12398b0`. Executed correction count: 1/5. Candidate X commit: `9f91203` (`Implement supervised rack-live frontend`) on `codex/arc15-interactive-runtime-foundations`. Current normal binary SHA256: `ac40ed150cd198da69e23ad3a9c1e6a9f0c46e7f5018ef913350fecd6f0fc145`.

## Proposed status

CC proposes returning implementation and evidence for independent CDC review. **No acceptance is claimed. All ten IC rows and all seven Arc15 rows remain open.** IC-08 is specifically unresolved: the blocked-output/parent-cancel attempt did not establish its intended blocked-paint state; it observed the parent alive and helper absent, while external harness SIGKILL cleanup prevented observing actual helper exit status and post-kill full-termios state. The actual bounded macOS `sample` attempt exited 255 with process-inspection denial. Do not infer cause or count external cleanup as product recovery. No repeat of this pressure case was run. CDC's source/lifecycle review remains required.

## Final source and focused gates

All commands below were run from X after the last functional edits unless noted. They exited 0:

- `cargo test -p oxurack --example rack-live --offline` — 68 passed, 0 failed.
- `cargo test -p oxurack-core --all-features --offline` — 463 unit, 5 integration, 9 seeded, 2 doc tests passed.
- `cargo test -p oxurack-graph --all-features --offline` — 68 unit, 1 integration passed.
- `cargo test -p oxurack --all-targets --offline` — passed.
- `cargo test -p oxurack --all-targets --no-default-features --offline` — passed; existing `unused_mut` warning at `crates/oxurack/src/cables.rs:414` remained visible.
- `cargo build -p oxurack --example rack-live --offline` — passed.
- `cargo build -p oxurack --example rack-live --no-default-features --offline` — passed.
- `cargo build -p oxurack --example turing-machine-midi --offline` — passed.
- `make lint` — passed, including formatting and workspace all-feature Clippy with `-D warnings`.
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings` — passed.
- `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps --offline` — passed.
- `git diff --check` — passed.
- `python3 -m py_compile crates/oxurack/examples/rack_live/pty_regression.py` — passed; generated `__pycache__` removed.

`make test` first ran in restricted mode and failed four CoreMIDI initialization-dependent tests (`MidiInit("MIDI support could not be initialized")`; 146 passed, 3 ignored in that run). The unchanged authorized host retry of `make test` exited 0 with “All tests passed.” These are separate receipts. The available future-incompatibility warning for `block 0.1.6` remains visible. No dependency warning was suppressed.

## Runtime receipt and restriction history

The final normal rack-live binary above was used for the finite positive PTY script set, invoked through the existing functions in `pty_regression.py` and excluding only `run_blocked_frontend_recovery` (the prohibited pressure rerun). The first restricted invocation stopped at its first case because the helper's data socket bind returned `Operation not permitted (os error 1)`. The unchanged authorized host retry exited 0. It passed:

- pipe: valid unterminated final status line, 12 ordered 8192-byte requests across the 64 KiB pump, 64 alternating help/status lines from one write, final watch mutation delivered before EOF; stdout empty throughout;
- persistence: public set, note, save, then fresh-process get and note listing; exit 0, stdout empty;
- TTY: actual valid `get tm_main inversion_probability` through module/parameter completion, getter response and quit; empty-buffer Ctrl-D; partial input Ctrl-C canceled without mutation;
- cleanup witness: helper PID 4281 absent after reap; actual rack-live parent PID 4280 alive after socket-directory removal; full master termios equality; 147.2 ms parent linger after cleanup; exit 0;
- sample fixture: actual `ParameterChanged` at sample300, redraw preserving `sta`, status showed 0.5, four strict MIDI rows, exit 0;
- controlled helper: 32 ordered requests; line33 retained without ID advance; child PaintAck did not release credit; parent ACK allowed exactly one retry; full-book Ctrl-C canceled the partial line; remaining 32 outcomes ACKed; helper exit 0, stdout empty, full termios equality.

The blocked-output fixture remains separate and unresolved. Earlier failed attempt receipts are retained in the slice plan and CDC verification; the observed `TIOCOUTQ=1024` is a harness observation, not a proven capacity. The earlier actual `sample` command's exit255 is an OS process-inspection failure, not an approval-review rejection. No broader privileges, endpoint selection, new hook, or extra scenario family was attempted.

## History and artifact inventory

The first issued prompt, initial intake, failed compile/runtime/oracle attempts, WIP checkpoint and correction01 intake remain preserved; none is rewritten as a successful return. Specific one-change repairs include Reedline pinned API fixes, correcting the final-line/EOF behavior, one-shot ordered EOF notification, current short `/tmp/oxurack-ui-PID-NONCE` root, prompt matching, byte-strict stdout validation, and strict Clippy repairs without suppression. Rustfmt initially failed and its exact changed source set was then formatted before the final `make lint`; the later strict-lint diagnostics and repairs are part of the execution history.

Committed implementation artifacts are README and the finite regression source, alongside the Rust source in X commit `9f91203`. No binary, logs, or copied research files were added to W. The protected pre-existing untracked `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/` was not read, changed, staged, or removed. Protected main, S and research I were not modified. No MIDI endpoint was selected or connected. The exact ten-row proposed walk and open bubble-up are in `ledger.md`; detailed intake/recovery and source-cited readback are in `slice-plan.md`.

## Handoff

Exact-path source and W commits are listed in the final handback message. X and W are to be returned with clean tracked/index state and only the original protected W untracked audit. CDC independently reviews the source and evidence; all acceptance rows remain open until that review.
