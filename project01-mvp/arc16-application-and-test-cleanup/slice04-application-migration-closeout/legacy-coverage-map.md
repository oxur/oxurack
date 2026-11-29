# Arc16 Slice04 legacy recipe coverage map

This map records the eight actual tracked recipe populations at immutable source
`3bae6e4f689216d41cf7d1d96525067bcafaeb3e` and their current Rust owners. It
describes evidence and adaptation; it does not assert that an old Python helper
was mechanically ported or that changed contracts are identical.

## Source readback

The suite entrypoints and every case invoked by their default `main` were read
from the immutable Git object. Extents below include the full source file; the
case inventory is based on each file's actual `main` call sequence and relevant
called scenario bodies. Python helpers were treated as data and were not run.

| Legacy source | Lines | Git blob at source | Current scope |
| --- | ---: | --- | --- |
| `completion_regression.py` | 1–313 | `e520526aabbce4c693d6faa3c1f391d4d8ec0f42` | pipe/TTY completion, edited-line execution and retained history |
| `controller_config_regression.py` | 1–855 | `74323035fcf5a1a4f0fd258aee0d6292afe28900` | config parsing/validation, CLI launch shapes, mapping/readme recipe and terminal guard |
| `pty_regression.py` | 1–1171 | `3b0f1d1efe06f17c2430a1c92fe6e9578dc2571f` | finite pipe/TTY workflows, partial input/EOF/interrupt, ownership/cleanup, completion, sample fixture and controlled child cases |
| `scope_live_regression.py` | 1–724 | `cfcda83710a2cfdc15cc66f03952c3e7b3e31a8d` | separate hook-free public and hook-backed live Scope workflows |
| `scope_regression.py` | 1–285 | `5fa6b05b3147ecee47daa8812ef8c4cd86c141d4` | hook-backed held-input Scope case and hook-free README recipe |
| `shutdown_regression.py` | 1–616 | `096b1a8c4059f38719dacb5bbc932a76e5c5d7e0` | rejected commands, foreground recovery, worker loss, closed stderr and positive save/reload |
| `trace_regression.py` | 1–683 | `4c842607b9f7ee5ba0962681bae553626ea8ce13` | released/held stdout, cancellation, reader loss, slow stderr, command flood |
| `ui_diagnostics_regression.py` | 1–763 | `ce9da9aa20c4b8009af7a7d41acd2e6298acb29f` | diagnostics default/negative cases, pipe/TTY geometry, hooked Scope correlation |

## Default entrypoint and stimulus inventory

- `completion_regression.py::run`: one interactive TTY case exercises contextual
  module/parameter/port/route/label/note/Scope candidates, editing keys and stale
  candidate removal after unload/load/restart. While the sample-300 watch is
  active, it types `sta<Tab>`, checks redraw retains the unfinished line/menu,
  then uses Enter to execute `status`; it requires a clean quit and strict MIDI.
- `controller_config_regression.py::main`: checks terminal-oracle negative
  controls; runs the README launch-shape matrix; writes, loads and validates a
  normalized default config; accepts explicit formatter config; rejects unknown
  and >65,536-byte config input and missing controller selection; confirms the
  no-config pipe path; tests capacity-three TTY history/reopen/edit, pipe history
  exclusion, history open/sync obstruction errors and Termios restoration;
  then checks the mapped controller configuration through the real TTY case.
- `pty_regression.py::main`: invokes `run_pipe_cases`, `run_note_save_fresh_load`,
  `run_ordinary_tty_and_completion`, `run_partial_eof_and_interrupt`,
  `run_reap_restore_witness`, `run_foreground_host_recovery`, `run_sample_fixture`,
  `run_controlled_full_book_tty`, `run_failed_paint_has_no_ack`,
  `run_child_sigint_uses_urgent_cancel`, and `run_healthy_fatal_is_rendered`.
  The self-session-leader blocked-output witness runs only with explicit
  `--session-leader-boundary` and is intentionally a failing counterexample.
- `scope_live_regression.py::main`: first validates literal populated/empty
  frame extraction, then invokes separate `run_public` (hook-free 100x100, four
  selected lanes, playback/freeze/resume/off/pause/reset/reselect/load and CSV)
  and `run_hooked` (sample-300 mutation, held `sta`, completed status, and Tab
  freeze) cases.
