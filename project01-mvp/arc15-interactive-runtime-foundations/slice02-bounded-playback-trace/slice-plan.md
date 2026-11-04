# Bounded playback trace

Status: OPEN v1.0,2026-11-03 local. Eight BT rows open,0/5 corrections executed.
Current assignment: [cc-prompt.md](cc-prompt.md), initial implementation, not acceptance.
Immutable prompt SHA256 `56d915ad0be103fa217623fea60096d9b039c6e23ee70f04007e5114247cabe6`.

## Authority and useful increment

Duncan's whole-Arc15 Autonomous authorization and approved supervised-process
OptionA remain actual authority; see [arc preflight](../arc-plan.md#autonomous-execution-authorization--2026-11-03)
and [approvedA](../arc-plan.md#d2-option-a-approved-2026-11-03).
CDC /root/cdc_slice02 gpt-6.1-sol/high designs/reviews; fresh CC
/root/cdc_slice02/arc15_slice02_cc gpt-6-luna/high, fork_none, implements.
Backend identity beyond selected settings is unknown. Parent coordinates only.
No new model, architecture, investigation budget or Operator answer is inferred.

Deliver the existing live instrument with a finite ordered trace queue and
supervised byte-only stdout sink. A slow trace consumer no longer directly
blocks the rack owner inside Write; saturation/stall explicitly stops playback
and attempts MIDI/editor/trace cleanup. This is a reviewable candidate on the
dedicated branch, not main integration or a physical timing guarantee.

X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations,
branch codex/arc15-interactive-runtime-foundations, clean accepted input
48b565529a8e6282b6ad5befe8e12c3601538bb7. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning,
P=W/project01-mvp, A=P/arc15-interactive-runtime-foundations, D=this directory.
CDC owns W/index through issue; thereafter CC solely owns mutable X/index and
W writes ONLY this slice's execution notes, proposed ledger/closing report and
new CC artifacts. No concurrent CDC W/source writer or unstable-source review.
Explicit clean handback returns ownership for independent review. Protect
main5bca1aa, accepted S9b593c2, research I7f0ab22 and the sole untracked original
audit. No main/PoC merge, push/PR/release/endpoint, Arc07 work, new dependency,
library selection, FD redirection/inherited O_NONBLOCK or raw-worker detachment.
Complete02 then03/fresh arc composition/retrospectives; STOP before Arc07/06.

## D3 resolved for this delivery

CDC selects the practical policy within the approved arc, not a new Operator
attestation. The binding detailed contract, worked event reservation/native
failure transition, helper protocol, concurrent stop and tests are in
[the issued recipe](cc-prompt.md#binding-d3-contract).

Unix defaults:4096 retained events, configurable --trace-capacity 1..65536;
one in-flight batch <=64 events; oldest committed unacknowledged row500ms
observed-service deadline;16KiB combined trace IPC read/write per owner turn;
1500ms stop drain concurrent with UI. Reservations occupy capacity but allocate
no sequence ID and are not accepted rows. Only actual successful native sends
(or trace-only events) commit contiguous IDs. Failed native sends release the
unused reservation; no phantom row/hole. Cleanup attempts remain mandatory even
when trace admission fails, with incomplete trace and unsent/unknown populations
explicit. Helper ACK follows complete stdout write+flush; it proves neither
human receipt nor durable storage. Never retry uncertain output.

On successful completion stdout is exactly complete ordered MIDI rows. A failed
OS write/terminated sink can leave an unknown byte prefix/partial final row;
that stream is explicitly incomplete/nonzero, never accepted as a valid trace.
This qualifies the existing Write failure boundary, not a permission to mix UI
bytes or silently drop MIDI. Native send/file commands remain synchronous and
owner-local; deadlines are serviced when the owner runs, not preemption,
hard realtime, catch-up or hardware jitter. Existing non-Unix synchronous line
fallback is retained/documented without a false supervised-pressure claim.

## Source and preservation

At48b, rack-live.rs owns a session-long stdout BufWriter; control::deliver_drained
records Generated, sends native/Sent, writes trace, and breaks on trace failure.
finish_owner_core stops/resets/drains/Session.finish before UI waits. The recipe
introduces a private event-level TraceSink adapter; it keeps existing Write
test writers/fallback on shared handlers instead of copying the controller.
Lifecycle pause/reset/load/restart/unload/remove drains use cleanup semantics;
sample delivery uses performance admission. Source/Scope/engine/version/RNG/
persistence/fixtures/library/RT and native Session remain unchanged.

Preserve01's actual paint barrier/ExternalBreak terminal rule,32 credits and
checked IDs,36 UI-envelope/64KiB UI-turn limits, cancellation ordering, helper
ownership, exact input/EOF behavior and safe full terminal restoration. Retain
the original nonempty1000 continuation/2000 fresh comparisons, Scope/negative
controls and21+22 observation assertions. Existing user runbooks remain usable.
The full keyboard/stalled-watch/no-protected-result liveness and expanded fault
matrix remain03/D4, not claimed by02's parent-SIGINT or trace proofs.

## Verification and evidence home

All eight [ledger](ledger.md) rows require independent CDC disposition in
cdc-verification.md after stable CC handback. CC proposed-done is attestation.
Complete current native/feature/build/lint/strictdocs gates and actual finite
trace/PTY checks in the prompt; retain restricted failures and actual authorized
unchanged host retry separately. Prior01 native proof stays at9f/date until
freshly reproduced; no inherited result is relabeled current. Supporting
artifacts/ is allowed only for needed raw gate/runtime receipts and reproduction
of pressure/error/order claims; use canonical records first, no generic verifier
platform, binary/archive duplication or per-command inventory by habit.

## Author readiness —2026-11-03

1. Source-grounded: accepted48b main run/Cli, actual supervised loop/finish,
   shared handler/delivery/tick/Write tests, Session1–175, protocol framing,
   supervisor startup/reap and existing PTY helpers inspected. Clock rack1–235
   read initially clipped; recovered1–100/101–200/201–235 BEFORE D3 use;
   ClockConfig::try_new verified1000BPM/30PPQN/1ms validity. No probe/source edit.
2. Design-complete: prompt D3 fixes finite capacity/ACK/ID/prefix/failure/shutdown
   and platform rules, including reservation versus commit and cleanup bypass.
   D4 is later; no unresolved consequential decision is delegated to CC.
3. Guideline-applied: guide07/template fully refreshed; PM wayfinder/02/03
   fully refreshed. Rust EH01–03/CA01–10/OB17/CLI27/43 retained from full01
   author loads, with EH/CA opening and TR02/03/12 refreshed for private trait
   coherence/ownership. Concrete applications and accessible CC loads in prompt.
4. Executable: same-binary byte helper/private Unix IPC; no Rack/Session Send
   requirement, dependency/manifest or runtime redesign. Worked reservation
   failure and actual pipe/recording-sender routes fit real available APIs.
5. Falsifiable: finite cap/native-failure/ACK-negative tests distinguish accepted
   rows from reservations; held-full actual stdout rejects the old blocking
   owner path, and real cleanup/strict bytes/termios/reaps reject fake success.
6. Coherent/portable: eight rows map recipe/gates, bounded manifest before
   dependent edits, explicit source/evidence paths and same-model fresh context
   with normal recovery headroom. Only02 is opened; no future placeholder.

This is CDC author self-review, not independent implementation acceptance.

## Assignment history

| Date | Assignment | Source | Reason/status | Corrections |
| --- | --- | --- | --- | --- |
|2026-11-03|cc-prompt.md|48b565529a8e6282b6ad5befe8e12c3601538bb7|Initial02 issued after readiness; fresh selected CC assigned, serial ownership on dispatch|0/5|

## CC execution notes

CC records actual bounded intake extents/source/caller coverage, source-cited
contract readback BEFORE dependent edits, recovery and gate/attempt chronology
here. Capture original stdout/stderr logs before projecting test populations so
tool clipping does not require rerunning an unchanged gate. Missing reads are
recovered prospectively, never backdated. No execution is yet attested here.
