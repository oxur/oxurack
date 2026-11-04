# Slice02 CC return — bounded playback trace

**State:** CC implementation complete; evidence is proposed for CDC review. No
BT row is accepted, and Arc15/Project01 remain open. CC did not start Slice03,
Arc07, or Arc06.

## Pins and ownership

- Issued prompt: `cc-prompt.md`, SHA256
  `56d915ad0be103fa217623fea60096d9b039c6e23ee70f04007e5114247cabe6`.
- Source checkout X: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch
  `codex/arc15-interactive-runtime-foundations`, initial source
  `48b565529a8e6282b6ad5befe8e12c3601538bb7`, final source commit
  `4ff5a4e3136c6c4146d7262c09048c7de49ca908`.
- Planning checkout W: `/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`,
  branch `planning`, initial planning HEAD
  `f4119033be87bc44dc4dddddacca548bb9177d60`.
- All new execution artifacts are in this slice's `artifacts/` directory.
  The pre-existing `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/`
  audit remains protected and untouched. Source and planning commits are
  exact-path commits; the W commit is recorded after this return is staged.

## Implementation summary

`rack-live` now accepts Unix `--trace-capacity` (1–65536; default 4096) and
starts a private byte-only helper before the editor. The helper owns the
inherited stdout stream, validates bounded frames, writes MIDI rows and flushes
before ACK. The parent retains the rack, `Session`, native sender, and UI. Trace
capacity includes reservations and every committed row without an ACK; only
successful native sends commit native-mode rows and consume contiguous IDs.
The no-endpoint path still generates MIDI and writes its rows; it makes zero
native attempts/successes. Reservations are not accepted sends or commits.

The common event delivery path now reserves before native performance sends,
commits only the successful prefix, and continues Session cleanup after trace
admission or native failures. Shutdown services trace and editor together,
reaps helpers before path removal, restores the full terminal state, and
returns failure after forced recovery. Non-Unix retains the synchronous writer
and rejects an explicitly supplied trace capacity. README documents the
limits, failure boundary, and verified no-device save/fresh-load route.

## Row dispositions proposed to CDC

| BT | CC disposition | Evidence and boundary |
| --- | --- | --- |
| BT-01 | proposed-done | CLI/help/bounds and helper dispatch tests in the 81-test example suite; no-device live save/fresh process check preserved in `2026-11-04-runbook-live-retry.*` and `2026-11-04-runbook-fresh-final.*`. The first quoted `save` token failed because rack-live treats quotes as part of a command path; README was corrected to use the unquoted temporary path and then verified. |
| BT-02 | proposed-done | Recording sender/session and trace seam tests cover capacity rejection before sends, failed native prefix, ID continuity, cleanup attempts after sticky trace failure, native cleanup failure continuation, Session.finish despite flush error, and idempotent finish. Example tests pass 81/81. These tests are the native proof; process-pressure runs intentionally use no MIDI endpoint. |
| BT-03 | open | Queue tests cover reservations, bounded capacity, ID exhaustion, 65 retained rows split 64+1, ACK replay/range checks, and contiguous IDs. Protocol decoder tests cover framing. Missing in this slice's actual evidence: a private helper peer matrix for malformed/future ACK/partial EOF and injected write/flush failure after a prefix. Source review is not counted as that runtime oracle. |
| BT-04 | proposed-done | The final held and closed-reader public process cases exit 1, preserve exact committed/write-ACKed/queued/unknown counts and actual trace helper wait status in the editor-owned Fatal, remove helper paths, reap both recorded child PIDs, and witness full termios equality while rack remains alive and after exit. Native cleanup/error/idempotence behavior is covered by BT-02 RecordingSession tests. The held no-endpoint trace still reports generated rows; native attempted/succeeded are correctly zero. |
| BT-05 | open | Final pressure runs keep status/sample service alive during held/released stdout and exercise ordinary quit; canonical PTY covers watch, partial edit, raw child Ctrl-C, parent-only SIGINT, protected credit, and terminal recovery separately. A combined stalled-trace plus watch/partial-edit/parent-cancel oracle was not run. Do not infer that interaction from separate cases. |
| BT-06 | open | Separate slow trace stdout release/failure, slow terminal-output, and a playing pipe-mode 64-command flood are recorded. Slow stderr: 250 ms without terminal reads while trace stdout is drained, 8/8 status outcomes, samples 21→336, 222 strict rows. Playing flood: 64/64 status outcomes, monotonic samples 7→497, 264 strict rows, exit 0. The 64-line PTY attempt was invalid (Reedline combined repeated CR input while busy) and is retained as failed; pipe mode is the corrected independent command-pressure route. Exact successful-process protected-credit high-water is not externally observable and is marked false in its receipt; the separate controlled PTY test proves 32 credits and retained line 33. No actual RecordingSession/native endpoint is claimed for process pressure. |
| BT-07 | proposed-done | Final restricted/host `make test`, all-target default/no-default tests, core/graph gates, builds, lint, strict clippy/docs and canonical PTY are retained. The only warning in no-default test is the pre-existing `unused_mut` in `crates/oxurack/src/cables.rs:414`; `block 0.1.6` future-incompat warning is unchanged. Existing nonempty and 21/22 denominators were not edited. |
| BT-08 | proposed-done | README runbook saves an edited no-device rack, then loads it in a fresh process. The fresh run restored BPM 1000 and inversion probability 0.375; first-process stdout was 8 strict MIDI rows. Exact receipts and the D4 boundary summary are below. No independent acceptance or downstream arc work is claimed. |

