# How to turn rack observations into useful terminal plots

## Current runnable maintainer recipe — 2026-11-30 CST

[Arc17/Slice04](../../../../arc17-terminal-ui-research/slice04-plotting-and-midi/cdc-verification.md) independently accepts research source `2900495` on `codex/ratcn-foundation-spike`. The same standalone `research/terminal-ui/ratcn-foundation` package now has an optional plot viewer, using existing Ratatui0.30.2/RatCN0.1.1 and the unchanged lock. It adds no plotting dependency, capture service, MIDI parser, worker or async runtime. The cumulative source README retains the original host and real-Reedline recipes. Main does not contain this research branch.

### Run and inspect the fixture

~~~sh
cd /Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/research/terminal-ui/ratcn-foundation
cargo run --locked --features plot-view --bin ratcn-plot-host
~~~

The three charts show ramp/triangle, a gate and horizontal note lanes, alongside ordered events/context, status and a read-only command placeholder. **r** starts the finite fixture once; **f** freezes/resumes its selected observation; **z** toggles sample bounds0..20/5..15; **t** changes theme; **Tab** switches Scope/Logs; **q** quits. This viewer is separate from the real Reedline executable; editor composition remains a later decision. It owns research stdout and rejects piped stdout before terminal controls.

A useful rehearsal is f at idle0, then r: latest reaches20 while shown stays0. Zoom or change theme/view while frozen, then resume. The label `display jump 0->20; history retained` describes a display jump, not dropped capture. The finite cursor advances from supplied elapsed milliseconds, one position per50ms to20; this is synthetic pacing, not a sample rate or latency guarantee.

### Keep observation, projection and viewport separate

| Owner | What to build or extend |
| --- | --- |
| `src/plot_fixture.rs` | Literal source fixtures, `Observation::through`, cursor cutoff and `PlotFixture` live/displayed state |
| `src/plot_view.rs` | Borrowed scalar runs, clipped note series, ordinary Chart/Axis/Dataset construction and composed draw |
| `src/bin/plot_host.rs` | Standard Ratatui terminal/event loop, host time, keys and one composed draw |
| `tests/plot_smoke.rs` | Actual compiled-binary termlens interaction and assert_cmd pipe rejection |

`Observation::through(10)` exposes only the facts selected through10. The actual compiling source doctest checks the intermediate event order and unknown future release:

~~~rust
use ratcn_foundation::plot_fixture::{MidiKind, Observation};
let snapshot = Observation::through(10);
assert_eq!(snapshot.cursor, 10);
assert_eq!(snapshot.events.len(), 3);
assert_eq!(snapshot.events[1].kind, MidiKind::NoteOff { pitch: 60 });
assert_eq!(snapshot.events[2].kind, MidiKind::NoteOn { pitch: 64 });
assert_eq!(snapshot.notes[1].release, None);
~~~

This is a research API example. The four generated events are On60@0, Off60@10, On64@10 and Off64@20. The two known durations,60[0,10) and64[10,20), are separate teaching inputs with endpoint-agreement tests. Live arbitrary MIDI pairing remains an integration question. At cursor10 the event order is Off60 before On64, but the release20 is not yet an observed fact. Frozen snapshots apply that cutoff to scalar points, gate vertices, events, notes and metadata in every view.

The five scalar anchors are0/5/10/15/20: ramp0/.25/.5/.75/1 and triangle0/.5/1/.5/0. Gate vertices include both sides of the edges at5 and15, giving a high interval[5,15). A selected cursor between edges needs a derived held-level endpoint: through10 ends with(10,1), while the falling edge15 remains hidden. Initial complete20 checks missed this omission; one correction added a real intermediate Chart-cell test and the small endpoint repair. This is projection of a known held level, not a fabricated new capture sample.

Freeze owns a small typed observation snapshot. Latest may advance while it stays fixed; zoom/theme/view/resize borrow and reproject that same selected observation. Drawing never advances source time. The common sample bounds apply to related charts. Retained events outside the window are explicitly labelled pre-/post-view context. A note onset0 retained before zoom5..15 remains known (`< onset 0`); an unmatched release has `? onset unknown` and no projected duration points. Unknown-duration omission is supported by model/source; the supplementary absence of a text substring is not raster proof.

### Use the widgets without inventing signal meaning

Ratatui Line connects every adjacent point in a Dataset. Keep each valid scalar run and each note lane in a separate Dataset, and keep its owned point vector alive until the borrowed `Dataset::data` is rendered. Missing values, NaN/infinity and epoch boundaries split runs; never flatten them again before drawing. Gate duplicate-x vertices make transitions vertical. The note chart uses truthful60..64 pitch bounds/labels and separate horizontal lanes. Half-open duration semantics live in metadata; terminal endpoints are quantized cells, not sample-precise membership or sound.

The small private `ChartSpec` groups parameters for the ordinary Chart helper; RatCN supplies its semantic primary/secondary/accent and frame colors. No replacement plotting or terminal rasterizer is needed. The same helper serves composed drawing and fixed-rectangle Buffer controls. Main chart axes/borders consume space, so derive literal plotted coordinates from the actual upstream layout. Do not accept an axis line as a plotted sample: the same-backend resize test checks the exact `•` and expected foreground at(3,13) for244×62 and(3,2) for120×30.

The tested120×30 layout retains all three charts, event/context area, status and placeholder. Tiny16×5 shows the short fallback; zero-size drawing is empty. Both controls preserve typed state. These tests do not establish every geometry, physical font behavior or crash-time terminal restoration.

### Verify before extending

~~~sh
cargo test --locked --features plot-view -- --nocapture
cargo test --locked --lib --all-features
cargo test --locked --all-features --doc
cargo clippy --locked --all-targets --all-features -- -D warnings
~~~

CDC independently reproduced16 units, two actual-binary integrations and three doctests with `plot-view`; default9units/2doctests and all-feature21library tests/4doctests pass separately, alongside fmt/check/strict Clippy. These populations overlap. The actual terminal flow observes freeze0/latest20, future-event redaction, zoom/theme/log changes, resume/history label, tied-event order, crop context, resize and natural exit0. Value/cell controls supply the finer representation proof. The gate regression's initial RED used a nonblank assertion; final source strengthens it to an exact Dot. Copied CC transcripts and matrix summaries keep their provenance; the independent record links complete final command output.

Extend literal observations and independent expected values together, retaining the intermediate cursor, gap, known/unknown onset, freeze and resize controls. Preserve earlier runnable guides. Prior Reedline and host source/lock remain unchanged, with their actual live receipts kept at their original revisions. Product capture/IPC, MIDI stdout routing, real editor composition, resampling, triggers, audio and device/listening acceptance remain decisions. Product Scope stays paused; no successor follows automatically.

## Historical reading-pass design — 2026-11-29 CST

The original material below remains a source-inspected, uncompiled tutorial sketch. The executed recipe above validates its named source and coverage, rather than retroactively validating every proposed mechanism below.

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
