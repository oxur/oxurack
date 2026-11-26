# CC refinement04 — finish the three executable runbook launches

SAME selected CC `/root/cdc_controller_config/arc07_slice03_cc`, configured gpt-6-luna/high, executes this finite04 and returns to CDC `/root/cdc_controller_config` configured gpt-6.1-sol/high. This is refinement04 WITHIN Slice03, not Slice04. Current path `arc07-live-interface/slice03-controller-config/cc-prompt-iteration04.md`; predecessor03 SHAeb8afb57256b44e1002fda057ab9b30cb1e24fdf19887d2ceb42b35b5a7e231b. Initial/01/02/03 immutable. Project3.110 / Arc07v3.35 / plan1.4. Three of five corrections executed;04 uses the fourth on execution, no reset. One correction remains afterward. No scope/model/budget question or extra agent.

## Entry and focused intake

X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations, branch codex/arc07-controller-config, clean72bac54b07cf493451a1e11c8f3b2279f490ee32. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning, branch planning; P=W/project01-mvp. Your03 handback We48f9f7eef0eefee99590e42204f5628e0ff517d, followed by this CDC review/issue. You released X/W/index; HOLD until dispatch, then solely own X/index and ONLY named W execution records below; CDC/root HOLD overlaps until exact committed clean return.

Required full: THIS prompt and new72 review/acceptance section in cdc-verification.md. Required sections: slice-plan current04/assignment history, ledger current software dispositions, execution-notes latest03 handback, README controller section, focused harness recipe parser/preflight and actual main/finalcleanup. Read runtime `rack-live.rs` config/input preconditions around383–430 and input-before-output order, controller.rs connect index bounds178–205 ONLY to confirm safety; these runtime files are READ ONLY. Read artifacts/cdc-review/final-72/readme-reload.{json,stderr} and independent matrix/population summary. Retain all completed initial/01/02/03 intake; do not repeat unrelated history or global searches. Append bounded prospective source-cited readback before edits. Recover clipped consequential text.

## Conclusive remaining defect and settled repair

F14:72 README reload says no input but passes the SAME mapped config; actual D2 rejects any mapped config lacking selected input. CDC reproduced the exact argument shape with controlled existing patch/config copies: exit1/stdoutempty/`--config contains CC mappings; select an input...` BEFORE native/helper. Host route was actual mode; initial metadata literal was corrected before commit, raw unchanged. Current discovery also omits strict stdout redirection, and its prompt instructions/save/reload appear before the live launch. Existing two-pair path parser ignores the broken reload. This is executable recipe convergence, not a runtime/config architecture defect.

The repair is SETTLED: keep the user's edited mapping file separately; live witness explicitly selects it plus the chosen controller/output. Fresh saved-Patch check is **Patch-only**, with NO `--config`, input or output flag. This is the smallest valid no-input reload under existing D1/D2. It checks saved base parameters using default session preferences; the separately edited mapping file remains available for future explicit controller launches. Do not change runtime preconditions to accommodate the old command. No new operator choice is needed.

Use the following three ordered blocks and actual operations (ordinary prose may improve, arguments/order/meaning must remain). Names/indexes must come from the user's listing: N is the nanoKONTROL2 slider/knob input index, never the separate nano keyboard; replace the output string with the exact listed name for Duncan's selected MIDI Bus1→PatchWork→Zebra omni route if backend spelling differs. No factory CC/channel assumption.

### 1. List, copy, paused discovery, quit, then edit

```bash
cargo build --locked -p oxurack --example rack-live
target/debug/examples/rack-live --list-inputs
target/debug/examples/rack-live --list-outputs
cp crates/oxurack/examples/rack-live-controller.ron /tmp/rack-live-controller-discovery.ron
# Controller discovery launch (no output selected)
env -u OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE \
  -u OXURACK_RACK_LIVE_TEST_POST_REAP_MS \
  -u OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE \
  target/debug/examples/rack-live \
    --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
    --config /tmp/rack-live-controller-discovery.ron \
    --controller-input-index N \
    > /tmp/rack-live-controller-discovery-midi.stdout
```

Stay paused. Move ONLY firstslider, enter `controller status`, record selected input and last_cc(channel,cc,value); repeat ONLY firstknob. Enter `quit` and wait for shell before editing the copied RON's two channel/CC selectors. Example1/0 and1/16 remain illustrative. Do not reset/write device settings. This launch selects no output.

### 2. Launch the selected listening route BEFORE its prompt commands

Use100columns×100rows for full Scope visibility. Select only nanoKONTROL2; leave the separate keyboard unused during comparison.

```bash
# Controller live witness launch
env -u OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE \
  -u OXURACK_RACK_LIVE_TEST_POST_REAP_MS \
  -u OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE \
  target/debug/examples/rack-live \
    --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
    --config /tmp/rack-live-controller-discovery.ron \
    --controller-input-index N \
    --output-name "MIDI Bus 1" \
    > /tmp/rack-live-midi.stdout
```

Only NOW issue at that program's prompt:

```text
scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]
watch on
scope live
controller status
get tm_main inversion_probability
get lfo_main frequency_hz
play
```

Move firstslider; query its getter/status and observe ParameterChanged, Scope/MIDI and hear the selected Zebra route. Hold slider still. For a clear knob comparison, enter `set tm_main inversion_probability 0.5` and leave slider still; then move firstknob, query `get lfo_main frequency_hz` and `controller status`, observe waveform/pattern/MIDI and listen. LFO modulation ADDS to base q; near midpoint avoids clipping, rate changes pattern/modulation rather than audio oscillator pitch. Preserve existing pending-publication latency; no wall-clock/jitter guarantee. Then:

