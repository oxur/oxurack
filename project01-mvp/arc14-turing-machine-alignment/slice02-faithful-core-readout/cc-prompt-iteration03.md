# CC correction03 — nonzero held tuple and computed receipts

Issued2026-10-30 by CDC `/root/cdc_slice02`, under wholeArc14 e248ad5 and
framework3.0.1 Two-Contributor Autonomous/Expedited. Existing CC context
`arc14_slice02_correction01_cc` continues its explicitly selected gpt-6-luna/high
configuration (original fork none); no fallback/CRC. CDC gpt-6.1-sol/high reviews;
actual backend beyond requested configuration unknown. Parent transport only.
2/5 corrections executed; this execution is3/5, not a reset. No scope change.

R=/Users/oubiwann/lab/oxur/oxurack
S=R/.worktrees/codex-oxurack-module-behavior-installation
W=R/.worktrees/planning;P=W/project01-mvp
D=P/arc14-turing-machine-alignment/slice02-faithful-core-readout
K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills
Stable S04995bf453bed72f66d1627502d7442824d207a9; W13505ae05f07e05af69d28083744fd9661bc5fa4
plus committed CDC review03/this packet (exact new W hash supplied by dispatch).
Main clean/protectedcd3119ca7ca3884d4a6705904cb1dc42f9d87bad. Revalidate exact roots/
HEAD/index/status. Preserve original untracked P/artifacts/turing-machine-deep-dive-
2026-10-28/ READ-only. No main/push/PR/merge/deploy/notifications/endpoint/03delivery
or Arc07/05. No production change. Complete ALL amendments before final return.

## Required reading and serial ownership

Before edits read FULL this prompt/current Dslice-plan/Dledger/Dcdc-verification
(currentreview03 governs; reviews01/02 historical), current Dclosing-report and
existing Dartifacts/implementation-validation-2026-10-30.md. Earlier issued prompts
remain immutable; correction02 item2 supplies retained cf04/9e08 and finite/recovery
contracts, item5 supplies records/history, last section supplies original gates.
Read these complete sections and their definitions. In source read rack.rs complete
DeepObservation/deep_observation, app_with_tm/set_input/module_input, both current
nonfinite tests and finite/clamp/recovery test (around1690–1920,2648–3060), plus
consume held-input validation/reconciliation they exercise. No summaries/grep/hash
substitute for these reads. Relevant earlier guides/authority reliably retained in
your own continuing context may remain; reload anything unreliable before dependent
work, especially guide07 correction/intake, verification05 retention, Rust finite/
validated state. Canonical wholeArc14 authorization/target/verification/exit and
directive15 remain binding; reload exact complete sections if lost. No new audit.
Record actual extents/clips/recovery and concise source-cited readback in Dledger
BEFORE S edits. Recover clips with bounded contiguous reads; no no-compaction rule.

CC exclusively owns S/index and ONLY W Dledger execution notes, closing-report,
append-only dated receipts/errata in existing implementation-validation artifact.
CDC/parent pause W writes and mutable S inspection until explicit final return.
Exact-path git commit --only; no blanket staging/unknown changes/lock removal.
S allowed ONLY crates/oxurack-mod-turingmachine/src/rack.rs TESTS/helpers. Everything
else S, including docs/dependencies/fixtures/CSV/engine/runtime, remains unchanged.
If actual runtime defect appears, report exact observations BEFORE unplanned repair.

## Two exact remaining obligations

**C04 nonzero three-channel invalid hold.** Current negative ForceZero test correctly
proves override retention cf04→9e08; KEEP it. But its invalid changeCV starts at0,
so a broken clear-held-change-to-zero branch passes. The later nonzero tuple is
applied only AFTER invalid input is replaced: it proves finite combination/recovery,
not invalid hold of that tuple. Existing legacywrite nonzero test remains useful.
This is the original required hold matrix, not an abstract new coverage target.
CDC's prior combined wording left room for separating the cases; this prompt makes
the full discriminating positive/negative tuple explicit.

Recommended add one focused test, e.g.
`non_finite_simultaneous_nonzero_cv_tuple_holds_each_channel`, reusing current helpers.
For EACH of3channels×NaN/+Inf/−Inf use fresh subject/control App0/'tm', baseq.25,
configuredNormal, no connected cable. After initial update set ALL held inputs
legacywrite=+.5, change=+.5, override=+.75; update at clocklow. Assert allthree held
values, effectiveq=.5, effectiveForceOne, configuredq=.25/Normal/versionmk2-v1.
Initialworde782 is existing independently reproduced input at unchanged seed/body.
Replace just the selected SUBJECT input with invalid; CONTROL keeps its finite
value. Clockhigh/update, then low/update, high/update with invalid STILL present.
Actual successive words mustcf05 then9e0b (forced1 recurrence); stepcounts1then2.
At BOTH edges assert exact held tuple +.5/+.5/+.75, q.5/ForceOne, configuredq.25/
Normal/version; compare complete DeepObservation subject/control after verifying
and normalizing ONLY selected invalid raw input field back to its prior finite
value. NaN raw comparison must useis_nan/bits, never NaN==NaN. Do not normalize the
held/effective state under test. No product test hook/accessor.

