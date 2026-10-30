# Slice01 closeout — validated MIDI behaviour

Current2026-10-30: **CDC accepted all9 V rows at1210b64**,1/5 corrections executed.
[Independent review02](cdc-verification.md) is the sole active verdict; the CC
reports below are preserved proposed-result history. Initial/native receipts
remain at their actual revisions, with explicit retention. No Arc14 acceptance.

## Preserved CC initial report

Date: 2026-10-30. This is CC's implementation report, not independent
acceptance. The nine V rows remain open for CDC review and the Arc14 findings
remain open.

## Candidate and scope

Source commit `382827d` (`fix(turing-machine): validate MIDI behavior atomically`)
is on `codex/oxurack-module-behavior-installation`, based on the assigned source
candidate. It changes only the thirteen allowlisted paths: the Turing Machine
crate manifest, README, nine existing Rust source files, new
`examples/validated-midi.rs`, and `crates/oxurack/tests/turing_machine.rs`.
The example uses the shipped production sender wrapper with an in-process
recording sender; no public test hook or endpoint is involved. The implementation
covers TM-08–14 and affected TM-18 while preserving the existing probability
draw order/law, sequence length table, reset and sample meaning, DAC/pulse
semantics and unrelated sink behavior. Details and contract readback are in
[ledger.md](ledger.md).

The intake source pin was `095494e54f6bb7b62e40563c8abb681f6515bce7`, W pin
`5698752d4877dd5eead612abfa8a9529d60b603f`, and protected main pin
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. Immutable prompt SHA256 remains
`3fed813788f17fffcfaec91eb6c873b69ef5368532df0f26e905980006045582`. The
source commit is separate from this planning commit. The original audit folder,
prompt and historical artifacts were not edited.

## Verification

All named native gates ran on the final source state. In order, results were:

| Gate | Result |
| --- | --- |
| Turing crate, default | 119 passed, 0 failed |
| Turing crate, `rack` | 139 passed, 0 failed |
| Turing crate, `midi-io` | 128 passed, 0 failed |
| Turing crate, all features and targets | 148 passed, 0 failed |
| Shipped `validated-midi` example run | Exit 0; 18 recorded messages (9 Note On, 9 Note Off including cleanup) |
| Core all features | 452 unit + 5 integration + 9 seeded + 2 doctests = 468 passed |
| Graph | 68 unit + 1 integration = 69 passed |
| Facade, all targets | 240 passed, 0 failed |
| Facade, all targets without defaults | 238 passed, 0 failed |
| Facade examples, defaults and no-defaults | Both builds passed |
| `make lint` | Passed final run |
| Exact strict Clippy command | Passed final run |
| Exact strict rustdoc command | Passed |
| Pure Turing default dependency tree | Only rand/thiserror and proc-macro dependencies; no Bevy/core/midir |
| `git diff --check` | Passed |

Fresh existing examples also preserved historical stdout byte hashes:

- MIDI patch, 2,000 samples: 13 rows, SHA256
  `98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b`.
- LFO patch, 10,000 samples: 70 rows, SHA256
  `988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c`.

The final strict doc, Clippy, tree, examples, and diff-check commands are written
out in [ledger.md](ledger.md). Cargo reported the existing `block 0.1.6`
future-incompatibility notice. No-default facade tests also retain the existing
`unused_mut` warning in `crates/oxurack/src/cables.rs`.

## Failures and recoveries retained

The restricted `make test` run failed only in `oxurack-rt` while initializing
CoreMIDI: 146 passed, 4 failed, 3 ignored. The four failures were the existing
nonexistent-port and port-list tests for input/output. The immutable prompt
explicitly authorized the unchanged host-access retry; that same `make test`
then passed with `oxurack-rt` 150 passed, 0 failed, 3 ignored, and workspace and
doctests green. No source or arguments changed between those runs.

The first `make lint` caught a collapsible-if warning that was fixed. A second
run made no visible progress for about three minutes and was interrupted after
process inspection was denied (`ps: Operation not permitted`, `pgrep: Cannot get
process list`). Explicit strict Clippy subsequently found four reversed-range
lint warnings, corrected with `RangeInclusive::new` while retaining the invalid
range test. It then found test type complexity, corrected with a local alias.
Final strict Clippy and final `make lint` both passed. No lint suppression or
weakened range assertion was used.

The first non-escalated Git add was denied when attempting to write the shared
worktree index lock. It changed no source or staged paths. A narrow escalated
exact-path add and `git commit --only` succeeded; source and planning changes are
separate commits.

## Proposed row evidence; CDC disposition pending

