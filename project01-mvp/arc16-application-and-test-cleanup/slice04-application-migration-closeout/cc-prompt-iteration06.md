# Slice04 iteration06 — approved collision-safe private IPC allocation

Duncan explicitly approved the concrete FileExists repair (“agreed—go for it!”). This is implementation and local independent review, not another inquiry or extension/reset of original5/5/prior follow-ups. Scope stays paused. Same selected CDC gpt-6.1-sol/high designs/reviews; root dispatches the distinct CC gpt-6-luna/high after this planning handoff. Predecessor is cc-prompt-iteration05.md, whose bounded startup repair5590507 remains accepted with failed full-profile gates. Current assignment is THIS file; do not rewrite issued predecessors.

X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, branch codex/terminal-tech-debt-cleanup, source5590507cd0b9cfc83086e1b217b6baf21143fa22. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning. After root dispatch, CC solely owns X/index and only this slice's cc-iteration06-report.md plus new artifacts/cc-iteration06 in W; root/CDC HOLD overlapping writes/builds until committed release. Root owns dispatch and later review coordination. Endpoint: local independently reviewed allocator repair; no main/merge/push/remoteCI/native endpoint, Scope feature, protocol/timing/ownership redesign, new harness or old-directory scavenging/deletion. Protected README SHA ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f, unknown examples/rack_live/__pycache__, forbidden project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28 and parked Scope41ec357 are never inputs/cleanup/staging targets.

## Required reading and intake

Read in this order, in complete bounded chunks; recover clipped required text before dependent edits. Record actual loaded extents and source identity in the existing report, then give a concise source-cited contract readback before edits. Coherent intake proceeds under existing authority, without another permission question. Retain actual completed unchanged readings in this same context; another context's summary is not a reading receipt.

1. Required-full: this prompt; current slice-plan.md and ledger.md; artifacts/file-exists-investigation-2026-11-29.md and its38-line .log (implementation design/evidence, with historical limits). Required-section: W/AGENTS.md current iteration06 authority; Arc16 arc-plan.md current approved allocator section and current inquiry result; Arc16 ledger.md CI01/F1/F2/G1/G2 and new allocator rows. Earlier project/history/closing reports are reference-only.
2. Governing installed inputs K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills: collaboration-framework/SKILL.md3.0.1; project-management/guides/README.md first, 02-canonical-planning-worktree.md302–333 and03-planning-top-down.md202–256; collaboration-framework/knowledge/engineering-methods/guides/07-implementation-prompt-authoring.md full1–524 and01-engineering-methodology.md Autonomous326–550. Rust-guidelines/SKILL.md2.0.0; guides/14-cli-tools/06-testing.md FULL1–564; 03-error-handling.md EH-01(6–44),EH-08(287–328),EH-12(444–493); 11-anti-patterns.md AP-33(1036–1077),AP-36(1136–1168),AP-59(1744–1775). Current completed intake may be retained with explicit references; fresh/missing context loads these before its dependent work. Testing discipline/validation-gates already loaded remain binding, including meaningful populations and failed-check retention.
3. Required-source at5590507: crates/oxurack/Cargo.toml full; Cargo.lock existing oxurack/tempfile/getrandom dependency entries and actual proposed lock diff (not full lockfile prose); trace.rs Unix imports/constants65–95, ProcessTrace owner/spawn300–405, cleanup565–606/751–763, allocator812–845 and existing test setup991–1075; supervisor.rs imports/constants1–65, allocator/cleanup1293–1335 and existing private_directory_uses_short_owned_unique_name test1503–1514 (recheck symbol after drift); tests/app_cli.rs OwnedIpcDir4146–4156 and FOUR complete fixture allocation blocks around5027/5411/5878/6239, including their existing child/cleanup guards. Query ONLY these five source files for NEXT_DIRECTORY/AtomicU64/Ordering and oxurack-ui-/oxurack-trace-; inspect complete results so no obsolete production counter remains or unrelated test counter is removed.
4. Required-versioned API: installed tempfile3.27.0 src/lib.rs Builder::permissions/tempdir_in, src/dir/mod.rs418–438 keep semantics, src/dir/imp/unix.rs create, src/util.rs22–80 collision handling. Location is /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tempfile-3.27.0. Official reference https://docs.rs/tempfile/3.27.0/tempfile/struct.Builder.html . Read Makefile actual check/test/test-app/build routes before their use. No new library comparison or research.

