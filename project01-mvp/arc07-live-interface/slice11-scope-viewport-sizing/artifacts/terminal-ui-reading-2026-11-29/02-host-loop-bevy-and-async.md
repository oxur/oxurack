# How to choose the UI host: Ratatui, Bevy and async I/O

## Current runnable maintainer recipe — 2026-11-29 CST

[Arc17/Slice02](../../../../arc17-terminal-ui-research/slice02-host-loop-and-runtime-boundary/cdc-verification.md) now independently validates two actual hosts at source `8c9f80c890daa5196c1ec3ee0a71e694938b4b76`, on `codex/ratcn-foundation-spike`. The working package is `research/terminal-ui/ratcn-foundation`; its README is the evolving source howto. This section supersedes the original unexecuted-comparison status below. It does not turn the older clone-based sketch into compiled code or establish product integration.

### Build and run the same specimen through either host

From that source checkout, use a terminal with stdout attached to it:

```sh
cd research/terminal-ui/ratcn-foundation
cargo run --locked --bin ratcn-foundation
cargo run --locked --features bevy-host --bin ratcn-bevy-host
```

Run one host at a time. Both commands explicitly name the binary: the earlier bare `cargo run --locked` actually failed with Cargo101 after the second binary was added. Independent checks of the corrected commands with Null stdin and captured stdout now reach their application guards, exit1, produce empty stdout and emit no terminal escapes. Those rejection controls do not demonstrate product MIDI routing.

Both hosts start with `> patch tm_main.note -> ` held read-only. Press **r** once: synthetic values10,20,30 become due at relative0,250,500ms, then remain complete at seq3. **1** sets offset7; **2** adds3. **t** switches Catppuccin/Nord, **Tab** switches Scope/Logs, **q** exits. There is no command editor or submission here.

### Construct the component by keeping its owners separate

1. Reuse `host_fixture::Fixture` for the supplied-time model, `State` for view/theme/quit state, and `draw_with_status` for the composed frame. The fixture exposes start-once, advance, snapshot and ordered command operations. Both host adapters use these same APIs; neither has its own sample algorithm.
2. Keep the start origin in the host. Set its `Instant` only when `start_once()` returns true, then supply elapsed milliseconds to `advance`. A late poll selects the latest due value. Rendering borrows state and cannot advance the source. The fixture rustdoc demonstrates this actual API and runs as a test; use it when extending the model.
3. Give terminal acquisition, input and exit to ONE host. The implementations are small enough to read directly; do not add a common event framework just to hide their different lifecycle APIs.

| Responsibility | Standard host: `src/main.rs` | Bevy host: `src/bin/bevy_host.rs` |
| --- | --- | --- |
| Terminal lifecycle | `ratatui::run` owns the default terminal and restoration | Published bridge0.11.1 creates context in Startup, removes it in Last on AppExit, restores through Drop |
| Input and wakeup | Crossterm poll with50ms timeout; process Press events | Bridge emits KeyMessage in PreUpdate; process Press in Update |
| Update and paint | Input, supplied-time update, one composed draw per loop | Explicit chained input → fixture advancement → one draw; ScheduleRunner40ms |
| Exit result | Fallible loop returns through the standard helper | Native `fn main() -> AppExit` returns `app.run()`; pre-init rejection returns `AppExit::error()` |
| Integration cost | Ordinary polling/drawing code | Optional Bevy resources/schedules, task-pool infrastructure and bridge global panic/error hooks |

4. Keep clocks and policies explicit. The40/50ms host settings are not a performance comparison or latency guarantee. The supplied500ms fixture boundary is a deterministic data rule; it is not the product's simulation clock or a real-time acceptance threshold. Repeated r does not restart it.
5. Preserve the output boundary. Ratatui's generic `Terminal<B>` can use another backend/writer, but this specimen's `ratatui::run` default and the selected bridge context target Stdout. Both research executables own their terminal stdout and reject a pipe. The comparison does not select a stderr adapter, separate UI process or product writer/world arrangement.

### Verify the boundary that changed

Run the exact package check commands in its README. The accepted current matrix has nine unit tests, two integration tests and two doctests, with overlapping default/feature/doc executions distinguished in the verification record. Five foundation tests and the original draw doctest remain; four fixture tests and a new actual fixture-API doctest add the deterministic model proof.

