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

## Correction01 CC return — 2026-11-04 local

**Current state:** correction01 implementation and required fresh checks are
complete and proposed for CDC review. This is a correction of the candidate
committed at 4ff5a4e, not independent acceptance. It executes correction 1/5.
No BT row or Arc15 row is self-accepted. No Slice03, Arc07, or Arc06 work began.

### Source pin and scope

- Correction prompt: cc-prompt-iteration01.md, full immutable prompt SHA256
  58e7bc520a17bfde80ca6ea0ce9389e48a745c3b3c099cf942909829fd4218eb.
- X source commit: ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca on
  codex/arc15-interactive-runtime-foundations. It contains exactly
  crates/oxurack/examples/rack-live.rs,
  crates/oxurack/examples/rack_live/control.rs,
  crates/oxurack/examples/rack_live/trace.rs, and
  crates/oxurack/examples/rack_live/trace_regression.py. The index and
  worktree are clean after commit.
- W is still on planning. This correction return, current ledger append, plan
  chronology and artifacts are the only permitted W changes. The existing
  untracked project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28 audit
  was not read for modification, staged or changed.
- No manifest, lockfile, dependency, library, protocol, supervisor, fixture,
  playback, endpoint, or public high-water instrumentation change was made.
  Native sender and Session remain parent-owned. Helper remains byte-only.

### Corrected behavior and discriminating controls

- F01: queue reservation does not allocate IDs or publish an in-flight range.
  Full frame write publishes it; only a matching ACK retires it. A well-formed
  positive range entirely behind the retired prefix is an idempotent no-op.
  The stale no-op preserves a different prepared frame's partial byte progress
  and deadline. Real ProcessTrace/UnixStream tests cover premature partial
  frame ACK rejection, published ACK retirement, stale replay, wrong current
  range and future/malformed cases. A 65-row retained queue emits valid
  ordered 64+1 frames; a single 65-row wire batch is rejected.
- F02: one absolute startup deadline begins before accept and covers Ready,
  preserving fragmented decoder state across nonblocking waits. Primary
  startup errors retain cleanup service, forced-reap and helper status details.
  The source-level old behavior used discard-only cleanup callers. The pre-fix
  unique-stub test itself was not executed; it remains explicitly unexecuted.
  A separate POST-repair temporary mutation discarded service and force-reap
  failures. Its first compile attempt failed only because the now-unused
  Option type was ambiguous; that raw attempt is retained. The compiling
  mutation run failed the unique stub specifically on absent service-error
  retention. The exact corrected rack-live.rs snapshot was restored, SHA256
  947d436b69ba7931e546b08d4530a2ed0492d3b5d64ee01e4d0dda2cbae29e6a, and the
  repaired unique stub passed 1/1. This sensitivity control is not described
  as a pristine-4ff or pre-repair run.
- F03: one shutdown-drain epoch serves trace and UI debt. Trace finalization
  precedes any editor force/restore and retains trace error details; forced
  recovery is reported as failure. The old-order negative recorded editor
  force while trace force count was zero. The repaired existing peer test
  records native NoteOff/CC123/CC120 cleanup first, then trace finalization
  while the editor child is still alive, followed by actual editor reap. Its
  expected overall result is failed recovery, not graceful shutdown.
- F04: actual helper/service/writer oracles cover startup fragmentation and
  truncated EOF, ACK publication and stale state, malformed/oversized/
  truncated control input, ordered 65-row 64+1 peer delivery, partial write
  and flush failure without ACK, contiguous IDs, capacity/exhaustion, and
  replay/wrong ACK ranges. The focused trace suite passes 12/12. The complete
  rack-live example suite passes 90/90.

### Final fresh gates

After the final source edit, the following commands were run from X; raw
stdout/stderr, exit results and full test populations are preserved in
artifacts/cc-iteration01/:

| Command | Result |
| --- | --- |
| cargo test --locked -p oxurack --all-targets | exit 0; final log lists every target, including 90 rack-live tests |
| cargo test --locked -p oxurack --no-default-features --all-targets | exit 0; final log lists every target, including 90 rack-live tests |
| cargo test --locked -p oxurack --doc | exit 0; 1 passing and 3 compile-fail doctests |
| cargo build --locked -p oxurack --example rack-live | exit 0; fresh default process binary |
| cargo build --locked -p oxurack --example rack-live --no-default-features | exit 0 |
| cargo build --locked -p oxurack --example turing-machine-midi | exit 0 |
| make lint | final exit 0 |
| cargo clippy --locked --all-features --workspace --all-targets -- -D warnings | final retry exit 0 |
| RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --all-features --no-deps | exit 0 |
| Python AST parse for trace_regression.py and pty_regression.py; git diff --check | pass |

Strict Clippy's initial final-source run found a collapsible nested if in the
forced-recovery branch. That raw failing log is retained; the local collapse
was the only follow-up source change. Fresh final make lint, strict Clippy,
both all-target configurations, doctests, no-default build, turing build,
Python parse, and subsequent default builds/process scripts passed. The
existing block 0.1.6 future-incompatibility warning remains. Core, graph,
RT/full workspace, and earlier restricted host records retain their real
4ff/date because no library, dependency, lockfile, fixture, module or protocol
changed; affected shared native-prefix/cleanup behavior was rerun in facade
all-target tests.

### Final actual processes

