# CC correction01 execution receipts

Date: 2026-11-04 local. Packet `cc-prompt-iteration01.md` SHA256
`92a9ecb83df249614c8780c7772026fa2294f95dd2a45f4f5c935f8001a2f3b`.
Candidate X was based at `0a6ec83033901b596a3be79def08b922c9e52253` and remained
dirty only in the four authorized paths during all runs. The final default
`target/debug/examples/rack-live` SHA256 is
`544269de77e6284e1982e795044c5ea6ce7d132e88b36c635e9b11a1ef7d9128`.

## F01/F02 implementation and tests

`supervisor.rs` now carries one private `UiTurnBudget` through control reads,
control writes, data reads+writes, and up to64 control frames. No per-call
allowance reset occurs in `run_supervised`; an exhausted call makes no progress,
and it retains decoded frames. The owner holds the fetched request tail across
outer turns, still services fresh controls before that tail, and suppresses the
next sample/watch work when the turn budget is exhausted. Ordered frontend EOF
has its own event and stays pending until the fetched request tail is discharged;
urgent Cancel/Fatal/Shutdown retain their immediate behavior.

The actual `owner_turn_budget_caps_nine_prepasses_and_stops_when_exhausted`
real-peer test mirrors the supplied eight protected replies and nine calls,
drains the peer after every call, observes combined incoming+outgoing UI bytes
totalling exactly65536 (never exceeding the bound), confirms the budget never
increases, and proves all8 decoded requests remain queued across an exhausted
follow-up. `owner_turn_budget_caps_control_bytes_and_frames` covers the bounded
64-frame path and a one-byte real control write allowance; the existing
one-byte shared data-pump test remains. The actual three-request EOF regression
fetches IDs1–3, executes1, observes the first safe deferral, then the ordered EOF
marker on the second control prepass after2, and proves3 remains executable
before EOF cleanup. This preserves the supplied contrary two-request pass and
the established 12/12 and64/64 canonical pipe populations.

## Corrected F03/F04 script receipts

`shutdown-regression.log` is the complete fresh-default host-access run of
`python3 crates/oxurack/examples/rack_live/shutdown_regression.py`. It includes
two current no-result routes, combined held stdout+stderr, partial/raw-byte,
editor-only and trace-only worker death, public closed-stderr, and positive
save/fresh. The no-result rack exits were1 at2211.1ms and2214.0ms; combined
held output and both workers are recorded. Partial/raw exits1 within4s with the
raw key receipt explicitly unasserted. Each corrected recovery records both
actual child PIDs, rack S+ state on both sides of the complete termios read,
baseline/during/final arrays and equality. Public closed-stderr exits1 with
stdin still open, stdout reader active/empty, both helpers gone and owned paths
removed. The positive run preserves `sta` through the actual sample300
ParameterChanged watch redraw, completes the new `tus` status at q=.5, saves a
fresh path, reopens in a distinct process at sample0, and confirms BPM1000,
q=.5, note/author, empty strict stdout, successful quits and nonempty strict
MIDI trace. The debug-only existing sample fixture is not disclosed as a user
workflow setting.

`pty-regression.log` and `trace-regression.log` are complete fresh-default
canonical and trace script receipts. Before each full script a default
`cargo build --locked -p oxurack --example rack-live` completed successfully.
The trace log records its populations, process identities/states, source head,
and hashes. The latest shutdown run used the same fresh default build and
completed exit0. The earlier restricted attempt is not overwritten: it failed
at `os.setsid()` before rack spawn with `PermissionError(1, 'Operation not
permitted')`; the same full script then passed under the authorized host-access
retry. It is a harness permission failure, not product behavior.

## Fresh gates and retained limits

Final observed gates: `cargo test -p oxurack --example rack-live` 98/98;
facade `cargo test -p oxurack --all-targets` exit0 and
`cargo test -p oxurack --all-targets --no-default-features` exit0; no-default
rack-live build, default MIDI example build, warning-denying facade docs,
`make lint`, strict workspace all-features/all-targets Clippy (`-D warnings`),
warning-denying workspace docs, Python AST parse and `git diff --check` all
exit0. No-default test output retains an existing unused-mut warning in
`crates/oxurack/src/cables.rs`; Cargo continues to report existing `block
0.1.6` future incompatibility. These are not new changes.

Retained from the independent0a/date work, not relabeled fresh here: core
479/0/0, graph69/0/0, workspace1129/0/3 and restricted make population
1115/4/3 including RT146/4/3. Original failure classification, CoreMIDI
restriction and one unchanged authorized host retry remain in the prior CDC/CC
artifacts. CDC's separate pinned-old observation is the accepted4012.1ms
no-result negative; no old trial was rerun. The earlier CC4100 receipt retains
its numeric-only timing limitation and stale2300ms prose exactly as already
documented.

## First failures and recoveries retained

1. The first focused `cargo test` used `--exact` without the module-qualified
   name and ran0 tests; the corrected substring invocation ran the intended
   real-peer test1/1.
2. The first EOF regression overasserted that EOF must surface on its first
   service pass. It failed because the existing transport safely defers newly
   observed EOF until its next WouldBlock observation. The issued two-prepass
   sequence was restored; the fixed test passed1/1.
3. The first budget fixture attempted65 control frames against the existing
   64-frame receive bound and failed at `control read: IPC receive queue is
   full`; it was corrected to the existing bounded64 population. A separate
   attempt queued64 outgoing frames in addition to InitialCredits and hit the
   existing control outbox; corrected to63 queued frames. Neither attempt
   changes the product contract.
4. Initial budget assertions treated outgoing bytes as the entire data budget;
   observed outgoing bytes alone were65131/65176 because actual incoming request
   frame bytes also consume the shared limit. The permanent receipt now counts
   peer-observed output plus exact encoded input and asserts their combined sum
   is65536. The first full rack-live run was97/98 because it incorrectly
   expected the retained inbox to be empty; the corrected assertion requires
   all8 decoded requests to remain queued and the complete suite passed98/98.
5. The first restricted full shutdown script failed before rack spawn at
   `os.setsid()` with EPERM. The same full command, not individual bypasses,
   passed with the authorized foreground host-access retry. Both attempts are
   kept distinct in the execution record; the current complete host run is the
   canonical receipt.

No extra source path, public hook/API, dependency, runtime, PTY family, endpoint,
old trial, or non-Slice03 scope was introduced. All8 CS rows remain proposed-done
only pending independent CDC reproduction and disposition; all7 Arc15 rows
remain open for CDC composition.
