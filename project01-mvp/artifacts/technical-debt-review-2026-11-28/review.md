# Workspace technical-debt review — 2026-11-28

## Scope and evidence

Duncan requested technical-debt work before feature-roadmap planning, broadened the analysis to the workspace, and emphasized terminal investment, examples placement and the public-facing API. This assessment maps all nine packages and all executable targets at source `9ef53769feae08e88b630fef58ed331b743d8522`, on `codex/terminal-tech-debt-cleanup`. Root and the selected CDC performed read-only source/manifest/caller analysis. The findings are source-derived; no new tests or native probes were executed for this review. This is a workspace-wide architecture/API/debt assessment, not an exhaustive function-by-function correctness or security audit.

Main was independently checked at `bcb56c5`. Neither main nor the reviewed candidate defines a binary target. There are eight example targets. There is currently no standard executable named `oxurack`: the `oxurack` package is a library/facade. This is an important product-boundary discrepancy to discuss before deciding the future of `rack-live`.

The unfinished viewport feature is parked at `41ec357` on `codex/arc07-scope-viewport-sizing`, outside the active cleanup checkout. Its 709-line helper and 604-line screen observer are not accepted baseline code. Source examples policy is independently committed at `9ef5376`. The protected README edit and existing untracked bytecode remain untouched. Original Slice03 CC09 and Slice11 remain open; the prior forbidden hardware-audit directory was neither traversed nor consumed.

## Package and target map

| Package | Present responsibility |
| --- | --- |
| oxurack | Rack consumer facade, lifecycle, commands, handles, observations, persistence and capture |
| oxurack-core | ECS/module-author substrate, typed ports/parameters, patch schema and mutation systems |
| oxurack-graph | Optional read/query model and its ECS maintenance plugin |
| oxurack-midi | Shared structured and compact MIDI representations and conversions |
| oxurack-rt | Native MIDI/clock runtime and queue contract |
| oxurack-mod-clock | Standalone clock with optional rack adapter |
| oxurack-mod-lfo | Standalone LFO with optional rack adapter |
| oxurack-mod-turingmachine | Standalone instrument engine with optional rack adapter |
| oxurack-mod-midiout | Installed MIDI sink, bounded event buffer and cleanup machinery |

All nine manifests allow publication by default; registry publication was not checked. The six umbrella example targets are annotate-live-patch, rack-live, rack-session, rewire-live-patch, save-live-patch and turing-machine-midi. The instrument package has mk2-core and validated-midi examples. All are example targets, not application binary targets.

## Prioritized findings

| ID | Severity | Evidence | Consequence and smallest sensible response |
| --- | --- | --- | --- |
| TD-01 | Medium | `crates/oxurack-midi/src/wire.rs:16–25`; `crates/oxurack-rt/src/thread.rs:127–133,251–257,447–453` | Public MidiWire.length can exceed its three-byte buffer. All three RT SendMidi branches slice with that unchecked length. Invalid public construction can panic the worker; normal constructors supply valid lengths. Validate at the receiving boundary and report an explicit invalid-message outcome. Preserve valid bytes; do not silently truncate. Public field restriction is a separate compatibility decision. |
| TD-02 | Medium | `crates/oxurack-midi/src/message.rs:126–130` | Pitch-bend conversion adds8192 in i16. Out-of-range values at least24576 overflow in checked builds. Define invalid-input behavior and use safe arithmetic. Preserve every valid−8192..8191 mapping; do not silently choose clamping/wrapping. No normal producer of this invalid value was identified. |
| TD-03 | Low | `crates/oxurack-core/src/scale.rs:92–112` | Quantize documents a0..127 result but chromatic255 returns255 through the in-scale early return. Enforce the documented range with boundary regression coverage while preserving valid MIDI-note behavior. The standalone TM and core Scale APIs have distinct roles and need not be merged. |
| TD-04 | Medium | `crates/oxurack/Cargo.toml:21–35`; `crates/oxurack/examples/rack-live.rs:116–152` | A substantial terminal application and its dependencies are owned as a library example/dev stack. This entangles application evolution and validation with demonstrations. Ordinary library consumers do not inherit the dev-dependencies; the finding is an ownership/package boundary problem, not a claim of runtime dependency leakage. |
| TD-05 | Medium | `crates/oxurack/examples/rack-live.rs:126–152`; `crates/oxurack/examples/turing-machine-midi.rs:17–22`; `crates/oxurack/tests/midi_output.rs:8` | Runtime sharing and integration-test support are owned by a sibling example and imported using path attributes. Playback and workbench have genuine callers in both runners. Give runtime sharing an application owner; settle test-oracle ownership separately without copying implementation or exposing test support as supported product API. |
| TD-06 | Medium | `crates/oxurack/examples/rack_live/pty_regression.py:25–27`; `controller_config_regression.py:22–35` | Eight Python suites live under examples and couple file depth, sibling imports, example-binary and fixture paths. Move the test family together behind one explicit root/binary/support boundary. No Python-to-Rust rewrite is implied by a Rust-only examples policy. |
| TD-07 | Medium | `Makefile:123–139` and library-only coverage target | Routine workspace test/Clippy targets omit all-targets application checks; Python flows are not wired into an explicit ordinary application gate. Advertised check coverage is narrower than application validation needs. Add a clear finite hardware-free application gate when the application has a proper home, retaining optional native witnesses separately. |
| TD-08 | Medium | `crates/oxurack/examples/rack_live/scope_live.rs:22–29`; `editor.rs:304–316`; `scope_live_regression.py:63–81,253–254` | Scope transport carries rendered ASCII and the editor embeds it in a multiline prompt. Existing screen checks mostly observe stripped text at fixed geometry. This couples data delivery to a provisional renderer and limits visual evidence. Preserve capture/epoch/freeze semantics; isolate or replace presentation after deciding the terminal strategy. The parked viewport parser/observer are not automatically part of cleanup. |

