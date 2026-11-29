# CC Execution Notes

## Intake and source-reading qualification

The early statement that the eight legacy mains were mapped described a function/family inventory only. It did not mean their recipes had all been read. No Python file was executed, moved, or used as implementation. Frozen Python source was read only as migration data.

For completion, the complete frozen completion_regression.py at commit 048b0550e66d1d7b4f9cb8d0782e1fd3e8527b47 was read (313 lines). Relevant frozen pty_regression.py source was read as data: PtyRun and base environment/launch/capture helpers (lines 33–159); ordinary TTY/pipe/cleanup and foreground recovery functions (lines 160–529); protocol frame readers and controlled TTY, failed-paint, child-SIGINT, and healthy-fatal scenarios (lines 530–1138). No source body was read from the forbidden turing-machine-deep-dive-2026-10-28 path.

## Completion regression source-to-Rust map

Frozen source owner: completion_regression.py::run, choose, submit_selected, choose_only_active_note, assert_no_candidate, and assert_numeric_option_controls.

Rust owner: crates/oxurack/tests/app_cli.rs::real_tty_completion_regression_preserves_editing_freshness_and_watch, with shared PtySession, PTY helpers, choose, submit_selected, command, assert_no_candidate, visible_terminal, and numeric_option_painted.

The Rust case preserves: ANSI-only, typed-digit, >10, and stale-action-boundary numeric negatives; padded highlighted >0 and >2 positives; one-candidate Tab then Enter acceptance followed by a separate submit; Left/Backspace and backspace repair; same-token and FullBuffer suffix preservation; UTF-8 EM SPACE; history edit to 0.75 with a fresh getter; Up/Down empty-draft restoration; directional unpatch/patch occurrence 0; cable label occurrence and field completion; deleted-note history versus active-ID menus; module removal/unload/load/restart freshness; serialized Scope selector completion; and sample-300 watched repaint preserving an unfinished sta and open STATUS menu.

Evidence: compile-only /private/tmp/oxurack-completion-port-compile-04.log; full authorized-host test /private/tmp/oxurack-completion-full-03.log, exit 0, 1 passed. All mapped command/menu steps passed. The sample-300 test observed nonempty stdout before quit, then parsed the complete stream as strict nonempty MIDI after natural reap. The observed row count is run evidence, not a deterministic expected count. Full master Termios equality was true.

Two earlier attempts are preserved and excluded from product proof:

- /private/tmp/oxurack-completion-full-01.log and owned case /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-app-cli-92771-0/: every mapped step passed, natural exit 0 and Termios equality true. The test failed only because it expected a read_to_end stdout thread to finish before the child closed stdout.
- /private/tmp/oxurack-completion-full-02.log and owned case /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-app-cli-92890-0/: every mapped step passed and child exited naturally with Termios equality true; no MIDI was captured because the test omitted the frozen main’s bounded post-play wait. The corrected Rust case now streams a bounded stdout snapshot and pumps the PTY for that source-prescribed wait.

The earlier simple subset real_tty_completion_history_and_edited_line_execute_commands also passed, but is not a claim of full completion parity.

## Closed-stderr failed-paint source-to-Rust map

Frozen source owner: pty_regression.py::run_failed_paint_has_no_ack and its send_frame, FrameReader, ControlFrameReader, terminal pumping, and bounded cleanup helpers (the relevant source extent was read as data).

Rust owner: crates/oxurack/tests/app_cli.rs::controlled_editor_closed_stderr_fails_paint_without_ack, JsonFrameReader, send_json_frame, accept_owned, pump_worker_terminal, and OwnedIpcDir.

The Rust case starts the actual CARGO_BIN_EXE_oxurack --editor-worker ... --editor-mode tty child, verifies the actual Ready/Hello identity/version/mode, grants credits, observes the real ready prompt and status Request 1, closes the owned stderr pipe reader, sends Protected 1 on the data channel, and records child exit, control frames, stdout, and full Termios before assertions. Its process/session/group and resource paths are recorded before cleanup; its child group is owned and bounded.

The first Rust attempt is preserved and excluded: /private/tmp/oxurack-failed-paint-01.log, raw process record /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-app-cli-93684-0/process.txt. It sent Protected 1 on the wrong control socket, so the child did not receive the outcome and the bounded harness cleanup SIGKILLed it; no application failure or restoration claim is made from that attempt. Scoped host ps -p 93685 -o pid=,ppid=,command= returned no rows after cleanup.

