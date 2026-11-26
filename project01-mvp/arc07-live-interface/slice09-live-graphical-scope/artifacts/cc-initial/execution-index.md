# Slice09 CC execution index (proposed; CDC acceptance pending)

Source commit `3702f95a2c53f8dacd1f4a2acab767013672bcfc` on `codex/arc07-live-graphical-scope`; source base `cf60656a11e94a5f553c24c0f4dc1b7c450644f5`. The exact committed ten-path blob map and source tree digest are in `source-manifest.json`.

## Current tests and baseline name walk

- `env -u RUST_TEST_THREADS cargo test --locked -p oxurack --all-targets`: exit0, all 22 complete result blocks total 332 passed/0 failed/0 ignored; rack-live130/0/0; turing-machine-midi26/0/0. Raw `gates/tests-default-final.raw`.
- Same with `--no-default-features`: exit0, 22 blocks total330/0/0; rack-live130/0/0; turing-machine-midi26/0/0. Raw `gates/tests-no-default-final.raw`.
- Accepted08 retained source619 stdout `slice08-frozen-graphical-scope/artifacts/cdc-review/final-619/current-tests-default.stdout` and `population-and-retention.json`: prior rack-live122 names, ancestral111. Final exact name comparison: missing0, duplicates0, eight additions (editor stale/equal conflict; four Scope state/cadence controller tests; two exact cutoff MIDI cases; supervisor partial A/C Scope coalescing). All other target name populations identical. This is dated baseline input, not Slice09 pass.
- Default/no-default doc tests each exit0 with one regular and three compile-fail examples; raw `gates/docs-default-final.raw`, `gates/docs-no-default-final.raw`.

## Quality/build

- `make lint` exit0, Clippy and format checks pass; `gates/make-lint-final.raw`. Earlier format failures preserved (`make-lint.raw`, `make-lint-r2.raw`); all modified allowlisted Rust paths were formatted edition2024.
- `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings` exit0; `gates/clippy-r2.raw`. First strict attempt found one collapsible if; direct if-let chain fixed it, no allow.
- `RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps` exit0; `gates/doc-build-final.raw`.
- Default/no-default builds of rack-live and turing-machine-midi all exit0; `gates/build-*-final.raw`. Existing `block v0.1.6` future-incompat warning remains visible.

## Six complete process scripts

Each run followed a fresh default `cargo build --locked -p oxurack --example rack-live`; PTY/local IPC runs used host mode `require_escalated`. Existing scripts received no CLI arguments except legacy Scope's explicit `--artifact-dir`; test-specific child env is controlled by each harness.

| Script and invocation | Result | Evidence / artifact path |
| --- | --- | --- |
| `pty_regression.py` | exit0, full default suite: pipe EOF/burst/watch/persistence; TTY completion/EOF/interrupt; helpers reaped, termios restored; sample300; 32 protected-credit; failed-paint no ACK; SIGINT and Fatal controls. | Actual tool result retained in conversation; source/harness/binary hashes in log. |
| `completion_regression.py` | exit0; four negative/two positive numeric checks, contextual candidates, Tab/watch/partial input, strict MIDI4. | Actual tool result retained in conversation. |
| `trace_regression.py` | exit0; released/held/combined watch/cancel, closed reader, slow stderr, command flood; reaps/strict outputs. | Full capture `gates/trace-final-captured.raw`. |
| `shutdown_regression.py` | exit0; rejected commands, no-result/combined/partial/raw stalls, worker deaths, pipe closure, successful foreground save/fresh/quit, reaps/termios. | Actual tool result retained in conversation. |
| `scope_regression.py --artifact-dir /private/tmp/arc07-s09-scope-legacy-final` | exit0; legacy frozen pane and hook-free paused pane/current CSV recipe. | `scope-live/legacy/`. |
| `scope_live_regression.py --artifact-dir /private/tmp/arc07-s09-scope-postcommit` | exit0 on committed content/final harness SHA. Public and hooked cases both pass. | `scope-live/final-postcommit/{public,hooked}/`. |

Final committed Scope receipt: hook-free sample1243, rolling axis start234, image24 remains stable while current CSV rows grow5771→6333, paused frame and same-capture CSV rows7832 agree; reset/reselect/load boundaries, strict MIDI-only stdout20 rows, exit0, termios restored. Separate hooked case holds `sta` through watch ParameterChanged at sample300/q=.5 and four live revisions, completes `tus` fresh status, accepts Tab `scope freeze`; MIDI8, exit0, termios restored.

## Failed/no-start and changed-method chronology

- Initial `scope_live.rs` source write lacked required same-invocation identity guard; disclosed to CDC, not hidden. The later inventory showed only the permitted Slice09 delta.
- Two intake read-only exec calls returned CreateProcess ENOENT for supervisor/PTy ranges; absolute-X recovery completed them; cause unresolved. The initial execution log retains qualification. Another wrong-path read (`turing_machine_midi/scope_plot.rs`) was resolved by `rg` to `rack_live/scope_plot.rs` with no mutation.
- Graphical attempt01 and attempt02 default-mode `use_default` reached no ready/frame and printed `rack-live: Operation not permitted (os error 1)`. The error does not itself establish cause. Host attempts01–03 are distinct harness methods/failures: status sync after public pass; generic stale `running=true`; status command mistakenly typed while `sta` held. Raw artifacts are in `scope-live/attempts/`; host04 and final-precommit passed, followed by final-postcommit on commit.
- First default/no-default all-target gates each exit101 (129 pass/1 fail): existing queue fixture expected37 without enqueuing newly separate Scope (actual36). Narrow fixture update enqueues/asserts one Scope envelope; target test passes1/1; corrected full 130-name populations pass. All attempts in `gates/`.
- `make lint` failed formatting twice while formatting coverage was incomplete; final pass. First strict clippy found one collapsible if, then passes without lint allowance. Raw failures retained.
- One fresh Cargo build subprocess returned exit0, but wrapper then raised NameError (`sys` missing); distinct wrapper failure at `gates/fresh-build-trace.raw`. The later trace run has a complete captured exit0 at `gates/trace-final-captured.raw`.
- Default sandbox `git add` failed before staging (`index.lock: Operation not permitted`); read-only check confirmed empty index. Elevated exact-path stage/commit succeeded. Commit wrapper then exited1 only because its post-commit check still expected old HEAD; read-only verification found actual commit and clean tree. No lock was removed.
- Formatting manifest limitation: the first `rustfmt` pass changed supervisor.rs before a full before-manifest was retained. `format-hashes-mixed-checkpoint.json` is honestly labeled mixed; no pre-first-format blob/tree is inferred. Later complete checkpoint/final hashes are exact.

No native endpoint or audible-output claim. `Sent` is software acceptance. Same-index resets, mixed FIFO mid-sample/note, and hardware/OS limits remain. All LS-01–LS-08 are OPEN/proposed pending CDC independent reproduction and acceptance.

Exact six process command/mode/source/binary/harness identities are in `run-identities.json`; complete trace raw result is `gates/trace-final-captured.raw`.
