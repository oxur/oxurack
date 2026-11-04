# CDC preliminary verification — Arc15/01

Status: OPEN; changes required. No IC row or slice acceptance.
Author: /root/cdc_slice02, independent CDC in the selected Two-Contributor
Autonomous arrangement, gpt-6.1-sol/high selected. Implementer:
/root/cdc_slice02/arc15_slice01_cc, gpt-6-luna/high, initially fork_none.
Actual backend identity beyond configured settings is unknown. Parent/root is
coordination transport, not an additional technical reviewer.

## Candidate and scope actually inspected

The local incomplete checkpoint is
189edb9ba54b7c694b1f4036a93c0cd8b3e80ee2 on
codex/arc15-interactive-runtime-foundations in
/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations.
It is not proposed complete. Main5bca1aa, accepted S9b593c2 and research I7f0ab22
remain protected and distinct. All ten IC rows and seven arc rows remain open.
No native gate or runtime check was executed by CDC during this preliminary read.

CDC requested explicit source/index/W holds before reading mutable work.
The first held tracked diff independently matched
ea4f873b79406643d54c3396f4efa4c665b1fe15fb032fcb99b9986292867c89;
CC's full dirty-snapshot identity was
23cd7466a8b531063de08a2cd786673eb37f06480ea22d3f278740ec0862f286.
The second independently matched tracked diff
85d7e7b1cf12b3d9df82c380ebf623953a0385ae4b1e3d6960320d73949cf6e7
and editor/protocol hashes
12727d5036638796b60a3704ff425d854107e11a7af664b4b96a699f9deb35b4 /
474037da4e18ec7be53e1c44d502f43de128c989ea7eeb8bcc60df8872f1c2d9.
CC's second combined snapshot was
6c2abac6393286b67ee4c1eb1c9e9ee6b234d493d1028e7de170c3d12df64107.
Those were dirty input identities, not invented source commits. CC then committed
the exact allowed nine source/manifest paths as189edb9 and paused; tracked/index
clean, declared generated Python cache still untracked/unstaged.

Bounded reads covered the relevant main entry/exit, supervisor spawn/pumps/
terminal/reap/Drop, controller owner/cleanup/publication, editor callback/worker/
pipe parser and regression predicates, plus protocol retention/publication bodies.
The second read covered editor1–542 and the pinned new EditMode/Prompt/repaint
APIs. This was a focused architecture/conformance read, not a full source review.
Source commands included git status/diff, bounded sed/rg, SHA256 computation and
normal-binary metadata/nm. The normal binary
ff74ecee000cf5905b833f1c23f3d8dada3468ca0fae23d405dfc9cdb649f0fb
was newer than the inspected main/control/supervisor files and contained
SupervisedRunFailure symbols; no obvious stale-binary explanation was established.
No product source or index was changed by CDC.

## Findings and current disposition

| Finding | Actual source/observation | Required disposition |
| --- | --- | --- |
| Parent output ownership | CC confirmed the initial parent stderr guard, cleanup/debug writes and main fallback after CDC challenged the reporting oracle | Preserve the subsequent removal; fresh blocked-sink result still required |
| Bounded reap | First hold supervisor Drop538–544 and fail_child575–577 used unbounded Child::wait | Checkpoint replaced those paths; independently inspect/test final bounded behavior |
| False startup deadline | Startup Protected id0 was tagged/published but editor never ACKed0 | Checkpoint adds non-ticket Notice; no ticket, false deadline or protected-capacity consumption |
| Publication identity | retain marked published before completed socket write | Checkpoint separates mark_published; final ACK must require it, first deadline never renewed |
| Common cleanup | Early child_status?/take_watch_page? could bypass finish_owner | Finish every owner failure through actual stop/reset/drain/Session.finish; legacy tests share the primitive |
| Selected substrate/platform | Ambient temp_dir and unconditional Unix modules did not match short/tmp and non-Unix fallback | Complete the original preservation requirements, no new cross-platform TTY claim |
| Pipe ownership deviation | Headless helper reads stdin rather than initial parent-reader recipe | CDC now explicitly adopts helper-owned Unix input within approved OptionA, with the dated amendment and no original-conformance claim |
| Admission/render deadlock | editor submit/reject blocking sends; run_pipe parses multiple lines before rendering; credit exhaustion can block the renderer needed to release credits | Correction01 shared credit book, nonblocking enqueue and parser pause; real controlled-helper/full-book proof |
| Urgent state/result loss | io_worker blocking UI sends for StopAdmission/Shutdown; failure try_send can lose worker error | Persistent urgent state outside UI queue and returned joined worker Result |
| Mixed class budgets | UI queues mixed protected/watch/snapshot; snapshot cap counted characters/items rather than serialized bytes | Keep typed bounded pending classes, ordered pipe journal and exact serialized limit |