The integration file uses direct Termlens0.11.11 and assert_cmd APIs. One test parameterizes BOTH actual compiled executables through initial screen, r followed by idle completion, ordered offsets7→10, Nord/Logs, a fresh120×30 redraw with held text, and observed natural q exit0. The other checks both pipe rejections. Current screen cells, not historical transcript text, satisfy the waits. No custom terminal harness, parser, supervisor, channel or application worker was introduced.

The research package pins Bevy0.18.1 alongside RatCN0.1.1/Ratatui0.30.2, without changing Oxurack's dependency graph. Its selected transitive graph still includes Bevy task pools/async_executor; no operating-system thread count was measured. No application async task is needed for THIS finite fixture. This is not evidence for a universally synchronous production design or a lock-free library stack.

Both hosts are viable for this task. Keep the shared model/renderer and these tests as the baseline; resolve actual Reedline/input and product stdout needs before choosing production placement. Real editing, history, completion, device routing, physical terminal/crash restoration, performance and product Scope remain untested here. The next experiment requires its own agreement.

## Historical reading-pass tutorial and clone-based sketch

**Source-checked design tutorial; no host comparison has been executed.** Its purpose is to make the next experiment small and answerable.

## Start by assigning jobs

The renderer needs current display state. The runtime needs ordered commands. The keyboard needs one consumer. The terminal needs one lifecycle owner.

Those are separate jobs even when one process performs several of them:

~~~text
keyboard -> UI input owner -> command admission -> existing rack runtime
                  ^                                  |
                  |                                  v
             view changes <- display snapshot <- runtime state/events
                  |
          one draw of the complete screen
~~~

The display's refresh cadence must not become the rack's simulation clock. Rendering a frame does not itself advance samples or replay commands.

A simple host can poll input with a finite timeout and drain available snapshot messages. That is not inherently inferior to async. Async becomes useful when actual independent waits benefit from an executor; it is not a prerequisite for Ratatui or a consequence of using Bevy.

## A. A minimal Ratatui host

Use a host-owned terminal and app state. Route an event into an app message, update the state, draw once. Keep reusable rendering independent of terminal acquisition so Buffer/TestBackend can exercise it.

