# How to distinguish a text field, a REPL and an embedded terminal

## Current runnable maintainer recipe — 2026-11-30 CST

[Arc17/Slice03](../../../../arc17-terminal-ui-research/slice03-reedline-command-pane/cdc-verification.md) independently accepts the real Reedline specimen at source `5817a6b`, on `codex/ratcn-foundation-spike`. It extends the standard host from Slice02; the Bevy host remains a separate comparison. The same standalone `research/terminal-ui/ratcn-foundation` package lives outside the product workspace and examples. Its cumulative README retains the original host controls, fixture and schedules alongside the new editor recipe. Main does not contain this research branch.

### Build and exercise the real editor

In the current research checkout:

~~~sh
cd /Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations/research/terminal-ui/ratcn-foundation
cargo run --locked --features reedline-pane --bin ratcn-reedline-host
~~~

The normal executable is a Ratatui host. It starts itself through `current_exe` with the private `--editor-child` mode in a library-created PTY; that child runs real Reedline. Both modes reject unsuitable piped stdin/stdout before terminal controls. This specimen owns research stdout and does not demonstrate the product MIDI stream contract.

1. Type `set ga`, press Tab, select `set gain 0.25`, then submit. A fresh `RESULT #1 gain=0.25` distinguishes execution from menu text. Up recalls the command; submitting again produces a fresh ordinal. `status` reports the selected value.
2. Paste multiline `echo` input. It stays held until explicit Enter; the response visibly escapes the exact newline payload. History uses in-memory `FileBackedHistory::new(64)`, without a user history file.
3. Type `echo held_draft` without submitting. F8 starts the synthetic fixture, which reaches sequence3/sample30 without further input. F2 invokes the finite `notice` HostCommand through Reedline's suspended-input path. The draft remains through notification and resize; Enter must still submit its exact payload.
4. F6 switches Scope/Logs placeholders and F7 switches themes. Ordinary q/t/Tab belong to Reedline. Type `quit` and Enter for the measured natural exit. These bindings differ from the original host's t/Tab/r/1/2/q recipe.

The child uses `DefaultCompleter` with `.with_inclusions(&['.'])`: without the explicit dot, its default punctuation policy truncates the decimal-valued catalogue. The pure completion test checks literal values and replacement spans. `CommandState` is the small semantic boundary; its actual source doctest executes these assertions with `reedline-pane` enabled:

~~~rust
use ratcn_foundation::reedline_fixture::CommandState;
let mut state = CommandState::default();
assert_eq!(state.submit("set gain 0.25"), Some(("RESULT #1 gain=0.25".into(), false)));
assert_eq!(state.submit("status"), Some(("RESULT #2 status gain=0.25".into(), false)));
assert_eq!(state.gain(), 0.25);
~~~

This teaches the specimen API, not an Oxurack grammar or public product API.

### Wire the owners, not a replacement editor

| Boundary | Concrete responsibility |
| --- | --- |
| `src/bin/reedline_host.rs` | Host/child dispatch, physical terminal, F6/F7/F8 policy, bracketed paste, draw and post-restore status |
| `src/reedline_fixture.rs` | Reedline menu/completer/Emacs bindings, in-memory history, finite semantics and one joined notice producer |
| `src/reedline_pane.rs` | Child/master/single writer, bounded byte channel, blocking reader, UI-owned vt100 parser, reply staging, resize and cleanup |
| `tests/reedline_smoke.rs` | Existing termlens APIs drive the compiled binary; assert_cmd checks actual pipe rejection |

One reader sends fixed8192-byte chunks through a16-item synchronous channel: up to128KiB of queued payload, plus parser state and other buffers. The UI alone processes the parser and writes child input, including staged replies. No app parser mutex, custom ANSI parser, separate editor, reusable supervisor or async runtime is added. This is not an audit of library-internal locking.

Use vt100's public callback for ordinary CSI6n only: no private/intermediate marker, exact parameter6 and final `n`. Capture the parser cursor at query time, convert to one-based child coordinates, bound the reply queue and flush through the retained child writer. Split-query/later-cursor-motion controls distinguish this from a delayed-position reply; private `?6n` and intermediate `6 SP n` must queue nothing. This is narrow CPR support, not general VT compatibility.

The actual PTY and parser use the same inner rectangle as the tui-term widget, after borders. Resize both before the settled draw. The pane has enough rows for completion/history, unlike Slice02's placeholder. Enable/disable bracketed paste on the physical outer terminal as well as forwarding child markers. A virtual cursor does not establish physical cursor or crash-time Termios restoration.

Retain child/master before fallible writer/reader/thread acquisition. A setup error invokes owned cleanup while preserving its original error. Cleanup disconnects the receiver, refreshes child status, signals only the owned live child and shares one two-second observation deadline between child status and reader readiness. Join only after `is_finished`; unobserved completion fails rather than becoming an unbounded join or successful run. OS setup faults were source-reviewed, not injected. Natural success separately requires child0, reader EOF/successful join and outer0; no process-tree/crash guarantee follows.