Readback must connect explicit0700/short path/stock exclusive creation to legacy collision proof, .keep() to existing actual-reap-before-owned-removal, optional app feature to no-app consumers, and unexpected-failure checkpoint to preserved evidence rather than a retry campaign. The history incident is strongly supported; maximum-line and original hosted causes remain qualified.

## Exact allowed source files

Only existing absolute paths under X:

- Cargo.lock
- crates/oxurack/Cargo.toml
- crates/oxurack/src/app/live/trace.rs
- crates/oxurack/src/app/live/supervisor.rs
- crates/oxurack/tests/app_cli.rs

No cli.rs or sixth path is needed: use existing private Rust allocator checks and the already recorded one-off real-binary same-PID recipe, not a new integration-fixture framework. Before writes/Cargo/Git verify absolute cwd, branch, source and protected README. New evidence paths must be absent/exclusively created. Git writes and ALL app/IPC tests/smokes use the authorized HOST require_escalated route; no predictable restricted-mode probe. Preserve actual tool mode and any denied/not-started attempt separately.

## Resolved implementation

Binding: replace exactly the two production PID/counter allocators with stock tempfile::Builder directory creation under /tmp, explicit0700 and role prefix oxurack-trace-/oxurack-ui-. Use stock suffix length and bounded collision retries, not a new RNG/counter/retry loop. Keep the existing70-byte directory-path guard BEFORE keep(), while TempDir still owns allocation-failure cleanup. Return directory.keep() as the existing PathBuf; preserve existing actual child reap before owned socket/directory removal, all startup cleanup/error paths and retained-path behavior when reap is unconfirmed. Do not store a TempDir in ProcessTrace/ChildSupervisor or alter their Drop/lifecycle policy. Never reuse, inspect contents of, chmod or delete a pre-existing candidate directory.

Representative shape (verified API, not compiled drop-in patch):

```rust
let directory = tempfile::Builder::new()
    .prefix("oxurack-trace-") // supervisor uses oxurack-ui-
    .permissions(std::fs::Permissions::from_mode(0o700))
    .tempdir_in("/tmp")?;
// existing path-length failure while directory still owns its cleanup
Ok(directory.keep())
```

Remove the two obsolete NEXT_DIRECTORY statics and their now-unused AtomicU64/Ordering/DirBuilderExt imports, replacing permission imports as needed. Do not remove tests/app_cli.rs NEXT_TEMP uses elsewhere. Add concise trace/editor allocation operation and /tmp path context using existing error surfaces; preserve original error kind/details where the io::Result surface permits, rather than swallowing, panicking or claiming every allocation failure is a collision. No new error/logging framework or broad error conversion is needed.

Cargo: add tempfile = { version = "=3.27.0", optional = true } in the existing cfg(unix) dependencies and dep:tempfile in app. Its current transitive test presence is not normal runtime dependency authority. Update only the consequent lock/feature closure (stock crate defaults); no broad cargo update or unrelated upgrades. Review complete manifest/lock diff. Ordinary no-app library consumers must not gain the dependency.

Four specialized direct-worker fixture blocks: use the same stock Builder/0700/short/tmp creation, then immediately transfer keep() into existing OwnedIpcDir; obtain directory_path from that existing owner. Preserve all current listener/child guard ordering, commands, assertions and teardown. No new fixture owner, helper process, public accessor or harness. Existing tests exercise these changed sites.

Applied guidance: EH-01/EH-08 require recoverable allocation errors/propagation; EH-12 adds operation/path context. AP-33 forbids turning errors into success; AP-36 supports the EXISTING resource owner, not a new lifecycle layer. CLI-34/37 favor the actual binary and discriminating exit/error evidence; CLI-38 supports standard temporary fixtures. Stock tempfile source supplies safe exclusive randomized creation, explicit permissions and deliberate ownership transfer. Keep application-specific cleanup semantics instead of applying automatic RAII deletion before verified reap.

## Discriminating regression and preservation

