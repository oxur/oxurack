# Slice08 frozen graphical Scope — CC proposed-done

**CDC current disposition2026-11-26UTC: accepted/closed cf60656/all8FS/2of5. The CC-authored proposal/cutoff sections below are preserved history. Final independent verdict is [cdc-verification.md](cdc-verification.md), with [CDC retrospective](cdc-retrospective.md).**

**Disposition:** implementation and the assigned final gates are complete; CC proposes all eight FS rows for CDC independent review. The ledger deliberately keeps every row `open`. This report is not a CDC acceptance, Arc07 closure, release, or authorization for Slice09 work.

## Assignment and committed change

- Slice: `project01-mvp/arc07-live-interface/slice08-frozen-graphical-scope`, prompt issue `b70f08414e6dac9c8a93a64a453ea207793fd1d8`, prompt SHA-256 `6eedf9fb1d89f936339d09be17744362efa0078afd2f7a92daa6ff378da1942a`.
- Source worktree X: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch `codex/arc07-frozen-graphical-scope`, based on accepted `124c3d8b062e0100310bb15b6aea1afc13911c87`.
- Source commit: `94b32d6157267cdc7141525ba6e1624d0e7a30cb` (`feat(oxurack): add frozen graphical Scope`), exactly the seven allowlisted paths: README, rack-live wiring/control/completion, the original completion text witness, private renderer, and its PTY harness.
- Final source/harness hashes: README `fb529b60084bf5e6fadfad14c36ac5da0ab0971f1ea167acb32a1df11d80fc38`; `scope_plot.rs` `a98e8906aa871f2331a5c2d56426474b4d147785ddbbe49d6d0d8274126bc812`; `scope_regression.py` `fe17a0df3ee25779251a408dd3013644017fbc7f038e6085b078c7afb281b4e3`. Full seven-file initial hashes and the necessary Clippy/harness re-freezes are preserved in the [execution log](artifacts/cc-initial/execution-log.md).
- Planning worktree W: branch `planning`; all additions/modifications are limited to this Slice08 ledger, this report, the nonnormative result append in `slice-plan.md`, and new `artifacts/cc-initial/` records.

## Eight-row CC proposal

| Row | CC proposal | Evidence and remaining limits |
| --- | --- | --- |
| FS-01 | Proposed complete | Literal bin mapping including near-`u64::MAX`, a detected `[100,101,0,1]` regression, short/empty window, mixed axis and same-bin note proof; actual 0..461 frame. FIFO records can begin at partial samples; no reset provenance is invented. |
| FS-02 | Proposed complete | Literal sample-17 Gate high, bin1 min/max and actual extreme glyphs; same-bin -3/+5; actual LFO landmarks; Raw60/67 native units; visible lane/bin `?` and modeled `!`; finite f32 extrema. Coverage is expected for the actual shared axis. |
| FS-03 | Proposed complete | Independent Generated/Sent and channel/pitch interval witnesses; velocity-zero off, retrigger, same-bin pair, crop, unmatched release, open note, cleanup and bounded event tail. `Sent` denotes software acceptance only; no hardware/audio receipt. |
| FS-04 | Proposed complete | Empty/short/partial/invalid, Unicode/control-label escaping/truncation, selector/note/event caps, omissions, writer failure and final geometry witness: printable ASCII, 60 lines, max 77 bytes/line, 2,189 total bytes. Lifetime/history caveats remain visible. |
| FS-05 | Proposed complete | Typed command outcome and repeated query/state tests; complete completion/PTY/trace/shutdown scripts; final Scope PTY shows live frame, held `sta` watch redraw, frozen pause/CSV/text, then reset/reselect empty capture with unchanged sample cursor. |
| FS-06 | Proposed complete | Command test compares sample time and capture before/after repeated graphic, text and same-capture CSV queries. Existing 2000-sample subject/control saved/fresh replay test still passes. No pending drain or engine advancement is introduced by rendering. |
| FS-07 | Proposed complete | On the repaired renderer identity, full all-target suites pass in default and no-default modes; 119 rack-live tests, docs, lint, strict Clippy, strict rustdoc and four builds pass. All four existing entrypoints plus the new Scope entrypoint pass in full under the authorized host when local sandbox IPC refused PTY startup. Exact failed attempts/retries, warnings and historical input walk are retained. |
| FS-08 | Proposed complete | README now matches the final executed >=420 status-barrier recipe and reset/reselect order. Readable frame, raw PTY, strict MIDI stdout and same-capture CSV are preserved with hashes; the closeout and receipts are local and reviewable. CDC’s independent row walk, acceptance, retrospective and any versioned parent updates remain pending. |

