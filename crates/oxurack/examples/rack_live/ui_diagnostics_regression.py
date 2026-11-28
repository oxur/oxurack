#!/usr/bin/env python3
"""Public-entrypoint evidence for opt-in rack-live terminal diagnostics."""

from __future__ import annotations

import argparse
import fcntl
import json
import os
import pathlib
import re
import struct
import stat
import subprocess
import sys
import termios
import time

sys.dont_write_bytecode = True

from pty_regression import BINARY, PATCH, ROOT, PtyRun, assert_midi_only, base_env, launch_pipe, require

FIELDS = ("schema_version", "role", "pid", "seq", "elapsed_ns", "event", "payload")


def read_logs(directory: pathlib.Path) -> dict[str, list[dict[str, object]]]:
    result = {}
    names = ("parent.jsonl", "editor-main.jsonl", "editor-ipc.jsonl")
    require(stat.S_IMODE(directory.stat().st_mode) == 0o700, f"diagnostics directory mode is not 0700: {oct(stat.S_IMODE(directory.stat().st_mode))}")
    require(set(item.name for item in directory.iterdir()) == set(names), f"unexpected diagnostic role files: {list(directory.iterdir())}")
    for name in names:
        path = directory / name
        require(path.is_file(), f"missing diagnostic role file: {path}")
        require(stat.S_IMODE(path.stat().st_mode) == 0o600, f"diagnostic file mode is not 0600: {path}")
        require(path.stat().st_size <= 16 * 1024 * 1024, f"diagnostics file exceeded 16 MiB: {path}")
        encoded_lines = path.read_bytes().splitlines()
        require(all(len(line) + 1 <= 32 * 1024 for line in encoded_lines), f"oversized record in {path}")
        result[name] = [json.loads(line) for line in encoded_lines]
        require(result[name], f"empty diagnostic role file: {path}")
        last = 0
        last_elapsed = -1
        for record in result[name]:
            require(set(record) == set(FIELDS), f"unexpected schema keys in {path}: {tuple(record)}")
            require(record["schema_version"] == 1, f"unexpected schema version: {record}")
            require(record["seq"] > last, f"non-increasing sequence in {path}")
            last = int(record["seq"])
            require(record["elapsed_ns"] >= last_elapsed, f"decreasing per-role monotonic time in {path}")
            last_elapsed = int(record["elapsed_ns"])
    return result


def save_attempt(path: pathlib.Path, *, terminal: bytes, midi: bytes, stderr: bytes = b"") -> None:
    path.mkdir(parents=True, exist_ok=False)
    (path / "terminal.raw").write_bytes(terminal)
    (path / "midi.raw").write_bytes(midi)
    (path / "stderr.raw").write_bytes(stderr)

