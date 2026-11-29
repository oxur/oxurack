# Termlens adoption assessment — approved 45-minute follow-up

**ASSESSMENT RETURN — 2026-11-29 America/Chicago; recommendation awaiting Duncan's review.** Findings are recorded before any cleanup-plan revision. Product implementation, source/dependencies, Scope and delivery remain on HOLD. This is an assessment, not adoption or acceptance. The initial protocol below was recorded before executable follow-up checks; the return follows it.

## Authority and protocol

Duncan approved: “go ahead with the 45-minute termlens assessment, and record the findings and recommendation before revising the cleanup plan. Keep implementation and Scope paused until we've reviewed that”. Scope is the four previously proposed questions: applicable spawn safety/supported resolution, independent MIDI stdout, lifecycle/pressure coverage, and net removal versus retained custom support.

- Started 2026-11-29 **07:02:10 UTC** (01:02:10 CST); hard end **07:47:10 UTC** (01:47:10 CST), including review and findings. Stop earlier if the decision is adequately supported. No reset/extension or additional research campaign.
- Product remains frozen at `fe5916157e582b4d22ef1063ffe78a8ba3c83608`; prior binary/hash and first trial are retained separately. Planning entered at `0266c990d18157b4cc9c46191278fa581063b3b2`.
- Root owns scratch assessment and records. Existing CDC Sol6.1/high independently inspects source/APIs and reviews evidence, read-only. No CC implementation or new contributor/context is required.
- Pin the actual released dependency; distinguish release code, current upstream code and documentation. Check supported APIs/configuration rather than assume a single inspected path is unavoidable. No local library patch/fork/vendor workaround will be implemented.
- Focus executable checks on the prior existing public play/pause/status/quit flow with a real independent MIDI pipe, plus minimal lifecycle controls that directly resolve a remaining question. Use standalone Rust/Cargo outside product source, existing fixture/binary, unique owned resources, documented APIs, exact PID/path observations and bounded runs. No native endpoint, Python or new product test hook.
- Do not reimplement general process supervision/terminal emulation. Disclose every adapter and topology change, expected error and forced/manual cleanup. A green sample cannot prove async-signal safety, all-terminal fidelity or universal process-tree cleanup.

## Decision criteria

| Question | Evidence needed | Decision boundary |
| --- | --- | --- |
| Spawn safety | Actual call ordering, relevant Rust/POSIX contracts, supported spawn alternatives, released/upstream status | A known applicable contract conflict needs a supported resolution before normal adoption; a passing run is not a waiver. |
| MIDI stdout | Native override or minimal external adaptation preserving pipe semantics; separate strict MIDI and screen observations | Distinguish file sink, real pipe, deliberate pressure and exact foreground topology. |
| Lifecycle | Normal and applicable failure/drop behaviour; known worker/group/path state and terminal/capture guarantees | Do not count direct-child exit as complete output, descendant cleanup or full Termios restoration. |
| Net simplification | Actual existing helpers/families replaced, shared code still needed, minimal justified additions | Recommend adopt, partial adopt or defer/reject the assessed release with concrete coverage boundaries; avoid both default custom infrastructure and adoption by popularity. |

## Pending observations

Initial source inspection confirms 0.11.11 Unix spawn builds its own std::process command and falls back to portable-pty only for specific unsupported conditions. The general pre_exec path iterates `/dev/fd` and allocates. Applicability, supported alternatives and upstream state are being checked; this entry is not a final conclusion.

The earlier cleanup proposal stays unchanged during this follow-up. New findings and the independent review will be appended here, with raw observations and reproducible Rust source, before returning to Duncan.

## Findings and recommendation

**Recommendation: defer adopting the released termlens 0.11.11 Unix process orchestrator under our current post-fork safety contract. Retain termlens as a strong conditional choice for ordinary screen/dialogue tests once that specific issue has a supported resolution.** This is a decision about the assessed release and contract, not a conclusion that its approach is unsuitable or that all terminal support should be written locally.