- `scope_regression.py::run` and `run_public_recipe`: the first hook-backed
  sample-300 held-line/watch case uses `sta` then `tus`; the separate public
  recipe repeats the documented hook-free play/pause/frame/CSV/reset/reselect
  sequence and strict MIDI oracle.
- `shutdown_regression.py::main`: runs rejected state-changing commands,
  foreground no-result and combined-output recovery, partial-edit/raw-03 under
  output pressure, actual editor and trace worker death, closed-stderr pipe
  recovery, then positive foreground save and fresh reload. Internal host/run
  switches are harness routing, not additional product modes.
- `trace_regression.py::main`: runs release-before-deadline, held-pipe failure,
  combined watch/partial-input parent SIGINT, closed reader, slow-stderr status
  queue and 64-command pipe flood. Held stdout is drained only after the
  recorded process-exit boundary.
- `ui_diagnostics_regression.py::main`: validates synthesized correlation
  controls; runs diagnostics-off pipe, startup path negatives, enabled pipe,
  24x80→40x120 TTY resize, Scope-off resize, then the distinct hooked 100x100
  Scope flow with role-file, ACK/progress and child-exit correlation.

## Suite dispositions

| Frozen suite and actual case family | Current Rust owner and retained observable | Adaptation or limit |
| --- | --- | --- |
| `completion_regression.py`: pipe/TTY context completion, edited-line submission, history and save/reload | `tests/app_cli/ui.rs::completion_history_and_edited_line_execute_commands`, `completion_editing_freshness_watch_and_save_reload`; `file_backed_history_capacity_reopen_edit_pipe_exclusion_and_open_error`; app `completion.rs` finite argument/context/cursor-boundary tests | Rust tests exercise the application editor/completer and actual edited command execution. Internal Python token/oracle helpers are not public contracts. |
| `controller_config_regression.py`: typed config validation/formatting, empty/inactive config, named device/index launch shape and rejected-before-device conflicts | `tests/app_cli/cli.rs::inactive_controller_config_is_accepted_empty_and_input_selection_is_rejected_early`, `public_config_write_validation_and_formatter_are_preserved`; `tests/app_cli.rs::readme_controller_launch_shapes_reject_before_devices_and_reload_saved_patch`, `public_controller_mapping_watch_and_partial_line_are_correlated`, `file_backed_tty_history_sync_failure_restores_termios` | Covers software configuration and fake-input mapping, not a physical controller/backend session. `test_termios_guard_rejects_false_and_unreadable` is a property of the old harness guard; current owners assert complete Termios restoration at real process boundaries. |
| `pty_regression.py::run_pipe_cases`: empty pipe, command order, errors, status and strict MIDI output | `tests/app_cli/cli.rs::empty_pipe_session_and_failed_load_remain_unloaded`, `missing_and_malformed_patch_are_rejected_before_session`; `tests/app_cli.rs::shutdown_rejected_commands_preserve_live_patch_and_watch_state`, `pipe_eof_large_lines_burst_and_watch_cleanup_remain_ordered`; finite CLI and finalizer unit tests | Rust uses typed outcomes/finite commands and existing harnesses; no old Python launch helper is retained. |
| `pty_regression.py::run_note_save_fresh_load`, `run_positive_foreground_save`: note/config persistence and new-session reload | `tests/app_cli/cli.rs::finite_run_matches_the_seeded_legacy_midi_trace`, `tests/app_cli.rs::public_lfo_patch_save_reload_and_finite_play_preserve_patch_data`, `patch_preload_and_empty_start_load_share_the_lifecycle`; file-backed history/reload UI test | Maintains data, fresh-state and strict stdout checks. Old scripts' temporary-directory and subprocess wrappers are intentionally absent. |
| `pty_regression.py::run_ordinary_tty_and_completion`, `run_partial_eof_and_interrupt`: initial prompt, history/completion, complete line and Ctrl-D/partial Ctrl-C | `tests/app_cli/ui.rs` completion/history tests; `tests/app_cli.rs::empty_real_tty_session_restores_complete_termios_after_natural_exit`, `empty_ctrl_d_and_partial_ctrl_c_exit_without_submitting_a_mutation` | Preserves line-admission and terminal restoration semantics through the current test harness. |
| `pty_regression.py::run_reap_restore_witness`, `run_foreground_host_recovery`, `run_blocked_frontend_recovery` | `tests/app_cli.rs::empty_real_tty_session_restores_complete_termios_after_natural_exit`, `foreground_host_direct_sigint_recovers_idle_blocked_editor`, `foreground_no_result_stall_recovers_with_terminal_unread`, `foreground_no_result_stall_preserves_combined_output_prefixes`, worker-death and cleanup receipt tests | `--session-leader-boundary` is a deliberately failing optional counterexample, not a default suite obligation or forced product fix; retain it as historical/known limitation. Cleanup assertions distinguish owned PIDs, group absence and complete Termios observations. |
| `pty_regression.py::run_sample_fixture`: fixture playback and strict trace rows | `tests/app_cli/cli.rs::finite_run_matches_the_seeded_legacy_midi_trace`; Arc16's separate `LFO10000` same-fixture control (receipt below) | The old small sample fixture is not the LFO10000 comparison. No hardware endpoint is selected. |
| `pty_regression.py::run_controlled_full_book_tty`, `run_failed_paint_has_no_ack`, `run_child_sigint_uses_urgent_cancel`, `run_healthy_fatal_is_rendered` | `tests/app_cli.rs::controlled_editor_full_book_preserves_parent_owned_credit_and_cancel_order`, `controlled_editor_closed_stderr_fails_paint_without_ack`, `controlled_editor_child_sigint_sends_urgent_cancel_without_admitting_partial_line`, `controlled_editor_healthy_fatal_is_rendered_before_natural_cleanup` | Accepted Ctrl-C contract cancels the entire session. The current child-SIGINT case checks actual natural cleanup and no partial mutation admission; it does not retain the obsolete continue-after-partial expectation. Closed-stderr/fatal tests preserve typed status and cleanup evidence. |
| `scope_live_regression.py::run_public`, `scope_regression.py::run_public_recipe`, and the public half of `scope_regression.py::run` | `tests/app_cli.rs::hook_free_public_scope_csv_and_context_boundaries`, including two increasing complete initial live frames plus a transported live frame whose metadata and complete plot body both reach `completed_samples>=1200`; fresh frozen/resumed panels, frozen body stability as CSV grows, pause/frame/CSV same-capture count and max sample, pure-status CSV/MIDI stability, reset retained-data prefix, failed/successful selectors and load-empty boundary | The one existing Rust case is the hook-free public workflow. Reset is correctly an EMPTY VIEW while raw capture remains; reselect/load are EMPTY CAPTURE. CSV-prefix matching is linear and allows later appended rows. This is test-thread safety, not a product fix or proof of the prior exit1 cause. |
| Hooked cases in `scope_live_regression.py` and `scope_regression.py`: sample-300 watch mutation, held `sta`, completed status, and actual Tab freeze | `tests/app_cli.rs::public_controller_mapping_watch_and_partial_line_are_correlated` now owns the complete 100x100 CC-at-300 held-input flow followed by `scope fr<Tab><Enter><Enter>`, fresh frozen status/image, and a matching complete frozen pane/body at sample420; `ui_diagnostics_correlate_hooked_live_scope_and_natural_shutdown` retains the separate SET-at0.5 mutation/held-line correlation; `live_scope_frame_pair_requires_complete_distinct_increasing_images` retains literal frame controls | The old hooked recipe used SET-at300 with q=0.5; the current controller owner intentionally uses CC-at300, while diagnostics separately owns SET-at0.5. This preserves the old observable composition through existing owners, not identical inputs, physical MIDI reception, or a human witness. It does not establish final terminal cells. |
| `shutdown_regression.py::run_rejected_commands`, `run_positive_foreground_save` | `tests/app_cli.rs::shutdown_rejected_commands_preserve_live_patch_and_watch_state`, `public_lfo_patch_save_reload_and_finite_play_preserve_patch_data`, `tests/app_cli/cli.rs::missing_and_malformed_patch_are_rejected_before_session` | Preserves prior valid patch state after failed operations and validates current save/load outcomes. |
| `shutdown_regression.py::run_foreground_no_result_*`, `run_foreground_partial_raw_interrupt` | `tests/app_cli.rs::foreground_no_result_stall_recovers_with_terminal_unread`, `foreground_no_result_stall_preserves_combined_output_prefixes`, `foreground_partial_edit_and_raw_interrupt_recover_under_terminal_pressure`, `foreground_host_direct_sigint_recovers_idle_blocked_editor` | Raw `x` plus Ctrl-C under unread output has a limited receipt: the stimulus is sent but is not asserted to become a separately reported command. Existing 4-second product watchdog/cap remain unchanged. |
| `shutdown_regression.py::run_actual_worker_death`, `run_public_pipe_closed_stderr` | `public_editor_worker_death_reaps_and_restores_terminal`, `public_trace_worker_death_reaps_and_restores_terminal`, `public_closed_midi_reader_reaps_workers_and_restores_terminal_before_parent_exit`, `public_pipe_closed_stderr_after_getter_reaps_workers_without_stdout_bytes` | Current tests use actual owned children and verify reaping/paths/Termios. They retain public failures without inventing a human-readable diagnostic. |
| `trace_regression.py::run_released_before_deadline`, `run_held_pipe_failure`, `run_combined_watch_partial_parent_sigint`, `run_closed_reader_failure`, `run_slow_stderr_control`, `run_playing_command_flood` | `tests/app_cli.rs::foreground_host_trace_stdout_release_before_deadline_preserves_midi`, `foreground_host_held_stdout_fails_without_early_drain`, `foreground_host_watch_partial_input_parent_sigint_cleans_up`, `foreground_host_slow_stderr_consumer_keeps_stdout_and_commands_live`, `pipe_mode_playing_command_flood_completes_and_reaps_helpers`, plus closed-MIDI-reader test | Rust tests preserve exact MIDI row grammar, no-early-drain failure accounting, cancellation, command outcomes and actual process cleanup. No external TraceRun/process-probe framework is ported. |
| `ui_diagnostics_regression.py`: default-off/startup negatives, enabled pipe, 24x80→40x120 TTY, and hook-backed 100x100 Scope flow | `tests/app_cli/cli.rs::ui_diagnostics_default_off_and_startup_errors_are_public`; `tests/app_cli.rs::ui_diagnostics_pipe_records_startup_environment_and_scope_transport`, `ui_diagnostics_correlate_hooked_live_scope_and_natural_shutdown`, diagnostics parser/correlation and 24x80/40x120 controls | Rust keeps the causal event/payload and role-file oracles. Requested panel text and geometry do not assert final screen cells, exact cursor placement or human receipt. |

