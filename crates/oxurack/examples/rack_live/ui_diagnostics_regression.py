#!/usr/bin/env python3
"""Public-entrypoint evidence for opt-in rack-live terminal diagnostics."""

from __future__ import annotations

import argparse
import copy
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


def _identity(payload: dict[str, object]) -> tuple[int, int]:
    return (int(payload["revision"]), int(payload["image_id"] or 0))


def _panel_shape(text: str) -> dict[str, object]:
    return {
        "byte_len": len(text.encode("utf-8")),
        "cr_count": text.count("\r"),
        "lf_count": text.count("\n"),
        "line_lengths": [len(line.encode("utf-8")) for line in text.splitlines()],
        "tab_count": text.count("\t"),
        "esc_count": text.count("\x1b"),
    }


def validate_scope_correlation(
    logs: dict[str, list[dict[str, object]]],
) -> dict[str, object]:
    """Validate causal transport for every receipt and exact text for every requested panel."""
    parent = logs["parent.jsonl"]
    ipc = logs["editor-ipc.jsonl"]
    main = logs["editor-main.jsonl"]
    desired = [r["payload"] for r in parent if r["event"] == "scope_enqueue_desired"]
    wire = [r["payload"] for r in parent if r["event"] == "scope_wire_frame_completed"]
    received = [r["payload"] for r in ipc if r["event"] == "scope_received"]
    outcomes = [r["payload"] for r in ipc if r["event"] == "scope_apply_result"]
    panels = [r["payload"] for r in main if r["event"] == "scope_prompt_panel_requested"]
    desired_by_id = {_identity(item): item for item in desired}
    wire_by_id = {_identity(item): item for item in wire}
    received_by_id = {_identity(item): item for item in received}
    outcomes_by_id = {_identity(item): item for item in outcomes}
    require(len(desired_by_id) == len(desired), "duplicate desired Scope identity")
    require(len(wire_by_id) == len(wire), "duplicate completed-wire Scope identity")
    require(len(received_by_id) == len(received), "duplicate child receipt Scope identity")

    for receipt in received:
        identity = _identity(receipt)
        target = desired_by_id.get(identity)
        completed = wire_by_id.get(identity)
        require(target is not None, f"child receipt {identity} has no parent desired update")
        require(completed is not None, f"child receipt {identity} has no completed parent wire frame")
        for field in (
            "revision", "image_id", "captured_sample", "captured_epoch", "current_epoch",
            "first_record", "current_first_record", "mode", "boundary_reason", "body",
        ):
            require(receipt.get(field) == target.get(field),
                    f"child receipt {identity} changed {field}")
        for field in ("revision", "image_id", "captured_sample", "current_epoch", "current_first_record", "carrier"):
            require(completed.get(field) == target.get(field),
                    f"completed wire {identity} changed {field}")
    for identity in received_by_id:
        require(identity in outcomes_by_id, f"child receipt {identity} has no apply outcome")
    accepted_ids = {
        identity for identity, outcome in outcomes_by_id.items()
        if outcome.get("result") == "accepted"
    }
    require(accepted_ids, "no child Scope update was accepted")
    require(accepted_ids.issubset(received_by_id), "accepted Scope update has no child receipt")

    requested_ids: set[tuple[int, int]] = set()
    live_requested_bodies: list[str] = []
    for panel in panels:
        text = str(panel["text"])
        lines = text.split("\n", 3)
        require(len(lines) == 4, "requested panel does not have the four-line metadata prefix")
        header = re.fullmatch(r"scope mode=(live|frozen|off) revision=(\d+) image_id=(\d+)", lines[0])
        sample = re.fullmatch(r"sample=(\d+) captured_epoch=(\d+)", lines[1])
        state = re.fullmatch(r"epoch=(\d+) cut=(\d+) why=([a-z_]+) stale=(true|false)", lines[2])
        require(header is not None and sample is not None and state is not None,
                f"unparseable requested Scope panel metadata: {lines[:3]!r}")
        identity = (int(header.group(2)), int(header.group(3)))
        require(identity in accepted_ids, f"requested panel {identity} has no accepted update")
        target = desired_by_id[identity]
        require(target["mode"] != "off", f"Off mode cannot request a Scope panel {identity}")
        image_id = int(target["image_id"] or 0)
        require(identity[1] == image_id, f"requested panel {identity} has unknown image identity")
        require(header.group(1) == target["mode"], f"requested panel {identity} changed mode")
        expected_sample = int(target["captured_sample"] or 0)
        captured_epoch = target["captured_epoch"]
        expected_captured_epoch = int(
            target["current_epoch"] if captured_epoch is None else captured_epoch
        )
        expected_stale = "true" if captured_epoch is not None and captured_epoch != target["current_epoch"] else "false"
        require((int(sample.group(1)), int(sample.group(2))) == (expected_sample, expected_captured_epoch),
                f"requested panel {identity} changed sample metadata")
        require((int(state.group(1)), int(state.group(2)), state.group(3), state.group(4)) == (
            int(target["current_epoch"]), int(target["current_first_record"]),
            target["boundary_reason"], expected_stale,
        ), f"requested panel {identity} changed current boundary metadata")
        expected_body = target["body"] if target["body"] is not None else "Scope awaiting capture\n"
        require(lines[3] == expected_body, f"requested panel body diverged for {identity}")
        for key, expected in _panel_shape(text).items():
            require(panel.get(key) == expected, f"requested panel {identity} has incorrect {key}")
        requested_ids.add(identity)
        if target["mode"] == "live" and target["body"]:
            live_requested_bodies.append(str(target["body"]))

    require(panels, "no Scope prompt panels were actually requested")
    selectors = ("lfo_main.bipolar_out", "clock_main.pulse", "tm_main.note", "tm_main.note_valid")
    require(any("axis=" in body and all(name in body for name in selectors) for body in live_requested_bodies),
            "no requested live panel contains the four selected lanes and sample axis")
    require(any(
        target.get("carrier") == "protected_fence" and target.get("mode") == "frozen"
        and identity in accepted_ids
        for identity, target in desired_by_id.items()
    ), "no accepted frozen protected-fence update was observed")
    accepted_unrequested = sorted(
        [list(identity) for identity in accepted_ids if identity[1] and identity not in requested_ids]
    )
    return {
        "accepted_transport_identities": len(accepted_ids),
        "requested_panel_records": len(panels),
        "requested_panel_identities": len(requested_ids),
        "accepted_image_not_requested": accepted_unrequested,
    }