Explicit wrong results the same assertions reject: clearing held legacywrite→0
makes q=.75; clearing heldchange→0 makes q=0; clearing heldoverride→0 makes
modeNormal instead ofForceOne. Thus allthree failures differ despite any coincident
first registerbit. Do not replace the retained negativeoverride cf04/9e08 witness
or existing recovery/clamp/threshold/precedence/configured-save coverage. Expected
words derive ((word<<1)|1)&ffff; this tuple sketch is source-grounded, not claimed
compiled drop-in code. Private helper factoring is local discretion; these observable
values/9cases/twoedges and actual scheduled API route are binding.

**C10 compute identities/counts instead of recopying prose.** Correction02's new
erratum ALSO prints the old63-character hash while claiming64. Actual bytes of
immutable correction01 produce
4590f61387a2ab58d533bdc25c182f9a73620d763b62e6cde00b4bc0d7951cc3.
Derive it with hashlib.sha256(Path(...).read_bytes()).hexdigest() or shasum, then
programmatically assert len64 AND compare the actual emitted current receipt value
to that computed digest before return. Do not type/copy a hash as the method.
Preserve earlier wrong receipts as history; append a dated explicit erratum noting
that correction02's claimed fix repeated the same missingc. No issued prompt edit.

Actual correction02 host log /tmp/arc14-slice02-correction02/final/make-test-host-retry.log
has36 anchored `test result:` summaries and totals1104pass/0fail/3ignored, NOT612
summaries. Derive current final host populations from complete anchored summary
lines, include empty doctest summaries consistently, and verify the final printed
count against that result. New test changes current total: derive, never assume1104.
Retain RT restricted146/4/3 and identicalhost retry separately. Source04995bf and
planning13505ae remain historical return; new exact source identity comes fromgit
AFTER source commit and is written durably before final W commit/ownership return.
W's self hash is returned by tool/message, no placeholder/source identity confusion.
Keep ten-row proposed walk, named Bubble-up, prior endpointwithdrawal and all failed/
clipped/raced attempts. Supporting artifact inventory must explicitly identify ONLY
existing D/artifacts/implementation-validation-2026-10-30.md as supporting artifact;
source/canonical records/prompts are evidence/authority, audit governingREADinput,
/tmp logs temporary receipts, not created durable supporting artifacts. No CRC role;
future DELIVERY slices03/04, fresh approved independent composition and Duncan
corrected witness remain unchanged. No new role or acceptance reduction.

## Gates, retention and final return

Current CDC review03 has8done/2open: C01retained47b8f9c; C05/C07retained1f5aae1;
C02/C03/C06/C08/C09done04995bf, all2026-10-30. Keep original source/date. OnlyC04/C10
open; earlier review03 native results are not future-candidate gates. Unchanged
criteria/code/inputs/deps must be shown before proposing retention; reviewer decides.

Run the new selected test nonzero, all required original native gates fresh after
last source edit: TMdefault/rack/MIDI/serde/allfeatures-alltargets,coreallfeatures,
graph,facadealltargetsdefault/no-default,both examplebuilds,make lint,separate strict
fourpackageallfeature/alltargetClippy,warning-denyingdocs,make test restricted and
identicalauthorizedhostretry,tree/diff. Re-run finite15/78 examples and actual
noendpointlive/save/fresh recipe with captured argv/stdin/stdout/stderr. Wait for
owner readiness before play-delay commands so setup does not consume the playback
window; preserve any zero-sample attempt, never count it green. Actualarm64/x86
64step CSV runs fresh at original mixed cases q0L2/L16,q.5L8,q1L12,Force0L8,
Force1L16; no endpoint. No new machinery/product scope.

Commit ONLY named S path; then named W threepaths after exact source identity and
final receipt readback. Return actual S/W commits, clean/index/protected states,
changed paths, exact commands/results/failures/limits, requestedmodel/unknownbackend,
3/5executed, two proposals and retained8rows. Independent CDC review/retrospective/
bubbleup and subsequent03delivery remain CDC duties; no CC self-acceptance.
