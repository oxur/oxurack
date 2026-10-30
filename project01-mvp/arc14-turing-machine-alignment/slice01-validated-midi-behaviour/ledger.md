# Validated MIDI behaviour — acceptance ledger

Opened2026-10-29 before implementation with nine open rows. Current review01:
four done/five open at382827d; correction01 issued,0/5 executed. Authority: Arc14 plan,
all18-ID arc ledger, directive15 as acknowledged by CDC and current cc-prompt.md.
CC results are attested/proposed; CDC independently verifies. Initial pass,0/5
corrections executed. No arc finding is closed merely by opening this slice.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V-01 | Quantizer returns only nearest valid scale/range intersection notes and rejects empty candidates atomically | C-major61..64 and60..61 bounds, lower ties, all256 DACs; empty intersection and root/scale/range joint edits | correctness-grade | TM-08 | open | — | Shared standalone/rack validation; no clamp back out of scale |
| V-02 | MIDI note/range boundaries are checked and note zero works through the actual rack sink | Reversed/>127/raw255/zero-only and velocity boundaries; facade-to-MIDI bytes | correctness-grade | TM-09/10 | done | CDC review01 at382827d, cdc-verification.md | Invalid legacy setters preserve old state; checked methods explain rejection |
| V-03 | Every public probability entrypoint prevents non-finite state without changing valid finite semantics | NaN and both infinities at constructor/setter/modulation/engine/rack; exact prior-state and seeded continuation | correctness-grade | TM-13 | open | — | Legacy finite clamping and current random law stay |
| V-04 | Public register taps cannot perform out-of-bounds shifts | Checked17/24/usizeMAX errors, legacy fallback and all valid1..16 tap values | correctness-grade | TM-14 | done | CDC review01 at382827d, cdc-verification.md | Fixed DAC semantics belong02; this row only bounds existing helpers |
| V-05 | Direct MIDI notes are released on their original channel after channel changes | Production generic wrapper recording bytes after tick/channel/cleanup and next tick | correctness-grade | TM-11 | done | CDC review01 at382827d, cdc-verification.md | Active(channel,note); selected channel applies to new messages |
| V-06 | Failed direct-wrapper sends retain exactly the cleanup state that remains active | Failed Note Off then successful retry; failed Note On and CC-after-Note-On cases | correctness-grade | TM-12 | done | CDC review01 at382827d, cdc-verification.md | Existing engine advancement on send failure is explicit |
| V-07 | Validated configuration composes with actual rack edits, observation, save and ongoing/reloaded MIDI | Core/facade default/no-graph paths; joint spawn, no orphan/rejected-edit preservation, nonempty continuation/fresh replay and stop/unload cleanup | correctness-grade | Arc14/01 integration; TM-08–14 | open | — | Same owner, no tick to acknowledge edits; save is configuration, not checkpoint |
| V-08 | Current documentation teaches checked APIs and the real production-wrapper example runs | Build/run shipped recording-sender example; exact nonempty Note On/Off/cleanup, current docs/API attribution review | polish | TM-18 affected | open | — | No endpoint; remaining hardware-model explanations owned02/03/04 |
| V-09 | Candidate meets native gates and preserves scope/history/feature boundaries | Full prompt matrix, source/diff review, pure dependency tree, explicit scoped commits and complete row/bubble-up report | serious | Framework; arc quality contract | open | — | Preserve restricted RT failures and authorized unchanged host retry |

## CDC pre-fix reproduction —2026-10-29

Stable source095494e; temporary copies of the existing audit probe, not new probe
infrastructure. Required original audit prose706lines and named source definitions
were read.14 source/test hashes match audit manifest; initial15/15 assertion failed
because Cargo.lock differs. Git diff proves only the accepted facade ron dependency
edge differs; Turing dependency versions/source remain unchanged. No audit input or
production file was modified. The failed identity assumption remains disclosed.

