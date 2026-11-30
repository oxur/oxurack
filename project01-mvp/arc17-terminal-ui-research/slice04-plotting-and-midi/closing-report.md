# Arc17 Slice04 CC result

## Root close-set pointers — 2026-11-30 CST

The CC proposals below remain preserved. Independent CDC f118899 [accepts all five rows](cdc-verification.md) at2900495 and provides the [retrospective](cdc-retrospective.md); root accepts UR06 and closes the local slice with Project3.155/maintainer-guide rollup. The final source/evidence pair is2900495/b25fb77. The iteration record is [execution-log.md](artifacts/cc-initial/execution-log.md), correcting the nonexistent filename cited in the preserved CC section. No product, Scope or delivery acceptance follows.

**CC proposal:** PM01–PM05 proposed-done; CDC independent review and acceptance pending.

**Assignment:** `cc-prompt.md`, SHA-256 `64d0aa757d647240e5119b3a21bd33c154250d0860b03ca95e9e61fccec8e1aa`.

**Source:** X branch `codex/ratcn-foundation-spike`, commit `a7bf6a476042635a9c6290017ef0f5b96726060b`, based on `5817a6b01356c727a0a9afca06baa4e6c174657f`. Exactly the seven assigned standalone-package paths changed; Cargo.lock is unchanged.

## Intake and source basis

Read the issued prompt, current Arc17 and Slice04 plans/ledgers, repository `AGENTS.md`, handbooks04 and05, current package manifest/lib/standard host/README/host smoke tests, and the source files needed for the feature boundary. Reused the prior actual Rust2.0 guidance intake rather than reloading unrelated guide material. The cached Ratatui 0.30.2 widgets0.3.2 Chart source confirms borrowed `Dataset::data`, Axis labels/bounds, hidden legends, chart geometry and line drawing from adjacent points. RatCN0.1.1 `Theme` source confirms semantic foreground/background/primary/secondary/accent fields. The existing product `scope_plot.rs` note lane was inspected only to confirm cropped-known `<` versus unmatched-Off `?` context; no product implementation was imported. A narrow lock projection confirmed RatCN0.1.1, Ratatui0.30.2, widgets0.3.2 and core0.1.2 registry entries, with no Git source. `cargo metadata --offline --locked` could not complete because cached `crossterm_winapi0.9.1` was absent; the lock was not changed or resolved again.

## Implemented boundary

The optional `plot-view` feature gates the fixture, renderer and `ratcn-plot-host` binary. No dependency or lock change. The host uses standard `ratatui::run`, press-only Crossterm events, a pre-terminal piped-stdout guard, and the shared RatCN `State`/theme. It preserves the read-only command placeholder and stays separate from the Reedline and Bevy hosts.

The fixture stores scalar points at0/5/10/15/20: ramp0/.25/.5/.75/1 and triangle0/.5/1/.5/0; its gate vertices are (0,0),(5,0),(5,1),(15,1),(15,0),(20,0). Generated MIDI-like events are exactly On60@0, Off60@10, On64@10, Off64@20. Independently supplied known half-open intervals are60[0,10) and64[10,20), with tests matching each endpoint to the event sequence. These are teaching inputs, not a general event projection or MIDI engine.

`Observation::through` prevents future scalar vertices, gate edges, events, note onsets and note releases from appearing in any displayed view. At cursor10 the event list shows Off60 before On64, and note64 has release `None`. A separately constructed unmatched-Off control displays `? onset unknown` and produces no note-duration points. A known cropped note displays `< onset 0`; retained off-window context is explicitly labelled pre-view/post-view.

`PlotFixture` separates live and displayed typed snapshots. It starts idle at0; after first `r`, cursor advances one per50ms, capped at20. `f` retains the current observation while latest continues, `z` changes common bounds0..20 /5..15, and resume labels `display jump 0->20; history retained`. Theme/view/resize only reproject the displayed observation. The three Chart views share those bounds. Non-finite/missing scalar observations and epoch changes split the actual rendered datasets. Every line/note run is a separate borrowed Dataset; no line joins across gaps or pitches.

