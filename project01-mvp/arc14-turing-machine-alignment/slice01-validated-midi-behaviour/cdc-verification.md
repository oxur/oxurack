# CDC independent verification — Arc14/01

## Current verdict — accepted, review02, 2026-10-30

CDC `/root/cdc_slice02`, requested OpenAI/Codex gpt-6.1-sol/high, independently
reviewed correction01 CC `/root/cdc_slice02/arc14_slice01_correction01_cc`,
requested gpt-6-luna/high. Actual unreported backend identities remain unknown.
Authority: e248ad5, whole-Arc14 Two-Contributor Autonomous Mode/framework3.0.1.
Candidate **1210b64870ff2b314fee7b41b8c41ede568d8804**, parent382827d;
CC planning **e1a9883e54a010b28f2deffc6b0850a744096e5a**. The first announced
c361bb3 receipt was superseded by CC's placeholder-removal amendment before
CDC's first W mutation. CC then explicitly returned S/W ownership. CDC made no
product repair. All nine V rows are done; Slice01 is accepted with1/5 corrections
executed. This accepts TM-08–14 and the assigned TM-18 contribution, not Arc14.

Immutable initial prompt243lines SHA256
3fed813788f17fffcfaec91eb6c873b69ef5368532df0f26e905980006045582;
correction01 prompt179lines SHA256
ddc40dc16709f44a001119bf694bb466743723b94069ef266e8874b89d3a05f5.
Both identities were independently rechecked. Review01 below stays historical.

### Actual inspection and retention

Read the complete eight-file382827d→1210b64 diff in bounded, unclipped responses,
plus current facade helpers/configuration/child branch at620–820 and the changed
canonical records. All seven changed production sections, before cfg(test),
compare exactly after removing only rustdoc and blank lines. The eighth file is
an integration-test file. No dependencies, fixtures, runtime body, API signature,
RNG law, length, DAC, pulse or reset meaning changed. Thus V-02/04/05/06 retain
independent review01 evidence at382827d/2026-10-30, with the unchanged body/input/
dependency rationale established; they are not relabelled as newly authored proof.
All mandatory native gates were nevertheless freshly executed below.

The Quantizer test actually calls its own search for all256 DACs in60..61 and
for the62..64/DAC128 lower tie. Held-CV tests use fresh apps for NaN/+Inf/−Inf,
normalize only the named intentionally different input, preserve every other
DeepObservation field and recover with finite−.25 and exactly a second rise.
The saved reference is independently built from the original fixture plus literal
intended settings, never from saved/live state. Complete nonempty sample+MIDI
traces and exact terminal cleanup compare against it, including two fresh child
processes. Each child checks saved getters, selects exactly one test and emits
bounded trace markers. Existing original fresh-process and rejected-edit/Scope/
continuation comparisons remain; the continuing MIDI window explicitly is nonempty.
Rustdoc now states actual validation/default/fallback and velocity semantics;
remaining hardware claims intentionally belong02/03/04, not this repair.

### Fresh independent commands and results

All ran from stable clean S at1210b64 on2026-10-30. Temporary full logs/argv/results:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc01-20261030-bowv9k0a/`.
One-off orchestration is under/tmp, not a shipped verifier or durable artifact.

| Command | Result |
| --- | --- |
| `cargo test --locked -p oxurack-mod-turingmachine` |0;120pass/0fail/0ignored;0doctests|
| same `--features rack` |0;140/0/0|
| same `--features midi-io` |0;129/0/0|
| same `--all-features --all-targets` |0;149/0/0;example0tests|
| `cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi` |0;18actual messages,9On/9Off, final80 40 00|
| `cargo test --locked -p oxurack-core --all-features` |0;452+5+9+2=468pass|
| `cargo test --locked -p oxurack-graph` |0;68+1=69pass|
| `cargo test --locked -p oxurack --all-targets` |0;240pass, including7TM and50rack-live tests|
| same `--no-default-features` |0;238pass|
| `cargo build --locked -p oxurack --examples` and same `--no-default-features` |both0|
| `make lint` |0;Clippy and format|
| `cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings` |0|
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps` |0|
| `make test`, restricted |2;RT146pass/4CoreMIDI initialization failures/3ignored|
| exact unchanged `make test`, authorized host-access retry |0;36suite summaries,1087pass/0fail/3ignored;RT150/0/3|
| `cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features` |0;onlyrand/thiserror/transitives;noBevy/core/midir|
| `git diff --check` |0|

