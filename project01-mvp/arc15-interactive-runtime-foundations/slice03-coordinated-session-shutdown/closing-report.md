# CC proposed close — coordinated session shutdown

Date: 2026-11-04 local. Initial Slice03 assignment from accepted source
`ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca`; immutable prompt SHA256
`953648a0228390bbc6a502fcf5d284f173e9ccddd0ceea0374a995263e8e0843`.
This is the CC implementation return, not CDC acceptance. All eight CS rows
are proposed-done below; all seven Arc15 composition rows remain open. CDC must
independently review the stable handback, decide the ledger, perform fresh Arc15
composition, retrospective and project bubble-up. Stop remains before Arc07/06.

## Source change and contract

The candidate implements renderer-owned 100ms coalesced progress and strict
positive epoch handling, UI private protocol v2, a 1500ms parent observed-service
deadline, bounded frame coalescing without partial-frame corruption, control /
ACK /publication /progress-before-deadline ordering, and native → trace → editor
failure cleanup. Renderer health is not a paint ACK, credit release, key receipt,
execution or human receipt. Admission stop alone does not suppress actual
renderer progress. Ordinary command errors continue as protected outcomes.
Trace protocol, public API, manifests, dependencies, playback and native sender
ownership are unchanged. README records limits and the actual no-device user
workflow; the new finite `shutdown_regression.py` covers actual process faults.

## Per-row CC proposed dispositions

| Row | CC disposition | Evidence and remaining interpretation |
| --- | --- | --- |
| CS-01 | Proposed-done | Actual renderer slot/rate/exhaustion/credit gate, worker forwarding, positive/zero/stale/deadline tests; focused example gate 95 passed. No claim health proves paint or delivery. |
| CS-02 | Proposed-done | Actual parent ordering and original framed Cancel; full-book32 + retained33, paint ACK non-release, ordered12 requests/64KiB EOF and burst64 preserved in canonical PTY run. |
| CS-03 | Proposed-done | `run_supervised` RecordingSession dirty-held-note proof for renderer expiry with peer alive/progress stopped; separately preserved framed Cancel path; first cleanup NoteOff error retained while later NoteOff/CC attempts happen; repeat finish returns same error without sends. |
| CS-04 | Proposed-done | Untouched accepted binary SHA `9ab7fb042838370af1fae2800b28930a751bce0be3b93e52bb866153ae6fddc1` remains alive/no-result through 4100ms. Repaired no-result exits1 at2229.8ms and2257ms; partial/raw case exits1 at3180.6ms under the 4s bound. Actual host/rack/editor/trace identities, actual worker reaps, rack-parent `S+` bracket around full termios reads, final state equality, unread terminal barrier and no parent signal/watchdog are recorded. Raw key receipt is not asserted. |
| CS-05 | Proposed-done | Actual current candidate editor-only and trace-only worker death; public `run_supervised` pipe closed-stderr with stdin still open/stdout read active; combined held stdout65536 + PTY1024 unread to rack exit. Canonical PTY and all six trace routes also pass. Child-only controlled closed-stderr is retained as a distinct complementary route. |
| CS-06 | Proposed-done | Real pipe command sequence: q=.375 unchanged across invalid set, missing load/save, note/label errors; missing file absent; later q=.5 succeeds, status/getters continue, exit0, stdout strict. |
| CS-07 | Proposed-done | All prescribed core, graph, facade all-target/no-default, doc, example builds, lint, strict Clippy/rustdoc and focused gates passed. Restricted `make test` 146 pass/4 CoreMIDI-initialization failures/3 ignored; one unchanged authorized host retry passed. Keep those outcomes distinct. |
| CS-08 | Proposed-done | README no-device save/fresh literal succeeded on the one authorized host retry. New actual foreground workflow reports increasing samples `[31,54]`, 52 MIDI rows, authored note, saved/fresh getters and status, fresh exit0. This is software evidence, not human musical attestation or native endpoint evidence. |

## D1–D4, five recommendations and bubble-up

D1 retained protected outcomes, explicit delivery/ACK distinction, bounded
admission and IDs; no health-as-credit or audit-as-delivery shortcut. D2 retains
full-session Cancel, no partial-input execution, owned foreground editor and
actual joins/restoration. D3 keeps ordered finite trace behavior, strict
MIDI-only stdout and explicit failure/accounting without changing trace code or
native sender ownership. D4 is implemented as issued: renderer-only health,
100ms cadence, 1500ms observed-service deadline, UI v2, event/deadline ordering,
ordered EOF, cleanup ordering and explicit failed recovery.

