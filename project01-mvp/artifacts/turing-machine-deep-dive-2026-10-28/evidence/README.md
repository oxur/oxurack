# Evidence and replay

The audit ran on macOS arm64 using Rust/Cargo 1.99.1. [provenance.json](provenance.json) records full source and upstream revisions and UTC capture time; the user-facing review date is 2026-10-28 in America/Chicago. [first-party-sha256.tsv](first-party-sha256.tsv) records the inspected Turing source, manifest, README, integration test, and workspace lockfile hashes.

## Receipts

| File | Operation and disposition |
| --- | --- |
| [01-default-tests.log](01-default-tests.log) | Default standalone tests: 112 pass, no failures/ignored tests |
| [02-all-feature-tests.log](02-all-feature-tests.log) | All features: 134 pass, no failures/ignored tests; zero doctests |
| [03a-probe-resolution-failed.log](03a-probe-resolution-failed.log) | Initial fresh offline temporary-crate resolution: exit 101, yanked spin dependency |
| [03b-behaviour-probe.log](03b-behaviour-probe.log) | Successful production-public-API/rack probe after retaining the repository's locked dependency solution |
| [04-rack-integration.log](04-rack-integration.log) | Public Turing rack integration: five pass, including fresh-process replay |
| [05-schematic-nets.txt](05-schematic-nets.txt) | Parsed part/net connections from pinned Eagle files |
| [06-midi-wrapper-probe.log](06-midi-wrapper-probe.log) | Unchanged production wrapper compiled against recording/failing sender; wrong-channel Note Off and lost cleanup retry reproduced |
| [07-clippy.log](07-clippy.log) | Scoped all-feature/all-target Clippy, `-D warnings`: exit 0 |
| [08-exhaustive-register.log](08-exhaustive-register.log) | Complete register-state comparisons; exact mismatch and clean-control counts asserted |
| [09-serde-contract-negative.log](09-serde-contract-negative.log) | Expected consumer compilation failure: four E0277 errors despite enabled serde |
| [10-evidence-replay.log](10-evidence-replay.log) | Fresh temporary copy of the preserved probe: three successful runs and the expected serde failure |
| [11-report-checks.log](11-report-checks.log) | Finding counts, relative links, source hashes, source line bounds, tutorial arithmetic, and clean source/tracked planning status |

The earlier `03-behaviour-probe.log` is retained as an identical copy of the original failed resolution receipt; it is not a successful probe. The authoritative success is `03b`.

## Repository-native commands

From the source root at the recorded baseline:

```bash
cargo test --locked --offline -p oxurack-mod-turingmachine
cargo test --locked --offline -p oxurack-mod-turingmachine --all-features
cargo test --locked --offline -p oxurack --test turing_machine
cargo clippy --locked --offline -p oxurack-mod-turingmachine --all-features --all-targets -- -D warnings
```

These commands did not open MIDI devices. Cargo reports a dependency future-compatibility notice for `block 0.1.6`; the recorded tests and Clippy still exit successfully. No full-workspace test, coverage, soak, physical MIDI, or cross-architecture run is claimed.

## Probe source

[probe/Cargo.toml](probe/Cargo.toml), its lockfile, and all four Rust entrypoints are preserved. The path dependency and the `#[path]` attribute in the MIDI harness name the audited local checkout. For a different checkout, adjust both to that source root before replay, and verify the source hashes/baseline. The probe is deliberately outside the production workspace.

To avoid leaving build products among evidence, copy the probe to a temporary directory. In the audited local checkout, this recipe uses the same source paths as the recorded run:

```bash
TM_AUDIT_REPLAY=$(mktemp -d)
cp -R .worktrees/planning/project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/evidence/probe/. "$TM_AUDIT_REPLAY/"
CARGO_TARGET_DIR="$PWD/target" cargo run --locked --offline --manifest-path "$TM_AUDIT_REPLAY/Cargo.toml" --bin oxurack-tm-audit-probe
CARGO_TARGET_DIR="$PWD/target" cargo run --locked --offline --manifest-path "$TM_AUDIT_REPLAY/Cargo.toml" --bin exhaustive
CARGO_TARGET_DIR="$PWD/target" cargo run --locked --offline --manifest-path "$TM_AUDIT_REPLAY/Cargo.toml" --bin midi_probe
CARGO_TARGET_DIR="$PWD/target" cargo check --locked --offline --manifest-path "$TM_AUDIT_REPLAY/Cargo.toml" --bin serde_probe
```

The last command must fail with missing Serialize/Deserialize implementations; it is a negative capability test. The MIDI harness's dead-code warning reflects wrapper methods unused by this narrow probe. It does not suppress or alter the production wrapper. Its sender substitution proves message selection and error-state transitions, not actual device delivery.

`main.rs` reports observed boundary behaviour, including caught panics. `exhaustive.rs` asserts exact counts over all register states. No existing test was changed to force a failure or improve a count.

## Reconstructing schematic evidence

[extract-nets.py](extract-nets.py) accepts the four Eagle source files in main-front, main-back, Pulses, Volts order, and emits the retained format:

```bash
python3 extract-nets.py \
  /path/to/TuringMachine/Hardware/TuringFront.sch \
  /path/to/TuringMachine/Hardware/TuringBack.sch \
  /path/to/Turing-Pulse-Expander/Hardware/pulses_rev2.sch \
  /path/to/Volts/Hardware/Turing_mini_expander.sch
```

Retrieve the public repositories and check out the exact revisions in the source review before generating this output. Visual review used bundled `pdftoppm` on the matching PDFs. The original public PDF/Eagle files remain upstream, with their original attribution/licensing; they were not incorporated into production source.

An initial sandboxed Git fetch failed at hostname resolution; an authorized network retry fetched the repositories. A first rendering attempt found no installed Python `fitz`; bundled Poppler successfully rendered the sheets. These were research-tool failures, not hardware or application test failures. They did not lead to source edits or skipped schematic inspection.

## Evidence boundaries

The hardware comparison is independently derived from schematics and mathematical relationships, but this is one reviewer's work. It is not a separate contributor's acceptance. The temporary MIDI sender is a controlled stand-in, not a claim of physical endpoint testing. The VCV implementation was read, not built or run. Fixed-seed repetition on this host is demonstrated; portable replay across architectures is not.