Explicit focused runs each selected/passed1 test: pure Quantizer
`quantizer::tests::quantizer_search_uses_upper_bound_and_prefers_lower_on_its_own_tie`;
rack-feature `rack::tests::non_finite_held_cv_preserves_prior_modulation_and_still_handles_clock_edge`;
facade `--test turing_machine` cases
`facade_note_zero_atomic_configuration_save_replay_and_cleanup` and
`facade_invalid_candidate_preserves_control_and_embedded_root_applies_atomically`.
Each used cargo test --locked for its actual package, the exact test name and
`-- --exact`; the save/child case also used --nocapture. Full argv and real1-test
populations are in focused-results.json. No zero-test selection was counted.

Fresh binary replays after both example builds:
`./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000`:
0,13rows,SHA25698e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b.
Same binary with turing-machine-lfo.ron/10000:0,70rows,
SHA256988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c.
Existing block0.1.6 notice and no-default unused_mut remain visible. Restricted
failures are the same four port-list/nonexistent-port MidiInit cases. Host retry
changed neither source nor arguments and opened no musical endpoint. No failed
CDC final-candidate gate beyond that restricted-host result was observed.

### Final row walk

| Row | Disposition / actual evidence |
| --- | --- |
|V-01|done1210b64; distinct lower/upper all-DAC and own-search lower tie, empty/joint candidates; source validation before commit|
|V-02|done382827d retained; checked MIDI bounds/raw255/note0 and actual positive-velocity key0; fresh facade replay also passes|
|V-03|done1210b64; public nonfinite matrix plus all3 held-CV cases, exact edge/state and finite recovery|
|V-04|done382827d retained; all1..16 valid taps and17/24/MAX checked errors/safe fallbacks|
|V-05|done382827d retained; production wrapper exact original-channel Off/current-channel new On/cleanup|
|V-06|done382827d retained; failed-Off retry, failed-On no phantom, successful-On survives laterCC failure|
|V-07|done1210b64; actual edit/reject/observation/continuation and independently referenced save/fresh-child MIDI/cleanup across feature modes|
|V-08|done1210b64; accurate bounded rustdoc, useful unchanged README and actual18-message production-wrapper example|
|V-09|done1210b64; actual full matrix/diff/pure boundary, exact separate commits, preserved failures and completed inventory/bubble-up|

### Intake, record limits and bubble-up

CC's correction intake omitted a contemporaneous receipt for required audit03
TM-08–14/TM-18. Asked after return, CC could not attest to the pre-edit read.
It read prospectively on2026-10-30: audit03 lines99–160 and183–217 (required
sections99–157/183–194), reporting no mismatch. This does not cure/backdate the
historical omission. CDC had independently read the full governing audit before
prompt/review and checked the actual implementation/oracles. Preserve this process
gap and earlier clipped-intake history in the retrospective; no new runtime
finding or product repair follows from it. CC's repeated “allnineopen” prose is
attestation wording, not an authority reversing the four review01 acceptances;
the criterion table and this single active verdict govern.

Supporting artifacts:none created; temporary native logs are not durable files.
Original audit material remains untracked/read-only. Bubble-up: validated MIDI/
configuration/channel/retry capability is usable at1210b64 on the unmerged source
branch; seven assigned findings are resolved, TM-18 partial with later owners.
Scope as assigned is delivered; no new dependency/architecture/inquiry or scope
change. All6 arc rows and11 remaining finding dispositions stay open. Arc07/
project/release and Duncan's corrected musical witness remain separate. Main
cd3119c stays clean/protected. Continue only to approved Arc14/02 preparation;
no endpoint/merge/push/PR/deploy/Arc07/05 action occurred.