## Same-fixture valid-output control

The immutable main build used `bcb56c5cb1f6c36128b10445227842faa0e14788`
(clean before and after); its old fixture path and the current resource path
have the same Git blob `e2a222d0223382144305c13955a8d2417f72104b`. The legacy
`turing-machine-midi` example and current `oxurack run` each ran offline for
10,000 samples with Scope CSV capacity 100,000 and no `--scope-port`; both
CSVs therefore contain the MIDI-record-only capture, not selected signal
samples. Both exited 0. Stdout matched
byte-for-byte: 1086 bytes, SHA256
`0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`.
CSV matched byte-for-byte: 79 lines including the unchanged header, SHA256
`81a43ae08a9c0b8ddd25d68578cf4ad45b0d372314d41ee84a733b62651032d2`.
Complete argv, statuses, stdout, stderr and CSV are under
`artifacts/cc-initial/lfo10000-*`; the legacy build log/status are
`legacy-build.log`/`legacy-build.status`. This proves this same valid fixture's
finite output parity only. A separate current four-port finite smoke exercises
the selector-specific README/workbench command: it exited 0 and produced
40,079 CSV lines (header plus 40,078 retained signal/MIDI records), with
`retained=40078 overwritten=0`; exact argv/status/raw outputs and CSV are
`artifacts/cc-initial/lfo10000-selected.*`. The public Scope relationship proof
is the MC03 test above. The current
`foreground_partial_edit_and_raw_interrupt_recover_under_terminal_pressure`
MIDI/.125 case proves its pressure input, ownership and cleanup behavior, not
identical-input LFO signals; same-LFO finite output parity and selected-signal
Scope evidence remain separate. The older dependency versions and finite app
shape do not make this an exact historical whole-library or hardware baseline.

CDC reviewed the owner map and exact eight tracked deletions in8bccdc6; current
d88 tracked-Python inventory is empty. The SET0.5 owner name above is corrected
from the pure-control name recorded in CC050ad; actual executed coverage was
present. [Signed acceptance](cdc-verification.md), not this map alone, supplies
the independent disposition. Historical source and raw records remain intact.
