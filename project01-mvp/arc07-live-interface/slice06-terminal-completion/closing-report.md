# CC return — Arc07/Slice06 terminal completion

Date: 2026-11-25. Disposition: **all8 TC rows proposed-done for CDC review; not independently accepted**. Initial assignment prompt: [`cc-prompt.md`](cc-prompt.md), SHA256 `3815f6b22e212e80f0ad719dc7cdf764f17f809b7959948411f8b86d3ff60c42`, issued from planning commit `b28aa3cf97887da8c967f2cef78051e8afa14a08`. Zero of five corrective iterations were issued. CDC's independent review is pending in canonical [`cdc-verification.md`](cdc-verification.md); CDC's closing analysis is pending in canonical [`cdc-retrospective.md`](cdc-retrospective.md). No independent acceptance or retrospective is signed here.

## Candidate

The source checkout X is `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, on dedicated branch `codex/arc07-terminal-completion`, final HEAD `7c4d44bb6a4da5089981dc866443cc8c7ce2fb36`, clean tracked tree/index. The two commits are:

- `81cd4dec69090c46251c1d4689baf3a52d92f158` — `feat(oxurack): add contextual rack-live completion`.
- `7c4d44bb6a4da5089981dc866443cc8c7ce2fb36` — `test: verify note completion in rack-live PTY`.

Together they change exactly these nine allowlisted paths:

- `README.md`
- `crates/oxurack/examples/rack-live.rs`
- `crates/oxurack/examples/rack_live/completion.rs`
- `crates/oxurack/examples/rack_live/completion_regression.py`
- `crates/oxurack/examples/rack_live/control.rs`
- `crates/oxurack/examples/rack_live/editor.rs`
- `crates/oxurack/examples/rack_live/protocol.rs`
- `crates/oxurack/examples/rack_live/pty_regression.py`
- `crates/oxurack/examples/rack_live/supervisor.rs`

The follow-up commit changes only the completion PTY script. The source/harness hashes are preserved at [`artifacts/cc-initial/source-freeze.sha256`](artifacts/cc-initial/source-freeze.sha256), [`source-freeze-02.sha256`](artifacts/cc-initial/source-freeze-02.sha256), and final [`source-freeze-03.sha256`](artifacts/cc-initial/source-freeze-03.sha256). The complete frozen source-to-harness diff contains only `completion_regression.py`; Rust, manifests, lockfile, libraries, modules, fixtures, and build inputs are unchanged by the harness follow-up.

## Delivered capability

`rack-live` now completes its exact current command grammar using finite owned snapshots assembled by the existing rack owner and copied into the existing editor cache. The private snapshot carries exact module/parameter names, four installed module schemas, live directional ports, logical cable occurrences, note IDs and active/tombstone state. It observes deterministic row, token, suggestion, and serialized-payload limits; omissions are marked and explained. It filters routes whose module rows were omitted. No rack query occurs on each keystroke, and no public facade/API, dependency, scope workbench, note schema, or worker/owner was added.

The completer handles root verbs, module and parameter arguments, watch/find, label targets/fields, directional patch/unpatch and cable-label endpoints/occurrences, note operations/IDs, and one-selector RON Scope templates. It preserves full mid-token UTF-8 spans and suffixes. Paths, free values, raw payloads, arbitrary RON interiors, and unknown grammar remain regular editable text without irrelevant fallback suggestions. A private UI snapshot protocol version changed from2 to3; the existing eight controlled handshake expectations were updated without weakening their assertions. The editor still uses its accepted latest-snapshot/coalescing, protected-outcome/paint ACK, watch, shutdown, and strict MIDI stdout paths. History remains the existing in-memory `FileBackedHistory::new` construction at capacity1000.

README documents Tab, menu selection and second-Enter submission, cursor editing/history, contextual examples, truncation/raw-value limits and watch redraw. The actual TTY test executes its documented `get tm_main inv<Tab>` path and verifies the getter. The required final point-of-use note oracle actually selects active ID2 for edit and delete, excludes deleted ID1 in both active-only menus, and reads history before and after deletion to prove `text=Some("edited")` then `deleted=true`.

## Validation and retained evidence

After Rust/harness freeze03, the final completion PTY script passed on a fresh default `rack-live` binary: build `final-completion-build-03.log`; PTY `final-completion-pty-host-03.log`, exit0. It proved parameter and directional port completion, route occurrence and label field, note tombstone/history/active edit-delete IDs, Scope selection, Left/Backspace/mid-token suffix, Up/Down editing, stale module/unloaded candidates, load/restart refresh, sample300 watch redraw of partial `sta` plus its open completion menu, no execution from Tab alone, strict MIDI stdout4 rows and clean exit. The earlier frozen01 completion PTY log is superseded by this final03 receipt.

All product-wide final gates passed on unchanged Rust commit `81cd4de` and frozen harness01: default `--all-targets`310/0/0 across22 populations; no-default308/0/0 across22; default and no-default doctests4 each; `make lint`; strict workspace all-feature/all-target Clippy with `-D warnings`; warning-denying workspace rustdoc; and all four prescribed default/no-default rack-live and turing-machine-midi builds. The canonical PTY passed, including 12/12 ordered pipe requests, 64/64 burst lines, watch/save/fresh replay, TTY selection/Enter, Ctrl-C/EOF, controlled ACK/failure/health cases, helper reaps and full termios restoration. Trace regression passed all six receipts: released0, held-failure1 expected, combined-watch-cancel1 expected, closed-reader1 expected, slow-stderr0 with258 rows, and playing-command-flood0 with276 rows. Shutdown regression passed all eight output cases, including expected nonzero recovery paths, reaps, full restoration and foreground play/watch/partial/save/fresh/quit. Each complete regression had its own fresh default build. Exact logs are under `artifacts/cc-initial/final-*.log`; every final trace receipt is under `artifacts/cc-initial/trace-final/`.

The final harness-only delta was independently diffed against the Rust commit: `git diff --name-only 81cd4de..HEAD` lists only `completion_regression.py`; the exact dependency/library/module/fixture input diff command exited0. Thus prior frozen01 Rust/doc/lint/build/canonical/trace/shutdown evidence remains applicable; only the completion PTY is superseded by final03.

The unchanged Arc15 broad evidence is retained at its original source/date, not represented as a current run: commit `0a6ec83033901b596a3be79def08b922c9e52253`, 2026-11-04, core479, graph69 and authorized host `make test`1129/0/3 (RT150/0/3). Its restricted 1115/4/3 (RT146/4/3, including CoreMIDI-init denials) is a separate restricted result. The repeat exact source/dependency/manifest/lock/fixture diff exited0; see [`retained-0a-source-walk.txt`](artifacts/cc-initial/retained-0a-source-walk.txt). Original broad receipts and their qualification are in Arc15's `artifacts/cdc-0a6ec83/` and signed verification.

Warnings remain visible and unrelated: dependency `block v0.1.6` future-incompatibility notice and the existing no-default `unused_mut` in `crates/oxurack/src/cables.rs:414`. There is no native MIDI endpoint, physical MIDI, timing, Windows, or cross-host claim.

## Per-row CC proposed walk

This table records CC's proposed-done evidence only. The canonical ledger has the same eight-row denominator and specific log pointers. CDC independently decides whether to reproduce, accept, defer or reopen any row.

| Row | CC proposed disposition and evidence | CDC disposition |
| --- | --- | --- |
| TC-01 — Grammar completion and no Tab execution | **Proposed-done.** `completion::tests`6/6; real Tab-select-Enter getter and README literal command in final completion PTY03. | Pending independent review. |
| TC-02 — Directional ports, cable occurrences, note IDs, Scope | **Proposed-done.** Context matrix, current four schemas and real patch/unpatch/occurrence/label/Scope; active edit/delete ID2 only, tombstone history ID1 included. | Pending independent review. |
| TC-03 — Owned bounded snapshot refresh | **Proposed-done.** Final all-targets includes source/refresh/lifecycle tests; serialized budget test1/1; PTY verifies removal/unload absence and load/restart reappearance. | Pending independent review. |
| TC-04 — Midline UTF-8 span/suffix and raw-context boundary | **Proposed-done.** Matrix covers dotted/Unicode token, cursor validation, exact spans and no raw/path/RON fallback; PTY repairs mid-token parameter while retaining ` 0.5` until submit. | Pending independent review. |
| TC-05 — Editing and 1000-entry memory history | **Proposed-done.** Same configured history evicts oldest of1001, retains newest1000; PTY exercises Left/Backspace/Up/Down and a successful subsequent command. | Pending independent review. |
| TC-06 — Watch, protected outcomes, pipe and MIDI stdout | **Proposed-done.** Sample300 ParameterChanged watch page redraws partial input/open menu; Tab does not execute; canonical pipe and strict trace gates pass, completion stdout4 MIDI rows. | Pending independent review. |
| TC-07 — Existing runtime and feature boundaries | **Proposed-done.** Fresh default/no-default, docs, strict lint/Clippy/rustdoc/builds and canonical/trace/shutdown scripts; unchanged broad core/graph/RT evidence retained under exact source/date/input walk. | Pending independent review. |
| TC-08 — README, accounting and usable increment | **Proposed-done.** README literal workflow passed; all eight open rows accounted; failed or restricted attempts preserved; final source and planning commits, artifacts, limits and bubble-up recorded. | Pending independent review. |

## Supporting-artifact inventory

Durable slice evidence is in `artifacts/cc-initial/`. Its root contains `execution-log.md`, `retained-0a-source-walk.txt`, and the three freeze manifests `source-freeze.sha256`, `source-freeze-02.sha256`, `source-freeze-03.sha256`; development logs `dev-build-completion.log`, `dev-build-pty.log`, `dev-completion-note-ids-repair-build.log`, `dev-completion-note-ids-repair-build-02.log`, `dev-completion-note-ids-repair-host.log`, `dev-completion-note-ids-repair-host-02.log`, `dev-completion-pty-final-debug.log`, `dev-completion-pty-rerun.log`, `dev-completion-pty.log`, `dev-completion-unit-final-contract.log`, `dev-doc-tests-no-default.log`, `dev-doc-tests.log`, `dev-make-lint.log`, `dev-pty-regression-host-retry.log`, `dev-pty-regression.log`, `dev-rustdoc.log`, `dev-scope-template-contract.log`, `dev-tests-default.log`, `dev-tests-no-default.log`, and `dev-workspace-clippy.log`; plus final logs `final-all-targets-default.log`, `final-all-targets-no-default.log`, `final-completion-build-02.log`, `final-completion-build-03.log`, `final-completion-build-host-retry.log`, `final-completion-build.log`, `final-completion-pty-host-02.log`, `final-completion-pty-host-03.log`, `final-completion-pty-host-retry.log`, `final-completion-pty-sandbox.log`, `final-doc-tests-default.log`, `final-doc-tests-no-default.log`, `final-history-capacity.log`, `final-make-lint.log`, `final-pty-build.log`, `final-pty-regression-host.log`, `final-rack-live-default-build.log`, `final-rack-live-no-default-build.log`, `final-shutdown-build.log`, `final-shutdown-regression-host.log`, `final-trace-build.log`, `final-trace-regression-host.log`, `final-turing-machine-midi-default-build.log`, `final-turing-machine-midi-no-default-build.log`, `final-workspace-clippy.log`, and `final-workspace-rustdoc.log`. `trace-final/` contains exactly18 raw receipts: `.json`, `.stdout.bin`, and `.terminal.bin` for each of `trace-closed-reader`, `trace-combined-watch-cancel`, `trace-held-failure`, `trace-playing-command-flood`, `trace-released`, and `trace-slow-stderr`. First-class slice records (`slice-plan.md`, `ledger.md`, this report and the issued prompt) are excluded from the supporting-artifact inventory. No file under the protected audit directory was read, changed, staged or normalized.

## Self-review, deviations and limits

The required note-ID point-of-use gap was found during final ledger reconciliation. CDC authorized a narrow self-review repair under the initial assignment; Rust stayed at81cd4de, the final PTY harness was separately frozen and committed at7c4d44b, and its final build+host PTY was rerun. The earlier attempt to read ID2 history selected ID1 by default; that failed oracle and the follow-up menu-navigation attempt are preserved. The final script filters the argument to ID2, proves deleted ID1 absent in active menus, and verifies ID2 text and tombstone after submission.

Several initial file/path and patch-context guesses failed read-only or before mutation. A first compile failed on local type/fixture mistakes and a first expanded test attempt failed on a duplicate import; both were repaired and preserved. PTY Scope and watch redraw assertions first used incorrect oracles, were corrected against actual TTY output, and the script then passed. A completion PTY sandbox attempt failed before TTY startup because local IPC socket creation was denied; the exact assignment-authorized host run passed. The exact initial source `git commit --only` rejected untracked file pathspecs, then sandbox index-lock creation was denied; only two new allowlisted paths were staged by exact host-authorized add, and the nine-path `--only` source commit succeeded. A later exact one-path harness commit succeeded. Late read-only extraction quoting/NameError mistakes and the mistyped worktree path are logged. None is suppressed or represented as a product acceptance failure.

Scope-as-assigned was delivered: all current finite grammar contexts, exact rows, bounded history/editing, watch coexistence, README and real entrypoint proof. There is no known silent drop. No plan change, new dependency, public API, broad core/module/RT edit, endpoint use, research merge, release, push, PR, main integration or successor-slice start occurred. Candidate menus remain advisory and incomplete when bounded; existing command validators remain authoritative.

## Bubble-up to the arc

**Assigned capability.** Arc07's terminal-interface slice breakdown assigned real current-grammar completion, mutation-refreshed snapshots, editing/history and watch coexistence. The source candidate delivers that usable local step in the dedicated branch; README gives a rehearsable example and the final TTY proof uses the actual Reedline menu, selected Enter and submission Enter. Integration to `main` remains Duncan/explicit later work; the accepted Arc15 branch reference and protected main/S9b/research refs are untouched.

**Plan implications.** Implementation confirmed the issued design: the present installed four-type schemas and current owner refresh point are enough. Finite owned copies suffice; no public facade, generic introspection, new worker or async layer was needed. Truncation descriptions, serialized selector limits and route/module row consistency are now explicit. No new slice, resequencing, scope correction or Arc07 plan change is needed from this work. The existing planned controller/transport/visual Scope owners remain unchanged.

**Scope-as-specified versus delivered.** All eight initial TC rows have proposed evidence and remain subject to independent review. No criterion or test population was silently dropped. The only final-state difference from the first source/harness freeze is the required single-file actual note edit/delete/history PTY strengthening; all original failed attempts and superseded oracle runs are retained. Full independent disposition is left to CDC.

CC returns the candidate, evidence and explicitly released X/W ownership to CDC now. **Stop at this handback**; no follow-on iteration or Arc07 slice is started.

## Correction01 CC return — 2026-11-25 — proposed only

Current immutable assignment: [`cc-prompt-iteration01.md`](cc-prompt-iteration01.md), SHA256 `a854f06cb8d6cda2b4a9f91407a1a71d3d3dba0a197c5d39ca2a542bd5f2303b`, issued from planning `c99421b3723b814b797a88715c22f796997b67e`; predecessor `cc-prompt.md` SHA256 remains unchanged. Initial candidate `7c4d44bb6a4da5089981dc866443cc8c7ce2fb36` remains **not accepted** per signed CDC review. This correction answers exactly F01–F04; all eight TC rows remain open pending independent CDC reproduction and disposition.

### Candidate and exact changes

X is `/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations`, branch `codex/arc07-terminal-completion`, source commit `321939db8dcab403a9ff65210b58d13393ec0f72`. It changes exactly:

- `crates/oxurack/examples/rack_live/completion.rs`
- `crates/oxurack/examples/rack_live/editor.rs`
- `crates/oxurack/examples/rack_live/completion_regression.py`

F01 adds only the parallel exact validated module-target branch for `patch`/`unpatch`. F02 finds the prior whitespace delimiter via `char_indices` and its `len_utf8`, preserving checked cursor boundaries. F03 configures public Reedline `InputMode::FullBuffer`; candidate filtering uses the cursor-left fragment while the suggestion span replaces the entire current token, and a suffix separator suppresses redundant appended whitespace. F04 adds actual history mutation edit/submit/readback and a separate Down-to-empty-draft assertion. No public API, dependency, parser, framework, controller, transport, visual Scope or ownership changes occurred. The initial CC cutoff, first review, independent negative probes and failed diagnostic cleanup remain immutable/preserved.

### Final freeze and validation

Final freeze02 source/harness hashes: [`source-freeze-02.sha256`](artifacts/cc-iteration01/source-freeze-02.sha256), based on `7c4d44b`; Rust and PTY harness remained unchanged thereafter. Freeze01 and its formatting-only `make lint` failure are retained at `source-freeze-01.sha256` and `final-make-lint.log`; rustfmt affected only the two changed Rust files and the complete gate set was rerun against freeze02.

Default/no-default all-target gates: **313/0/0 and 311/0/0 across22 executable populations each**. Each feature configuration's doctests passed4/4. `make lint`, strict all-feature/all-target workspace Clippy (`-D warnings`), warning-denying workspace rustdoc, and all four rack-live/turing-machine-midi default/no-default builds passed. Completion PTY exited0 with exact F01 target-module Tab→port→occurrence selection and submit, F02 U+2003 module/parameter selections and getter, F03 wrong-tail getter `.25` and setter `.375` with readback, F04 recalled `.5→.75` edit/submit/getter and explicit blank Down draft; strict stdout was4 MIDI rows. Each full script had an immediate fresh default `rack-live` build. Canonical PTY exited0 (pipe ordering/burst/persistence, TTY/CtrlC/EOF, ACK/credit/failure and cleanup/termios); trace exited0 for all six cases (three expected negative-control exits, three expected successes, all helpers reaped); shutdown exited0 for all eight contracted cases (expected nonzero error branches, reaps, termios and foreground play/watch/save/fresh/quit). Exact output receipts, including per-case JSON and terminal summaries, are in `artifacts/cc-iteration01/`. The exact new artifact file set is indexed by [`artifact-inventory.txt`](artifacts/cc-iteration01/artifact-inventory.txt); it includes both failed development-PTY oracle logs, freeze01/freeze02 manifests, focused development proof and every final gate log.

Warnings remain qualified: dependency `block 0.1.6` future-incompatibility notice and existing no-default `unused_mut` at `crates/oxurack/src/cables.rs:414`. No IPC-denial attempt was manufactured; final local IPC scripts used the authorized host execution. No native endpoint was opened. Original broad core/graph/RT evidence remains at its original 2026-11-04 source/date, with the prior exact consumed-input walk; it is not a fresh run or new acceptance claim.

### Eight-row CC proposal

All dispositions below are **proposed-done only**. Ledger status remains open until CDC signs its independent verification.

| Row | CC proposed disposition | Current evidence |
| --- | --- | --- |
| TC-01 | Proposed-done — grammar-position completion, including unpatch target module; Tab alone does not execute. | final02 completion unit/PTy logs |
| TC-02 | Proposed-done — actual direction/target/occurrence plus retained label, notes and Scope paths. | final02 completion PTY and all-target logs |
| TC-03 | Proposed-done — existing finite owned-snapshot construction, truncation and refresh/lifecycle tests and actual refresh menus remain green. | final02 all-target and completion PTY logs |
| TC-04 | Proposed-done — Unicode delimiter byte boundaries, invalid offsets, cursor-prefix/full-token suffix replacement, literal trailing setter argument and raw contexts. | final02 completion unit/PTy logs |
| TC-05 | Proposed-done — configured bounded 1000 in-memory history test plus actual recalled-command edit, execution and Down draft restore. | final02 all-target and completion PTY logs |
| TC-06 | Proposed-done — watch plus unfinished input/open menu, protected result, pipe protocol and strict MIDI stdout remain green. | final02 completion/canonical PTY and trace logs |
| TC-07 | Proposed-done — complete frozen02 feature/doc/lint/build/process suites; unchanged broad evidence retained only at its dated source. | final02 gate logs and prior retained-input walk |
| TC-08 | Proposed-done — README path, all-row evidence, limitations, failed attempts, exact artifacts/commits and clean handback recorded. | this correction section, slice plan, ledger, execution log |

### Attempt chronology, artifacts and handback

The first development PTY had a mistaken blank-draft prompt marker; the actual line showed `[ready]> ` and the oracle was narrowed accordingly. The next attempt showed target module, port and occurrence selected, but omitted the final submission Enter; that sequencing was corrected. A subsequent pass succeeded. The first final gate set was frozen as freeze01 and its make-lint format check failed; the formatting-only repair established freeze02 and every prescribed final gate was rerun. All attempts and outcomes are chronologically described in `artifacts/cc-iteration01/execution-log.md`; no failed attempt is relabeled as acceptance. New artifacts are restricted to `artifacts/cc-iteration01/` and this dated append; initial `cc-initial/` and signed `cdc-review/` files were not altered.

W remains `/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`, branch `planning`, at the recorded correction issuance ancestry plus exact CC evidence commit. W's tracked/index change set is limited to `slice-plan.md`, `ledger.md`, `closing-report.md`, and individually enumerated new `artifacts/cc-iteration01/*`; its only unrelated untracked path remains the protected original audit directory, which was never read/edited/staged/removed/normalized. X is clean tracked/index after `321939d`; W has no unrelated staged entries. CC explicitly releases X, W and both indexes to CDC for stable independent review. Canonical `cdc-verification.md` is pending that review and canonical `cdc-retrospective.md` is pending CDC closing analysis. **No self-acceptance, no main integration, and no next-slice work.**

## Correction02 CC return — 2026-11-25 — proposed only

The exact assignment was cc-prompt-iteration02.md (SHA256 e3b61aeaa029a220894fdea069b2be633e0a256e91c0282bd9b8a019a1047840), issued from planning c514626131d72b85a1ea5017ddfd7a8419d776ee. This corrects only the current default parallel-gate one-shot EOF oracle failure independently reviewed after correction01. All eight TC rows remain open for CDC independent disposition; this is no acceptance signature.

### Bounded source correction

X is /Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations on codex/arc07-terminal-completion at source commit d2a05d8aeaa859f0cf9c5173c198acd7474f4f3f. Its only changed path is crates/oxurack/examples/rack_live/trace.rs, confined to the existing cfg(test) target function. The original malformed JSON and oversized-header assertions remain. A single local predicate loops the real nonblocking ProcessTrace service under an absolute250ms deadline with1ms yield, accepting only exact trace IPC EOF: truncated frame at EOF before deadline. The two-byte partial-frame fixture uses that success criterion. The same predicate and actual socket setup reject a still-open healthy peer at10ms with the explicit missing-EOF deadline result and reject a dropped empty complete stream with the wrong trace IPC peer closed before shutdown error. It checks empty rows. No production trace/Core/ProcessTrace/decoder/deadline, public API, test framework or dependency changed.

The first focused IPC run passed1 selected test/110 filtered. Initial cargo fmt check showed only formatting changes in this added test; its failed output is retained. Rustfmt was applied only to trace.rs, followed by a whole-workspace format check. Freeze01 after formatting records source trace hash4cb68e8457eb141d6529784935b803d78705191d71870b5c1b0716bb2cdae595 and unchanged completion PTY harness hash a00f15567e16d0607ce6a270546293519270b83a40a9be33fce9175cd853375c. All final gates followed that freeze.

### Final gates and evidence limits

The frozen focused test passed1/1 selected with110 filtered. Full default parallel cargo test --locked -p oxurack --all-targets passed313/0/0 across22 populations. Full no-default parallel cargo test --locked -p oxurack --all-targets --no-default-features passed311/0/0 across22 populations. In each configuration, the rack-live population passed111/111 including intended/healthy/wrong EOF branches. No serial harness override was used. make lint passed Clippy and formatting; strict cargo clippy --locked --workspace --all-features --all-targets -- -D warnings passed. Per-population counts and complete logs are in artifacts/cc-iteration02/.

The no-default full suite emitted an existing unused_mut warning at crates/oxurack/src/cables.rs:414. The existing block0.1.6 future-incompatibility notice remains. retained-input-walk.txt proves the only source delta from321939d is the cfg(test) trace.rs hunk. README, manifests, lockfile, libraries, tests, completion/editor/protocol and PTY harness are unchanged. Thus the independently supported F01–F04 actual terminal evidence remains at321/date and is not presented as rerun. Original broad core479/graph69/host1129/0/3 and distinct restricted1115/4/3 source/date evidence remain at2026-11-04 under their previous exact input walk; this correction makes no fresh hardware/runtime claim. The original correction01 default parallel failure remains recorded as280 pass/1 fail across18 reached with4 downstream unrun and unknown cause; the successful current run is new post-repair evidence, not a blind retry or rewritten old receipt.

### Eight-row CC proposal

The row-level proposals, pointers and pending CDC dispositions are appended to ledger.md. TC01–TC06 retain correction01 functional evidence at321/date because the current delta is test-only. TC07 is proposed-done for the fresh focused, default/no-default parallel, lint and strict Clippy gates only; broad old evidence stays dated. TC08 is proposed-done for source-specific records, failure preservation, limitations, artifact inventory and clean handback. All eight ledger statuses stay open. No row is independently accepted here.

### Artifacts, history and handback

The prospective correction02 readback is in slice-plan.md and was recorded before the source edit. New files are enumerated in artifacts/cc-iteration02/artifact-inventory.txt; exact commands, ordered populations, outputs, warnings and hashes are in that directory. Initial and correction01 prompts/returns, signed CDC review, old failed run, and earlier artifacts were left unchanged. The protected original audit path in W was never inspected or touched. No endpoint was opened.

CC commits are source d2a05d8aeaa859f0cf9c5173c198acd7474f4f3f and the following planning evidence commit, each scoped to named exact paths. X is clean at source handback. W is clean tracked/index after its evidence commit except the sole pre-existing protected untracked audit directory. CC now explicitly releases X/W/index ownership to CDC for independent source/test reproduction and review. Canonical cdc-verification.md remains pending CDC independent review; cdc-retrospective.md remains pending CDC closing analysis. Stop here; no new slice, main integration or acceptance claim.

## Correction03 CC return — 2026-11-25 — proposed only

Current immutable assignment: cc-prompt-iteration03.md, SHA256 70138c10e6ee1ea4c80824578028155747b0f4d111ec51eb8389969f6ee92458, issued at planning dc835b99f8d1691658c2537e0f46a852b0963027. This correction answers only the current numeric-menu visible-readiness failure. All8 TC rows remain open for independent CDC disposition; no acceptance is asserted.

### One-file harness repair

X is /Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations on codex/arc07-terminal-completion. Source commit is 124c3d8b062e0100310bb15b6aea1afc13911c87 and changes only crates/oxurack/examples/rack_live/completion_regression.py. The local predicate strips ANSI and recognizes a highlighted exact numeric option, with an integer boundary and visible padding/line boundary. A local waiter uses the existing PtyRun pump and WATCHDOG. Numeric shared chooser paths and the direct unpatch occurrence path search only after the relevant Tab action boundary; nonnumeric choices retain their prior behavior. Unpatch module/port menu acceptance, occurrence0 acceptance, and final command submission are separate actions. The script awaits and asserts the complete accepted line unpatch clock_main pulse tm_main clock 0 before its separate final Enter.

Four deterministic negative controls reject ANSI digits, typed command/prompt digits, >10 when expecting0/1, and a stale >2 preceding the action boundary. Two padded positive controls accept >0 and >2. The bounded real PTY selected visible >0, asserted the full accepted command, separately submitted it, and received disconnected occurrence0.

The first bounded probe failed because the temporary probe inspected terminal bytes immediately after selection Enter without pumping the acceptance redraw. It already observed exact >0. That failure is preserved; the existing script oracle was tightened to wait for the complete accepted line, and the changed bounded probe then passed. An initial patch attempt also failed a context match without modifying source. An exact source git commit --only attempt was denied by sandbox X index-lock permissions; no index state changed. The authorized retry committed only the one allowlisted script. All attempts are chronicled in artifacts/cc-iteration03/execution-log.md.

### Frozen proof and retained gates

Freeze01 after the last source edit records script SHA256 ba4340065b98f5fea003797e0ea440e406975e5d8300f1525d50df050b676c95. The required fresh command cargo build --locked -p oxurack --example rack-live exited0 immediately before the full completion_regression.py script. Current default binary SHA256 is 84fdfafac1d8fd089157a06b70e5ff3f667b85e3d213b1e791283161297b2fe9. The complete script exited0, stderr empty; its stdout records all original completion grammar/editor/history/refresh/watch cases, four negative/two positive controls and strict MIDI stdout4 rows. Build and script raw stdout/stderr, binary hash, and status are in the artifact inventory.

The exact d2 source/current CDC receipts independently passed default313/0/0 and no-default311/0/0 across22 populations each, doc4+4, make lint, strict Clippy, strict rustdoc and all four builds. They are retained at their d2 source/date and were not rerun because the only delta is the Python PTY harness. retained-input-walk.txt records that README, Rust/product sources, common PTY/other harnesses, manifests, lock, modules/libraries/tests and patch fixture are unchanged. The correction01 F01–F04/meaningful Right proof remains at321/date. No broad gate/current claim is fabricated.

The original F06 full script failure is retained in artifacts/cdc-review/final/current-completion_regression.stderr/.stdout and commands.jsonl: source d2 default build exit0 then script exit1, stdout empty. Complete stderr is traceback plus repr of the last1200 terminal bytes; it is not a full terminal capture. Its old raw0 readiness preceded painted occurrence0 and led to normal not-enough-arguments. The earlier EOF failure remains280 pass/1 fail/18 reached with4 populations unrun and cause unassigned. Neither failure is rewritten or silently closed. Existing block0.1.6 future-compatibility warning remains. No endpoint was opened.

### Eight-row CC proposal

All dispositions are proposals only; ledger statuses remain open.

| Row | CC proposal | Retained/current evidence |
| --- | --- | --- |
| TC-01 | Proposed-done: current exact grammar/target option menu and post-Tab occurrence readiness now select and submit correctly. | Final completion PTY; correction01 grammar/unpatch proof at321/date. |
| TC-02 | Proposed-done: current occurrence0 unpatch and existing label/note numeric options select through visible bounded readiness. | Bounded and final completion PTY; prior direction/label/ID proofs at321/date. |
| TC-03 | Proposed-done: lifecycle refresh paths pass in current complete PTY; finite snapshot tests/gates remain at d2/date. | Final completion PTY; retained-input walk and current CDC gate receipts. |
| TC-04 | Proposed-done: Unicode and wrong-tail/suffix behavior remain unchanged and pass current complete PTY. | Final completion PTY; correction01 focused proof at321/date. |
| TC-05 | Proposed-done: actual history edit/submit/Down draft and configured history bound remain supported. | Final completion PTY; configured-capacity unit evidence at321/date. |
| TC-06 | Proposed-done: watch with partial/menu input, no Tab execution and strict MIDI stdout remain green. | Final completion PTY, four MIDI rows. |
| TC-07 | Proposed-done: retain d2 full parallel/doc/lint/Clippy/rustdoc/build receipts because no Rust/runtime inputs changed; fresh default build and complete affected PTY pass. | CDC final commands.jsonl; retained-input walk; final build/script receipts. |
| TC-08 | Proposed-done: exact readback, failures, limitations, inventory, row table and clean handback are recorded. | This section, slice-plan, ledger and cc-iteration03 artifacts. |

No threshold is relaxed or row dropped. Canonical cdc-verification.md remains pending CDC independent review; cdc-retrospective.md remains pending CDC closing analysis. The W evidence commit follows the source commit. Upon exact commits and clean status, CC releases X/W/index ownership to CDC for independent reproduction. Stop here; no future slice, main integration or self-acceptance.