## Historical review01 — changes required, 2026-10-30

CDC context `/root/cdc_slice02`, requested OpenAI/Codex gpt-6.1-sol/high,
independently reviewed CC context `arc14_slice01_cc`, requested gpt-6-luna/high.
Unreported backend identities are unknown. Two-Contributor Autonomous Mode,
framework3.0.1; authority e248ad5 and immutable initial prompt cc-prompt.md,
SHA2563fed813788f17fffcfaec91eb6c873b69ef5368532df0f26e905980006045582.
Candidate382827d7fc1b529d1009735b8beb30ce18e8c3b3, parent095494e;
CC planning be098526/745422d. CDC made no product repairs. CC explicitly returned
S/W mutation/index ownership; source was clean and stable throughout review.

The implemented bug repairs and current native gates work. Four rows V-02/04/05/06
are independently accepted at382827d. V-01/03/07/08/09 remain open because required
oracles, current documentation and closeout are incomplete. No slice/arc acceptance
or next-slice assignment is inferred. [Correction01](cc-prompt-iteration01.md)
finishes those existing obligations;0/5 corrections executed at issuance.

## Actual source and contract inspection

Read the complete thirteen-file095494e→382827d delta in bounded responses,
including all new tests, then the called quantizer invariants, full candidate
application, DeepObservation helpers and existing fresh-process test. No response
was clipped. Source is limited to the initial allowlist; Cargo.lock, RNG resolution,
length table, engine step/reset/publication law and historical fixtures are unchanged.

Quantizer validates the full scale/root/range before committing, searches only
in-range scale notes and supports0. The adapter computes explicit-root precedence
and validates before entity/state mutation; no source bug was found in that route.
Finite guards precede probability arithmetic; held-CV guard retains the last finite
value. Tap bounds precede every shift. Generic production sender retains original
(channel,note), clears only after successful Off and returns before later messages
when release fails. Successfully started On survives a later CC failure; failed On
creates no tracker. Debug does not require sender Debug. The example uses this
actual wrapper and opens no endpoint.

## Independently reproduced current gates

All commands ran from S at382827d on2026-10-30, not copied from CC receipts.
One-off command orchestration and full stdout/stderr are temporary under
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc01-20261030-hghip5x1/`.
These are temporary logs, not durable slice artifacts or a shipped verifier.

| Command | Actual result |
| --- | --- |
| `cargo test --locked -p oxurack-mod-turingmachine` |0;119,0failed,0ignored;0doctests|
| same `--features rack` |0;139,0,0|
| same `--features midi-io` |0;128,0,0|
| same `--all-features --all-targets` |0;148,0,0;example0tests|
| `cargo run --locked -p oxurack-mod-turingmachine --features midi-io --example validated-midi` |0;18 real recorded messages,9On/9Off;cleanup final80 40 00|
| `cargo test --locked -p oxurack-core --all-features` |0;452+5+9+2=468,0fail|
| `cargo test --locked -p oxurack-graph` |0;68+1=69,0fail|
| `cargo test --locked -p oxurack --all-targets` |0;240,0fail;includes new public MIDI tests and50rack-live tests|
| same `--no-default-features` |0;238,0fail;existing unused_mut visible|
| `cargo build --locked -p oxurack --examples` and same `--no-default-features` |both0|
| `make lint` |0;Clippy and format|
| `cargo clippy --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings` |0|
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-mod-turingmachine -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps` |0|
| `make test`, restricted |2;RT146pass/4CoreMIDI initialization failures/3ignored|
| exact unchanged `make test`, authorized host retry |0;36suite summaries total1086pass/0fail/3ignored;RT150/0/3|
| `cargo tree --locked -p oxurack-mod-turingmachine -e normal --no-default-features` |0;no Bevy/core/midir;rand/thiserror and their dependencies only|
| `git diff --check` |0|

The four restricted failures were list input/output ports and nonexistent
input/output port initialization, all `MidiInit` under restricted host access.
Host retry changed neither source nor arguments and opened no musical endpoint.
Existing block0.1.6 future-compatibility notices remain visible. These are actual
CDC observations, separate from CC's earlier same results and recovered lint runs.