The default rack-live binary was rebuilt immediately before each complete
canonical PTY and trace script. Both builds produced SHA256
9ab7fb042838370af1fae2800b28930a751bce0be3b93e52bb866153ae6fddc1. The
default sandbox canonical attempt failed at private-socket setup with
Operation not permitted. The unchanged retry used the already-authorized
host substrate and passed. The final trace script also ran with that
authorized host mode. The exact invocation/raw logs and all raw streams and
JSON population receipts are under artifacts/cc-iteration01/. Receipts truthfully
identify source HEAD 4ff5a4e and dirty candidate state at run time, before the
correction source commit.

- Released stdout: the harness prefills 65,536 bytes to EAGAIN, restores the
  writer to blocking, then spawns product. Product emitted 56 strict MIDI
  rows after prefill, with sample witnesses 27 and 52; exit 0. Rack is not the
  controlling-session leader. Parent was S+ before and after full termios
  read, full termios matched while parent was alive and after exit, and both
  helper PIDs were absent after owned cleanup.
- Held stdout: no shared prompt/status/finish pump read stdout before actual
  rack/host exit. Automatic oldest-row age stop, no quit or signal, exit 1:
  committed 167, stdout-write-ACKed 0, queued 166, in-flight unknown 1,
  trace helper actual SIGKILL status 9, paths removed. Rack parent was S+ across
  the parent-live full termios witness; both helpers were reaped and final
  termios matched. This is the intended failed bounded recovery result.
- Combined held stdout + watch + painted unsubmitted partial command + direct
  parent SIGINT: exit 1, committed 30, ACKed 0, queued 29, unknown 1, helper
  SIGKILL status 9, watch Reset after partial was observed, partial command
  was not submitted, paths removed. The stdout barrier held through parent
  exit; parent-live and final termios equality and actual reaps are recorded.
- Closed reader: exit 1 and helper exit status 1, not panic 101; committed 1,
  ACKed 0, queued 0, unknown 1, paths removed. Product records generated=4,
  trace_omitted=3, native_attempted=0 and native_succeeded=0. It generates
  rack cleanup/MIDI rows with no endpoint, but does not claim native sends.
- Slow stderr: 250 ms bounded terminal-output hold with trace stdout reader
  active; 8/8 status outcomes, samples 20 to 329, 222 strict MIDI rows, exit 0.
- Playing pipe flood: 64 status requests in one write while playing; 64/64
  outcomes, monotonic sample range 8 to 502, 268 strict MIDI rows, exit 0.
  Public success-path protected-credit high-water is not externally visible;
  its receipt says false. Independent controlled PTY evidence covers 32
  credits and retained input 33; no high-water API was added.
- The canonical PTY suite passed its existing finite cases: EOF 12/12 ordered
  requests, paused 64/64 burst, watch and save/fresh persistence, TTY completion,
  clean EOF and Ctrl-C, parent-live terminal restoration, supported-host
  parent-only cancellation with a separate host session leader, sample fixture,
  controlled 32-credit/33rd-retained case, failed paint with no ACK, child
  SIGINT, and bounded Fatal. The historical self-session-leader opt-in was not
  run. For the same live editor, numeric final wait status is externally
  unobserved because editor-owned Fatal precedes that child's reap. PID
  disappearance after rack/host wait and rack's own exit are recorded; no
  editor exit code is inferred from rack exit.

### README save/fresh route and retained failures

The README no-device command sequence was run with separately captured stdout
and stderr. An initial attempt targeted the planning artifact directory for
the application's save file; the application got Read-only file system. Those
raw streams remain. The documented fresh mktemp route was then used in /tmp:
both processes exited 0; first stdout contained ten strict MIDI rows; fresh
stdout was empty; fresh stderr reported clock BPM 1000 and
tm_main.inversion_probability 0.375. The saved file SHA256 and exact tmp path
are retained. The final candidate's README itself was not changed in this
correction.

Other failed attempts are not hidden or counted as green evidence: wrong
F01 exact-test filter and fixture setups, premature-ACK negative, old
trickled-Ready deadline negative, F03 old trace-force-count-zero negative,
F04 initial capacity fixture failure and corrected retries, post-repair F02
mutation's mutation-only compile failure and behavioral negative, the initial
strict Clippy failure, sandbox private-socket failure, and read-only runbook
save attempt. The original pre-fix F02 unique-stub execution remains
unexecuted. No watchdog is called success.

### Current CC row proposals

Correction01's current evidence proposal for each row is recorded in the
ledger's dated appendix. CC proposes BT-01, BT-03, BT-04, BT-05, and BT-08
done based on the new source/tests/process/runbook evidence; BT-02/06/07 keep
their prior independently supported done status at the original 4ff/date and
have the fresh correction gates listed. This is not acceptance: all statuses
await CDC review, and all seven Arc15 rows remain open. The only stated limits
are the separately retained unexecuted pre-fix F02 unique-stub run, no
externally visible success-path protected-credit high-water, the editor's
post-Fatal numeric wait status, unrun historical self-session-leader opt-in,
and unchanged-hardware/cross-host limits.

### Stable handback

Source X is committed at ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca with a
clean index/worktree and only the four authorized correction source paths.
The exact-path W planning commit and its hash are reported in the final
handback message. Both clean indexes and worktrees, exact path sets, and both
commit pins are returned to CDC for independent review. Protected audit path
remains untouched. No merge, push, PR, release, endpoint, self-acceptance, or
follow-on arc work is included. The 93-file SHA256SUMS manifest covers the new
correction artifacts (the manifest does not checksum itself).
