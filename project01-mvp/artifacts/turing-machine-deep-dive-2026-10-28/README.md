# Turing Machine deep dive and audit

**Reviewed 2026-10-28.** The original hardware design is coherent and musically richer than the model in Oxurack's original analysis. Oxurack has a useful, carefully integrated shift-register MIDI instrument, but several central behaviours do not match the Mk2. Correct the model and independently test it; preserve the useful integration work.

## Reading order

1. [Understanding the instrument](01-understanding-the-instrument.md): a musician-facing explanation of the memory, both locked regimes, pitch contour, controls, Pulses, and Volts, with worked examples.
2. [Sources and software comparison](02-sources-and-software-comparison.md): schematic reconstruction, exact upstream revisions, Stellare panel evidence, and an inspectable Infinite-Noise VCV implementation.
3. [Rust audit](03-rust-audit.md): all eleven Turing source files, inline tests, public rack integration, documented boundaries, 18 findings, clean checks, and reproduced evidence.
4. [Alignment recommendations](04-alignment-recommendations.md): a concrete target, ordered repairs, discriminating tests, and compatibility choices.
5. [Evidence and replay](evidence/README.md): logs, probe source, source hashes, provenance, and known limits.

## Principal conclusions

- The hardware chooses whether to **keep or invert** feedback. Our keep-or-randomize implementation loses the inverted-lock half of the control and gives the wrong centre behaviour.
- The hardware DAC reads a fixed group of eight stages. Our readout moves at lengths 12 and 16.
- The hardware main pulse follows the newest bit masked by clock. Our high-bit gate changes the rhythm/pitch relationship and limits note eligibility to the high half of the DAC range.
- The Pulses expander's seven individual pulses and four specific intersections are not our six adjacent-bit pairs. The panel labels interpreted as clock divisions were misread.
- Volts is five adjustable stage weights, not a second quantizer. The main SCALE control changes output amplitude, not musical key.
- There are also reproducible quantizer bounds/scale errors, two standalone MIDI cleanup/channel bugs, an ineffective serde feature, and an unsupported portable-seed promise.

The assessment applies to source `cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. The inspected Turing crate and umbrella integration test are identical on the active implementation branch. This is a Turing-subsystem audit, not an assertion that the whole Oxurack workspace was audited.

## Finding index

| ID | Severity | Subject |
| --- | --- | --- |
| TM-01 | High | Missing inverted locking and incorrect probability law |
| TM-02 | High | Length-dependent DAC tap |
| TM-03 | High | Wrong main pulse bit and absent clock-low rendering |
| TM-04 | High | Incorrect Pulses output topology |
| TM-05 | Medium | Missing Volts weighting under an inaccurate equivalence claim |
| TM-06 | Medium | Non-hardware length and displaced switch positions |
| TM-07 | Medium | Conflated CHANGE/WRITE controls and reset attribution |
| TM-08 | High | Quantization escapes the chosen scale at range boundaries |
| TM-09 | High | Standalone invalid ranges/notes panic or exceed MIDI bounds |
| TM-10 | Medium | Incorrect exclusion of note number zero |
| TM-11 | High | Standalone channel change can strand a note |
| TM-12 | High | Failed standalone cleanup loses retry state |
| TM-13 | Medium | NaN probability state |
| TM-14 | Medium | Unbounded public register tap arguments |
| TM-15 | Medium | Advertised serde traits are absent |
| TM-16 | Medium | Same seed is not a portable replay format |
| TM-17 | Medium | Integration agreement mistaken for independent musical evidence |
| TM-18 | Low | Documentation details and inert MIDI example |

Totals: **8 High, 9 Medium, 1 Low; no established Blocker.** Each finding has location, scale, consequence, evidence, and concrete repair direction in the Rust report. Hardware omissions, established API bugs, and open policy choices are distinguished there.

## What the verification establishes

The existing default suite passes 112 tests; all features pass 134; the public rack integration suite passes five, including fresh processes. Scoped all-feature/all-target Clippy succeeds. These are useful positive results, not a hardware-fidelity verdict.

New exhaustive checks cover all 65,536 register states. Fixed DAC readout disagrees in 65,280 states at each of lengths 12 and 16; the main pulse bit disagrees in exactly half the states at each real length. Clean controls verify 131,072 shift cases and 524,288 feedback-tap cases without a failure.

Public API probes reproduce quantizer and probability defects. A harness compiles the unchanged direct MIDI wrapper with a recording/failing sender and reproduces both lifecycle bugs. An enabled-serde consumer fails its advertised trait requirements as expected. Raw logs and probe sources are retained, including the initial offline dependency-resolution failure.

## Sources and remaining uncertainty

Hardware claims were checked against pinned front/back and expander schematics, using visual inspection and parsed net connections. No physical electrical measurements or analogue simulation were performed.

The Stellare repository was initially described in chat as source. Inspection corrected that: it contains documentation/images, with no implementation source found in its public history. Its VCV listing says freeware. The comparison therefore separates Stellare's visible panel from an actual source review of Infinite-Noise. No Stellare MOVE/RESET algorithm or binary behaviour is invented.

The source review and recommendations identify useful further hardware/VCV witnesses, but the established defects do not depend on those missing measurements. The unavailable Stellare source prevents a source audit of that particular module; it does not prevent the independently sourced hardware assessment or the alternative VCV source comparison.

## Preservation and status

Only this new supporting-artifact directory was written in the planning worktree. Production source, production tests, dependencies/lockfile, prior design documents, issued prompts, ledgers, and accepted statuses were not modified. There was no commit, push, merge, device playback, external message, or remediation.

The original analysis remains preserved as provenance. Git history places the core keep-or-randomize and moving-DAC decisions in the initial implementation lineage; later adapter work inherited them. Git author fields do not establish which human or assistant generated a particular line. The user's account supplies the Claude/Sofie collaboration context; the technical conclusions stand on source and reproduction rather than authorship attribution.

My recommendation is to retain the integration architecture, repair independent API/lifecycle defects, establish circuit-derived reference vectors, then correct the musical core under an explicit compatibility decision. Proposed repairs are not independently accepted implementation work, and this report does not reopen or close project ledger rows.
