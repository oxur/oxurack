# Arc15/02 — bounded playback trace CC closeout

## CDC reconciliation — 2026-11-04 local

CDC accepted all8 rows at ae13d66 after independent reproduction; see
[the signed current verdict](cdc-verification.md#acceptance-ae13d66) and
[completed retrospective](cdc-retrospective.md). The CC-authored proposal below
is preserved at its earlier review cutoff. Its phrase “UI ownership in the
parent” is a wording error: terminal rendering belongs exclusively to the
editor child; rack/Session/native ownership remains parent-local. Current CDC
artifacts are additionally inventoried in artifacts/cdc-ae13d66/README.md.

## Historical CC proposal and acceptance boundary — 2026-11-04 local

This is the CC-authored close report for correction01. It records a proposed
row walk from the current candidate and keeps earlier CDC evidence separate.
It does not claim CDC acceptance. The current implementation candidate is
source commit ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca on
codex/arc15-interactive-runtime-foundations. The issued correction prompt
cc-prompt-iteration01.md has SHA256
58e7bc520a17bfde80ca6ea0ce9389e48a745c3b3c099cf942909829fd4218eb.
CC used the configured gpt-6-luna/high role; backend identity beyond settings
is unknown. The prior CC source/evidence return is preserved in
[cc-return.md](cc-return.md), and the current proposal details are appended to
[ledger.md](ledger.md).

CC proposes proposed-done for all eight BT rows for the current candidate;
CDC must independently reproduce and decide each row. The three rows BT-02,
BT-06, and BT-07 had separate CDC-supported dispositions at source 4ff5a4e
on 2026-11-04. Those historical support pins do not turn this current
correction report into acceptance. BT-01, BT-03, BT-04, BT-05, and BT-08 remain
open in the acceptance ledger until CDC records a current disposition. All
seven Arc15 composition rows remain open. Correction01 is 1/5 executed; the
other four corrections are not inferred complete. Slice03 has not begun.

## Delivered capability

The candidate integrates a bounded Unix byte-only stdout trace helper into
rack-live while retaining the rack, Session, native sender, and UI ownership
in the parent. Reservations consume capacity but do not create accepted
events or IDs. Successful native sends alone commit a contiguous native
prefix. A trace batch becomes ACK-eligible only after its full frame is
written; an ACK retires only its matching published range. A stale ACK behind
the retired prefix is an idempotent no-op and preserves the current outgoing
frame's partial progress.

One absolute startup deadline covers helper accept and Ready, with partial
decoder state preserved. Startup failures retain the primary cause and
cleanup errors. One shutdown-drain epoch covers trace and UI debt after owner
cleanup; trace finalization is attempted before editor force/restore. Forced
helper/editor recovery remains explicit failure. The child-owned bounded
Fatal reports trace status and accounting before its own reap. No public
high-water metric, transport dependency, or global runtime change was added.

## Current BT proposal walk

| BT | CC proposal | Evidence and boundary |
| --- | --- | --- |
| BT-01 | proposed-done | Final default and no-default builds/tests plus the canonical PTY suite pass. The README no-endpoint save/fresh route exits 0 and restores BPM 1000 and inversion probability 0.375. Startup uses one absolute deadline. Cleanup failures have a post-repair old-behavior mutation control; the original pre-fix unique-stub test run itself was not executed and is not claimed. |
| BT-02 | proposed-done | Current facade all-targets default/no-default suites include 90 rack-live tests each. Native failure commits only a successful prefix; reservations release on failed native sends; cleanup continues after trace/native failure; Session.finish remains idempotent. No-endpoint process runs correctly claim zero native attempts/successes. Prior CDC support remains separately pinned to 4ff5a4e/date. |
| BT-03 | proposed-done | Real helper peer/service tests verify publication before ACK, stale ACK without release or byte-progress reset, ordered 65-row 64+1 output, and rejection of a 65-row wire frame. Malformed/oversized/truncated control input, wrong/future ranges, partial writer failure, and flush failure are covered; failed write/flush never sends ACK. |
| BT-04 | proposed-done | Released, held automatic-age-stop, and closed-reader public runs record exact trace counts, child exit/reap, path removal, parent-live and post-exit full termios equality. Held recovery is exit 1 with forced helper termination; it is not graceful shutdown. Closed output reports generated=4 and trace_omitted=3; no endpoint means native_attempted=0 and native_succeeded=0. |
| BT-05 | proposed-done | The combined held-stdout/watch/painted-unsubmitted-partial/parent-SIGINT case preserves the no-read barrier through rack exit, verifies trace force before editor force, records Reset/cleanup and actual reaps, and checks full termios while parent is alive and after exit. The expected result is failed recovery. Editor numeric post-Fatal wait status is externally unobserved and is not inferred from rack exit. |
| BT-06 | proposed-done | Final slow-stderr control holds terminal output 250 ms with stdout reading active: 8/8 status outcomes, samples 20→329, 222 strict MIDI rows. Playing pipe flood: 64/64 outcomes, monotonic samples 8→502, 268 strict MIDI rows. Public success-path protected-credit high-water is not externally observable; the receipt says so. The independent 32-credit/retained-33 control is complementary evidence, not a fabricated exact runtime high-water. Prior CDC support remains separately pinned to 4ff5a4e/date. |
| BT-07 | proposed-done | Fresh default/no-default all-target suites, doctests, both rack-live builds, turing-machine-midi build, make lint, strict workspace Clippy, and warnings-denying docs pass. Existing core, graph, RT, and full-workspace evidence remains at its actual 4ff5a4e/date because libraries, modules, manifests, lockfile, fixtures, and protocol are unchanged. Shared native-prefix/cleanup tests reran in the facade suites. Prior CDC support remains separately pinned to 4ff5a4e/date. |
| BT-08 | proposed-done | The current README no-device save/fresh commands ran with fresh writable mktemp paths and separate stdout/stderr. Both processes exited 0; first stdout contained ten strict MIDI rows; fresh stdout was empty; the fresh getters restored BPM 1000 and inversion 0.375. The failed attempt to save into read-only W artifact storage is retained separately. |

The proposals do not erase limitations or prior attempts. Full commands,
population logs, JSON receipts, and terminal/stdout streams are in the CC
artifact directory below. The detailed chronological F01–F04 and failed-run
accounting remains in slice-plan.md and cc-return.md.

## Silent-drop and failure accounting

The tested delivery distinction is reservation → native send attempt/success
→ committed row ID → fully published trace frame → stdout write ACK. Reservation
or queue admission is not acceptance; failed native sends do not allocate IDs
for unsent suffix rows. On trace admission failure, owner/session cleanup still
runs and each cleanup send is attempted independently. On no-endpoint runs,
rack MIDI and cleanup events may be generated and traced, but native send
attempts and successes remain zero.

The released case delivers strict rows after a separately recorded prefill.
Held output retains its committed but unACKed rows, then exits unsuccessfully
with committed/ACKed/queued/unknown counts, helper status, and path cleanup in
the bounded error report. Closed output separately reports generated,
trace-omitted, and native counts; generated=4/omitted=3 is not native delivery.
The combined UI case records watch/partial-input state and cancellation
alongside trace accounting. No tested case is represented as a successful
drain when it instead required forced termination. Across the proposed rows,
no silent deletion or phantom native success was observed; the named explicit
trace omission and unknown in-flight prefix remain visible on failure.

## Arc15 capability composition and bubble-up

For the Arc15 composition, carry forward the D3 capability as a bounded,
byte-only trace lane with parent-owned rack/Session/native state; exact reserve,
commit, publication, and ACK distinctions; a single startup deadline; a
single owner-cleanup/drain epoch; and error accounting that survives broken
stdout. D4 composition should use the current candidate and fresh independent
evidence from all three slices. The process proof supports a bounded observed
failure/recovery policy on this host, not hard real-time behavior, cross-host
timing guarantees, hardware delivery, or arbitrary OS teardown behavior.

New findings for the Arc15 bubble-up are:

- A stale ACK is safe only as a no-op over the retired prefix. It must not
  release current rows, reset partial outgoing byte progress, or restart a
  deadline.
- Reserving credit and preparing a batch do not publish rows. The full frame
  write is the publication boundary; a matching ACK follows it.
- Startup cleanup errors need a bounded child-owned error route. Discarding
  helper service/reap errors loses the unique cause even when the primary
  editor startup failure is preserved.
- Shutdown ordering is observable: owner MIDI cleanup precedes trace finalizing;
  trace finalizing precedes editor force/restore and waits.
- No-endpoint generated/omitted accounting must remain distinct from native
  attempted/succeeded accounting. Closed stdout is not evidence of successful
  native delivery.
- Public successful-path protected-credit high-water and the editor's numeric
  post-Fatal wait status are not exposed by the approved interface. Do not add
  a telemetry API or infer either value from correlated counters or rack exit.
  The historical self-session-leader opt-in remains unrun and is not supported
  by the separate-host pass.

The current ledger and return account for all eight BT rows. Arc15 composition
must account for all seven arc rows and any deferred or unsupported capability
explicitly; no row may disappear between slice evidence and the fresh D4
composition. Preserve the source/date split between CC candidate receipts,
CDC-authored baseline evidence, and future current-candidate CDC review.
After CDC closes and composes Arc15, the separate retrospective belongs in
[cdc-retrospective.md](cdc-retrospective.md), currently pending and not yet
authored. Continue only within the already authorized Arc15 sequence and stop
before Arc07/06.

## Source/date pins, evidence inventory, and protected scope

The correction prompt and source candidate pins are stated above. The source
commit contains exactly four authorized example paths. Final PTY/trace
processes ran on 2026-11-04 before that commit, from a dirty candidate whose
Git HEAD was 4ff5a4e3136c6c4146d7262c09048c7de49ca908; the raw JSON records
that identity. The default binary was rebuilt immediately before the canonical
and trace scripts; its SHA256 was
9ab7fb042838370af1fae2800b28930a751bce0be3b93e52bb866153ae6fddc1. The
final source gates likewise ran on the corrected candidate before commit.
These are not backdated to the committed tree or relabeled as CDC runs.

Artifact homes are distinct:

- D/artifacts/ has 108 regular files directly at its root from prior execution
  and raw historical receipts. They remain in place with their original
  evidence/source dates.
- D/artifacts/cdc-4ff5a4e/ has 62 CDC-authored files. Its README, gates,
  process receipts, and source review remain separately attributed to CDC and
  their pinned 4ff5a4e/date; they are not CC-run artifacts or rewritten by this
  close report.
- D/artifacts/cc-iteration01/ has 94 files: 93 files listed and verified by
  SHA256SUMS plus that manifest. It contains the F01–F04 negatives/focused
  runs, strict gates, raw final PTY/trace streams and JSON, runbook stdout/
  stderr, and the post-repair F02 mutation snapshot/patch/hash. The manifest
  does not checksum itself.
- The original untracked project01-mvp/artifacts/turing-machine-deep-dive-
  2026-10-28 audit remains protected and untouched.

The canonical PTY's first default-sandbox attempt failed at private-socket
setup with EPERM; the byte-identical authorized host retry passed. A README
save attempt targeting the W artifact filesystem got read-only filesystem;
the documented mktemp route then passed. A strict Clippy run found a small
collapsible-if issue; the original failure and post-fix pass remain recorded.
The post-repair F02 mutation's initial compile error and its behavioral negative
are separate receipts. The pre-fix unique-stub run remains explicitly
unexecuted. No failed attempt is converted to success by timeout, inferred
status, or receipt rewriting.

## Future retrospective and handback

The future CDC retrospective is linked above and explicitly pending. It must
follow CDC's independent disposition and closure; this CC close report is not
that retrospective and does not replace it.

CC returns ownership to CDC on source branch
codex/arc15-interactive-runtime-foundations at
ae13d66c07cbb03c8b97c5c4b75c38d7dc40cbca and planning branch planning at
078364e1e7f1ffdebcdb0a82a681b9baa5e9412a, the CC evidence commit preceding
this new close-report path. The source worktree/index is clean. W was clean in
tracked files/index before this one-file close report was authored; the only
pre-existing untracked W item remains the protected audit named above. This
report is committed as one exact path, then the clean tracked/index state and
new W commit hash are returned to CDC. No source rewrite, ledger/return rewrite,
prompt edit, acceptance, merge, push, PR, release, endpoint, or Slice03 work
is part of this delegated close-report task.