These findings are source conformance results, not an established OS cause for
the lingering process. Some repairs already exist in the incomplete checkpoint;
their current runtime consequences remain unverified.

## Runtime/evidence history and limits

CC attested focused suites4/4,59/59,60/60,62/62 and64/64 at successive dirty
states. Normal headless/TTY quit, valid pipe final line, large pipe input,
completion/getter, raw Ctrl-C with partial input, note/save/fresh process,
sample300 journal/redraw/nonempty trace, and parent-live full-termios witnesses
were reported. They are retained as execution history, not fresh independent
evidence for the changed checkpoint/correction.

Preserve failed test-accounting/compile/API/command attempts, prompt/case/trace
matcher errors, the actual pipe final-line regression and repair, the mistaken
all-Cancel drain semantics, and the later parent-stderr breach. The initial
intake/readback remains CC attestation; it did not establish implementation
conformance. Its ambiguous playback “444–?” extent must be recovered prospectively.
CDC's earlier shorthand overextended partial-input Ctrl-D: pinned Reedline exits
only for empty-buffer Ctrl-D and otherwise deletes. The clarification preserved
the issued Signal-based contract; raw Ctrl-C handles partial-input discard.

Blocked-output attempts remain failures. Short3.6s, longer6.6s and explicit
parent-SIGINT cases reported unreaped parent/helper-absence/termios discrepancies.
A later idle signal run passed; that does not itself invalidate the earlier
contradictory observation. TIOCOUTQ1024 is an observed queue count, not proven
capacity; FIONREAD was not reliable in that harness. Do not generalize either.
Direct SIGINT to the parent differs from a raw editor Ctrl-C key. Their combined
blocked-paint interaction remains Slice03/D4, not silently accepted here.
The sleep-child force-reap unit concerns that owned fixture, not a directly
observed signal for the runtime helper.

macOS sample actually executed and returned255:
"cannot examine process ... for unknown reasons ... try running with sudo".
This was OS/process-inspection failure, not automatic approval-review rejection.
No broader privileges or security-setting change was requested.
No external watchdog/cleanup kill is accepted as product recovery.

## Row walk and next action

| Rows | Current independent disposition |
| --- | --- |
| IC01–IC10 | All open. Preliminary source findings and doer runtime history are insufficient for final closure. |

Current assignment: [correction01](cc-prompt-iteration01.md), bounded to the
existing ten-row contract and source paths. Execution becomes1/5; no reset.
The original [prompt](cc-prompt.md) remains immutable. CDC amended only the
Unix pipe-input placement and supplied concrete nonblocking admission mechanics;
all original behavioral/resource/cleanup gates remain binding.

After a clean final CC return, CDC must inspect the actual complete delta and
independently reproduce each proposed row and the mandatory final native/feature/
host/lint/docs/build/PTY evidence. No current runtime acceptance is retained.
Preserve [accepted research evidence](../../arc07-live-interface/slice07-reedline-integration-research/cdc-verification.md)
at its original revision/date as input, not production acceptance. Retrospective
is separate and will be written at actual close. Arc15/02 remains unissued.
