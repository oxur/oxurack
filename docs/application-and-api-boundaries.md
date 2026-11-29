# Application and API boundaries

`oxurack` is an umbrella Rust package with a public library and the optional
terminal application. The `Oxurack` type and the curated re-exports in
`oxurack::` form the consumer-facing rack API. Library callers can install
module implementations, load patches, control simulation, use typed handles,
read observations, and capture Scope records through those documented types.
The optional `graph` feature controls the graph-view integration independently
of the application feature.

The `app` feature enables the `oxurack` binary. With no subcommand it starts the
paused live terminal session; `oxurack run` performs a finite seeded run. The
CLI, terminal/editor process protocol, controller ingress, and test fixtures
under `crates/oxurack/src/app` are private implementation details. Consumers
should invoke the binary or use the public library instead of importing app
modules. The binary is built by `make build` and copied to `./bin/oxurack`.

Advanced integrations can consume `Oxurack::into_app` to take ownership of the
underlying Bevy `App` and access its `World`. This transfers responsibility for
preserving the shared `SimulationRunning` state and named `TickPhase`
membership; pending facade commands and their results must be processed before
the transfer. The optional `graph` feature re-exports `oxurack_graph` from the
umbrella crate.

The RT bridge classifies malformed queued MIDI as
`RtErrorCode::InvalidMidiMessage` and converts it to the additive
`RtWarningCode::InvalidMidiMessage` variant in `oxurack-core`. Downstream
exhaustive matches on `RtWarningCode` must handle the new variant; use a
fallback arm if future variants should be accepted without a source change.

Module authors implement `oxurack::Module`, an alias for
`oxurack_core::OxurackModule`. The umbrella re-exports `ModuleSpawnContext` for
context-aware `spawn_with_context` implementations. Other module hooks include
`register_systems`, `parameter_setters`, `parameter_getters`, and `on_remove`.
Direct `oxurack_core::ModuleRegistry` and `ParameterRegistry` access and the ECS
spawn helpers remain supported advanced extension points; they are not ordinary
rack-consumer operations. Standalone module engines and their optional rack
adapters remain supported. The umbrella does not re-export every internal core
type or hook. The application's private test helpers likewise do not create a
public API or a second test framework; integration coverage lives in the Rust
tests under `crates/oxurack/tests`.

Patch and user-configuration RON files, finite MIDI trace rows, and Scope CSV
are persisted or exported consumer data. Their documented fields and CLI
contracts are the supported boundary; implementation-only process frames,
temporary paths, diagnostics hooks, and test environment variables are not.
Scope reports describe retained records and requested terminal panels. They do
not promise a particular terminal cell layout, viewport size, completed paint,
or human-visible rendering.
