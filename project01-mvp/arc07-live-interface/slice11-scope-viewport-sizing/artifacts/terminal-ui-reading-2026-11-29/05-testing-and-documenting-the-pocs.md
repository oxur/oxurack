# How to test and document the UI PoCs with ordinary Rust tools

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
