# Slice03 CC handback — refinement02 (2026-11-26)

## Proposed state

CC proposes implementation evidence for software criteria CC-01 through CC-08 and reports CC-09 still pending. No row is marked accepted or done in the ledger. This is a review handback, not slice closure. CDC must independently inspect/reproduce and decide dispositions; Duncan's selected-controller seeing/hearing witness remains required for CC-09.

## Source and records

- Source branch: `codex/arc07-controller-config`, frozen from `21805a823295ad514fef8b630535df2d6dcf6944`; final commit receipt will be appended after commit.
- Planning branch: `planning`, issue base `95b3cfb92538d04a35ec3936e67d7258bf560a40`; final commit receipt will be appended after commit.
- Exact source file hashes and precommit diff digest: `artifacts/cc-iteration02/final-source-freeze.json`.
- Current gate outputs, raw process evidence, and full failure/retry record: `artifacts/cc-iteration02/` and the chronological `execution-notes.md` appendix.
- Human route: exact listed nanoKONTROL2 first slider and knob; output MIDI Bus1 to PatchWork/Zebra omni. Never select the separate nano keyboard. Current device assignments are not presumed: discover each control with no output using `controller status`/`last_cc`, edit the config copy, then conduct the separate live witness. No CC/CDC endpoint has been opened.

## Limitations carried forward

The earlier guard lapse, broad path traversal exposure admission, missing historical pre-run hashes, failed and retried PTY/process runs, and run07 unavailable full buffers remain preserved in prior notes. The default-mode `make test` initialization failure is retained separately from successful host retries. No correction reclassifies an earlier attempt. All nine slice rows and all parent rows remain OPEN pending CDC review and, for CC-09, the actual operator witness or a separately authorized disposition.

Source implementation is committed at `c6a4c6e06eb37c91e7e5dcee1cc82718c9178fb1` on `codex/arc07-controller-config`; its parent is the frozen base recorded above. The planning evidence/artifact commit receipt will be appended to the execution notes after that commit.

Planning handback commit: `7a509e8b84029a6c326656e6090ba20f9386e4ad` on `planning`, parent `95b3cfb92538d04a35ec3936e67d7258bf560a40`; it contains the named Slice03 records and `artifacts/cc-iteration02/`. X and W are cleanly released to CDC for independent review; the unrelated pre-existing untracked audit artifact remains untouched. All Slice03 rows are still OPEN.


# Slice03 CC handback — refinement03 (2026-11-26)

## Proposed state

CC proposes software evidence for CC-01 through CC-08 only. All nine canonical ledger rows remain OPEN for CDC disposition; CC-09 additionally awaits Duncan's actual physical seeing/hearing witness. This is a proposed handback, not acceptance or Slice03 completion.

## Refinement03 corrections and proof

- The README discovery and live commands now pair the shipped controller RON with the actual `turing-machine-lfo.ron` fixture. The discovery process is explicitly quit before its copied RON is edited. The witness recipe gives the full four-selector Scope sequence, watch/get/play/status observations, 100×100 terminal minimum, strict MIDI stdout redirection, paused save and fresh saved-patch reload. It retains Duncan's current MIDI Bus 1→PatchWork→Zebra omni route and expressly excludes the separate nano keyboard. CC0/CC16/channel1 remain sample values, not observed device assignments.
- The focused harness parses both actual README patch/config launch pairs and runs the LFO patch with a copied shipped config against only `--controller-input-name __nonexistent_review_port__`, without an output selector. The host run reached the exact no-match result after target preflight (exit1, stdout empty, all hooks unset); no endpoint was opened.
- The mapped/direct 1,000-sample equality now compares the saved replay against an independent original-fixture rack edited through public setters; both saved getters are asserted. Wrong control keeps mapped frequency equal and only q differs. The added sample300 same-target test observes exact `.25→1.0→0.0` FIFO `Command` changes, counters2 admitted/applied, zero pending/rejected/retired, no sample/Scope advancement and no MIDI output.
- The debug PTY harness now writes failure raw before cleanup, records primary and cleanup errors, and fails on terminal state false or unreadable. The exact same guard has direct false and None negative checks. The real focused successful process restores complete termios and exits0.
- F13 attribution is corrected in chronological `execution-notes.md`: the old Scope hooked SET q=.5 and actual focused CC sample300 q=.25→1 are distinct. The latter's exact status has accepted1/applied1/ignored1/rejected0/retired0 and last unmapped CC(3,74,17). This software-only fixture emitted zero MIDI rows and is not an audible/controller-reception witness. The no-default02 `cargo doc` log was API generation, not doctest execution; both executable doctest modes were freshly run in03 and passed1 normal plus3 compile-fail doctests each.

## Frozen evidence and gates

Source base was `c6a4c6e06eb37c91e7e5dcee1cc82718c9178fb1`, branch `codex/arc07-controller-config`. Final fmt check preceded freeze. Exact file hashes and binary diff are in `artifacts/cc-iteration03/source-freeze.json`; gate logs and complete population comparison are in `artifacts/cc-iteration03/gates/`. Default/no-default all-target runs each have22 complete blocks, including two zero-test blocks and a singular block; totals are359 and357 passed, no failures. Comparing actual per-block expanded names against the expressly named accepted b3 stdout files removed no names; all132 old rack-live test names remain and current rack-live has152 (+20). Both doctest modes, strict workspace Clippy, whole host `make test`, and `make lint` passed. Fresh focused host process run passed after a fresh default build. Restricted focused run01's MIDI-support initialization failure remains preserved separately; no cause is inferred.

