# Practical risk reassessment — recommendation for Duncan's review

2026-11-29, America/Chicago. **Discussion/recommendation only. Implementation, Scope and delivery remain on HOLD.** No new experiment or source/dependency change was performed; the cleanup proposal has not been revised.

## Why the decision is being reconsidered

Duncan identified a broader pattern: an assistant-authored technical judgment becomes an absolute requirement, established library approaches are rejected, and disproportionate custom infrastructure follows. He asked whether the post-fork concern materially affects Oxurack's actual use and whether its probability/consequences justify our response. This reassessment interprets the existing source findings and trials with that cost/benefit question; it does not retract inconvenient evidence or commission another test campaign.

The post-fork rule has a sound basis in Rust/POSIX. The unsupported step was turning that general rule and a source-level concern into an automatic upstream-fix prerequisite for using a third-party **development-only** terminal-testing library. The original first-party implementation instruction did not establish that every transitive dependency required exhaustive safety certification. Our broader adoption veto was an engineering judgment and needed a project-specific justification.

## Actual exposure and consequence

| Dimension | Evidence / assessment |
| --- | --- |
| Intended location | termlens would be a dev-dependency used by terminal integration tests, not a dependency of the normal Oxurack application/library. The product manifest/lockfile currently contain no termlens or portable-pty dependency. Cargo documents that dev-dependencies are used for tests/examples/benchmarks, not normal package builds or propagated to library consumers. |
| Identified failure | A possible hang/failure while starting a test child, before the product is exec'd. This is not an identified dropped-note, timing-jitter or ongoing MIDI-stream-corruption mechanism. A startup hang is all-or-nothing; it is not something to judge by whether it is audible in MIDI noise. |
| Direct listener exposure | With the proposed dev-only boundary, the released instrument does not execute this library path. Risk would be assessed differently for a production process launcher used during playback. First-party runtime spawning remains a separate responsibility. |
| Likelihood | **Unknown.** We have a source-grounded reason the general guarantee does not follow, but no reproduced allocator deadlock or measured frequency for it. Neither our passing controls nor another library's unrelated flake statistics justify a probability such as1/100 or1/billion. |
| Practical consequence | A stalled/failed developer or CI test run, diagnosis and potentially leftover child/PTY resources. That has a real cost, but differs materially from a shipped instrument freezing during a performance. |
| Containment | Use the standard CI job/step timeout and treat a timeout as failed/incomplete validation. Library wait deadlines do not necessarily cover a hang inside spawn. An outer CI timeout is containment, not a spawn-safety or complete-cleanup proof; local cargo test can still require interruption/cleanup. Do not build another supervisor to pretend this remaining risk is eliminated. |
| Alternative's known cost | The current custom integration target is12,916 lines including many business tests and substantial process support. The independent audit found a High false-pass path and additional query/error/lock defects. Replacing a library does not automatically produce safer ownership or better tests; our custom alternative already has concrete defects and a substantial demonstrated maintenance cost. |

## Community fit and the library's own tradeoffs

Ratatui's [official testing recipe](https://ratatui.rs/recipes/testing/snapshots/) explicitly uses termlens for a small number of important whole-application PTY flows alongside finer-grained tests. This supports the appropriateness of the approach, not a claim that termlens is universally adopted, mature to the same degree as every CLI library, or proven sound.

The upstream [design discussion](https://github.com/vyncint/termlens/blob/main/docs/DESIGN.md#the-instant-exit-caveat-macos-pty-teardown) explains that attaching its reader before spawn reduces a measured macOS instant-exit output-loss race. It also documents lifecycle coordination addressing a measured macOS PTY recycling problem. Those measurements are about **different** failure modes; they are not frequencies for our allocator concern. They show why narrowly reviewing one rule without the library's operational tradeoffs can lead to a poor overall recommendation. We should benefit from this maintained platform knowledge rather than assume that a locally written fixture is inherently preferable.

Cargo's [development-dependency documentation](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#development-dependencies) supports the proposed test-only boundary. Under an approved implementation, ordinary Cargo dependency-tree checks should verify that normal application/library dependency edges remain free of termlens; no custom audit framework is needed for that check.

## Revised recommendation

**Propose adopting pinned termlens as the default for ordinary interactive screen/dialogue integration tests, with the source concern recorded as a nonblocking, test-infrastructure operational risk rather than a mandatory upstream-fix gate.** This is a recommendation awaiting Duncan's review, not permission to add it now or a claim of proven async-signal safety.

1. Use assert_cmd/predicates and one established fixture owner for ordinary CLI/finite cases; use termlens for ordinary interactive terminal input and rendered-screen assertions. Use the documented APIs directly.
2. Start from the already demonstrated small independent-stdout adapter and the actual needed strict MIDI/EOF/cleanup observations. Do not grow that into another launcher/supervisor framework, copy every line of the assessment, or require another investigation before ordinary implementation can proceed.
3. Retain custom support only for concrete behaviours not represented by the chosen library: deliberately unread terminal output, private protocol/credit controls and any still-required parent-live restoration bracket. Reassess whether a historical fixture mechanism is necessary to establish the user-relevant behaviour; retain existing obligations or obtain an explicit amendment rather than silently dropping coverage.
4. Remove replaced bespoke paths. Where an audited path disappears, CDC verifies the preserved scenario coverage and remaining callers before dispositioning its finding as replaced; the finding is not magically fixed by adding a dependency.
5. Use ordinary dependency pinning, useful failure artifacts and standard CI containment. Record actual failures. Escalate this concern if a relevant reproducible hang or repeated operational cost appears; do not make further research, a local fork, a bespoke watchdog or an upstream report a prerequisite without a concrete need and authorization.

This leaves the general post-fork rule intact for code we write and control, while giving the third-party dependency a proportionate, explicit risk disposition for this particular use. The four focused controls establish useful applicability, not a numerical reliability bound. Screen matching must still preserve response freshness: Ready may be stale, full_text includes history, and wait_exit alone does not establish complete EOF or descendant cleanup.

## Review and record status

CDC's read-only challenge agrees the earlier mandatory upstream-fix gate was stronger than the available risk evidence justified. It specifically requires keeping the local hung-spawn limitation, incomplete cleanup possibility and meaningful stream/freshness/lifecycle assertions visible. That review supports this revised recommendation for Operator disposition; it is not product acceptance.

Earlier [source findings and trials](followup-assessment.md) remain unchanged as historical evidence. Their deferral recommendation is superseded **as the current recommendation for review** by this explicit practical-risk reassessment; their technical observations are retained. The cleanup plan, ledger and project/status records remain unmodified until Duncan reviews the changed recommendation. No tests, stress campaign, implementation, Scope work, external issue or delivery action accompanies this reassessment.