def _control_logs() -> dict[str, list[dict[str, object]]]:
    body = "axis=0..1\nlfo_main.bipolar_out\nclock_main.pulse\ntm_main.note\ntm_main.note_valid\n"
    desired = []
    wire = []
    received = []
    outcomes = []
    panels = []
    updates = [
        (10, 10, "live", "scope_update"),
        (11, 11, "live", "scope_update"),
        (12, 12, "frozen", "protected_fence"),
    ]
    for revision, image_id, mode, carrier in updates:
        payload = {
            "revision": revision, "image_id": image_id, "captured_sample": image_id * 10,
            "captured_epoch": 1, "current_epoch": 1, "first_record": 0,
            "current_first_record": 0, "mode": mode, "boundary_reason": "select", "body": body,
            "carrier": carrier,
        }
        desired.append({"event": "scope_enqueue_desired", "payload": payload})
        wire.append({"event": "scope_wire_frame_completed", "payload": {
            key: payload[key] for key in ("revision", "image_id", "captured_sample", "current_epoch", "current_first_record", "carrier")
        }})
        received.append({"event": "scope_received", "payload": {k: payload[k] for k in (
            "revision", "image_id", "captured_sample", "captured_epoch", "current_epoch", "first_record",
            "current_first_record", "mode", "boundary_reason", "body",
        )}})
        outcomes.append({"event": "scope_apply_result", "payload": {"revision": revision, "image_id": image_id, "result": "accepted"}})
        if image_id != 10:
            text = (
                f"scope mode={mode} revision={revision} image_id={image_id}\n"
                f"sample={image_id * 10} captured_epoch=1\nepoch=1 cut=0 why=select stale=false\n{body}"
            )
            panels.append({"event": "scope_prompt_panel_requested", "payload": {"text": text, **_panel_shape(text)}})
    return {
        "parent.jsonl": desired + wire,
        "editor-ipc.jsonl": received + outcomes,
        "editor-main.jsonl": panels,
    }