Earlier02 full completion, PTY, trace, shutdown, Scope and live-Scope suites, docs and build receipts are retained with applicability because 03 changed no runtime or those suite sources; the changed focused suite was rerun fresh. The exact full host `make test` and lint gate are also fresh in03. All prior failures and limitations remain in the execution notes.

## Human witness and boundary

Duncan's requested exact input is the listed nanoKONTROL2 first slider and first knob; his intended output is MIDI Bus1→PatchWork→Zebra omni. The first slider/knob current assignments must be observed and used to edit the config; the nano keyboard is never a fallback. The README now provides the literal discovery and witness sequence. CC has opened no input/output endpoint. Physical parameter-change observation, seeing/hearing and acceptance remain pending under CC-09.

Source implementation is committed as 72bac54b07cf493451a1e11c8f3b2279f490ee32 on codex/arc07-controller-config (parent c6a4c6e06eb37c91e7e5dcee1cc82718c9178fb1). Planning records/artifacts commit e0ec5fcdfd1d95de5b6caeeaec09b4a21d3fa1a3 contains the Slice03 notes, ledger, report and iteration03 artifacts; the exact-receipt follow-on and clean X/W/index release are recorded in execution-notes.md. No row is marked done or accepted; CDC is the independent reviewer.

# Slice03 CC handback — refinement04 (2026-11-26)

## Proposed update

CC proposes only CC08 runbook convergence. CC01–07 retain their CDC accepted72 dispositions and exact72 applicability; CC09 remains open until Duncan completes the requested physical first-slider/first-knob seeing/hearing/clean-stop witness. No endpoint was opened, no musical acceptance is claimed from software tests, and no Slice03 row is newly accepted or closed.

## Canonical runbook and focused proof

README now describes exactly the discovery, live witness, and fresh Patch-only reload flow in executable order. Each launch explicitly unsets test hooks and redirects strict MIDI stdout. The parser checks the literal three argument blocks, discovery quit-before-edit, live-before-prompts, save/quit-before-reload, and absence of config/input/output selectors from the reload. The docs guide points to this canonical section. NanoKONTROL2 first slider/knob assignment values still require observation and RON edit; the separate nano keyboard is never selected. Current route intent is MIDI Bus1→PatchWork→Zebra omni; final human hearing remains pending.

A fresh default rack-live example build exited0; the exact whole focused controller/config suite ran immediately afterward in explicit host mode and passed. Discovery/live parser-derived negative shapes each returned the exact unavailable maximum input-index error before connection, exit1 and stdoutempty, with all hooks unset. Live included a fake output name solely to prove the unavailable index short-circuits output setup. A CLI-created LFO Patch saved q=.75 and frequency3; the third actual README reload shape used only that Patch, reported controller disabled and both values, and exited0. Raw args/mode/stdout/stderr/stdin and receipts are under `artifacts/cc-iteration04/focused-host-run02/`. The full focused suite also passed its config/history/lifecycle/debug-CC tests; sample300 software receipt is separate from and does not claim native input or audible MIDI. Exact manifest and post-fmt freeze are `artifacts/cc-iteration04/source-freeze.json`; no product/harness bytes changed afterward.

Committed source: `3626634c4399afc9f5cfd1226df350b02beca8aa` on `codex/arc07-controller-config`, parent `72bac54b07cf493451a1e11c8f3b2279f490ee32`, exactly README.md, the focused Python harness, and optional canonical docs link. CC's evidence is proposed for independent review, not acceptance. All nine row status fields remain OPEN; CC08 needs CDC review and CC09 needs the operator witness.

Exact planning evidence/artifacts commit `2dc98a79ba2c83d4b8dbc5ac8cbed45d47908e68` on W (`planning`), parent `63c209e403d1df24d55f2b9b6801ab0a073360e6`; only the named Slice03 records and refinement04 artifacts. Source commit `3626634c4399afc9f5cfd1226df350b02beca8aa` on X (`codex/arc07-controller-config`), parent `72bac54b07cf493451a1e11c8f3b2279f490ee32`; exactly the frozen three source paths. X was clean; W had no staged or scoped changes remaining, with only its pre-existing untouched audit path reported untracked. CC releases X/W/index to CDC. All nine rows remain open pending independent disposition and the hardware witness.


## CDC current software disposition —2026-11-26

Project v3.111 / Arc07 v3.36. CDC independently accepts CC01–08 at source3626634c4399afc9f5cfd1226df350b02beca8aa; CC09 remains OPEN for Duncan's actual nanoKONTROL2 first-slider/first-knob physical control, seeing/hearing and clean-stop witness on MIDI Bus1→PatchWork→Zebra omni. Slice03 remains UNCLOSED. Four of five correction passes executed; one remains, no reset. Fresh final362 fmt/build/full focused suite and all three actual README launch shapes pass. Unchanged Rust/runtime/six-suite inputs retain the full independent72 matrix; the fresh default binary is byte-identical. No active CC assignment. Source/W/index are released after the scoped software acceptance commit; root may deliver the concrete witness runbook. All three arc rows and P01–06 remain OPEN; P07 unchanged. No successor Slice04, arc composition, main mutation, merge/push/PR/release, new inquiry, external message or memory update. Full Slice03 closure, CDC retrospective and final bubble-up await CC09's actual result/disposition.

The refinement04 handback's final all-nine-OPEN boilerplate was inaccurate: canonical CC01–07 already DONE at72. Preserve that historical attestation; current independent CDC review now marks CC08 DONE and only CC09 OPEN. This is software acceptance and witness handoff, not Slice03 closure. See cdc-verification.md final362 section and artifacts/cdc-review/final-362.