## PM01–PM05 row walk

| Row | CC proposal | Evidence and limit |
| --- | --- | --- |
| PM01 | Proposed-done | Literal scalar/gate values, exact four-event order, two half-open intervals, and endpoint agreement are asserted independently. Cursor0/10/20 tests verify redaction and note64 open-at10 semantics. Synthetic only. |
| PM02 | Proposed-done | The same `ChartSpec`/Chart construction path is used by composed drawing and fixed-cell controls. The21×5 Buffer test checks gate-high at(10,0), low at(2,4), blank middle at(10,2); gap test rejects a diagonal across missing/epoch values including NaN/infinity. Crop-known and unknown-Off tests use the actual event/context renderer. No custom rasterizer or general pairing engine. |
| PM03 | Proposed-done | Typed freeze retains cursor0 while latest reaches20 and hides future data across Scope/Logs; resume/jump, zoom bounds, theme/view retention, draw purity and resize re-projection are tested. The same TestBackend checks literal dot/foreground at(3,13) on244×62 and(3,2) on120×30, plus pitch labels, event order and command. Tiny/zero frames show a short truthful fallback and preserve state. |
| PM04 | Proposed-done | The compiled binary termlens flow observed idle0, froze0, advanced latest to20 while display stayed0, zoomed/switched theme and view, resumed with jump label, observed Off-before-On and crop/post-view context, resized to120×30, and quit with exit0. A separate assert_cmd test requires piped stdout rejection with nonzero status, empty stdout and no terminal escapes. No physical terminal, crash, MIDI-byte or device proof. |
| PM05 | Proposed-done | README appends the plotting guide without replacing prior01/02/03 recipes. It covers command/keys, owners, data and observation semantics, source/API entry points, tests, limits and extension points. The new `Observation::through` rustdoc example compiles and runs. Independent verification remains pending. |

## Final gates

| Gate | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass (`fmt-final2.txt`). |
| `cargo check --locked --all-targets` | Pass. |
| `cargo check --locked --all-targets --all-features` | Pass. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Pass after in-scope ChartSpec and let-chain style fixes. |
| `cargo test --locked` | Pass:9 unit tests and2 doctests. |
| `cargo test --locked --features plot-view -- --nocapture` | Pass:16 unit tests,2 plot integration tests,3 doctests; includes actual-binary flow and pipe control. |
| `cargo test --locked --lib --all-features` | Pass:21 unit tests. |
| `cargo test --locked --all-features --doc` | Pass:4 doctests. |

## Attempts and supporting artifacts

`artifacts/cc-initial` contains one append-only `execution-log.md` and22 distinct command receipts. The initial missing-directory redirect failed before Cargo; it is recorded in the log only. The offline metadata probe lacked cached `crossterm_winapi0.9.1`, so lock projection was used without changing the lock. `model-first.txt` preserves the first compile's `Line<&String>`/theme-field API errors; `model-second.txt` first passed15 tests. Subsequent preserved attempts include the initial expected test/layout oracles that were too weak, incomplete or clipped (`plot-live-first` through `plot-live-fourth`, `model-final*`, `plot-live-third/fourth`); no failed receipt was overwritten. The final complete actual flow and pipe check are in `plot-live-fifth.txt`; final gates are the `*-final2.txt` receipts where applicable. The complete finite receipt set is:

- Model/render: `model-first.txt`, `model-second.txt`, `model-final.txt`, `model-final2.txt`.
- Actual terminal attempts: `plot-live-first.txt`, `plot-live-second.txt`, `plot-live-third.txt`, `plot-live-fourth.txt`, `plot-live-fifth.txt`.
- Initial/final gates: `check-default-final.txt`, `check-all-features-final.txt`, `clippy-final.txt`, `clippy-final2.txt`, `fmt-final.txt`, `fmt-final2.txt`, `test-default-final.txt`, `test-plot-view-final.txt`, `test-plot-view-final2.txt`, `test-lib-all-features-final.txt`, `test-lib-all-features-final2.txt`, `doc-all-features-final.txt`, `doc-all-features-final2.txt`.

