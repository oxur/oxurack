# Arc17 Slice01 CC result

**CC disposition:** proposed-done for independent CDC review. This is one local standalone specimen, not Arc17 acceptance or product validation.

**Assignment:** `cc-prompt.md`, SHA-256 `78391075cd56d9f6f151ab2230edb8a373ec84524db5c3cc1b5a4a845df493c6`. X began at `f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7`, branch `codex/ratcn-foundation-spike`. W began this execution at `d1b79204ff69c70ba6c947059e899a50037cbb46`, branch `planning`.

## Intake and resolved surface

Read the full prompt (42 lines), Arc17 plan/ledger (17/11), Slice01 plan/ledger (9/11), and handbook guides 01 and 05 (123/124), including review corrections. Reused retained CF 3.0.1 Autonomous/authoring07 and Rust 2.0 CLI-testing06/testing guidance; read applicable documentation DC-08–11, ownership OB-05/15, and CLI-34/37/38 extents. X was the specified clean baseline/branch for tracked files; the package path was absent. The protected README SHA remained `cf463fe879a805462949a3c9180a110dcb032a0265ee560224e4a437f8d944eb`.

The specimen uses published `ratcn = 0.1.1` and `ratatui = 0.30.2`; the standalone lock resolves 92 packages, including `ratatui-core 0.1.2` and `crossterm 0.29.0`. RatCN's `Theme::catppuccin`, `Theme::nord`, and paint-only `ButtonWidget::new(...).themed(...)` are the shared style surface. Ratatui 0.30.2 provides `run` and re-exports Crossterm under its `crossterm` feature. The first compile showed that host input must import via that re-export; the failure is retained.

## Candidate and evidence

X source commit `71a51868526f7b04b982943008c57bdd1ca00705` contains exactly the five assigned package paths. The standalone package uses an empty `[workspace]`, `publish = false`, and no root workspace/lock changes. `State` keeps the read-only command through theme/view updates; `draw` composes Scope-or-Logs, RatCN theme button/help, and the bottom command placeholder. `main` owns this research binary's stdout and uses Ratatui's standard lifecycle. The command placeholder performs no editing or command execution. Tiny layouts show a width-aware q-to-quit message; zero-size rendering is safe.

| Gate / evidence | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo check --locked --all-targets` | Passed |
| `cargo clippy --locked --all-targets -- -D warnings` | Passed |
| `cargo test --locked` | 5 unit tests passed, 0 failed; binary target 0 tests; 1 doctest passed |
| `cargo test --locked --doc` | 1 doctest passed |
| `cargo build --locked` | Passed; built `ratcn-foundation` executable |
| Non-TTY executable control | Exit 1 as intended, stdout 0 bytes, concise interactive-terminal error on stderr; no terminal controls emitted |
| Target hygiene | Nested `target/` is ignored by the root `.gitignore` rule at line 4 |

The unit checks cover literal Catppuccin/Nord button fill colors, command-preserving theme/view transitions, the q quit transition, intended Scope/Logs/help/Command cells at 244×62 and 120×30, redraw after resizing the same TestBackend, and tiny/zero-size fallback. The rustdoc example on the shared `draw`/`State` API compiled. Raw commands, outputs and status files are in [`artifacts/cc-initial`](artifacts/cc-initial).

The initial fallback test expected a full message in 16 columns and failed because the line clipped. The fallback now chooses `Small: q quits`, `q quits`, or `q` according to width; the final unit suite passes. I reused the same artifact filenames for the corrected rerun, overwriting the original raw failure log before copying it. [`test-initial-failure.transcript-excerpt.txt`](artifacts/cc-initial/test-initial-failure.transcript-excerpt.txt) is explicitly only the tool-returned output tail with status 101, not the original complete log. No missing output is reconstructed. The initial compile import failure remains fully captured; no other unexpected failure remains.

The optional termlens flow was omitted to preserve the bounded spike. The executable was built but no interactive terminal session or physical screen observation was performed. This is not an Oxurack UI, REPL, MIDI/stdout separation, Scope capture, plot, device, PTY, or integration proof. Later host/event, Reedline, plotting and integration decisions remain open; no successor work is authorized here.

## Ownership and boundary note

CC changed no Oxurack product or reference-clone files. The tracked X worktree is at the source commit; the protected README remains unchanged. The pre-existing untracked `crates/oxurack/examples/rack_live` area was not read or modified. During final status verification one `git status --untracked-files=all` command scoped with that path listed two `__pycache__` filenames; their contents were not opened/read, staged, changed, or cleaned. No further inspection of that protected area was made.

W report commit: pending. CDC independent review/reproduction and Arc17 row disposition remain pending. The interrupted Arc07 compatibility inquiry remains paused and unaccepted; VP rows, CC09 and prior allowances are unchanged.