TD-01–03 are older shared-library/API issues exposed by the broader review, not newly introduced terminal regressions. They are source-visible invalid-input/documented-contract paths; no runtime reproduction is claimed. The exact normal-input failure prevalence and external consumers have not been established.

## Terminal investment: what survives a renderer change

Keep the accepted single rack/native/drain owner; typed dispatch; bounded queues, admission and protected outcomes; urgent cancellation; fair sample scheduling; strict MIDI stdout and diagnostic/UI separation; supervised cleanup and terminal-restoration obligations; independent capture/CSV; frozen image identity; and diagnostic correlation. These are behavioral contracts with value beyond one terminal library.

Expect adaptation of editor IPC and its snapshot payload: ScopeImage currently transports an ASCII body, not a renderer-neutral view model. Existing process separation may remain useful, but Ratatui ownership and command editing need an explicit design decision. Preserve the preference for Reedline; no replacement has been proposed or authorized.

Treat the fixed64×7 ASCII layout, multiline prompt composition and their presentation-specific assertions as replaceable. Do not resume hardening the unaccepted709-line text-grammar fitter or604-line screen observer merely because time was invested in them. Existing command/stream/cleanup tests can remain useful after moving and adapting their harness paths. Line count includes tests and is not itself a defect.

The frozen-resize failure in parked Slice11 has no established runtime cause. A fresh frozen render callback was missing, but editor-directed resize delivery from the test was not proven. Do not describe Reedline caching, a renderer defect, or terminal restoration as independently established.

## Public-facing contracts to make explicit

The existing facade already distinguishes consumer imports from module-author internals. Preserve that useful separation rather than blindly removing low-level exports.

1. Rack-consumer Rust API: facade operations, handles, commands/results, observations, capture and persistence.
2. Module-author/embedding Rust API: engine types, opt-in rack adapters and deliberate advanced ECS/RT hooks. Decide which portions are supported extension contracts and which remain provisional.
3. Persisted/user data: patch RON, seeded replay, notes and controller configuration. Rust visibility changes do not remove these compatibility obligations.
4. Application interface: CLI commands, REPL grammar, output streams and files. Its intended product status is not resolved by the current example target classification.
5. Private implementation: editor/trace child protocol, layout grammar, test-only hooks, process internals and test oracle. Do not turn these into supported APIs just to facilitate extraction.

No public exports, wire/schema fields, command semantics or dependencies were changed during this review. Intentionally diagnostic panics for module-author corruption of typed ECS ports are distinct from unvalidated public MIDI data and must not be removed indiscriminately.

## Concrete application-boundary proposal — not yet approved

A nonpublished workspace package such as `crates/oxurack-app` could own both existing rack-live and turing-machine-midi runners, their genuine shared playback/workbench runtime, private supervisor/editor/protocol modules and tests. This avoids moving the application into the public umbrella library or leaving cross-crate runtime path imports. It changes build/run instructions and package ownership; agree the product role first.

The73-line oracle is shared by runner tests and umbrella MIDI integration tests. Consolidate its checks under a clear test owner if coverage is retained, or explicitly choose shared dev-only support. Do not automatically add a support crate, duplicate it, or expose it as product API. The other small examples require individual review against Duncan's discussed-first/public-demonstration rule; their existence is not evidence that more examples should be added.

## Clean boundaries observed

- Oxurack keeps its Bevy App private; into_app deliberately consumes the facade and transfers ownership.
- Module-author internals are explicitly distinguished from facade consumer imports in the facade source.
- Standalone Clock/LFO/TM engines and opt-in rack adapters are intentional and useful boundaries.
- Playback/workbench have real traced callers and are not candidates for speculative dead-code deletion.
- RT-side queue handles remain crate-private while ECS-side command/event handles form the exposed transport contract.
- No new foreign-language example, library replacement, feature or public API was introduced by this assessment.

## Recommended order and open product discussion

First settle rack-live's intended role: prototype of the eventual standard application, developer workbench alongside another application, or another explicitly chosen arrangement. There is no standard oxurack binary today to compare it with.

Repair the three small public input/range contracts with failing-before/fixed-after regressions and explicit compatibility notes. Then extract application/test ownership against the agreed role, update the normal validation entrypoints, and document supported versus provisional APIs. Reconsider the parked Scope work only after that. This is a debt-cleanup recommendation, not a new feature roadmap, issued slice, or completed cleanup claim.

Remaining coverage is explicit: detailed function-level behavior of all engines, all operating-system backends, real MIDI hardware, release timing/performance and a full public API compatibility checker were not re-audited. Prior accepted evidence retains its original revision/date/limits. No new hardware/domain-fidelity claim is made.

## Operator decision: umbrella application — 2026-11-28

Duncan clarified that rack-live was an implementation choice, not his requested product. The intended application is an `oxurack` binary in the existing umbrella crate, and development should proceed on that basis. Iteration and evolution are an explicit operating premise. `make build` must build that executable and copy it from Cargo target output into repository `./bin/oxurack`. These decisions supersede the separate unpublished application-crate proposal above; the original assessment is retained as history.

The library and application now share a package by explicit choice. Private application modules and appropriately gated application dependencies should preserve the distinction between library consumer API and application internals. The exact no-argument startup and finite/headless entrypoint remain discussion points; no additional terminal renderer or parked Scope feature was accepted by this decision.
