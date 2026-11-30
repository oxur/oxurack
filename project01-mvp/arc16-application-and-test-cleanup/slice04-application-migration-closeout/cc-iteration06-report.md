# Slice04 iteration06 CC report

**Disposition:** proposed-done; independent CDC acceptance remains pending.

**Assignment:** `cc-prompt-iteration06.md` (SHA-256 `4d24d72f10b91ed5702126d30f9e86381294ff1bf600554bc8cfa4c35f7fef9d`). X began at `5590507cd0b9cfc83086e1b217b6baf21143fa22` on `codex/terminal-tech-debt-cleanup`; W began at `091a9be6d6b631c4e988a555143fd7e43e4bbad5` on `planning`.

## Intake and contract

I loaded the prompt, slice plan and ledger in full; W/AGENTS.md through its current iteration06 authority; Arc16's current allocator decision and CI01/F1/F2/G1/G2 rows; and the investigation report and complete 38-line probe log. The inquiry supports the collision mechanism and strongly supports the history incident, while G2's original PID and path remain unknown.

I completed the required guide reads: collaboration-framework 3.0.1 (full); project-management README (full), canonical-worktree lines 302–333 and top-down lines 202–256; implementation-prompt-authoring (full lines 1–524); methodology Autonomous Mode lines 326–550; rust-guidelines 2.0.0 (full); CLI testing (full lines 1–564); error-handling EH-01/EH-08/EH-12 and anti-patterns AP-33/AP-36/AP-59 named ranges. I read X/AGENTS.md in full, Cargo.toml in full, the specified source regions, relevant current Cargo.lock entries and resulting diff, the Makefile routes used below, and tempfile 3.27.0 Builder/permissions/tempdir_in, Unix creation, keep, and retry implementation.

The contract readback was: both runtime allocators must use stock tempfile creation under `/tmp`, explicit `0700`, role prefixes, and the existing 70-byte check before transferring ownership with `keep()`. That transfer is essential: a dropping `TempDir` would bypass the current owners' child-reap-before-removal policy. The four existing editor fixtures transfer immediately into `OwnedIpcDir`; their child guards and teardown remain in place. tempfile is an optional Unix dependency activated only by `app`. The one-time binary collision check establishes startup behavior for both seeded legacy names, but its trace-first red does not prove G2's historical cause or an editor-first red.

## Changes

- Replaced both PID/counter production directory allocators with pinned tempfile 3.27.0, `/tmp`, role prefixes and explicit `0700`; preserved the trace path bound and reap-aware cleanup owners. Allocation errors retain their I/O kind and gain operation/path context.
- Removed the two obsolete production counters and imports. The unrelated `app_cli.rs` `NEXT_TEMP` and cleanup record counters remain.
- Adapted the existing supervisor allocator test and added the trace allocator invariant test. Both check distinct live paths, role/root, the 70-byte bound, `0700`, and explicit cleanup.
- Migrated the four existing specialized editor fixture allocations into the existing `OwnedIpcDir` owner without changing worker commands, child guards, assertions or teardown.
- Added optional `tempfile = 3.27.0` under Unix dependencies and wired it to `app`. Cargo's narrow lock delta adds `tempfile` to oxurack's dependency list and its stock-default `getrandom` edge; no package versions changed.

Only the five assigned X paths changed. The pre-final source hashes match the post-gate hashes in `artifacts/cc-iteration06/source-freeze.sha256` and `post-gates-source.sha256`.

## Evidence and gates

| Check | Result |
| --- | --- |
| Pre-repair real binary, SHA `6fd6668187d0a0fcfefa760ae555ce7a19d3f140e4d0817ac61644c20612c3b9`, PID 74403, both legacy paths seeded | Exit 1; stdout 0 bytes; stderr `oxurack: File exists (os error 17)`; both sentinels unchanged. Only the two paths created by this run were removed. |
| Post-repair real binary, SHA `9559a762cc161591b0e3b337beaf92aa48579b6797bf7c138ccf712f98fc20b0`, PID 75722, both legacy paths seeded | Exit 0; MIDI stdout 0 bytes; ordinary paused banner; both sentinels unchanged. Only the two paths created by this run were removed. |
| Private allocator tests, actual `oxurack` binary test target | 2 passed, 0 failed. |
| Former graph-off history-open failure, graph-off app mode | 1 passed, 0 failed (58 filtered). |
| Former default maximum-line pipe failure, default app mode | 1 passed, 0 failed (58 filtered). The pass does not establish the original G2 PID/path or retroactively close its historical cause. |
| `make check`, all-feature workspace/all-targets plus doctests | Exit 0. Umbrella library 78/0, binary 176/0, default app_cli 58 passed/1 ignored/0 failed; all other workspace targets and doctests passed. |
| `make test-app`, graph-off application profile | Exit 0. App_cli 50 passed/1 ignored/0 failed/8 filtered; library 76/0 and binary 176/0; other selected targets passed. The eight filtered names remain active in the default profile. |
| Dependency trees, normal edges | Both no-app graphs exclude tempfile; app inverse tree shows direct `tempfile v3.27.0`. Both locked no-app library checks passed. |
| Strict quality/docs/whitespace | Workspace Clippy and fmt passed in `make check`; strict all-feature no-dependency workspace docs passed; five-path `git diff --check` passed. |
| Fresh `make build`, copy identity, ignore rule, copied-binary true-Null smoke | Build passed; `cmp target/debug/oxurack bin/oxurack` passed; `git check-ignore -v` reports `.gitignore:23:/bin/`; both binary hashes are `9559a762…fc20b0`; copied binary exited 0 with empty stdout. |

Raw commands, stdout, statuses, hashes and path/sentinel receipts are in [`artifacts/cc-iteration06`](artifacts/cc-iteration06). The pre-red command used fresh assignment-specific HOME/XDG variable paths, but did not create those directories; the trace collision exits before history/XDG access. Green and final smoke used newly created isolated directories. I did not traverse `/tmp` to enumerate tempfile's randomized internal path; normal owned cleanup remains covered by the retained reap-aware code path and the application lifecycle/profile tests.

The first `--locked` focused invocation stopped before compilation because Cargo required the authorized lock update; offline resolution changed only the direct tempfile/default-feature closure. A subsequent `--lib` filter selected zero tests and is retained as non-proof. The corrected `--bin oxurack` invocation selected and passed both tests. The first workspace fmt check reported only formatting in the new assertions; those two allowed source files were formatted and the final workspace fmt check passed. No unexpected runtime failure occurred.

## Commits and boundaries

- X source commit: `d0aaeced76c7e23a8ec8cc6d38b35ca65dca2e44` — exactly the five assigned source/lock paths.
- W record commit: pending at report authoring; this report and `artifacts/cc-iteration06/` are committed separately.
- X protected README hash remains `ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f`; its pre-existing user edit remains unstaged. The untracked examples directory remains untouched. The forbidden historical audit and parked Scope paths were not read, traversed, changed or staged.

G1/G2 and historical CI01-F1/F2 remain source-qualified/open; original allowances are not reset. No main, merge, push, remote CI, Scope, or endpoint work was performed. Independent CDC source/evidence review and acceptance remain pending.
