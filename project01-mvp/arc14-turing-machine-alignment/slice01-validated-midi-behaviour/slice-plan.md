# Arc14 Slice01 — validated MIDI behaviour

Version1.2, 2026-10-30. Status: **accepted1210b64, all9 V rows done**.
Two-Contributor Autonomous/Expedited Mode, framework3.0.1; CDC independent review02,
CC implementation. Correction01 returned;1/5 corrections executed. Issued prompts
remain immutable. Next is CDC preparation of approved Arc14/02, not Arc07/05.
Source base:095494e54f6bb7b62e40563c8abb681f6515bce7 on the existing
`codex/oxurack-module-behavior-installation` branch. Planning entry:e248ad5.
Arc07/02 accepted at095494e/e9a1fe9; no main integration is implied.

## Outcome and scope

The existing standalone/rack instrument produces notes within both the selected
scale and valid MIDI range, including note zero; rejects invalid configuration
without losing the previous performance; and its direct MIDI wrapper releases
on the original channel and retains failed cleanup for retry. Ship checked APIs,
real production-wrapper example, docs and actual rack tests in this increment.

Own TM-08–TM-14 and the affected TM-18 documentation/example work. TM-18 remains
open at arc scale until the later corrected core/expanders documentation is also
reconciled. Other findings retain their planned owners; no new probability law,
RNG, length inventory, DAC/pulse/expander meaning, checkpoint or patch schema is
changed here. Pure default use and optional rack/MIDI dependencies remain.

## Resolved design and compatibility

The full binding implementation recipe is in the initial prompt. Add typed
checked methods while keeping existing signatures and valid finite behaviour.
Legacy invalid configuration setters leave state unchanged; non-finite legacy
WriteKnob construction uses documented default0.5. Checked APIs report errors.
Finite historical probability/root clamping stays. Legacy invalid tap reads are
explicitly false/zero, never invalid shifts; checked reads reject lengths>16.
Scale::quantize normalizes raw input to127 before searching. Quantizer choices
come only from the scale/range intersection; ties choose the lower note; an empty
intersection is a typed rejection before mutation. Joint scale/root/range edits
must validate and commit together, including spawn candidates with an embedded
scale root and an explicit overriding root. No intermediate invalid update.

The MIDI wrapper retains source-compatible concrete construction through a
defaulted sender type, and stores active(channel,note). Clear only after successful
Note Off. A failed Note On leaves no newly active note; a later CC failure keeps
its successfully started note available for cleanup. Engine advance before a
send failure remains the existing policy; no rollback or retry of musical time.

## Verification and records

[Ledger](ledger.md) has nine done V rows after independent review02. CDC reproduced the seven assigned
findings on the exact baseline using a temporary copy of the existing audit
probes; actual values/commands and the lockfile-only applicability difference
are recorded there. Tests must use real public production paths, scale/range
and zero boundaries, all public non-finite inputs, oversized taps, production
recording/failing sender and public rack save/continuation/fresh replay/cleanup.
The prompt names every mandatory native/feature/host gate; no gate is waived.
Preserve failed/retried commands and original musical receipts at their identity.

Planning writes during CC execution are only this slice's ledger execution notes,
closing-report.md, and slice-plan.md execution note; no parent writes or acceptance.
CDC transfers W ownership for that exact interval and otherwise makes no planning
edits while CC owns it. Source stays stable during CDC review. No source repair by
CDC. Artifacts:none expected beyond canonical records and named shipped example/
tests/docs; necessary support only under this slice's artifacts/ with its concrete
use recorded. Original audit inputs are read-only and remain untracked.

## Author readiness — CDC2026-10-29

1. Source-grounded: inspected actual quantizer/probability/register/wrapper and
   engine production, adapter candidate/validation/application, existing boundary
   tests, facade/MIDI sink helpers and README. Existing probes reproduced all7
   findings at095494e. All14 audited source/test hashes match; lock differs only
   by the already accepted facade ron edge. No new inquiry is commissioned.
2. Design-complete: typed empty-range rejection, raw-note normalization, legacy
   compatibility policy, complete candidate ordering, failed-send state and sole
   owner are resolved here/prompt. Future musical/version/RNG choices stay held
   before02 and do not block these existing-contract bug repairs.
3. Guidance-applied: EH-01/04 MUST typed recoverable errors; EH-03 and TD-02/03
   SHOULD enforce private validated state; API-02/04 SHOULD borrowed message/sender
   boundary; TD-07 SHOULD extensible validation error. CLI-27 MUST diagnostics
   separate from data. Existing inclusive range signatures intentionally remain.