The capabilities are better than our first trial established. A **31-line assessment-only exec adapter** preserved a real independent MIDI FIFO while termlens owned the terminal. Four focused controls passed concurrently, including parent SIGINT, full-pipe failure and post-exit terminal settings. Consequently, stream separation and post-exit terminal-state comparisons are adaptation costs, not intrinsic blockers. The unresolved spawn path is the concrete blocking issue. Deliberate terminal no-drain and exact foreground-host cases still need separate ownership even after a spawn fix.

No cleanup-plan, ledger or project-plan choice is changed by this return. No dependency or product source was edited. Source remains `fe591615`; product binary, working README, app_cli.rs and Cargo.lock hashes match the prior frozen receipts. No hardware endpoint was selected. Stop the assessment now that the adoption decision and its limits are supported; no need to consume the full cap with a stress campaign that cannot establish async-signal safety.

### 1. Released/upstream identity and spawn safety

The current Cargo index lookup reported **0.11.11**, recorded in [the lookup receipt](followup-probe/observations/oxurack-termlens-current-release-20261129.log). It is the release actually compiled here. Its packaged VCS metadata identifies `f4bcbfe4d47f91723a71ccfb685277683615ec1d`, path `crates/termlens`. The Git remote HEAD lookup identified **`d7c0285202cff324a482837262e05c0c21796675`**. That pinned upstream workspace still declares 0.11.11 and retains the relevant allocating spawn code and thread ordering. Cached docs.rs latest pages sometimes returned 0.11.10; they are not the release identity oracle. Source hashes are [retained](followup-probe/observations/source-hashes.txt).

**Source-grounded applicability:** TerminalBuilder starts `termlens-pty-writer` and `termlens-pty-reader` before `spawn_child` (`terminal.rs:2424–2446`). The subsequent Unix pre_exec calls `std::fs::read_dir("/dev/fd")` and collects descriptor numbers into an allocating Vec (`spawn.rs:192–196`). A fresh, otherwise single-threaded helper therefore does not make this path single-threaded. `--test-threads=1` also cannot remove the library-created threads.

Rust's [pre_exec safety contract](https://doc.rust-lang.org/std/os/unix/process/trait.CommandExt.html#tymethod.pre_exec) warns that allocation, environment access and locks are not generally safe in this post-fork context. [POSIX.1-2024 fork](https://pubs.opengroup.org/onlinepubs/9799919799/functions/fork.html) requires async-signal-safe operations between a multithreaded fork and successful exec. Root independently read the official POSIX text using host curl after the browser fetch returned 403. This is a confirmed source-level conflict with our required contract; **no deadlock, exploit or memory corruption was reproduced**, and a passing runtime sample cannot decide it away. No allocator/platform exception was established.