F2 uses a genuine separate finite producer and `ExternalPrinter<String>::new(4)`, but it sends and joins **before** `read_line` resumes. This proves cross-thread queue delivery with retained suspended input; it does not prove sending during a blocked read.

### Verify and extend at the owning boundary

~~~sh
cargo test --locked --features reedline-pane
cargo test --locked --features reedline-pane --test reedline_smoke -- --nocapture
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features --doc
~~~

CDC reproduced14 unit tests, two actual-binary integrations and three doctests, plus the full default/all-feature quality matrix in the linked verification. The live case observes current cells at244×62, selected/submitted values, history, held multiline paste, idle refresh/notice with the same draft, resize120×30, exact final submission and natural completion. It uses existing termlens APIs, no historical-transcript-only oracle or custom test harness. Default nine units/two doctests pass separately. Prior Slice02 two-host live receipts remain at8c9f80c/pre03lock; adding dependencies re-resolved compatible existing versions, so those earlier receipts are not relabelled as current-lock proof.

Extend the finite command state/catalogue together and use literal expected values. Preserve earlier runnable recipes as guides grow. Product host/world/process placement, Bevy-editor integration, MIDI/stdout routing, command transport, durable history and broader key/terminal behavior remain decisions. Product Scope, device/audio work and the interrupted consumer remain paused. This spike authorizes no successor.

## Historical reading-pass design — 2026-11-29 CST

The material below retains its original source-inspected, uncompiled status. The separately executed result above validates only its named implementation and coverage; it does not retroactively validate every earlier sketch or proposed experiment.

**Source-backed integration guide; no successful combined UI prototype yet.** Preserve this distinction when choosing a PoC.

## Three different jobs

A text field owns text and a cursor. A REPL adds command completion, history, validation and submission semantics. A terminal pane displays a program that already owns a terminal interface.

| Option | What the inspected library supplies | What it does not establish |
| --- | --- | --- |
| RatCN Input / TextArea | Themed fields, editing, selection, controlled state and focus integration through ratatui-textarea | Our command grammar, semantic completion, durable history and ordered rack submission |
| tui-input0.15.5 | Value/cursor editing requests and backend event conversions, visual scrolling | A Reedline-compatible REPL or command runtime |
| Reedline0.53.0 | Existing real editor, completion/history/menu/prompt APIs already used by Oxurack | A public clipped Ratatui drawing region identified by this inspection |
| tui-term0.3.4 | PseudoTerminal widget displaying a parsed screen | Complete process supervision, input forwarding, automatic terminal replies or app command semantics |

RatCN's Input::value binds an InputState accessor to a message constructor. With .on_submit configured, Enter emits a submission message; without it, unmodified Enter bubbles. It does not insert a newline. Tab and vertical navigation can also bubble. tui-input's Crossterm conversion returns no edit request for plain Tab. These facts explain where an application might handle focus or completion; they do not implement either policy for us.

## Retain actual Reedline through a PTY, if the experiment supports it

A useful mental picture is a terminal window inside a terminal window:

~~~text
user keys -> outer UI -> child's PTY input -> real Reedline
                             ^                    |
                             |                    v
                       terminal replies      child terminal bytes
                                                  |
                                            vt100::Parser
                                                  |
                                         tui-term widget
                                                  |
                                      Ratatui command rectangle
~~~

The outer UI alone paints the physical terminal. Reedline believes its PTY is the whole terminal, but its bytes are parsed into an in-memory screen and drawn inside the allocated command region. This is why the method can preserve real editor behavior without writing another editor.

It has a real cost: an editor child, PTY handles, a reader, input/reply forwarding, resize propagation and completion ownership. The future spike should measure that small adapter's size and behavior rather than assume all of it is free.

## Build the smallest public-API path

The following is a sequence, not a complete implementation:

1. Compute the command region's INNER rectangle after borders.
2. Open portable-pty with that row/column size. Spawn the small real Reedline consumer using the library, not a custom fork/exec routine.
3. Take the master writer once. Obtain its reader. Retain the Child handle.
4. Feed output chunks into vt100::Parser::process. Preserve the parser across reads so split escape sequences stay correct.
5. Paint PseudoTerminal::new(parser.screen()) in that same inner rectangle, or let its block handle the matching border consistently.
6. Route ordinary editor keys to the retained writer. Route pane/view shortcuts at the host boundary according to an explicit policy.
7. On a region resize, resize BOTH the kernel PTY and vt100 screen, then redraw.
8. On natural quit, observe/reap the child and finish directly owned readers. A forced cleanup is a failed natural-exit observation, not a passing result.

The library's screen primitive is straightforward. API-checked, uncompiled fragment:

~~~rust
use ratatui::{layout::Rect, Frame};
use tui_term::widget::PseudoTerminal;

