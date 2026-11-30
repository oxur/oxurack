# Validation and release

## Current aggregate acceptance plan — version3.0, 2026-11-30 CST

OPEN; planning-only update after Arc16 delivery and Arc17 research. Main is f1681f49, including accepted application/test cleanup; successful hosted46338307562 is retained at its source/date, not a fresh CI check. Research58e8e2a is separate and supplies UI design/test lessons only. P-01–06 and A-08-01/02 remain OPEN; P-07 retains its original acceptance. This section supersedes earlier current-main/role/scheduling pointers without rewriting evidence.

### Capability and inputs

Accept the assembled eleven-family MIDI rack against reproducibility, physical transport/timing, resource, documentation and musical-use requirements; publication remains separately authorized. Consume usable integrated increments, including the chosen opt-in Arc07 UI and later Arc13 catalog. Ordinary tests, errors, docs, packaging and integration land with their features, not at this final arc. No new restart-baseline campaign is required because time passed or a UI library changed.

| Work / retained owner | Specific prerequisite and exit |
| --- | --- |
| Q-02 / reserved02 coverage provenance | Current source/toolchain/features and actual profiling/build outputs. Agree a concrete diagnostic budget/consumer/stop before any investigation. Establish trustworthy warnings/denominator for the code actually measured, including any selected runtime UI features; historical profile mismatches are not a fresh diagnosis. |
| Q-03 / reserved03 behavioral hardening | Trusted Q-02 report at the hardened revision. Add tests/fix actual behavior gaps to meet retained95%; no padding, new exclusions or percentage from mismatched profiles. Reuse library/CLI/terminal test boundaries rather than writing a harness. |
| Reserved04 physical timing / Duncan plus assigned contributors | Implemented Arc07 external START/STOP/CONTINUE/master-slave path, named endpoint/DAW and agreed conditions. Measure retained P99<500us and tempo/transport changes. Logical sample determinism, UI refresh, controlled-host scheduler tests and audible software playback do not satisfy this measurement. |
| Resource/soak | Integrated representative configurations and recorded10/50/100-module cases, followed by24h soak with errors, memory/resource behavior and cleanup accounted for. Measure active UI overhead where relevant; do not infer a real-time guarantee from TestBackend or render frequency. |
| Musical/replay/docs/composition | Full selected catalog/current configuration and integrated Arc07 controller/transport/UI. Demonstrate saved-patch fresh-process replay, runtime edits and actual controller/recording session, clear errors and module docs. Walk P-01–06, all child/carryover owners and original inventory A–I; no inherited promise disappears behind a successor arc number. |
| Release gate | Current accepted integrated candidate, required independent/Operator judgments and complete unresolved/deferred accounting. Obtain separate tag/publication authorization; a green hosted build or research acceptance is not release approval. |

Two-contributor CDC/CC is the current workflow when execution is selected, with named settings/independent attribution recorded before each assignment; historical CRC roles below describe their original workflow. Actual release/integration authority remains with Duncan or his explicit delegation. Reserved IDs are not issued assignments or newly created directories. A missing hardware input blocks only its dependent claim; trusted-coverage work and ready module/software delivery can proceed when authorized.

### Research-informed validation and documentation

Use Rust literals/model tests and Ratatui Buffer/TestBackend for data/visual meaning; actual-binary termlens for editor/pane/refresh/resize and current owned-process/termios cleanup; assert_cmd/predicates/stock fixtures for CLI/files/stdio. Observe actual product stdout independently in the same interactive scenario. A file capture is not a blocked-pipe test, normal cleanup is not arbitrary crash recovery, and synthetic known note intervals are not real MIDI/capture semantics. Name those limits rather than creating a larger fault platform.

Preserve both EOF regressions, the eight approved graph-off pressure exclusions and opt-in controlled-host timing probes from accepted Arc16. UI work is not authority to reinstate arbitrary latency ceilings, repeat the whole pressure matrix in each feature mode, or alter asserted functionality. Retain unaffected independent proof with revision/date, then run current affected/aggregate claims on the integration candidate. Capture complete significant failed/retried command output from the outset with ordinary tools, not a receipt-generation framework.

Every selected module increment includes user instructions and a maintainer/module-authoring guide using the actual engine/rack APIs, seeds, ports, persistence and tests. Application/frontend/protocol/plot internals remain private; docs distinguish supported library APIs from evolving CLI and maintainer details. Public examples remain small Rust-only, discussed-first demonstrations. Future default pane promotion needs a product user witness/decision, separate from this arc's inherited release targets.

Version history3.0: Arc16's delivered input and Arc17/01–05's model/cell/process/stdio lessons update aggregate acceptance, feature-specific quality/docs and current workflow. All original targets/rows remain; no investigation, hardening, hardware use, timing-policy change, source edit or release is executed by this refresh.