Corrected evidence: authorized-host test /private/tmp/oxurack-failed-paint-02.log, exit 0, 1 passed. The child exited 1 after the actual writer failure; PaintAck 1 was absent; stdout remained empty; full master Termios equality was true.

## Foreground-host parity qualification

The direct Rust `PtySession` closed-reader and editor/trace-death tests do launch the product as a session leader. They prove real helper cleanup and restoration for that topology, but they are not the frozen foreground-host topology and must not be reported as full parity.

The new `owned_pty_host_adapter` and `HostedPtySession` implement the frozen host relationship with a Rust self-test host: the host owns the controlling PTY/session and foreground process group, then launches the product as a nonleader in that same session/group. This is source-grounded by shutdown_regression.py::run_actual_worker_death and trace_regression.py::TraceRun; the actual product row in `/private/tmp/oxurack-app-cli-1691-0/rack-children-before-play.ps.raw` confirms executable `.../target/debug/oxurack`, `--patch` resource path, rack PID 1693, and direct helper PIDs 1694/1695. Session metadata records host PID/SID/PGID/TPGID 1692 and rack SID/PGID 1692. The helper builder removes all hooks then explicitly sets `OXURACK_RACK_LIVE_TEST_POST_REAP_MS=150`; the hook's product source is `crates/oxurack/src/app/live/supervisor.rs::remove_owned_paths`.


The first focused foreground-host editor-death attempt `/private/tmp/oxurack-hosted-shutdown-editor-01.log` failed at compile time on nix `Pid` versus `i32` comparisons before spawning a host. The corrected compile/host run `/private/tmp/oxurack-hosted-shutdown-editor-02.log` launched the real topology, signaled only recorded editor PID 1695, captured rack exit 1 and post-exit Termios equality true, and host exit 0, but did not observe helper disappearance plus path removal and Termios restoration bracketed by a live rack. The final child snapshot was empty; the preserved PTY raw showed the prompt, speed setup, play, and exit but no more specific failure stage. A scoped `ps -p 1692,1693,1694,1695 -o pid=,ppid=,stat=,command=` returned no rows after the test. The observer loop runs before `HostedPtySession::finish`, so the host test does not reap the rack before the attempted live interval. Source inspection also confirms hooks are removed before `Command::env("OXURACK_RACK_LIVE_TEST_POST_REAP_MS", "150")`; the process snapshot confirms the expected current binary path. This remains an unresolved missed observation: those source checks rule out the identified hook-order and parent-reap ordering mistakes, but do not locate the cause. Do not enlarge the hook or retry this topology until independent review.

The direct-session editor/trace-death tests remain useful limited evidence only: `/private/tmp/oxurack-shutdown-editor-death-01.log` and `/private/tmp/oxurack-shutdown-trace-death-01.log`, both 1 passed, signaled only their recorded direct helper PID, rack exit 1, and full Termios restoration. The foreground-host oracle remains open.

## README controller launch shapes source-to-Rust map

Frozen source owner: controller_config_regression.py::readme_controller_recipe, _run_redirected_process, and run_readme_launch_shapes (lines 566–855, through EOF) were read as migration data. The source parsed three ordered README blocks, required explicit removal of all three controller test hooks, checked the LFO/config/output selections and stdout redirections, then ran discovery rejection, live rejection before output selection, and Patch-only save/reload.

Rust owner: crates/oxurack/tests/app_cli.rs::readme_controller_args, replace_readme_arg, and readme_controller_launch_shapes_reject_before_devices_and_reload_saved_patch. The README now uses the app-feature `oxurack` binary and package resource paths. The test parses the actual three command blocks including hook unsets, executable, arguments, and redirect, then substitutes only owned config/Patch paths and controlled selectors. The discovery and live commands use `usize::MAX` as the unavailable input and require the specific unavailable-index diagnostic with empty MIDI stdout; the live command also carries a nonexistent output name, proving input rejection precedes output selection. The Patch-only reload first saves both expected base values and then checks controller-disabled status and both getters.

Evidence: `/private/tmp/oxurack-readme-controller-shapes-03.log`, authorized host, exit 0, 1 passed. The earlier manual-argv pass `/private/tmp/oxurack-readme-controller-shapes-01.log` is preliminary only. The first README parser attempt failed before launching the product due to a shell-fence range underflow; preserve `/private/tmp/oxurack-readme-controller-shapes-02.log` as that harness failure. The corrected parser passed the actual README commands. README's protected whitespace residue was not normalized.

