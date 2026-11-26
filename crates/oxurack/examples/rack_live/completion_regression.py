#!/usr/bin/env python3
"""Real-TTY completion, editing, freshness, watch, and stream checks."""

from __future__ import annotations

import os
import pathlib
import re
import time

from pty_regression import ANSI, PATCH, WATCHDOG, PtyRun, assert_midi_only, require


def visible(data: bytes) -> bytes:
    return ANSI.sub(b"", data).replace(b"\x1b7", b"").replace(b"\x1b8", b"")


def numeric_option_painted(data: bytes, candidate: bytes) -> bool:
    if not candidate or not candidate.isdigit():
        return False
    option = rb">" + re.escape(candidate) + rb"(?: {2,}|(?=\r?\n|$))"
    return re.search(option, visible(data)) is not None


def wait_numeric_option(run: PtyRun, candidate: bytes, start: int) -> None:
    deadline = time.monotonic() + WATCHDOG
    while time.monotonic() < deadline:
        run.pump(0.025)
        if numeric_option_painted(bytes(run.terminal[start:]), candidate):
            return
        if run.process.poll() is not None:
            break
    raise AssertionError(
        f"visible numeric option >{candidate!r} did not arrive: "
        f"exited={run.process.poll()} terminal_tail={bytes(run.terminal[-1200:])!r}"
    )


def assert_numeric_option_controls() -> None:
    ansi_digits = b"\x1b[0m\x1b[24;1H\x1b[0m"
    require(not numeric_option_painted(ansi_digits, b"0"), "ANSI digits alone satisfied numeric option readiness")

    typed_digits = b"[ready]> note history 1"
    require(not numeric_option_painted(typed_digits, b"1"), "typed command/prompt digit satisfied numeric option readiness")

    wrong_integer = b">10    "
    require(
        not numeric_option_painted(wrong_integer, b"1")
        and not numeric_option_painted(wrong_integer, b"0"),
        ">10 satisfied a different numeric option",
    )

    prior_menu = b">2    [ready]> "
    action_boundary = prior_menu.index(b"[ready]>")
    require(
        not numeric_option_painted(prior_menu[action_boundary:], b"2"),
        "pre-action highlighted option survived the numeric action boundary",
    )

    require(numeric_option_painted(b"\x1b[?25l\r\n>0       \x1b[0m", b"0"), "padded highlighted option >0 was not recognized")
    require(numeric_option_painted(b"\r\n>2       \x1b[0m", b"2"), "padded highlighted option >2 was not recognized")