## Historical plan and decision record — through2.9

Status: remaining validation/release work —v2.9, 2026-11-04. Slice01 restart
baseline is accepted as historical observation evidence; no release acceptance.
The delivery plan immediately below supersedes the reconstructed sequencing.
Integrated input main/originbcb56c5 now includes accepted Arc15 through explicit2026-11-04 delivery; prior integrated5bca1aa remains ancestral and accepted source/date proofs remain unchanged. No Arc08 execution or release is inferred; all retained gates below stayopen.

## Current delivery plan — v2.3, 2026-10-15

Deliver a reproducible rack that meets the retained musical, timing and resource
requirements, with usable instructions and an explicit release decision. This
arc finishes aggregate acceptance; it does not postpone feature wiring, ordinary
tests or user docs until the end. Existing checks/fixtures from accepted 09–12 and
the live-interface work are inputs, with their original revisions and limits.
No repeated restart-baseline packet is needed merely because time has passed.

| Remaining work / owner | Specific input | Useful exit and destination |
| --- | --- | --- |
|02 coverage provenance,Q-02; CRC authors, CC executes after scheduling | Current coverage tool/build/features and the retained profile-mismatch observation; not completion of every feature | Trusted, reproducible denominator and disposition of warnings, so 03 can select actual behavioral gaps. Investigation scope/usefulness/applicability/concrete budget must be agreed with Duncan before starting. |
|03 coverage hardening,Q-03; CC/CRC | Trusted02 report for the source being hardened | Real behavior tests and any approved fixes in source, with trusted coverage meeting 95%; no padding/exclusions. Earlier meaningful feature tests are retained, not deferred here. |
|04 hardware timing; CDC/CRC plus Duncan for setup/witness | Implemented external clock/transport path, a named endpoint/DAW and agreed measurement conditions | Reproduced master/slave/transport evidence for P99 < 500 microseconds and explicit ignored-test disposition. Keep unavailable hardware as a named blocker of this claim only. |
|Resource and soak work; detail when ready | An integrated representative rack and documented 10/50/100-module configurations | Measured benchmarks and 24-hour soak with errors/cleanup accounted for; no inferred result from unit tests or a software endpoint witness. |
|Musical/composition/documentation acceptance; CRC assembles, CDC independently reviews, Duncan witnesses | Accepted feature increments integrated to the chosen candidate, controller/transport for the full promised task | Reproduce a saved patch across fresh sessions; perform live/controller recording; reconcile module docs/errors and any remaining gaps against P-01–P-06. Release/tagging needs separate explicit Operator authorization. |

02/03/04 retain their reserved IDs, but are not automatically new assignments.
Coverage provenance blocks authoritative coverage-based claims, not new musical
features. Hardware timing requires the actual transport behavior it measures,
not administrative completion of every historical arc. Final whole-project
composition and release gates still consume the complete promised result.
Reuse suitable accepted fixtures and checks; rerun affected/current aggregate
claims instead of re-creating every historical packet. If a run exposes a defect,
repair the concrete affected behavior under an authorized component scope rather
than opening a generic audit or modernization campaign.

P-03/P-04/P-05 and both A-08 rows stay open. The eleven-module envelope, 95%,
P99 < 500 microseconds, 10/50/100-module benchmarks, 24-hour soak and Operator
recording requirement are unchanged. Main is the intended source destination;
CRC's evidence packet is not integration, musical acceptance or publication.
No new directories, tools, investigations or validation executions are assigned
by this plan refresh. CDC retains design/first-slice decisions; CRC prepares
subsequent assigned work within those decisions.

Version History: **v2.3 — 2026-10-15**, Duncan's framework 2.7.2 request and
Arc07/02's delivery review exposed stale all-arcs/baseline sequencing. Narrowed
dependencies, placed ordinary docs/tests with feature delivery, and retained final
aggregate validation and all targets. Historical Q assignments below are preserved.

## Historical outline and amendments

The following records explain the migration and earlier assignments; the current
plan above governs scheduling. No historical evidence is relabeled as fresh.

## Capability and dependencies

The assembled rack meets deterministic, timing, resource and musical-use requirements.

Dependencies: Composition of arcs01–07; physical MIDI endpoints and an Operator recording session.

## Document-backed slice breakdown

No historical slice document to move here. Candidate work remains at arc level until selected.

Slice numbering records the historical order within this arc. Foundation precedes
dependent work; an existing document is not a newly issued assignment.

## Remaining work and boundaries

Outline only: current workspace checks and inherited coverage target; deterministic saved patches in fresh processes; feature combinations; master/slave hardware jitter; 10/50/100-module benchmarks; 24-hour soak; module docs/examples; errors and Raw(u16) usage; real DAW session. Reconcile public docs before any approved release. No tag, publication, or acceptance is implied by this migration.

