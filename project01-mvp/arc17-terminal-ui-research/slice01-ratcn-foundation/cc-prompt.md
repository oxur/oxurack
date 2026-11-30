# RatCN foundation — initial implementation assignment

## Binding authority and deadline

Duncan approved ONLY this 45-minute spike in the usual Autonomous two-contributor mode with Rust guidance. CDC gpt-6.1-sol/high authors/reviews; root dispatches reused CC gpt-6-luna/high after this committed release. Baseline f1681f49e3e3174d04fbc7f2e39b5cdc7e2611d7; X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, branch codex/ratcn-foundation-spike. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning, branch planning. Guard actual absolute path/branch and package absence before writing. No new worktree.

**Whole window 2026-11-30 03:26:02–04:11:02 UTC. Stop implementation/collection by04:02:02.** Reading, builds, corrections and independent review share this cap. Stop early once useful. Return a useful result or honest blocker; never extend or open later work to complete an ideal specimen.

## Required readback

Read current arc-plan/ledger and slice-plan/ledger in full; handbook guides01 and05 in Arc07 Slice11 artifacts/terminal-ui-reading-2026-11-29 in full (including review corrections). Reuse actual retained CF3.0.1 Autonomous/authoring07, Rust2.0 CLI-testing06/documentation/ownership and testing guidance; recover only missing applicable extents. Do not treat sketches as compiled or missing trait imports as API incompatibility. Before edits, briefly acknowledge deadline, five-file source allowlist, no product/MIDI integration and concrete tests. No full historical packet reread.

## Concrete implementation

Create ONLY research/terminal-ui/ratcn-foundation/{Cargo.toml,Cargo.lock,README.md,src/lib.rs,src/main.rs} under X, after confirming absent. Set package publish=false and a literal empty [workspace] so this is a standalone Cargo package, not root member. Pin published ratcn="=0.1.1" and ratatui="=0.30.2"; choose only features the small host uses, preserve actual compatible resolution in this package's lockfile. No root manifest/lock changes, path dependency on read-only clones, build scripts or extra targets. Additional optional dev-only termlens0.11.11 is allowed only for the single practical smoke; no dependency shopping.

Keep State small: ThemeChoice::{Catppuccin,Nord}, View::{Scope,Logs}, and a retained read-only command string. Pure update handles ToggleTheme, ToggleView and Quit (or equivalently small direct methods). t toggles preset; Tab switches Scope/Logs; q exits. Neither update reinitializes the command. This is expressly a placeholder, not text editing/history/completion or command execution.

Use Theme::catppuccin()/nord(), shared semantic foreground/background/surface/border/primary roles, a RatCN paint-only ButtonWidget and ordinary Paragraph/Block widgets. One draw allocates Scope-or-Logs, status/help and bottom command region. Guide01's normal layout (Min(3),Length(3),Length(3)) gives command top at y59 on244×62 and y27 on120×30. Tiny windows use an explicit concise fallback; do not index invalid cells or pretend three panes fit. No real plots/Scope acquisition; use literal descriptive placeholder content. Theme fields and ButtonWidget::new/themed/focused are real inspected APIs; painting a button does not make it interactive.

Use Ratatui's version-correct standard run/init/restore lifecycle helpers and one simple input loop. This standalone research executable owns **its stdout terminal**; that is NOT product UI/MIDI separation. Reject unsuitable nonTTY before emitting controls if straightforward with std::io::IsTerminal. Do not write a bespoke session guard, reader thread, async shell, supervisor or harness to demonstrate theming. Use a minimal research-only library surface so the executable and tests share actual draw/update code; do not export anything from oxurack's public library. If you need a host API detail, inspect its actual selected public docs/source, not a copied mismatched-version snippet.

## Discriminating tests and commands

Use ordinary inline Rust tests in src/lib.rs, exact expected values and established Buffer/TestBackend:
- Both theme toggles and view switches leave literal held command unchanged; quitting is an actual transition/result.
- One widget Buffer test checks intended symbol AND semantic color, and a changed preset has its independently chosen expected color/style.
- Composed244×62 and120×30 screens retain Scope/Logs label, help and bottom command. With the guide layout, literal Command-title/input positions are (1,59)/(1,60) and (1,27)/(1,28); verify intentional design rather than bless generated output.
- Resize the SAME TestBackend from244×62 to120×30 and redraw; command survives and obsolete areas do not masquerade as active panes. Include a tiny/zero-size-safe render without panicking and truthful fallback where cells exist.
- TestBackend errors are Infallible in the inspected core: use correct Result/trait imports. Import Widget when calling render directly. No new screen model/snapshot framework.

README teaches exact package cwd, cargo run, keys and normal/tiny behavior; identify versions, source references, compiled versus actually interactive proof, no product/REPL/MIDI claim and next open questions. Include one small compiling rustdoc example against the actual draw/state API (TestBackend is appropriate), making guide01's uncompiled shape an executable fragment without duplicating implementation.

Run from the absolute standalone package directory: cargo fmt --all -- --check; cargo check --locked --all-targets; cargo clippy --locked --all-targets -- -D warnings; cargo test --locked; cargo test --locked --doc. Generate its lockfile before --locked gates. Freeze after final fmt, preserve failures and actual nonzero test names/counts. These are package gates, NOT the Oxurack workspace. If practical before collection cutoff, one existing termlens direct flow starts actual executable244×62, observes initial preset/view/command, sends t/Tab, resizes once and q, observes exit; keep it a small test/one-off standard-library consumer rather than a new harness. Optional smoke omission is explicit; never claim terminal interaction from Buffer tests.

## Boundaries, ownership and handback

No product/README/root Cargo, reference-clone, other examples or old source changes; no REPL/PTTY/Bevy/async/device/audio/MIDI/real Scope/plot/persistence/theme editor or global upgrade. No main/push/CI, new research question, parked41ec357 merge or acceptance/budget reset. Unknown old examples/rack_live/__pycache__ and forbidden project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28 are never inputs/traversed/staged/cleaned.

CC solely owns the five package paths/index/builds and this slice's cc-report.md plus finite artifacts/cc-initial source/text receipts after dispatch. Root/CDC HOLD overlap until exact immutable release. No binaries/target trees in W/Git. Use existing ignored target conventions or package-local /target/ exclusion without editing unrelated files; root may authorize one package .gitignore if necessary before it is added. Git writes/actual terminal tests use authorized HOST route. Preserve source/toolchain/commands/status and errors from outset; no per-command evidence machinery. No uncontrolled sleeps or hidden workers.

Commit exact source paths separately from named W report/artifacts; report actual refs/dirty state and release ALL promptly for CDC's independent affected review within the same cap. Unexpected material scope/behavior blocker is surfaced, not repaired broadly. CDC writes independent verification, closing report and retrospective; root gates arc-level findings. No later spike starts from this assignment.
