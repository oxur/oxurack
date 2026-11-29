# Testing discussion and bounded termlens assessment

**Status: IN PROGRESS — 2026-11-29, America/Chicago.** This is a working discussion and assessment record, not a final decision, completed experiment, acceptance, or authorization to resume maintenance. Append observations and qualified conclusions; do not silently promote proposals to decisions.

## Recorded findings and current boundary

The diagnosis-only CDC audit, CC self-audit, and separate Rust-guide documentation report were committed in planning `3d8db74cb18bac6c72f8be173d88248e904dc21f`. The testing architecture supplement was committed separately as `dcbedd28169ef27d1b37a8209bac0527315b7414`.

- [Independent audit](cdc-rust-testing-audit.md): one High and three Medium findings, including terminal capture errors escaping test failure, unchecked process queries, capture-lock/file-I/O coupling, and duplicated support infrastructure.
- [CC self-audit](cc-rust-testing-self-audit.md): additional wait-error, unwind-receipt, conversion, FFI-comment and parser-test observations. Self-review is not independent acceptance.
- [Architecture supplement](cdc-integration-testing-architecture-supplement.md): use established tools for ordinary CLI assertions and fixtures; retain only justified terminal/process support and domain oracles. The project already uses Cargo/libtest; the custom subprocess/PTY support layer is the issue.
- [Guide-gap report](01-doc-fix-supervised-cli-integration-testing.md): local draft for Duncan's separate conversation. Existing assert_cmd guidance was present; our overly broad std/nix assignment and incomplete initial intake are separate responsibilities.

These records remain findings/recommendations, not completed repairs. The source freeze is `fe5916157e582b4d22ef1063ffe78a8ba3c83608` in `.worktrees/codex-arc15-interactive-runtime-foundations`. Application implementation, Scope presentation, final maintenance gates, merge/push and hosted CI remain paused. Existing ledgers and unfinished coverage remain unchanged.

## Discussion and Operator direction

Duncan emphasized that correct, idiomatic integration testing matters in addition to finding bugs: use established libraries and their correct APIs rather than inventing another harness. He then asked whether Ratatui's testing infrastructure could help before adopting Ratatui rendering.

The discussion distinguished three options:

| Option | Verified documentation fact | Provisional applicability |
| --- | --- | --- |
| Ratatui TestBackend / Buffer | Tests Ratatui rendering in memory, including fixed geometry and cell/cursor assertions; individual widget tests can target Buffer directly. | Useful when the real renderer uses those APIs. It does not interpret the current application's arbitrary terminal byte stream. Do not add a test-only imitation renderer and mistake it for product coverage. |
| insta | General snapshot tooling; Ratatui documents TestBackend snapshots. | May help stable human-facing output now and rendered screens later. Exact MIDI/CSV and semantic assertions still need their own oracles. No adoption approved. |
| termlens | Separate project referenced by Ratatui's whole-application testing recipe; launches a binary in a PTY and interprets output into a screen grid. | Candidate for testing the current renderer without migrating it. Separate MIDI stdout, owned descendants, cleanup and observation boundaries require assessment. No whole-suite suitability established. |

