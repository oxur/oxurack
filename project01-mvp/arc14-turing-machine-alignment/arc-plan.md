# Arc14 — Turing Machine behavioural alignment

Version 1.0 — 2026-10-29. Status: **planned; follows accepted Arc07/Slice02 and
precedes Arc07/Slice05**. No implementation assignment is issued by this plan.
Authority: Duncan explicitly requested this arc and its insertion after the
2026-10-28 audit discussion. Three-Contributor Workflow / Expedited Mode remain
selected: Sofie/CDC owns architecture and the first slice; CRC independently
reviews CC and prepares subsequent slices within the approved design. Duncan
relays handoffs and owns integration unless explicitly delegated.

| Field | Value |
| --- | --- |
| depends-on | Accepted Arc07/02 session editing/observation; existing Arcs09–12 sample, seed, MIDI, persistence and live-operation contracts |
| blocks | Scheduled resumption of Arc07/05; faithful Mk2/Pulses/Volts claims; final acceptance of the corrected instrument |
| related | Arc07/06/03/04, Arc13 catalog and checkpoints, Arc08 final validation; original Arc06/10 Turing work |
| delivery home | Existing `crates/oxurack-mod-turingmachine`, affected core/facade integration, rack-live and musical examples/docs on the implementation branch, then main |
| evidence home | Existing audit remains in project artifacts; each issued slice uses its own `artifacts/` only for needed supporting evidence |

## Capability and reason for the interruption

Deliver a playable standalone and rack Turing Machine whose digital behaviour
matches the independently reconstructed Music Thing Modular Mk2, Pulses and
Volts relationships, surrounded by explicit software MIDI policies. Resolve all
18 findings without discarding the useful standalone/rack separation, live
editing, typed wiring, seed handling, observation, Scope or MIDI ownership work.
This is Boolean/control-behaviour alignment, not electrical simulation.
Arc14 uses the standing project workflow unless Duncan changes it; the concurrent
Slice02-only autonomous role/model selection does not extend to this arc.