The [project roadmap](../project-plan.md) and [backlog](../artifacts/status-and-backlog.md)
govern current interpretation. Historical docs retain their original text and links.
This migration neither reruns implementation validation nor closes this arc.
The sibling [ledger](ledger.md) records the composition checks to establish on resumption.

## Version History

- v1.0 — 2026-09-17: Reconstructed capability and document ownership during the
  Operator-authorized planning migration; future slice detail deliberately deferred.

## Active breakdown — v2.0, 2026-09-17

Was: planned outline only. Now: baseline work is active before product integration.
Final capability and all previous acceptance requirements remain unchanged.

| Slice | Scope | Dependency / exit |
| --- | --- | --- |
| [01 restart baseline](slice01-restart-baseline/slice-plan.md) | Reproducible tool/build/test/feature/coverage observations, row-qualified inherited obligations and source-gap evidence | Existing source and migration; CRC accepts evidence completeness, not product fitness |
| Subsequent validation slices, detailed when ready | Capability-specific reproduction, fresh-process determinism, named hardware timing, benchmarks/soak, musical-use and documentation acceptance | CDC/Operator milestone and available implementations; no directories or assignments yet |

Baseline first is independent of whether MIDI, science-rig or Chord is selected.
A failing check is a retained finding, not authorization to repair code or weaken
a criterion. CRC routes cross-arc remediation to CDC through the Operator.
The baseline consumes historical records without depending on unearned arc closure.

### Version History — restart amendment

- v2.0 — 2026-09-17: Slice01 added because reconstructed arcs01–06 lack current
  validation. Split early baseline observation from final integrated acceptance;
  kept inherited coverage, hardware, soak and Operator requirements intact.

## Operator priority amendment — v2.1, 2026-09-17

The Operator selected **Turing Machine inside the Bevy rack producing MIDI first**,
then **Clock, LFO and Scope as a testing workbench**. This supersedes the unresolved
milestone choice above. Retain all other MVP capabilities as later work. Scope is
an explicitly selected diagnostic addition; a full TUI/GUI, Chord/state extension
or general cable-editing API is not automatically required for the first milestone.

The [dependency and execution map](../arc08-validation-and-release/slice01-restart-baseline/artifacts/turing-machine-dependency-map.md) records source-supported hidden
prerequisites: module system installation, tick/edge/phase ownership, patch seed
handoff, ordered MIDI events and note cleanup, RT lifetime/backpressure, then bounded
Scope capture and a minimal observation interface. The next issued slice remains
arc08/slice01 baseline; it now validates these TM-first dependencies. Following
baseline, CDC details the smallest prerequisite implementation slice(s), then the
adapter and MIDI-out path. CRC may not invent the cross-arc API contracts.

Historical carryover candidates remain pending independent review. Capability
ownership remains with the named domains until a recorded successor assignment;
reopening the same arc with a new slice is allowed and does not resurrect an old
prompt. No original requirement is removed by focusing this sequence.

### Version History — priority amendment

- v2.1 — 2026-09-17: Operator response during arc08/slice01 preparation selected
  TM-to-MIDI, then Clock/LFO/Scope; dependency inspection showed execution/seed/event
  contracts must precede a useful adapter. Original broader backlog retained.

## Quality successor assignment — v2.2, 2026-09-17

Slice01 is accepted for observation evidence; no product quality gate thereby
passes. CRC escalation03 and CDC reproduction assign the following bounded work:

| ID | Scope / exit | Re-entry / owner |
| --- | --- | --- |
| Q-01, arc09/slice01 | Repair observed rustdoc links and prove strict all-feature and feature-off docs pass | First implementation slice, CC repair / CRC reproduction; CDC found 11 diagnostics |
| slice02-coverage-provenance (Q-02) | Diagnose 9 mismatched-profile functions, isolate generated outputs and pin tools/source/features; explain or eliminate warnings before trusting coverage | CRC prepares within this evidence contract when scheduled; unexplained mismatch blocks authoritative percentage |
| slice03-coverage-hardening (Q-03) | Use trusted report to close real behavioral coverage gaps against the retained 95% target | After Q-02; scope tests by actual missing behavior, escalate cross-arc repairs, no padding/exclusions |
| slice04-hardware-timing | Named endpoint/DAW master/slave transport, P99 <500 microseconds and explicit ignored-test dispositions | After playback implementation and Operator-provided hardware/setup |

10/50/100-module resource work, 24h soak and Operator musical-use acceptance remain
in A-08-01 and P-03/P-05; detail later slices when their products and hardware exist.
No future slice directory is created before its open set is ready.

### Version History — quality return

- v2.2 — 2026-09-17: CRC escalation03 retained below-target coverage and profile
  warnings; CDC reproduced a larger docs error set. Assigned bounded owners and
  re-entry without weakening targets or authorizing dependency modernization.