def _append_control_update(
    logs: dict[str, list[dict[str, object]]],
    *,
    revision: int,
    image_id: int | None,
    mode: str,
    carrier: str,
    captured_sample: int | None,
    captured_epoch: int | None,
    current_epoch: int,
    body: str | None,
    panel_text: str | None = None,
) -> None:
    payload = {
        "revision": revision,
        "image_id": image_id,
        "captured_sample": captured_sample,
        "captured_epoch": captured_epoch,
        "current_epoch": current_epoch,
        "first_record": 0,
        "current_first_record": 0,
        "mode": mode,
        "boundary_reason": "select",
        "body": body,
        "carrier": carrier,
    }
    logs["parent.jsonl"].append({"event": "scope_enqueue_desired", "payload": payload})
    logs["parent.jsonl"].append({"event": "scope_wire_frame_completed", "payload": {
        key: payload[key] for key in (
            "revision", "image_id", "captured_sample", "current_epoch", "current_first_record", "carrier"
        )
    }})
    logs["editor-ipc.jsonl"].append({"event": "scope_received", "payload": {
        key: payload[key] for key in (
            "revision", "image_id", "captured_sample", "captured_epoch", "current_epoch",
            "first_record", "current_first_record", "mode", "boundary_reason", "body",
        )
    }})
    logs["editor-ipc.jsonl"].append({"event": "scope_apply_result", "payload": {
        "revision": revision, "image_id": image_id, "result": "accepted"
    }})
    if panel_text is not None:
        logs["editor-main.jsonl"].append({
            "event": "scope_prompt_panel_requested",
            "payload": {"text": panel_text, **_panel_shape(panel_text)},
        })