4. Executable: two-stage validation/commit recipe, generic sender shape and exact
   public/facade fixtures/tests are specified; code sketches are uncompiled and
   not presented as drop-in patches. No new runtime or device resource is needed.
5. Falsifiable:61..64/C-major must yield62, zero-only yields0, empty/reversed/above
   MIDI candidates reject atomically; original-channel0x80 and successful cleanup
   retry reject the reproduced0x81/lost-state behaviours. Full nonempty musical
   continuation and fresh replay are checked independently of setter success.
6. Coherent/portable: one usable MIDI-validation increment, bounded reading packet
   estimated45–65k tokens plus implementation/recovery headroom. Exact controls,
   examples, evidence return, explicit-path commits and Operator endpoints agree.
   If actual context cannot fit, report it; do not skim/drop a required contract.

## Assignment history and exit

| Date | Assignment | Predecessor / reason | Status |
| --- | --- | --- | --- |
|2026-10-29|cc-prompt.md|Accepted095494e; Arc14/01 and TM-08–14|Returned382827d; CDC review01 changes required;0 corrections executed|
|2026-10-30|cc-prompt-iteration01.md|review01 at382827d; existing five open rows|Returned1210b64/e1a9883; CDC accepted all9;1/5 executed|

CC returns a committed candidate and separate exact-path planning evidence. CDC
reviews all nine rows independently before acceptance, bubbles up and writes the
retrospective. Arc14 then proceeds only through its approved sequence and actual
review gates. No merge/push/PR/deploy/endpoint or Arc07/05 execution. A14-05's
corrected Operator musical witness and A14-06 fresh composition remain separate.

## CC execution note — 2026-10-30

CC completed the assigned implementation and final-state native gates. The
source candidate is committed separately as `382827d` on S. Exact command
results, recovered gate failures, compatibility hashes, row-by-row proposed
evidence, and remaining limitations are in the 2026-10-30 execution record in
[ledger.md](ledger.md) and [closing-report.md](closing-report.md). All nine V
rows remain open for independent CDC disposition; this note records no
acceptance or arc closure.

## CDC review01 / correction01 issuance —2026-10-30

Initial CC source382827d, planning be098526/745422d, is independently reviewed in
[cdc-verification.md](cdc-verification.md). V-02/04/05/06 done at that source;
V-01/03/07/08/09 open. All native/host gates and old finite hashes reproduce, but
required distinct upper/tie/recovery/independent-save/fresh-MIDI oracles and current
rustdoc/closeout remain incomplete. No runtime repair or new scope was found.
Correction01 supplies the exact bounded recipe and six-check readiness record;
initial prompt/history remain immutable. This is first correction issued, not yet
executed; the per-slice five-correction budget remains.

## CC correction01 execution note — 2026-10-30

CC completed the bounded correction on the existing source candidate at
`1210b64870ff2b314fee7b41b8c41ede568d8804` and recorded a separate planning
execution update. The exact source and planning commit IDs, changed paths, fresh gate matrix, failure/retry history, historical
hashes and row-by-row proposed evidence are in the correction01 final execution
record in [ledger.md](ledger.md) and the addendum in [closing-report.md](closing-report.md).
The restricted CoreMIDI failure and unchanged host-access retry are both
retained. V-01/03/07/08/09 are proposed for independent CDC review; all nine
slice rows remain open. This records execution only, not acceptance or closure.

## CDC closeout —2026-10-30

Accepted all9 V rows at1210b64870ff2b314fee7b41b8c41ede568d8804 after independently
reproducing complete current gates, including restricted failure and unchanged
host retry1087/0/3, original13/70 hashes, focused1-test selections and two fresh
MIDI child executions against the independent original-Patch reference. Four
review01 acceptances remain at382827d with unchanged-body/input/dependency proof;
new rows close at1210b64. Active verdict, full commands and process limits are in
cdc-verification.md. CC's missing contemporaneous audit-read receipt is preserved
with prospective recovery, not rewritten as compliant intake. cdc-retrospective.md
records process lessons separately. Source/main not integrated, no endpoint.
Bubble-up resolves TM08–14 and partial18 only; all6 arc rows stay open. Whole-arc
authority permits next02 preparation; Duncan witness/fresh composition and the
Arc14 stop boundary remain, never Arc07/05 execution.
