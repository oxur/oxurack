# How to build a themed workbench with RatCN

Latest working package: [Guide02's tested host recipe](02-host-loop-bevy-and-async.md#current-runnable-maintainer-recipe--2026-11-29-cst) and Arc17/Slice02 at8c9f80c now exercise both real hosts while retaining this foundation's five tests and draw doctest. That new proof does not retroactively compile the original sketch below; the source README/fixture doctest are the current executable howto.

**Reading-pass tutorial draft. API/source checked, not compiled or exercised.** This teaches the first proposed PoC; it does not claim the UI exists in Oxurack.

Follow-on: the [accepted standalone foundation](../../../../arc17-terminal-ui-research/slice01-ratcn-foundation/cdc-verification.md) implements this shape in `research/terminal-ui/ratcn-foundation` (source71a5186, doc follow-up fad769d). Its README and shared `draw`/`State` rustdoc are the runnable maintainer tutorial. Five unit tests and one doctest were independently reproduced; interactive terminal behavior and Oxurack integration remain unproved. The original sketch below keeps its original uncompiled status.

## What we want to make

One screen with a Scope region, a small status line and an always-visible command region. A separate log view can replace Scope without replacing command entry. Start by making the screen look coherent, using RatCN's semantic theme rather than hard-coded colors in every widget.

Think of three separate responsibilities:

1. Ratatui divides a frame into rectangles and draws widgets.
2. RatCN gives widgets a shared theme, and optionally gives components focus/event handling.
3. The host owns the physical terminal, event reader, draw loop and shutdown.

Theming does not require choosing the third responsibility yet.

## Start with paint-only widgets

The inspected RatCN0.1.1 manifest has no default features. Paint-only widgets need no RatCN event engine. Ratatui0.30.2 is the workspace dependency. For the future scratch package, pin those actual versions or read-only source paths; do not run cargo-ratcn init against Oxurack. That CLI defaults to a termina host and can create source, which is a separate choice.

Use one borrowed Theme through the whole draw. Theme roles describe purpose: background/foreground, surface, border, ring, primary, destructive, warning, cursor. A custom Scope widget can use those same roles.

The following original sketch uses verified Layout, Paragraph, ButtonWidget::themed and Theme APIs. The command is deliberately a placeholder, not a replacement line editor.

~~~rust
use ratatui::{
    layout::{Constraint, Layout},
    style::Style,
    widgets::{Block, Paragraph},
    Frame,
};
use ratcn::{ButtonWidget, Theme};

fn draw_workbench(frame: &mut Frame<'_>, theme: &Theme) {
    let area = frame.area();
    let canvas = Style::default()
        .bg(theme.background)
        .fg(theme.foreground);
    frame.render_widget(Block::default().style(canvas), area);

    if area.width < 24 || area.height < 9 {
        frame.render_widget(
            Paragraph::new("Small terminal: command >").style(canvas),
            area,
        );
        return;
    }

    let [display, status, command] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(3),
        Constraint::Length(3),
    ])
    .areas(area);

    frame.render_widget(
        Paragraph::new("Known sample fixture will appear here")
            .block(Block::bordered().title("Scope"))
            .style(canvas),
        display,
    );
    frame.render_widget(
        ButtonWidget::new("Freeze").themed(theme).focused(true),
        status,
    );
    frame.render_widget(
        Paragraph::new("> command entry placeholder")
            .block(Block::bordered().title("Command"))
            .style(canvas),
        command,
    );
}
~~~

The 24×9 boundary is a teaching choice for this specimen, not an approved product minimum. Start the PoC at 244×62, then make it narrow and short. The early return avoids pretending three framed panes will fit in almost no space.

A painted button is not interactive. Its focused flag changes its appearance; clicking it does not freeze a signal until event routing and an app message are wired.

## Add behavior through controlled state

When interaction is needed, RatCN's runtime uses two public entrypoints:

- Ratcn::render declares the current components and paints a frame.
- Ratcn::handle_event routes input through the last successful declaration and current app state.

Put durable values such as selected view, frozen mode, command text and theme choice in the app's state. Components read them and emit messages. Apply those messages in an update function. Do not put network/PTY/disk work inside a render declaration; it may run again when a viewport reveals focused content.

Conceptual flow:

~~~text
terminal event -> RatCN route -> app message -> update app state
                                              |
snapshot/effect completion --------------------+
                                              |
                                  one composed frame draw
~~~

Use stable component identities: "scope", "command", "logs". A position or list index that changes on resize is a poor identity for the command editor.

Tab currently has two plausible meanings: focus traversal and REPL completion. Decide which owner gets it before mixing the engine with Reedline; do not let both react.

## Choose a host deliberately

RatCN offers an optional termina Session with terminal lifecycle and adaptive colors. Its crossterm integration can instead run inside a host that already owns raw/alternate-screen modes. A bevy_ratatui host is another candidate. Use exactly one terminal owner, not Session plus another plugin both enabling modes.

Adaptive terminal-color queries are useful, but are not prerequisites for initial theming. Begin with a fixed preset; demonstrate switching presets. Add adaptive behavior only when the host and query/reply routing are settled.

## What the first PoC should show

Draw the same specimen with two presets. Both ordinary widgets and RatCN controls should change consistently. Resize while keeping the command region available. Check small geometry explicitly. The exercise decides the minimum RatCN surface we need; it does not need a theme editor, copied showcase, persistence schema or component framework.

Use Buffer assertions for individual widgets and TestBackend for the composed frame. Check a few intended cells/styles and geometry, not a snapshot copied mechanically from whatever the code produced. Interactive focus requires a separate input test.

## Sources and Rust guidance

Pinned RatCN bb95ec815e33e23740e12fbd7aaec6c768675719:
[themes](https://github.com/kristoferlund/ratcn/blob/bb95ec815e33e23740e12fbd7aaec6c768675719/docs/docs/concepts/themes.md),
[state/messages](https://github.com/kristoferlund/ratcn/blob/bb95ec815e33e23740e12fbd7aaec6c768675719/docs/docs/concepts/state-and-messages.md),
[render/events](https://github.com/kristoferlund/ratcn/blob/bb95ec815e33e23740e12fbd7aaec6c768675719/docs/docs/concepts/rendering-and-events.md),
[ButtonWidget](https://github.com/kristoferlund/ratcn/blob/bb95ec815e33e23740e12fbd7aaec6c768675719/crates/ratcn/src/components/button.rs).
Local clone: /Users/oubiwann/lab/oxur/oxurack/workbench/ratcn.

Applied Rust2.0: OB-05 borrow inputs; DC-08 explain why an example is useful; DC-09 propagate fallible host operations with ? when the sketch becomes an executable; AP-23 avoid speculative optimizations. Pure drawing needs no new lock, thread or error wrapper.