## Bubble-up

This specimen shows that ordinary Ratatui Charts can present known scalar, gate and note observations with explicit window/crop/gap semantics and typed freeze/resume state. It does not establish any real MIDI output, sound, device/rack capture, production Scope model, editor composition, continuous acquisition, resampling, trigger behavior or hardware timing. Product data ownership and routing remain unassigned. CC proposes all five local rows done; independent CDC replay and acceptance are pending.

## Iteration 01 — hold observed gate level through cursor

**Assignment:** `cc-prompt-iteration01.md`, SHA-256 `afc03386d082299bc15dfaf6a820b735e7437b13a19019d2613947c0b7610cbc`. **Correction source:** X commit `2900495` (based on `a7bf6a476042635a9c6290017ef0f5b96726060b`); only `src/plot_fixture.rs` and `src/plot_view.rs` changed.

`Observation::through` now appends `(cursor,last_value)` only when the final retained gate vertex precedes the cursor. This holds a known high gate through sample10 without exposing its sample15 falling edge. Literal expectations cover exact edge cursors0/5/15/20 and cursor10. The existing actual Chart test now renders the cursor10 snapshot and checks the plotted Dot at (10,0), with no fractional/future-edge cell at (15,2).

| Row | Iteration result | Evidence / qualification |
| --- | --- | --- |
| PM01 | Correction proposed-done | Literal `through(10)` gate is `[(0,0),(5,0),(5,1),(10,1)]`; boundary cursors5/15 retain both same-sample edge vertices and20 remains the original full sequence. No future edge15 is included at10. |
| PM02 | Correction proposed-done | The added real Ratatui Chart cell oracle was RED before the projection fix (one test selected, 15 filtered; (10,0) blank), then GREEN after (one selected, 15 filtered). The same test retains full20 high/low/no-slope checks. |
| PM03 | Prior proposal unchanged | Existing snapshot/freeze/resize matrix passed unchanged; this correction only extends the typed gate level already observed through the displayed cursor. |
| PM04 | Prior proposal unchanged | Existing plot host flow and piped-stdout control passed in the plot-view suite (2 integration tests). No additional host scenario was added. |
| PM05 | Prior proposal unchanged | No README/doc changes; the existing `Observation::through` doctest passed in the plot-view and all-feature doc gates. |

The first focused Cargo invocation was mistakenly run from the larger workspace root and exited101 because that workspace has no `plot-view` feature; it did not reach or count as the RED oracle. The corrected invocation used the standalone package cwd. The first package `cargo fmt --check` reported only rustfmt layout for the new assertion; package formatting was applied, then the check passed. Both setup/style attempts are recorded separately in `artifacts/cc-initial/iteration01-execution.log`.

| Final gate (standalone package cwd) | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass after formatting. |
| `cargo check --locked --all-targets` | Pass. |
| `cargo check --locked --all-targets --all-features` | Pass. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Pass. |
| `cargo test --locked` | Pass: 9 unit tests, 2 doctests. |
| `cargo test --locked --features plot-view` | Pass: 16 unit tests, 2 plot smoke integration tests (actual binary flow and piped stdout rejection), 3 doctests. |
| `cargo test --locked --all-features --lib` | Pass: 21 unit tests. |
| `cargo test --locked --all-features --doc` | Pass: 4 doctests. |

The red/green tool-output excerpts and final matrix summary are retained as distinct iteration01 artifacts. The prior Slice04 result above remains the original seven-path implementation record; CDC should verify this two-file correction independently. CC proposes PM01/PM02 corrected and PM03–PM05 unchanged; acceptance remains pending.
