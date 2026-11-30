# How to test and document the UI PoCs with ordinary Rust tools

## Current runnable composed-workbench recipe — 2026-11-30 CST

[Arc17/Slice05 verification](../../../../arc17-terminal-ui-research/slice05-composed-workbench/cdc-verification.md) accepts the standalone research package at `58e8e2a`. Its runtime is unchanged from the independently exercised `1a09c42`; the final correction adds tests and precise guide wording. This is component research, not an installed product Scope.

From `research/terminal-ui/ratcn-foundation` in the research checkout, run:

~~~sh
cargo run --locked --features workbench --bin ratcn-workbench -- > trace.txt
~~~

Use a terminal at least 120 columns by 44 rows. The tested sizes are 244×62 and 120×44: plotted data/events occupy 46 or 28 rows, status two, and the real editor fourteen. Stdin and stderr must be terminals; stdout must be redirected. F6 changes Scope/Logs, F7 theme, F8 starts the finite source, F9 emits the four synthetic records once, F10 freezes/resumes the observation, and F11 changes the plotted window. Ordinary typing, Tab, history and paste belong to Reedline; submit `quit` to exit. The smaller-window message is a fallback, not evidence of a usable full layout below that minimum.

Try holding `set gain 0.25` while F8 advances the source, then submit it. The child publishes an accepted typed gain/ordinal before printing RESULT; the parent applies it independently. Parent application is concurrent with visible RESULT, so a send is not an acknowledgement. Recall the command with Up, switch views and submit again to obtain a fresh ordinal. The other supported commands are `set gain 0.50` and `set gain 0.75`. Gain scales a copy of scalar values for presentation; it does not rewrite the frozen source, gates or MIDI records.

| Component | Responsibility and extension point |
| --- | --- |
| `reedline_fixture.rs` | Semantic acceptance and typed publication; legacy child wrapper uses a no-op publisher. |
| `reedline_pane.rs` | Actual child/PTY/reader/parser ownership, configured spawn and area painter. |
| `workbench.rs` | Bounded datagram receive, parent gain, scalar projection, composition, stdout fixture and private namespace. |
| `plot_view.rs` | Shared Chart construction; existing standalone draw remains a wrapper. |
| `bin/workbench.rs` | Typed clap CLI, stderr terminal setup/restore and outer shortcuts. |
| `tests/workbench_smoke.rs` | Existing termlens API drives the actual binary, without a new terminal harness. |

The motivating projection example is compiled as a doctest in the actual package:

~~~rust
use ratcn_foundation::{plot_fixture::Observation, reedline_fixture::GainValue, workbench::scaled_observation};
let source = Observation::through(20);
let view = scaled_observation(&source, GainValue::Quarter);
assert_eq!(source.triangle[2].value, Some(1.0));
assert_eq!(view.triangle[2].value, Some(0.25));
assert_eq!(view.gate, source.gate);
~~~

Verification deliberately crosses several boundaries. Independent literal bytes test encoding/decoding, oversized packets and unchanged state after rejected ordinals. The actual shared Chart/projection path places the triangle peak at Dot(10,2) for gain .50 and Dot(10,3) for .25 in an unblocked 21×5 Buffer, with the old peak blank and RatCN secondary foreground. The real terminal flow observes fresh commands, held drafts/history through refresh/view/resize, then natural child0/reader join/outer0 and successful namespace close. Geometry has source review and actual two-size evidence; there is no new pure TestBackend test of this composed layout.

For stream separation, termlens launches a fixed shell wrapper whose paths are positional arguments: `capture_path=$1; shift; exec "$@" > "$capture_path"`. Stdin/stderr remain on the PTY while the same process's stdout goes to a file under a test-owned TempDir. F9's repeated invocation still yields exactly the independent 47-byte four-record literal. Inspect child text during interaction; after alternate-screen restoration, inspect the normal-screen cleanup summary instead. This proves a file sink, not pipe pressure, hardware delivery or sound.

Use the package's prescribed gates: fmt, default/all-feature checks, strict all-target/all-feature Clippy, default tests, `cargo test --locked --features workbench -- --nocapture`, all-feature library tests and doctests. The full independently reproduced population at `1a09c42` is 26 library tests, one CLI test, two tests in each of the plot/Reedline/workbench integration suites, and five doctests; default nine/two and all-feature 26/five overlap. Final test/doc-only `58e8e2a` has fresh focused wire, 26 library, five doctest, fmt and strict-Clippy results. Complete independent logs are linked from verification. Initial CC failure/live records are explicitly incomplete excerpts; they are not relabelled as complete captures.