| ID | CC evidence summary |
| --- | --- |
| V-01 | Standalone quantizer tests cover the C-major 61..64 DAC0→62 defect, ties, all 256 raw inputs, valid note zero and atomic empty candidates; rack tests cover joint configuration updates. |
| V-02 | Checked and legacy MIDI boundary cases include reversed/above-127/raw-255/zero-only ranges and velocity; facade observes the actual note-zero message. |
| V-03 | Nonfinite constructors, setters, modulation, engine and rack paths preserve valid state; deterministic continuation is compared. |
| V-04 | Checked invalid tap lengths include 17, 24 and `usize::MAX`; legacy fallback and lengths 1..16 are covered. |
| V-05 | Production recording-sender tests prove Note Off uses the original channel after channel changes and cleanup. |
| V-06 | Failing sender cases verify Note Off retry state, no phantom state after failed On, and retained successful On after later CC failure. |
| V-07 | Facade-to-MIDI tests cover atomic rejection, save/reload replay, nonempty traces, cleanup and same-seed continuation. |
| V-08 | The shipped recording example runs through the production wrapper; documentation describes checked APIs and retry/channel behavior. |
| V-09 | Full prompt gates, pure dependency boundary, compatibility hashes and exact-path source commit are recorded above and in the ledger. |

These are proposed CC results, not CDC disposition. All V rows remain **open**;
initial correction count remains 0/5. No source or planning acceptance, arc
closure, merge, push, publication, endpoint use, or next-slice work is claimed.

## Return boundary

CC returns the assigned S and W mutation/index ownership to CDC after this exact
planning record is committed. CDC may now begin independent review on the
committed source. No other contributor or verifier has accepted this work yet.

## Correction01 execution addendum — 2026-10-30

This addendum supplements the original proposed-completion record above; it does
not replace its historical results or claim acceptance. Correction prompt
SHA256: `ddc40dc16709f44a001119bf694bb466743723b94069ef266e8874b89d3a05f5`.
The corrected source candidate contains only test and rustdoc changes in seven
Turing Machine module files and `crates/oxurack/tests/turing_machine.rs`.
Production bodies and public behavior were preserved. The specific gaps closed
for CC proposal are the quantizer's own upper-bound and tie search, complete
nonfinite held-CV observation/recovery for NaN and both infinities, independently
constructed expected saved-patch configuration and actual MIDI replay in fresh
child processes, current module rustdoc, and complete verification/retention
accounting.

All correction01 final-state gates passed after one test-oracle repair: default,
rack, MIDI-I/O and all-feature Turing configurations (120/140/129/149); core
(468); graph (69); facade default and no-default suites; both examples builds;
lint, strict Clippy, warnings-denied docs, dependency-boundary inspection and
diff check. The shipped recording example produced 18 MIDI messages (9 On/9 Off).
The unchanged restricted workspace run retained the expected 146 pass / 4
CoreMIDI initialization failure / 3 ignored population. The authorized unchanged
host-access retry passed, including `oxurack-rt` 150/0/3 and workspace doctests.
Both historical example stdout hashes matched: MIDI 2,000 samples
`98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b`; LFO 10,000
samples `988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c`.
The complete commands and preserved failure history are in [ledger.md](ledger.md).

CC proposes V-01/03/07/08/09 for CDC review. V-02/04/05/06 retain their prior
review disposition at `382827d`; all nine rows remain open pending correction
review. The named Arc14 bubble-up is that the validated MIDI behavior capability
is implemented on an unmerged candidate and awaits CDC disposition. No
unanticipated capability, dependency, sequencing change or additional arc work
was discovered. All 18/6 arc rows remain open, TM-18 remains partial, and this
does not start another slice. No durable supporting artifact was needed or
created; transient stdout files were kept under `/tmp` only.

Source commit: `1210b64870ff2b314fee7b41b8c41ede568d8804`. The planning record
is committed separately on W with exact paths. CC returns S mutation/index
ownership and the bounded W execution-note ownership to CDC after those
commits. This is a proposed result, not independent verification, acceptance,
arc closure or publication.

## CDC acceptance and supporting-artifact inventory —2026-10-30

Accepted source1210b64870ff2b314fee7b41b8c41ede568d8804, initial implementation382827d,
CC final planning e1a9883. Immutable prompt hashes, full current native/host gates,
four retained382827d rows, five new1210b64 dispositions and process limitations are
in cdc-verification.md. Host workspace1087/0/3; restricted RT146/4/3 preserved.
All9 criterion rows done;1/5 corrections executed. No source repair by CDC.
Supporting durable artifacts:none. Canonical records/prompts and shipped source/
example are not supporting artifacts. Full temporary native logs are identified
in the verification record; unknown-owner original audit remains untouched.

## Bubble-up to the arc

Assigned capability and delivered scope match: validated standalone/rack MIDI,
note0, atomic invalid-configuration rejection, nonfinite/tap boundaries and real
channel/retry ownership with a runnable production-wrapper example. Actual usable
candidate1210b64 is independently accepted, unmerged; main remains cd3119c.
TM08–14 are done; TM18's assigned API/example portion is complete, remaining
hardware/replay explanations belong02/03/04. All18 IDs and6 composition rows stay
present; no higher-scale gate is inferred from this child acceptance. No new
capability, dependency, architecture, inquiry or sequencing amendment arose.

CDC's earlier blanket compatibility-approval question was withdrawn after checking
existing e248ad5/arc-plan authority; this was a CDC design judgment, not an Operator
reply or elapsed-time approval. Correction01's audit-read omission was recovered
prospectively without rewriting history. See the separate CDC retrospective.
Continue approved Arc14/02 preparation; stop at Arc14's endpoint with the reserved
new Duncan musical witness and fresh composition gate respected. No Arc07/05,
merge/push/PR/deploy/endpoint action.