The basic Ratatui counter tutorial separates state, input handling and drawing. Its event::read call blocks; a changing display needs a wakeup or finite poll policy even when the user types nothing. This is the specific extra requirement for a live workbench, not a reason to start by copying a large async shell. [Counter tutorial](https://ratatui.rs/tutorials/counter-app/basic-app/).

Recommended first specimen: a fixed sample sequence changes the displayed scalar value while partial command text remains visible. No real rack or audio device is needed to settle whether input and refresh can coexist.

## B. A Bevy-managed UI host

The cloned bevy_ratatui provides an actual loop integration:

1. ContextPlugin inserts the terminal context during PreStartup.
2. EventPlugin polls Crossterm during PreUpdate, emitting typed messages.
3. UI systems consume messages and update resources.
4. One system draws a complete frame during Update.
5. AppExit triggers context removal and terminal teardown.

Use the library's public RatatuiContext rather than separately opening a terminal in another system.

A source-based system sketch, for the clone's Bevy0.20 / bridge0.13 API:

~~~rust
use bevy::prelude::{Res, ResMut, Resource, Result};
use bevy_ratatui::RatatuiContext;
use ratcn::Theme;

#[derive(Resource)]
struct UiTheme(Theme);

fn draw_system(
    mut terminal: ResMut<RatatuiContext>,
    theme: Res<UiTheme>,
) -> Result {
    terminal.draw(|frame| draw_workbench(frame, &theme.0))?;
    Ok(())
}
~~~

This fragment expects draw_workbench from guide01 in the same scratch package. It is not a complete application and has not been compiled. The library's src/lib.rs and examples/hello_world.rs show plugin/application construction. When writing the executable, make initialization and draw failures visible through its documented Bevy error behavior.

Draw once per complete frame. The library explicitly warns that a second draw replaces the earlier buffer. Splitting the Scope and command panes into separate systems each calling draw would erase one another. Prefer one composed draw initially; multi_draw is an advanced library-provided option, not a requirement.

## Version compatibility is a prerequisite, not an upgrade mandate

Oxurack currently depends on bevy_app/ecs/time0.18. The reference clone targets Bevy0.20 and Ratatui0.30.1. Its README lists bridge0.11.0–0.11.1 for Bevy0.18. A later spike must resolve the exact compatible manifest and inspect that version's APIs.

Two questions must remain distinct:

- Can a compatible bridge live in the same application/world?
- Would a separate UI process/world be a better boundary, with its own dependencies?

A separate consumer can use newer dependencies without proving that the application's Bevy version must change. Do not upgrade all Oxurack crates merely to run a UI demo.

The clone's native context is explicitly Terminal<CrosstermBackend<Stdout>>. Oxurack reserves parent stdout for MIDI. A separate UI process with its own terminal attachment may preserve that contract, but this needs an actual test and wiring decision; do not assume changing a generic writer parameter is supported.

The cloned context also coordinates its active terminal session and panic/Drop behavior through an internal Mutex. That is a library-owned session mechanism, not an application-state lock we need to recreate. Include it in the cost/ownership notes and recheck the selected compatible version; using the bridge does not imply lock-free execution.

## Focus and exit policy need one owner too

RatCN, Reedline and bevy_ratatui each have input behavior. Decide who sees a key, whether it was consumed and whether it also means quit. For example, RatCN can use Ctrl+C to copy selected text, while EventPlugin defaults to exiting on Ctrl+C. Do not enable both policies blindly.

Inspect EventPlugin::control_c_interrupt and input-system ordering in the selected bridge version. A clipboard copy is not an application shutdown. Conversely, a visible modal must not accidentally make an essential shutdown action unreachable. A small interaction check should establish the desired policy before a whole UI is built.

## When async is justified

Write down the actual waits: terminal input, runtime snapshots, PTY output, optional background disk I/O. Identify the owner of each handle and the behavior when it closes. Then choose a library executor or bounded blocking worker where needed.

The official Terminal/EventHandler recipe illustrates EventStream plus Tokio, with an event task, channels and cancellation. Its inspected code also uses an unbounded channel, unwraps and a polling stop routine. Treat it as a teaching shape to assess, not a complete production supervisor to paste into Oxurack. Its stderr backend is relevant to the output contract. [Recipe](https://ratatui.rs/recipes/apps/terminal-and-event-handler/).

For our adaptation:

- Own spawned workers and observe their completion. Dropping a JoinHandle is not joining it.
- Keep ordered commands lossless after admission. Coalescing a display snapshot is a different policy from dropping an admitted command.
- Avoid blocking PTY reads/writes inside an async task. Use the library's blocking boundary if async is actually selected.
- Do not hold a parser/state lock during terminal I/O. Prefer single ownership or copy a bounded snapshot before drawing.
- Cancellation of a future does not imply that an already spawned blocking worker or child process has stopped. Retain the relevant handles and completion checks.

These are responsibility decisions, not instructions to invent another channel abstraction or lifecycle framework.

## What the host spike should decide

Use the same small themed specimen for both hosts. Compare partial-input survival, idle refresh, resize, error visibility, natural exit, stdout separation and how much adapter code is needed. Record the actual extra threads/processes/dependencies. Do not benchmark nanoseconds or require a hard latency target to decide basic ownership.

Keep existing runtime supervision unchanged during the comparison. If either consumer requires substantial custom infrastructure, stop and discuss that cost.

## Sources and guideline application

Pinned bridge e07ab14b51911a1260900de7ab8b84487623b905:
[src/lib.rs](https://github.com/ratatui/bevy_ratatui/blob/e07ab14b51911a1260900de7ab8b84487623b905/src/lib.rs),
[plugins](https://github.com/ratatui/bevy_ratatui/blob/e07ab14b51911a1260900de7ab8b84487623b905/src/ratatui_plugin.rs),
[events](https://github.com/ratatui/bevy_ratatui/blob/e07ab14b51911a1260900de7ab8b84487623b905/src/crossterm_context/event.rs),
[context](https://github.com/ratatui/bevy_ratatui/blob/e07ab14b51911a1260900de7ab8b84487623b905/src/crossterm_context/context.rs).

Applied Rust2.0 chapters: CA-01 (SHOULD observe thread completion), CA-07 (SHOULD directional message passing), CA-13 (SHOULD distinguish concurrency from parallelism), CA-29/30/31 (MUST understand cancellation and partial progress), CA-32 (SHOULD scoped task lifetime), AP-50 (MUST NOT block the async executor), OB-15 (MUST assign resource ownership). These rules do not mandate Tokio, a new process or a new queue.
