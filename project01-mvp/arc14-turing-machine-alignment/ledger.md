# Arc14 — composition and audit-disposition ledger

Opened 2026-10-29 before implementation. **Closed2026-10-31: all18 findings/all6 arc rows done, four accepted children/37criteria at95d5085.** Audit severity is not acceptance significance.
The [arc plan](arc-plan.md) governs; the preserved
[audit](../artifacts/turing-machine-deep-dive-2026-10-28/03-rust-audit.md)
is evidence to reproduce, not proof of a repair. Child rows/reviews supply
finding evidence; arc-scale composed behaviour must also be demonstrated.

## Composition criteria

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A14-01 | Corrected register, main readout and both expanders implement the defined hardware relationships | Independently derived exhaustive recurrence/DAC checks, scripted locks/overrides, pulse truth tables and Volts vectors; reject old-model negative controls | correctness-grade | TM-01–TM-07, TM-17 | done | [Fresh independent composition](closing-report.md),95d5085/2026-10-30, review54da540 | Resolve bit order, sampled timing and normalization explicitly. |
| A14-02 | Validated standalone and rack MIDI paths preserve note/range and cleanup invariants | Public boundary matrix including note zero/empty scale range/NaN/taps; recording/failing production-wrapper sender and real rack sink lifecycle | correctness-grade | TM-08–TM-14 | done | [Fresh independent composition](closing-report.md),95d5085/2026-10-30, review54da540 | No out-of-scale clamping, invalid MIDI, stranded old-channel note or lost retry state. |
| A14-03 | Corrected instrument composes with live editing, observation, persistence and lifecycle | One accepted candidate: actual Clock/LFO/TM/Pulses/Volts/MIDI paths, edit/watch/save/continue/fresh reload, rejected edits and stop/unload cleanup; affected graph feature modes | correctness-grade | Arcs09–12, Arc07/02; TM-03/04/05 | done | [Fresh independent composition](closing-report.md),95d5085/2026-10-30, review54da540 | Preserve selected sample latency, sole drain and non-advancing inspection/save contracts. |
| A14-04 | Saved semantics, replay and optional serialization have explicit working compatibility contracts | Legacy load migration/rejection cases, versioned RNG golden vectors/fresh-process traces within promised envelope and enabled-serde consumer compile/round trips or explicit feature withdrawal | correctness-grade | TM-15/16; project P-02 | done | [Fresh independent composition](closing-report.md),95d5085/2026-10-30, review54da540 | Necessary version/migration ships in the slice changing meaning; checkpoints stay Arc13. |
| A14-05 | Every child and every audit ID has an evidence-backed disposition and usable current documentation | Walk accepted child ledgers and the 18-ID table; compile/run documented examples, check hardware/software attribution; obtain Duncan's corrected musical witness | serious | TM-17/18; Operator's complete-audit request | done | [Fresh software composition + actual Operator witness](closing-report.md); Duncan2026-10-31: “Tested; corrected instrument accepted” | Prior witness is historical. No unresolved finding silently leaves this arc. |
| A14-06 | Accepted corrections and remaining roadmap reconcile without scope/history loss | CDC assembly and fresh independent composition at the same revision (current Two-Contributor equivalent of original CRC/CDC wording); project/Arc07/Arc13/Arc08 impact walk, preserved acceptance/release obligations and explicit resume at Arc07/05 | serious | Operator sequencing decision 2026-10-29 | done | [Fresh independent composition](closing-report.md),95d5085/2026-10-30, review54da540 | No Arc07 closure, new catalog count, implicit main integration or release claim. |

## All 18 findings and primary delivery owners

Every ID remains present. Before closing a finding, link its child ledger row(s),
pre-fix reproduction, repaired behaviour and independent CDC review under the current Two-Contributor convention (original CRC wording superseded), including source revision
and evidence strength. `done` requires the accepted resolution; `no-op` requires
independently checked rationale. A proposed repair is not a final disposition.
Deferral requires an explicit CDC/Operator amendment, reason, owner and re-entry.
Cross-cutting IDs remain open until their full assigned surface is reconciled.

