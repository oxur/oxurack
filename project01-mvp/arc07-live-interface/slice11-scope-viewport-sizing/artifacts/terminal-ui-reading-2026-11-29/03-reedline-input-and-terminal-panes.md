# How to distinguish a text field, a REPL and an embedded terminal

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
