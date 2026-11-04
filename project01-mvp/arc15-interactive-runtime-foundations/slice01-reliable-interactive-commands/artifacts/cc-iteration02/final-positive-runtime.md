# Correction02 final affected runtime receipt — 2026-11-03

Source worktree X: `codex/arc15-interactive-runtime-foundations`, HEAD
`9f91203134eaa570761e39ce53c942fc2f19869f` plus the seven exact allowed
dirty source paths at execution time. Normal default rack-live binary was
rebuilt after final source formatting and feature builds:

```text
cargo build --locked -p oxurack --example rack-live
SHA256 bd809c934d21057c225d0c0921c06ee3da3b99a7cff007be609ab388fdd2f728
```

The existing finite functions were invoked by an import driver, excluding the
prohibited repeated self-session-leader blocked-output case:

```text
run_pipe_cases
run_note_save_fresh_load
run_ordinary_tty_and_completion
run_partial_eof_and_interrupt
run_reap_restore_witness
run_sample_fixture
run_controlled_full_book_tty
run_failed_paint_has_no_ack
run_child_sigint_uses_urgent_cancel
```

Actual host invocation used the already authorized PTY/Unix-socket path after
the restricted attempt returned `PermissionError: [Errno 1] Operation not
permitted` on AF_UNIX bind. It exited0. Exact emitted results:

```text
pipe EOF: final unterminated status delivered; 12/12 ordered 8192-byte requests completed across the 64 KiB pump; stdout empty
pipe burst: 64/64 alternating help/status lines from one 384-byte write completed in order; stdout empty
pipe watch: final parameter mutation reached the child watch sink before EOF cleanup; stdout empty
pipe persistence: public set + authored note + save, then fresh process get + note list; exit=0; stdout empty
TTY: valid `get tm_main inversion_probability` completed via owned module/parameter menu; protected getter and quit reached terminal; exit=0; stdout empty
TTY EOF: empty-buffer Ctrl-D exited cleanly; stdout empty
TTY interrupt: Ctrl-C with an unsubmitted set command exited cleanly without mutation; stdout empty
cleanup witness: helper pid=21900 absent after reap; parent pid=21899 alive after socket-directory removal; full master termios equality=True; parent linger after cleanup=150.5ms; exit=0
sample fixture: watch carried ParameterChanged at sample=300; redraw retained `sta`; completed status showed 0.5; stdout=4 strict MIDI rows; exit=0
controlled TTY helper: 32 ordered requests; busy line 33 retained without ID advance; paint ACK alone did not release credit; parent ACK enabled exactly one retry; full-book Ctrl-C cancelled partial line; 32 remaining outcomes ACKed; helper exit=0; stdout empty; full termios equality=True
controlled failed paint: Ready/Hello and Request1 observed; stderr reader closed before Protected1; helper exit=1; PaintAck1 absent; stdout empty; full termios equality=True; control_frames=[{'type': 'cancel', 'reason': 'editor_error: Broken pipe (os error 32)'}, {'type': 'fatal', 'reason': 'Broken pipe (os error 32)'}]
controlled child SIGINT: Ready/Hello established, partial line discarded, urgent Cancel observed before parent Shutdown, helper exit=0, stdout empty, full termios equality=True
```

The sample test produced four complete strict MIDI rows (the pipe/TTY tests
that do not play report empty stdout). The final critical supported foreground
host case has its own machine-readable `critical-terminal-host-attempt04.jsonl`
receipt and is not conflated with this positive suite.