Pinned primary source: [thread/spawn ordering](https://github.com/vyncint/termlens/blob/d7c0285202cff324a482837262e05c0c21796675/crates/termlens/src/terminal.rs#L2424), [pre_exec](https://github.com/vyncint/termlens/blob/d7c0285202cff324a482837262e05c0c21796675/crates/termlens/src/spawn.rs#L151). The upstream [security rationale](https://github.com/vyncint/termlens/blob/d7c0285202cff324a482837262e05c0c21796675/SECURITY.md) explicitly describes the hook as following portable-pty; the source comment acknowledges allocation. That rationale does not establish an async-signal-safe allocating path. The inspected portable-pty 0.9 fallback also enumerates descriptors and allocates, so forcing fallback is not an identified resolution. Manipulating SIGCHLD to force fallback would additionally lose child-status guarantees.

**Supported alternatives checked:** Cargo feature declarations, the complete public method index for Terminal/TerminalBuilder, spawn dispatch/fallback, and Screen constructors/parser were queried and relevant implementations read. No supported alternate safe-spawn setting, external-child/PTY-FD attach, or raw ANSI-feed public API was found. `Screen::parse` reads termlens' formatted size/cursor snapshot format; it is not a terminal-stream emulator. The emulator module and construction internals are private. This is a focused API/source assessment, not a full dependency soundness audit.

A bounded public issue/PR query (`repo:vyncint/termlens (pre_exec OR "async-signal-safe" OR "after fork")`) returned four closed items; [the summary](followup-probe/observations/upstream-issue-search-summary.json) records the result set. The initial custom-spawn change, [PR566](https://github.com/vyncint/termlens/pull/566), addresses exec-error reporting; the checked source still contains the allocating enumeration. No supported resolution was identified in that bounded search or the pinned source. This is not an exhaustive claim about all discussions. No maintainer was contacted and no issue was posted.

### 2. Separate stdout: real pipe support works with small adaptation

The new [standalone Rust package](followup-probe/Cargo.toml) uses the actual unchanged Oxurack binary and existing LFO fixture. `src/main.rs` records baseline tty/SID/PGID/Termios, opens a test-owned FIFO as stdout and execs the product, retaining its PID and PTY stdin/stderr. The test opens only the FIFO reader; after optional prefill no observer writer is kept alive. All FIFO reads are nonblocking with a 1MiB assessment cap and explicit deadlines. This is a **real named pipe**, not the file sink from the first trial, and requires no product flag or source change.

Termlens' public builder still has no independent stdio override, so this adapter is real first-party glue to account for. It is not a supervisor: it does not launch/manage another child after exec. The total follow-up assessment includes 351 lines of tests/measurement/oracles plus the 31-line adapter; do not claim those lines are a production-ready fixture or a replacement for the entire 12,916-line integration target.

The successful normal-quit and SIGINT controls each produced eight strict newline-complete MIDI rows, with the seeded first note pair and explicit final all-notes-off/all-sound-off messages; no terminal diagnostics entered the MIDI stream. The reader reached actual FIFO EOF after product exit. The pressure control filled the FIFO to a real WouldBlock (**8192 bytes on this run**), retained that exact prefill, read nothing until exit and then obtained exact prefill-only bytes plus EOF. The terminal remained under termlens observation throughout.

**Parity boundary:** named-FIFO open semantics and this 8KiB capacity differ from the existing anonymous-pipe/prefill contracts. This does not discharge the old exact 65,536-byte fixture, every partial-delivery classification or foreground-host bracket. It establishes that independent MIDI pressure is feasible alongside termlens' continuously drained terminal; the earlier blanket concern about continuous draining must be limited specifically to the terminal stream.

### 3. Lifecycle controls and capture/terminal observations

The single host run used standard Cargo parallel execution. [host01.log](followup-probe/observations/host01.log) reports **4 passed, 0 failed, 0 ignored, 3.04s**. One compile attempt failed on ambiguous u128 timing conversion; [its log](followup-probe/observations/compile01.log) and [source variant](followup-probe/observations/compile01-source.rs) are retained. Checked u64 conversion fixed the assessment only. Final standalone fmt and strict all-target Clippy passed. Product-wide gates were not run.

| Control | Observed result | What it establishes / does not establish |
| --- | --- | --- |
| [Natural quit](followup-probe/observations/quit-GOV5zc/observations.json) | Product13643 exit0; eight MIDI rows; MIDI EOF and terminal Eof result; baseline/post-exit Termios representations equal; product/group/two recorded helper PIDs absent; exact IPC paths naturally absent. | Direct-session normal dialogue and explicit cleanup/terminal observation, not arbitrary descendants or all terminals. |
| [Parent-only SIGINT](followup-probe/observations/sigint-3huHcY/observations.json) | Product13646 exit0; eight rows including cleanup, both EOF observations, matching Termios representation, recorded PID/group/path absence. | Supported direct signal plus application shutdown; not proof that raw Ctrl-C input or a foreground-group signal is equivalent. |
| [Held full MIDI FIFO](followup-probe/observations/held-pipe-OQVAwu/observations.json) | Product13644 exit1 after the observed oldest-row deadline; exact8192-byte prefill only, EOF; matching Termios and recorded process/group/path cleanup. Screen reports product-driven forced trace-helper recovery/SIGKILL. | Expected bounded application failure under separate stdout pressure; observer did not force product exit. Do not call forced helper recovery a naturally successful MIDI drain. |
| [Drop while playing](followup-probe/observations/drop-live-nwvAdJ/observations.json) | Product13645/group/two helpers absent after library Drop; two IPC directories remained and were explicitly removed after known PID absence. | Emergency process cleanup observation only. **Not clean product shutdown, natural IPC cleanup, full Termios restoration or complete MIDI capture.** A passing control here requires honestly recording these incomplete semantics. |

Termios is compared using the complete nix Debug representation captured before product exec and queried from the recorded slave after product exit while termlens still owns its master. The baseline includes flags, control characters and speeds. This is representation equality, not a typed Eq or cross-platform test. Opening that slave for the final query occurs only after wait_exit and it is closed before the terminal EOF check. It does not establish restoration while the product is still alive, or the old non-session-leader foreground-host topology. Post-exit equality alone also cannot attribute restoration to product code rather than terminal lifecycle effects; that is another reason the original parent-live bracket remains required.

Known process checks use nix's PID/group probes, distinguishing ESRCH from errors. Both worker PIDs are discovered as direct children of the actual product. Their exact IPC paths use try_exists. The rack's process group was absent in each control; helper groups were not independently inventoried and arbitrary escaped descendants were not exhaustively excluded. In the successful run, cleanup observations and manual cleanup were persisted before the final cleanup assertions; earlier assertion-panic durability was not assessed. The conditional cleanup poll collapses an intermediate probe error into retry, but final required probes remain checked; no observed query error occurred. This assessment source is not offered as accepted replacement support.

`wait_exit` alone still does not guarantee complete capture or full descendant cleanup: its implementation permits a 500ms EOF-drain grace to expire, and Drop skips group signaling after reaping the leader. These tests add an explicit terminal Eof wait, pipe EOF, actual PID/group checks and filesystem observations; they do not turn those checks into library guarantees. Continuous PTY draining is incompatible with the existing tests that deliberately leave terminal output unread. No public pause-drain/raw-FD control was found.

### 4. Net simplification: concrete replacement boundary

References below name frozen `crates/oxurack/tests/app_cli.rs` owners, not a delivered patch. No new line-count target or coverage waiver is proposed.

| Existing responsibility | Potential established replacement | Custom/domain work still required |
| --- | --- | --- |
| Ordinary run/run_with_env617–868 and TempDir879–934 | assert_cmd + one fixture owner; **independent of termlens** | Child-local environment, fixture/seed and exact output expectations. Do not credit these deletions to termlens. |
| Normal direct PTY allocation/spawn, input writes, pumps, waits and resizing:3221–3787 | TerminalBuilder, send/wait/resize and screen APIs after a supported spawn resolution | Small independent-stdout adapter; explicit EOF/known ownership/Termios checks when required; domain response freshness. |
| Escape stripping and menu painting helpers:4500–4639; ordinary editing/history flows3939–4167,5378–6353 | Real screen/cursor/cell observations and key input | History/config semantics, partial-input and completion acceptance oracles. These business tests are not obsolete merely because their support changes. |
| MIDI-only pressure:9557–10206 | Termlens can continue observing the terminal while a separate pipe is controlled, as demonstrated | Real pipe creation/prefill/read fences, exact byte accounting, retained error/cleanup oracles. Current FIFO trial is not existing anonymous-pipe parity. |
| Terminal unread/slow-output pressure:7682–8153,10207–10417 | Stock continuously draining termlens is not a replacement | A small deliberately controlled collector and its precise no-drain/read-fence ownership remain necessary. |
| Foreground-host topology and parent-live restoration:11270–12916 | Termlens could potentially own the outer terminal, **not demonstrated here** | Host/rack separate identities, foreground ownership, before-product-exit restoration bracket and owned cleanup. No credit for deleting this owner from these trials. |
| Private editor IPC/credit/failure controls:4658–5124,6354–7681 | No direct replacement of protocol oracles | Typed IPC peers, admission/credit/ACK and error controls; pressure collection where the contract requires it. |
| Scope complete-frame/CSV and diagnostics correlation | Screen observations may complement current checks later | Existing sequence/epoch/capture relationships and raw-transport obligations remain. No Scope feature or new Scope scenario was evaluated. |

**Consequences:** adopting a resolved termlens release could remove commodity direct-terminal automation and handwritten escape interpretation from ordinary UI tests. It will not erase our application oracles, deliberate unread streams or all hosted-process support. Because specialized callers still share current helpers, an exact global deletion count would be invented without a per-case migration patch. Consolidate/reuse those owners rather than creating a second permanent generic layer alongside them.

The already-used underlying vt1000.18.1 dependency exposes a public Parser byte-feed/screen API, unlike termlens' private emulator. That source boundary was inspected only; no alternate integration, capability comparison or adoption decision was undertaken. Whatever is later chosen, the need for specialized ownership does not justify writing a new ANSI emulator. Further alternative-library work would require its own agreed scope rather than using the remainder of this budget by default.

## Independent review, limits and next decision

CDC independently read the release/public API, source ordering and primary Rust/POSIX contracts, and reviewed the saved four-control source/results without executing or editing them. Review supports the stated FIFO/Termios/known-cleanup observations and found no false pass for those observed assertions. It explicitly limits representation equality, process population, direct-session topology and viewport claims. Root independently verified the current release lookup, pinned upstream source and primary fork contract.

Evidence is one macOS arm64 run of four selected controls, not a statistical reliability campaign, Linux/Windows test, full integration-target migration, adversarial memory audit or safety proof. The upstream policy's resource bounds were read, not exhaustively verified. No additional stress test could resolve the source-level async-signal contract by merely staying green.

For Duncan's review: defer the assessed orchestrator release; retain conditional adoption rather than redesign the whole terminal layer as if the library had no value. The concrete re-entry condition is a supported upstream spawn resolution or a documented supported path satisfying the same contract, followed by these focused checks. Any upstream question/report should be authorized separately; no local fork or automatic external posting is recommended here. Do not silently waive the safety rule or assume the solution is a new test-host framework—the library-created threads invalidate that simple workaround.

The cleanup plan stays at its previously reviewed proposal, **unrevised and unexecuted**, until Duncan reviews these findings. No audit row is accepted, prior evidence rewritten, correction budget reset or Scope/main/CI work resumed.

**Stop receipt:** investigation stopped decision-supported at 2026-11-29 07:17:57 UTC. Final record checks and the scoped planning commit follow within the original 07:47:10 UTC cap; no additional trials or inquiries are scheduled by this return. CDC's final read-only report review requested the earlier-assertion durability qualification above, which is included. This is independent assessment review, not product acceptance.

## Later practical-risk disposition — 2026-11-29

Duncan requested reconsideration of this recommendation against actual project exposure, unknown likelihood, established practice and the demonstrated cost of custom support. The [practical reassessment](practical-risk-reassessment.md) now recommends dev-only adoption for ordinary UI tests with an explicitly tracked nonblocking operational risk, rather than an automatic upstream-fix prerequisite. The source observations and trial limits above remain evidence; this dated entry changes the recommendation for review, not the underlying facts. No new experiment or implementation was performed, and the cleanup plan remains unchanged pending Duncan's review.