## Actual process evidence

The final candidate was built immediately before each required canonical and
trace script. Raw stdout/stderr/terminal files and JSON population projections
are preserved alongside the logs.

- Released stdout: harness prefilled 65,536 bytes to EAGAIN, then restored the
  writer to blocking before spawn. Public sample/status witnesses advanced;
  the reader was released before the 500 ms deadline. The final run emitted 54
  strict product rows after the known prefill, exited 0, and witnessed both
  helper reaps plus full baseline termios equality at 225 ms after shutdown
  while the rack parent was alive. All recorded PIDs were gone after host wait.
- Held stdout: no stdout read occurred before actual rack and host exit. The
  run exited 1. Its editor-owned Fatal reported capacity 4096, committed 66,
  stdout-write-ACKed 0, queued 65, one in-flight unknown row, 84 IPC bytes
  sent, one batch frame written without a stdout ACK, trace helper actual
  SIGKILL 9 status, and paths removed. Both child PIDs were gone and full
  termios was equal at the parent-live witness and after exit. Row counts vary
  with the two-millisecond fixture cadence; the saved JSON is authoritative
  for that execution.
- Closed reader: the run exited 1 with committed 1, ACKed 0, queued 0, unknown
  1, 84 IPC bytes sent, one batch without stdout ACK, trace helper actual exit
  status 1, and paths removed. It generated four rack events and omitted three
  from the trace after the failed admission; because no MIDI endpoint was
  selected, native attempted/succeeded remained zero. Both helpers were
  reaped and full termios matched while the rack parent remained alive and
  after exit. No panic path was observed.
- Slow terminal-output control: 250 ms bounded hold, with stdout reader active;
  8 queued status requests completed, actual sample witnesses advanced 21 to
  336, 222 strict trace rows were delivered, and exit was 0.
- Playing command-pressure control: one pipe write carried 64 status requests
  while 1000 BPM/30 PPQN playback ran. All 64 outcomes completed in order;
  their sample witnesses were monotonic from 7 to 497 and 264 strict MIDI rows
  were delivered. Helper PIDs were gone after parent wait and exit was 0.
  The successful public interface has no exact protected-credit high-water
  report, so the receipt states that missing measure instead of inferring it.
- Canonical PTY final run passed: EOF 12/12 ordered requests; paused 64/64 pipe
  burst; watch/persistence; TTY completion; EOF and raw Ctrl-C; parent-live
  terminal restoration; supported-host parent-only SIGINT under full unread
  stderr output; sample-300 watch/redraw; 32-credit/33rd-retained control;
  failed-paint no-ACK; child SIGINT; and bounded Fatal display.

The editor-owned Fatal is sent before the editor process is reaped. Its output
contains the final trace helper status and trace accounting. The supervisor
then observes/reaps the editor and appends its numeric wait status to its
internal parent result. That post-Fatal editor wait status is not externally
exposed by the approved editor-owned channel; the harness records the editor
PID before exit, its disappearance after rack/host wait, the rack's own exit,
and the while-alive termios witness. No editor exit code is inferred from the
rack exit code. The earlier attempted assertion requiring editor wait status
inside Fatal is preserved as a failed harness assertion and corrected to this
explicit evidence split.

## Failed attempts and correction chronology

Full raw logs are retained; no failed run was overwritten.

1. Initial example tests had two fixture setup failures (77 total); the tests
   were corrected to establish an in-flight ACK and independent exhaustion
   queue. Later suite: 81/81.
2. Initial restricted PTY startup failed with `Operation not permitted` before
   the private socket/helper route. The unchanged host retry was performed.
   First host lifecycle test exposed an incorrect normal-Shutdown EOF
   predicate; EOF is now accepted only after Shutdown was sent with no retained
   rows, followed by successful actual child wait/reap.
3. A broad `ps` shell match reported its own process as a leaked child; exact
   PID sampling superseded it. The macOS `ps sid` option was also unsupported;
   final process metadata uses `os.getsid`, `os.getpgid`, and `tcgetpgrp`.
4. Early held-pipe harness revisions read stdout inside a shared prompt pump;
   each invalid attempt and raw log is retained. Final shared pumps obey the
   no-read barrier through rack and host exit.
5. A temporary diagnostic edit printed supervised parent errors to parent
   stderr. Canonical blocked-stderr recovery then hung at the bounded wait.
   Source review identified the changed `SupervisedRunFailure` suppression
   guard in `rack-live.rs:main`; restoring the original guard fixed the hang.
   Final canonical PTY passed with editor-owned error reporting. No parent
   stderr fallback remains for post-editor errors.
