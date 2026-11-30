# Arc17 Slice02 CC result

**CC status:** proposed-done for HL01–HL05; independent CDC verification and acceptance are pending.

**Assignment:** `cc-prompt.md`, SHA-256 `f7b4bc98de84464d8e72804122cf6b9fab853f495bfa709dcd94f7c8369d58b9`.

**Frozen source:** X branch `codex/ratcn-foundation-spike`, commit `d140bd8` (`research: compare Ratatui and Bevy host loops`), based on `fad769dc60571ae173156bc3ce5912792f5fc2bd`. It contains exactly the eight authorized package paths. Package lock is standalone; no root workspace or root lock change.

**Iteration01 correction:** source commit `8c9f80c890daa5196c1ec3ee0a71e694938b4b76`, limited to the authorized `README.md` and `src/bin/bevy_host.rs`.

## Intake and contract

Read the complete prompt, Arc17 plan/ledger, Slice02 plan/ledger, X `AGENTS.md`, all five existing package files including the full 845-line lock, Arc07 handbook02/05, and Slice01 close/CDC/retrospective. Reused retained CF 3.0.1 Autonomous/authoring07 and Rust 2.0 CLI06/testing/documentation/ownership guidance; recovered the listed applicable PM and Rust guide ranges before editing. Exact extents and initial read chronology are in `artifacts/cc-initial/execution-log.md`. The brief W baseline guard first failed closed on an abbreviated hash; using the verified full W hash, the scoped check passed. No write preceded that correction. The source readback was sent before implementation.

The source scope is eight files under `research/terminal-ui/ratcn-foundation`. Both hosts own stdout only for their separate research process and reject piped stdout before terminal initialization. `> patch tm_main.note -> ` is held read-only text, not an editor. Neither host is connected to Oxurack, product MIDI, a rack, device, Scope acquisition/plot, REPL, or production process placement.

## Implementation and validation

The package pins RatCN 0.1.1, Ratatui 0.30.2, optional Bevy 0.18.1 and bevy_ratatui 0.11.1, plus dev-only termlens 0.11.11, assert_cmd 2.2.2 and predicates 3.1.4 as resolved in its lock. The standard host uses `ratatui::run`, finite 50 ms polling and one draw loop. The optional Bevy host uses MinimalPlugins/ScheduleRunnerPlugin at 40 ms, bridge startup/input/cleanup lifecycle, and an explicit input → fixture advance → one draw chain. Both use the shared supplied-time fixture, preserve the five original foundation tests, and compile the new fixture doctest.

`rustc 1.100.1 (20ddd0171 2026-11-25)` and Cargo 1.100.1 were used. The host source creates no application worker, channel, supervisor or async task. The selected Bevy/ECS dependency graph includes `bevy_tasks/async_executor` and task-pool infrastructure; no OS thread count was measured. termlens launched one child executable at a time in its test PTY. Ratatui's generic `Terminal<B: Backend>` can use another backend/writer, but this specimen uses the standard `ratatui::run` default terminal and the bridge's fixed `Terminal<CrosstermBackend<Stdout>>`. The bridge installs global panic/error hooks and restores through context drop. No product stdout/MIDI routing was demonstrated.

| Gate | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass after formatting; final check exit 0. |
| `cargo check --locked --all-targets` | Exit 0. |
| `cargo check --locked --all-targets --features bevy-host` | Exit 0. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | First run found one `field_reassign_with_default` diagnostic in bridge plugin setup. Replaced the mutation sequence with a struct initializer; rerun exit 0. No allow was added. |
| `cargo test --locked` | Exit 0: 9 unit tests, 2 doctests. |
| `cargo test --locked --features bevy-host -- --nocapture --test-threads=1` | Exit 0: 9 unit tests, 2 integration tests, 2 doctests. The live test ran both actual binaries; piped-stdout controls passed for both. Verbose screen output exceeded the tool display cap; the earlier standalone live-test receipt `host-smoke-first.txt` contains the full screens and both PIDs. |
| `cargo test --locked --all-features --doc` | Exit 0: 2 doctests. |
| `git diff --cached --check` on the eight source paths | Exit 0 before commit. |

The live termlens case observed idle completion at seq3/sample30 without another key, ordered offsets 7 then 10, Nord/Logs, held command and fixture status after a fresh 120×30 resize draw, then natural exit status 0 for each host. The recorded first run identifies `ratcn-foundation` PID 14999 and `ratcn-bevy-host` PID 15000. The piped controls require failure, empty stdout and no terminal escape in stderr. This is a bounded observation of these compiled research binaries, not a crash/full-Termios/process-tree guarantee.

## HL01–HL05 row walk