One concrete library lesson: this version's `Terminal::clear()` queries the backend cursor before clearing (`ratatui-core 0.1.2`, `terminal/buffers.rs:147–151`). That redundant setup call timed out in the first termlens run; alternate-screen entry and the first full draw suffice here. The new host uses an explicit stderr backend and controls, rather than stdout-based Ratatui init/restore helpers. Cleanup is observed through normal completion; abnormal paths make a bounded attempt and do not guarantee namespace lifetime through every OS failure.

For production, carry forward RatCN semantic themes, typed observations/projections, area painters and these testing boundaries. Retain the accepted application supervisor, command admission, history/identity, credits, fairness and stdout contracts. Existing `live/scope_live.rs` retains Scope control/identity with an ASCII image body; numeric payload and host/process placement still need design. Replace `live/scope_plot.rs` presentation only after approved typed-Scope/equivalence work. Discard the research gain datagram, fixed trace, hidden child flags and wrapper instead of promoting them into the product protocol.

Guidance packaging finding for a separate maintenance conversation: installed rust-guidelines 2.0.0 routes CLI-49–52 to `guides/14-cli-tools/09-common-pitfalls.md`, but that file is absent. Actual CLI-05 and CLI-27 supplied the applicable clap/stream rules. This is a missing-file finding, not an identified gap in the integration-testing guide; no skill files were changed.

## Historical reading-pass guidance

**This is a proposed verification recipe, not a passing test report.** No new package was built or tested in the reading pass.

## Choose the test at the boundary it can observe

| Promise | Appropriate existing tool | What that result cannot prove |
| --- | --- | --- |
| A message changes app state correctly | Ordinary Rust unit/value test | The key reached the app in a real terminal |
| A widget paints intended symbols/styles | Ratatui Buffer | Process behavior, terminal restoration or input |
| Composed regions, screen redraw and resize | Ratatui TestBackend | Physical terminal/cursor ownership |
| Real partial input, completion, history and refresh | Existing termlens | Exact separately captured MIDI stdout unless that channel is actually observed |
| Finite command's status/stdout/stderr | assert_cmd + predicates | Interactive screen correctness |
| Files and fixtures | assert_fs / existing fixtures | Runtime hardware routing |
| Actual teardown / terminal restoration | Existing appropriate owned-process/foreground fixtures | Every possible crash or scheduling condition |

This follows Rust CLI-34/37/38 and the official TestBackend distinction: test widgets against Buffer, and complete terminal layouts against TestBackend. Use the actual built executable when testing its CLI, not a direct call to a similarly named function.

## Keep update tests independent from terminal setup

For theme selection, freezing, view switches and command admission, test the actual update/message path where it exists. Use a literal expected state. For example, after switching Scope -> Logs -> Scope, the held command and frozen-image identity must be unchanged. A test comparing two calls to the same projection is not an independent expected result.

Do not add a public library accessor just for a private app test. Keep private app tests inline where appropriate; external integration tests should exercise the real executable or intended public API.

## Test a composed frame with an observable contract

Guide01's teaching layout has a three-row command region at the bottom. A future TestBackend test can check that the command remains present at two sizes. This original sketch is source-API checked but uncompiled:

~~~rust
use ratatui::{backend::TestBackend, Terminal};
use ratcn::Theme;

#[test]
fn command_region_survives_resize() -> Result<(), std::convert::Infallible> {
    let theme = Theme::catppuccin();
    let mut terminal = Terminal::new(TestBackend::new(244, 62))?;
    terminal.draw(|frame| draw_workbench(frame, &theme))?;

    // Literal locations in the agreed teaching layout, not a second layout call.
    let screen = terminal.backend().buffer();
    assert_eq!(screen[(1, 59)].symbol(), "C"); // "Command" border title
    assert_eq!(screen[(1, 60)].symbol(), ">"); // held-input placeholder

    terminal.backend_mut().resize(120, 30);
    terminal.draw(|frame| draw_workbench(frame, &theme))?;
    let screen = terminal.backend().buffer();
    assert_eq!(screen[(1, 27)].symbol(), "C");
    assert_eq!(screen[(1, 28)].symbol(), ">");
    Ok(())
}
~~~

In inspected ratatui-core0.1.2 (the compatible core API, with the actual future dependency resolution still to pin), TestBackend::Error is Infallible, so the return type follows that backend rather than assuming std::io::Error. This test assumes guide01's uncompiled specimen; confirm the literal cell positions when compiling the future package, explaining any change to the layout contract rather than accepting generated output blindly. It rejects a whole-window Scope draw that overwrites the command, but does not prove a real editable cursor, tiny-window handling or physical resize delivery. Add those only where the increment promises them.