| Finding | Severity / obligation | Primary slice | Arc criterion | Status | Evidence / disposition |
| --- | --- | --- | --- | --- | --- |
| TM-01 | High — preserve/invert law and inverted lock | 02 | A14-01 | done | [Slice02 review04](slice02-faithful-core-readout/cdc-verification.md)/all10C accepted0d5259e/2026-10-30; prefixed1210b64 reproduced, retained component proof47b/1f5/04995 with unchanged-input rationale. |
| TM-02 | High — fixed first-eight-stage DAC at every length | 02 | A14-01 | done | [Slice02 review04](slice02-faithful-core-readout/cdc-verification.md)/all10C accepted0d5259e/2026-10-30; prefixed1210b64 reproduced, retained component proof47b/1f5/04995 with unchanged-input rationale. |
| TM-03 | High — newest-bit main pulse and clock-low publication | 02 | A14-01/03 | done | [Slice02 review04](slice02-faithful-core-readout/cdc-verification.md)/all10C accepted0d5259e/2026-10-30; prefixed1210b64 reproduced, retained component proof47b/1f5/04995 with unchanged-input rationale. |
| TM-04 | High — seven Pulses outputs and four actual conjunctions | 03 | A14-01/03 | done | [Slice03 review02](slice03-faithful-expanders/cdc-verification.md)/all10E accepted91844b3/2026-10-30,1/5 corrections; pre-fix0d reproduced. Five rows retain f96/date with unchanged-input rationale; current complete public/native/architecture/live-save/fresh proof corroborates. |
| TM-05 | Medium — five-weight Volts, distinct from a quantizer | 03 | A14-01/03 | done | [Slice03 review02](slice03-faithful-expanders/cdc-verification.md)/all10E accepted91844b3/2026-10-30,1/5 corrections; pre-fix0d reproduced. Five rows retain f96/date with unchanged-input rationale; current complete public/native/architecture/live-save/fresh proof corroborates. |
| TM-06 | Medium — eight real lengths and versioned old positions | 02 | A14-01/04 | done | [Slice02 review04](slice02-faithful-core-readout/cdc-verification.md)/all10C accepted0d5259e/2026-10-30; prefixed1210b64 reproduced, retained component proof47b/1f5/04995 with unchanged-input rationale. |
| TM-07 | Medium — separate CHANGE/WRITE and explicit software reset | 02 | A14-01/03 | done | [Slice02 review04](slice02-faithful-core-readout/cdc-verification.md)/all10C accepted0d5259e/2026-10-30; prefixed1210b64 reproduced, retained component proof47b/1f5/04995 with unchanged-input rationale. |
| TM-08 | High — quantize inside both scale and range | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-09 | High — checked MIDI ranges and note values | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-10 | Medium — support MIDI note zero | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-11 | High — release note on its original MIDI channel | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-12 | High — retain cleanup state across failed sends | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-13 | Medium — reject non-finite probability inputs | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-14 | Medium — enforce public tap upper bound | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-15 | Medium — implement defined serde surface or withdraw claim | 04 | A14-04 | done | [Slice04 review03](slice04-versioned-replay-workflow/cdc-verification.md), accepted95d5085/2026-10-30; F01. Exact earlier source/date/runtime applicability preserved. |
| TM-16 | Medium — defined versioned RNG/replay compatibility | 04; starts before 02 semantic changes | A14-04 | done | [Slice04 review03](slice04-versioned-replay-workflow/cdc-verification.md), accepted95d5085/2026-10-30; F02/F03. Exact earlier source/date/runtime applicability preserved. |
| TM-17 | Medium — independent musical oracle alongside integration checks | 02/03; final walk 04 | A14-01/05 | done | [Slice04 review03](slice04-versioned-replay-workflow/cdc-verification.md), accepted95d5085/2026-10-30; F02/F04/F05 plus accepted02/03 primary/public oracles. Exact earlier source/date/runtime applicability preserved. |
| TM-18 | Low — accurate explanations and executable MIDI example | 01–03 as affected; final walk 04 | A14-05 | done | [Slice04 review03](slice04-versioned-replay-workflow/cdc-verification.md), accepted95d5085/2026-10-30; F06 and current checked/runbook examples. Exact earlier source/date/runtime applicability preserved. |

## Opening record

2026-10-29 — CDC records Duncan's requested insertion and full finding ownership.
No child slice folder/prompt is created yet. Arc07/02 is still under its existing
review; its acceptance and the actual source base must be recorded before the
first Arc14 assignment. CRC and CDC closing records do not exist until review.

## Current child bubble-up —2026-10-30

[Slice01](slice01-validated-midi-behaviour/slice-plan.md) accepted all9 V rows at
1210b64870ff2b314fee7b41b8c41ede568d8804,1/5 corrections; see its active
[CDC review02](slice01-validated-midi-behaviour/cdc-verification.md) and separate
retrospective. Seven TM08–14 done; TM18 partial only. All18 IDs/all6 arc rows
remain, no composition inferred. Current review convention is the active
Two-Contributor preflight (including fresh independent composition), not creation
of an unapproved CRC role. Next prepare02; Arc07/05 remains outside this run.

