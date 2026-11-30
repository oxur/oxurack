# Host-loop comparison — initial implementation assignment

## Authority, ownership and hard end

Duncan approves ONLY this next90-minute host/event-loop spike, same Autonomous CDC gpt-6.1-sol/high and reused CC gpt-6-luna/high, Rust guidelines and evolving maintainer guides. X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, branch codex/ratcn-foundation-spike, baseline fad769dc60571ae173156bc3ce5912792f5fc2bd. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning, branch planning. Guard absolute cwd/branch before writes; new source paths must be absent. No new worktree.

**Whole budget starts2026-11-30 03:58:00UTC, stop implementation/process collection05:13:00, HARD END05:28:00 including independent review/records.** All reading, builds, failures and preparation count. Stop early when supported or inconclusive. No budget reset, product Scope resumption, later spike, main/push/CI or real endpoint.

Root readiness-gates and dispatches this preserved prompt. CC then solely owns allowed package/index/builds and named slice execution records; root/CDC HOLD overlap until committed ALL release. Implementer writes canonical closing-report.md, RF-style row walk adapted to HL01–05, artifact inventory and Bubble-up to Arc17. CDC later independently reviews/reproduces, writes cdc-verification/retrospective and rolls up. No second attestation/report framework.

## Required intake, source shape and readback

Read this prompt, current arc/slice plans and ledgers in full; source AGENTS; entire handbook02 and05 under Arc07/Slice11 artifacts/terminal-ui-reading-2026-11-29. Read the actual five-file foundation and relevant prior close-set qualifiers; preserve its five unit tests and shared doctest. Reuse actual retained CF3.0.1 Autonomous/authoring07, Rust2.0 CLI06/testing/docs/ownership. Author refreshed PM README and CA01/07/13/29–32 fully; application threads/async are not required by those guides. Recover only missing applicable guide text, never silently accept clipping. A short factual readback states deadline, exact source paths, stdout/noneditor limits and real-host evidence required.

Consequential NEW source: locally cached bevy_ratatui-0.11.1 in /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f. Read Cargo.toml.orig; actual crossterm_context/{context,event,cleanup,error}.rs; ratatui_context.rs; ratatui_plugin.rs; context_trait.rs. It differs from the0.13 clone: setup Startup, input PreUpdate, default CtrlC Update, cleanup Last removes RatatuiContext, Drop restores with stderr error reporting. Context is fixed Terminal<CrosstermBackend<Stdout>>, not a generic writer substitution. No session Mutex was found in these selected0.11.1 paths; do not import the0.13 finding. ErrorPlugin installs global hooks. Do not copy examples' discarded Result or stale MessageWriter methods.

Read termlens0.11.11 actual builder/send/screen/wait_until_for/resize/wait_exit_for APIs and existing Oxurack tests/app_cli/ui.rs only as direct-API reference. Do NOT transplant its product helpers/hooks/process fixtures. Terminal.wait_exit_for returns success/code/signal; dropping Terminal is cleanup, not natural success. Its best-effort final-screen drain is not a process-tree/full-Termios guarantee. Retain accepted dev-only spawn-risk qualification; no dependency veto/research fork.

## Exact source allowlist and implementation

Only these eight X/research/terminal-ui/ratcn-foundation paths: Cargo.toml, Cargo.lock, README.md, src/lib.rs, src/main.rs, NEW src/host_fixture.rs, NEW src/bin/bevy_host.rs, NEW tests/host_smoke.rs. No root workspace/lock, source AGENTS, product or workbench clone writes. No Cargo builds from test bodies or binaries/target trees in Git. Existing target ignore remains applicable.

Retain published RatCN="=0.1.1"/Ratatui="=0.30.2". Add optional bevy="=0.18.1" defaults off with std, optional bevy_ratatui="=0.11.1" defaults off with std/crossterm, grouped under feature bevy-host. Native raw KeyMessage needs no keyboard translation/mouse feature. Add [[bin]] ratcn-bevy-host, src/bin/bevy_host.rs, required-features=["bevy-host"]. Default existing ratcn-foundation binary remains the standard host; disambiguate cargo run instructions. Add dev-only termlens="=0.11.11" and current assert_cmd/predicates for actual process checks; no new testing framework. Record actual resolved versions/features, including any transitive executor infrastructure, rather than claiming no threads solely from our code. If a small actual compile requirement changes this selected feature set, preserve/justify it; no broad dependency upgrade.

Share existing State/draw plus a tiny pure fixture in host_fixture.rs. Preserve State::default and all existing foundation expectations; a host-only initializer may set the held READ-ONLY literal `> patch tm_main.note -> `. Do not implement editing, paste, completion or history. Preserve t/Tab/q and both themes. BOTH hosts retain KeyEventKind::Press filtering before dispatching t/Tab/r/1/2/q; do not toggle again on release/repeat events or add a key protocol.

The fixture contract is literal. Before r: seq0/sample0/incomplete. First r starts ONCE; later r is a no-op, not restart. Elapsed is relative to that first start and supplied by the host, never redraw count:

| Relative elapsed ms | seq | sample | complete |
| --- | --- | --- | --- |
| 0,249 | 1 | 10 | false |
| 250,499 | 2 | 20 | false |
| 500 and later | 3 | 30 | true |