## Closed-reader trace failure source-to-Rust map

Frozen source owner: trace_regression.py::TraceRun and run_closed_reader_failure. The shared runner setup/foreground session and closed-reader handling were read at lines 120–300; finish/receipt ownership at 300–400; and the exact case at 539–560. The frozen case closes the stdout pipe reader before spawn, starts the public Patch CLI, waits for trace/editor helper cleanup while the parent remains alive, requires exit 1 and full terminal restoration, and rejects visible panic text.

Rust owner: crates/oxurack/tests/app_cli.rs::PtySession::spawn_closed_stdout, scoped_child_processes, parse_process_rows, worker_directory, and public_closed_midi_reader_reaps_workers_and_restores_terminal_before_parent_exit. It closes an owned pipe reader before passing the writer to the actual CARGO_BIN_EXE_oxurack `--patch` process, records direct helper PIDs/commands and their exact IPC directories, uses only the mapped 150 ms post-reap witness hook, and requires helper disappearance, path removal, and baseline master Termios while the parent is still live. It then records the parent's natural exit, restored Termios, and absence of panic text.

Evidence: `/private/tmp/oxurack-trace-closed-reader-03.log`, authorized host, exit 0, 1 passed. Observed parent/editor/trace PIDs were 96921/96923/96922; owned paths `/tmp/oxurack-ui-96921-1` and `/tmp/oxurack-trace-96921-1` were absent at the parent-live witness; full Termios was restored then and after exit; the parent exit status was 1. The first attempt `/private/tmp/oxurack-trace-closed-reader-01.log` was a compile-only harness failure because the optional stdout reader was wrapped incorrectly; no child launched. The corrected compile/test `/private/tmp/oxurack-trace-closed-reader-02.log` passed before adding the concise PID/status line to the retained raw log.

## Focused migration checks so far

- Root CLI construction/debug assertion unit: /private/tmp/oxurack-bin-unit-compile-06.log, 1 passed.
- Empty-session Scope preference unit: /private/tmp/oxurack-bin-preference-01.log, 1 passed.
- Empty-start, failed-load, valid-load Scope preference CSV lifecycle: authorized-host /private/tmp/oxurack-app-cli-scope-preferences-host-01.log, 1 passed; capacity 4 and selected lfo_main.bipolar_out were reflected in the public CSV.
- All app CLI entrypoint cases at that checkpoint: authorized-host /private/tmp/oxurack-app-cli-all-01.log, 7 passed.
- Full app-feature binary unit family: authorized-host /private/tmp/oxurack-bin-unit-full-02.log, 168 passed.
- Seeded MIDI oracle/resource migration: /private/tmp/oxurack-midi-output-01.log, 2 passed.

The first scope-output Args migration regressed the legacy CSV plus view multi-member group. The source-derived fix is a private flattened ScopeOutputArgs group with exactly those members and multiple=true; the original positive oracle now passes in the full 168-test result.

These are partial execution notes, not final acceptance or a claim that the remaining legacy scenario families are complete. The README working-tree whitespace delta and untracked examples/rack_live/__pycache__/ remain protected and untouched.

## Hosted trace and shutdown pressure continuation

Frozen source read as data: `shutdown_regression.py` lines 1–330 and 250–EOF, including `run_foreground_no_result_host`, `run_foreground_combined_output`, `run_foreground_partial_raw_interrupt_host`, and the worker-death path; `trace_regression.py` lines 120–365 for the shared foreground-host topology and cleanup order. No Python source was executed. The separate frozen `pty_regression.py --session-leader-boundary` branch is retained as a known-limitation disposition; it is outside the default main and receives no new product fix.

Rust owners in `crates/oxurack/tests/app_cli.rs` are `foreground_no_result_stall_recovers_with_terminal_unread`, `foreground_no_result_stall_preserves_combined_output_prefixes`, and `foreground_partial_edit_and_raw_interrupt_recover_under_terminal_pressure`. The host adapter fences PTY/stdout reads until the frozen recipe permits them, uses actual editor/trace child identities, and records exact prefill bytes. The partial/raw case uses the current fixture's q=0.125, verifies a separate nonblocking slave open description while the product slave remains blocking, sends `x` then raw 0x03, and observes without draining the PTY through the one pressure-origin four-second bound.