Fresh binary commands, after both example builds:

- `./target/debug/examples/turing-machine-midi --patch crates/oxurack/examples/patches/turing-machine-midi.ron --samples 2000`:0,13rows,SHA25698e109812e40f52ebdd9ae419b8a04938eee84608462158ee10a068760f5dc7b.
- same binary with `turing-machine-lfo.ron --samples 10000`:0,70rows,SHA256988563371b7473412325a22d6babb68cba1468b7719bef3512fafa431e8a687c.

No retention was used instead of any mandatory current gate. Historical Arc07/02
[CDC acceptance](../../arc07-live-interface/slice02-session-observation/cdc-verification.md)
and earlier CRC witnesses remain at their own revisions/dates; this review does
not rewrite or upgrade them to the changed Turing configuration claims.

## Row walk and bounded findings

| Row | Disposition at382827d | Actual evidence / remaining omission |
| --- | --- | --- |
|V-01|open|Lower bad boundary61..64 is tested for all256 DACs. The new Quantizer search bypasses Scale::quantize, so old Scale tie tests do not prove its tie rule. Required upper out-of-scale endpoint and Quantizer lower-tie assertions are absent. Add Cmajor60..61→60 and62..64/DAC128→62.|
|V-02|done|Current public range/raw255/zero tests plus actual facade MIDI key0 with positive velocity; source validates reversed/>127 before arithmetic.|
|V-03|open|Public nonfinite guards and exact first-step control pass; rack held-CV test covers NaN with an edge but omits both infinities and the explicitly promised finite recovery after invalid held CV.|
|V-04|done|Current all-valid1..16 and17/24/MAX tests use actual checked/legacy readers, with error bounds and false/zero fallbacks; source validates before shifts.|
|V-05|done|Actual generic wrapper bytes show0x90 On65/26, subsequent old-channel0x80 Off, future0x91 and cleanup0x81 after another channel change.|
|V-06|done|Actual sender tests cover failed Off retained for one successful retry, failed On no phantom, successful On surviving CC failure; shared release helper inspected.|
|V-07|open|Actual facade rejection/continuation/joint-root tests pass, but save/replay loads the same saved file twice. No independent original-Patch reference or fresh-process actual MIDI check exercises the changed saved configuration. The12sample continuing comparison also lacks an explicit nonempty assertion. Old fresh-process test is a different original fixture/readout contract.|
|V-08|open|Runnable production example works and README is useful, but ShiftRegister rustdoc still says four CD4015 ICs and StepOutputs velocity still says None when silent, despite engine always returning Some even with gatefalse. Legacy API rustdocs do not state new no-op/default/fallback policies; Error doc incorrectly says only MIDI operations are fallible.|
|V-09|open|All current native gates/scope/hashes pass, but CC report omits required supporting-artifact inventory and named Bubble-up to the arc, including capability/scope accounting. Two attested initial failures (chromatic61 assumption and engine/core Scale compile mismatch) were disclosed in messages but not carried into canonical failure history.|

These are missing assigned evidence/documentation, not a newly invented runtime
failure or a new hardware audit. Corrective source scope is tests and rustdoc only;
no musical behavior, RNG, format or product API change is authorized by correction01.

## Bubble-up check and retention proposal

The partial candidate provides the intended API/lifecycle repairs, but the full
slice is not accepted until its existing real integration oracle and records are
complete. No new architecture, prerequisite or slice is needed. All18 finding
owners and6 arc rows remain; TM-18 is partial until later hardware/docs work.

After a docs/tests-only correction, retain current independent V-02/04/05/06
proof at382827d only after checking that production bodies/inputs/dependencies
remain unchanged. Native gates still run fresh at the corrected candidate per
its binding prompt. New V-01/03/07 oracles and V-08 documentation/closeout need
fresh independent inspection/execution; green CC receipts alone cannot close them.
Original audit inputs remain untracked/read-only, maincd3119c protected, and no
endpoint, merge, push or next-slice work occurred.
