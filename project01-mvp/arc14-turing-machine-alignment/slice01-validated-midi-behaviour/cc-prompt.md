# CC assignment — Arc14/01 validated MIDI behaviour

2026-10-29. Initial implementation pass; current assignment
`arc14-turing-machine-alignment/slice01-validated-midi-behaviour/cc-prompt.md`.
Two-Contributor Autonomous/Expedited Mode, framework3.0.1. Duncan authorized all
Arc14 on2026-10-29 and explicitly selected CC OpenAI/Codex gpt-6-luna/high,
CDC gpt-6.1-sol/high; no fallback. Requested settings are known; unreported backend
identity is unknown. CDC authored this design and reviews independently; CC owns
implementation/self-review/proposed evidence. No self-acceptance. Budget0/5.

R=/Users/oubiwann/lab/oxur/oxurack
S=R/.worktrees/codex-oxurack-module-behavior-installation
W=R/.worktrees/planning; P=W/project01-mvp
A=P/arc14-turing-machine-alignment
D=A/slice01-validated-midi-behaviour
K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills

Source: clean095494e54f6bb7b62e40563c8abb681f6515bce7, branch
codex/oxurack-module-behavior-installation. Main clean/protected cd3119c.
W starts at e248ad5 plus this authored/committed packet. Check actual commits and
all dirty paths. Unknown drift/ownership conflicts return to CDC without reset.
CDC transfers S mutation/index and the explicitly allowed W execution-note interval
to CC at dispatch; CDC will not mutate W or inspect mutable source while you own
it. Native checks must use stable final source. Return both ownerships explicitly.

## Outcome and exclusions

Implement TM-08–TM-14 and affected TM-18: validated quantization/ranges/note-zero,
finite probabilities, bounded register helpers, original-channel Note Off and
retry-safe cleanup, with real rack wiring/tests and runnable example/docs.
This is a source candidate on S, then independent CDC review; no main integration.
Do not change the probability law, RNG/draw order, length table, DAC/pulse/expander
meaning, reset/sample timing, patch format or future controls. Other audit IDs
remain assigned later. No generic verifier, new runtime or new investigation.
No merge/push/PR/deploy/notification/device endpoint or Arc07/05 work.

## Required reading before dependent edits

Read one file/section at a time in contiguous bounded chunks (about100 lines,
smaller for long lines); inspect each response and recover any omitted output
before dependent work. Full means full; hashes/headings/another context's read
are identity/navigation, not received text. Record actual extents/pins/recovery
and a source-cited contract readback in D/ledger.md before editing S. No required
data queries are assigned. Existing intake failures remain historical, not repaired
by this new record. Missing normative inputs hold affected work; no new approval
is needed once this manifest and preflight are coherent.