fn draw_editor(
    frame: &mut Frame<'_>,
    inner: Rect,
    screen: &vt100::Screen,
) {
    frame.render_widget(PseudoTerminal::new(screen), inner);
}
~~~

Call it with parser.screen(); accepting the Screen borrow also works when the parser has a custom callback type. This draws a parsed screen, not an actual editor or a functioning input channel. It intentionally does not conceal the missing host responsibilities in a new helper framework.

## Answer terminal queries using the parser's callback

Reedline can request the cursor position. Merely rendering the screen does not answer that request. In inspected vt1000.16.2:

- Parser::new_with_callbacks installs a public Callbacks implementation.
- Ordinary CSI6n has no built-in handler in perform.rs and is delivered to unhandled_csi.
- The callback receives the parsed parameters and mutable Screen.
- Screen::cursor_position returns the parser's current row/column.
- The default callback does nothing.

Therefore use the existing parser's callback, not a new byte-scanning escape parser. For ordinary/default-origin CPR, convert its zero-based row/column to a one-based ESC[row;colR response and enqueue/write that response back into the CHILD PTY input alongside user keys. Do not print it on the physical UI terminal or MIDI stdout.

Callbacks return (), so a direct write failure cannot propagate with ? through that callback signature. Record the error with its owner and surface it in the host, or have the callback emit a reply for an existing owner to write. Do not drop it with .ok(). Keep writes serialized through one retained writer; no new general protocol bus is needed.

This is a narrow source-confirmed route, not full terminal compatibility. Default-origin coordinates, pending wrap and other query shapes still need the representative experiment. The APIs do not supply write deadlines or child cleanup by themselves.

Independent CDC source inspection confirmed the dispatch and API boundary; root also checked the cited source. No callback code or query experiment ran.

## Common mistakes the tutorial should help us avoid

- Resizing only the visible widget or parser leaves the actual child with stale terminal geometry.
- Running Reedline and Ratatui as competing physical-terminal writers defeats the point of embedding.
- Mapping outer q to quit while command entry has focus prevents typing ordinary commands containing q.
- Forwarding Tab to both focus traversal and Reedline completion gives two actions for one key.
- Losing a parser guard does not stop a blocking reader thread.
- Adding a Tokio wrapper does not make blocking PTY read/write nonblocking.
- Copying the upstream nested_shell sample unchanged leaves unsupported keys/TODOs and a parser-only resize path.
- The failed earlier scratch compile is an ordinary missing trait import (MenuBuilder); it says nothing about these runtime behaviors.

## A representative experiment, once separately approved

Begin at244×62 with a known changing Scope fixture. Type a partial command, use real Tab completion, submit and recall history, then resize once while the outer display keeps changing. Observe actual terminal cells/cursor using existing termlens. Quit through the editor and observe natural process completion. Test replies/external-printer output too, not only the prompt.

Use a small finite MIDI stream with a real separately captured stdout channel if claiming simultaneous UI/MIDI separation. Two independent unchanged-product runs only establish the control. File output cannot establish pipe-pressure behavior.

The result should say whether the supported adapter is small enough and which features work. It may instead identify a precise missing seam. Do not silently replace Reedline with a text field.

## Sources

Pinned tui-term f0ffe97fb984c96ec9490ba8174fd26a01b994cf:
[widget](https://github.com/a-kenji/tui-term/blob/f0ffe97fb984c96ec9490ba8174fd26a01b994cf/src/widget.rs),
[architecture](https://github.com/a-kenji/tui-term/blob/f0ffe97fb984c96ec9490ba8174fd26a01b994cf/docs/ARCHITECTURE.md),
[nested_shell](https://github.com/a-kenji/tui-term/blob/f0ffe97fb984c96ec9490ba8174fd26a01b994cf/examples/nested_shell.rs).

Local registry source: /Users/oubiwann/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/vt100-0.16.2/src/{parser,perform,callbacks,screen}.rs. Callback29–43/parser, ordinary dispatch104–165/perform, callback55–69, cursor489–491/screen. portable-pty0.9.0 src/lib.rs88–145 defines resize, retained writer and child wait/try_wait.

Pinned tui-input7e615bb87db7a1611f3b00718788950defcbc2ee:
[input](https://github.com/sayanarijit/tui-input/blob/7e615bb87db7a1611f3b00718788950defcbc2ee/src/input.rs),
[conversion](https://github.com/sayanarijit/tui-input/blob/7e615bb87db7a1611f3b00718788950defcbc2ee/src/backend/crossterm.rs).
RatCN input contract: workbench/ratcn/crates/ratcn/src/components/input.rs at the snapshot in guide00.

Applied Rust2.0: OB-15 resource owner; CA-01 observe workers; AP-33 explicit error handling; AP-50 no blocking executor work; DC-09 example error propagation. The sketches deliberately avoid implementing a new editor, emulator or reusable test harness.