Temporary replay home:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre01-wvefavry/`.
Copied existing evidence/probe there, replacing only absolute source-root paths
with S, retaining its lock; CARGO_TARGET_DIR=S/target. Both
`cargo run --locked --offline --manifest-path <copy>/probe/Cargo.toml --bin oxurack-tm-audit-probe`
and the same command `--bin midi_probe` exited0. The latter compiles the unchanged
production wrapper against the existing audit recording/failing sender.

Observed TM-08:C-major61..64/DAC0 returns61, expected62. TM-09:72..60 panics,
200..255 returns200, Scale chromatic quantize255 returns255. TM-10:0..0 returns1.
TM-13:engine NaN setter/output both remain NaN. TM-14:feedback17 and DAC24 panic.
TM-11:actual messages [144,65,26] then [129,65,0], wrong release channel1.
TM-12:cleanup failure then successful retry leaves only initial [144,65,26].
These are reproduced defects, not repair acceptance; other hardware probes in
that existing program remain future-slice evidence and do not authorize changes.

## CC execution notes

CC records actual bounded pre-edit reads/source identity/contract readback here,
then commands/exits/failures, exact per-row proposed proof and source/planning
commits. No result is prefilled. Record any conditional read not applicable and
why; no retrospective/backdated intake claim. Current source pin must be checked.

### CC intake and contract readback — 2026-10-29

**Preflight and ownership.** Read the immutable `cc-prompt.md` first; its SHA256
is `3fed813788f17fffcfaec91eb6c873b69ef5368532df0f26e905980006045582`.
Before dependent execution, rechecked S at `095494e54f6bb7b62e40563c8abb681f6515bce7`,
branch `codex/oxurack-module-behavior-installation`, clean; W at
`5698752d4877dd5eead612abfa8a9529d60b603f`, branch `planning`, with only the
pre-existing untracked protected audit directory. Read W/AGENTS.md's active
Arc14 override and this slice's current records, then acknowledged the assignment
and sole-writer boundaries directly to CDC. Main remains protected at
`cd3119ca7ca3884d4a6705904cb1dc42f9d87bad`. Prompt inputs `03-rust-audit.md`
and `04-alignment-recommendations.md` are untracked read-only witnesses with
SHA256 `ca9a05596c4286151939de71ea1ae15894888f7e0f1329cdc6e618a03ea118eb`
and `e572b0dea1d7e9469777855370872b19761e1b283b2eee1f6c453c3d09518a02`.
No required-data query is assigned. The initial checksum command used a W-relative
path from S and failed with “No such file or directory”; it was rerun with absolute
paths and produced the prompt/audit identities above. No input was changed.

**Loaded text extents.** Required-full: W/AGENTS.md (complete, including active
Arc14 authorization and current assignment receipt); `cc-prompt.md` (complete);
slice `slice-plan.md` (lines 1–100) and `ledger.md` (lines 1–50); Arc14
`arc-plan.md` (lines 1–326) and `ledger.md` (lines 1–56); `cdc-directive15.md`
(lines 1–71); framework `collaboration-framework/SKILL.md` (lines 1–574),
`rust-guidelines/SKILL.md` (lines 1–611), implementation-prompt-authoring guide
(lines 1–524), project-management README (lines 1–232), work-verification and
testing entry skills (all 51 and 35 lines respectively); EH guide (lines 1–167,
EH-01/03/04), TD guide (lines 43–297, including TD-02/03/07), API guide (lines
33–115, including API-02/04), CLI output guide (lines 632–728, CLI-27);
Turing crate `quantizer.rs` (lines 1–900), `write_knob.rs` (1–109),
`shift_register.rs` (1–242), `midi_io.rs` (1–172), `error.rs` (1–93),
`outputs.rs` (1–44), `lib.rs` (1–28), crate Cargo.toml (1–25), README (1–309).
Required-section: project-plan.md v3.55 active authorization and current direction
through Working rules (lines 13–159, stopping before Version History); audit
TM-08–TM-14 and TM-18 plus coherence/intentionally retained behavior (lines
99–156 and 183–207); alignment recommendations “Retain the engineering…” and
“First, fix independently…” (lines 22–39 and 72–79); engine production plus tests
imports and getter/setter/range/probability cases (lines 1–303, 304–330, 488–542,
662–826); rack production (lines 1–1243), test helper definitions and existing
candidate/invalid/getter/continuation tests (lines 1244–1664 and 1778–2500);
public `tests/turing_machine.rs` (lines 1–641); facade `persistence.rs` parameter,
snapshot and save APIs (lines 45–150 and 300–330); MIDI-out `read_midi_data` and
`consume_midi_outputs` (lines 690–900), including its ordinary active-note path.
Required-full fixtures: `examples/patches/turing-machine-midi.ron`,
`examples/patches/turing-machine-lfo.ron`, and `tests/fixtures/turing-machine.ron`.
Conditional reads: none. The combined `rg` response locating facade and sink
symbols was truncated; the relevant definitions were recovered in the complete
bounded ranges listed above. No other clipped required text remains.

**Contract readback.** This slice repairs only TM-08–TM-14 and affected TM-18.
For quantization, quantizing globally and then clamping is wrong because the
clamped endpoint can leave the selected scale even when a nearer valid pitch
exists inside the range (TM-08: C major/root 0/range 61–64/DAC 0 must yield 62).
The quantizer therefore validates a complete scale/root/inclusive-range candidate
and searches only its scale/range intersection; it rejects an empty intersection
before replacing state. Raw `Scale::quantize(255, root)` normalizes to 127 before
the bounded MIDI search. Note 0 remains a valid key and velocity remains 1–127.

Rack setters and spawn must form and validate the entire effective candidate
before touching entities or engine state. Main-root precedence is explicit root
when supplied, else the embedded scale root when scale changes, else current root;
then scale/root/range commit together. This prevents a valid combined update from
failing due to an invalid intermediate old-root/new-scale state, while invalid
live updates preserve getters, observations, pending snapshots, RNG continuation
and MIDI output. Non-finite sampled CV holds the prior finite modulation while
edge processing continues. Probability checked constructors/setters/modulation
reject NaN and infinities before arithmetic or mutation; legacy signatures stay
usable, preserve valid finite clamping and make invalid setter calls no-ops, with
legacy non-finite `WriteKnob::new` falling back to 0.5. Checked errors are public,
typed, `#[non_exhaustive]`, and compile without `midi-io`; existing MIDI `Error`
remains feature-gated with its source chain.