| Order | Exact input | Required scope / purpose |
| --- | --- | --- |
|1| W/AGENTS.md; this prompt; D/slice-plan.md; D/ledger.md | Required-full; exact current authorization, nine criteria and source/ownership |
|2| A/arc-plan.md and A/ledger.md; P/cdc-directive15.md | Required-full; whole-arc controls/exclusions, all18/6 denominator and actual handoff. Arc-plan's active Two-Contributor override supersedes old workflow/pause text |
|3| P/project-plan.md | Required-section: Active execution authorization, Current direction through Working rules (stop at next Version History); current baseline/roadmap/quality |
|4| P/artifacts/turing-machine-deep-dive-2026-10-28/03-rust-audit.md | Required-section: TM-08 through TM-14 (stop before TM-15), TM-18, and Coherence and intentionally retained behaviour. Binding current defects/boundaries, no hardware repair now |
|5| Same audit directory/04-alignment-recommendations.md | Required-section: Retain the engineering that is already doing useful work; First, fix independently established API bugs (stop before Next). Other model/VCV prose reference-only this slice |
|6| K/collaboration-framework/SKILL.md; K/rust-guidelines/SKILL.md; K/engineering-methods/guides/07-implementation-prompt-authoring.md | Required-full; framework3.0.1/Rust2.0.0 and complete intake/execution duty |
|7| K/project-management/guides/README.md; K/work-verification/SKILL.md; K/testing/SKILL.md | Required-full; current layout/return/verification routing. Load PM02 iteration filenames and PM04 slice closing, WV03 row closure and testing03 validation-gates before return |
|8| K/rust-guidelines/guides/03-error-handling.md EH-01/EH-03/EH-04;05-type-design.md TD-02/TD-03/TD-07;02-api-design.md API-02/API-04;14-cli-tools/04-output-and-ux.md CLI-27 | Required-section: complete patterns/examples/rationale; typed errors, valid state, borrowed sender data and diagnostics |
|9| S/crates/oxurack-mod-turingmachine/src/quantizer.rs,write_knob.rs,shift_register.rs,midi_io.rs,error.rs,outputs.rs,lib.rs; crate Cargo.toml and README.md | Required-full; actual public boundaries/tests/feature/docs. These are existing files, not shorthand for unrelated sources |
|10| S/crates/oxurack-mod-turingmachine/src/engine.rs | Required-section: complete production before cfg(test), test imports plus all existing parameter/getter/range/probability tests. Other clock/random/format tests reference-only unless changed |
|11| S/crates/oxurack-mod-turingmachine/src/rack.rs | Required-section: complete production before cfg(test), test helper definitions DeepObservation/deep_observation/app_with_tm/registered_set/registered_get and existing invalid-parameter/candidate/getter/continuation tests used or changed. Read called definitions as needed |
|12| S/crates/oxurack/tests/turing_machine.rs | Required-full; reusable actual facade/phase/fresh-process infrastructure. Both real example fixtures turing-machine-midi.ron and turing-machine-lfo.ron required-full; facade parameter/set_parameter/snapshot/save and MIDI sink read_midi_data/consume paths required-section before integration tests |
|13| Old Slice02 prompts/reviews, primary hardware/VCV internals, future note/editor designs | Reference-only. Prior acceptance is at its own revision/date; no future probe or feature is assigned |

Readback must explain why nearest-scale then clamp is wrong, how a complete
candidate avoids invalid intermediate states, which active note survives each
send failure, and how old valid APIs remain usable without permitting NaN or
out-of-bounds shifts. Map each to real production paths and expected observations.

## Applied guidance and resolved API policy

EH-01/04 MUST: add a public named non_exhaustive ValidationError, independent of
midi-io, with InvalidRange, NoPlayableNote, NonFiniteProbability and InvalidTap
variants carrying useful bounds/field context. Keep existing MIDI Error and its
source. EH-03/TD-02/03 SHOULD: private quantizer state is always a validated full
scale/root/inclusive-range candidate. No caller-controlled panic or invalid shift.
TD-07 SHOULD: error additions are extensible. API-02/04 SHOULD: send borrowed
bytes via a production sender boundary, not a duplicate message generator.
CLI-27 MUST: example data stdout, explanatory diagnostics stderr. Existing
RangeInclusive signatures intentionally remain exact/inclusive for compatibility.

Binding compatibility policy for01: retain every existing public signature and
valid finite call semantics. Add checked variants; update adapter/examples to use
them. Legacy invalid setters are documented no-ops, preserving prior state; legacy
WriteKnob::new(nonfinite) uses documented default0.5. All checked methods return
ValidationError for NaN/+infinity/-infinity, without mutation. Finite probability
clamping and root0..11 clamping remain. Do not add deprecation warnings that force
unrelated caller churn. Public Scale::quantize(raw>127,root) normalizes raw to127
then searches MIDI0..127. Note zero is valid; velocity remains1..127. This agrees
with MIDI Association's separate seven-bit key/velocity fields:
https://midi.org/summary-of-midi-1-0-messages .

## File/symbol recipe (recommended shapes; sketches uncompiled)

1. error.rs/lib.rs: compile the validation error unconditionally and export it;
   keep existing MIDI Error cfg-gated and preserve its Display/source/From tests.
   thiserror2 already exists; no new dependency. Ensure pure builds have no unused
   cfg import. Exact private helper organization is local discretion.
2. quantizer.rs: add try_set_range, try_set_scale, try_set_root and an atomic
   try_configure(scale:Scale,root:u8,range:RangeInclusive<u8>)->Result<(),ValidationError>.
   Validate start<=end<=127 and at least one scale member at effective root; commit
   only afterward. New constructor variant may reuse this validator. Existing new
   is valid at default36..84. Existing setters delegate with documented invalid
   no-op. note_from_dac retains integer interpolation `(dac*span+127)/255` but
   selects nearest only among valid in-range scale notes (lower on ties); no Vec
   allocation per tick, no final clamp/max1. Scale::quantize clamps raw first.
