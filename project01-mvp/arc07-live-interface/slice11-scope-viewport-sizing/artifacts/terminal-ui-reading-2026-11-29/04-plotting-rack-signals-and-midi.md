# How to turn rack observations into useful terminal plots

**Reading-pass design tutorial. Rendering sketch/source semantics checked; no new Scope implementation or test has run.**

## Begin with the kind of data, not the widget

A terminal chart can display numbers, but the meaning comes from the observed stream:

| Observation | Useful representation | Avoid implying |
| --- | --- | --- |
| LFO / scalar control | Value against sample index or explicitly converted time | That a sampled control is audio |
| Gate | High/low steps with exact observed edge positions | Intermediate amplitudes on a sloped line |
| Note pitch | Discrete pitch values or named note rows | Continuous pitch between unrelated MIDI notes |
| MIDI note events | Ordered event list plus duration lanes where on/off pairing is justified | Sound, delivery timing or an inferred release missing from retained history |
| Sent/generated status | Separate provenance label/lane or style | That API send success proves the receiver sounded |

Use the same horizontal origin/window across related views. At equal sample positions preserve event order where that order has meaning. Do not derive simulation time from redraw count.

## What scope-tui teaches us

The inspected application separates Source/SampleTape from DisplayMode. Display implementations derive datasets and axes; App composes a Ratatui Chart, handles controls and chooses when to draw. Its pause mode retains displayed channels while source acquisition continues. This is a useful distinction between freezing observation and stopping the generator.

For Oxurack, study that separation and the controls, not its audio defaults. The CPAL/PulseAudio stack, FFT and sample-rate tuning are not prerequisites for drawing already captured rack values. The repository exposes library/TUI features, but adopting a dependency is still a separate choice from borrowing a design idea.

Local source at fb5bf4545ff31a116b3a03b75d2cd5ae68f9ac8d:
src/app.rs (run/process_events), src/display/mod.rs (DisplayMode/DataSet),
src/display/oscilloscope.rs (axis/process/trigger), Cargo.toml (features).

## Start with known static inputs

For a future plot PoC, begin with three independent fixtures:

1. A ramp or short triangle/LFO sequence with literal expected extrema.
2. A low/high/low gate with known edges.
3. NoteOn60 at0, NoteOff60 then NoteOn64 at10, NoteOff64 at20.

The expected note lanes are pitch60 on [0,10) and pitch64 on [10,20), with the two events at10 retaining off-before-on order. The half-open interval convention is proposed for this fixture, not a silent change to current application semantics.

Then deliberately crop the visible window to start at5. The first note began before the view; show that fact if retained history supports it. If the original onset was overwritten, say it is unknown rather than manufacture an onset at5. Reuse existing accepted note/event interpretation where possible instead of constructing another pairing engine.

## Draw a gate without inventing fractional levels

Ordinary line interpolation between only (0,0) and (1,1) looks like a ramp. To illustrate a gate, include the two sides of each edge or render explicit step/interval primitives.

API-checked original sketch for Ratatui0.30.2, not compiled:

~~~rust
use ratatui::{
    layout::Rect,
    style::Style,
    symbols::Marker,
    widgets::{Axis, Chart, Dataset, GraphType},
    Frame,
};
use ratcn::Theme;

fn draw_gate(frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
    let edges = [
        (0.0, 0.0), (1.0, 0.0),
        (1.0, 1.0), (3.0, 1.0),
        (3.0, 0.0), (4.0, 0.0),
    ];
    let trace = Dataset::default()
        .name("gate")
        .data(&edges)
        .graph_type(GraphType::Line)
        .marker(Marker::Braille)
        .style(Style::default().fg(theme.primary));
    frame.render_widget(
        Chart::new(vec![trace])
            .x_axis(Axis::default().title("sample").bounds([0.0, 4.0]))
            .y_axis(Axis::default().title("gate").bounds([0.0, 1.0])),
        area,
    );
}
~~~

At very narrow sizes, multiple edges can fall in one cell. The spike should inspect the actual cells and determine whether the chosen widget preserves enough meaning. A braille marker gives spatial resolution; it does not guarantee a specific data-resolution or physical-time accuracy.

Use RatCN's semantic colors for the axes, frame and selected trace too when composing the specimen. No private theme system is needed for plots.

## Keep capture, projection and viewport distinct

The capture stores observations. A projection turns those observations into a chart or note intervals. The viewport chooses which part is visible.

Resize should affect the viewport, not silently rewrite capture or simulation state. Freeze should hold an identified observation/image while commands and data production follow their existing contracts. Resume should report the current retained window and any gap rather than pretend frozen history was continuously visible.

Reset/restart/load can change the observation epoch. Do not join a polyline across an epoch boundary. Invalid or absent scalar values need an explicit gap/count policy, not automatic zeroes. Those policies must follow existing accepted Scope semantics or return as explicit design decisions.

Current Oxurack ScopeImage contains a preformatted bounded ASCII body, not a typed scalable chart model. Rendering that text in a pane and rendering typed numeric datasets are different milestones. The research can use a typed fixture without silently authorizing a new production IPC payload.

## Preserve the user experience under investigation

Keep command entry visible while a live fixture changes; switch to logs and back without losing the held text or frozen image. Begin with explicit sample units and a small number of known signals. Triggering, automatic resampling, many-signal dashboards and audio analysis are not needed to answer whether this representation is useful.

Useful result: screenshots/cell observations plus the exact fixture, image size, selected window and explanation of what the user can infer. A pretty waveform alone is insufficient. There is no endpoint or listening claim in this PoC.

## What to test

- Literal data/interval expectations independently of the widget.
- A step stays high/low; no fabricated values from a transform.
- Labels and data share the same origin and range.
- Cropped/overwritten notes remain distinguishable.
- Frozen view identity persists while live input changes.
- Resize changes presentation and preserves source observations.
- A reset boundary is not connected as if continuous history.

Use ordinary Rust value tests and Ratatui Buffer/TestBackend, adding a representative real-terminal check only for interaction/cursor promises. Do not open an audio/MIDI device merely to test projection.

## References and Rust guidance

[scope-tui source](https://github.com/alemidev/scope-tui/tree/fb5bf4545ff31a116b3a03b75d2cd5ae68f9ac8d/src).
The [official Chart example](https://ratatui.rs/examples/apps/chart/) demonstrates Dataset/Axis/Chart construction. It is a rendering reference, not a MIDI semantics specification.

Applied Rust2.0 OB-05: borrow captured inputs when deriving presentation. AP-23: settle a useful representation before optimization. DC-08/09: motivating, explicit examples with clear execution status. Existing capture meaning and application output contracts govern where examples differ from upstream audio behavior.