def run_scope_flow(root: pathlib.Path) -> dict[str, object]:
    """Exercise the already accepted 100x100 hook-backed Scope fixture with diagnostics enabled."""
    from scope_live_regression import (
        HOOK,
        SELECTORS,
        command as scope_command,
        scope_status,
        set_pty_size,
        wait_for_panel,
        wait_for_sample,
        visible,
    )

    root.mkdir(parents=True, exist_ok=False)
    diagnostics = root / "diagnostics"
    commands: list[str] = []
    run = PtyRun("--ui-diagnostics", str(diagnostics), **{HOOK: "300"})
    started = time.monotonic()
    try:
        set_pty_size(run)
        run.wait_prompt()
        scope_command(run, SELECTORS, b"Scope selectors updated", commands)
        scope_command(run, "set lfo_main frequency_hz 1", b"lfo_main.frequency_hz=1", commands)
        scope_command(run, "watch on", b"observation watch on", commands)
        scope_command(run, "scope live", b"Scope live", commands)
        scope_command(run, "play", b"playing from sample", commands)
        wait_for_sample(run, 150, commands)
        live_before = wait_for_panel(run, 150, mode=b"live")
        baseline_revision = int(live_before[0].group(2))
        baseline_image = int(live_before[0].group(3))

        partial_start = len(run.terminal)
        commands.append("[partial input] sta held through sample-300 watch mutation")
        run.send(b"sta")
        run.wait_for(b"sample=300", start=partial_start)
        run.wait_for(b"change=Core(ParameterChanged", start=partial_start)
        watch_end = run.terminal.find(b"change=Core(ParameterChanged", partial_start)
        watch_end = run.terminal.find(b"\r\n", watch_end)
        require(watch_end >= 0, "sample-300 watch mutation had no line ending")
        redraw_start = watch_end + 2
        run.wait_for(b"> sta", start=redraw_start)
        held = wait_for_panel(
            run, 420, mode=b"live", minimum_image_id=baseline_image + 2,
            minimum_revision=baseline_revision + 2,
        )
        require(b"sta" in visible(bytes(run.terminal[redraw_start:])), "watch refresh lost held partial input")
        observed_revision = int(held[0].group(2))

        commands.append("[complete partial status] tus + Enter")
        completion_start = len(run.terminal)
        run.send(b"tus\r")
        run.wait_for(b"patch=", start=completion_start)
        completed_status = visible(bytes(run.terminal[completion_start:]))
        sample_match = re.search(rb"sample=(\d+) running=true", completed_status)
        require(sample_match is not None and int(sample_match.group(1)) >= 420,
                f"completed partial status preceded sample barrier: {completed_status[-1000:]!r}")
        run.wait_prompt()
        wait_for_sample(run, 420, commands)

        scope_command(run, "scope freeze", b"Scope frozen", commands)
        frozen = scope_status(run, commands)
        require(frozen["mode"] == "frozen", f"Scope freeze did not complete: {frozen}")
        scope_command(run, "scope resume", b"Scope live", commands)
        scope_command(run, "scope off", b"Scope off", commands)
        off = scope_status(run, commands)
        require(off["mode"] == "off", f"Scope Off did not complete: {off}")
        scope_command(run, "pause", b"paused at sample", commands)
        commands.append("quit")
        run.send(b"quit\r")
        code, terminal, midi = run.finish(timeout=35)
        (root / "terminal.raw").write_bytes(terminal)
        (root / "midi.stdout").write_bytes(midi)
        (root / "commands.txt").write_text("\n".join(commands) + "\n")
        require(code == 0, f"100x100 Scope flow exited {code}: {terminal[-1600:]!r}")
        require(termios.tcgetattr(run.master) == run.baseline, "100x100 Scope flow did not restore full PTY termios")
        midi_rows = assert_midi_only(midi, nonempty=True)

        logs = read_logs(diagnostics)
        parent_startup = next(r for r in logs["parent.jsonl"] if r["event"] == "startup")
        editor_startup = next(r for r in logs["editor-main.jsonl"] if r["event"] == "startup")
        require(parent_startup["payload"]["environment"]["TERM"]["value"] == "xterm-256color",
                "TTY parent TERM did not match the test terminal")
        require(editor_startup["payload"]["environment"]["TERM"]["value"] == "dumb",
                "TTY editor helper did not preserve the forced TERM=dumb policy")
        parent_desired = [r for r in logs["parent.jsonl"] if r["event"] == "scope_enqueue_desired"]
        wire_done = [r for r in logs["parent.jsonl"] if r["event"] == "scope_wire_frame_completed"]
        child_received = [r for r in logs["editor-ipc.jsonl"] if r["event"] == "scope_received"]
        child_accepted = [r for r in logs["editor-ipc.jsonl"]
                          if r["event"] == "scope_apply_result" and r["payload"]["result"] == "accepted"]
        panel_events = [r for r in logs["editor-main.jsonl"] if r["event"] == "scope_prompt_panel_requested"]
        joined = []
        for accepted in child_accepted:
            metadata = accepted["payload"]
            if metadata["image_id"] is None:
                continue
            identity = (metadata["revision"], metadata["image_id"])
            desired = next((r for r in parent_desired
                            if (r["payload"]["revision"], r["payload"]["image_id"]) == identity), None)
            wire = next((r for r in wire_done
                         if (r["payload"]["revision"], r["payload"]["image_id"]) == identity), None)
            received = next((r for r in child_received
                             if (r["payload"]["revision"], r["payload"]["image_id"]) == identity), None)
            panel = next((r for r in panel_events
                          if re.search(
                              rf"scope mode=(?:live|frozen) revision={identity[0]} image_id={identity[1]}",
                              r["payload"]["text"],
                          )), None)
            require(desired is not None and wire is not None and received is not None and panel is not None,
                    f"accepted image {identity} lacked desired/wire/receipt/prompt correlation")
            body = desired["payload"]["body"]
            require(received["payload"]["body"] == body, f"Scope body changed in IPC for {identity}")
            text = panel["payload"]["text"]
            panel_body = text.split("\n", 3)[3]
            require(panel_body == body, f"formatted requested panel body diverged for {identity}")
            joined.append({"revision": identity[0], "image_id": identity[1], "exact_body": True})
        require(joined, "no accepted image correlated through desired, wire, receipt and prompt")
        full_body = next((item["payload"]["body"] for item in parent_desired
                          if item["payload"]["body"]
                          and all(signal in item["payload"]["body"] for signal in (
                              "lfo_main.bipolar_out", "clock_main.pulse", "tm_main.note", "tm_main.note_valid"
                          ))
                          and "axis=" in item["payload"]["body"]), None)
        require(full_body is not None, "no requested exact body contained all four selected signal panels")

        queued_acks = [r for r in logs["editor-main.jsonl"] if r["event"] == "protected_paint_ack_queued"]
        received_acks = [r for r in logs["parent.jsonl"] if r["event"] == "protected_paint_ack_received"]
        ack_ids = {r["payload"]["request_id"] for r in received_acks}
        require(queued_acks and any(r["payload"]["request_id"] in ack_ids for r in queued_acks),
                "no protected ACK queued/received id correlation")
        require(any(r["event"] == "renderer_progress_published" for r in logs["editor-main.jsonl"]),
                "renderer progress was not published")
        require(any(r["event"] == "renderer_progress_received" for r in logs["parent.jsonl"]),
                "renderer progress was not received")
        require(any(r["event"] == "termios_restore_verify" and r["payload"]["result"] == "verified"
                    for r in logs["parent.jsonl"]), "termios restore/verify was not recorded")
        require(any(r["event"] == "editor_child_exit_observed" and r["payload"]["success"]
                    for r in logs["parent.jsonl"]), "successful editor exit was not recorded")

        role_stats = {
            name: {
                "bytes": (diagnostics / name).stat().st_size,
                "records": len(rows),
                "limit_bytes": 16 * 1024 * 1024,
            }
            for name, rows in logs.items()
        }
        receipt = {
            "case": "hook-backed 100x100 live Scope flow",
            "commands": commands,
            "held_partial_input": "sta",
            "live_revision_before": baseline_revision,
            "live_revision_after": observed_revision,
            "correlated_scope_images": joined,
            "protected_ack_count": len(queued_acks),
            "renderer_progress_published": sum(r["event"] == "renderer_progress_published" for r in logs["editor-main.jsonl"]),
            "renderer_progress_received": sum(r["event"] == "renderer_progress_received" for r in logs["parent.jsonl"]),
            "termios_verified": True,
            "role_file_stats": role_stats,
            "midi_rows": midi_rows,
            "exit": code,
            "duration_seconds": round(time.monotonic() - started, 3),
            "limitations": ["requested prompt panel is not proof of final screen cells or human receipt"],
        }
        (root / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
        return receipt
    except BaseException as error:
        if not (root / "terminal.raw").exists():
            (root / "terminal.raw").write_bytes(bytes(run.terminal))
            (root / "midi.stdout").write_bytes(bytes(run.trace))
        (root / "failure.txt").write_text(f"{type(error).__name__}: {error}\n")
        raise
    finally:
        run.close()



def stdin_geometry(logs: dict[str, list[dict[str, object]]], role: str) -> list[dict[str, object]]:
    geometry = []
    for record in logs[role]:
        if record["event"] == "startup":
            geometry.append(record["payload"]["stdin_geometry"])
        elif record["event"] == "geometry_changed" and record["payload"].get("stream") == "stdin":
            geometry.append(record["payload"]["geometry"])
    return geometry


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--artifacts", type=pathlib.Path, required=True)
    args = parser.parse_args()
    args.artifacts.mkdir(parents=True, exist_ok=False)
    manifest: dict[str, object] = {
        "binary": str(BINARY),
        "patch": str(PATCH),
        "source": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], check=True, capture_output=True, text=True).stdout.strip(),
        "term": "xterm-256color",
        "cases": [],
    }

    default_dir = args.artifacts / "disabled-diagnostics"
    run = launch_pipe(b"status\nquit\n")
    save_attempt(default_dir, terminal=b"", midi=run.stdout, stderr=run.stderr)
    require(run.returncode == 0, f"default pipe failed ({run.returncode}): {run.stderr[-1000:]!r}")
    assert_midi_only(run.stdout, nonempty=False)
    require(not list(args.artifacts.glob("disabled-diagnostics/**/parent.jsonl")), "default-off run created diagnostic files")
    manifest["cases"].append({"case": "default_off_pipe", "returncode": run.returncode, "midi_rows": 0})

    negative_dir = args.artifacts / "startup-negatives"
    negative_dir.mkdir(parents=True)
    existing = negative_dir / "existing"
    existing.mkdir(mode=0o700)
    rejected = subprocess.run(
        [str(BINARY), "--patch", str(PATCH), "--ui-diagnostics", str(existing)],
        input=b"quit\n", stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        env=base_env(), timeout=10, check=False,
    )
    (negative_dir / "existing.stderr.raw").write_bytes(rejected.stderr)
    require(rejected.returncode != 0, "existing diagnostics directory was accepted")
    require(list(existing.iterdir()) == [], "existing diagnostics directory was modified")
    symlink_target = negative_dir / "symlink-target"
    symlink_target.mkdir(mode=0o700)
    symlink = negative_dir / "symlink"
    symlink.symlink_to(symlink_target, target_is_directory=True)
    rejected_link = subprocess.run(
        [str(BINARY), "--patch", str(PATCH), "--ui-diagnostics", str(symlink)],
        input=b"quit\n", stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        env=base_env(), timeout=10, check=False,
    )
    (negative_dir / "symlink.stderr.raw").write_bytes(rejected_link.stderr)
    require(rejected_link.returncode != 0, "symlink diagnostics target was accepted")
    require(list(symlink_target.iterdir()) == [], "existing symlink target was followed or modified")
    require(subprocess.run([str(BINARY), "--list-outputs", "--ui-diagnostics", str(negative_dir / "invalid")],
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=base_env(), timeout=10).returncode != 0,
            "diagnostics were accepted in list mode")
    manifest["cases"].append({"case": "startup_negatives", "existing_directory_rejected": True,
                              "existing_symlink_rejected": True, "list_mode_conflict_rejected": True})

    pipe_dir = args.artifacts / "enabled-pipe"
    diagnostics = pipe_dir / "diagnostics"
    pipe_dir.mkdir(parents=True)
    commands = b"scope live\nscope status\nscope off\nstatus\nquit\n"
    env = base_env(OXURACK_DIAGNOSTICS_SENTINEL="must-not-appear")
    pipe = subprocess.run(
        [str(BINARY), "--patch", str(PATCH), "--ui-diagnostics", str(diagnostics)],
        input=commands, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env, timeout=35, check=False,
    )
    (pipe_dir / "terminal.raw").write_bytes(b"")
    (pipe_dir / "midi.raw").write_bytes(pipe.stdout)
    (pipe_dir / "stderr.raw").write_bytes(pipe.stderr)
    require(pipe.returncode == 0, f"enabled pipe failed ({pipe.returncode}): {pipe.stderr[-1200:]!r}")
    midi_rows = assert_midi_only(pipe.stdout, nonempty=False)
    logs = read_logs(diagnostics)
    for name, role_rows in logs.items():
        startup = next(record for record in role_rows if record["event"] == "startup")
        require(startup["payload"]["stdin_tty"] is False, f"pipe {name} falsely claimed stdin TTY")
        require(startup["payload"]["stdin_geometry"]["error"] is not None,
                f"pipe {name} omitted its failed stdin geometry observation")
    parent_env = next(record for record in logs["parent.jsonl"] if record["event"] == "startup")["payload"]["environment"]
    editor_env = next(record for record in logs["editor-main.jsonl"] if record["event"] == "startup")["payload"]["environment"]
    require(parent_env["TERM"]["value"] == "xterm-256color", f"parent TERM was not recorded: {parent_env}")
    require(editor_env["TERM"]["value"] == parent_env["TERM"]["value"],
            f"pipe helper did not inherit parent TERM: parent={parent_env}, editor={editor_env}")
    all_text = "\n".join(json.dumps(record, sort_keys=True) for role in logs.values() for record in role)
    require("must-not-appear" not in all_text, "secret sentinel leaked into diagnostics")
    parent_scope = [r for r in logs["parent.jsonl"] if r["event"] == "scope_enqueue_desired"]
    child_scope = [r for r in logs["editor-ipc.jsonl"] if r["event"] == "scope_received"]
    require(parent_scope and child_scope, "scope request/receipt evidence missing")
    require(any(p["payload"]["revision"] == c["payload"]["revision"] for p in parent_scope for c in child_scope),
            "no existing Scope revision correlates from parent request to child receipt")
    manifest["cases"].append({"case": "enabled_pipe", "returncode": pipe.returncode, "midi_rows": midi_rows,
                              "role_record_counts": {key: len(value) for key, value in logs.items()},
                              "scope_parent_requests": len(parent_scope), "scope_child_receipts": len(child_scope)})

    tty_dir = args.artifacts / "enabled-tty"
    tty_dir.mkdir(parents=True)
    diag_tty = tty_dir / "diagnostics"
    pty = PtyRun("--ui-diagnostics", str(diag_tty))
    try:
        fcntl.ioctl(pty.master, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
        pty.wait_prompt()
        pty.send(b'scope-select [("lfo_main","bipolar_out"),("clock_main","pulse"),("tm_main","note"),("tm_main","note_valid")]\r')
        pty.wait_prompt()
        pty.send(b"scope live\r")
        pty.wait_prompt()
        pty.send(b"status\r")
        pty.wait_for(b"patch=", timeout=35)
        pty.wait_prompt()
        fcntl.ioctl(pty.master, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        pty.send(b"status\r")
        pty.wait_for(b"patch=", timeout=35)
        pty.wait_prompt()
        pty.send(b"quit\r")
        code, terminal, midi = pty.finish(timeout=35)
        save_attempt(tty_dir / "raw", terminal=terminal, midi=midi)
    finally:
        if not (tty_dir / "raw").exists():
            save_attempt(tty_dir / "raw", terminal=bytes(pty.terminal), midi=bytes(pty.trace))
        pty.close()
    require(code == 0, f"enabled TTY failed ({code})")
    tty_logs = read_logs(diag_tty)
    geometry = stdin_geometry(tty_logs, "editor-main.jsonl")
    require(any(g.get("rows") == 24 and g.get("cols") == 80 for g in geometry), f"initial geometry missing: {geometry}")
    require(any(g.get("rows") == 40 and g.get("cols") == 120 for g in geometry), f"resized geometry missing: {geometry}")
    midi_rows = assert_midi_only(midi, nonempty=False)
    manifest["cases"].append({"case": "enabled_tty_resize", "returncode": code, "midi_rows": midi_rows,
                              "observed_stdin_geometry": geometry,
                              "term_policy": "inherited parent TERM; child remains existing dumb policy"})

    tty_off_dir = args.artifacts / "enabled-tty-scope-off"
    tty_off_dir.mkdir(parents=True)
    off_diag = tty_off_dir / "diagnostics"
    tty_off = PtyRun("--ui-diagnostics", str(off_diag))
    try:
        fcntl.ioctl(tty_off.master, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
        tty_off.wait_prompt()
        tty_off.send(b"status\r")
        tty_off.wait_for(b"patch=", timeout=35)
        tty_off.wait_prompt()
        fcntl.ioctl(tty_off.master, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        tty_off.send(b"status\r")
        tty_off.wait_for(b"patch=", timeout=35)
        tty_off.wait_prompt()
        tty_off.send(b"quit\r")
        off_code, off_terminal, off_midi = tty_off.finish(timeout=35)
        save_attempt(tty_off_dir / "raw", terminal=off_terminal, midi=off_midi)
    finally:
        if not (tty_off_dir / "raw").exists():
            save_attempt(tty_off_dir / "raw", terminal=bytes(tty_off.terminal), midi=bytes(tty_off.trace))
        tty_off.close()
    require(off_code == 0, f"Scope-off TTY failed ({off_code})")
    off_logs = read_logs(off_diag)
    off_geometry = stdin_geometry(off_logs, "editor-main.jsonl")
    require(any(g.get("rows") == 24 and g.get("cols") == 80 for g in off_geometry), f"Scope-off prompt geometry missing: {off_geometry}")
    require(any(g.get("rows") == 40 and g.get("cols") == 120 for g in off_geometry), f"Scope-off resized geometry missing: {off_geometry}")
    manifest["cases"].append({"case": "enabled_tty_scope_off_resize", "returncode": off_code,
                              "observed_stdin_geometry": off_geometry})
    scope_flow = run_scope_flow(args.artifacts / "enabled-100x100-scope-flow")
    manifest["cases"].append(scope_flow)
    manifest["limitations"] = ["no attached Reedline painter snapshot or cursor anchor", "geometry is sampled at startup, prompt, IPC and serviced parent boundaries",
                               "no final-screen-cell, ANSI-completion, or human-receipt claim"]
    (args.artifacts / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps(manifest, indent=2))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except AssertionError as error:
        print(f"FAIL: {error}", file=sys.stderr)
        raise

