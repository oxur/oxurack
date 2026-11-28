# Recording rack-live terminal diagnostics

The diagnostics option writes bounded local JSONL files for investigating a terminal session. It records the values rack-live asked Reedline to show, the Scope messages that crossed the existing parent/editor boundary, and sampled terminal properties. It does not repair display output or capture Reedline's final screen cells.

## Build and run

Build the example and choose a new, unique directory path. rack-live creates that directory itself with mode 0700; it will fail if the path already exists.

```sh
cargo build -p oxurack --example rack-live
diag_root=$(mktemp -d /tmp/oxurack-ui.XXXXXX)
target/debug/examples/rack-live \
  --patch crates/oxurack/examples/patches/turing-machine-lfo.ron \
  --ui-diagnostics "$diag_root/run" \
  > "$diag_root/midi.stdout"
```

After Scope starts, capture a short reproduction (about 15–30 seconds), then quit cleanly. The redirected file remains strict MIDI trace output; diagnostics go only to the selected directory. Give each attempt its own new directory. If a file ends with `log_limit`, later events are absent from that file because its cap was reached; their absence does not establish that the event did not happen.

For an existing controller/output setup, retain the already selected route and append `--ui-diagnostics NEW_DIR`. If you need to reconstruct exact current names, use the existing `--list-outputs` discovery and the user's selected controller configuration first. Replace any placeholders in your own command with those actual selections; the diagnostics option does not select or open a device.

## Files and events

A successful run creates exactly three files:

- `parent.jsonl`: desired Scope updates, queue/coalescing outcomes, completed IPC writes, parent environment and terminal observations.
- `editor-main.jsonl`: requested prompt-panel text and byte-shape counts, sampled geometry changes, editor startup and terminal-related observations.
- `editor-ipc.jsonl`: decoded Scope receipt/application result and the existing protected ACK/progress traffic observed at the IPC worker boundary.

Each row has `schema_version`, `role`, `pid`, a strictly increasing per-file `seq`, per-role monotonic `elapsed_ns`, `event`, and named `payload`. Correlate existing Scope `revision`, `image_id`, captured sample/epoch and boundary values. Monotonic clocks begin independently in each process/thread, so timestamps do not define a single total order across files.

A representative record looks like:

```json
{"schema_version":1,"role":"editor_ipc","pid":12345,"seq":8,"elapsed_ns":9321001,"event":"scope_apply_result","payload":{"revision":4,"image_id":3,"result":"accepted","reason":null}}
```

The trace distinguishes a requested Scope update, a queued or coalesced update, a completed socket frame, child receipt and child acceptance. A protected `PaintAck` acknowledges its existing protected request id; it is not an ACK for a Scope frame or proof of a completed paint. A renderer-progress row is the existing liveness callback, not proof that a person saw the result.

## Privacy, bounds and failure behavior

Only `TERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `COLORTERM`, `COLUMNS`, and `LINES` values are recorded, each capped at 256 characters with a truncation flag; SSH and tmux are recorded as presence booleans. Stream TTY flags and sampled stdin/stderr window sizes are also recorded. The child retains the existing `TERM=dumb` policy. Geometry is observed only at selected startup and prompt boundaries, not for every operating-system resize event.

Exact Scope and formatted panel text can contain patch/module labels and musical values. Treat the directory as local diagnostic data; inspect it before sharing. The recorder does not add command text, history, completion/watch text, or a full environment dump.

Each role file is limited to 16 MiB including a final `log_limit` marker. Encoded records are limited to 32 KiB, with 8 KiB buffering and explicit flushes at startup, frame-bearing boundaries and shutdown. A record too large for the event limit becomes bounded `record_oversize` metadata; its body is not silently truncated. Runtime write/flush failures disable that recorder only. One bounded warning is emitted after the editor/run has ended. Buffered tail data may be lost on forced termination or process failure; there is no fsync or power-loss durability promise. Enabled disk logging can affect timing.

## What the trace cannot show

The attached Reedline instance does not expose a supported final painter snapshot, ANSI output stream, cursor anchor or paint-success callback. Thus these files cannot establish final terminal cells, repaint completion, the root cause of a visual defect, or human receipt. For a visual reproduction, make a full-terminal macOS screen recording with Shift-Command-5. Keep frames from before/during the issue and after quitting, alongside all three JSONL files and the MIDI trace. Avoid cropping to only the active text region.

