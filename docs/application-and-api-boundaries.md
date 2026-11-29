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

Module authors may depend directly on `oxurack-core` for lower-level Bevy/ECS
extension points that are intentionally outside the curated `oxurack::`
facade. The umbrella crate does not re-export every internal core type. The
application's private test helpers likewise do not create a public API or a
second test framework; integration coverage lives in the Rust tests under
`crates/oxurack/tests`.

Patch and user-configuration RON files, finite MIDI trace rows, and Scope CSV
are persisted or exported consumer data. Their documented fields and CLI
contracts are the supported boundary; implementation-only process frames,
temporary paths, diagnostics hooks, and test environment variables are not.
Scope reports describe retained records and requested terminal panels. They do
not promise a particular terminal cell layout, viewport size, completed paint,
or human-visible rendering.