```text
pause
get tm_main inversion_probability
get lfo_main frequency_hz
save /tmp/rack-live-controller-witness.ron
quit
```

Record those last two base values for reload comparison; confirm sound stops/shell returns. Actual seeing/hearing and cleanstop remain Duncan's witness, not an automated result.

### 3. Fresh saved-Patch reload — no mapped config or native selection

After the witness process exits:

```bash
# Fresh saved-patch reload launch
env -u OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE \
  -u OXURACK_RACK_LIVE_TEST_POST_REAP_MS \
  -u OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE \
  target/debug/examples/rack-live \
    --patch /tmp/rack-live-controller-witness.ron \
    > /tmp/rack-live-controller-reload-midi.stdout
```

```text
controller status
get tm_main inversion_probability
get lfo_main frequency_hz
quit
```

Expect controller disabled and both base getters equal the values recorded before save. Mapping preferences remain in `/tmp/rack-live-controller-discovery.ron`; this isolated reload verifies Patch values. A future controller launch explicitly supplies that config AND chosen input again. Do not claim this no-input process reloaded mapping preferences.

## Actual three-shape checker, no general proof platform

Extend the EXISTING focused harness parser to all THREE uniquely marked actual README launch blocks, in this order; no substring-only assurance. Parse actual executable/options/redirection and bind copied config/source and save/reload paths. Reject mapped config lacking an explicit controller selection; require strict stdout redirection in all3; require full selected launch BEFORE its interactive sequence, and save/quit before reload. No second competing recipe. Align docs/user-testing optional-controller paragraph with a canonical README link and the actual LFO fixture; remove its stale competing partial-launch guidance.

Execute all3 documented ARGUMENT SHAPES with controlled owned files and all3 hooks unset:

- Discovery and live: copy shipped config to owned temporary destination, use documented LFO patch, retain the documented option sets. Replace N with a guaranteed unavailable input index `(1 << pointer_bits)-1`, not an enumerated endpoint. For live retain `--output-name` but substitute an explicit nonexistent output NAME as extra safety; do not strip the output flag. Current source validates input/index before output connection. Both must exit1 at exact unavailable-input error AFTER target preflight, stdoutempty; no endpoint opened. Record substitutions/mode/argv/raw/exit. This checks shape/validation, not real port selection/hearing.
- Reload: actually create an owned saved Patch through a separate hook-free existing CLI process using known LFO fixture, `set tm_main inversion_probability 0.75`, `set lfo_main frequency_hz 3`, `save OWNED_PATH`, `quit`, NO config/native flags. Then execute the exact parsed THIRD shape with saved path/redirection relocated into owned temp/artifact home, **no config/input/output**; send controller status/getters/quit. Require exit0, disabled controller, exact saved0.75/3 getter outputs, strict stdout, successful cleanup. Preserve saver/reloader raw/command/exit. No arbitrary replay tool/server/worker/dependency or new runtime hook.

Do not open real endpoints in software verification. Exact authorized host route for backend/IPC and scoped Git remains available without a new permission question; preserve restricted attempts/modes honestly and do not infer causes from error strings.

## Accepted inputs, validation and mutation scope

CDC independently completed full72 matrix: default359/no-default357 across22completeblocks, both executable doctest modes1+3, wholehostmake-test/make-lint, strict workspace Clippy/API docs, both-feature live/MIDI builds, allSIX complete process suites and focused suite, each with fresh default live build, sourceclean. Exact command/mode/stdout/stderr/frames/CSV are artifacts/cdc-review/final-72; sourcefreeze/tree and actual-name comparison retained. Software rowsCC-01–07 supported/DONE at72; CC-08 staysOPEN only for this actual recipe convergence, CC-09OPEN for physical witness. No whole-Slice03 closure/04 successor from availability/route alone.

ONLY product writes: README.md and controller_config_regression.py; docs/user-testing-rack-session.md ONLY if aligning the same canonical recipe. Runtime/Rust test modules/library/Cargo/lock/engines/Scope/native code HOLD. Retain exact72 full matrix for byte-identical consumed Rust/runtime/six-suite inputs with source/date/applicability; do not label retained runs fresh04. Run fmtcheck BEFORE freeze, Python syntax/direct cleanup negatives, then fresh default build and COMPLETE focused suite executing all3 shapes and existing history/CC/Scope/cleanup cases. Corrected docs/harness need actual new raw proof and hash freeze. No broad extra reruns/test-count quotas. CDC independently reproduces changed proof after clean return. Any unexpected runtime need returns to CDC before mutation.

W sole-CC writes: chronological execution-notes.md append; ledger current CC-08 attested evidence/proposal ONLY (do not reopen acceptedCC01–07, do not markCC08/09DONE); closing-report.md dated04 result; NEW artifacts/cc-iteration04/. Prior prompts/raw/plans/CDCverification/parents/AGENTS/retrospective/audit HOLD. Original P/artifacts/turing-machine-deep-dive-2026-10-28/ remains FORBIDDEN read/input/mutation/staging/cleanup, no broad discovery. Preserve protected main/refs/S/I/accepted06/08/09. Same absolute cwd/branch guards, sole writer/clean serial release. Preserve raw whitespace; whitespace-check ONLY authored files, not raw/logs. Scoped exact named `git commit --only`, no add./-A/lock deletion/broadcleanup. Return THIS04 identity, exact source/Wrefs/freeze, changed paths/readback, fresh-versus-retained evidence, all actual failures and final literalrunbook lines, hardwarepending and explicitclean X/W/indexrelease. CDC independently accepts supportedsoftware, sends root concrete witness packet, then actualDuncanreport is required before Slice03close/retro/versioned bubble-up/STOP03. No main/merge/push/PR/release/newinquiry/externalmessage/memory/extraagent/nextSlice action.
