# Slice05 note history — ledger

Opened2026-10-31. Eight criteria, allopen;0/5 corrections executed. CC evidence is attested/proposed-done until CDC independently reproduces/disposes it in cdc-verification.md. Completed codec prototype is not runtime acceptance. Source95d5085; D4 binds.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NH-01 | Canonical note model, checked IDs/revisions and validated journal wire | Core tests; real deserialize/validate/apply; fixed invalid candidates | correctness-grade | D4 model/wire | open | — | Implementation pending |
| NH-02 | Legacy reads/save preservation and successful first-edit migration only | Duplicate/empty/arbitrary-version legacy; public failure snapshots | correctness-grade | D4 compatibility | open | — | Implementation pending |
| NH-03 | CRUD/authorship/history and journal full-list replacement are atomic | Exact history/counters; author/deleted/unknown/exhaustion and bulk rollback | correctness-grade | D4 operations | open | — | Implementation pending |
| NH-04 | Typed/owned producer receipts retain exact order, provenance and independent readers | Core/facade/queued messages; load/tombstone/batch/cursor assertions | correctness-grade | D4 plus D1 | open | — | Implementation pending |
| NH-05 | Snapshot/status/restart/load/unload retain one schema/note truth and admission boundaries | Candidate rejection, metadata/version, handle/MIDI/Scope/lifetime rollback | correctness-grade | D4 plus lifecycle | open | — | Implementation pending |
| NH-06 | Usable note list/add/edit/delete/history commands and documentation | Real CLI fullRON/recovery/watch; shipped runbook and second process | correctness-grade | D4 user task | open | — | Implementation pending |
| NH-07 | Continuing/fresh musical workflows preserve notes without changing engines | Existing200+1000/2000 MIDI/Scope/reference/negative regression with fixed journal | correctness-grade | Preservation | open | — | Implementation pending |
| NH-08 | Native/feature/lint/docs/example gates and truthful scoped return | Prompt matrix after final edit; scoped diff/per-row closeout | correctness-grade | Quality floor | open | — | Implementation pending |
