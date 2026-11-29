# Slice02 acceptance ledger

All six rows are independently accepted at `0b4be59c3ab1dc8b4294031500c9d87540e88654`; shared maintenance corrections2/5. See [signed verification](cdc-verification.md). Current raw gates are in artifacts/cdc-iteration02; old failures and source-qualified receipts remain preserved.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| UI01 | Ordinary terminal automation uses direct dev-only termlens and one small fixed redirection | Complete source/lock/tree inspection | correctness-grade | RTA-04; approved risk disposition | done | reproduced; cdc-verification.md and tree.log | No new binary, emulator or supervisor |
| UI02 | History capacity/contents, recall/edit, PIPE exclusion and open-error behaviour survive | Current actual history case in both modes and cli:: | correctness-grade | Existing history case | done | reproduced; ui-graph.log, ui-no-graph.log, cli-graph.log | Original FileExists remains unexplained; sync-Termios remains03 |
| UI03 | Completion/edit/freshness/watch/save/reload business steps survive | Three workflows plus literal control, graph modes4/4; cli::12/12 | serious | Existing completion cases | done | reproduced; current raw gates and final source | Includes original.75, exact bipolar edited line and fresh sample0/runningfalse; no viewport claim |
| UI04 | Strict stdout and natural exit/EOF/known-helper termination are real | Actual current stream/EOF/PID assertions; inspected persisted3808 fixture | serious | Existing stream/lifecycle contracts | done | reproduced; signed verification and qualified fixture | Ordinary file sink; real pressure/Termios remain03 |
| UI05 | Replaced paths are removed and every mixed obligation retains an owner | Complete caller/source comparison and silent-drop walk | correctness-grade | TD06; RTA-04 | done | source and execution-notes.md | Two bodies/five helpers removed; explicit03/04 owners retained; no net line-reduction claim |
| UI06 | Focused graph modes/format/dependency checks pass; unchanged lint carry stays explicit | Independent UI4/0 each mode, cli12/0, fmt/tree0; strict Clippy101 | correctness-grade | Testing gates; approved carry | done | reproduced; artifacts/cdc-iteration02 | Retained21 test+six product occurrences, none UI; strict final arc gate remains open |
