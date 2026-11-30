# Scope / Ratatui re-entry proposal

2026-11-29 CST. **Planning proposal for Operator review; implementation remains paused.**

Arc16 is independently closed at main/origin `f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7`, with successful hosted [46338307562](https://github.com/oxur/oxurack/actions/runs/46338307562). Its closure/retrospective are the cleanup handoff. This proposal follows the [strategic hold](strategic-hold-2026-11-28.md); it neither resumes the old Slice11 assignment nor accepts parked `41ec357`. No CC prompt, new arc, source edit, dependency change or integration experiment has been issued.

## Agreed experience and practical target

Duncan selected:

- Scope and command entry visible together; logs in a separate view.
- Opt-in initially; promote to the ordinary interactive experience after validation and a further decision.
- Reedline for REPL editing; the actual `oxurack` umbrella binary, empty REPL by default, `--patch` preload and `oxurack run` for finite/headless operation.

The useful first increment is a stable screen: one Scope region above an accessible command region, a small status/help area, and a switch to a bounded logs view in place of Scope, with command entry still visible. Switching views must preserve the partial command and Scope live/frozen state. This is an application layout, not a virtual terminal subsystem with its own parser, scheduler, queue or process framework. Proposed CLI spelling is `oxurack --ui panes`; it remains provisional until the implementation plan is approved. Ordinary launch, pipes and `run` keep their existing behavior. Explicit panes on an unsuitable terminal should produce a concise error rather than silently emitting control sequences into a pipe.

Use a Ratatui-owned alternate screen on the existing UI channel, with terminal restoration on normal quit, EOF and SIGINT. MIDI stdout remains byte-compatible and independently capturable. Logs do not become interleaved MIDI or unsolicited scrolling inside the command region. Keep critical runtime failures visible through a bounded status indication even when the logs view is hidden. Raw diagnostics remain opt-in; a terminal log view is not a replacement for retained diagnostic files.

At the actual 244-column × 62-row terminal, the partial command and cursor remain visible during live refresh, completion and view switches. On resize, Ratatui allocates real regions; Scope content scrolls or explicitly reports insufficient room. Do not produce half-plots presented as complete data. In very small windows, preserve command access and show a concise Scope-unavailable indication. Do not require a pixel-perfect theme or an arbitrary minimum screen large enough to hide the defect.

## What the current source actually provides

Baseline paths below are relative to the source checkout, at f1681f49:

| Boundary | Existing implementation | Planning consequence |
| --- | --- | --- |
| Editor/display | `crates/oxurack/src/app/live/editor.rs`, `CreditPrompt::render_prompt_left` appends the Scope panel to the Reedline prompt; `run_tty` constructs Reedline with history, completion, idle/external-printer and repaint signals | Stop extending prompt-based whole-screen output. Preserve real editing/completion rather than writing a new editor. |
| Scope snapshot | `src/app/live/scope_live.rs`, `ScopeImage::body` is bounded ASCII text, at most 80 lines / 80 bytes per line / 12,000 bytes | A Ratatui pane does not automatically create a scalable plot. First delivery can present and scroll the existing immutable image; full-width resampling and a new graphical data protocol are separate decisions. |
| Simulation/streams | Existing parent runtime, ordered admission and supervised editor established by Arc15/16 | Keep runtime ownership, command ordering, bounded delivery and cleanup. No runtime/channel/lock redesign merely to add panes. |
| Dependencies | Reedline 0.53.0 is pinned; Ratatui is absent. termlens 0.11.11 is dev-only; its PTY/emulation dependencies are not runtime approvals | Dependency choice must be explicit. Do not promote test dependencies by accident. |

Ratatui supports fullscreen, inline and fixed viewports; `Fixed(Rect)` is intended for a region managed elsewhere and needs explicit resize handling. That is an available drawing primitive, **not proof that Reedline can be confined to the remaining region**. [Official Viewport API](https://docs.rs/ratatui/latest/ratatui/enum.Viewport.html).

Local pinned Reedline source exposes `read_line`, completion/history, repaint signaling and idle/external-printer hooks; its painter controls cursor/terminal geometry internally. This inspection has not established a supported clipped-pane embedding API. It also does not establish impossibility. Two independent writers moving the same physical cursor are not an acceptable implementation plan.

## One decision before committing to a mechanism

**Recommendation: approve one maximum 30-minute compatibility check before authoring the implementation prompt. It has not started.**

- Usefulness: choose a supported way to keep genuine Reedline editing alongside Ratatui without rebuilding an editor or terminal emulator.
- Applicability: the current supervised editor already owns terminal interaction; cursor/resize ownership is the actual integration question, not simulation performance or MIDI timing.
- Method: first inspect the pinned public Reedline and Ratatui integration surfaces. If they support coordinated region ownership, exercise that path. Otherwise examine one established PTY/widget embedding approach that preserves the existing supervised editor. Do not build a custom embedding layer or survey unrelated editors.
- One scenario: actual Reedline partial command plus Tab/history, changing Scope text, one resize, then quit; simultaneously capture a small deterministic MIDI stdout fixture and confirm natural process cleanup. Use existing termlens/CLI helpers and retained fixture. No hardware endpoint.
- Boundary: disposable Rust consumer outside examples and product modules, no committed product-source or lockfile change; any scratch dependency must be declared in that temporary consumer and reported. No new harness, terminal emulator, Reedline fork, Rustyline migration, process framework or protocol redesign.
- Output/consumer: a short findings addition here with exact library versions/APIs, visible result, stdout comparison, cleanup result, dependency/process costs and recommendation. Consumer is CDC authoring the first usable application slice.
- Stop: at 30 minutes, or earlier when the supported approach is evidenced. If neither approach works with a small adapter, report the specific blocker and options to Duncan. No extension, new infrastructure or silent replacement of Reedline. A failed prototype is not production acceptance.

This budget is a proposal, not permission. Planning/source reading performed to prepare this document is not reported as execution of that experiment.

## Proposed delivery sequence after review

Keep this in Arc07 as a replacement path for the paused presentation work, rather than manufacturing a new cleanup arc. Once the mechanism and scope are approved, CDC updates the existing Slice11 plan and issues a distinct numbered assignment; issued prompts and all prior attempts remain intact. The old 1/5 count is not reset. If the approved work exceeds the original slice, an explicit carryover close/replacement slice must identify every row and receive agreement before execution.

1. **Opt-in usable Scope + Reedline layout.** Wire the chosen supported integration into `oxurack`, with actual launch/help/README instructions, stable command and status regions, frozen and live Scope, resize/insufficient-room behavior, and correct exit restoration. Use the current ASCII image and capture semantics first. Remove the replaced prompt-panel path for panes mode as part of this delivery; retain only the compatibility path actually used by the ordinary REPL. Coordinate all physical terminal output through the chosen owner in this increment, including replies and Reedline external-printer output; competing cursor writers cannot be deferred to the logs increment. Include applicable tests and independent review in this increment.
2. **Separate logs view and view switching.** Route existing user replies/logs to a bounded view with simple controls and a hidden-error indicator, while retaining partial input, history/completion, selected signals, freeze/resume and unchanged MIDI stdout. Prefer existing application messages; do not introduce a general logging bus. Ship commands/help and remove any superseded pane-output adapters in the same increment. If this is small enough to fit responsibly in increment 1, consolidate; do not create a slice just for a few controls.
3. **Actual user validation and default decision.** Rehearse the opt-in UI at Duncan's terminal, including controller changes, view switching, save/restart and clean note release. Keep opt-in until Duncan approves default promotion. This may be an acceptance gate on the delivered increment rather than a separate implementation slice. Existing original Slice03 CC09 remains separately tracked unless the actual witness explicitly supplies all of its required observations.

These are capability increments, not pre-authorized assignments. Detail only the next ready increment after review; avoid a framework-first or many-research-slices programme. The immediate goal is a usable stable terminal, not a final Scope redesign.

## Carryover accounting: every original VP row

All six current VP rows stay OPEN until an approved replacement contract and independent evidence dispose them. This proposal does not accept their old numeric/layout prescription by implication.

| Original row | Proposed new owner / treatment |
| --- | --- |
| VP-01 viewport geometry | First pane increment: real 244×62 region allocation, command always accessible; replace interim panel-only ≤57-row mechanism explicitly, retaining its user outcome. |
| VP-02 resize/fallback/image preservation | First pane increment: resize/very-small/non-TTY behavior; immutable capture and full text/CSV unchanged. Scroll a bounded image rather than silently dropping content. |
| VP-03 actual terminal cells / partial input / stale output | First pane increment: actual termlens cells and cursor across refresh/off/resize, not stripped escape text alone. |
| VP-04 accepted interaction/diagnostics/ownership | Each affected increment: preserve completion, admission, fences/live/frozen state and supervision; the chosen UI integration may amend presentation ownership only after review. |
| VP-05 usability/quality/docs | Each increment: compiled real application, current affected feature/quality gates and independent review; final composition of both views. |
| VP-06 example placement/policy | Arc16 already delivered private application, Rust tests and tracked Python removal. Retain that source-qualified proof; explicitly reconcile this row at re-entry rather than reopening relocation work or declaring all VP rows done. |

TD08 maps to these presentation obligations. Accepted diagnostics Slice10 remains accepted at its pin. Original controller/config CC09, transport Slice04, Arc13's seven remaining baseline modules and Arc08's final validation/release remain distinct roadmap owners. No transport, general MIDI-input module, public library API or new example is required for this first pane increment.

## Testing and removal discipline

- Ratatui widgets/layout: ordinary Rust tests against `Buffer`; whole composed screen/resize assertions against `TestBackend`. This is the documented distinction, not a new harness. [Official TestBackend API](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html).
- Actual Reedline/process integration: use existing dev-only termlens for one representative combined input/refresh/resize/view flow and existing lifecycle fixtures for cleanup/restoration. In-memory Ratatui buffers cannot prove real cursor ownership, termios restoration or stdout separation.
- Ordinary CLI/pipe/headless failures: existing assert_cmd/predicates/assert_fs; retain both EOF regressions. Do not duplicate all pressure cases in every feature profile or invent another parser/collector.
- MIDI/Scope semantics: retained deterministic fixture stdout and selected-signal CSV, plus fresh affected comparison. A visual screen test does not establish audio timing or a musical witness.
- Old code: name removed/reused paths and their surviving callers in the implementation prompt. No parked WIP merge and no new viewport helper parallel to Ratatui. Existing runtime protocol/diagnostics support survives only for its actual callers; do not begin another unrelated cleanup campaign.

## Review decision requested

Confirm this direction and the single 30-minute compatibility check. After its findings, agree the concrete integration/dependency tradeoff and then open the implementation-ready increment. Until then: product source/dependencies unchanged, Scope implementation paused, no CC execution.

## Independent planning review

CDC `/root/cdc_controller_config` (selected 6.1 Sol High) reviewed this proposal read-only on 2026-11-29 CST. Direction approved with one correction, now incorporated: the first usable increment must coordinate all terminal output, including replies/external-printer, rather than defer cursor ownership until logs navigation. CDC accepted the source bounds, all-six-row carryover, removal and library-first testing approach. No compatibility check or source/test work occurred; this review does not authorize implementation.

## Operator approval of the compatibility inquiry

Duncan replied “yup, that’s a great idea — go for it”, approving this single inquiry. Whole window: 2026-11-30 02:27:59–02:57:59 UTC, including preparation and review; collection stops by 02:52:59 UTC. The prospective assignment is [iteration02](../cc-prompt-iteration02.md). Earlier proposal/unstarted statements above describe the pre-approval state. Product implementation remains paused and old 1/5 is not reset. Approval implies no supported integration or experimental outcome.