| Row | CC disposition | Evidence and boundary |
| --- | --- | --- |
| HL01 | **Proposed-done** | Isolated optional `bevy-host`, locked published versions, actual bridge source/API review, default and Bevy all-target checks, and all-feature strict Clippy pass. Standalone package lock only. |
| HL02 | **Proposed-done** | Nine unit tests pass: five preserved foundation tests plus fixture boundaries/latest-due/stable completion, noncommuting FIFO commands, read-only state retention and Buffer/TestBackend resize. Fixture doctest compiles and passes; default and feature gates both preserve old draw doctest. |
| HL03 | **Proposed-done** | One direct termlens parameterized live test exercised both compiled binaries through initial screen, idle seq3 refresh, offset commands, theme/view changes, resize redraw and natural `q` exit 0. Separate evidence from model tests. Piped controls are not counted as live-loop proof. |
| HL04 | **Proposed-done** | Both actual binaries reject piped stdout with failure, empty stdout and no escape output; source review confirms early `IsTerminal` guard. Both still target their own process stdout; no generic writer or Oxurack MIDI guarantee. |
| HL05 | **Proposed-done** | README gives package-root commands, dependencies/features, source/API boundaries, extension points and measured/unmeasured limits; new fixture rustdoc is executable. Formatting, default/feature checks, strict Clippy, tests and all-feature doctests pass. CDC review remains pending. |

## Supporting artifacts

`artifacts/cc-initial` contains the append-only `execution-log.md` plus twelve distinct receipts: `compile-first.txt`, `compile-second.txt`, `compile-third.txt`, `fmt-first.txt`, `fmt-final.txt`, `host-smoke-first.txt`, `model-first.txt`, `runtime-cost.txt`, and four stdout/stderr files for the README Cargo commands. The first two compile errors, first formatting failure, W guard correction and later Clippy diagnostic/fix are retained as separate chronology; no failed output was overwritten. The tool-truncated final verbose screen display is disclosed above; it was not reconstructed into a purported raw capture. This inventory is finite.

## Iteration01 correction result

The first issue was confirmed by the independent red record `artifacts/cdc-initial/documented-run.*`: the bare `cargo run --locked` was ambiguous with two binaries and failed in Cargo before reaching the application guard. The README now names `ratcn-foundation` explicitly and preserves the explicit Bevy command. Both exact documented run commands were then executed from the package directory with null stdin and stdout/stderr captured separately. Each built/ran its intended executable, exited 1 from its own interactive-terminal guard, produced zero stdout bytes, and emitted no terminal escape in stderr. Receipts: `readme-run-standard.stdout.txt`, `readme-run-standard.stderr.txt`, `readme-run-bevy.stdout.txt`, and `readme-run-bevy.stderr.txt`. A preceding shell redirection typo used an incorrect W prefix and did not start Cargo; this attempt is recorded in the chronology.

Bevy `main` now returns native `AppExit`; the existing non-TTY guard returns `AppExit::error()`, and `app.run()` is returned as the final expression. The inspected Bevy 0.18.1 `AppExit` API maps this result through its `Termination` implementation. The README now distinguishes generic Ratatui backend/writer capability from the specific `ratatui::run` default terminal and fixed-Stdout bevy_ratatui context. No manifest, test, fixture or other source changed.

| Corrective check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass, exit 0. |
| `cargo check --locked --all-targets --features bevy-host` | Pass, exit 0. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Pass, exit 0. |
| `cargo test --locked --features bevy-host` | Pass: 9 unit tests, 2 integration tests, 2 doctests; includes actual two-host live interaction and both piped-stdout controls. |
| README standard-host command, null stdin | Expected app guard: exit 1, stdout 0 bytes, no stderr escape. |
| README Bevy-host command, null stdin | Expected app guard: exit 1, stdout 0 bytes, no stderr escape. |

This iteration repairs the documented launch, makes the Bevy runner's native exit result observable to the OS, and corrects the initial CC wording: the required two-host live termlens proof was performed and passed. The earlier live transcript remains source-qualified to source commit d140bd8; iteration01 changed only the Bevy main signature/return and README, and reran the live population against the corrected source.

## Bubble-up to Arc17

Slice02 delivers the local host-loop comparison and a reusable fixture/maintainer howto. RatCN/Ratatui gives a direct standard host; bevy_ratatui provides a compact scheduled alternative, with its fixed-stdout ownership, global hooks and Bevy task-pool dependency costs visible. The required live terminal smoke was performed for both hosts and passed; its evidence is distinct from model tests and the README null-stdin command checks. The held command and synthetic samples are only teaching fixtures. Product writer/MIDI/process separation, editor behavior, input policy beyond these keys, real Scope and any production async policy remain open questions and were not assigned or implemented here.
