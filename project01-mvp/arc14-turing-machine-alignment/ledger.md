# Arc14 — composition and audit-disposition ledger

Opened 2026-10-29 before implementation. **All six composition rows remain open; seven findings TM-08–14 are done
at1210b64,11 remain open.** Audit severity is not acceptance significance.
The [arc plan](arc-plan.md) governs; the preserved
[audit](../artifacts/turing-machine-deep-dive-2026-10-28/03-rust-audit.md)
is evidence to reproduce, not proof of a repair. Child rows/reviews supply
finding evidence; arc-scale composed behaviour must also be demonstrated.

## Composition criteria

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A14-01 | Corrected register, main readout and both expanders implement the defined hardware relationships | Independently derived exhaustive recurrence/DAC checks, scripted locks/overrides, pulse truth tables and Volts vectors; reject old-model negative controls | correctness-grade | TM-01–TM-07, TM-17 | open | — | Resolve bit order, sampled timing and normalization explicitly. |
| A14-02 | Validated standalone and rack MIDI paths preserve note/range and cleanup invariants | Public boundary matrix including note zero/empty scale range/NaN/taps; recording/failing production-wrapper sender and real rack sink lifecycle | correctness-grade | TM-08–TM-14 | open | — | No out-of-scale clamping, invalid MIDI, stranded old-channel note or lost retry state. |
| A14-03 | Corrected instrument composes with live editing, observation, persistence and lifecycle | One accepted candidate: actual Clock/LFO/TM/Pulses/Volts/MIDI paths, edit/watch/save/continue/fresh reload, rejected edits and stop/unload cleanup; affected graph feature modes | correctness-grade | Arcs09–12, Arc07/02; TM-03/04/05 | open | — | Preserve selected sample latency, sole drain and non-advancing inspection/save contracts. |
| A14-04 | Saved semantics, replay and optional serialization have explicit working compatibility contracts | Legacy load migration/rejection cases, versioned RNG golden vectors/fresh-process traces within promised envelope and enabled-serde consumer compile/round trips or explicit feature withdrawal | correctness-grade | TM-15/16; project P-02 | open | — | Necessary version/migration ships in the slice changing meaning; checkpoints stay Arc13. |
| A14-05 | Every child and every audit ID has an evidence-backed disposition and usable current documentation | Walk accepted child ledgers and the 18-ID table; compile/run documented examples, check hardware/software attribution; obtain Duncan's corrected musical witness | serious | TM-17/18; Operator's complete-audit request | open | — | Prior witness is historical. No unresolved finding silently leaves this arc. |
| A14-06 | Accepted corrections and remaining roadmap reconcile without scope/history loss | CRC assembly and CDC composition at the same revision; project/Arc07/Arc13/Arc08 impact walk, preserved acceptance/release obligations and explicit resume at Arc07/05 | serious | Operator sequencing decision 2026-10-29 | open | — | No Arc07 closure, new catalog count, implicit main integration or release claim. |

## All 18 findings and primary delivery owners

Every ID remains present. Before closing a finding, link its child ledger row(s),
pre-fix reproduction, repaired behaviour and CRC review, including source revision
and evidence strength. `done` requires the accepted resolution; `no-op` requires
independently checked rationale. A proposed repair is not a final disposition.
Deferral requires an explicit CDC/Operator amendment, reason, owner and re-entry.
Cross-cutting IDs remain open until their full assigned surface is reconciled.

| Finding | Severity / obligation | Primary slice | Arc criterion | Status | Evidence / disposition |
| --- | --- | --- | --- | --- | --- |
| TM-01 | High — preserve/invert law and inverted lock | 02 | A14-01 | open | — |
| TM-02 | High — fixed first-eight-stage DAC at every length | 02 | A14-01 | open | — |
| TM-03 | High — newest-bit main pulse and clock-low publication | 02 | A14-01/03 | open | — |
| TM-04 | High — seven Pulses outputs and four actual conjunctions | 03 | A14-01/03 | open | — |
| TM-05 | Medium — five-weight Volts, distinct from a quantizer | 03 | A14-01/03 | open | — |
| TM-06 | Medium — eight real lengths and versioned old positions | 02 | A14-01/04 | open | — |
| TM-07 | Medium — separate CHANGE/WRITE and explicit software reset | 02 | A14-01/03 | open | — |
| TM-08 | High — quantize inside both scale and range | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-09 | High — checked MIDI ranges and note values | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-10 | Medium — support MIDI note zero | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-11 | High — release note on its original MIDI channel | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-12 | High — retain cleanup state across failed sends | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-13 | Medium — reject non-finite probability inputs | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-14 | Medium — enforce public tap upper bound | 01 | A14-02 | done | Slice01 ledger V rows and CDC review02 at1210b64; pre-fix095494e reproduced; review01 V02/04/05/06 retained382827d with applicability check. |
| TM-15 | Medium — implement defined serde surface or withdraw claim | 04 | A14-04 | open | — |
| TM-16 | Medium — defined versioned RNG/replay compatibility | 04; starts before 02 semantic changes | A14-04 | open | — |
| TM-17 | Medium — independent musical oracle alongside integration checks | 02/03; final walk 04 | A14-01/05 | open | — |
| TM-18 | Low — accurate explanations and executable MIDI example | 01–03 as affected; final walk 04 | A14-05 | open | Slice01 API/error/channel/retry docs and real recording example accepted1210b64; corrected hardware/expanders/replay docs remain02/03/04. |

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