Tap lengths remain `NonZeroUsize` for source compatibility, but checked readers
reject values above 16 before shift arithmetic; legacy invalid reads return the
specified false/zero fallback. Valid taps 1–16 preserve current semantics and
DAC/pulse meaning is not altered. The standalone MIDI wrapper becomes generic
over a borrowed-message sender with a default `MidiOutputConnection`, preserving
existing constructor inference. It tracks `(original_channel, note)`: a failed
old Note Off retains that pair and stops the tick before new messages; after a
successful release, a failed new Note On records no new note; after a successful
Note On, a later CC failure retains that new note for cleanup. Channel changes
affect future messages only. The shipped example uses this production wrapper
with an in-process recording/failing sender and separates data stdout from
diagnostic stderr; it does not enumerate or open a device.

Tests must use the actual standalone, wrapper, rack and facade-to-MIDI paths.
They must discriminate the old failures with exact zero/range/tie/invalid
boundary cases, non-finite no-mutation and seeded continuation, all valid/invalid
tap lengths, failing sender retries and actual Note On bytes for key zero, plus
joint spawn/live update atomicity, save/reload and full nonempty replay traces.
Preserve RNG draw order, probability law, length table, reset/sample behavior,
DAC/pulse semantics, held output policy, and unrelated rack sink behavior.
Run every native/feature/host gate named by the prompt, retain the restricted
CoreMIDI make-test failure and its already-authorized unchanged host retry, and
report fresh historical example hashes without rewriting their expected values.
All nine V rows stay open for CDC; all Arc14 findings and composition rows remain
open. No endpoint, next slice, integration, publish, or self-acceptance is implied.

### CC final execution record — 2026-10-30

Source candidate `382827d` (`fix(turing-machine): validate MIDI behavior
atomically`) is committed on S. The commit contains only the 13 allowlisted
source paths, including the new `examples/validated-midi.rs`; the initial
non-escalated `git add` was denied while creating the shared worktree index lock,
then the authorized exact-path add/commit succeeded with a narrowly escalated
command. No failed add changed source or staged files.

**Final-source native receipts.** Commands below ran after the last source edit.
All completed with exit 0 except the restricted `make test` described separately.

