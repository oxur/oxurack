# Recording rack-live terminal diagnostics

The opt-in diagnostics record what rack-live asked Reedline to show, the Scope messages crossing the existing parent/editor boundary, and sampled terminal properties. They help compare the requested panel with its input and transport history. They do not repair display output or capture Reedline's final screen cells.

## Primary reproduction: the working controller and output route

Use the same successful native command and device route that already reproduces the display problem. Keep its exact patch, config path, controller selector, output spelling and other working arguments. The example below defaults `CTLR_INPUT` to `2`; set it to the controller index from your successful command, and adjust any differing paths or spellings to match. Do not overwrite an edited controller mapping. If the working command uses `--controller-input-name`, retain that selector and omit `--controller-input-index`.

The intended controls are the nanoKONTROL2 first slider/knob → MIDI Bus 1 → PatchWork → Zebra omni. The separate nano keyboard controller is not part of this reproduction.

```sh
cargo build --locked -p oxurack --example rack-live
CTLR_INPUT=2
ui_diag_parent=$(mktemp -d /tmp/oxurack-ui.XXXXXX)
env -u OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE \
  -u OXURACK_RACK_LIVE_TEST_POST_REAP_MS \
  -u OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE \
  target/debug/examples/rack-live \
    --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
    --config /tmp/rack-live-controller-discovery.ron \
    --controller-input-index $CTLR_INPUT \
    --output-name "MIDI Bus 1" \
    --ui-diagnostics "$ui_diag_parent/run" \
    > "$ui_diag_parent/midi.stdout"
run_status=$?
printf 'Logs: %s\n' "$ui_diag_parent/run"
printf 'rack-live exit status: %s\n' "$run_status"
```

At the rack-live prompt, select the same four diagnostic lanes, enable watch, start Scope and play:

```text
scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]
watch on
scope live
play
```

After Scope starts, reproduce the display issue for 15–30 seconds using the same controls and actual geometry, font and resize actions. Do not clear or resize the terminal to hide the issue. Then pause and quit; the shell prints the log directory after rack-live exits. Make a full-terminal macOS screen recording with Shift-Command-5, starting before the reproduction and continuing through quit. Keep that video with all three JSONL files and `midi.stdout`; report any final diagnostics warning. This records a new run and does not complete the earlier Slice03 physical/listening witness or establish that the visual fault is fixed.

## Secondary offline example

This hook-free LFO run checks the local diagnostics path and file format without a native input or output. It may not reproduce the G+S controller route or its panel growth, so it is not the primary reproduction.

```sh
ui_diag_parent=$(mktemp -d /tmp/oxurack-ui-offline.XXXXXX)
env -u OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE \
  -u OXURACK_RACK_LIVE_TEST_POST_REAP_MS \
  -u OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE \
  target/debug/examples/rack-live \
    --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
    --ui-diagnostics "$ui_diag_parent/offline" \
    > "$ui_diag_parent/offline-midi.stdout"
run_status=$?
printf 'Logs: %s\n' "$ui_diag_parent/offline"
printf 'rack-live exit status: %s\n' "$run_status"
```

Use a new, unique child directory for each run. rack-live creates the diagnostics directory itself with mode 0700 and three role files with mode 0600; startup fails if a requested directory or role file already exists. Both commands explicitly unset the three test-only hooks. The redirected file remains strict MIDI trace output.

## Files and events

A successful run creates exactly three JSONL files:

- `parent.jsonl`: desired Scope updates, queue/coalescing results, completed IPC writes, parent environment and terminal observations.
- `editor-main.jsonl`: requested prompt-panel text and byte-shape counts, sampled geometry changes, editor startup and terminal observations.
- `editor-ipc.jsonl`: decoded Scope receipts and apply outcomes, plus existing protected ACK and renderer-progress traffic at the IPC worker boundary.

Each row has `schema_version`, `role`, `pid`, per-file increasing `seq`, per-role monotonic `elapsed_ns`, `event` and named `payload`. Existing Scope revision, image, sample and boundary fields correlate stages. Per-role clocks start independently and do not define one total order across files.

```json
{"schema_version":1,"role":"editor_ipc","pid":12345,"seq":8,"elapsed_ns":9321001,"event":"scope_apply_result","payload":{"revision":4,"image_id":3,"result":"accepted","reason":null}}
```

The files distinguish a desired update, enqueue/coalescing, a completed socket frame, child receipt and acceptance, and each panel actually requested from Reedline. Latest-slot Scope updates may be coalesced before a panel request; an accepted update without a requested panel is not by itself transport loss. A protected `PaintAck` acknowledges only its existing protected request ID, and renderer progress is the existing liveness callback. Neither proves a completed Scope paint or that a person saw the result.

## Privacy, limits and failure behavior

Only `TERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `COLORTERM`, `COLUMNS` and `LINES` values are recorded, each capped at 256 bytes with a truncation flag. SSH and tmux are recorded as presence booleans. Stream TTY flags and sampled stdin/stderr window sizes are also recorded. The child keeps its existing `TERM=dumb` policy on TTY; when stdin is a pipe, the child inherits the parent's TERM. Geometry is sampled only at selected startup, prompt, IPC and serviced parent boundaries, not for every operating-system resize event.

Exact Scope bodies and requested panel text can contain patch/module labels and musical values. Treat these local files as diagnostic data and inspect them before sharing. The recorder does not add command text, history, completion/watch text or a full environment dump.

Each role file is capped at 16 MiB including a final `log_limit` marker. Encoded records are capped at 32 KiB, with 8 KiB buffering and explicit flushes at startup, frame-bearing boundaries and shutdown. If a file ends with `log_limit`, later records are absent from that file; their absence does not establish that an event did not happen. An event too large for its record limit becomes bounded `record_oversize` metadata rather than silently truncated text. Runtime write or flush failures disable only that role's recorder and produce at most one bounded warning for that affected role after the run/editor has ended. Buffered tail data can be lost on forced termination or process failure; there is no `fsync` or power-loss durability promise. Enabled disk logging can affect timing.

## What the trace cannot show

The attached Reedline instance exposes no supported final painter snapshot, ANSI output stream, cursor anchor or paint-success callback. The files cannot establish final terminal cells, repaint completion, the root cause of a visual defect or human receipt. Use the full-terminal video to preserve the visible reproduction alongside the software-boundary records.