## Slice02 current bubble-up —2026-10-30

All10Crows accepted0d5259e,3/5corrections, separateCDCretrospective complete.
TM01/02/03/06/07 done;12of18 done. TM04/05/15/16/17/18 stayopen through03/04;
TM16mapping/goldens andTM17/18core proof are partialcontributions, not finalclosure.
All6compositionrows remainopen; childcount notassembly/freshreview/Duncanwitness.
Currenttwo-contributor convention governs oldCRCwording above. Nextonly03detailed
expandercontracts thenimplementation; noArc07/05/main/endpoint/release inferred.

## Slice03 issued — 2026-10-30

[Faithful expanders](slice03-faithful-expanders/slice-plan.md) starts from accepted
0d5259e with ten open E rows and0/5 corrections. Actual primary Pulses/Volts and
saved/public compatibility choices are fixed before CC implementation. TM04/05
remain open until independent acceptance, TM15/16/17/18 and all6 arc rows remain
open. No new audit, endpoint action, main integration or future-slice execution.

## Slice03 review01 — 2026-10-30

At f96c785, CDC independently accepts E02/E03/E04/E06/E08; E01/E05/E07/E09/E10
stay open under correction01. See [active review](slice03-faithful-expanders/cdc-verification.md).
No full child acceptance yet, so TM04/05 remain open and totals stay12/18 done,
all6 arc composition rows open. Native/host success does not erase the actual
fixed-API compile failure, final-format failure or missing public replay proof.

## Slice03 accepted bubble-up —2026-10-30

All10E accepted91844b3,1/5 corrections, CCplanning5212c29; separate retrospective
and closeout complete. TM04/05 now done,14of18 total; TM15/16/17/18 remain open
through04. All6 composition rows remain open; current native/host/real workflow
proof is child acceptance, not CDC assembly/fresh review/Duncan musical witness.
Preserve all prior source/date evidence and remaining downstream/integration gates.

## Slice04 issued —2026-10-30

[Final child](slice04-versioned-replay-workflow/slice-plan.md) starts from accepted
91844b3/fe3bd1f with8open F rows/0of5 corrections. Defined feature withdrawal,
precise versioned replay/current docs and tested complete workflow own remaining
TM15–18. Four findings/all6arc rows stay open until applicable independent
disposition; no higher-scale/Operator/main gate bypass from child implementation.

## Slice04 accepted / assembly issued —2026-10-30

All8F accepted95d5085,2of5 corrections; separate retrospective/closeout complete.
TM15–18 done, all18 software findings resolved. Four children/37criteria accepted,
no dropped/no-op/deferred finding. [Assembly](closing-report.md) records actual
final-candidate workflow, downstream reconciliation and Duncan witness template.
All6arc rows remain open until named freshSol/high review; A14-05 additionally
requires actual corrected listening. CDC assembled, cannot independently sign it.
No main integration/release/Arc07 execution, original audit/acceptance history intact.

## Fresh independent composition / current readiness —2026-10-30

Fresh Sol/high/forknone context arc14_composition_review, assigned beforedispatch
in5f5d46c, committed report54da54065f4b50430dea244e150169e5b1c16237. Independently
accepts A14-01/02/03/04/06 at95d5085; all18 software resolutions upheld, no
product defect/remediation. Actual current26facade tests eachmode, standalone/
rack/MIDI/publicconsumer/2304primary rows/full live-save-fresh proof complement
explicit retainedpins. A14-05 software portion supported but OPEN solely actual
Duncan corrected listening; question delivered, no reply at this cutoff. Arc14
not closed; no silent deferral, main/release/endpoint/Arc07 advancement.

## Formal closure —2026-10-31

Actual Duncan reply “Tested; corrected instrument accepted” to the explicit
corrected listening/control/save-restart/cleanrelease question supplies A14-05.
[Exact question/reply and limits](closing-report.md) record Operator attestation,
not invented route/log/OS/lock or agent-observed playback. All6arc/all18finding/
37childcriteria done at95d5085; fresh independent54da540 remains verbatim.
No software/source change, scope drop or additional native rerun needed. Arc14
closed; current project/Arc07 records own next05 and bounded codec authorization,
no main merge/release or06PTY inquiry implied.
