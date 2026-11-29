# Slice03 — owned process fixtures

Version 1.0, active, 2026-11-29. Baseline is accepted Slice02 `0b4be59c3ab1dc8b4294031500c9d87540e88654` on `codex/terminal-tech-debt-cleanup`. Parent: [Arc16](../arc-plan.md). Shared maintenance corrections are2/5; this initial slice does not consume or reset them.

Remove the remaining generic run/Output, query runner and custom general temporary-directory owner. Use the already selected assert_cmd/assert_fs tools directly for finite ordinary callers. Keep only the concrete typed-Termios, private protocol, unread-output and foreground-host support that the real scenarios require. Repair all nine source-pinned audit findings with direct typed propagation, small policy controls and the existing actual composition tests. No fake child/backend, fault-injection platform, supervisor, dependency, renderer or new scenario.

CDC has inspected the complete generic runners/fixture owner, direct constructor/finalizer/Drop, hosted release/Drop and all affected symbol callers. The implementation shape and discriminating oracles are in [cc-prompt.md](cc-prompt.md). A fresh selected gpt-6-luna/high CC implements this new domain; CDC gpt-6.1-sol/high independently reviews. Root holds overlap. Existing accepted CLI/UI behaviour remains a consumer, not a reason to retain obsolete machinery.

CC exclusively owns the four named existing source files and this slice's execution notes, proposed ledger, candidate closing report and artifacts/cc-initial until exact committed release. Source/README/cache/audit boundaries and all paused Scope/original03 human gates remain. Final application/Make/docs/Python-removal and assembled strict quality stay04; product-body lint sites are carried there.
