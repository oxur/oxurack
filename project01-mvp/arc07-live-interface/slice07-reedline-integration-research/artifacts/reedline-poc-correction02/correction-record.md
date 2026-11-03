# Correction02 mode-predicate record — 2026-11-03

Issue `cc-prompt-iteration03.md` SHA256 `d677501dea70cc310387b271fedc4fa886f5cbe643386c3855d61cc9a238da91`; source base `b68877d1760a1d0ab62371611190538ba27021da`. Only `tools/reedline-poc/pty_probe.py` changed. The binary stayed at the committed b688 Rust build. No runtime/Rust/README changes or critical 0/1/1 reruns. The exact harness file hash is in `MANIFEST.sha256`.

## Existing surface mode

Command (I worktree cwd):

```sh
python3 tools/reedline-poc/pty_probe.py tools/reedline-poc/target/debug/oxurack-reedline-poc crates/oxurack/examples/patches/turing-machine-lfo.ron /tmp/reedline-correction02-surface.metrics /tmp/reedline-correction02-surface --surface-checks
```

Exit0, capture/requested/cleanup/split/aggregate/expected-child-exit all true; 59/59 metrics lines parsed as JSON objects. Surface result: true. All required booleans were true: lowercase completion selection, command result, arrow/backspace correction, all10 history replies, oldest retained is third, paused before removal, module removed, and removed module no longer suggested. The recorded completion-menu segment contains `INVERSION_PROBABILITY`. Stdout classification and existing ordinary watch/partial/status predicates passed. Full JSON, metrics, stdout and PTY bytes are retained and hashed.

## Existing worker-flood mode

Command:

```sh
python3 tools/reedline-poc/pty_probe.py tools/reedline-poc/target/debug/oxurack-reedline-poc crates/oxurack/examples/patches/turing-machine-lfo.ron /tmp/reedline-correction02-flood.metrics /tmp/reedline-correction02-flood --flood-check
```

Exit0, capture/requested/cleanup/split/aggregate/expected-child-exit all true; 20/20 metrics lines parsed. `play_seen=true`; flood audit requested/admitted/unadmitted/overflow was128/128/0/0; all128 replies exactly matched64 repetitions of `tm_main.inversion_probability=0.25`, then `clock_main.bpm=120`. Actual progress samples advanced0→496; final MIDI was6 events/18 bytes; UI drops were193 lines (observed, not a required pass threshold). Ordinary mode's intentional no-watch/no-partial values do not gate this existing flood mode. The initial failed raw terminal typeahead remains historical/unresolved and is not reclassified.

## Predicate sensitivity and retained evidence boundaries

A compact direct predicate exercise against the harness helpers passed: all-good captured surface data passed; setting one required field false or removing the menu marker failed. Actual flood audit passed; reversing replies or setting MIDI events to zero failed. No generic verifier or test framework was added.

Ordinary successful paths now require child returncode0 (and capability aggregate independently requires expected exit); closed-stdout owner-error keeps its specific expected code1 and BrokenPipe/cancel/partial/cleanup assertions. Source inspection confirmed the separate branch remains. Correction01 native52/fmt/strict-Clippy/build/critical captures remain at their original actual pins. CDC independently reported its own b688 closed-stderr capture exited101/no join but post-exit termios equaled that run's baseline; the CC correction01 receipt observed a mismatch. These remain distinct measurements; no universal termios-failure or library-cause claim.

The unchanged b688 source had passed fmt,52 isolated locked/offline tests, strict all-target Clippy, offline build and Python syntax. For this Python-only predicate change: `python3 -m py_compile tools/reedline-poc/pty_probe.py` PASS; generated cache removed; `git diff --check` PASS. The two permitted existing PTY modes above were the only fresh runtime captures. No root/production checks or new mode ran.

All eight RR remain CC proposed/open pending CDC review. Observed lossy UI behavior remains a design limit. No timing/hardware jitter guarantee is made.
