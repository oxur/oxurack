# Correction01 finite execution record — 2026-11-03 UTC

This is the first executed correction (1/5); iteration01 was a prospective version amendment. It repairs the probe's evidence representation and verdicts, not the production interaction. Source base was `276492e36b83e0c093ae4bf50586b2d0c9c966f6`; the run-time files were dirty under the same owned I worktree. Final corrected PoC hashes are recorded in `MANIFEST.sha256`. The only post-run source delta was addition of `ctrlc_wait_ms` reporting; it does not alter stimuli, deadlines, kill behavior, or verdicts, so that field is null in the retained pre-delta Ctrl-C JSON. Preserve this qualification.

## Fresh finite critical captures

All commands ran in `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-main-integration-2026-10-31`, with TERM=dumb, 24x100 PTY, isolated binary and original `crates/oxurack/examples/patches/turing-machine-lfo.ron`. The binary is the final-correction PoC build. Raw captures are copied byte-for-byte from `/tmp/reedline-correction01-*` into this directory. Every nonempty line of all three metrics files parsed as a JSON object: nominal 21/21, closed-stderr 1/1, Ctrl-C 92/92.

Nominal command:

```sh
python3 tools/reedline-poc/pty_probe.py tools/reedline-poc/target/debug/oxurack-reedline-poc crates/oxurack/examples/patches/turing-machine-lfo.ron /tmp/reedline-correction01-nominal.metrics /tmp/reedline-correction01-nominal --scheduled-watch-check --partial-ms 800
```

Exit0; capture, requested functionality, stream separation, cleanup and aggregate capability were true. Actual parameter change was observed at sample300 while `sta` was visible, re-rendered, then completed as status. Samples0→502; stdout had6 strictly valid MIDI rows/78 bytes and the PTY had no MIDI row. Editor joined; `join_ms=4` precedes distinct `post_join_linger_ms=150`; post-join marker was observed while child alive and full termios equaled pre-raw state both then and after exit. UI drop was one line/20 bytes; its class remains unknown. Final JSON reports worker result `{status: ok}`, owner cancel true, break flag false, ExternalBreak, empty final partial buffer (the command was submitted), and no owner error. This nominal is not a Ctrl-C test.

Closed-stderr command:

```sh
python3 tools/reedline-poc/pty_probe.py tools/reedline-poc/target/debug/oxurack-reedline-poc crates/oxurack/examples/patches/turing-machine-lfo.ron /tmp/reedline-correction01-closed-stderr.metrics /tmp/reedline-correction01-closed-stderr --stderr-pipe-check --close-stderr-immediately
```

Exit1 is the expected honest failed-capability verdict after capture. Capture and JSONL validity true; cleanup, requested functionality, aggregate capability false. Child exited101, without watchdog kill, after only `editor_spawned`: no final metrics or post-join marker. Full termios differed after exit. Harness restoration verification was false. Stdout was empty; no inference about cause is supported. This failure is not a green cleanup test, regression oracle, or Reedline-wide claim. Original state mismatch is captured before the harness attempts restoration of its private PTY; the harness's restoration equality check also remained false, then it closed that private PTY.

Ctrl-C-alone command:

```sh
python3 tools/reedline-poc/pty_probe.py tools/reedline-poc/target/debug/oxurack-reedline-poc crates/oxurack/examples/patches/turing-machine-lfo.ron /tmp/reedline-correction01-ctrlc-alone.metrics /tmp/reedline-correction01-ctrlc-alone --exit-signal ctrl-c
```

Exit1. The harness made the partial `sta` visible and sent Ctrl-C only; it did not send `quit`. The bounded post-Ctrl-C shutdown wait is at most4s (the recorded whole run elapsed4756.496ms, including pre-signal actions); the child remained alive at watchdog and was killed, `timed_out_killed=true`, returncode -9. Therefore cleanup and aggregate capability are false; no post-join marker or termios equality was observed. The JSON predates the additive `ctrlc_wait_ms` output field and does not claim an exact measured post-signal duration. This is an unmet shutdown capability, not a test pass. The source's Ctrl-C behavior was not repaired.

## Erratum and measurement boundaries

Old `prompt-guard-control` JSON says `guard_ms=250`, zero terminal bytes in the first80ms, prompt observation after256.587ms: it is guarded. Leave that run-log and receipt byte-preserved, but do not call it unguarded. Actual unguarded comparison receipts are `surface-final` (`guard_ms=0`, prompt observation0.012ms) and `ctrlc-final` (`guard_ms=0`,0.011ms), separate runs. These are harness observation latencies, not editor-start-to-paint times and not a same-revision paired paint-performance comparison. The 250ms guard is an obstruction control; no quantitative unguarded speed claim follows.

The initial old final metrics were not JSONL because Rust Debug values/tuples were emitted. `join_ms` included the old measurement linger, and old post-join marker did not prove a successful join. Old timeout fields were derived after process wait and could misreport an actual kill. Old normal harness exited0 unconditionally. Old Ctrl-C family sent Ctrl-C and then `quit`; it is not Ctrl-C-alone evidence. These historical bytes remain unchanged; this corrected harness now emits JSON objects for every record, separates join from post-join linger and marker from join failure, records explicit watchdog kill state, reports capture and capability outcomes separately, exits nonzero for failed capabilities, and sends no quit in Ctrl-C-alone mode. Retained old run log remains the chronology.

## Scoped gates on corrected source

Executed after final Rust/harness/docs edits: `cargo fmt --manifest-path tools/reedline-poc/Cargo.toml --check` PASS; `cargo test --manifest-path tools/reedline-poc/Cargo.toml --locked --offline` PASS (52/52); `cargo clippy --manifest-path tools/reedline-poc/Cargo.toml --all-targets --locked --offline -- -D warnings` PASS; `cargo build --manifest-path tools/reedline-poc/Cargo.toml --locked --offline` PASS; `python3 -m py_compile tools/reedline-poc/pty_probe.py` PASS and generated `__pycache__` removed; `git diff --check` PASS in I. These are source gates only; they do not turn either cleanup failure into a pass. No broad root/workspace gate was run.

Final corrected PoC file hashes are in `MANIFEST.sha256`; raw result JSON, JSONL metrics and PTY/stdout/stderr bytes are individually hashed by `RECEIPTS.sha256`. All eight RR rows remain CC proposed/open pending CDC review. No production source or architecture was changed; no additional scenario was run.

## RR disposition walk at CC return

- RR-01 — CC proposed/open; CDC must independently confirm source/version, intake, and immutable-budget provenance.
- RR-02 — CC proposed/open; CDC must independently reproduce the isolated live rack/controller/recording-Session PoC and scope boundary.
- RR-03 — CC proposed/open; CDC must independently inspect/replay PTY partial input, scheduled watch, completion/edit/history/snapshot and split-stream evidence, including known UI loss.
- RR-04 — CC proposed/open; CDC must independently review lifecycle controls and preserve closed-stderr/Ctrl-C cleanup as unmet capabilities; non-TTY EOF remains unrun.
- RR-05 — CC proposed/open; CDC must verify guarded obstruction and separate unguarded receipts with the corrected attribution limits.
- RR-06 — CC proposed/open; CDC must replay finite output-pressure/flood cases and retain unresolved initial raw burst, drops and synchronous stdout sensitivity.
- RR-07 — CC proposed/open; scoped source gates passed, but independent reproduction and review remain outstanding.
- RR-08 — CC proposed/open; recommendation and limits are recorded, but independent disposition and any follow-up authority remain with CDC/Operator.

No RR is self-accepted by CC.