def command(run: PtyRun, line: str, expected: bytes) -> None:
    start = len(run.terminal)
    run.send(line.encode("utf-8") + b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()


def choose(
    run: PtyRun,
    line: bytes,
    candidate: bytes,
    *,
    suffix: bytes = b"",
) -> int:
    start = len(run.terminal)
    run.send(line)
    if candidate.isdigit():
        numeric_start = len(run.terminal)
        run.send(b"\t")
        wait_numeric_option(run, candidate, numeric_start)
    else:
        run.send(b"\t")
        run.wait_for(candidate.upper(), start=start)
    run.send(b"\r")  # accept the highlighted menu item, without submitting
    if suffix:
        run.send(suffix)
    return start


def submit_selected(run: PtyRun, start: int, expected: bytes) -> None:
    before = visible(bytes(run.terminal[start:]))
    require(expected not in before, f"Tab/menu acceptance submitted before the final Enter: {before[-900:]!r}")
    run.send(b"\r")
    run.wait_for(expected, start=start)
    run.wait_prompt()


def choose_only_active_note(run: PtyRun, line: bytes) -> int:
    start = choose(run, line, b"2")
    shown = visible(bytes(run.terminal[start:]))
    require(re.search(rb"(?<![0-9])1(?![0-9])", shown) is None, f"deleted note ID 1 appeared in active-ID menu: {shown[-600:]!r}")
    return start


def assert_no_candidate(run: PtyRun, line: bytes, stale: bytes) -> None:
    start = len(run.terminal)
    run.send(line)
    run.send(b"\t")
    deadline = time.monotonic() + 0.2
    while time.monotonic() < deadline:
        run.pump(0.01)
    tail = visible(bytes(run.terminal[start:])).upper()
    require(stale.upper() not in tail, f"stale candidate {stale!r} remained visible: {tail[-500:]!r}")
    # The uncompleted text is still ordinary input and receives the normal parser diagnostic.
    run.send(b"\r")
    run.wait_for(b"usage:", start=start)
    run.wait_prompt()


def run() -> None:
    assert_numeric_option_controls()
    print("numeric menu readiness controls: 4 negative and 2 positive checks passed")
    run = PtyRun(OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE="300")
    try:
        run.wait_prompt()

        # README's documented one-candidate interaction: Tab selects, Enter accepts,
        # and only the following Enter submits the getter.
        start = choose(run, b"get tm_main inv", b"INVERSION_PROBABILITY")
        submit_selected(run, start, b"tm_main.inversion_probability=0.25")

        # Left and Backspace repair the partial parameter; mid-token Tab retains
        # the literal value suffix and executes only on the second Enter.
        start = len(run.terminal)
        run.send(b"set tm_main inversion_pX 0.5")
        run.send(b"\x1b[D" * 4)
        run.send(b"\x7f")
        run.send(b"\t")
        run.wait_for(b"INVERSION_PROBABILITY", start=start)
        run.send(b"\r")
        tail = visible(bytes(run.terminal[start:]))
        require(b"= 0.5" not in tail, "menu acceptance executed the mid-token set before submit")
        run.send(b"\r")
        run.wait_for(b"tm_main.inversion_probability=0.5", start=start)
        run.wait_prompt()

        start = len(run.terminal)
        run.send(b"get tm_main invX")
        run.send(b"\x7f\t")
        run.wait_for(b"INVERSION_PROBABILITY", start=start)
        run.send(b"\r")
        run.send(b"\r")
        run.wait_for(b"tm_main.inversion_probability=0.5", start=start)
        run.wait_prompt()

        # FullBuffer completion receives the text on both sides of the cursor;
        # selection replaces the entire wrong token while preserving later args.
        command(run, "set tm_main inversion_probability 0.25", b"tm_main.inversion_probability=0.25")
        start = choose(run, b"get tm_main invZZ" + b"\x1b[D" * 2, b"INVERSION_PROBABILITY")
        submit_selected(run, start, b"tm_main.inversion_probability=0.25")
        start = choose(run, b"set tm_main invZZ 0.375" + b"\x1b[D" * 8, b"INVERSION_PROBABILITY")
        submit_selected(run, start, b"tm_main.inversion_probability=0.375")
        command(run, "get tm_main inversion_probability", b"tm_main.inversion_probability=0.375")

        # The valid multibyte EM SPACE delimiter must not panic UTF-8 slicing;
        # both module and parameter are selected and the command is executable.
        start = len(run.terminal)
        run.send("get\u2003tm_m".encode("utf-8") + b"\t")
        run.wait_for(b"TM_MAIN", start=start)
        run.send(b"\r")
        run.send(b"inv\t")
        run.wait_for(b"INVERSION_PROBABILITY", start=start)
        run.send(b"\r")
        submit_selected(run, start, b"tm_main.inversion_probability=0.375")

        # Recalled history is an editable command: Up, insert 7 before the
        # final 5 in 0.5, submit as 0.75, then read it through a fresh getter.
        command(run, "set tm_main inversion_probability 0.5", b"tm_main.inversion_probability=0.5")
        start = len(run.terminal)
        run.send(b"\x1b[A")
        run.wait_for(b"set tm_main inversion_probability 0.5", start=start)
        run.send(b"\x1b[D7\r")
        run.wait_for(b"tm_main.inversion_probability=0.75", start=start)
        run.wait_prompt()
        command(run, "get tm_main inversion_probability", b"tm_main.inversion_probability=0.75")

        # Up/Down also restores the saved empty draft; assert the final prompt
        # is empty before starting the next command.
        start = len(run.terminal)
        run.send(b"\x1b[A")
        run.send(b"\x1b[B")
        run.pump(0.05)
        draft = visible(bytes(run.terminal[start:]))
        require(draft.rsplit(b"[ready]> ", 1)[-1].strip() == b"", f"Down did not restore the saved empty draft: {draft[-500:]!r}")
        command(run, "get tm_main inversion_probability", b"tm_main.inversion_probability=0.75")

        # Unpatch the live route by its actual occurrence, then rebuild it with
        # directional output/module/input completion and verify the owner result.
        start = len(run.terminal)
        run.send(b"unpatch clock_main pulse t\t")
        run.wait_for(b"TM_MAIN", start=start)
        run.send(b"\rcl\t")
        run.wait_for(b"CLOCK", start=start)
        run.send(b"\r")
        occurrence_start = len(run.terminal)
        run.send(b"\t")
        wait_numeric_option(run, b"0", occurrence_start)
        run.send(b"\r")  # accept the occurrence; the next Enter submits
        run.wait_for(b"unpatch clock_main pulse tm_main clock 0", start=start)
        accepted = visible(bytes(run.terminal[start:]))
        require(
            b"unpatch clock_main pulse tm_main clock 0" in accepted,
            f"Tab acceptance did not insert occurrence 0 into the complete unpatch command: {accepted[-900:]!r}",
        )
        submit_selected(run, start, b"disconnected occurrence 0")
        start = len(run.terminal)
        run.send(b"patch clock_main pu\t")
        run.wait_for(b"PULSE", start=start)
        run.send(b"\r")
        run.send(b"tm_main clo\t")
        run.wait_for(b"CLOCK", start=start)
        run.send(b"\r")
        run.send(b"\r")
        run.wait_for(b"connected occurrence 0", start=start)
        run.wait_prompt()

        # Complete a cable label's real occurrence and field, then read it back.
        start = choose(run, b"label set cable clock_main pulse tm_main clock ", b"0")
        run.send(b"ta\t")
        run.wait_for(b"TAGS", start=start)
        run.send(b"\r")
        run.send(b'["from-tab"]\r')
        run.wait_for(b"label updated", start=start)
        run.wait_prompt()
        start = choose(run, b"label get cable clock_main pulse tm_main clock 0 t", b"TAGS")
        submit_selected(run, start, b"from-tab")

        # Deleted ID 1 stays available to history; only active ID 2 is editable.
        command(run, 'note add ("first", None)', b"note added")
        command(run, "note delete 1 None", b"note deleted id=1")
        command(run, 'note add ("second", None)', b"note added")
        start = choose(run, b"note history 1", b"1")
        submit_selected(run, start, b"deleted=true")
        start = choose_only_active_note(run, b"note edit ")
        run.send(b'("edited", None)')
        submit_selected(run, start, b"note edited id=2")
        start = choose(run, b"note history 2", b"2")
        submit_selected(run, start, b'text=Some("edited")')
        start = choose_only_active_note(run, b"note delete ")
        run.send(b"None")
        submit_selected(run, start, b"note deleted id=2")
        start = choose(run, b"note history 2", b"2")
        submit_selected(run, start, b"deleted=true")

        # A module removal refreshes the menu; unload empties it; load/restart
        # repopulate from the current rack rather than a prior generation.
        command(run, "remove lfo_main", b"removed lfo_main")
        assert_no_candidate(run, b"get lfo", b"LFO_MAIN")
        command(run, "unload", b"unloaded")
        assert_no_candidate(run, b"remove ", b"CLOCK_MAIN")
        command(run, f"load {PATCH}", b"loaded")
        command(run, "restart", b"restarted at sample 0")
        start = choose(run, b"get lfo_main fre", b"FREQUENCY_HZ")
        submit_selected(run, start, b"lfo_main.frequency_hz=0.5")

        # A one-selector RON value is built by the serializer and is accepted by
        # the existing command; scope reports that exact current selector.
        start = choose(run, b'scope-select [("lfo_main","bi', b"BIPOLAR_OUT")
        submit_selected(run, start, b"Scope selectors updated")
        command(run, "scope text", b'module="lfo_main" port="bipolar_out"')

        command(run, "set tm_main inversion_probability 0.25", b"tm_main.inversion_probability=0.25")
        command(run, "watch on", b"observation watch on")
        command(run, "play", b"playing from sample")
        start = len(run.terminal)
        run.send(b"sta\t")
        run.wait_for(b"STATUS", start=start)
        # The existing sample-300 fixture mutates through the actual handler;
        # watch redraw must keep the unfinished/completed menu line present.
        run.wait_for(b"change=Core(ParameterChanged", start=start)
        require(b"global BPM is patch metadata" not in visible(bytes(run.terminal[start:])), "Tab executed status before Enter while watch was active")
        event_at = bytes(run.terminal).find(b"change=Core(ParameterChanged", start)
        event_end = bytes(run.terminal).find(b"\r\n", event_at)
        require(event_end >= 0, "watch ParameterChanged page had no terminal line ending")
        redraw_start = event_end + 2
        run.wait_for(b"sta", start=redraw_start)
        redrawn = visible(bytes(run.terminal[redraw_start:]))
        require(b"sta" in redrawn and b"STATUS" in redrawn, f"watch did not repaint the partial status prefix and its open completion menu: {redrawn[-1200:]!r}")
        run.send(b"\r")
        run.pump(0.05)
        run.send(b"\r")
        run.wait_for(b"patch=", start=start)
        run.wait_for(b"inversion_probability=0.5", start=start)
        run.wait_prompt()
        deadline = time.monotonic() + 4.0
        while not run.trace and time.monotonic() < deadline:
            run.pump(0.01)
        run.send(b"quit\r")
        code, terminal, trace = run.finish()
        require(code == 0, f"completion PTY exited {code}: {terminal[-1500:]!r}")
        count = assert_midi_only(trace, nonempty=True)
        require(count > 0, "playing/watch completion session emitted no MIDI rows")
        print(f"completion PTY: selected/executed contextual parameters, ports, occurrence, label field, tombstone and active note IDs, Scope template; Left/Backspace/Up/Right/Down editing; stale module/unloaded candidates absent and load/restart refreshed; watch coexisted with Tab and unfinished input; strict MIDI stdout rows={count}; exit=0")
    finally:
        run.close()


if __name__ == "__main__":
    require((pathlib.Path(__file__).resolve().parents[4] / "target/debug/examples/rack-live").is_file(), "build default rack-live before running this script")
    run()
