# Arc17 Slice05 CC result

**CC proposal:** CW01–CW05 proposed-done; CDC independent review/acceptance pending.

**Assignment:** `cc-prompt.md`, SHA-256 `8427794910e77a81c88f45fcffbe89f3ba4e75bdb1f16b72094b3e5a49297fae`.

**Source:** X commit `1a09c42` on `codex/ratcn-foundation-spike`, based on `2900495beba10c28797c8ddfce2656fc5fa53646`. Exactly the ten assigned package paths changed; no product/example source.

## Intake and contract

Read the issued prompt, complete current Arc17/Slice05 plans and ledger, source AGENTS, both complete current runnable handbook sections for Reedline and plots, all of the testing recipe, exact package manifest and relevant source/tests. Reused actual retained CF3.0.1/Rust2.0 ownership, concurrency, error, documentation and testing guidance. Read CLI-05/CLI-27; installed CLI-49 is absent and its body is not claimed. All Cargo/fmt commands used the explicit standalone package cwd.

Parent requires terminal stdin/stderr and redirected stdout before terminal controls; UI and diagnostics use stderr. One owned0700 TempDir contains the nonblocking UnixDatagram endpoint. Hidden child arguments are clap-derived and mutually required. The same-executable Reedline child publishes only an accepted typed gain/ordinal, as exactly9 bytes, before RESULT. Parent rejects malformed/zero/old ordinal (gaps allowed), scales a copy of ramp/triangle only, and renders via shared Chart code. F9 writes and flushes a fixed finite stdout fixture once. Natural exit requires child0, reader EOF/join, outer0 and closed namespace; post-spawn failures route through owned abort. Product protocol/supervisor was not copied.

## CW01–CW05 row walk

| Row | CC proposal | Evidence and limits |
| --- | --- | --- |
| CW01 | Proposed-done | Literal9-byte decode rejects bad length, zero ordinal and unknown gain; parent rejects repeated/old ordinals and accepts gaps. Real child commands produced fresh parent-applied ordinals1/2 before RESULT. No PTY response parsing, product RPC/ACK or lossless claim. |
| CW02 | Proposed-done | Scalar-only presentation copy leaves source/frozen cursor, gate, notes and events unchanged. Actual21×5 Buffer through the shared Chart path proves gain.50 triangle Dot(10,2), gain.25 Dot(10,3), prior peak blank and secondary foreground. Live parent gain changed .50→.25 while drafts survived refresh/view changes/120×44 resize. |
| CW03 | Proposed-done | Actual same-process shell wrapper redirected stdout to an owned file while stdin/stderr stayed on PTY. F9 matched independent literal bytes and did not re-emit. assert_cmd noTTY and direct termlens stdout-TTY guards reject before setup. File sink only; no pipe-pressure, raw-MIDI, device or production-wire proof. |
| CW04 | Proposed-done | Existing pane owns child/master/writer/reader/parser; parent owns socket and TempDir. Live flow observed child0/reader joined/outer0/namespace closed. Abort and terminal restoration are bounded/explicit. No injected arbitrary OS faults or process-tree/crash/universal cleanup guarantee. |
| CW05 | Proposed-done | README appends run command, keys, owners, tested geometry, limits and qualified migration/deletion recommendation. New scalar projection doctest and typed CLI parser control compile. Earlier recipes remain. CDC reproduction/acceptance pending. |

## Dependency and attempt qualifications

Normal Cargo resolution added exact clap4.6.7/tempfile3.27.0 and11 transitive packages (13 lock additions total), with no unrelated version changes. Complete lock diff showed only those new package records and package edge. First sandbox dependency resolution failed crates.io DNS before compilation; authorized host Cargo resolved the assigned versions. A separate metadata command attempted uncached Windows-only winapi0.3.9 extraction into the restricted local registry and failed EPERM; it did not cause a lock workaround.

First live attempt failed at explicit Terminal::clear cursor-position query under termlens. Root approved removing that redundant clear. Sandbox retry then failed binding the owned AF_UNIX socket with EPERM. Host-access retry completed child/reader/outer/namespace naturally, then exposed two invalid test assertions against child text after alternate-screen restore. Removed only those assertions; in-flow RESULT#3 and child/cleanup outcomes remain independently observed. The repeated full feature matrix passed. First strict Clippy reported helper arity/nested-if style, fixed with a concrete config and let-chain, no suppression. Initial fmt output was formatting-only. Distinct attempts are preserved in receipts.