## Arc14 reconciliation / Version2.4 —2026-10-30

Accepted candidate95d5085 contains corrected TM/true Pulses/five-weight Volts,
validated MIDI, mk2-v1/rejection/manual migration, explicit unsupported-serde
withdrawal and actual configured save/fresh restart. Arc14 software18/18 done;
fresh composition and corrected Duncan listening still gate Arc14. Consume its
actual [assembly](../arc14-turing-machine-alignment/closing-report.md)/current
fixture/docs and original-source evidence rather than old13/70 expectations;
corrected15/78/new2 traces retain their source/lock/date. No version-invariant
same-sound, exact checkpoint, full-LFO crossplatform or electrical claim.

Both A08 rows/P01–06 remain open.95% trusted coverage, named P99<500microseconds,
10/50/100-module benchmarks,24hsoak and actual controller/recording/final release
authorization remain unchanged. CLI logical sample barriers/one-host2ISA traces
and musical endpoint witness do not satisfy those measurements. Seven remaining
Arc13 modules/exact checkpoints and eleven total modules unchanged. No new
investigation, hardening execution, tool, future role selection, slice directory
or release action assigned by this reconciliation; future scheduling/authority
remains CDC/Operator-owned. Historical plans/evidence below/above remain preserved.

## Arc14 fresh review returned / Version2.5 —2026-10-30

Fresh independent report54da540 accepts A14-01/02/03/04/06/all18software at95d5085.
The earlier reconciliation paragraph records the prior assembly cutoff when
fresh review was pending; now only actual Duncan corrected musical witness
keeps A14-05/Arc14 open. Question delivered, no reply. No changes to this arc
scope/interfaces/criteria/gates or future staffing/authority; both arc rows remain
open. Stop at Arc14, no successor execution or main/release action inferred.

## Arc14 formal close / Version2.6 —2026-10-31

Arc14/all6/all18/37criteria accepted95d5085 with freshsoftware54da540 and actual
Duncan corrected-test attestation; exactQ/A/unstatedmetadata limits preserved in
closeout. Was humanwitnesspending, nowcomplete. This is not a namedroute/OS/lock
measurement or finalcontroller/recording/physicaltiming/release certificate.
All A08/P01–06 targets remainopen, unchanged95%/P99/10-50-100/24hsoak/11modules.
ImmediateArc07/05 continues under its own currentboundedcodec authorization; no
A08 investigation/hardening/release scheduled here. Mainintegration has no numbered
slice; Duncan/explicitdelegate integrates acceptedcandidate with driftchecks,
and final A08composition consumes that integratedcandidate. Question aboutwhere
integration belongs did not authorize merge/push. No source or endpoint action.

## Integrated input receipt —Version2.7,2026-10-31

[Project integration16 record](../project-plan.md) verifies normalmainpush5bca1aa incorporating accepted Arc07/01–02/05 and Arc14 with useful main-only docs, no runtime change beyond accepted9b. This supplies an integrated input, not final composition/coverage/physicaltiming/resource/soak/controller/recording/release acceptance. All A08/P01–06 criteria stayopen. Later06terminal decision rejects Rustyline18.0.1 under current stderr contract; no investigation/implementation/release is assigned to Arc08 by this availability update.

## Version2.8 —Arc15 accepted input/quality provenance,2026-11-04

[Arc15 runtime foundations](../arc15-interactive-runtime-foundations/closing-report.md) accepted/closedbcb56c5/all26child+all7arc, fresh independent94f625c; this is a LOCAL candidate, not newly merged main. Main5b remains integrated input through9b; final Arc08 composition consumes an actually integrated chosen candidate. No Arc08 execution/release or physical timing acceptance inferred.

Retain Arc15 current301/299facade/99rack-live/4docs/strict/normal+failure workflows and exact older native/host/restricted source-date proof via its signed review. One unchanged trace EOF assertion failed at577, focused/full/current suites and fresh composition pass, cause unassigned; preserve this observation for selected quality/provenance work if it recurs, not a new broad investigation or suppressed failure. Coverage95%, resources10/50/100,24hsoak, actual controller/transport/hardwareP99<500us, musical recording/finalcomposition/error-doc review and explicitrelease retain their existing owners/criteria unchanged.

## Version2.9 — integrated Arc15 input,2026-11-04

Accepted Arc15 is now fast-forwarded/pushed main/originbcb56c5 by subsequent Duncan instruction. Was input5bca1aa plus local candidate; now exact independently accepted source is integrated. [Delivery receipt](../arc15-interactive-runtime-foundations/artifacts/main-integration-2026-11-04.json). No Arc08 criterion closes: physical timing/coverage/resources/soak/musical/controller/recording/release retain original owners and gates; no Arc08 execution authorized.