A late first poll (e.g.700ms) selects the latest due snapshot once; it does not replay earlier snapshots or advance because it was drawn. Completion is stable. Independent offset starts0: key1 SetOffset7, key2 AddOffset3; order1→2 yields10 and reverse2→1 yields7. Status exposes seq/sample/offset; sample is synthetic fixture data, not engine time or MIDI. Use bounded current/last-command metadata if needed, not unbounded history.

**Uncompiled conceptual shape; names are discretionary, actual API/rustdoc must compile:**

```text
start_once(): if not started, accept origin; otherwise no-op
advance(relative_ms): if idle, unchanged
  else choose latest due (0,1,10), (250,2,20), (500,3,30)
apply(SetOffset7): offset = 7
apply(AddOffset3): offset += 3
draw(model): borrow only; never advance source
```

A: retain standard ratatui::run terminal owner; finite Crossterm poll, fixture advancement and one composed draw. B: MinimalPlugins with ScheduleRunnerPlugin::run_loop, RatatuiPlugins, resource wrapper for the SAME model. Consume actual KeyMessage after PreUpdate; explicitly chain input→fixture update→ONE draw in Update. Disable unused Kitty/mouse/input forwarding through public plugin settings. q emits actual AppExit; let bridge's cleanup/Drop own restore. Do not call ratatui::run/init as a second owner in B. Keep fallible draw/system results observable; use selected API, not a generic host abstraction, custom event bus, channel, thread, supervisor or Tokio shell.

Both hosts own research stdout, with upfront IsTerminal guard before either library's initialization. Actual piped stdout control must reject nonzero with empty stdout/no escapes. This proves deliberate safe rejection, NOT that either fixed-stdout library inherently supports Oxurack's reserved MIDI channel. No forced-init flag, custom stderr backend/session owner or child-process workaround. Product writer/world/process placement remains unresolved. No real rack, device, Scope, plot, REPL or performance SLO.

## Discriminating proof and gates

Preserve five existing foundation checks/doctest. Add one NEW compiling/running doctest on the actual shared fixture API demonstrating start, supplied-time final state and ordered offset commands; the old draw doctest alone does not validate the new tutorial. Add literal pure fixture tests for idle/start, supplied elapsed boundaries and stable completion, command FIFO/noncommuting value, held text/theme/view unchanged by snapshots. Use existing Buffer/TestBackend for labels/updated fixture state and same-backend resize; no new parser/screen model. Do not compare the implementation with itself for expected fixture data.

Gate the combined live test on bevy-host so the default gate does not duplicate a standard-host live flow. ONE parameterized direct termlens test must launch each ACTUAL compiled executable (Cargo CARGO_BIN_EXE or stock cargo_bin APIs),244×62 with explicit TERM and finite normal library timeout. Observe ready/held text; send r, then without another key wait for stable complete/seq3 and preserved held text. Send fixed commands1/2 and verify seq/value, t and Tab with current changed theme/view indicators, resize120×30 and verify current command/fixture/view, then q and actual natural exit0. Use screen predicates jointly/freshly, not stale full history, sleeps, arbitrary cursor assumptions or transient first snapshots. Log actual binary/PID and useful screen/error before fallible waits; use library diagnostics, no new collector/guard facade. If unavailable within cap, preserve failed evidence and leave HL03 OPEN/partial; model tests cannot settle live hosts.

Stock assert_cmd tests invoke BOTH binaries with stdout piped and expect concise nonTTY failure/0stdout/no escape output. Keep this separate from live proof. Run tests through the authorized HOST route (every process/termlens gate); Git writes HOST too. No restricted retry loop. Record underlying failures honestly; ordinary compile/style corrections inside this scope are allowed, material scope blockers return to root.

After final fmt/freeze: package cargo fmt --all -- --check; cargo check --locked --all-targets default and --features bevy-host; cargo clippy --locked --all-targets --all-features -- -D warnings; cargo test --locked default and --features bevy-host; cargo test --locked --all-features --doc. Resolve lock first; use feature-rich exact compiled binaries, never a stale hardcoded target path. No Oxurack workspace campaign. Required live comparison must include each host once meaningfully; don't repeat unchanged runs just for counts. Retain attempts separately and raw output from outset; do not overwrite an initial failure or whitespace-check raw screens/logs.

## Durable result and handback

Evolve README into the next low-level maintainer howto: exact setup/features/run/test commands, shared model versus host adapters, actual schedules/writer/input/quit/restore APIs, compiled code example, extension points, dependency/thread/process/global-hook costs and recommended boundary. Separate source facts, model proof, actual screen proof and still-unresolved production claims. Async not needed for THIS finite fixture is not a universal production conclusion. No next-spike recommendation constitutes approval.

CC may write only this slice's closing-report.md and finite source/text receipts under artifacts/cc-initial in W. Prefer one append-only execution log plus meaningful complete failure/smoke outputs; do not create routine per-command status/stdout file pairs merely for ceremony. Preserve wrong attempts/source/toolchain/commands/status/screens with distinct attempt labels; never overwrite them. No build binaries or another support platform. Never read/traverse/mutate unknown examples/rack_live/__pycache__ or forbidden project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28; use tracked/owned scoped status. Commit exact eight source paths separately from named W evidence, report exact refs/dirty state and release ALL for CDC review before the cutoff. Do not write CDC verification or change issued prompt/ledgers/project pointers. No later research or product work after handback.