6. The first editor-owned Fatal exceeded the 1024-byte bound because a 500 ms
   deadline cause embedded a complete status that was repeated in final trace
   accounting. Removing only that redundant status snapshot lets the existing
   bounded Fatal carry final counts/helper status/path cleanup; final held and
   closed receipts parse all of them.
7. A 64-line PTY burst during play was invalid input: Reedline combined
   carriage returns while it was busy and produced unknown commands. The
   failed harness/terminal receipt remains. The corrected distinct playing
   flood uses the supported pipe frontend and verifies 64 outcomes and sample
   progression. It does not claim an externally observed success-path credit
   high-water.
8. The first README save rehearsal quoted a command path, but rack-live's
   command parser treats quotes literally. The save failed and raw output is
   retained. The README now uses the unquoted `mktemp` path token; the live
   save and separate fresh load both exit 0 and restore the values.
9. Initial `make lint` failed on scoped rustfmt differences; formatting was
   applied only to the three changed Rust files. Strict clippy then found the
   newline writer and, after compacting the Fatal cause, an unnecessary
   `format!`; both were corrected and the final lint/strict clippy pass.
10. Restricted `make test` is retained at 146 passed, 4 CoreMIDI initialization
    failures, 3 ignored. The unchanged authorized host retry passed 150, 0, 3.
    A final host rerun after the last example-only edit again passed 150, 0, 3.

## Final gates and freshness

Final receipts are dated 2026-11-04 America/Chicago in `artifacts/`:
`2026-11-04-artifact-manifest.sha256` provides SHA256 coverage for 107 files.

| Gate | Final evidence |
| --- | --- |
| `cargo test --locked -p oxurack-core --all-features` | `2026-11-04-gate-core.log`: 463 unit, 5 integration, 9 seeded-context, 2 doctest pass. |
| `cargo test --locked -p oxurack-graph` | `2026-11-04-gate-graph.log`: 68 unit, 1 integration pass. |
| `cargo test --locked -p oxurack --all-targets` | `2026-11-04-all-targets-final-latest.log`; 81 example tests included. |
| `cargo test --locked -p oxurack --all-targets --no-default-features` | `2026-11-04-no-default-tests-final-latest.log`; 81 example tests included, pre-existing `unused_mut` warning retained. |
| Default/no-default `rack-live` builds; `turing-machine-midi` build | `2026-11-04-final-default-before-pty3.log`, `2026-11-04-no-default-build-final.log`, `2026-11-04-turing-build-final.log`; the required default rebuilds immediately precede each final process script. |
| `make lint`, strict workspace clippy, strict workspace docs | `2026-11-04-make-lint-last.log`, `2026-11-04-clippy-final-green.log`, `2026-11-04-doc-final-final.log`. |
| `make test` restricted and authorized host | `2026-11-04-gate-make-test-restricted.log`: 146/4/3; `2026-11-04-make-test-final-host.log`: 150/0/3. |
| Canonical `pty_regression.py` | `2026-11-04-pty-regression-final-after-summary.log`, default build `2026-11-04-final-default-before-pty3.log`. |
| `trace_regression.py` | `2026-11-04-trace-regression-final-playing-flood.log`, default build `2026-11-04-final-default-before-trace5.log`; five final independent cases in `trace-*.json`. |
| README save/fresh route | `2026-11-04-runbook-live-retry.*`, `2026-11-04-runbook-fresh-final.*`; eight MIDI rows and fresh restored values. |
| `git diff --check` and Python parse | `2026-11-04-git-diff-check.log`; syntax checked alongside the command-flood edit. |

The source commit contains exactly the five authorized paths listed above;
X's final `git status --porcelain=v2 --branch` is clean at
`4ff5a4e3136c6c4146d7262c09048c7de49ca908`. The initial default-sandbox
`git add` was denied while creating the linked worktree's shared index lock;
the already-authorized exact-path stage and commit succeeded with host access.
W's staged `git diff --cached --check` reports blank-line-at-EOF and trailing
space findings in original raw command logs (not prose); these terminal bytes
are retained unchanged as evidence. The check passes on the three Markdown
return/plan/ledger files, and no raw receipt was normalized to silence it.

Core, graph, library, and existing musical implementation files were not
changed. Their earlier gates are retained at their actual command/date; final
facade all-targets and workspace make-test were rerun after the final example
change. The default candidate was rebuilt immediately before each final PTY /
trace script. No hardware, cross-host timing, hard real-time, or soak claim is
made.

## D4 boundary / handback

The D3 capability is present in X and documented: finite byte-only stdout
transport, explicit observed service/drain bounds, native-success-prefix
commits, error accounting, cleanup and terminal restoration. D4 remains a
downstream evidence composition, not a claim that this CC has independently
accepted Slice02. CDC should review the proposed BT rows, retain BT-03/05/06
limitations or issue a bounded correction (maximum five rows), then update the
authorized Arc15 composition/retrospective and require fresh Slice03 evidence.
This CC did not edit those records or advance to them.

**Post-review ownership handback:** both X and W are returned with their named
source/planning commits only, clean indexes and no other staged paths. The
protected original audit remains unmodified. CDC is the next reviewer; no
acceptance, main merge, push, release, or follow-on arc action is included.