An early broad status query exposed only the protected `crates/oxurack/examples/rack_live/` pathname; no content was read/traversed, and there was no cleanup/stage/delete. Later status checks were exact-path or tracked-only. The protected path remains untouched.

## Final standalone-package gates

| Command | Outcome |
| --- | --- |
| `cargo fmt --all -- --check` | Pass. |
| `cargo check --locked --all-targets` | Pass. |
| `cargo check --locked --all-targets --all-features` | Pass. |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Pass. |
| `cargo test --locked` | 9 unit tests,2 doctests pass. |
| `cargo test --locked --features workbench -- --nocapture` | 26 lib units,1 CLI unit,2 plot integrations,2 Reedline integrations,2 workbench integrations,5 doctests pass. |
| `cargo test --locked --all-features --lib` | 26 unit tests pass. |
| `cargo test --locked --all-features --doc` | 5 doctests pass. |

## Bubble-up and migration recommendation

Retain/adapt `crates/oxurack/src/app/live/editor.rs`, `live/mod.rs`, `live/protocol.rs`, and `live/supervisor.rs` for editor, typed message and lifecycle ownership; keep `live/scope_live.rs` (`ScopeController`/`ScopeImage`) as the typed Scope boundary. Treat `live/scope_plot.rs` as a candidate presentation to replace only after approved typed Scope projection has literal and live equivalence evidence. Preserve accepted lifecycle/shutdown ownership, data-only stdout, typed history/identity, explicit credit accounting and fair scheduling. Host/process placement, payload, final commands and product history remain decisions.

Delete the specimen-only AcceptedGain datagram, hidden clap mode, TempDir namespace, fixed stdout fixture and shell wrapper; do not bypass the accepted supervisor. A terminal cell proves presentation, not sound or delivered MIDI. No product work, Arc closure or successor is authorized.

## Finite artifact inventory

This iteration adds exactly four files under `artifacts/cc-initial`: `slice05-execution-log.md`, `slice05-failures.txt`, `slice05-workbench-live.txt`, and `slice05-final-matrix.txt`. Earlier Slice04 evidence remains unchanged. CC proposes CW01–CW05 done; independent CDC acceptance is pending.

## Iteration01 correction — CC proposed-done

**Prompt:** `cc-prompt-iteration01.md`, SHA-256 `e826afc229548fcf638dcb69960d6abb310ac58012d3dfd18e2802e1c2dd84d3`.

**Source correction:** exactly `src/workbench.rs` inline tests and `README.md` changed; runtime behavior is unchanged. The existing wire test now compares encoding against literal `[1,2,3,4,5,6,7,8,25]`, independently decodes that literal, and rejects a 10-byte packet. The existing parent-order test rejects repeated ordinal3 and older ordinal2, asserting ordinal/value remain unchanged after each rejection. README enumerates all three complete `set gain 0.25`, `set gain 0.50`, `set gain 0.75` commands and describes `ScopeController`/`ScopeImage` as retained control/identity with a bounded-ASCII image body; typed scalable plot payload remains future design.

**Focused gates (standalone package):** the exact wire selector passed 1/1; workbench library suite passed 26/26; workbench doctests passed 5/5; `cargo fmt --all -- --check` passed after formatting; strict all-target/all-feature Clippy passed. Full final output: `artifacts/cc-initial/slice05-iteration01-final-gates.txt`. First fmt check found only formatting in the newly edited test and is retained here as an earlier attempt; strict Clippy on that same preformatted state passed. An incidental `cargo fmt --all` was invoked from the planning worktree (not the required package cwd); it emitted no captured output and is not counted as a gate. All five prescribed gates were subsequently rerun from the explicit package cwd on the final state. The prior independently observed actual normal flow remains the one at source `1a09c42`; no flow rerun was part of this test/doc correction.

**CC proposal:** CW01–CW05 remain proposed-done based on the prior assigned evidence; this iteration closes the identified independent wire/order and guide wording gaps. Independent CDC review/acceptance is pending.