### Actual final Scope evidence

The final `scope-pty-final-03` run was preceded immediately by a fresh default build of `rack-live` (binary SHA-256 `ac92685cceaeeba0f53157839f8d0208d2d32ce52bb435ff92c4c196e273060e`) and ran under the authorized local host because the restricted sandbox cannot create the required PTY. It reached visible status sample 421, rendered while playing, paused at completed sample 461, saved CSV from the same paused capture, displayed `scope text`, reset at sample 461, reselected the same four ports, and displayed an empty Scope capture still at sample 461. Four strict MIDI stdout rows were validated; process exit was 0. The CSV and frame are distinct views of the same paused capture; the later empty frame is a separate post-reselection lifecycle witness. This does not establish full lifetime provenance.

Artifacts: [raw terminal](artifacts/cc-initial/scope-pty-final-03/scope-pty.raw), [readable paused frame](artifacts/cc-initial/scope-pty-final-03/scope-frame.txt), [same-capture CSV](artifacts/cc-initial/scope-pty-final-03/scope-capture.csv), and [strict MIDI stdout](artifacts/cc-initial/scope-pty-final-03/scope-midi.stdout). Their SHA-256 values are recorded in the execution log. Earlier PTY failures and qualified successes (`attempt-01`–`04`, `final-01` and `final-02`) are preserved without overwrite.

The [artifact inventory](artifacts/cc-initial/artifact-inventory.md) enumerates retained CC records and receipts with hashes.

## Final gates and historical retention

The [execution log](artifacts/cc-initial/execution-log.md) gives exact commands and source identities. On the post-Clippy renderer identity:

- Full `rack-live` tests passed 119/119, including the prior 111 assertions.
- `cargo test --locked -p oxurack --all-targets` and its `--no-default-features` counterpart passed.
- Default/no-default docs each passed 1 positive plus 3 compile-fail doctests; `make lint`, strict all-features/all-targets Clippy, warning-denying workspace rustdoc, and default/no-default builds for `rack-live` and `turing-machine-midi` passed.
- Full completion, PTY, trace and shutdown entrypoints, and final Scope PTY all passed under the authorized host. Restricted sandbox startup failures were preserved as operational no-start evidence, never called behavior passes. Trace receipts are in `artifacts/cc-initial/trace-entrypoint/`.
- Existing `block v0.1.6` future-incompatibility notice and no-default `crates/oxurack/src/cables.rs:414 unused_mut` warning remain disclosed. No tests were skipped or serialized.

The required exact unchanged-input walk is [retained-input-walk.json](artifacts/cc-initial/retained-input-walk.json): the source-date comparison of core479/graph69/host1129/0/3 at `0a6ec83033901b596a3be79def08b922c9e52253` exited 0 for the signed fixed source/manifest/dependency/fixture paths. Those Nov 4 numbers remain historical evidence only, not a current Slice08 result. See the original [Slice06 signed CDC verification](../slice06-terminal-completion/cdc-verification.md), [retained-input walk](../slice06-terminal-completion/artifacts/cdc-review/retained-input-walk.json), [stable-input walk](../slice06-terminal-completion/artifacts/cdc-review/final-entrypoints/stable-input-walk.json), and [Slice06 closing report and receipt inventory](../slice06-terminal-completion/closing-report.md).

## Boundaries, incidents and handback

During setup, one README patch accidentally targeted repository main instead of X. The single-file diff, failed `git restore` (`index.lock` denied), reverse-only diff recovery, and before/after status are recorded in the execution log. Root and CDC independently verified the main checkout clean with unchanged `bcb56c5` and the README blob matching that commit. No later write targeted main. The retained-input walk and final diffs likewise show no public capture, engine, MIDI, protocol, supervisor, trace, manifest or dependency change.

CC proposes local completion only. All FS ledger statuses remain `open`; CDC should independently reproduce the literal witnesses and current command/runtime paths, review the same paused frame/CSV pair and all preserved attempt identities, then make its own row dispositions. This handback does not authorize merge, push, PR, endpoint, release, other slice work or closure above Slice08.

## Correction01 proposed-done return — 2026-11-26

The earlier candidate's evidence above is historical and was not accepted. Correction01 applies the signed F01–F06 review without changing the frozen acceptance contract. CC proposes the corrected implementation and required gates for independent CDC review on X source commit `619b675290621cf677e925eb098f388640297051`, parent `94b32d6157267cdc7141525ba5e1624d0e7a30cb`. Correction count1/5. The original Slice08 ledger remains canonical and every FS row remains **open**.