BEFORE changing production, verify/hash the existing default compiled binary and run ONE occupied-legacy same-PID condition using the inquiry .log's fixed shell exec recipe, fresh isolated HOME/XDG and true /dev/null. Extend that small recipe to create BOTH legacy /tmp/oxurack-trace-$$-1 and /tmp/oxurack-ui-$$-1 with distinct sentinels and record each successfully created path immediately. mkdir must be exclusive; if a path already exists, preserve it and report a setup failure, never remove it or pretend the application ran. No source script/new runner file is required; ordinary tool command/redirection suffices. Expected old red: application exit1, empty stdout and FileExists at the first trace allocation; sentinels unchanged. Keep raw argv/status/streams/binary hash/path receipts. This is not a frequency experiment and needs no repeated sampling.

After implementation/format, build the current default actual binary, freeze/hash it and run that SAME occupied-legacy condition ONCE. Expected green: natural exit0, empty MIDI stdout, BOTH legacy sentinels unchanged, normal owned helper cleanup. Inspect/clean only the exact paths this run itself created, after actual completion; preserve all historical directories. Record original probe failures honestly. Trace-first red does not independently reproduce editor-specific collision; source review plus both-legacy-entry green and existing editor lifecycle fixtures cover integration without a new forced-randomness hook.

Permanent Rust coverage: retain/adapt supervisor's existing short-owned-unique0700 allocator test; add a similarly small private trace allocator test if absent. Check two independent live allocations are distinct, prefix/root/path length and0700, then explicit owned cleanup. Do not assert random exact names or test the library's RNG/collision algorithm. These unit invariants complement, rather than replace, the real-binary red/green. Preserve both ordinary EOF arms, all default pressure tests, exact graph-off eight-name exclusions, strict MIDI stdout, saved data/seeded music, credits/ACK/cancel/reap/termios and runtime500ms. No renderer/viewport feature.

## Final-state gates, failure checkpoint and return

After fmt and complete five-file diff review, freeze final source/lock bytes before final gates. Run the relevant private allocator Rust tests and the two previously failed cases once in their actual modes: graph-off history-open test, default maximum-line pipe test. Then run existing `make check` once (its workspace all-feature/all-target and doctest routes remain required) and `make test-app` once, preserving both active EOF inputs and full default pressure coverage. Targeted checks establish the repair; a completed broad matrix is recorded by actual full result blocks/names, never source regex counts or zero-test filters.

Dependency/feature checks: record cargo tree --locked -p oxurack --edges normal in default no-app and --no-default-features modes, and the app normal inverse tree for tempfile. Inspect complete outputs: no-app normal consumer graphs exclude tempfile; Unix app activates the pinned direct dependency. Check both no-app library modes with cargo check --locked -p oxurack --lib (with/without --no-default-features). Run strict workspace Clippy, workspace fmt, strict workspace all-feature no-dependency docs and authored-five-file whitespace (Make check overlap need not repeat a successful identical final-state gate). Retain unaffected prior musical/source evidence with explicit applicability; no historical comparison campaign.

After all feature-changing test builds, fresh make build -> immediate cmp target/debug/oxurack bin/oxurack -> actual git check-ignore bin/oxurack -> ONE isolated copied true-Null natural-exit0/empty-stdout smoke. This order avoids stale feature-artifact comparisons. No binary payloads in Git.

Unexpected runtime failure: preserve raw/status/first error and owned cleanup facts, SURFACE it to root/CDC before any retry, new diagnosis or broader fix. Pause additional runtime pending that checkpoint; unaffected read-only checks, pure fmt/lint/docs and evidence recording may finish within scope. This is not a blanket prohibition on all later commands or commits. Expected pre-repair red and ordinary new compile/style fixes are distinct. No automatic repetition, timeout/ignore/serialization changes or hidden waiver. Any automatic approval rejection is reported exactly; no alternative route/workaround.

Commit ONLY the five explicit source paths, then only named W report/artifacts separately. Return source/W refs, actual readback/extents, complete diff/lock scope, red/green inputs and limits, actual gate populations/failures/unrun checks, protected README/index facts and explicit ALL release. CC completion is proposed-done; independent source/evidence review and affected reproduction remain required. Original CI causes, prior failures and five-pass allowance are not retroactively reset or erased. No push or Scope successor work.
