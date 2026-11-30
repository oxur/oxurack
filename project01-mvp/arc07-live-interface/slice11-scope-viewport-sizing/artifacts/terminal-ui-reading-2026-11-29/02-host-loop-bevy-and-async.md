# How to choose the UI host: Ratatui, Bevy and async I/O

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