Primary documentation inspected: [TestBackend](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html), [Ratatui testing recipe](https://ratatui.rs/recipes/testing/snapshots/), [termlens](https://docs.rs/termlens/latest/termlens/), [TerminalBuilder](https://docs.rs/termlens/latest/termlens/struct.TerminalBuilder.html). Latest-version pages changed between lookups; the executable assessment must pin and record the version actually resolved rather than infer it from a prior page.

Duncan's 2026-11-29 authorization: “Let's do that bounded termlens assessment against one existing interactive scenario, including MIDI stdout and process cleanup. Keep the rest of implementation paused for now”. He separately requested that these discussions be recorded as in-progress, not definitive, complete or final.

## Bounded assessment protocol — not yet executed

**Question / decision:** Can termlens replace commodity screen/PTY support for one existing public interactive flow while preserving separate strict MIDI stdout and observable process cleanup? The result informs a later repair decision; it does not approve a framework migration or general replacement.

**Constants:** frozen actual Oxurack source/binary provenance, existing seeded fixture and public commands, endpoint-free output, fixed initial geometry, command-local temporary configuration. No product source or dependency/lockfile changes, Python, example additions, native MIDI endpoint, Scope fix, merge or push.

**Task:** select one already-present interactive play/status/stop/quit scenario; record the exact existing test/fixture and stimulus before execution. Run a small standalone Rust Cargo assessment outside the product tree, with a pinned termlens version and owned temporary resources. Use documented APIs. If independent stdout requires launch adaptation, disclose the exact minimal adaptation and how it changes topology; do not build another generalized supervisor or claim a redirected file proves pipe-backpressure behavior.

**Measures:** real rendered-screen state after input; strict MIDI-only stdout and expected fixture/command relationship; normal product exit; known editor/trace child identities and their absence after exit; distinguish forced cleanup from natural success. Record unsupported properties and failed attempts. Retain the raw screen/MIDI/process observations and exact commands/versions with the assessment source.

**Controls:** ensure an intentionally wrong screen/MIDI expectation is rejected where practical. An observed prompt alone does not prove a fresh completed response. File capture, if used, is a disclosed limitation, not proof of nondraining-pipe behaviour. Screen-grid observations do not prove physical terminal fidelity or full parent-live Termios restoration.

**Stop:** one scenario only; stop when the decision is supported or after 20 minutes of executable assessment, including focused troubleshooting. No broad library comparison, product repairs, extra scenario campaign or silent extension. If blocked, report the concrete boundary and preserve partial results.

**Current observations:** source HEAD rechecked at the frozen revision; an existing `target/debug/oxurack` is present. Binary freshness/provenance, resolved termlens version and executable results are pending. No termlens trial has run as of this initial entry.

**Disposition:** OPEN / IN PROGRESS. Suitability and integration plan remain undecided. Continue only the authorized assessment; all other implementation remains on HOLD.

## Bounded trial return — 2026-11-29

The authorized single-scenario trial is now complete; the broader discussion and tool-selection decision remain **IN PROGRESS / UNDECIDED**. See the [qualified assessment and retained Rust package](termlens-assessment/README.md), including failed attempts and independent CDC review. Pinned termlens 0.11.11 handled a reduced existing play/status/pause/quit dialogue at 244x62 with independent file-backed stdout. Final run: 1 passed/0 failed in 2.27s, eight strict MIDI rows including cleanup, wrong-screen/MIDI controls, and exact product/two direct worker PID and IPC path cleanup checks.

This establishes narrow feasibility only. File output is not pipe-backpressure proof; full_text includes scrollback, not viewport-fit proof; complete tail, all descendants, foreground-host topology and Termios remain unverified. Failed-test Drop left two owned IPC directories which were recorded and manually removed after the recorded PIDs were absent. The spike's unbounded ps/reference subprocess calls and library spawn-safety caveat also preclude adoption-ready claims. No product source/dependency or acceptance changes. Do not restart the rest of implementation on the strength of this result.

## Cleanup proposal for Operator review — 2026-11-29

Duncan requested turning the findings and assessment into a concrete library-first cleanup plan, explicitly for review before implementation and with Scope paused. The [maintenance-plan proposal](maintenance-plan.md) now supplies that reviewable sequence and the [ledger](ledger.md) maps every audit finding without closing any. Proposed choices are assert_cmd/predicates/assert_fs for ordinary tests, removal of replaced custom machinery, and a reduced existing Unix fixture only for concrete ownership/capture/pressure obligations. Termlens adoption remains held by the inspected spawn-safety and stdio/topology boundaries; the successful trial is not silently promoted to adoption. No new research, source change, CC assignment, acceptance or delivery action is authorized by this planning entry.

## Operator-approved follow-up assessment — 2026-11-29

Duncan challenged proceeding with custom terminal-support cleanup before sufficiently evaluating termlens, since the dependency choice affects what support we need. Root acknowledged the premature sequencing. Duncan explicitly approved a **45-minute termlens assessment** covering spawn safety, stdout separation, lifecycle coverage and net simplification. Findings/recommendation must be recorded **before** revising the cleanup plan, and implementation/Scope remain paused until review. The [follow-up protocol and live record](termlens-assessment/followup-assessment.md) records the 07:02:10–07:47:10 UTC limit. This authorization supersedes the earlier no-further-inquiry boundary only for this assessment; it does not approve cleanup execution, dependency adoption or a plan revision now.

## Follow-up findings returned for review — 2026-11-29

The [follow-up assessment](termlens-assessment/followup-assessment.md) now records four focused controls, the released and pinned-upstream source review, a concrete replacement/retention matrix and the recommendation. **Broader adoption and cleanup decisions still await Duncan's review.** Real independent FIFO stdout, MIDI-only pressure and post-exit terminal-state comparisons proved feasible with small external glue, materially improving the first trial's capability picture. The library's own threads start before its allocating Unix pre_exec; no supported safe alternate spawn/attach path or upstream resolution was identified. Recommend deferring the assessed 0.11.11 orchestrator until that contract issue has a supported resolution, while retaining termlens as a strong conditional candidate. No deadlock was reproduced and no blanket rejection of its approach is claimed.

The four controls met their stated assertions; emergency Drop still left IPC directories for explicitly recorded manual cleanup and is not natural product shutdown. The original before-exit/foreground-host and unread-terminal contracts remain unproved by termlens. The cleanup proposal, ledger, project plan and status were left unchanged; no implementation, source/dependency adoption, external report, Scope or delivery action follows automatically.

## Practical decision reassessment — 2026-11-29

Duncan challenged treating a general technical rule as an adoption veto without weighing our actual use, likely consequences, unknown frequency, community practice and the known cost/defects of our custom alternative. The [reassessment](termlens-assessment/practical-risk-reassessment.md) changes the recommendation for review: use termlens as a dev-only default for ordinary screen/dialogue tests, track the source concern as a nonblocking operational risk, and retain only necessary specialized support. No probability estimate or proven safety is claimed. A possible test-launch hang is distinct from a listener-facing MIDI failure; CI timeout is containment and does not guarantee local spawn completion/cleanup. CDC reviewed and challenged this risk comparison. Historical findings remain, no extra experiment was performed, and all implementation/Scope work and cleanup-plan revision remain paused for Duncan's review.