def correlation_controls() -> dict[str, object]:
    valid = validate_scope_correlation(_control_logs())
    require(valid["accepted_image_not_requested"] == [[10, 10]],
            "valid latest-slot coalescing control did not report the older accepted image")

    epoch_zero = _control_logs()
    frozen_desired = next(
        row["payload"] for row in epoch_zero["parent.jsonl"]
        if row["event"] == "scope_enqueue_desired" and _identity(row["payload"]) == (12, 12)
    )
    frozen_receipt = next(
        row["payload"] for row in epoch_zero["editor-ipc.jsonl"]
        if row["event"] == "scope_received" and _identity(row["payload"]) == (12, 12)
    )
    frozen_desired["captured_epoch"] = 0
    frozen_receipt["captured_epoch"] = 0
    frozen_panel = next(
        row["payload"] for row in epoch_zero["editor-main.jsonl"]
        if "revision=12 image_id=12" in row["payload"]["text"]
    )
    frozen_panel["text"] = frozen_panel["text"].replace(
        "sample=120 captured_epoch=1\n", "sample=120 captured_epoch=0\n", 1
    ).replace("stale=false", "stale=true", 1)
    frozen_panel.update(_panel_shape(frozen_panel["text"]))
    validate_scope_correlation(epoch_zero)

    def reject(logs: dict[str, list[dict[str, object]]], label: str) -> None:
        try:
            validate_scope_correlation(logs)
        except AssertionError:
            return
        raise AssertionError(f"{label} was accepted")

    counterfeit_epoch = copy.deepcopy(epoch_zero)
    counterfeit_panel = next(
        row["payload"] for row in counterfeit_epoch["editor-main.jsonl"]
        if "revision=12 image_id=12" in row["payload"]["text"]
    )
    counterfeit_panel["text"] = counterfeit_panel["text"].replace(
        "sample=120 captured_epoch=0\n", "sample=120 captured_epoch=1\n", 1
    ).replace("stale=true", "stale=false", 1)
    counterfeit_panel.update(_panel_shape(counterfeit_panel["text"]))
    reject(counterfeit_epoch, "counterfeit captured epoch for frozen image")

    awaiting = _control_logs()
    awaiting_text = (
        "scope mode=live revision=13 image_id=0\n"
        "sample=0 captured_epoch=2\n"
        "epoch=2 cut=0 why=select stale=false\n"
        "Scope awaiting capture\n"
    )
    _append_control_update(
        awaiting, revision=13, image_id=None, mode="live", carrier="scope_update",
        captured_sample=None, captured_epoch=None, current_epoch=2, body=None,
        panel_text=awaiting_text,
    )
    validate_scope_correlation(awaiting)

    off_without_panel = _control_logs()
    _append_control_update(
        off_without_panel, revision=13, image_id=None, mode="off", carrier="scope_update",
        captured_sample=None, captured_epoch=None, current_epoch=2, body=None,
    )
    validate_scope_correlation(off_without_panel)
    off_with_panel = copy.deepcopy(off_without_panel)
    fabricated_off_text = (
        "scope mode=off revision=13 image_id=0\n"
        "sample=0 captured_epoch=2\n"
        "epoch=2 cut=0 why=select stale=false\n"
        "Scope awaiting capture\n"
    )
    off_with_panel["editor-main.jsonl"].append({
        "event": "scope_prompt_panel_requested",
        "payload": {"text": fabricated_off_text, **_panel_shape(fabricated_off_text)},
    })
    reject(off_with_panel, "fabricated Off panel")
    missing_wire = _control_logs()
    missing_wire["parent.jsonl"] = [r for r in missing_wire["parent.jsonl"]
                                    if not (r["event"] == "scope_wire_frame_completed"
                                            and _identity(r["payload"]) == (10, 10))]
    try:
        validate_scope_correlation(missing_wire)
    except AssertionError:
        pass
    else:
        raise AssertionError("missing wire for an unrequested accepted image was accepted")
    corrupt_body = _control_logs()
    corrupt_body["editor-main.jsonl"][0]["payload"]["text"] += "corrupted\n"
    try:
        validate_scope_correlation(corrupt_body)
    except AssertionError:
        pass
    else:
        raise AssertionError("corrupted requested panel body was accepted")
    no_panels = _control_logs()
    no_panels["editor-main.jsonl"] = []
    try:
        validate_scope_correlation(no_panels)
    except AssertionError:
        pass
    else:
        raise AssertionError("empty requested-panel population was accepted")
    unknown = _control_logs()
    unknown_panel = copy.deepcopy(unknown["editor-main.jsonl"][0])
    unknown_panel["payload"]["text"] = unknown_panel["payload"]["text"].replace("revision=11", "revision=99")
    unknown["editor-main.jsonl"].append(unknown_panel)
    try:
        validate_scope_correlation(unknown)
    except AssertionError:
        pass
    else:
        raise AssertionError("unknown requested identity was accepted")
    return {
        "valid_accepted_but_unrequested": "pass",
        "missing_unrequested_wire": "rejected",
        "corrupt_requested_body": "rejected",
        "empty_requested_panels": "rejected",
        "unknown_requested_identity": "rejected",
        "valid_frozen_captured_epoch_zero_stale": "pass",
        "counterfeit_frozen_captured_epoch": "rejected",
        "valid_absent_image_awaiting_capture": "pass",
        "accepted_off_without_panel": "pass",
        "fabricated_off_panel": "rejected",
        "fixture": "synthesized finite controls only; no mutation of preserved raw logs",
    }


def termios_observation(run: PtyRun) -> dict[str, object]:
    try:
        matches = termios.tcgetattr(run.master) == run.baseline
        return {"verified": matches, "error": None}
    except OSError as error:
        return {"verified": None, "error": f"{type(error).__name__}: {error}"}