| Command | Result |
| --- | --- |
| `cargo test --locked -p oxurack-mod-turingmachine` | 119 passed, 0 failed |
| `cargo test --locked -p oxurack-mod-turingmachine --features rack` | 139 passed, 0 failed |
| `cargo test --locked -p oxurack-mod-turingmachine --features midi-io` | 128 passed, 0 failed |
| `cargo test --locked -p oxurack-mod-turingmachine --all-features --all-targets` | 148 passed, 0 failed |
| `cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi` | 0; recording wrapper emitted 18 messages (9 On/9 Off including cleanup) |
| `cargo test --locked -p oxurack-core --all-features` | 452 unit + 5 integration + 9 seeded + 2 doctests = 468 passed, 0 failed |
| `cargo test --locked -p oxurack-graph` | 68 unit + 1 integration = 69 passed, 0 failed |
| `cargo test --locked -p oxurack --all-targets` | 240 passed, 0 failed; all example targets built/tested |
| `cargo test --locked -p oxurack --all-targets --no-default-features` | 238 passed, 0 failed; all example targets built/tested |
| `cargo build --locked -p oxurack --examples` | passed |
| `cargo build --locked -p oxurack --examples --no-default-features` | passed |
| `make lint` | passed (Clippy and formatting) |
| `cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings` | passed |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps` | passed |
| `cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features` | passed; default graph contains rand/thiserror and proc-macro dependencies only, no Bevy/core/midir |
| `git diff --check` | passed |

The all-feature core aggregate is 468 (452+5+9+2). Existing `block 0.1.6`
future-incompatibility notices appeared in Cargo commands. The no-default facade
test retains the existing `unused_mut` warning in `crates/oxurack/src/cables.rs`.
These warnings were not suppressed.

**Preserved failed and recovered gates.** The first `make lint` exposed a
collapsible-if warning in the new wrapper; the code was corrected. A subsequent
`make lint` produced no output/progress for about three minutes; process
inspection was denied (`ps: Operation not permitted`, `pgrep: Cannot get process
list`), so it was interrupted with Ctrl-C and recorded as incomplete. Explicit
strict Clippy then exposed four reversed-range lint warnings; the assertions
were rewritten with `RangeInclusive::new` preserving the invalid public input.
It next exposed test type complexity, fixed with a local `MidiTrace` alias.
Strict Clippy and the final `make lint` then passed. No lint suppression or
assertion weakening was used.

The restricted `make test` failed only in `oxurack-rt` CoreMIDI initialization:
146 passed, 4 failed, 3 ignored; the failing tests were
`test_open_nonexistent_port_returns_error`, `test_list_input_ports`,
`test_open_input_nonexistent_returns_error`, and `test_list_output_ports`, each
reporting that MIDI support could not be initialized. Under the prompt's
explicit authorization the exact unchanged `make test` command was retried with
host access and passed: `oxurack-rt` 150 passed, 0 failed, 3 ignored; the full
workspace and doctests were green. No command arguments or source changed for
that retry.

**Compatibility and proposed evidence by open row.** Fresh commands
`cargo run --locked -p oxurack --example turing-machine-midi -- --patch
crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000` and the
same command using `turing-machine-lfo.ron --samples 10000` emitted respectively
13 and 70 rows. SHA-256 matched the pinned original values exactly:
`98e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b` and
`988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c`. The pure
default tree also showed no forbidden feature dependency.

| Row | CC proposed evidence (CDC disposition pending) |
| --- | --- |
| V-01 | Standalone checked quantizer/range tests cover C-major 61..64 DAC 0→62, ties, all 256 inputs, zero, velocity and atomic empty candidates; rack candidate tests cover joint root/scale/range updates. |
| V-02 | Checked/reversed/>127/raw255/zero-only and legacy setter tests; facade test observes actual note-zero MIDI bytes. |
| V-03 | Constructor/setter/modulation/engine/rack NaN and infinities preserve valid state, with seeded continuation comparisons. |
| V-04 | Checked 17/24/`usize::MAX` errors and legacy fallback; valid tap lengths 1..16. |
| V-05 | Production generic sender tests observe original-channel Note Off following channel change and cleanup. |
| V-06 | Recording/failing sender cases retain failed Note Off for retry, avoid phantom failed Note On, and preserve successful On after CC failure. |
| V-07 | Public facade-to-real-MIDI save/replay/unload tests verify atomic invalid edits, nonempty exact replay, cleanup, and same-seed continuation. |
| V-08 | Shipped recording-sender example runs through production wrapper; README and API docs updated; no endpoint opened. |
| V-09 | Complete prompt matrix and compatibility hashes above; exact-path source commit `382827d` and planning evidence commit `be098526d16d95178c9a28dcea88372ae6bdaa83`; source diff check clean. Independent CDC review remains pending. |

These are CC attestations only. V-01 through V-09 remain **open** for independent
CDC review; initial correction count remains 0/5. The Arc14 assignment and all
unrelated audit/history artifacts remain open and unchanged.

### CDC review01 —2026-10-30

Four rows V-02/04/05/06 independently done at382827d; five remain open, as detailed
in cdc-verification.md. Current assignment cc-prompt-iteration01.md, first correction
issued/0of5 executed. Initial native matrix and unchanged host retry independently
reproduced:1086pass/0fail/3ignored; restricted146/4CoreMIDI/3 preserved. Green gates
do not replace missing assigned oracles/docs/closeout. No new runtime fix identified.

CDC initially asked for a blanket02 compatibility decision, then reread the actual
e248ad5 arc authority: one corrected version, rejection or explicit migration and
legacy source/lock/trace retention are already authorized. The overbroad question
was withdrawn, parent concurred and informed Duncan; no new Operator answer or
elapsed-time approval is claimed. Exact CDC choices will be recorded before02.
01 continued throughout; this is not a waiting gate or a change to its scope.
