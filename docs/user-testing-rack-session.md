# User test: edit and observe a live rack session

This checks live commands, bounded ordered observation, Scope preference
retention, and MIDI trace ownership without opening a MIDI device. Use a terminal
in the repository root. Replies and Scope/watch output remain visible on stderr;
only the MIDI trace is redirected.

```bash
cargo run --locked -p oxurack --example rack-live -- \
  --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
  --scope-port lfo_main.bipolar_out --scope-capacity 64 \
  > /tmp/oxurack-session-midi.txt
```

At the prompt, enter commands one at a time. After `play`, let the rack run until
MIDI rows appear in `/tmp/oxurack-session-midi.txt`, then enter `pause`.

```text
watch on
play
pause
label set rack description "hello world\nsecond line"
label set rack description "unterminated
status
label set rack notes ["alpha", "beta"]
label set rack tags ["demo", "session"]
find all ["demo", "session", "demo"]
label get rack notes
scope-select [("lfo_main", "bipolar_out")]
scope-select [("missing", "out")]
patch lfo_main bipolar_out tm_main change_modulation Some(Affine(factor: 0.25, offset: 0.0))
cables
unpatch lfo_main bipolar_out tm_main change_modulation 1
scope-select []
scope-select [("lfo_main", "bipolar_out")]
save /tmp/oxurack-live-edit.ron
restart
status
scope
unload
status
play
load /definitely/missing/session-observation.ron
load crates/oxurack/tests/fixtures/session-observation.ron
status
scope
scope-select [("a_lfo", "bipolar_out")]
unload
load crates/oxurack/tests/fixtures/session-observation.ron
scope
label clear rack notes
watch off
quit
```

Expected behavior:

- Stdout contains only sample-indexed MIDI rows and is nonempty after playback.
  Command replies, status, Scope, and watch remain visible on stderr.
- RON strings decode spaces and escaped newlines. Notes/tags decode as lists;
  duplicate find inputs have set semantics. Malformed RON prints a reply and the
  next `status` command still works.
- `patch` accepts the exact RON transform; `unpatch` removes occurrence 1. Cable
  IDs remain stable while current parallel occurrences can change.
- Scope retains its 64-record capacity. The first reload uses a fixture without
  `lfo_main`, so status reports the current file origin and Scope explicitly
  falls back to MIDI-only. After selecting `a_lfo`, unload/reload retains that
  selection and the capacity. `restart` retains its loaded file origin.
- Empty status says `<unloaded>` at sample 0 and `play` is rejected. The failed
  load leaves the rack empty; the following valid load succeeds. The same MIDI
  sender session owns cleanup across restart, unload, and load.
- `watch on` starts at the current journal end; each owner turn writes no more
  than 32 records. A retention gap is shown as `[from,to)` and does not claim the
  retained suffix is complete history. `quit` performs MIDI cleanup before its
  bounded final watch flush.

To repeat the software-only interaction without the optional graph feature,
start a second session with:

```bash
cargo run --locked -p oxurack --no-default-features --example rack-live -- \
  --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
  --scope-port lfo_main.bipolar_out --scope-capacity 64 \
  > /tmp/oxurack-session-no-graph-midi.txt
```

The pipe reader does not provide Tab completion or interactive history editing;
those are TTY editor functions. Watch text can interleave with terminal echo in
pipe mode. Scope output and synchronous file writes can delay wall-clock pacing;
the owner admits at most one due sample per turn and discards accumulated
lateness. This is not a physical MIDI routing or listening test.

## Optional controller/configuration check

First run `rack-live --list-inputs` and copy the exact unambiguous name/index
for the nanoKONTROL2 slider/knob port; never select the separate nano keyboard.
Run `--list-outputs` and select Duncan's current MIDI Bus 1 → Patchwork (Zebra,
omni) output by its exact displayed name/index. The sample config is at
`crates/oxurack/examples/rack-live-controller.ron`. Launch a TTY with
`--config PATH --controller-input-name EXACT_NAME` (or `--controller-input-index
N`), then use `controller status` and `get` to observe software state. This
runbook does not choose a native MIDI endpoint. The listener should record the
actual controller's channel/CC values and the separate MIDI output path used
for hearing. Debug-fixture test results are not a physical or listening witness.
The sample's channel 1/CC 0 slider and CC 16 knob selectors are unverified
expectations; confirm actual settings in KORG KONTROL Editor or with an actual
observed event and edit the RON before use. The [official nanoKONTROL2
Parameter Guide, pages 4–7](https://cdn.korg.com/us/support/download/files/c8d0cd6808e12d3672845cadcdbbfe9b.pdf)
documents configurable channels and CC assignments, not numeric factory
first-slider/knob defaults.

Report the operating system and terminal, whether the stdout/stderr split held,
any unexpected gap or reply, whether the sample/lifetime behavior matched, and
whether physical routing or listening was tested separately. Do not include
private patch contents unless needed to reproduce a problem.