The complete source-cited readback, correction/gate identities, preserved Clippy and IPC failures, corrected default/no-default population arithmetic, same paused frame/CSV proof, separate hooked witness and exact unhooked README command/environment receipt are in [CC correction01 execution log](artifacts/cc-iteration01/execution-log.md). Raw all-target logs and the test list are in [final-gates](artifacts/cc-iteration01/final-gates/); full final Scope artifacts are in [scope-pty-final-03](artifacts/cc-iteration01/scope-pty-final-03/), and all six trace receipts are in [trace-entrypoint-final-01](artifacts/cc-iteration01/trace-entrypoint-final-01/).

This is a proposed-done handback only. CDC owns independent reproduction, row acceptance/rejection, closing verification and retrospective. No row is accepted here; Slice08, Arc07 and Project01 are not closed. No merge, push, PR, endpoint, release or Slice09 action is included.

## Correction02 proposed-done return — 2026-11-26

The correction02 change is limited to truthful public runbook prose. The independent619 fixture receipt shows first NoteOn376, visible barrier status430, and pause-generated NoteOff/CC123/CC120 cleanup at cursor476. README now attributes the barrier to crossing the first NoteOn and says pause emits outgoing cleanup. The launch and prompt command blocks are unchanged. X source/runbook history is implementation commit `619b675290621cf677e925eb098f388640297051` followed by README-only commit `cf60656a11e94a5f553c24c0f4dc1b7c450644f5`; no product code, harness, gate or terminal artifact changed in correction02. Exact pre-edit readback, diff and block hashes are in [correction02 execution log](artifacts/cc-iteration02/execution-log.md). Correction count2/5. All8 statuses remain **open**; this is not CDC acceptance.

### Current row proposals for CDC

| FS | Current proposal and retained source | Status |
| --- | --- | --- |
| FS-01 | Viewport eligibility, newest shared axis, bounded key selection and literal crop/edge witnesses at619; see [correction01 record](artifacts/cc-iteration01/execution-log.md). | open |
| FS-02 | Native extrema/pulse/coverage, real LFO and Raw-note oracle at619; see current [CDC verification](cdc-verification.md) and [correction01 record](artifacts/cc-iteration01/execution-log.md). | open |
| FS-03 | Shared validated MIDI decode, exact event lines, separate G/S pairing and compressed state markers at619; see [correction01 record](artifacts/cc-iteration01/execution-log.md). | open |
| FS-04 | Bounded printable frame, omission/uncertainty metadata and writer error at619; see [raw final gates](artifacts/cc-iteration01/final-gates/). | open |
| FS-05 | Graphical/text command behavior and complete entrypoint/PTy receipts at619; see [correction01 record](artifacts/cc-iteration01/execution-log.md). | open |
| FS-06 | Graphical read in the existing2000-sample exact continuation/fresh replay test at619; see [correction01 record](artifacts/cc-iteration01/execution-log.md). | open |
| FS-07 | Default/no-default test populations, docs, lint, strict Clippy/rustdoc, builds and all complete scripts at619; see [raw gates](artifacts/cc-iteration01/final-gates/) and [correction01 record](artifacts/cc-iteration01/execution-log.md). | open |
| FS-08 | Same-capture hook-free public frame/CSV/MIDI at619 plus truthful README prose at `cf60656`; see [correction02 record](artifacts/cc-iteration02/execution-log.md). | open |

### Required bubble-up questions — pending CDC

1. **Was the assigned frozen Slice08 increment delivered locally and left unmerged?** Yes. Implementation is local on X at619, followed only by the README prose correction at `cf60656`; no merge, push, PR, or release occurred.
2. **What did the evidence require?** Six finite repairs to existing Slice08 contracts (F01–F06) and this truthful F07 barrier sentence. No new slice, dependency, feature sequence, or runtime/harness change was needed in correction02.
3. **What must a silent-drop/change diff account for?** All eight FS rows are explicitly listed above and remain open until CDC disposes them; none is silently dropped. Keep the live interactive refresh assigned to existing Slice09; correction02 does not move or broaden that work.

CDC still owns independent final verification, each row's acceptance/rejection, the retrospective, and any authorized versioned parent-plan bubble-up. This report does not close Slice08/Arc07/Project01 or authorize Slice09 execution.

## CDC closing cross-reference —2026-11-26UTC

Independent all8row acceptance, silent-drop/bubble-up/inventory check and retained619→cf applicability are signed in cdc-verification.md; mandatory cdc-retrospective.md is complete. CC did not self-accept. Parent Arc07v3.24/Project3.99 now record accepted local08 and STOP before09. No higher-scale/main/release claim.
