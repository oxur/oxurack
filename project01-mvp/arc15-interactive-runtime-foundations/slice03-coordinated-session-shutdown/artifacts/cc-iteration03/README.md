# Slice03 correction03 CC receipts

Date: 2026-11-04 local. Packet SHA256
`790a8a2ca8a676f8f3136e5592e762f8b07d4208fc7444dd376db40bee335c20`.
Source X began clean at `9fa1e13e41d04df4770d6212eb698ea53b307f2d`.
This is a README-only substrate correction. CDC supports CS01–07 at their
recorded source/date scopes; CS08 remains open until CDC reviews this literal
stream-separated workflow. All seven Arc15 rows remain open.

## README change

Only root `README.md` changed in X. The interactive rehearsal section now uses
one shell for build, `REHEARSAL_DIR="$(mktemp -d)"`, a `printf` that emits a
concrete `save <directory>/session.ron` command, a first launch redirecting
stdout to `live-midi.txt`, and a fresh launch using the same directory with
stdout redirected to `fresh-midi.txt`. Both commands leave stderr on the
interactive terminal and avoid `2>&1`; no native endpoint is selected. Existing
BPM/PPQN/q, watch/play/status, held `sta` then `tus`, pause/note/save, and fresh
getters/note/status/quit steps remain. The stale `/tmp/tmp.A1b2C3` example was
removed. The no-device heredoc section and every other README section are
unchanged. Final README SHA256:
`21cfca47c0faaefe90d348054205521552b3c7eb187246994f8d0b040b1637e0`.

## Literal two-process smoke

`literal-regularfile-pty-smoke.py` is a tiny subclass/adaptation of the already
shipped `pty_regression.PtyRun`: it retains the canonical PTY controlling-session
setup, stdin/stderr PTY, prompt/send/wait/finish/terminal methods, and changes
only child stdout from the existing pipe to a newly created regular file. The
smoke first executes the README's shell `mktemp` and `printf` recipe, parses the
concrete command, then runs the documented argv with matching file descriptors;
no runtime source/test/harness file was modified. Each trace path is created
exclusively in the same unique directory. The smoke records actual argv,
FD/file type and mode, full termios arrays, process identities/exits, both trace
files and terminal captures.

Both processes exited0. For each, stdin and stderr were the same actual PTY
slave; stdout was a new mode0644 regular file and not a TTY. After each exit,
the complete termios array equaled its captured baseline. The live statuses
increased from sample37 to60. The existing positive workflow's
`OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE=300` fixture was used solely to make the
watch redraw deterministic while `sta` was held; this test-only environment
setting is not in the manual README commands. The partial text survived that
redraw, `tus` completed status at q=.5, pause/note/save succeeded, and the new
save file is3797 bytes. The fresh process reported saved BPM1000, q=.5, note and
sample0. Live stdout was strict MIDI text with178 rows/2259 bytes; fresh stdout
was strict and empty. Neither process requested native MIDI output.

The shell emitted and the smoke pasted exactly:
`save /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/tmp.lk75uBEC7E/session.ron`.
The live trace SHA256 is
`e8bf41a06afb7b13afe5a5c80428b7f0b4b42b0124eeffe3062a16f460a2b8d2`; the empty
fresh trace has SHA256
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`. Exact
structured details are in `literal-smoke-result.json`; byte-exact traces and
terminal transcripts are `literal-live-midi.txt`, `literal-fresh-midi.txt`,
`literal-live-terminal.bin` and `literal-fresh-terminal.bin`. Adaptation script
SHA256 is `b2a4f9591684bfd819a33d0654651dac5cc9e75037bfa260916c891fba3189f1`.
This verifies the requested file/PTY substrate and documented workflow under
the existing deterministic watch fixture; it is not a native-device or human
musical witness, and the fixture setting is not part of user instructions.

## Checks and retained evidence

Fresh default `cargo build --locked -p oxurack --example rack-live` passed on
unchanged Rust inputs; binary SHA256
`8345ad35b1589a427b51fc65a06543b7c299174ebcb9c4c1f18c5efb21764817`. `make
lint` passed Clippy and formatting. `git diff --check` passed. The edited section
has no Markdown links; its patch and executable references exist, and the stale
example path is absent. Rust facade doctests and warning-denying workspace docs
remain retained from9fa/date because the root README is not included by Rust
source; no runtime, test, full canonical, trace, shutdown, native, feature or
host-make cycle was repeated for this documentation-only correction. Existing
warnings and earlier trace assertion/retry chronology remain in the prior
receipts.

CS08 is **proposed-done by CC only**, subject to CDC's independent review. CS01–07
retain CDC support. This is correction03,3/5 on the resumed assignment; no row
or parent arc is self-accepted.