3. engine.rs: expose checked counterparts for all main/secondary quantizer setters,
   write/modulation, and atomic try_set_quantization(scale,root,range). Delegate
   compatibility methods to the checked operations/no-op policy. Do not change
   tick/resolve/random draws, length or timing. Invalid updates consume no RNG,
   register step, counter or MIDI. Secondary quantizer keeps its existing default
   range; validate its resulting scale/root as well.
4. write_knob.rs: add try_new/try_set_probability/try_modulate guarding is_finite
   before arithmetic/state mutation. Existing finite clamping stays; invalid old
   setters no-op, invalid old constructor default0.5. resolve semantics/draws stay.
5. shift_register.rs: add try_feedback_bit/try_dac_byte/try_pulse_bit accepting the
   existing NonZeroUsize and rejecting values>16 before shift arithmetic. Existing
   valid methods keep their results; invalid legacy reads return false/0 as
   explicitly documented compatibility fallbacks. Tests cover17,24,usize::MAX,
   all valid1..16. Correct misleading IC-count prose; fixed DAC/newest pulse belong02.
6. rack.rs: reuse checked standalone validation for the complete candidate before
   entity/state mutation. Effective main root is explicit root when root_changed,
   otherwise scale.root when scale_changed, otherwise current/default root;
   preserve existing precedence when both are saved. Validate main scale/root/
   note-range jointly, not through sequential setters that can fail midway.
   apply_candidate first performs the validated atomic quantization update, then
   infallible already validated fields; propagate/map a typed invalid-parameter
   error before any partial state update. Spawn rejects before entities/ports.
   Invalid live edits preserve getter/snapshot/pending/RNG continuation. Non-finite
   sampled CV holds the preceding finite modulation while still handling edges;
   it cannot poison state. No sample/publication/priority policy change.
7. midi_io.rs: use a public MidiSender trait with borrowed &[u8] and the existing
   midir::SendError result. Implement it for MidiOutputConnection. Make
   MidiTuringMachine<S:MidiSender=MidiOutputConnection> retain existing new(engine,
   sender,channel) inference. Custom Debug must not require S:Debug. Store
   last_note:Option<(u8,u8)> = original(channel,note). Shared release helper reads
   that pair, sends0x80|old_channel, and clears only after success. tick advances
   engine once as today, releases old note, then starts/tracks any new Note On
   only after successful send; CC failure retains the newly active note. If old
   release fails, return before new On/CC and retain old pair. If new On fails,
   old note stays released and no new pair is recorded. set_channel affects future
   messages, never rewrites active identity. all_notes_off uses the same helper.
   Do not rewrite the separate rack MIDI sink without a concrete reproduced need.
8. Tests/docs/example: update only existing tests that encode the reproduced
   note-zero bug, preserving the old expectation/provenance in return notes. Add
   discriminating public checked/legacy tests. Add a real standalone crate example
   `examples/validated-midi.rs`, gated required-features=["midi-io"] in its manifest:
   recording/failing sender uses the production generic wrapper, valid checked
   setup, finite nonempty ticks and terminal cleanup, prints actual bytes; no MIDI
   port enumeration/connection. README replaces commented-out inert example with
   this runnable command and actual device-wrapper construction snippet. Explain
   checked errors, legacy fallback, note0 versus velocity0, channel/retry lifetime,
   and that inherited core/expander fidelity is repaired in later Arc14 slices.
   Keep useful quickstart/live teaching. Correct factual IC and StepOutputs
   velocity/silence wording now; do not claim unfinished hardware/serde repairs.

## Falsifiable real checks

- C-major root0/range61..64: DAC0=>62; valid upper boundary with out-of-scale end
  returns an in-scale interior note, not clamped end. Assert all256 DAC outputs
  belong to both range and scale; tie preference lower. Range61..61 under C-major
  rejects with NoPlayableNote; chromatic61..61 succeeds. Reversed72..60 and
  200..255 reject. Raw Scale::quantize255 returns<=127 in scale. Valid0..0 gives0
  for all DACs, while all velocities stay1..127. Checked and legacy invalid
  updates preserve full configuration and subsequent seeded trace.
- Exercise constructor, knob setters/modulation and engine setters/modulation
  with NaN and both infinities, plus finite outliers preserving historical clamp.
  No rejected update changes state or advances RNG. Check rack parameter errors
  and finite recovery after a non-finite held-CV sample through its actual input.