The [audit](../artifacts/turing-machine-deep-dive-2026-10-28/03-rust-audit.md)
identifies 8 High, 9 Medium and 1 Low findings. Its baseline is main
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`; the inspected Turing crate and public
integration test were identical on the active implementation branch at the audit.
At this planning intake the pre-Arc14 candidate is `095494e` on
`codex/oxurack-module-behavior-installation`. Re-pin source and inspect drift after
Slice02 acceptance; none of these pins predicts its eventual accepted revision.
The audit is evidence from one reviewer, not independent acceptance of repairs.

Read the [tutorial](../artifacts/turing-machine-deep-dive-2026-10-28/01-understanding-the-instrument.md),
[pinned sources and software comparison](../artifacts/turing-machine-deep-dive-2026-10-28/02-sources-and-software-comparison.md)
and [alignment recommendations](../artifacts/turing-machine-deep-dive-2026-10-28/04-alignment-recommendations.md)
for the musical rationale and reproduction routes. Hardware schematics supply
the reference; an unrelated VCV implementation does not become the oracle.
Unavailable Stellare source or physical measurements do not block established
Boolean/API repairs. Do not invent unobserved analogue or Stellare behaviour.

## Entry, sequencing and preservation

1. Duncan completes shepherding Arc07/02 under its existing prompt and criteria.
   Its assigned independent reviewer (CDC under the 2026-10-29 Slice02-only
   two-contributor override) records acceptance of all five SO rows before Arc14
   implementation starts. Preserve that autonomous closeout's stop/retrospective
   endpoint; it does not authorize automatic entry into Arc14.
   This arc adds no Mk2-fidelity exit criterion to Slice02 and changes no issued
   prompt, correction count or accepted row. Slice02 can prove observation and
   live-edit invariance against the existing engine while that engine is flawed.
2. CDC records the accepted source base, assesses overlap and prepares Arc14/01's
   complete open set. Use a coherent non-default implementation branch containing
   the accepted input; do not create a second source line from stale main.
   Main integration remains Duncan's action unless delegated. An accepted source
   candidate is sufficient input; unrelated whole-arc closure is not required.
3. Execute Arc14/01 → 02 → 03 → 04. Arc07 remains open while this scheduled
   interruption runs. Arc07/05 is technically largely independent: delaying it is
   an Operator-approved priority, not a fabricated engine dependency.
4. After Arc14's composed acceptance and downstream reconciliation, resume
   Arc07/05 → 06 → 03 → 04 under directive14, as amended by
   [directive15](../cdc-directive15.md). Arc13 and Arc08 retain their scope.

Previous acceptances and traces remain evidence for their original revisions and
contracts. Retain unaffected evidence with a dependency/revision rationale;
re-run checks affected by changed semantics. Do not silently rewrite an old
expected MIDI stream or treat prior playback as a witness of the corrected model.
P-07 remains accepted as written; P-01–P-06 and release gates remain open.

## Target relationships and compatibility boundaries

- Keep a sixteen-stage register. The hardware length selector uses
  **2, 3, 4, 5, 6, 8, 12, 16**. Its feedback tap changes; the main DAC always reads
  the same first eight stages. Preserve the verified shift/tap arithmetic.
- Normal incoming bits keep or invert feedback, including deterministic preserve
  and invert endpoints and a fair centre. Use an explicit inversion probability;
  a linear software knob mapping is an idealisation, not a measured analogue law.
  Force-zero/force-one WRITE is a separate clocked override. Reset is a software
  extension with a deliberate publication contract.
- Main pulse follows the newest stage masked by clock. Gates and pulses are
  distinct: a falling clock must lower pulses without requiring another register
  step. Preserve the five-phase schedule and delayed publication unless an
  explicit CDC amendment supplies a replacement contract and affected evidence.
- Pulses exposes seven single-stage pulses and the four specified conjunctions:
  1&2, 2&4, 4&7, 1&2&4&7. Volts exposes five adjustable stage weights with fixed,
  documented full-scale normalization. A second quantizer or clock divider may
  remain only as a clearly named software extension, not a hardware equivalent.
- Scale/key, note range, velocity and MIDI duration are software policies. Their
  changes must not alter register/raw readouts. Define MIDI note authorization,
  clock-low behaviour and note cleanup separately; fixing a scalar pulse does
  not silently redefine the sink's note-duration policy.

Compatibility is part of each semantic change, not cleanup postponed to Slice04.
Before issuing Arc14/02, CDC resolves the exact public control/alias vocabulary,
length-position mapping (including old length 10), ports, pulse/reset timing,
MIDI duration, raw-output normalization, saved-format identification and replay
version. Before Arc14/03, resolve expander names/weights and their saved forms.
Record these in the appropriate slice plan and implementation recipe; CC must
not choose consequential musical or compatibility policy by implication.

Prefer one versioned corrected instrument. Preserve public standalone interfaces
through checked additions and documented aliases where viable; any incompatible
signature or behavioural guarantee needs an explicit CDC/Operator decision before
its prompt. Do not silently repurpose `set_write` or an old patch field. Mapping
old probability p to inversion q=(1-p)/2 preserves one-step probabilities only;
it does not preserve old seeded performances or corrected DAC/pulse outputs.

Every slice that first changes persisted meaning must land its version marker,
loader/migration or clear rejection, fixtures and help together. Old unversioned
patches must not quietly acquire new sound. Preserve legacy trace/source/lockfile
provenance; use a bounded legacy bridge only if the agreed compatibility contract
requires it, not a permanent family of allegedly identical hardware engines.

Resolve TM-16 with a named portable PRNG, fixed seed/decision mapping, versioned
golden vectors and evidence matching the promised replay envelope. CDC selects the
concrete algorithm/version before the first RNG change; do not rewrite unrelated
workspace RNG policy. If portability is instead deferred, obtain an explicit plan
amendment narrowing claims to the tested build/dependency/architecture boundary.
No host-only test establishes cross-architecture playback. Exact performance
checkpoints remain Arc13 work; configuration serialization is a separate surface.

## Four runnable delivery slices

These are arc-level scopes, not issued assignments or placeholder slice folders.
Write each detailed open set only when next. If source-grounded sizing requires
splitting a slice, preserve every finding/criterion and record the amendment.
There is no separate research, reference-only or final testing slice.

| Order / intended slice | Usable result and delivery | Finding ownership and input |
| --- | --- | --- |
| 01 — validated MIDI behaviour | Existing instrument accepts defined MIDI ranges, remains in the selected scale/range, supports note zero, rejects invalid/non-finite inputs and bounds taps; direct wrapper releases on the original channel and retains failed cleanup for retry. Ship checked API wiring, real executable example/help and boundary/lifecycle regressions together. | Primary TM-08–TM-14; affected TM-18. Consumes accepted Arc07/02; does not depend on choosing a new hardware knob curve. |
| 02 — faithful core and main readout | Play a corrected loop with preserve/invert locks, real length positions, fixed DAC, independent force-write and accurate main gate/pulse publication through standalone and rack-live. Ship raw readouts, compatibility/version handling and circuit-derived tests with the change. | Primary TM-01/02/03/06/07; TM-17 and affected TM-16/18. Consumes 01 and CDC's resolved semantic/compatibility decisions. |
| 03 — faithful expanders | Patch actual Pulses combinations and five-weight Volts through the rack with usable parameter/port inspection, persistence, examples and clock-high/low/weight truth tables. Retain optional quantization as an explicit downstream software policy. | Primary TM-04/05; TM-17 and affected TM-18. Consumes 02's register/readout/publication contract. |
| 04 — versioned replay and complete workflow | Deliver the defined serde surface (or explicitly withdraw the unsupported feature), complete the replay guarantee and exercise corrected edit/watch/save/fresh-reload/MIDI cleanup as one instrument. Finish consumer docs and remaining migration cases, reconcile downstream plans and assemble arc evidence. | Primary TM-15/16; final TM-17/18 and all-finding walk. Consumes 01–03; does not defer their necessary wiring, compatibility or tests until here. |

The first slice makes the existing instrument safer to play immediately. The
second makes the core recognisably correct; the third makes the expanders useful.
The fourth composes already usable increments and closes remaining feature/replay
claims. Preserve existing finite runners and the pure default crate with optional
rack/device dependencies. No general hardware-emulation crate, async sender,
second scheduler or universal signal ontology is a prerequisite.

## Verification carried with delivery

Reproduce each assigned finding on the pinned pre-fix source, then show its repair
through the production public path. An independently justified no-op needs the
same traceability; a finding cannot disappear because an API moved. Store the
18-ID disposition in the [arc ledger](ledger.md) and link to child rows/reviews.

TM-17 applies across slices: derive the reference from pinned circuit connections,
explicit bit conventions and arithmetic, not calls to production `TuringMachine`.
Keep existing engine-versus-adapter tests for integration agreement. Add:

- All 65,536 register words, eight real taps and both incoming bits for recurrence;
  fixed first-byte DAC comparisons at every length, including 0xABCD → 0xCD.
- Preserve/invert endpoint checks at every real length, allowing shorter fundamental
  periods and startup tails; scripted flip decisions with exact state/readouts.
  Statistical checks supplement these; they are not the only probability oracle.
- Clock high/low truth tables over all 256 first-byte states for main/Pulses;
  one-bit/one-weight and multi-weight Volts vectors with explicit normalization.
- Sequential force-zero/one writes and override/probability interactions. Negative
  controls must fail for the old moving DAC, high-bit pulse and keep-or-resample law.
- Out-of-scale bounds with a valid alternative, ranges with no scale member,
  reversed/out-of-MIDI bounds, zero-only range, NaN through public entrypoints,
  oversized taps, old-channel Note Off and failed-send retry. Choose and document
  the typed rejection policy for empty playable ranges before implementation.
- Actual core propagation/public facade, live edits/rejected-update atomicity,
  seed/instance derivation, save/continuation/fresh-process replay, replacement,
  stop/unload cleanup and default/no-graph operation where affected. No tick solely
  to acknowledge a command; save/inspection must not consume musical state.
- Compile actual enabled-serde consumer requirements if retained; distinguish
  configuration/readout round trips from engine checkpoint claims. Run RNG golden
  vectors and fresh-process traces under the exact documented replay boundary.

Each slice runs its required native/host/feature checks under the current project
contract; preserve failures and explain retained evidence. Recording/failing MIDI
senders prove message/state logic, not physical delivery. Duncan's corrected musical
witness (software or hardware MIDI) is distinct from prior playback and from
final Arc08 controller/timing/
resource/soak acceptance. Physical/analogue uncertainty must remain visible.

## Exit and downstream reconciliation

All child slices require CRC acceptance. CRC assembles composition at one candidate
revision; CDC independently verifies arc composition, walks all six A14 rows and
18 finding dispositions, and records the arc close and retrospective under the
existing workflow. A child count or a pleasant demo alone cannot close this arc.
No established finding is deferred out of Arc14 without an explicit CDC/Operator
amendment, a named owner, preserved reason and concrete re-entry condition.

Before resuming Arc07/05, update affected project/Arc07/Arc13/Arc08 requirements
against the accepted interfaces: controls and mappings, port vocabulary, patch
compatibility, seeded fixtures, quantizer/range consumers, replay and final musical
acceptance. Record both changed obligations and unaffected requirements retained
with rationale. Do not expand the eleven-module catalog or import Arc13 checkpoint
work, generic hardening, analogue simulation, VCV reverse engineering, GUI work or
the postponed compositional card project. Arc07 resumes at05 without being falsely
closed and reopened. Main integration and release remain separately attributed.

## Version History

- v1.0 — 2026-10-29: Duncan requests Arc14 after Arc07/02 and before Arc07/05.
  The 2026-10-28 audit of inherited Arc06/10 behaviour supplies 18 finding IDs;
  plan four runnable correction slices, independent oracles, explicit compatibility
  and a downstream reconciliation gate. All criteria start open; no source repair,
  new slice assignment or historical acceptance is claimed.
