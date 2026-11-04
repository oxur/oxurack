# Slice03 correction02 CC execution receipts

Date: 2026-11-04 local. Immutable packet SHA256
`adbd9e2cce0eb49cb51aaa50701c06718e3f301c3bfd8255bf78533b423783e1`.
Source candidate began clean at `5779685f0eea37d4a1da65ceccf74eaf0f398104`
on `codex/arc15-interactive-runtime-foundations`. Current CDC verdict and
`artifacts/cdc-5779685/README.md` were read before source edits. The earlier
scratch yielded-tail attempts did not establish the yielded exhausted-tail state;
there is no executed pristine current runtime negative. The bounded helper/state
proof below is the new evidence. CDC's independent old-source 4012.1ms no-result
negative remains CDC evidence; no old-binary trial was repeated.

## Source change and deterministic proof

Only the three authorized X paths changed:

- `crates/oxurack/examples/rack_live/control.rs`: Request and InputRejected
  stop/deadline/cancellation adjudication now precedes budget-only deferral.
  Already-stopping requests use the shared private cancellation-accounting
  helper. The owner calls the same stop-tail accounting transition before
  sample/watch work or shutdown waits. The graceful break explicitly requires an
  empty fetched tail; the child-already-exited iteration also reaches this
  accounting transition. Existing ordered EOF still carries and processes its
  tail rather than converting it to cancellation. Any failed ID admission,
  retention, or publication is aggregated as an explicit failure.
- `crates/oxurack/examples/rack_live/supervisor.rs`: one `#[cfg(test)]` method
  marks the existing UI turn budget exhausted after the peer has actually
  yielded the fetched event state; production policy/counters are unchanged.
- `crates/oxurack/examples/rack_live/shutdown_regression.py`: the existing
  positive save/fresh route now explicitly asserts `not replay.stdout` before
  its strict MIDI-only empty-output assertion. No process scenario or user
  workflow was added.

`control::tests::stopping_accounts_exhausted_fetched_tail_once_before_credit_release`
uses the existing `ChildSupervisor::test_with_peer` and
`take_events_with_budget` to fetch Request ID1 and InputRejected ID2, then marks
the budget exhausted. The actual control-only service receives an urgent Cancel;
the production `account_stopped_tail` transition drains the queued events. The
real wire outcomes are ordered `CancelledBeforeExecution` / `NotStarted`, repeat
stop creates no duplicate, the mutation parameter and sample count remain
unchanged, and retained credits remain held through publication and release only
after actual peer PaintAck frames. This is a deterministic production-helper and
owner-transition test, not an end-to-end yielded-tail run of `run_supervised` and
not evidence of a pristine old-binary runtime negative. All98 pre-existing
rack-live tests/assertions remain; the new full example population is99/99.

## Current final receipts

The final candidate was stable before this run. `rack-live-final-tests.log`
records `cargo test --locked -p oxurack --example rack-live`:99 passed,0 failed,0
ignored (98 prior tests plus this one). The focused final command passed1/1; its
initial warning-only run and corrected rerun are preserved in `focused-first.log`
and the neighboring history.

`facade-default.log` records22 populations totaling301/0/0;
`facade-no-default.log` records22 populations totaling299/0/0;
`facade-doc.log` records4/0/0. Default/no-default rack-live builds, MIDI example
build, `make lint`, strict all-feature/all-target workspace Clippy,
`RUSTDOCFLAGS=-D warnings` workspace docs, `cargo fmt --all -- --check`, Python
AST parse and `git diff --check` all exit0. Per-command outputs and commands are
retained in the correspondingly named `.log` files. The current no-default
configuration retains the pre-existing unused-mut warning in `cables.rs`; Cargo
continues to emit the existing `block 0.1.6` future-incompatibility notice.

The final full scripts were run with authorized host access, each after its own
fresh `cargo build --locked -p oxurack --example rack-live`:

- PTY script exit0, actual elapsed10.375s.
- Trace script exit0, actual elapsed10.043s.
- Shutdown script exit0, actual elapsed16.203s; it includes the F04 fresh
  empty-stdout assertion, existing no-result/combined/partial routes, both
  actual helper-worker deaths, closed stderr, and the existing positive
  save/fresh workflow.

All three fresh builds and scripts used binary SHA256
`8345ad35b1589a427b51fc65a06543b7c299174ebcb9c4c1f18c5efb21764817`.
Full script stdout and actual elapsed fields are in the `*-host-retry.log` files;
`script-host-retries.json` retains the measured times and statuses.

Restricted runs of all three full scripts failed before meaningful product
behavior at rack startup with `Operation not permitted (os error 1)`. Each
restricted attempt had its own fresh default build and binary
`fc2758415aa2f034de7d7e639d0c5e189743a95be5ae5909e5fbb2ed604ac7f7`. The
restricted PTY failure occurred in the unterminated final pipe-line fixture;
trace failed at initial released-before-deadline PTY startup; shutdown failed
at rejected-command pipe startup. The same complete three scripts then passed
on authorized host access. These restricted attempts are preserved in the
plain `pty-regression.log`, `trace-regression.log`, and
`shutdown-regression.log`; their host retries are separate files. An earlier
host retry also passed but overlapped the final test-helper refinement and is
retained under `pre-final-script-host-retries/`, explicitly intermediate.

The first formatting check found only rustfmt layout differences in the new
helper/test; after formatting, the final format check passed. The first focused
compile emitted one unused-import warning; that import was removed. A later
focused run emitted one test-only `unused_mut` warning; it too was removed
before the stable final gates. All intermediate receipts remain in this
artifact directory and `pre-final-helper-revision/`; no first failure is
reclassified as a product failure.

Independent source/date-retained populations remain core479/0/0, graph69/0/0,
full workspace1129/0/3, restricted make1115/4/3 (including restricted RT
146/4/3), and the separate authorized host make retry150/0/3. They were not
rerun in correction02. The prior CDC verdict supports seven rows; this
correction proposes CS-02 only. All seven Arc15 composition rows remain open
for CDC.