The five Arc15 capability recommendations remain the composition frame:
(1) single Reedline owner and single rack/native owner with bounded owned
messages; (2) protected typed outcomes versus coalescible watch presentation;
(3) reserve outcome capacity and reject/stop visibly without silent accepted
command loss; (4) coordinated full-session cancellation, MIDI cleanup, editor
interruption/join and terminal restoration with aggregated errors; (5) finite
ordered trace buffering and explicit stall failure while retaining MIDI order
and retry semantics. This slice adds renderer-liveness detection and shutdown
proof without expanding those recommendations into a new async runtime or
hard-realtime guarantee.

Bubble-up to Arc15: this usable current candidate covers the final planned
increment. CDC still owns all seven arc rows and must review against accepted01
and02, verify exact tree/populations independently, fresh-compose all three
usable increments, retain silent-drop accounting, and write retrospective and
project-level bubble-up. The renderer health signal proves only loop progress;
no OS-wide write-interruptibility, physical timing, hardware, Windows, endpoint
or human-receipt claims are made. No new defect, dependency, public API change,
resequence or Arc07/06 scope was found.

## Gates, failures and limits

The fresh default binary used by the final canonical runtime scripts was
`ad334629b025d521e6e10a39d08c60c1cd4268c4d7cd6ddfadd0b601d030368f`, source
`ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca`, dirty only for scoped Slice03
changes. `pty_regression.py`, `trace_regression.py` (six cases), and
`shutdown_regression.py` all passed. Final focused rack-live tests:95/95. The
core, graph, facade all-target, no-default, docs, example build, make lint,
strict workspace Clippy and strict rustdoc results are logged under
`artifacts/cc-initial/gates/`. `make test` restricted failed only four MIDI
initialization tests (146 pass,4 fail,3 ignored); the single unchanged authorized
host retry passed all workspace tests/doctests. Existing `block 0.1.6`
future-incompatibility warning remains.

Failed and recovered setup attempts are not relabeled as product behavior:
integer-vs-bytes prefill TypeError; restricted Unix socket / `Operation not
permitted`; initial SIGHUP/host and helper-discovery phase attempts; a 2300ms old
alive observation short of the >4s oracle; initial progress-frame reader failure;
initial harness command-accounting assertion. Exact existing logs/receipts stay
in `artifacts/cc-initial/`, together with the accepted old 4100ms negative. Its JSON
`wait_without_external_stimulus_ms` is4100 and adjacent log exit is0; the inherited
`harness_cleanup` sentence still says2300ms from the prior receipt and remains an
explicit preserved metadata erratum, not a second duration claim. The accepted old 4100ms negative,
current script output and native/feature/static gates. The README literal run
was restricted once and failed at startup, then passed on its single authorized
unchanged host retry. The summary log states that its temporary process streams
were not separately retained; no stream detail is reconstructed after the run.

## Artifact inventory

`artifacts/cc-initial/old-no-result-stall-4100.{json,log}` is the final
old-source negative. The original initial setup/retry logs remain beside it.
`artifacts/cc-initial/trace-*.json`, `.stdout.bin`, `.terminal.bin` are the six
trace receipts. `artifacts/cc-initial/gates/` contains core/graph/facade/doc/
build/lint/strict/gate logs, final PTY/trace/shutdown outputs and prior failed
attempt logs, including restricted `make test`. `readme-no-device-literal.log`
retains its restricted and host-run summary. No executable/binary dependency
payload or unrelated audit is included.

## Exact handback

Source commit: `0a6ec83033901b596a3be79def08b922c9e52253` on
`codex/arc15-interactive-runtime-foundations`, parent `ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca`, exactly the seven X paths named above. W is committed separately with only `slice-plan.md`, `ledger.md`, this report and `artifacts/cc-initial/`; its hash is returned in the handback message. Both worktrees are verified clean with empty indexes after commit. The sole original untracked audit remains untouched. I explicitly relinquish X and W/index ownership to CDC for independent review.

No push, merge, release, endpoint or unrelated worktree cleanup occurred.