def observed_resize(geometry: list[dict[str, object]]) -> bool:
    first_size = next((i for i, item in enumerate(geometry)
                       if item.get("rows") == 24 and item.get("cols") == 80), None)
    second_size = next((i for i, item in enumerate(geometry)
                        if item.get("rows") == 40 and item.get("cols") == 120), None)
    return first_size is not None and second_size is not None and first_size < second_size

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
        termios_result = termios_observation(run)
        (root / "process-result.json").write_text(json.dumps({
            "exit": code,
            "termios_restore_verified": termios_result["verified"],
            "termios_error": termios_result["error"],
            "midi_bytes": len(midi),
        }, indent=2) + "\n")
        require(code == 0, f"100x100 Scope flow exited {code}: {terminal[-1600:]!r}")
        require(termios_result["verified"] is True,
                f"100x100 Scope flow did not restore full PTY termios: {termios_result}")
        midi_rows = assert_midi_only(midi, nonempty=True)

        logs = read_logs(diagnostics)
        parent_startup = next(r for r in logs["parent.jsonl"] if r["event"] == "startup")
        editor_startup = next(r for r in logs["editor-main.jsonl"] if r["event"] == "startup")
        require(parent_startup["payload"]["environment"]["TERM"]["value"] == "xterm-256color",
                "TTY parent TERM did not match the test terminal")
        require(editor_startup["payload"]["environment"]["TERM"]["value"] == "dumb",
                "TTY editor helper did not preserve the forced TERM=dumb policy")
        correlation = validate_scope_correlation(logs)

        queued_acks = [r for r in logs["editor-main.jsonl"] if r["event"] == "protected_paint_ack_queued"]
        received_acks = [r for r in logs["parent.jsonl"] if r["event"] == "protected_paint_ack_received"]
        queued_ack_ids = {r["payload"]["request_id"] for r in queued_acks}
        received_ack_ids = {r["payload"]["request_id"] for r in received_acks}
        require(queued_ack_ids and queued_ack_ids == received_ack_ids,
                f"protected ACK identities differ: queued={sorted(queued_ack_ids)}, received={sorted(received_ack_ids)}")
        published_progress = {r["payload"]["progress_epoch"] for r in logs["editor-main.jsonl"]
                             if r["event"] == "renderer_progress_published"}
        received_progress = {r["payload"]["progress_epoch"] for r in logs["parent.jsonl"]
                             if r["event"] == "renderer_progress_received"}
        require(received_progress and received_progress.issubset(published_progress),
                f"received renderer progress lacks publication: {sorted(received_progress - published_progress)}")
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
            "correlation": correlation,
            "protected_ack_count": len(queued_acks),
            "renderer_progress_published": sum(r["event"] == "renderer_progress_published" for r in logs["editor-main.jsonl"]),
            "renderer_progress_received": sum(r["event"] == "renderer_progress_received" for r in logs["parent.jsonl"]),
            "termios_verified": termios_result["verified"],
            "role_file_stats": role_stats,
            "midi_rows": midi_rows,
            "exit": code,
            "duration_seconds": round(time.monotonic() - started, 3),
            "limitations": ["requested prompt panel is not proof of final screen cells or human receipt"],
        }
        receipt["protected_ack_queued_ids"] = sorted(queued_ack_ids)
        receipt["protected_ack_received_ids"] = sorted(received_ack_ids)
        receipt["renderer_progress_published_epochs"] = sorted(published_progress)
        receipt["renderer_progress_received_epochs"] = sorted(received_progress)
        receipt["termios_result"] = termios_result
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
    controls = correlation_controls()
    (args.artifacts / "correlation-controls.json").write_text(json.dumps(controls, indent=2) + "\n")
    manifest["correlation_controls"] = controls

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
    startup_error = rejected.stderr.decode("utf-8", errors="replace")
    require("create diagnostics directory" in startup_error and str(existing) in startup_error,
            f"existing-directory failure omitted operation/path context: {startup_error!r}")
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
    symlink_error = rejected_link.stderr.decode("utf-8", errors="replace")
    require("create diagnostics directory" in symlink_error and str(symlink) in symlink_error,
            f"symlink failure omitted operation/path context: {symlink_error!r}")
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
        before_first_status = len(pty.terminal)
        pty.send(b"status\r")
        pty.wait_for(b"patch=", start=before_first_status, timeout=35)
        pty.wait_prompt()
        fcntl.ioctl(pty.master, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        before_resized_status = len(pty.terminal)
        pty.send(b"status\r")
        pty.wait_for(b"patch=", start=before_resized_status, timeout=35)
        pty.wait_prompt()
        pty.send(b"quit\r")
        code, terminal, midi = pty.finish(timeout=35)
        save_attempt(tty_dir / "raw", terminal=terminal, midi=midi)
        termios_result = termios_observation(pty)
        (tty_dir / "process-result.json").write_text(json.dumps({
            "exit": code, "termios_restore_verified": termios_result["verified"],
            "termios_error": termios_result["error"], "midi_bytes": len(midi),
        }, indent=2) + "\n")
    finally:
        if not (tty_dir / "raw").exists():
            save_attempt(tty_dir / "raw", terminal=bytes(pty.terminal), midi=bytes(pty.trace))
        pty.close()
    require(code == 0, f"enabled TTY failed ({code})")
    tty_logs = read_logs(diag_tty)
    geometry = stdin_geometry(tty_logs, "editor-main.jsonl")
    require(observed_resize(geometry), f"chronological 24x80 then 40x120 geometry missing: {geometry}")
    require(termios_result["verified"] is True, f"enabled TTY did not restore full termios: {termios_result}")
    midi_rows = assert_midi_only(midi, nonempty=False)
    manifest["cases"].append({"case": "enabled_tty_resize", "returncode": code, "midi_rows": midi_rows,
                              "observed_stdin_geometry": geometry,
                              "termios_restore_verified": termios_result["verified"],
                              "term_policy": "inherited parent TERM; child remains existing dumb policy"})

    tty_off_dir = args.artifacts / "enabled-tty-scope-off"
    tty_off_dir.mkdir(parents=True)
    off_diag = tty_off_dir / "diagnostics"
    tty_off = PtyRun("--ui-diagnostics", str(off_diag))
    try:
        fcntl.ioctl(tty_off.master, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))
        tty_off.wait_prompt()
        before_first_status = len(tty_off.terminal)
        tty_off.send(b"status\r")
        tty_off.wait_for(b"patch=", start=before_first_status, timeout=35)
        tty_off.wait_prompt()
        fcntl.ioctl(tty_off.master, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        before_resized_status = len(tty_off.terminal)
        tty_off.send(b"status\r")
        tty_off.wait_for(b"patch=", start=before_resized_status, timeout=35)
        tty_off.wait_prompt()
        tty_off.send(b"quit\r")
        off_code, off_terminal, off_midi = tty_off.finish(timeout=35)
        save_attempt(tty_off_dir / "raw", terminal=off_terminal, midi=off_midi)
        off_termios_result = termios_observation(tty_off)
        (tty_off_dir / "process-result.json").write_text(json.dumps({
            "exit": off_code, "termios_restore_verified": off_termios_result["verified"],
            "termios_error": off_termios_result["error"], "midi_bytes": len(off_midi),
        }, indent=2) + "\n")
    finally:
        if not (tty_off_dir / "raw").exists():
            save_attempt(tty_off_dir / "raw", terminal=bytes(tty_off.terminal), midi=bytes(tty_off.trace))
        tty_off.close()
    require(off_code == 0, f"Scope-off TTY failed ({off_code})")
    off_logs = read_logs(off_diag)
    off_geometry = stdin_geometry(off_logs, "editor-main.jsonl")
    require(observed_resize(off_geometry), f"Scope-off chronological 24x80 then 40x120 geometry missing: {off_geometry}")
    require(off_termios_result["verified"] is True,
            f"Scope-off TTY did not restore full termios: {off_termios_result}")
    manifest["cases"].append({"case": "enabled_tty_scope_off_resize", "returncode": off_code,
                              "observed_stdin_geometry": off_geometry,
                              "termios_restore_verified": off_termios_result["verified"]})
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