The first terminal-only no-result attempt `/private/tmp/oxurack-shutdown-terminal-only-01.log` is preserved and excluded: its single post-start inventory had no workers, so the apparent helper/Termios witness was vacuous. The raw process output and Termios receipt are under `/private/tmp/oxurack-hosted-failure-16892`; no helper identities were inferred. The corrected source-guided startup poll requires both direct workers within two seconds. Corrected terminal-only and combined cases passed in `/private/tmp/oxurack-shutdown-no-result-final-01.log`: rack exits were 1 at 2.219s and 2.224s, respectively; both had actual trace/editor workers, live helper/Termios cleanup, no pre-exit stream reads, and exact post-exit terminal prefixes. Combined stdout retained its exact 65,536-byte prefill; terminal-only stdout was empty.

The first raw03 attempt `/private/tmp/oxurack-shutdown-partial-raw03-01.log` is preserved and excluded as complete proof. It observed q=0.125, watch ACK, an unfinished set edit, fresh-slave 1,024-byte prefill, blocking product slave, then `x` and raw 0x03. It did not observe the required helper/full-Termios bracket in the shared observer's three-second window; its final attempts at 2,999ms showed trace PID 21671 absent and editor PID 21672 still S+. The adapter only wrote `rack-status.json` for held-stdout cases, so the first attempt also timed out waiting for a status sidecar despite a later exit1 receipt. The unwind record has host status `None` and group probe `EPERM`; these remain then-unobserved. Later exact PID `ps` and signal-zero group probes found only those recorded PIDs/group absent. No product cause is claimed.

The corrected raw03 case uses one pressure-origin four-second observer and mode-independent rack-status publication. It passed in `/private/tmp/oxurack-shutdown-partial-raw03-final-01.log`: rack 31690/host 31689, trace/editor 31691/31692, exit1 at 3.180s, live helper/Termios bracket true, PTY unread during recovery, 2,288 terminal bytes captured after exit, MIDI stdout empty, host exit0, final Termios equal, and owned group absent. Its exclusive raw evidence directory is printed in that log. The first full-target rerun of this corrected case also passed at 3.180s.

## Hosted support cleanup and current full-target limitation

Shared support changes include: exclusive retained evidence directories under `std::env::temp_dir()` with unique attempt identity; explicit raw-capture create/read/write/overflow/join errors; a shared clean-capture assertion used by command flood; and a bounded post-exit PTY drain that propagates I/O and output-cap failures. The release-before-deadline case now records its original rack-live helper/path/full-Termios bracket before waiting for the exit receipt. The prior hard-coded historical receipt decoder test was removed from the shipped target; the ordinary literal `rack_exit_receipt_decoder_handles_legacy_some_code_without_external_files` covers `Some(1)` portably. The ignored `owned_pty_host_adapter` remains self-host test support.

The metadata-write failure control records exact host/rack/group and observed child IDs before its intentional owned-group SIGKILL. Its focused authorized-host result `/private/tmp/oxurack-host-metadata-failure-control-02.log` passed: host 28001 received signal9, rack 28002 and its group were absent, no child PIDs were present, and rack wait status/post-kill Termios are explicitly unobserved. An earlier control `/private/tmp/oxurack-host-metadata-failure-control-01.log` failed only because the test incorrectly expected host exit0 instead of the documented guard SIGKILL.

The full serial `app_cli` run `/private/tmp/oxurack-app-cli-full-01.log` used `cargo test --locked -p oxurack --features app --test app_cli -- --nocapture --test-threads=1` with `sandbox_permissions=require_escalated`; it completed 26 passed, 1 failed, 2 ignored. Completion, CLI/config, both worker deaths, all six trace cases, the three shutdown pressure cases, and the other public integration cases passed. The metadata-write failure test passed in isolation but timed out in this full run at the bounded host wait. That full-run attempt did not retain host/rack IDs or a start receipt, so its cause and cleanup identity are unresolved; do not infer an order interaction or extend the bound. The exact test binary process-path check after the run had no matches (`/private/tmp/oxurack-app-cli-full-01-exact-test-binary.ps.log`). This checkpoint is not final acceptance; root/CDC must inspect the full-run timeout before another execution of that case or suite.
