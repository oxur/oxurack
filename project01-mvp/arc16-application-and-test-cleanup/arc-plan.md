# Arc16 — application and test cleanup

Version1.15,2026-11-29. Source/children/local composition remain accepted, main/origin ebc0f3f. Two separate functional hosted findings remain unresolved; CI01 is OPEN and formal arc closure is on HOLD. Original5/5 plus the approved timing follow-up remain consumed without reset. Scope stays paused.

## Current delivered-but-CI-blocked state

Project3.132 / Arc16v1.15: accepted source and local composition are preserved; main/origin is ebc0f3f44807e426934430eceaa2e30b28d703b8. Hosted run46291125997 failed the true-Null empty-start arm (code1, empty streams). The earlier graph-off pressure/status failure remains separate and unresolved. CI01 is OPEN; formal closure is on HOLD. Original5/5 plus the single explicitly approved timing follow-up are consumed, without reset. No further code, test, retry or investigation is authorized. Scope/TD08 and original03 CC09 remain held/open.

The timing classification is implemented and independently accepted; run46290193877 actually passed its complete workspace/doctest gate1368/0/6. It then failed the graph-off held-stdout/status case. The capture-only workflow repair executed successfully in run46291125997, which instead failed valid true-Null startup. Neither a default-mode pressure pass nor missing ordinary fixture data resolves those failures. [Canonical disposition](cdc-verification.md#cdc-final-held-disposition) governs.

PROPOSED ONLY: at most30 minutes of startup/EOF diagnosis using existing --ui-diagnostics and OXURACK_TEST_KEEP_FILES, ending with the earliest evidenced failing branch and one bounded repair proposal, or an explicit inconclusive stop. No fix or CI retry authority is included before that proposal. The separate graph-off pressure failure remains open and is not silently added to this inquiry. No assignment has been issued. Earlier dated authority/HOLD states below are historical.

## Prior limited timing-follow-up authority

Project3.131 / Arc16v1.14: Duncan explicitly approved both timing probes as opt-in controlled-host measurements, preserving assertions and functional tests, and one bounded Autonomous follow-up through independent review, push and fresh CI. Original shared5/5 remains exhausted, not reset. The only source change is two reasoned ignore attributes and the ordinary command documentation in timing.rs. CI01 stays OPEN until the approved proof and delivery complete. Scope remains paused.

The exact immutable assignment is [Slice04 iteration02](slice04-application-migration-closeout/cc-prompt-iteration02.md). Same selected CDC6.1Sol/high and CC6Luna/high; serial ownership and all protected boundaries persist. No new clock, dependency, harness, threshold or functional-test change is authorized. Earlier proposal/HOLD text below describes the pre-approval state.

## Historical delivery hold

Root's independent assembled check and the separate main-checkout build/copy/empty/selected-signal checks pass. Hosted run46279613074 attempts1 and2 both fail the same unchanged RT test (82ms, then40ms against8–30ms); later hosted gates are skipped. Source and local acceptance remain valid, but this is an unresolved delivery finding, not green hosted validation. No third retry, source change or tolerance/ignore change is authorized. [Canonical evidence and the unimplemented policy proposal](cdc-verification.md#subsequent-terminal-observation-and-disposition) govern CI01. No existing criterion is rewritten to invent a green-CI requirement.

The proposal would classify exactly two existing wall-clock upper-bound measurements as opt-in controlled-host checks, with bodies/bounds unchanged. It requires explicit Operator authority beyond the exhausted5/5 allowance and does not reset that allowance or resume Scope. No follow-up assignment has been issued.

## Authority and outcome

Duncan approved updating plans, opening the first slice, and continuing the **entire refactor and removal in Autonomous Mode**. This lifts the maintenance implementation HOLD. Deliver the real umbrella-crate application with maintainable Rust tests, remove replaced bespoke support and all eight tracked Python harnesses after meaningful coverage is accounted for, independently verify each increment and arc composition, close and retrospect, then stop. Root coordinates the already-authorized main merge/push/hosted-CI delivery after this accepted handoff. No release/tags, endpoint opening, new inquiry, or Scope/Ratatui/transport feature work.

CDC `/root/cdc_controller_config`, selected gpt-6.1-sol/high, designs and independently reviews one distinct CC selected gpt-6-luna/high. Settings persist from the explicit Operator choice. Use serial X/W/index ownership and local scoped commits. CDC owns planning until dispatch; CC then owns X/index and the named slice execution records until an exact committed release. Root holds overlapping mutations/builds. Arc composition needs root's independent review of CDC's assembled result, recorded at closure; child acceptances alone do not establish composition.

X is `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, actual branch `codex/terminal-tech-debt-cleanup`. W is the existing `planning` worktree. Preserve the current mixed README (`fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79` at opening), separating its original user whitespace from authorized migration prose at final staging. Do not consume or alter unknown bytecode, the forbidden original audit, protected refs/worktrees, or parked Scope `41ec357`.

**Shared correction allowance: 5/5 on Slice04 correction01 execution, inherited across the maintenance assignment.** Four initial slices do not reset it. Original03/11 budgets and human gates remain unchanged.

## Approved engineering decisions

- Ordinary CLI/finite tests use assert_cmd 2.2.2, predicates 3.1.4 and assert_fs 1.1.4 as dev dependencies, exercising Cargo's actual compiled binary. No custom runner or nested Cargo builds.
- Ordinary interactive UI tests use dev-only pinned termlens 0.11.11. The [approved practical-risk disposition](../artifacts/technical-debt-review-2026-11-28/termlens-assessment/practical-risk-reassessment.md) supersedes the earlier adoption veto. Its allocating post-fork path remains a documented, nonblocking test-infrastructure risk. Standard CI step/job timeout contains a hung run; library wait deadlines do not cover every spawn hang or guarantee local termination. No upstream-fix prerequisite, local fork or custom supervisor.
- A literal, correctly quoted OS exec/redirection launched from Rust may isolate ordinary UI stdout without a new Cargo binary or test-launcher framework. Real pressure/EOF tests keep their actual stream contract; the research file/FIFO adapters are not automatic parity.
- Custom Unix support remains only for concrete unread-terminal, private protocol, or parent-live foreground-host obligations. Preserve domain/freshness/complete-capture/Termios/cleanup assertions; remove replaced owners rather than retaining equally large facades. Reassess mechanisms against the actual user behaviour without silently waiving coverage.
- assert_fs persistence is irreversible: `into_persistent()` changes `close()` into a no-op in 1.1.4. **Do not prescribe persist-then-close as deletion.** Use normal library ownership and explicit close on ordinary success; documented opt-in persistence may retain diagnostic fixtures. Record the actual validation retention mode. No catch_unwind or fixture framework solely for ordinary leaf failures; assert_cmd failure diagnostics and captured Cargo logs suffice there.

## Usable increments

| Slice | Delivered improvement | Dependency and retained work |
| --- | --- | --- |
| 01-cli-test-libraries | Ordinary CLI/finite/config cases use established tools and isolated fixtures directly | First; removes replaced ordinary bodies, retains specialized support until its actual consumers move |
| 02-terminal-test-libraries | Ordinary history/editing/completion/watch/save-reload use termlens screen/input APIs | Consumes01; mixed lifecycle assertions remain03 and diagnostic transport/Scope composition04, not removed; excludes viewport work |
| 03-owned-process-fixtures | Minimal shared ownership/protocol/pressure support, nine audit findings disposed | Consumes 02's removal boundary; bounded typed outcomes, no false success, useful coverage rather than old helper replication |
| 04-application-migration-closeout | Remaining parity, application/Make/docs/API inventory, Python removal and assembled validation | Consumes 01–03; same-fixture LFO10000 stdout/CSV and inherited Scope frame/capture/CSV regression preservation, not new Scope scenarios |

The [arc ledger](ledger.md) carries TD01–07 and all nine audit rows with their original identities. TD08 remains deferred to future presentation design. All eight frozen Python suites remain read-only data until coverage mapping and Rust proof permit exact tracked deletion; no Python execution or new Python code. Preserve the original issued maintenance prompt and raw evidence.

## Gates and closing boundary

Each slice uses focused affected tests and applicable quality checks; final assembled gates retain workspace all-features/all-targets **and doctests**, app graph on/off, no-app library modes, strict Clippy/docs, fmt, Make build/build-release/test/test-app/lint/check, copied debug/release binary identity and launch smokes. Run every app/PTY/PIPE test and copied-binary smoke through the authorized host route, and Git writes likewise; no repeated default-route IPC failures. No simultaneous build changes beneath live test processes. Preserve actual failures/retries and source/input/tool-mode provenance. Do not whitespace-check raw logs/grids.

Slice closure includes independent CDC review/reproduction, row walk, silent-drop comparison, bubble-up and retrospective. Final arc closure includes actual composition proof, root's independent gate, nine finding dispositions, inherited TD closure, retrospective and exact accepted source/planning handoff. Main remains unchanged during CC work. The small reviewed CI draft is input for final delivery, not an installed workflow; validate actual Make assumptions and finite test-step timeouts before integration. Stop after Arc16; Scope remains paused.

## Version history

- 1.15 (2026-11-29): Accepted timing policy delivered; full workspace1368/0/6 observed at2ccb81e. Separate graph-off pressure and current true-Null startup failures keep CI01/formal closure held at main/origin ebc0f3f. Record a proposed30-minute diagnosis only, with no repair/retry authority or budget reset.

- 1.14 (2026-11-29): Operator explicitly approves one two-test opt-in classification follow-up through independent review/push/freshCI, beyond but without resetting the exhausted5/5. CI01 remains OPEN; source/application decisions and Scope hold remain unchanged.

- 1.13 (2026-11-29): Root composition is independently accepted and exact ef727105 is pushed to main/origin. Two unchanged hosted attempts fail the existing accuracy test; CI01 records the unresolved validation-policy finding. Formal close remains held, with no third retry, implementation or budget reset.

- 1.12 (2026-11-29): Accepted04 at d88c124 after independent1370/0/4 workspace and405/0/1 graph-off matrices plus copied-binary/same-LFO comparison. All children and TD01–07 close; canonical arc verification reserves root composition. Exact reviewed CI install/main/push/actualCI remain root delivery; TD08 and original hardware gates remain unchanged.

- 1.11 (2026-11-29): Final04 candidate8bccdc6 retains green CC matrix but misses two inherited Scope/completion oracles and current documentation details. One consolidated test/Markdown-only correction consumes shared5/5 on execution; independent acceptance/root composition remain pending.

- 1.10 (2026-11-29): Opened04 final application/parity/removal/Make/docs/strict matrix from accepted3bae6e4, same selected CC and shared4/5. No Scope feature/new infrastructure; root composition follows independent04.

- 1.9 (2026-11-29): Accepted03 at3bae6e4 after current both58/0/1, retained source-identical bin168, complete source/EOF/error/rescue review and fmt. Five product lint pairs remain04; no global or visual acceptance.

- 1.8 (2026-11-29): Independent8c450 gives58/0/1 per graph and168 bin units, with original8/8 slow-output witness. One existing failed-paint case still erases errors/rescue and may stop before buffered ACK observation; correction02 uses the existing reader/policy and original3s budget. Shared4/5 on execution; no new scenario/framework.
- 1.7 (2026-11-29): Initial03 failed both actual59-name families at the recurring7/8 reply witness. Source diagnosis finds an exact released Reedline input-batch fix; correction01 retains original eight writes/count/deadlines, upgrades only the existing dependency and required signal matches, and preserves already-captured initial Ready. No Scope feature or dependency fork; shared3/5 on execution.
- 1.6 (2026-11-29): Opened03 with a fresh selected Luna6/high CC for support ownership and all nine retained audit findings. Direct stock finite/query/fixture replacement and concrete typed specialized repairs only; no fake backend, new supervisor or research. Initial03 does not consume/reset shared2/5. Product-body lint/remaining parity/application closeout stay04.
- 1.5 (2026-11-29): Slice02 accepted0b4be59 after independent UI4/0 in both modes and cli12/0, source review and explicit retained-lint carry. All six child rows close; audit/TD/global quality remain open. A fresh selected Luna6/high CC is authorized for03 to reduce accumulated UI-context errors, serially after02 release. Existing source/caller intake is retained for authoring; no new inquiry.
- 1.4 (2026-11-29): Complete3808 review supports central library/freshness/EOF improvements but finds two finite residual assertions: first selected token and fresh running=false. Correction02 is limited to those, with meaningful literal-before/after and actual existing-family proof; no new campaign or product/Scope change.
- 1.3 (2026-11-29): Slice02 diagnostic review found weak current-empty/fresh-response/numeric/identity/EOF assertions. One consolidated correction uses small direct-library assertion helpers; original business sequence and all lifecycle/Scope holds remain. FileExists startup receipt remains unexplained; no product or unknown-directory action is inferred.
- 1.2 (2026-11-29),02 preparation: source inspection separated mixed business/lifecycle/transport cases. Ordinary positive history and completion move02; history sync-failure/full-Termios and dedicated cancellation/restoration stay03; diagnostic transport/frame/CSV stay04. Repeated ordinary post-exit Termios checks consolidate under the retained lifecycle proofs, not a screen-derived restoration claim. This is source-guided ownership within the same approved four-slice outcome, with no dropped obligation or new scenario. Same CC reuses completed unchanged readings; command logs redirect from outset.
- 1.1 (2026-11-29), Slice01: accepted ordinary CLI library replacement after independent8/8 graph modes,168 bin tests and focused checks. Root approved carrying30 diagnostics in unchanged regions to03 (25 retained-test sites) /04 (five product source/rule pairs), preserving the final strict gate. No audit finding globally closes; shared0/5. First failure summaries/excerpts are not relabeled raw; unused Scope helper attribution corrected in the signed review. No structural re-slicing or Scope change.
- 1.0 (2026-11-29): Operator-approved whole-arc library-first cleanup supersedes the maintenance HOLD and earlier termlens veto without changing historical findings or the shared correction cap. Opened 01.
