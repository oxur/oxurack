# Terminal workbench: a source-led implementation handbook

2026-11-29 CST. First reading-and-notes pass; these are practical tutorial/PoC-component drafts, not completed production components.

## Current tested composed-workbench guide — 2026-11-30 CST

[Guide05](05-testing-and-documenting-the-pocs.md#current-runnable-composed-workbench-recipe--2026-11-30-cst) now teaches actual editor/plot composition, typed accepted gain, stderr UI and independently captured stdout, real termlens interaction and normal cleanup. Root accepts UR07 from [Slice05](../../../../arc17-terminal-ui-research/slice05-composed-workbench/cdc-verification.md), CDC46227c5 at58e8e2a with unchanged runtime proof1a09c42. It names reusable painters/projections and disposable research wiring, complete current independent logs versus incomplete historical CC excerpts, and the missing CLI09 packaging note. Product Scope/host placement/payload and Arc17 closure remain decisions; earlier recipes and source qualifiers are preserved.

## Current tested plotting guide — 2026-11-30 CST

[Guide04](04-plotting-rack-signals-and-midi.md#current-runnable-maintainer-recipe--2026-11-30-cst) now teaches the actual scalar/gate/ordered-note viewer at2900495, independently accepted in [Arc17/Slice04](../../../../arc17-terminal-ui-research/slice04-plotting-and-midi/cdc-verification.md). It covers commands, observation/projection/viewport owners, held-gate endpoints, future-release redaction, known/unknown onset, dataset gaps, exact cell/color and real-host proof. Source README keeps earlier recipes; no new dependencies or lock changes. Root accepts UR06. This remains local research: product Scope, real capture/MIDI routing and editor composition stay open/paused. Historical sketches and earlier receipts keep their original qualifications.

## Current tested input guide — 2026-11-30 CST

[Guide03](03-reedline-input-and-terminal-panes.md#current-runnable-maintainer-recipe--2026-11-30-cst) now teaches the real Reedline child/PTY/parser/widget composition at5817a6b, independently accepted in [Arc17/Slice03](../../../../arc17-terminal-ui-research/slice03-reedline-command-pane/cdc-verification.md). It includes runnable commands, semantics/completion/history/paste, owners/shutdown, replies/resize, tests and precise notice ordering. The source README retains the earlier host recipe too. Fourteen units, two actual-binary integrations and three doctests pass in the editor feature; default and quality gates pass separately. Root accepts UR05; product MIDI/Scope integration and later research remain open. Earlier sketches and receipts keep their original source/lock qualifications.

## Current tested host guide — 2026-11-29 CST

[Guide02](02-host-loop-bevy-and-async.md#current-runnable-maintainer-recipe--2026-11-29-cst) now includes the working two-host construction recipe, explicit Cargo launch commands, owner/schedule/exit table, exact tested fixture and extension/testing route. [Arc17/Slice02 verification](../../../../arc17-terminal-ui-research/slice02-host-loop-and-runtime-boundary/cdc-verification.md) independently accepts source8c9f80c: nine units, two integrations and two doctests, including BOTH real host flows and corrected documented-launch controls. Its source README is the reusable maintainer howto in `research/terminal-ui/ratcn-foundation`.

This extends the compiled foundation below. Original reading-pass sketches keep their original uncompiled status; current actual screen/model proof is named separately. Product writer routing, real editor/REPL, Scope and future experiments remain unassigned/paused as recorded in the current project plan.

## Follow-on compiled foundation — 2026-11-29 CST

The separately approved [Arc17/Slice01](../../../../arc17-terminal-ui-research/slice01-ratcn-foundation/cdc-verification.md) now supplies the first runnable maintainer guide: `research/terminal-ui/ratcn-foundation/README.md` on `codex/ratcn-foundation-spike`, specimen71a5186 and doc-only follow-up fad769d. It teaches theme/state/draw/host boundaries, exact package commands, extension points and five unit tests plus one compiling rustdoc example. CDC independently reproduced the required package gates; actual interactive screen behavior was not exercised. The original reading-pass sketches below remain uncompiled historical inputs, rather than being retroactively validated by that specimen.

These howtos form the initial low-level developer/maintainer documentation. Update them with actual integration and API changes, then grow toward component, system-feature and module-authoring guides. See the project-plan guiding principle. Other host/input/plot experiments remain unassigned; product Scope stays paused.

Duncan approved the proposed maximum90-minute reading pass and asked that the notes teach implementation, with rust-guidelines. Root started21:11CST (03:11UTC); the cap is22:41CST (04:41UTC), including notes/review. The stop condition is a usable source map, actionable first-spike recipe and explicit unresolved decisions. Stop early once those exist. The proposed later code-spike budgets are NOT authorized by this reading approval.

## Read this as a build sequence

1. [Theme a small workbench with RatCN](01-ratcn-themed-workbench.md): semantic theme, paint-only components, controlled state and host boundary.
2. [Choose the host: Ratatui, Bevy and async](02-host-loop-bevy-and-async.md): actual owners, schedule/draw integration, compatibility and I/O.
3. [Understand input, Reedline and PTY panes](03-reedline-input-and-terminal-panes.md): text field versus REPL, public PTY/parser/widget APIs and query replies.
4. [Plot rack signals and MIDI](04-plotting-rack-signals-and-midi.md): stepped gates, scalar charts, note lanes and truthful observations.
5. [Test and document the PoCs](05-testing-and-documenting-the-pocs.md): existing Rust libraries, observable oracles, component docs and evidence limits.

The objective is to let a fresh contributor build one small specimen without guessing at APIs or inheriting a hidden infrastructure project. Each guide names the task, construction route, ownership/lifecycle boundary, code shape, verification route and next decision. Later executed PoCs should update these same guides with their actual code, outcomes and remaining limits rather than replacing them with another findings packet.

## What is verified at this stage

- Local reference identities and relevant public types/methods were source-inspected.
- All five repositories' READMEs/manifests were read in the preceding initial pass; this pass followed the relevant examples, implementation and tests/docs.
- The tutorial fragments are ORIGINAL source-checked sketches. They have NOT been compiled, run, validated in a terminal, or accepted as components.
- No new Rust package, manifest/lockfile, runtime dependency, product source, reference-clone edit, hardware capture, code-spike execution or CI run was created here.
- Existing library APIs reduce custom work, but integration success and its actual cost still need the approved future spikes.
- Independent CDC read all six drafts and checked relevant source/APIs, including the retained vt100 callback lookup. Review corrected two teaching details: TestBackend returns Infallible and Input needs .on_submit to emit submission. Root applied and source-checked those corrections. This is a source/documentation review, not compiled-code or production acceptance.

The interrupted prior scratch consumer remains paused, with its failed compile and separate MIDI controls preserved in the [direction note](../terminal-ui-research-direction-2026-11-29.md). It is not the implementation for any guide.

## Source map: versions and reading scope

| Reference identity | Material actually inspected for this handbook | Useful next source |
| --- | --- | --- |
| RatCN bb95ec815e33e23740e12fbd7aaec6c768675719, package0.1.1 | README/manifests; getting-started; themes; state-and-messages; rendering-and-events; selected native/crossterm host-integration sections; first-app template; ButtonWidget signatures; Input field contract; Theme fields/presets | demos/panels, demos/tabs-basic, component input/focus docs when the next spike needs their actual behavior |
| bevy_ratatui e07ab14b51911a1260900de7ab8b84487623b905, package0.13.0 | README/manifests; src/lib.rs native drawing/input sections; ratatui_plugin.rs; native event.rs; context.rs initialization/session lifetime | Exact0.18-compatible release manifest/source before attempting in-rack integration; multi_draw only if one composed draw proves insufficient |
| tui-term f0ffe97fb984c96ec9490ba8174fd26a01b994cf, package0.3.4 | README/manifest; architecture; PseudoTerminal/Cursor public API; synchronous and async nested-shell examples | Existing widget tests and one representative child-input scenario in a separately authorized code spike |
| tui-input7e615bb87db7a1611f3b00718788950defcbc2ee, package0.15.5 | README/manifest; input request/value/cursor/visual-scroll APIs; Crossterm conversion; full ratatui_crossterm_input example | Actual completion/history requirements before any proposal to use it for REPL input |
| scope-tuifb5bf4545ff31a116b3a03b75d2cd5ae68f9ac8d, package0.3.5 | README/manifest; selected App run/draw/control paths; display/mod.rs; oscilloscope axis/process/trigger behavior | Source input/tape/library boundary only if direct reuse is proposed; FFT/audio backends are outside the current display question |
| Reedline0.53.0 local registry + Oxurackf1681f49 | Public/private painter boundary, read_line/status-line and actual editor construction retained from narrow inquiry; current app ScopeImage/command/test boundaries checked | Actual supported embedding or small PTY consumer; no dedicated Reedline/Ratatui adapter found, not proof none exists |
| vt1000.16.2 / portable-pty0.9.0 local registry | Parser/callback API, ordinary CSI6n dispatch, cursor position; master resize/writer and child wait APIs | Compile and test the narrow reply/resize wiring; inspect additional terminal-query requirements only when actually observed |
| Rust-guidelines2.0.0 | Entrypoint/routing; anti-pattern summary and AP09/33/34/50; OB05/15; CA01/02/07/13/29–32; DC08–11; full CLI testing06 | Load actual additional chapters required by the selected implementation, not the skill's defaults as architecture mandates |

Local clones live under /Users/oubiwann/lab/oxur/oxurack/workbench. Guide links pin the referenced Git objects. This is selective source reading, not a claim to have audited every source/test file or run the upstream projects. No fetched clone updates or upstream code changes occurred.

## Ratatui tutorial trail and adaptations

These are the pages/sections used, not a claim that the entire tutorial site was read.

- [Basic counter](https://ratatui.rs/tutorials/counter-app/basic-app/): state/draw/input split and widget Buffer tests. Our adaptation is a live workbench with a refresh wakeup and preserved command area.
- [Error handling](https://ratatui.rs/tutorials/counter-app/error-handling/): error/panic display after restoring terminal state. Use the selected host's lifecycle rather than layering another owner over it.
- [Layout](https://ratatui.rs/concepts/layout/): allocate regions from frame.area and explicitly handle insufficient space. A layout primitive alone cannot confine a separate line editor.
- [Elm architecture](https://ratatui.rs/concepts/application-patterns/the-elm-architecture/): model/messages/update/view separation, with Rust-appropriate mutation. RatCN supplies a concrete version of that pattern; no new message framework is needed just to follow it.
- [Terminal/EventHandler](https://ratatui.rs/recipes/apps/terminal-and-event-handler/): inspected async recipe and lifecycle/task/channel shape, including stop/Drop. Useful reference, not code to copy indiscriminately.
- [Chart](https://ratatui.rs/examples/apps/chart/): Dataset/Axis/Chart construction. Our domain needs gates and note events as well as scalar samples.
- [Tracing](https://ratatui.rs/examples/apps/tracing/): file logging example and retained logging guard. A file sink is distinct from the proposed bounded user log view.
- [Testing index](https://ratatui.rs/recipes/testing/) and [TestBackend API](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html): widget versus composed-screen proof. The index itself contains links, not a full test methodology.

Website examples can be from a different version or deliberately simplified. For instance, the counter tutorial deliberately discusses an overflow error; it is not a reason to introduce that bug into our specimen. API names, error handling and source ownership still need checking against the actual selected package.

## Rust guidance that changes how we teach

| Guidance actually read | Applied choice |
| --- | --- |
| DC-08 SHOULD motivating examples | Begin each guide with the user's task and a small specimen; a bare method catalogue is insufficient. |
| DC-09 MUST ? in teaching examples | Future executable snippets propagate recoverable host errors; pure render functions remain pure rather than inventing fallible wrappers. |
| DC-11 SHOULD doctest directives | Mark sketch, compiled-only and executed status separately. no_run is for a compiling example whose I/O should not execute in a doctest; Markdown fences alone prove nothing. |
| OB-05 SHOULD borrow inputs | Theme, capture and parser screen are borrowed by draw/projection functions; avoid arbitrary clones of app state. |
| OB-15 MUST resource ownership | Terminal/PTY/child/reader/writer owners and exit paths are named; no implication that dropping an arbitrary handle stops a worker. |
| CA-01/07 SHOULD observe workers/directional communication | Prefer actual library handles/channels where needed. No fire-and-forget thread or general-purpose queue framework. |
| CA-29/30/31 MUST cancellation semantics | A cancelled future is not a stopped child or safely completed command; preserve admitted work and partial-progress rules. |
| AP-33 AVOID silent errors; AP-50 MUST NOT blocking executor I/O | Keep callback/write failures observable; identify blocking PTY calls before selecting async. |
| CLI-34/37 SHOULD + CLI-38 CONSIDER | Real compiled binary/error/status checks with assert_cmd/predicates and established fixture libraries. Use current APIs; Oxurack's existing helper uses cargo_bin_cmd!. |
| CLI-36 CONSIDER snapshots | Snapshots are optional; use literal meaningful behavior expectations and small Buffer tests where those answer the question. |

The skill's Tokio/error-library/toolchain defaults do not choose this application's runtime or override its existing package/stream contracts. Reading the guides is not itself validation. No integration-testing guidance gap blocked this pass.

## Decisions now supported, and decisions still open

RatCN is the selected theme/component foundation. A paint-only specimen can teach theming/layout without choosing the entire interaction architecture. The first useful code spike can therefore be narrowly specified: a static themed screen, two presets, Scope/log view state, retained command placeholder, and deliberate normal/tiny geometry checks. This is enough to begin learning without simulating a final REPL.

Still open: compatible Bevy bridge version, UI world/process placement, terminal writer/channel routing, whether async improves a concrete wait, actual Reedline embedding cost, focus/completion/clipboard key policy, typed plot transport versus current ASCII images, and human visual/physical acceptance. These questions belong to the later proposed experiments, not hidden assumptions in the first one.

Recommend the proposed45-minute RatCN foundation spike next, including a small ordinary Rust package and Buffer/TestBackend checks. Its budget, exact package home, integration destination and executable assignment remain for review; do not start it from this recommendation. The other proposed spikes remain conditional, not an approved345-minute programme. Scope/product implementation stays paused.

## Reading-pass review and stop

Source reading and tutorial drafting reached the agreed stop condition within the90-minute cap: the source map, five practical guides, next-spike recipe and unresolved decisions are recorded. Independent CDC review was read-only and found the two corrected API details above; every Rust sketch remains uncompiled and unexecuted. Structural checks verify local links, balanced code fences and Markdown whitespace only. They are not Rust validation. No code-spike or product work follows automatically.

Root ended source collection/review at21:22:29CST (03:22:29UTC), 11m29s after the recorded start, before the22:41CST cap. This early stop is at the agreed source-map/first-spike-recipe condition, not a claim of exhaustive repository/tutorial coverage. Remaining work is named above. Final Markdown records/commit follow; no further investigation or code execution.