- Public oversized taps17/24/MAX never panic and checked errors identify the bound;
  legacy fallbacks are exact. Valid1..16 compare against integer shifts at fixed
  words, retaining current moving-DAC semantics until02.
- Production MidiTuringMachine<RecordingSender>: seed42/write1 first note is65,
  channel0 On [0x90,65,26], then channel1 and cleanup must emit [0x80,65,0]. Also
  test channel change then next tick. Fail that Off once: retry sends it and then
  a second cleanup sends nothing. Fail a new Note On: no phantom active state.
  Fail CC after successful On: cleanup still releases it. These exact cases must
  use actual wrapper methods and the same sender; no endpoint witness is implied.
- Extend public facade test in crates/oxurack/tests/turing_machine.rs using real
  Clock/TM/MidiOut modules and existing MIDI fixture. Test accepted note0 reaches
  actual Note On bytes with nonzero velocity, default/no-graph. Use fast Clock
  configuration as existing tests do; drain each actual sample and retain full
  nonempty traces. Narrow chromatic range61..61, reject C-major scale/root change
  that empties it: getter/snapshot/observation/sample/pending and full continuing
  MIDI agree with an untouched identical control. Test valid combined spawn parameters with an explicit root overriding the
  embedded scale root, and an empty candidate with no orphan entities. Also start
  a chromatic61..61 live rack at root0 and set a C-major Scale value with root1:
  this complete update is valid (61 is its root), although applying the new scale
  alone under old root0 would be invalid. Assert the actual scale/root getters
  and continuing note61; this rejects sequential compatibility-setter no-ops. Save/reload accepted config via actual
  facade; independent fresh config reference and replay produce equal complete
  nonempty MIDI; stop/unload cleanup remains correct. Reuse existing helpers;
  no public test controls, permanent verifier or hardware test campaign.

## Required final-state gates in S

Run all, report exact nonzero populations/exits/failures; no suppression/waiver:

```bash
cargo test --locked -p oxurack-mod-turingmachine
cargo test --locked -p oxurack-mod-turingmachine --features rack
cargo test --locked -p oxurack-mod-turingmachine --features midi-io
cargo test --locked -p oxurack-mod-turingmachine --all-features --all-targets
cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi
cargo test --locked -p oxurack-core --all-features
cargo test --locked -p oxurack-graph
cargo test --locked -p oxurack --all-targets
cargo test --locked -p oxurack --all-targets --no-default-features
cargo build --locked -p oxurack --examples
cargo build --locked -p oxurack --examples --no-default-features
make lint
cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps
make test
git diff --check
```

Restricted make test may show RT146/4CoreMIDI/3ignored; preserve it and run the
already authorized unchanged host-access retry (RT150/0/3). Existing block0.1.6
future notice and no-default unused-mut stay visible. Inspect pure default
`cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features`:
no Bevy/core/midir dependency. Fresh existing finite example MIDI2000 and LFO10000
must retain13/70 rows and SHA25698e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b /
988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c. A discrepancy
requires actual explanation/review, not silently updating expected historical bytes.

## Exact permitted changes and return

Source allowlist: crates/oxurack-mod-turingmachine/src/{error,lib,quantizer,engine,
write_knob,shift_register,midi_io,rack,outputs}.rs; its README.md; its Cargo.toml
(example target only); new examples/validated-midi.rs; and
crates/oxurack/tests/turing_machine.rs. No other source, Cargo.lock/dependency,
fixture, issued prompt, historical artifact or audit original changes. If a
necessary consumer cannot be wired inside this scope, give CDC exact evidence
before broadening it. This is not authority for a general API/architecture audit.

W writes only D/ledger.md, D/closing-report.md, D/slice-plan.md execution notes;
necessary supporting evidence only D/artifacts/ with concrete need. Preserve all
old evidence and this issued prompt. Commit S and W separately using exact paths
and git commit --only -- <actual named paths>; stage new paths individually.
Return prompt SHA/source/planning commits, actual changed paths, intake/readback,
per-row proposed evidence, all commands/failures/retries, scope/self-review,
artifact inventory and bubble-up. Explicitly return source/planning ownership to
CDC and leave V rows open for independent review. No next-slice prompt/acceptance.