Use a small explicit expected Buffer for a self-contained widget. A larger snapshot is optional (CLI-36 CONSIDER); do not introduce insta automatically for every string. Inspect intentional differences and redact only irrelevant dynamic fields. Exact deterministic MIDI bytes are a useful contract and should not be redacted as incidental presentation.

## Run one meaningful interactive flow

Use the existing termlens library directly, retaining the current accepted dev-only risk disposition. Do not write a new ANSI stripper, screen model, key encoder, process tree collector or generic PTY harness.

A suitable first combined flow is:

1. Start the real specimen at244×62 and wait for visible readiness.
2. Type a partial command; retain the actual screen/cursor snapshot.
3. Wait for a later live frame and verify the text/cursor survived.
4. Invoke actual completion, submit, recall history.
5. Switch views and resize once; verify preserved input/state.
6. Quit normally; observe actual exit status and owned-worker completion.

Use condition-based library waits with explicit limits. Do not infer success from sleeping a fixed interval or finding a stale string somewhere in raw escape bytes. A test timeout must leave enough evidence to distinguish launch, screen-predicate and cleanup failures.

This is one representative flow. It is not a reason to replay all pressure cases in every feature combination.

## Keep the MIDI channel a separate observation

The outer terminal can merge stdout/stderr in a PTY. To claim MIDI separation, capture the application's actual stdout independently while the UI operates, then compare it with the same deterministic fixture without that UI.

A separate unchanged-product invocation is a useful control, but its success cannot establish integration. File sinks are not evidence of behavior under pipe pressure. A send call is not a listening witness. State these limits alongside the actual command/result.

## Documentation that can become component documentation

Each PoC guide should carry:

- The user task it makes possible.
- Exact library/version/features and source links.
- Construction and integration steps, including required trait imports.
- State ownership, inputs/outputs and lifecycle.
- A compact code example with its compilation/execution status.
- Expected visible behavior and a real verification route.
- Known limits and the next decision it informs.

When the approved code spike creates a Rust package, move runnable examples into its rustdoc or include the same source in the tutorial to avoid drift. Use compiling doctests where meaningful, no_run for examples that compile but should not open a terminal during tests, and compile_fail only for intentional invalid-code examples. A Markdown rust fence is not itself a doctest and proves no compilation.

For future tutorial snippets, propagate errors with ? (DC-09 MUST). Tests may use an explanatory expect or return Result. Avoid teaching unexplained production unwraps. A Drop implementation cannot perform async joins; make owned shutdown explicit when it needs awaiting. Do not copy illustrative temp-directory implementations from a guide into our tests: use the existing tempfile/assert_fs libraries.

## Future package checks

After an actual spike package and working directory are agreed, its ordinary commands are:

~~~sh
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --doc
~~~

These commands have NOT been run for this reading pass. Run them in the future PoC package, not against the read-only reference clones or an invented manifest path. Creation of a new lockfile and dependency resolution must precede --locked validation. Any required feature matrix comes from the actual selected manifest, not a blanket instruction to test every upstream feature.

No product edits means no need to rerun the entire Oxurack workspace to validate Markdown notes. Current main's CI is retained at its actual revision; it does not validate these snippets.

## Sources and guide application

[Official TestBackend docs](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html).
[Counter tutorial: rendering/input tests](https://ratatui.rs/tutorials/counter-app/basic-app/).
[Testing index](https://ratatui.rs/recipes/testing/) is a wayfinder, not a complete integration-testing specification.

Rust-guidelines2.0:
14-cli-tools/06-testing.md, CLI-34 SHOULD actual process, CLI-35 MUST parsing behavior when changed, CLI-36 CONSIDER snapshots, CLI-37 SHOULD errors/status, CLI-38 CONSIDER assert_fs;
13-documentation.md, DC-08 SHOULD motivating examples, DC-09 MUST ?, DC-10 SHOULD hidden boilerplate, DC-11 SHOULD correct doctest directives;
04-ownership-borrowing.md OB-15 MUST owner;
11-anti-patterns.md AP-33 AVOID silent errors.

The CLI guide provides usable integration-testing direction; this pass did not identify a missing-guidance blocker requiring the previously requested separate skill bug report. Its illustrative API calls still need checking against the selected dependency version, as all tutorial code does.
