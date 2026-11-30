# Live interface

## Current delivery plan — version3.48, 2026-11-30 CST

**Status:** OPEN; planning-only reassessment after Arc17/01–05. Product implementation/Scope remain paused. This section supersedes the forward instructions in the dated records below; it does not amend issued prompts or reopen accepted children. [Project3.158](../project-plan.md) records Duncan's planning authority and release envelope.

### Capability and accepted inputs

Operate the persisted Clock/Turing Machine/LFO/MIDI instrument through a useful terminal: patch/edit/query/watch, real Reedline completion/history, bounded Scope, controller mappings and distinct external transport. Retain private application code in the umbrella oxurack binary, empty REPL/--patch/run entrypoints and data-only stdout. The chosen UI experience is Scope+command entry together, logs separately, opt-in initially. Default promotion is a later Operator decision, not this arc's automatic reward for passing tests.

Main f1681f49 includes the accepted runtime, application/test migration and Arc07 software through diagnostics/controller configuration. Original pins remain:01e582aed,02 095494e,05 9b593c2,06 124c3d8,08cf60656,09 77c9d924,10 76248be,03 software3626634. The old table's local-only and pending-software statements are historical. Arc17's independent research at58e8e2a supplies implementation lessons, not product or hardware acceptance. All three A-07 rows remain OPEN.

### Product path: two useful increments

Keep this work in Arc07; do not introduce a new UI-foundations arc. Proposed12/13 are reserved outline identities only, with no directories, open sets or CC assignments until selected. Each must fit one implementation/review context; if source-grounded authoring exposes a genuine split, retain every obligation and explain the split before issuing work.

| Owner / order | Before → after, scope and acceptance spine |
| --- | --- |
| Proposed12 — opt-in Ratatui terminal | Before: Scope ASCII appended to a Reedline prompt can consume the screen. After: actual oxurack offers a themed Scope/status/editor layout and switchable bounded logs view, while partial input/history/completion and replies remain usable. Present the existing immutable ASCII image through a small scrolling/insufficient-room adapter. Wire real rack commands/configuration and real Scope updates; no synthetic command/MIDI bridge. Deliver launch/help/README/maintainer guide and remove prompt-panel painting for panes mode in the same increment. |
| Proposed13 — typed scalable Scope | Before: a stable pane contains a bounded fixed-raster ASCII image. After: real bounded numeric/gate/note observations produce native Ratatui charts sized to the pane, with honest shared sample bounds, freeze/resume/epoch/retention semantics. Preserve public CSV/full-text access and Generated/Sent/cleanup distinctions. Remove the temporary panes ASCII adapter as this replaces it; retain the plain-mode renderer while it still has a caller. |
| Existing03 — controller witness | Eight software rows accepted; CC09 still requires Duncan's selected actual controller, seeing/hearing, saved patch/config reload and clean stop. Use the new UI rehearsal for both ledgers only if every observation is explicitly recorded. Earlier positive sound and flawed-screen reports remain partial evidence, not a missing witness manufactured from software tests. Four of five corrections already used. |
| Existing04 — external transport | Still unissued/no directory. Design distinct power versus START/STOP/CONTINUE and master/slave selection with the actual RT bridge. Keep facade stop/start, reset and seeded restart semantics unchanged. Requires actual chosen input/output for native witnessing; physical P99 measurement remains Arc08. An unavailable controller witness blocks its claim, not unrelated ready software. |
| Arc composition | Demonstrate the persisted four-family instrument, current UI/Scope, metadata/notes/completion, controller/configuration and transport together. Walk A-07-01–03 and all current/retired child obligations. Retain suitable unchanged independent evidence; run the actual assembled interactions at the integrated candidate. Arc13's entire future catalog is not an entry dependency for this interface demonstration. |

### Architecture and pre-authoring decisions

Prefer the existing supervised frontend as the Ratatui screen owner, leaving Bevy/rack/sample/native-MIDI ownership in the parent. Use the proven public portable-pty/vt100/tui-term route for real Reedline; it may require a nested editor child beneath the frontend. Before12's prompt, resolve that actual process/typed-IPC route, completion/history/credit owner, result/watch routing, EOF/SIGINT/failure cleanup and the parent's full-termios recovery. A small test fixture's normal exit is not production supervision proof. Keep supported plain/pipe/headless paths; do not replace them with the PoC.

Retain accepted protocol request IDs, admission limits, protected outcomes/credits, coalesced Scope/watch updates, command fences, urgent cancellation and fairness. Resolve the exact point where these messages reach the painter/editor without creating an alternative command service or parsing a visible RESULT. New panes output, replies, logs, errors and terminal controls need one physical-screen owner from the first delivery; coordination cannot be deferred to a later logs slice. Parent recovery guard is a recovery responsibility, not a competing ordinary painter. No mutex is held across formatting/draw/terminal I/O.

Protected command feedback and critical failures must remain accessible while the logs view is hidden: keep a visible status/editor outcome and bounded retrievable details. The precise renderer-observation/credit acknowledgement point must preserve the accepted delivery contract; receiving bytes or placing a reply in a hidden buffer is not automatically equivalent to painting it. Saturated credits must still retain/reject work honestly and leave the user's unsubmitted line editable. This is a pre-authoring production integration question, not something the specimen's fresh RESULT strings proved.

Use RatCN semantic roles and an explicit stderr Ratatui backend; stdout stays the product trace stream. Planned `--ui panes` must validate terminal stdin/stderr and a nonconflicting stdout before modes/helpers. Plain REPL and run/pipe behavior remain compatible. The PoC's fixed47-byte fixture and stdout-TTY rejection are useful test shapes, not adopted product data/exit policies. Confirm flags/help and concrete platform/feature support before issuance; do not silently promote dev-only PTY dependencies into runtime. RatCN0.1.1/Ratatui0.30.2/Reedline0.53.0/portable-pty0.9/vt1000.16.2/tui-term0.3.4 are tested starting points. bevy_ratatui remains an evaluated alternative, tui-input is not a Reedline substitute, and no async runtime is selected.

### Scope data and preservation contract

12 uses the current bounded ScopeImage body directly: immutable identity/capture metadata, no data parsing to recover numbers and no custom terminal renderer. Scrolling is presentation over retained data with visible bounds, not a claim the whole image fits. Preserve ordinary command access at244×62 and smaller sizes with an honest insufficient-room state; the research120×44 minimum is not automatically a new product minimum. Unknown/missing/zero geometry needs an explicit safe fallback or pre-control rejection, with plain/pipe behavior preserved. Exact regions/minimum/fallback and keyboard allocation are author-ready decisions tested with real input.

13 must derive a bounded private typed projection from actual Scope records, with source epoch/sample/window/retention metadata, selected native signal values and generated/sent/cleanup MIDI meaning. Preserve brief gates, missing/nonfinite samples, epoch breaks, unknown onset, crop and release semantics rather than using the toy fixture's pre-supplied note pairs. Freeze retains the observation; resize/theme changes reproject it without changing its identity or leaking later source values. Keep100ms/coalesced refresh and protected state fences unless a concrete authorized change is needed; UI frame rate is not MIDI timing. Decide private wire shape/version/limits from the actual product protocol before13 issuance. No new public plotting SDK or capture-engine rewrite is implied.

Start from the existing `scope_plot.rs` axis/coverage/value/MIDI-classification and note-interval logic/tests. Separate observation meaning from its fixed64-column raster, sharing that meaning with the plain text renderer where applicable; do not invent a second real-MIDI pairing engine from the PoC's known intervals. The80-byte ScopeImage line limit is a validation cap, not the raster width. Bound selected numeric payloads against actual frame/turn budgets and capture retention; do not serialize an entire ScopeCapture or hold a lock while preparing/rendering it. This is the concrete consumer for typed data, not an independent public-model project.

### Carryover and deletion

[Slice11](slice11-scope-viewport-sizing/slice-plan.md) remains paused with VP01–06 OPEN and1/5 history intact. Proposed12 owns screen/access/resize/interaction outcomes;13 owns scalable-chart portions. TD08 follows those owners. The original ≤57-row whole-ASCII-block fitting mechanism, test cell observer and parked41ec357 are not prerequisites to the new path. This mechanism replacement is explicit planning for review, not a claim those old numeric/cell criteria passed. After replacement ledgers are actually opened and the change approved, close11 as carried over with every row linked; do not rename it to reset an iteration count. VP06 placement was implemented by accepted Arc16 and needs reconciliation, not another source migration.

Keep plain-mode code with real callers. Remove only superseded pane/prompt adapters at their replacement's delivery, with positive command/Scope/stdout comparisons. Retain research source/history for its evidence; do not merge its package, gain datagram, fixed trace, hidden child CLI or test wrapper as application infrastructure. No Python, examples implementation, new virtual-terminal system, custom ANSI parser, unrelated lock refactor or general cleanup campaign.

During opt-in rollout, maintain plain mode for compatibility without growing a second advanced UI. At the later default-promotion decision, inspect remaining callers and explicitly decide which old prompt-painting adapters/tests can retire. Do not remove a supported plain/pipe/text path merely because panes became the default, and do not leave two independently evolving Scope-meaning implementations.

### Verification, docs, integration and next action

Use actual application binary tests: Rust Buffer/typed literal assertions; TestBackend for composed layout/resize; termlens for real editing/completion/history/view changes/refresh/quit; assert_cmd/predicates/filesystem fixtures for mode/stdio/config failures. Include actual product stdout captured separately during the same UI session, Scope CSV/text preservation, empty/default/--patch paths, normal and interrupt cleanup with current owners, and existing EOF regressions. File sink and normal completion claims stay limited. Retain accepted controlled-host timing policy and graph-off pressure exclusions; no blanket new pressure campaign, fabricated failed-output history or custom process harness.

Ship practical user commands and maintainer construction/testing/removal guidance with each increment. Public library API, private application components and discussed-first Rust examples stay distinct. Independent slice acceptance precedes separately authorized main integration/push and CI observation; verify integration drift. Main is the usable destination, not an excuse to postpone wiring until release. Current planning does not authorize those external actions.

Next: Operator review of this bounded production route, then source-grounded authoring of12's complete open set/code examples/oracles on a main-derived product branch. No sixth research spike, resumed11, CC implementation, endpoint opening or UI-default change is issued now. Arc17 formal close/retrospective and this planning decision remain separate records; its accepted children do not close Arc07.

## Version history — current reassessment

- 3.48,2026-11-30: Duncan's reassessment after Arc17/01–05 replaces the active scheduling with two useful product UI increments in this existing arc, preserves all VP/CC09/transport/composition owners, and defines runtime/API/testing/removal/docs/integration boundaries. No new acceptance or implementation authority; historical source/status text below is retained.

## Historical plan and decision record — through3.47

## Current reading handbook delivered — v3.47, 2026-11-29 CST

Approved maximum90-minute pass stopped early at its agreed source-map/first-spike condition and delivered [practical teaching guides](slice11-scope-viewport-sizing/artifacts/terminal-ui-reading-2026-11-29/README.md) with Rust guideline application. No code spike/product dependency/source change; old narrow inquiry stays partial/paused. RatCN remains the selected foundation; unresolved host/editor/Scope mechanisms are explicit. All VP/CC09 obligations remain open and no correction allowance resets.

## Current strategic research break — v3.46, 2026-11-29 CST

The Operator requests a source-led research/spike programme before further terminal UI implementation. [Initial notes and proposed sequence](slice11-scope-viewport-sizing/artifacts/terminal-ui-research-direction-2026-11-29.md) start with RatCN and retain Bevy/async/editor/Scope questions. The previous narrow compatibility check is paused/partial with no successful UI execution; its deadline does not renew. Proposed research budgets await agreement. All VP rows and CC09 remain open, no new CC execution or product dependency change. Earlier implementation and proposed-migration paragraphs are history/input.

## Current planning proposal — v3.45, 2026-11-29 CST

[Scope/Ratatui re-entry proposal](slice11-scope-viewport-sizing/artifacts/ratatui-reentry-plan-2026-11-29.md) is ready for user review. Scope and Reedline command entry together, separate logs and opt-in launch are user-selected. The proposed 30-minute compatibility check and later application increments remain unstarted; source/dependencies and original VP/CC09 gates are unchanged. Strategic implementation HOLD continues; the prior v3.44 status remains dated history.

## Current strategic HOLD / UI planning — v3.44, 2026-11-29 CST

The dated v3.42 execution paragraph below is historical and superseded by the [Nov28 strategic hold](slice11-scope-viewport-sizing/artifacts/strategic-hold-2026-11-28.md). Unaccepted Scope41ec357 remains parked and excluded from main. Arc16 cleanup is now delivered at main f1681f49 with green hosted CI; its formal closure is independently accepted by root (Project3.144 / Arc16v1.27). Accepted Arc07 software retains its original pins and is integrated; original03 CC09 and all existing human/project gates remain open. The examples/Python-placement instructions below were superseded by the completed private-app/Rust-test cleanup. The approved next step is a roadmap/cost-benefit planning checkpoint: Scope and command entry visible together, separate logs, opt-in first UI. No viewport/Ratatui code, resize probing, Slice04 transport or new arc execution is authorized. No budget or acceptance reset.


Status: active —v3.42,2026-11-28. Project3.117 / Arc07v3.42: Slice11 continues under preserved amendment01. The Operator requires Rust-only, discussed-first public demos in examples. Move only the current new viewport helper to private src/rack_live and new Python regression to tests/rack_live; add a short repository AGENTS policy. Existing rack-live and eight legacy Python harnesses remain placement debt, not a silent migration. Complete final-LF, truthful omissions and actual-cell oracle corrections; all six VP rows remain open,1/5 on execution, no reset. Same selected CDC/CC and serial ownership. Original03 remains8DONE/CC09OPEN/4of5; accepted10 unchanged. No main/native/04/Ratatui/publicAPI/newbinary scope.

Historical initial11status —v3.41,2026-11-28. Project3.116/Arc07v3.41: OperatorapprovedONLYSlice11Scopeviewportfix afterconfirmed62×244; sourcebranchcodex/arc07-scope-viewport-sizing fromaccaa51(rootCTLR_INPUT/coreMIDIfixes). FiveVProwsOPEN/0of5; child-onlywholeblockfit/reserve5ordinarycommandrows/explicitomissions, immutablecapture/CSV/native semantics preserved. OnefreshselectedLuna6/highCC aftersource-guidedcompactpacket; CDCsameSol6.1/high independentlyreviews/closes/retro/bubbleupthenSTOP11. Root/CDC HOLDduringCCsoleX/index+named11records untilcommittedrelease. ProtectedREADME9f44495... untouched/unstaged, main/refs/S/I/audit protected. Accepted10remainsclosed762; original03CC09OPEN/4of5unchanged; no04/main/merge/push/nativeplayback/Ratatui/views/arccomposition.

Historical10closedstatus —v3.40,2026-11-28 UTC. Project3.115/Arc07v3.40: Slice10 instrumentation ACCEPTED/CLOSED at76248be3eb8d41c64ed675676fc9ee0ff36217ac/all5UD/2of5corrections. DistinctselectedSol6.1/highCDC independently reviewed and reproduced: current9fRust365default/363nodefault/22blocks/158rack-live/zeroANYtargetnameloss, freshRecorder4controls/strict/fmt/builds, final762all8fullprocessmains andONEobservedtrace6completecases. ExactunchangedRust/input/date retention qualified; oldtraceFileExistscause/PID/rawgap NOTresolved. Usableoffdefault--ui-diagnostics NEW_DIR/runbook/3boundedrolelogs+fullvideo recipe delivered; actualpaint/visualfaultcauseUNRESOLVED. Signedacceptance/CDCretro/close/bubble-up complete; no activeCC/successor. CDCownsONLYfinalscopedWcommit thenreleasesALL/STOP10; rootmaydeliverrecordinginstructions. ProtectedREADMEc479 preserved/unstaged; main/cachedoriginbcb/03-06-08-09/S/I pins unchanged. RootdocOperatorattestation no-prior-file resolveslossconcern, notguardlapse; GenericRecorderHOLDdeviation/freshproof/allfailures retained. Original03 stays8DONE/CC09OPEN/4of5/oneleft; all3Arc07/P01–06OPEN/P07unchanged; futureRatatui/viewsunimplemented. No04/composition/main/native/merge/push/PR/release/newinquiry/memory/externalmessages.

Historical10 finite02status —v3.39,2026-11-28 UTC. Project3.114/Arc07v3.39: independent9f review freshly supportsUD04 (COMPLETEchangedRecorder/error/cap/finish source,4controls,365default/363nodefault/22/all158/zeroANYtargetnameloss,strict/fmt/builds). OtherfourUDrowsOPEN; finite02 ONLYepoch-zero validator+shell-safe runbook/keyboardwording,1of5→2of5onexecution/noreset. Actualsamepredicatezero-epochfalsefailure andBOTHliteraldoctailcallerexit reproduced; allraw retained. Source9f/W405released, immutable02 issued toSAMEreplacementLuna/highCC with absoluteexistingtrackedTWOfile restriction; allRust/runtimeHOLD. CDC/rootHOLDduringCCuntilcommittedrelease, thenfreshaffectedUIDiag/currentpreservation+ONEcapturedtrace independent. Original03 stays8DONE/CC09OPEN/4of5/oneleft; visualcause andfutureRatatui/views unresolved/unimplemented. All3arc/P01–06OPEN/P07unchanged; instrumentationendpointthenSTOP10/no04/main/native/push/release. Rootdocno-prior-file Operatorattestation resolveslossuncertainty, notguardlapse; RecorderHOLDdeviation/currentfreshevidence preserved.

Historical10 finite01status —v3.38,2026-11-28 UTC. Project3.113/Arc07v3.38: independent092review acceptsUD04 only (3Recordercontrols+source); UD01/02/03/05OPEN, Slice10UNCLOSED. Actualdefaultoffmetadataallocation/contextualstartup/harnesscoalescing+freshresize/nativehookfree-runbook corrections consolidated in preserved10/cc-prompt-iteration01.md;0of5→1of5onexecution/noreset. FreshCDCfmt/build/3+1controls pass; actualnewharnessfalse-failsvalidLIVE13→FROZEN14coalescing, alloriginalraw+laterderivedanalysis retained. Source092/W021fe20 cleanreleasedexceptprotectedREADMEhashc479...; CDCownsplanninguntil01dispatch, thenSAMECCsoleX/index+named10records, root/CDC HOLDuntilcommitrelease. ONErootauthorizedCURRENTcapturedfulltraceafter01 ownedbyCDC (oldFileExistscause/PID/rawunknown, no cleanup/repair). Original03 remains8DONE/CC09OPEN/4of5used/oneleft; oldvisualfaultunresolved, futureRatatui/viewsunimplemented. All3arc/P01–06OPEN/P07unchanged; onlyinstrumentationendpointthenSTOP, no04/main/native/push/release.

Historical10 initialstatus —v3.37,2026-11-27. Project3.112/Arc07v3.37: separately authorized Slice10 terminal UI diagnostics opens5UDrows/0of5 under selected Autonomous CDC Sol6.1/high + ONE fresh Luna6/highCC. User2026-11-27 requested instrumentation; ONLY opt-in bounded local structured recording, independent acceptance/runbook/retro/bubble-up thenSTOP. Source362 on dedicatedcodex/arc07-terminal-ui-diagnostics; protecteduserREADME SHA c4792be4619bb84f9ee86fb6340a6236a53b0fbaf889eca9c5222fc9c9750c88 staysdirty/unstaged. Original03 remains8DONE/CC09OPEN/4of5used/oneleft, actual visual fault/rootcause unresolved; prior33rowinferencewithdrawn because videocropped. No visualfix/UX/library/04/main/native action. Current prompt arc07-live-interface/slice10-terminal-ui-diagnostics/cc-prompt.md; canonicalexistinglayout. CDCownsW/index untildispatch; CCthen soleX/index+named10records, root/CDC HOLD until stablecommittedrelease. All3arc/P01–06OPEN/P07unchanged; no budgetreset or oldfindingdisposal.

Retained03 status —v3.36,2026-11-26. Project v3.111 / Arc07 v3.36. CDC independently accepts CC01–08 at source3626634c4399afc9f5cfd1226df350b02beca8aa; CC09 remains OPEN for Duncan's actual nanoKONTROL2 first-slider/first-knob physical control, seeing/hearing and clean-stop witness on MIDI Bus1→PatchWork→Zebra omni. Slice03 remains UNCLOSED. Four of five correction passes executed; one remains, no reset. Fresh final362 fmt/build/full focused suite and all three actual README launch shapes pass. Unchanged Rust/runtime/six-suite inputs retain the full independent72 matrix; the fresh default binary is byte-identical. No active CC assignment. Source/W/index are released after the scoped software acceptance commit; root may deliver the concrete witness runbook. All three arc rows and P01–06 remain OPEN; P07 unchanged. No successor Slice04, arc composition, main mutation, merge/push/PR/release, new inquiry, external message or memory update. Full Slice03 closure, CDC retrospective and final bubble-up await CC09's actual result/disposition.

Historical03 status —v3.35,2026-11-26. ONLY03refinement04 (not successorSlice04); CC01–07softwareaccepted72/fullmatrix, CC08/09OPEN.3of5→4of5onexecution/noreset, actual3launchrunbookcheckeronly/no runtime change. All3arcOPEN/physicalwitnesspending, same selectedserialroles/protectedbounds. STOP03 afteractualclose/retro/bubble-up, no main/nextSlice/composition.

Historical03 status —v3.34,2026-11-26. ONLY03 refinement03 from independentc6a review; all9CC/all3arc OPEN.2of5→3of5 on execution/noreset. Finite actualrunbook/oracle/cleanupgate/evidence fixes, no runtime redesign. Independent currenttargeted proof retained, actualphysical/listening witnesspending. Same selectedserialroles/protectedbounds; STOP03 before04/composition/mainaction.

Historical02 status —v3.33,2026-11-26. ONLY03 refinement02 from diagnostic218/Wd46, all9CC/all3arc OPEN.1of5→2of5 on02execution/noreset. Explicit100×100 focused proof/contracted API/original unfinished validation; no Scope runtime redesign, selected human witness pending. Same selected serial roles/protected bounds, no native software validation/main action. STOP03 before04/composition.

Historical01 status —v3.32,2026-11-26. ONLY03 refinement01 from partialde26/Wb0996ad; all9CC/all3arcrows OPEN,0of5→1of5onexecution. BoundedreceivedCC setupdiagnostic and originalunfinishedcontracts consolidated; actualnanoKfirstslider/knob+Bus1/PatchWork/Zebra selected, finalwitness pending. Same selectedserialroles, no nativevalidation/mainaction; STOP03 before04/composition.


Historical09 endpoint —v3.29,2026-11-26. ONLY09 is now ACCEPTED/CLOSED77c9d924/all8LS/2of5, independent current334/332/22/all132/six suites/native artifact proof retained under README-only77. Signed09 close/CDC retrospective/bubble-up complete. Source local only; X/W/index released after scoped close. STOP09,03/04outline-only/unissued; all3arc rows OPEN, protected bounds/no main/endpoint/release/new inquiry.


Historical03 initialissue status —v3.31,2026-11-26. ONLY03 controller/config is issued with nine OPEN rows/0of5; selected serial CC then independent CDC close/retro/bubble-up, STOP before04/composition. Actual controller route/witness pendingCC-09; software implementation may proceed without endpoint. Accepted09/08/06 retained, all3arc/P01–06 OPEN/P07unchanged; protectedbounds/no main/push/release/newinquiry.


## Completed Reedline research authorization —2026-11-02

Duncan approved ONE dedicated Reedline integration/PoC research slice, now [Arc07/07](slice07-reedline-integration-research/slice-plan.md), before06. Purpose: runnable actual rack/controller PoC, focused real-PTY/queue/output experiments and an independently checked decision on integration limits and whether a separate timing-isolation proposal is needed. Conditional second slice is NOT authorized. Reedline remains selected; no production06 implementation, merge/push/endpoint or runtime redesign. Main5bca1aa and accepted9b remain protected.

One shared5400second budget already started2026-11-03T02:00:48.084733Z (Nov2local), monotonic4878208.7603835, harddeadline4883608.7603835 /03:30:48.084733Z; immutable /tmp/oxurack-reedline-research-20261102-df0rhu0q/budget.json. Includes planning/intake/setup/compile/repairs/experiments/independent review; never reset/extend. Stop early decision-supported, at cap report unresolved; any re-entry needs Operator authority. Same Autonomous Two Contributors Sol6.1/high CDC +fresh Luna6/high CC (fork_none, stale-task recovery), serial source/planning ownership; current prompt/ledger in07. Research acceptance does not close06/arc/project criteria. This explicit authorization supersedes the prior no-new-probe cutoff only within07's finite scope.

## Capability and dependencies

A CLI/REPL and controller mapping let a musician load, inspect and change a running rack.

Dependencies: arc04 navigation, arc05 runtime operations and usable arc06 modules.

## Historical migration layout

No historical slice document to move here. Candidate work remains at arc level until selected.

Slice numbering records the historical order within this arc. Foundation precedes
dependent work; an existing document is not a newly issued assignment.

## Historical migration boundaries

Outline only: patch load/save CLI and clock selection; REPL parser/commands/completion/watch; nanoKONTROL2 or generic MIDI-CC configuration; tag queries and user configuration where selected. No dedicated legacy slice document exists; plan slices when this arc is near.

The [project roadmap](../project-plan.md) and [backlog](../artifacts/status-and-backlog.md)
govern current interpretation. Historical docs retain their original text and links.
This migration neither reruns implementation validation nor closes this arc.
The sibling [ledger](ledger.md) records the composition checks to establish on resumption.

## Version History

- v1.0 — 2026-09-17: Reconstructed capability and document ownership during the
  Operator-authorized planning migration; future slice detail deliberately deferred.

## Operator priority amendment — v1.1, 2026-09-17

Following audible TM integration, prioritize the smallest workbench that can
control and inspect Clock/LFO/Scope with simulation-time capture and MIDI traces.
Scope capture belongs to arc06; presentation belongs here. Full four-pane TUI,
GUI and general REPL/controller features remain later unless specifically selected.
See the [dependency map](../arc08-validation-and-release/slice01-restart-baseline/artifacts/turing-machine-dependency-map.md).

### Version History — priority amendment

- v1.1 — 2026-09-17: Operator's TM-first/workbench-second decision sets interface
  sequencing; arc08 planning exposed the need to decouple display from capture.


## Transport re-entry — v1.2, 2026-10-12

[CDC directive12](../cdc-directive12.md) retains Arc05's distinct power versus
MIDI transport, START/STOP/CONTINUE wire behavior and relevant pause/resume aliases
here. Re-enter before a transport UI or external master/slave controller is
advertised; compose the actual RT bridge and endpoint owner. Arc12 facade
start/stop preserve execution state; do not change them to match the historical
memo. Arc12 restart is seeded reconstruction, not MIDI START. Arc12/Slice05 owns
bounded queued load/save and synchronous command results, so that feature is not
deferred here. Original Arc05 rows remain deferred until their full successor
walk is supported. This routing is design, not acceptance of transport behavior.

## Prior executable-plan intake — v2.8, 2026-10-29 (superseded status)

**Active.** [Directive15](../cdc-directive15.md) records Duncan's 2026-10-29
insertion: finish02 under its existing review, deliver
[Arc14 Turing alignment](../arc14-turing-machine-alignment/arc-plan.md), then
resume05. Was:05 immediately followed02. This interruption changes scheduling,
not directive14's feature design or either arc composition criterion. Arc07
remains open throughout; receiving-context acknowledgment of directive15 is pending.
The Slice02-only autonomous closeout stops at its existing endpoint; this plan
does not extend it or change its assigned CDC review.

Was: directive13's four-increment outline combined observation,
persistent note history and terminal completion in 02. Now: accepted 01 and
[CRC escalation14](../crc-escalation14.md) expose three distinct integration
boundaries. [CDC directive14](../cdc-directive14.md) resolves 02's public journal,
lifecycle/Scope/MIDI contracts and command grammar; note history moves to 05 and
real completion to 06 without deleting either requirement. Duncan's prior
replanning authority, playable-first policy and live-controls selection govern.

Capability: play, inspect, persist and control the current modular instrument
from a usable terminal and later MIDI controls, with honest lifecycle/observation
and distinct external transport. Depends on accepted Arcs10–12; blocks project
P-01/P-04 live musical workflow. Related: Arc13 typed/catalog work and Arc08 timing/
release. Keep A-07-01/A-07-02 open until the full capability composes.

| Execution order / slice | Product increment / inherited responsibilities | Dependency/state |
| --- | --- | --- |
| 1 — slice01-live-controls | Play/pause/reset, scalar live edits, Scope/save | CRC accepted e582aed; five LC rows done |
| 2 — slice02-session-observation | Interactive lifecycle/topology/current metadata editing, exact tag queries and bounded ordered watch across replacement; actual unload receipt and runtime common-order proof | All5SO accepted095494e/e9a1fe9; prior4e450c0 CRC proof retains original pin/date,2/5 corrections |
| Interruption — [Arc14](../arc14-turing-machine-alignment/arc-plan.md) | Correct the Turing instrument and resolve all 18 audit findings | Completed/closed95d5085/all18findings/all6arcrows after fresh composition and actual corrected Operator witness; prior source/date retained |
| 3 — slice05-note-history | Persistent per-note IDs, CRUD, explicit authorship and retained revisions; legacy/new notes compatibility | Accepted9b593c2/all8NH,1/5 corrections; [CDC verification](slice05-note-history/cdc-verification.md), stopped codec decision2100872; integrated in main5bca1aa |
| Accepted research — [slice07-reedline-integration-research](slice07-reedline-integration-research/slice-plan.md) | Runnable Reedline/rack PoC and bounded real-PTY/backpressure/lifecycle decision evidence | Accepted7f0ab22/all8RR,2/5 corrections, stopped within original5400s; research branch only, not production acceptance |
| Priority interruption — [Arc15](../arc15-interactive-runtime-foundations/arc-plan.md) | Production editor/rack/output ownership, typed protected outcomes/admission, trace policy and coordinated lifecycle | Was planned-only v1.0; now accepted/closedbcb56c5/all26child+all7arc with fresh94f625c. Now integrated/pushed main/originbcb56c5 by explicit subsequent authority |
| 4 — slice06-terminal-completion | Full grammar/verb/module/port/parameter/ID Tab candidates, mutation-refreshed owned snapshots, line/history editing and live-watch UX | Independently accepted124c3d8/all8TC/3of5, local codex/arc07-terminal-completion; actual selected commands/edit/history/refresh/watch and four complete entrypoint suites pass, retained feature/RT scope qualified. No main integration |
| 5 — [slice08-frozen-graphical-scope](slice08-frozen-graphical-scope/slice-plan.md) | `scope` draws one frozen synchronized viewport of selected numeric/LFO, clock/gate, pitch and decoded outgoing MIDI-note lanes; preserve CSV/text inspection access | Independently acceptedcf60656/all8FS/2of5, implementation619 current proof retained under README-only delta. Actual native plots/note/text/CSV/owned terminal pass; local branch only, no main integration |
| 6 — [slice09-live-graphical-scope](slice09-live-graphical-scope/cdc-verification.md) | Scrolling bounded refresh and freeze/resume/off/status of the same viewport through the editor owner, independent current capture/CSV | Independently accepted77c9d924/all8LS/2of5. Parent100ms/no-catch-up, finite coalesced snapshots/protected fences/private known boundaries, actual public/hooked frames/MIDI/termios preserved. Local only, no main integration; STOP09 |
| 7 — slice03-controller-config | MIDI-CC/controller mapping, user configuration, expanded/hierarchical tags and formatter policy | 03 currentrefinement01 from partialde26; nineOPEN/1of5onexecution, selectedhardware setup known/finalwitness pending |
| 8 — slice04-external-transport | Separate power/external START/STOP/CONTINUE and clock-selection over RT bridge | Existing scope retained; design before issue; hardware timing remains Arc08 |

IDs03/04 are retained; execution order is explicit.01/02/05 are accepted at their
recorded revisions; Arc14 interruption is complete and07 research accepted. Arc15 now precedes06; no new library-selection or automatic second probe is required. Any genuinely new investigation needs its own agreed scope/budget.
Do not create future placeholder directories.
These increments deliver runnable capabilities, not separate planning/proof-only
slices. A generic event service/global runtime rewrite remains unselected. The previously blanket “no asynchronous output owner prerequisite” wording is superseded only by Arc15’s explicitly selected typed delivery and bounded trace/output policy; a native MIDI sender ownership transfer is not selected.
Catalog-specific enums/convenience forms, port labels, CableKind/knob edges and
exact checkpoints remain Arc13 before those public vocabulary claims. Full GUI/
TUI remains unselected. Both arc rows remain open until all retained scope composes.

### Accepted first increment

The accepted [Slice01](slice01-live-controls/slice-plan.md) established the
following behavior. One synchronous owner drives samples/drains/sends; only stdin blocking
is isolated into an input thread. Parameter edits/save/status occur between
samples with no acknowledgment tick. Synchronous I/O may delay wall time; no
catch-up burst and no unmeasured timing guarantee. Startup paused; frontend pause
composes stop + reset + delivery, while reset alone preserves running state.
Native output remains explicit opt-in, trace-only does not open MIDI resources.
Old finite runners and facade semantics remain intact.

### Historical residuals accepted for tracking

Arc12 [CDC verification](../arc12-live-rack-operations/cdc-verification.md) records
all 18 original rows. Arc03 PatchUnloaded's old unload-exists trigger is renewed as
Slice02's lifetime-aware observer requirement; runtime-observed cross-type ordering
also remains there before any ordered watch claim. Source summary-last plus typed
counts is sufficient for current synchronous consumers, not that stronger proof.
Directive14 supersedes the prior combined 02 destination: exact tag queries and
legacy full-list notes are 02; persistent per-note identity/authorship/history is 05;
real completion is 06. Expanded/hierarchical tags and formatter persistence remain 03;
Arc05 external transport remains04. All re-enter before their capability claims
and before Arc07 closure. Nothing is called delivered by naming its successor.

### Historical workflow and handoff — correction02 issuance

CDC resolves architecture. CRC reviewed source4e450c0/planning4209ecb and
[accepts SO-01/SO-02](slice02-session-observation/crc-verification.md), leaving
SO-03–SO-05 open. Current CC assignment:
`slice02-session-observation/cc-prompt-iteration02.md`; second correction committed
at095494e for assigned CDC review under the scoped override, two executed of five. Two-file repair completes first-error stability, four enum
attributes, gap recovery help and the exact TM.25 musical variant. Prior real
passes are preserved at their revision/date; the repeated reading-order limitation
stays disclosed. Duncan shepherds the existing CRC review. Both arc rows remain
open and accepted01 is preserved. After02 acceptance, return its exact source and
review pointers through Duncan to CDC for Arc14; do not issue05 immediately.
Directive15 acknowledgment remains pending until the receiving owner records it.
The current autonomous closeout must first return at its approved endpoint; its
role/model selection does not extend to Arc14.

### Historical workflow and handoff —2026-10-31

CDC accepted05 at9b593c2/all8NH/1of5 after clean CC handback and independent review. Same requestedSol/high CDC and Luna/high CC Two-Contributor settings; no current implementer or successor assignment. Prior scoped02/Arc14 endpoint wording immediately above is historical and superseded by actualOct31 continuation, now completed through05. Stop before06 until its separate realPTY budget is agreed. No source/main integration or external action is authorized.

### Historical foundation-planning workflow and cutoff —2026-11-02local/Nov3UTC

Duncan prioritizes the five foundations. [Arc15](../arc15-interactive-runtime-foundations/arc-plan.md) owns production runtime integration; only its plan/ledger and current reconciliation are authorized this turn. All8RR research remain accepted7f0ab22/2of5,05accepted9b593c2 is on main5bca1aa. No current CC assignment, future slice directory or new experiment. Same CDC Sol6.1/high +CC Luna6/high settings, serial ownership when execution is later assigned. Before06 detail, consume accepted Arc15 editor/output/admission/cleanup seams; retain06 full completion/edit/history/snapshot/live-watch UX and03/04. Failed research capabilities become Arc15 delivery obligations, not a repeated unbudgeted feasibility check or false production acceptance.

### Practical delivery constraints — retained scope

The usable baseline is the existing Clock/LFO/TM/MIDI session with Scope. Extend
it through the same rack-live entrypoint. Each remaining slice includes its
public wiring, executable commands, user documentation and behavior tests; no
activity-only infrastructure/readiness/evidence arc is needed. Arc15 is instead the explicitly approved production capability interruption, with runnable commands and validation in each increment.
All retained criteria remain binding; current explicit preference/ownership/sequencing amendments supersede only their named directive14 decisions, whose issued text stays preserved.

| Increment | Practical acceptance task / actual input |
| --- | --- |
|02 accepted | Run/edit/watch/save/reload a real session. All5SO accepted095494e/e9a1fe9,2of5 corrections; prior4e450c0 proof retained at source/date. |
|05 accepted after Arc14 | All8NH accepted9b593c2/1of5. Real session note IDs/authors/revisions, legacy compatibility, typed/owned/lifecycle and fresh save/reload delivered; see child signed close. |
|06 | Complete/edit the full current grammar while playback/watch continue, consuming accepted Arc15 ownership/delivery/cleanup seams and02/05 grammar/metadata. Verify all candidate categories, refresh after mutation/load/removal, bounded history/arrow/backspace and live partial/watch UX. D5’s library preference was superseded by Operator Reedline selection; accepted07 supplies original research evidence and accepted Arc15 supplies the production ownership/delivery/cleanup foundations. |
|03 | Map an actual MIDI control to a current parameter and persist/reload its selected configuration. Expanded tag/formatter obligations remain assigned here; do not require a general mapping language, universal controller database or redesign of the musical engines without a named use case/CDC decision. |
|04 | Demonstrate distinct power and START/STOP/CONTINUE/clock behavior with the actual RT bridge and current MIDI owner. Preserve accepted facade lifecycle semantics; an unavailable endpoint is an explicit witness gap, not permission to invent success or block unrelated software. |

Was:02→Arc14→05→06→03→04 (directive15). Current priority after accepted07 research is **Arc15→Arc07/06→03→04**. Arc15 and completed Arc14 are separate interruptions, not new Arc07 children. Final arc composition exercises the
assembled session/controller/transport workflow; reuse suitable fixtures and
unchanged independent receipts while running required composition checks.
Existing finite runners, standalone APIs, deterministic replay, typed events,
Scope boundaries and note cleanup are positive preservation requirements.
Native output remains opt-in; rack/Session/native MIDI sender stay with the rack owner. Arc15 selected supervised editor/byte-only trace helpers and bounded owned messages; no full TUI/global realtime runtime or native MIDI ownership transfer was selected.

Completed note codec and terminal research had distinct consumers:05 schema compatibility and terminal design. Production stream/shutdown/delivery foundations are now accepted in Arc15; full06 UX consumes those seams without duplicating them. Before running an investigation, agree
usefulness, applicability, concrete budget and stop/re-entry with Duncan; do not
interpret the word "probe" as open-ended authority. Keep its result in the existing
slice/design record and stop when the needed decision is possible. No new probe,
future prompt or dependency is commissioned by this refresh.

Delivery is a reviewable source candidate on the existing implementation branch,
then independent acceptance and integration to main by Duncan or explicit delegate.
A runnable candidate is useful now; do not label it available on main before
integration. Framework 2.7.2 strengthens practical planning without altering scope
or issued prompt gates. CDC owns closing retrospectives going forward; record
pending follow-through without blocking unrelated approved slices solely for it.

Version history: **v2.8 — 2026-10-29**, Duncan requests Arc14 alignment after02
acceptance and before05. Record the interruption, CDC first-slice ownership and
resumption/reconciliation gate, preserving directive14 feature scope and current
Slice02 review. Update the stale issued/not-executed correction02 summary from
its child plan; no additional acceptance is claimed. Earlier order/status notes
below retain their historical dates; directive15 governs the new successor.

Version history: v2.0 — 2026-10-14, Arc12's working lifecycle/commands remove the
previous prerequisite; Operator prioritizes live controls over catalog expansion.
Open a concrete first frontend and explicit successor responsibilities, preserving
notification, controller and external transport work with their design gates.

### Design handoff history

CRC acknowledgment — 2026-10-14: Duncan relayed
[directive13](../cdc-directive13.md) after passing Slice01 to CC. Read the directive,
Arc12 CDC acceptance/residual dispositions, current project v3.46/Arc07 v2.0 and
Slice01's complete assignment at planning
`241cc203a2dd8df4f17813f6571ccf9b06869391` (predecessor: CRC Arc12 return
`a5a8e65`). Verified source HEAD
`27ca00f64c902b77c2c16d943f1a2b5f650f7f67`; CC already has in-progress frontend
edits in that checkout, which CRC leaves untouched. Protected main remains
`a7ce6e61536ca96b6aeb2227ee06e430ed8df162` and clean.

Status: **acknowledged**. Arc12's five children/27 rows and R-01–R-04 are CDC
accepted; historical residuals retain the exact owners/re-entry in the CDC record.
Current assignment remains `slice01-live-controls/cc-prompt.md`, issued by CDC
and already relayed by Duncan; no duplicate or corrective assignment is issued.
LC-01–LC-05 and A-07-01/A-07-02 remain open. CC returns source/planning commits;
CRC then independently reviews the five LC rows and records the verdict in
Slice01's `crc-verification.md`. After Slice01 closes, CRC inspects Slice02 and
returns concrete observer/lifecycle/metadata design questions through Duncan to
CDC before authoring its implementation prompt. This acknowledgment changes no
implementation contract, acceptance status or successor design authority.

CRC review handoff — 2026-10-14: initial Slice01 return a603a24/9fdb513 is not
accepted; [CRC record](slice01-live-controls/crc-verification.md) reproduces working
ordinary controls/native gates and actual fairness/trace/error defects plus
observation/proof gaps. [Iteration01](slice01-live-controls/cc-prompt-iteration01.md)
repairs only the approved frontend, correction1/5 issued (0 executed). Five LC and
two A rows stay open. Duncan relays to CC; CRC reviews its return. The four-slice
structure and CDC13 residual/design boundaries remain unchanged; no02 prompt.

Version history: v2.1 — Slice01 initial review surfaces in-scope frontend repair
and proof needs; record corrective assignment without changing arc scope/design.

CRC closure/design return — 2026-10-14: accepted Slice01 iteration01 e582aed /
CC518897; five LC rows done, one corrective pass executed. [CRC record](slice01-live-controls/crc-verification.md)
contains fresh affected native/host/actual CLI/control proof and resolves F-01–F-05.
No structural amendment is needed for01. Directive13's post-close source inspection
is complete; [crc-escalation14.md](../crc-escalation14.md) is **awaiting CDC** through
Duncan, predecessor directive13 and accepted01 return. It requests observation
owner/identity/delivery/order, lifetime transition matrix, session/Scope/MIDI rules,
per-note/persistence/tag-query compatibility and completion/sizing decisions.
CRC has not approved a new architecture or issued02. CDC returns directive14;
CRC can then detail the approved successor. A-07-01/A-07-02 remain open.

Version history: v2.2 — independently close01 and record the required02 design
return; existing four-increment outline and inherited responsibilities unchanged.


CDC design return — 2026-10-14: [directive14](../cdc-directive14.md) answers
[escalation14](../crc-escalation14.md), predecessor directive13, inspected source
e582aed/planning b1f2081. Status: **issued for Duncan relay; CRC acknowledgment
pending**. D1–D3 authorize02's observer/session design and exact current metadata/
tag query scope. D4 assigns the persistent note model to 05; D5 assigns real
completion to 06 with a concrete integration probe before its prompt. Prior
Operator replanning/live-controls authority applies; no acceptance gate waived.
CRC owns02 authoring and returns its exact project-relative prompt path to Duncan.

Version history: v2.3 — escalation14 after accepted 01 reveals that the old02
combined three compatibility problems. Preserve all scope across02/05/06, retain
03/04 IDs, resolve02 architecture and re-entry, and advance actual session editing.

CRC acknowledgment — 2026-10-15: Duncan relayed [directive14](../cdc-directive14.md)
and explicitly authorized detailed02 prompt authoring. Read the complete return
against clean source e582aed6e87c234799921cc66a5dd55214f76afd/planning
42b00f5c6adf2317a94fbbf18e0ef56919fc06a5, root main cd3119c. Status acknowledged;
escalation14 is resolved by D1–D5, with note-history05 and completion06 prerequisites
retained. CRC now details only approved02; no source mutation or prior acceptance
change. Duncan relays the finished prompt to CC; CRC independently reviews its
five proposed rows. Arc07 A-07-01/A-07-02 and project P-01–P-06 remain open.

CRC issuance — 2026-10-15: [Slice02 open set](slice02-session-observation/slice-plan.md)
is complete, with five open SO rows and [cc-prompt.md](slice02-session-observation/cc-prompt.md).
Directive14/escalation14 exchange is acknowledged and implemented as planning,
not as source functionality. Current source remains clean e582aed; root main
cd3119c untouched. Readiness records actual producer/commit inspection, Rust
application, public/API/CLI recipes, compiled RON/fixture feasibility and literal
oracles; observation code is not yet implemented or accepted. Duncan relays to CC;
CRC reviews returned source/planning hashes. Later05/06 probes and03/04 obligations
remain binding; no placeholder successor directories or architecture change by CRC.

Version history: v2.4 — directive14 acknowledged and approved02 detailed/issued;
all five SO and two arc rows open, earlier acceptance retained.


Version history: **v2.5 — 2026-10-15**, Operator's framework 2.7.2 refresh and
Slice02 CC return corrected stale authoring/issuance status. Added concrete
remaining user tasks, narrow input/dependency boundaries, positive preservation
and integration/inquiry ownership. Retained all six slice IDs/order, both arc
rows and directive14 design; no new CC assignment or implementation acceptance.


Version history: **v2.6 —2026-10-15**, Slice02 source/native/actual-command review
finds F-01–F-05 and incomplete original interaction evidence. Correction01 repairs
these within directive14 and the existing slice; all rows remain open, earlier
acceptance and practical delivery policy retained. No architecture amendment.


Version history: **v2.7 —2026-10-15**, CRC correction01 review at4e450c0 accepts
two Slice02 rows; issue two-file correction02 for three remaining rows. Retain
prior evidence/intake limitations and all approved increments/order; no arc close,
new investigation or successor authoring.

## Current receipt — v2.9, 2026-10-29

All5 Slice02 rows independently accepted at095494e/e9a1fe9; see its active
[CDC verification](slice02-session-observation/cdc-verification.md). Both arc rows
remain open. Directive15 is acknowledged by the receiving CDC; whole Arc14 is
now explicitly authorized before05. Its compatibility/downstream reconciliation
must precede resumption; directive14 feature scope and future Operator gates stay.

## Arc14 interface reconciliation / Version3.0 —2026-10-30

Arc14's four children/18 software findings are accepted on95d5085; fresh arc
composition and Duncan corrected musical witness remain pending. Both Arc07
rows stay open; no05/06/03/04 implementation/prompt is issued. Accepted02
095494e/e9a1fe9/all5SO/2of5 and01e582aed retain their source/date, journal/label/
tag/lifetime/currentmetadata and non-advancing save/inspection contracts. Old
pending02 statuses in preserved intake tables above are superseded by current
receipt, not erased or retroactively recertified.

05 note IDs/history consumes those accepted session APIs/directive14D4, after
Arc14 acceptance/reconciliation by Operator priority; TM is not an invented
technical prerequisite.06 completion must handle existing Float controls/watch,
actual terminal integration and agreed codec/PTY probe budget before prompt.
03 controller design consumes canonical q0..1, normal/forcezero/forceone,
eight physical positions, five checked Float weights,51TM ports and mk2-v1;
old p alias is limited/explicitly rejected outside representable q. Saved marker/
manual migration/defaults are current configuration interfaces, not a new mapping
language or checkpoint.04 transport preserves power versus START/STOP/CONTINUE,
sole RT/endpoint owner and physical timing gate; CLI pause is not wire STOP.
Future authoring/staffing still requires its own selected authority; Arc14's
Two-Contributor override does not silently authorize future roles or execution.
No original scope/count/criterion or release obligation changed. This is the
required downstream interface/version reconciliation, not successor delivery.

## Arc14 fresh review returned / Version3.1 —2026-10-30

Fresh independent report54da540 accepts A14-01/02/03/04/06/all18software at95d5085.
The earlier reconciliation paragraph records the prior assembly cutoff when
fresh review was pending; now only actual Duncan corrected musical witness
keeps A14-05/Arc14 open. Question delivered, no reply. No changes to this arc
scope/interfaces/criteria/gates or future staffing/authority; both arc rows remain
open. Stop at Arc14, no successor execution or main/release action inferred.

## Arc14 closed / immediate05 continuation —Version3.2,2026-10-31

Actual Duncan corrected-test acceptance closes Arc14/all6/all18/37criteria on
95d5085; exact question/reply/attestation limits in its closeout. Was05 delayed
by Arc14; now priority prerequisite satisfied and 'continue onwards' authorizes
immediate05 delivery under unchanged Sol/high CDC +Luna/high CC Two Contributors.
Accepted candidate validinput; main integration is not a newly invented blocker.
D4 note model remains fixed; detailed commands/wireexamples follow supportedcodec
beforeprompt. BothArc07rows remainopen;05not yetimplemented. No scope loss.

### Approved bounded RON compatibility check —recorded before execution

Exact async question2026-10-31:

> For Arc07/Slice05, approve the required legacy/new/mixed RON compatibility check: CDC uses one temporary consumer with the existing locked RON/serde dependencies, spends at most 20 minutes, and stops once the wire-format decision is supported; no product-source edits or new dependencies. This supplies the Slice05 implementation prompt.

Exact Duncan reply:

> Run the bounded check

At most20minutes TOTAL includingrepairs, one temporary/tmp consumer with current
lockedexistingRON/serde, no productsource edit/newdependencies. Purpose/consumer:
establish D4's actual legacy/new/mixed optionaljournal/version RONwire compatibility
for05 implementationprompt. Check real representability/roundtrip/omission and
ambiguity/validation boundary rather than assume untaggedenum compatibility. Stop
once wiredecision supported; ifcap reached unresolved, reportinstead ofextend.
Record actualstart/stop/cases/results in existingdesign/slice record. No new
framework/verifierplatform or lasting inquiryartifact required. Once supported,
CDC prepares05open-set/recipe; CC implements, CDC independentlyreviews/closes.
Same requestedsettings continue, no new modelapprovalquestion.06 actualPTYprobe
stillrequiresseparate agreedbudget beforeissue. Mainmerge/push/endpoint/release
not authorized by continuation or integrationquestion. Preserve all accepted
session/API/MIDI/Scope/persistence/history and later03/04/controller/transport scope.

## Completed bounded codec decision / Version3.3 —2026-10-31

Authority recorded BEFORE probe in602c796ab4836a6e844b4e770ef9da861072090f; exact
Operator question/reply above. One consumer started20:20:23.755UTC and stopped
20:22:37.625UTC, **133.869seconds total**, including lock reconciliation/final
locked execution, below20minute cap. Stop reason: wire decision supported; no
further codec investigation. No productsource edit/newdependency/versionchange.

Temporary root:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc07-slice05-codec-20261031-s0r8w4oj/`.
Exact budget/start/stop/source/argv/exits/sourcehash/lockhash in budget.json;
consumer Cargo.toml/src/main.rs/Cargo.lock, attempt1 and final locked stdout/stderr,
seven actual RON roundtrip files and decision.json retained there only. Actual
`cargo run --offline` pruned copiedworkspace lock, then `cargo run --locked
--offline` passed0. Every resolved dependency version/source/checksum matches
existing source lock subset; only extra package is disposable consumer itself.
RON0.12.1/serde1.0.228; source95d5085, no workspace lock change.

Seven forms roundtrip: no rack, empty legacy, duplicate+empty legacy strings,
first-import journal, edited+tombstoned journal, syntactically mixed data and
unchanged nonstandard-version legacy. Actual current oxurack_core::Patch legacy
parse/prettyserialize bytes equal proposed optional-field representation with
journal absent. AnonymousNone/namedSome author and emptySome(text)/deletionNone
are distinct and survive. A temporary validator rejects11 malformed/version/
mixed candidates; this is prototype wire validation, NOT implemented production
API/lifecycle/atomicity acceptance. Current old reader parses1.1 but ignores
unknown journal, so saving with oldbinary can losehistory: document unsupported
old-reader roundtrip, not fictional automatic rejection.

Decision for05 recipe: retain legacyVec and optional named note_journal using
serde default/omitnone, explicit Option author/text, journal schema1.1 and an
explicit candidate validator before commit. Do not depend on untaggedenum RON
compatibility or assume serde itself rejects mixed forms. D4 domain semantics
unchanged. Product preflight/NoteStore/public APIs/events/session/save/replay/
negativecontrols/checkedcounter behavior still must be implemented and independently
verified in05. No new inquiry/artifact platform, permanent archive or06PTYprobe.

## Slice05 initial issuance / Version3.4 —2026-10-31

[Eight-row note-history slice](slice05-note-history/slice-plan.md) and [initial CC prompt](slice05-note-history/cc-prompt.md) now fix D4 runtime/wire/API/event/command/version/atomicity contracts from stable95d5085 and stopped codec result2100872. All8NHopen,0/5 corrections. CDC Sol/high authors/reviews; fresh CC Luna/high implements with serial ownership. ActualOct31 continuation supersedes older Arc14-only/no05 stop wording; no scope/gate waiver. BothArc07rows stayopen. No06PTYbudget/mainmerge/push/endpoint/release inferred.

## Slice05 initial independent review / Version3.5 —2026-10-31

[CDC review](slice05-note-history/cdc-verification.md) supports current a836cd8 runtime/native checks and acceptsNH07. Sevenrows remainopen for missing originally assigned permanent public matrix/typed receipts/lifecycle/actual-handler tests and docs. [Correction01](slice05-note-history/cc-prompt-iteration01.md) fixes only those proof/docs gaps; no runtime defect demonstrated. Current host1122/0/3; restrictedRT145/5/3 includes separate equal-timestamp observation.0/5 executed at issuance;1/5 upon CC execution. Both arc rows remainopen and06PTY needs separately agreed budget.

## Slice05 close / Version3.6 —2026-10-31

[Slice05 CDC review](slice05-note-history/cdc-verification.md), [CC closeout](slice05-note-history/closing-report.md) and [retrospective](slice05-note-history/cdc-retrospective.md) close all8NH at9b593c2/1of5. Reconciled current execution table and labelled obsolete02 handoff history; actual accepted01/02, completed Arc14 and accepted05 retain exact evidence. Fresh affected479/69/254+252 plus strict/build/literal runbook are current; broad host1122/0/3 retained at a836cd8/date because production unchanged. No new structural scope/resequence/dependency or silent drops. Both arc rows stayopen for06,03,04 and fresh composition. No06PTY budget/probe/prompt, main merge/push/endpoint/release is inferred.

## Explicit integration / bounded terminal approval —Version3.7,2026-10-31

Actual Duncan instruction and [directive16](../cdc-directive16.md) supersede the prior unbudgeted06 stop only as follows: existing CC Luna/high assembles accepted9b593c2 with main's useful docs, CDC Sol/high independently reviews, rootmain fast-forward and normaloriginmain push/relevantCI result, THEN one/tmpRustyline18.0.1 PTY harness≤20minutes total including setup/compile/repairs. Stop once stream/redraw/exit/restoration decision supported or at cap; no extension/endpoint/06implementation. The check has not started. Both arc rows stayopen; this is unnumbered integration, no new child scope. Previous source/date acceptances remain intact.

## Main integration and terminal design return —Version3.8,2026-10-31

All accepted implementation through9b593c2 is integrated/pushed in main5bca1aa, independently reviewed, with both main-only useful docs retained/current. [Project directive16 execution/CDC review/decision](../project-plan.md) records candidate path I, source unchanged outside3docs, full make restricted146/4/3 and actual host1129/0/3 (RT150), independent whole offline guide/CLI/strict checks and remote0CI contexts. These are integration receipts, not full Arc07 composition or reassigned prior acceptance pins.

The explicitly approved one/tmpRustyline18.0.1 PTY check started only after verifiedpush/hosted result and stopped after210.461919seconds of1200, decision-supported. Exact temporary root/budget/source/lock/harness hashes, three hostcases and restricted/harness-repair history are in the project record. Stdio contaminates separately captured MIDI stdout and ExternalPrinter returnsENOTTY; PreferTerm makes stdout pure but sends prompt/watch to/dev/tty even with separately redirected stderr empty. Actual completer/edit/history/watch and quit behavior worked in PreferTerm, but the strict stderr contract fails. Full termios restoration remains unproven; no library-restoration cause inferred. EOF/Ctrl-C/output-failure were unrun after decisive channel rejection. No product source/dependency/lock or endpoint changed.

D5's preference is not permission to relax stream ownership. CDC holds06prompt/implementation: choose a supported output-owning editor under a separately agreed follow-up scope/budget, or obtain explicit Operator amendment to the channel contract. No automatic alternative-library investigation/extension, raw-fd redirect or output service. Working line-oriented05session remains available. Both A07rows open; later03/04/full composition unchanged. This unnumbered integration/probe does not consume/reset any child correction budget or create a future placeholder.

## Version3.9 — Reedline baseline correction,2026-11-02

Duncan explicitly corrects the planning drift: Reedline is his selected baseline for all REPL work; generic editor selection is resolved. The prior Rustyline preference came from the April18 catalog draft (3c7fedf0,line234), was elevated by CDC in directive14 (42b00f5,Oct14,lines316–329), then propagated into directive16/probe without evidence of an Operator-requested switch. CDC owns that failure to verify preference. Preserve all issued directives, draft and evidence verbatim; the Rustyline results are historical, not applicable to Reedline.

Use Reedline as the baseline while retaining06's strict stream ownership, actual completion/edit/history/watch redraw, bounded shutdown and terminal-restoration requirements. These integration claims remain unverified. No new research/probe budget,06directory/prompt/implementation or push is authorized by this correction. Both arc rows stay open; accepted05 and integrated main5bca1aa are unchanged.

## Version3.10 — single approved research increment,2026-11-02

Duncan approved07 before06, preserving existing IDs and all scope. Research asks integration/output/queue questions using actual controller paths; its runnable isolated PoC/tests and independent findings do not claim production completion or measured hardware jitter. One shared90minute budget includes all planning/execution/review; no reset, extension, second slice or06 implementation. Existing arc ledger denominator remains two composition rows, both open.

## Version3.11 — accepted research07 and held06

All8RR independently done7f0ab22/2of5; [review](slice07-reedline-integration-research/cdc-verification.md), [closeout](slice07-reedline-integration-research/closing-report.md), [retro](slice07-reedline-integration-research/cdc-retrospective.md). Actual negative capabilities remain: CtrlC-only prototype cancel-line did not shutdown before watchdog; closedstderr101 lacked joinedcleanup, with variable postexit termios across runs. UI losses include unknown classes/gap notices; no command/error reply-loss policy is accepted. Current synchronous trace writer remains pressure-sensitive. Reedline remains the selected baseline; any further06 design/implementation or conditional timing inquiry needs actual new authority. Bothcompositionrows and remaining06/03/04 scope preserved; no source/main integration ofPoC.

## Version3.12 — foundation ownership and current reconciliation

2026-11-02local/Nov3UTC: actual Duncan approves prioritizing the five foundations from07 research. Move production terminal/output/admission/trace/lifecycle seams to [Arc15](../arc15-interactive-runtime-foundations/arc-plan.md), planning-only now; retain06 full completion vocabulary/edit/history/refreshed snapshots/live-watch UX and03/04 scope. Was06budget-gated and researchauthorized0/5; now researchaccepted7f0ab22/2of5,05integratedmain5bca1aa, Arc15precedes06. Remove blanket output-owner exclusion only for selected finite Arc15 policy, without moving native MIDI ownership or claiming hardwaretiming. No source/open-set/CC/inquiry authority, no dropped child/arc/project/release criterion; issuedD14/D16/prompts and all dated history remain verbatim.

## Version3.13 — Arc15 execution continuation,2026-11-03

Actual Duncan authorizes entireArc15 Autonomous execution under unchangedSol/high CDC+freshLuna/high CC. Prior planning-only cutoff supersededforArc15, notArc07/06; freshindependentcomposition/retrospectives required thenstop. Arc07retains06UX/03/04andbothcompositionrowsopen; research7f0ab22andmain5bacceptanceretained.

## Current workflow/Version3.14 —Arc15 closed,2026-11-04

Fresh independent94f625c accepted all7 Arc15 rows on bcb56c5 after26 child criteria. Was planned/no-packet and unresolved production foundations in the active priority/header; now delivered/closed local candidateX, with original research7f and integratedmain5b/accepted05 evidence unchanged. Source is not yet main-integrated; no merge/push/endpoint/release or06 implementation is authorized by Arc15 closure. Current authority stops here.

Future06 remains the full current grammar/verb/module/port/parameter/ID completion, mutation-refreshed owned snapshots, editing/bounded history and live-watch UX over accepted Arc15 policies. The existing minimal completion does not close06. Keep03controller/config/expanded tags/formatter and04distinct power/external START-STOP-CONTINUE/clock/RT bridge/endpoint owners, both Arc07 composition rows and all project/release gates. No new library-selection/automatic second investigation; any genuinely new inquiry still requires agreed usefulness/scope/budget/stop. Old D14/D16/issued prompts and all dated cutoff history remain unchanged.

## Version3.15 — Arc15 input main-integrated,2026-11-04

Subsequent explicit Duncan instruction completes accepted Arc15 integration/push at main/originbcb56c5. Was local input only; now exact accepted tree available on main. [Delivery receipt](../arc15-interactive-runtime-foundations/artifacts/main-integration-2026-11-04.json). Full06completion/edit/history/refreshed-snapshot UX and03/04 scope/independent gates remain unchanged and unissued. Explaining existing patch/unpatch commands is not successor execution.

## Version3.16 — explicit graphical Scope and06 execution,2026-11-25

Duncan authorizes the preceding modest roadmap proposal and immediate first-slice Autonomous work, selected CDC6.1Sol/high and CC6Luna/high. ONLY [06](slice06-terminal-completion/slice-plan.md) is now opened; all8TC rows start open, zero corrections. Finish its independent review/close/retro/bubble-up then STOP, overriding only the old06unissued cutoff. Arc15 is already main-integratedbcb; full06completion is still required. The current minimal verbs/get/set implementation does not satisfy it. Current scope/practical constraints/D14D5 are retained, except explicit Reedline and Arc15 ownership amendments already accepted.

### Graphical Scope — accepted slices and historical first-view outline

Currentv3.29:08cf/all8FS and09 at77c9d924/all8LS are independently accepted locally.09 implements bounded100ms refresh/freeze/resume/off/status with current rawcapture independence and honest boundary metadata; signed child acceptance/CDC retrospective complete.03/04remain outlines; all3arc rows stayOPEN for composition, no successor work. The datedv3.16/v3.24 no-directory/unissued text below is history, superseded only for accepted08/09.

Historicalv3.24 annotation:08 is now accepted/closedcf60656; the following datedv3.16 outline and initial no-directory boundary are preserved history, superseded only for08 by later authority.09 remains outline-only/unissued; its automatic refresh/freeze-resume was not implemented here. Accepted08 uses64columns/7rows, native extrema/coverage and finite independent G/S note state, with explicit history limits.

Was: graphical plotting had no explicit delivery slot; Arc11 promised bounded capture, CSV and immutable latest/recent tables. Now08 adds the first graphical presentation immediately after06,09 adds scrolling refresh/freeze-resume, then03/04. IDs08/09 are the next available Arc07 IDs after accepted research07; numeric IDs are not execution order. Do not create their directories/open sets/CC packets at this stage. No full four-pane TUI or GUI.

08: make `scope` draw a frozen shared-simulation-sample-axis window using current selected numeric/LFO/gate/pitch ports and copied outgoing MIDI NoteOn/NoteOff lanes, with decoded channel/pitch and honest generated-versus-software-sent labels. Preserve access to current text inspection and CSV export. MIDI events describe messages, not sound from a synthesizer; no audio oscilloscope or external MIDI-input monitor is promised. Retained mixed FIFO can begin mid-sample/mid-note; expose overwrite/incomplete history, missing onset/release, reset/lifetime/selection boundaries, unsupported/nonfinite values and gaps rather than fabricate continuity. Signal pixel/bin aggregation must preserve short pulses/extrema; a1ms gate must not disappear between sparse redraw samples. Pitch staircases and note intervals share the same simulation axis. Detailed layout/note-pairing/control choices belong to actual08 authoring; no schema/engine/native-drain rewrite is assumed.

09: refresh/scroll the accepted08 view, with freeze/resume and bounded window/cadence. Parent remains sole rack/Session/native owner; send owned finite coalescible display snapshots to the accepted editor owner, preserving protected outcomes, partial input/watch redraw and strict stdout. Redraw around10Hz is the planning target to resolve source-groundedly before issue, not a physical timing promise. Capture/simulation continue independently of frozen presentation. Treat reset/new lifetime/selection changes and overwritten records explicitly. No unbounded history/queue or blocking rack request from editor.

These software increments consume accepted Arc11 capture and Arc15 ownership; they do not require Arc13's remaining catalog,03controller setup,04external transport or Arc08physical timing first. Existing03expanded tags/config/formatter and04power-versus-transport/RT-bridge obligations remain intact. Arc08/project quality/release gates and eleven-module denominator remain. NewA-07-03 records eventual graphical composition; neither08nor09norArc07 is accepted here.

## Version3.17 —06 independent failure and correction01,2026-11-25

Initial7c4d44b is proposed-done only. [CDC review](slice06-terminal-completion/cdc-verification.md) independently reproduces F01unpatch-target gap/F02Unicode-whitespace panic/F03same-token-tail corruption and identifiesF04historyexecution oracle gap, despite6unit/fullcompletionPTYpositive. Current [iteration01](slice06-terminal-completion/cc-prompt-iteration01.md) is finite3-file repair of retained06requirements; all8TCopen,0/5→1/5onexecution. Same resumed Luna/high CC has serial source/namedrecord ownership after issuance; CDC reviews stable handback. No changed architecture/scope/threeArc07criteria/future08/09outline or newinquiry; stop after06independentclose/retro.

## Version3.18 — test-only EOF gate correction02,2026-11-25

Independent321functionalreview supportsF01–F04/wholePTY/actualRight; mandatoryparallel defaultgate fails existing immediate-single-serviceEOFtest, not newcompletion source. [Iteration02](slice06-terminal-completion/cc-prompt-iteration02.md) is root-authorized finite cfg(test)trace test-region only, preserving malformed/oversized rejection and all product methods/deadlines; intendedEOF strictpredicate/healthy-open/wrongEOF sensitivity, freshparallel suitesrequired. No serial substitute/newinquiry/optionalfeature or fourthArc07criterion. All8TCremainopen/1of5→2of5onexecution; same06-onlyendpoint/serialroles and08/09outlines/03/04/qualityscope.

## Version3.19 — numeric selection readiness correction03,2026-11-25

Independent currentd2 parallel/strict/doc/build evidence passes; fullcompletionPTY fails raw0 readiness before actual option paint. Preserved iteration03 is root-authorized harness-only exact post-Tab numeric-cell discrimination and existing-case controls. All8TCopen/2of5→3of5onexecution; source/date green proof retained, no product/scope/sequence change or extra scenario. Finish06close/retro/bubble-up thenSTOP.

## Version3.20 —06 close and bubble-up,2026-11-25

[Independent acceptance](slice06-terminal-completion/cdc-verification.md) closes all8TC124c3d8/3of5; [retrospective](slice06-terminal-completion/cdc-retrospective.md) examines author/implementation/reviewer contributions and retained failures. Usable full current-grammar selection, owned finite refreshed snapshots, editing/history and partial/watch coexistence delivered locally on Arc15. Four current types/static schemas and existing refresh are sufficient; no new public introspection/ownership or successor-scope change. EOF/numeric test-oracle repairs preserve stricter intended outcomes and current parallel/entrypoint gates. All3arcrows stayopen pending08/09/03/04/fullcomposition. Earlier cutoffs remain historical; mainbcb unchanged. STOP06, no futuredirectory/packet/source/main/endpoint/release.

## Version3.21 — ONLY08 frozen graphical Scope execution,2026-11-25

Actual Duncan explicitly continues08 in Autonomous Two-Contributor mode with CDC gpt-6.1-sol/high and CC gpt-6-luna/high. Prior06STOP and outline-only restriction are superseded ONLY for08;09 remains outline-only/no directory or packet. Current [08 plan](slice08-frozen-graphical-scope/slice-plan.md) details one frozen64column/<=1024sample shared axis, <=4scalar/6note lanes with honest omissions, native extrema/pulse preservation, independently paired Generated/softwareSent note commands, bounded ASCII output and `scope text`/CSV compatibility. Retention/reset/lifetime ambiguity is visible; no public schema/engine/drain/ownership rewrite or09automatic refresh. EightFS criteria open; source X dedicatedcodex/arc07-frozen-graphical-scope fromaccepted124, no mainmerge prerequisite. Serial CDC issue→freshCC sole source/namedrecord writes→committed clean handback→independent CDC review/close/retro/versioned bubble-up, thenSTOP08. All3Arc07/P01–06open/P07unchanged; original03/04/controller/transport/Arc13/Arc08obligations unchanged. Existing accepted06/Arc15/source-date proofs and every failed attempt remain preserved.

## Version3.22 —08 independent review/correction01,2026-11-26UTC

Source94 proposed-only; [signed08review](slice08-frozen-graphical-scope/cdc-verification.md) confirms offscreen-key cap starvation, compressed crop-state loss, invalid-note plotting and decoded-tail/graph replay/auto/public-recipe gaps in the existing specification. Preserved iteration01 repairs only these private renderer/test/docs obligations; no new display/control family, schema/engine/MIDI owner or investigation. Initial94 positives/raw receipts and all prior source-date evidence retained. EightFS/all3arc rows open; same serial selected roles,0/5→1/5 on execution, close08/retro/bubble-up thenSTOP09.

## Version3.23 —08 correction02,2026-11-26UTC

619 product/gates/native artifact proof independently reproduced; F07 README explanation needs prose-only iteration02. EightFS/all3arc remain open, same08-only endpoint and retained09 outline; no structural amendment or new dependency.

## Version3.24 —08 close and bubble-up,2026-11-26UTC

All8FS independently acceptedcf60656/2of5, actual implementation619 with current324/322/22targets/allfiveprocessscripts/nativeCSV/note meaning verified. Full signed close and CDC retrospective complete. Body roadmap now records delivered08; no new structural scope/dependency/sequence change, no silent drop. All3arc rows stay open for09/03/04 and composition. STOP08, no09directory/packet/main integration/endpoint/release.

## Version3.25 —09 execution authority/authoring,2026-11-26

Project v3.100 / Arc07 v3.25. Duncan explicitly requests: “awesome! Let's move on to Slice09 — live refresh and freeze/resume — in the same Autonomous Mode, with CDC as 6.1 Sol High and CC as 6 Luna High :-D”. This supersedes the prior STOP only for09: design/open-set, implementation, independent review/corrections/acceptance, close/CDC retrospective/versioned bubble-up, then STOP before03/04 or any other scope. CDC /root/cdc_frozen_scope remains configured gpt-6.1-sol/high; ONE fresh gpt-6-luna/high CC fork_none will implement after source-grounded readiness. Root coordinates only. No model/budget questionnaire; unknown backend identity is not invented.

W remains planning, baseline f3dc74f. X reuses /Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations from accepted08 cf60656a11e94a5f553c24c0f4dc1b7c450644f5 on NEW dedicated codex/arc07-live-graphical-scope (created from cf; tracked/index clean; accepted08 branch ref preserved). Accepted08/06/Arc15 refs and protected main bcb56c5, S9b593c2, I7f0ab22 stay intact. Sole original untracked project audit is forbidden input/mutation/staging/cleanup. No main mutation/merge/push/PR/endpoint/release/external message/new inquiry/memory edit.

Current phase: CDC authoring; no09 directory/prompt or CC dispatch yet. Resolve actual owned snapshot/editor delivery, cadence/freeze/lifecycle/command semantics and discriminating oracles before opening09. The approved intent is bounded scrolling refresh of the SAME accepted08 view, about10Hz target without physical timing claim; capture/simulation/MIDI stay parent-owned. No full TUI/GUI/audio/external-input/schema/engine/drain/runtime redesign. Current08 native/validity/crop/cap/text/CSV and06 editing/completion/history behavior remain preservation obligations. A material unresolved architecture/scope choice returns to Operator before affected work.

CDC owns W/index and source branch preparation. On one recorded CC dispatch, CC alone owns X/index and explicitly named09 execution records; CDC/root HOLD overlapping W writes and unstable-source inspection until exact committed clean release. CDC then independently verifies/repairs/accepts/closes09 with retrospective and bubble-up. Five corrections for09, no resets. Every source write/Cargo/Git command must verify absolute X cwd/branch; preserve08 path/intake/reporting incidents and all original evidence. Local exact-path commits and affected meaningful validation/necessary exact host retries authorized. All3 Arc07/P01–06 remain open; P07 unchanged. No successor work or higher-scale acceptance.

- v3.26 —2026-11-26: issue [09liveScope](slice09-live-graphical-scope/cc-prompt.md) concreteeightLScontract; same08scientificview, parentcadence/privateboundaries andeditorfences; actualpublic/hookedproofthenindependentclose/STOP09.

- v3.27 —2026-11-26: finite09iteration01 after independent370 currentpositiveproof; all8LSopen/1of5onexecution; no optionalredesign/successor.

- v3.28 —2026-11-26: narrow README-only02 hook removal; independently supported b3 unchanged-input proof retained, final09 close pending.

## Version3.29 —09 accepted/closed and parent reconciliation,2026-11-26

All8LS independently DONE77/2of5. Signed final review, complete readable actual public/hooked artifacts and manual hook-free runbook, currentb3 334/332/22/all132/six suites/native proof and retained370 docs/MIDI inputs, CDC retrospective/closing/silent-drop walk complete. Body roadmap/current annotation now records delivered09; old dated outlines retained as history.03/04/controller/config/transport/Arc13/Arc08 scope and dependencies unchanged. All3arc rows OPEN/P01–06OPEN/P07unchanged; no child-only arc acceptance. STOP09, no successor/main/endpoint/release/new inquiry; X/W/index released after scopedclose.

## Version3.30 —03 authority and source-grounded authoring,2026-11-26

Project v3.105 / Arc07 v3.30. Duncan explicitly requests: “awesome! Let's move on to Slice03 — controller/config — in the same Autonomous Mode, with CDC as 6.1 Sol High and CC as 6 Luna High :-D”. This supersedes the prior09 STOP ONLY for03: source-grounded design/open-set, implementation, independent review/corrections/acceptance, close/CDC retrospective/versioned bubble-up, then STOP before04, arc composition or other scope. CDC `/root/cdc_controller_config` is configured gpt-6.1-sol/high; ONE fresh gpt-6-luna/high CC fork_none will implement after engineering readiness. Root coordinates only. No new model/budget question; backend identity beyond configured settings is unknown. Five corrections maximum, preserved initial/numbered prompts.

W remains planning, intake e95f266a4903fdd0dbaef9c553cec14838168cd7. X reuses `.worktrees/codex-arc15-interactive-runtime-foundations` on NEW dedicated `codex/arc07-controller-config` from accepted09 `77c9d92448862720c3957bce43eec7b28c62bcac`; branch creation succeeded with clean source. Accepted09/08cf/06124/Arc15 refs, mainbcb56c5/S9b593c2/I7f0ab22 are protected. Original untracked project audit is FORBIDDEN input/mutation/staging/cleanup. No main mutation/merge/push/PR/release, arbitrary endpoint selection, new inquiry/library comparison, external message or memory update.

CDC owns W/index and source branch preparation until issue. On recorded dispatch, selected CC alone owns X/index plus only named03 execution records; CDC/root HOLD overlapping W writes and unstable-source inspection until exact committed clean release. CDC then owns stable independent review and planning close. Source writes/Cargo/Git must use and verify absolute X cwd/actualbranch. Local scoped commits/current affected validation and necessary exact host retries are authorized. Format before declaring product/harness freeze; preserve every failure/retry/source-date observation, derive complete target populations and retain raw terminal whitespace.

Retained03 scope is MIDI-CC/controller mapping, user configuration, expanded/hierarchical tags and formatter policy, including history persistence from D14D5. General MIDI-in module/catalog remains post-MVP/Arc13; external START/STOP/CONTINUE/clock/RT bridge remains04. Parent retains Rack/Session/native/drain ownership, editor owns stderr, stdout stays strict MIDI; prior completion/Scope/credits/cancel/reap/termios behavior and patch compatibility remain binding. Material unresolved architecture/scope/acceptance/hardware decisions return to Duncan before dependent work.

Original catalog P7-5 and exit require actual nanoKONTROL2 control plus seeing/hearing live changes. Root has surfaced the exact setup/witness question to Duncan; current hardware route/availability remains pending, no endpoint opened and no physical/listening proof claimed. Useful software design/implementation may continue. An unavailable witness is explicitly pending under its owner, never a harness-equivalent success. All3Arc07/P01–06 remain OPEN/P07 unchanged. Current phase: CDC authoring, no03 CC dispatch yet.

## Version3.31 —03 initial packet issued,2026-11-26

Project v3.106 / Arc07 v3.31. Source-grounded nine-row03 packet is ready/issued: `arc07-live-interface/slice03-controller-config/cc-prompt.md`. D1 explicit bounded RON/config atomic save, D2 explicit opt-in CC queue/mapping/shared8action budget/epoch retirement, D3 additive hierarchy/exact compatibility and formatter lifetime retention, D4 child-owned optional persistent history are resolved in the slice plan. HardwareCC-09 remains OPEN awaiting Duncan's selected route/witness; no endpoint action is authorized by the unanswered question. All nine rows remain OPEN/0of5 before implementation. Parent rows/P01–06 OPEN/P07unchanged.

One fresh selected gpt-6-luna/high CC implements after prospective manifest/readback. On dispatch it alone owns X/index and named03execution records; CDC/root HOLD overlapping W writes and unstable-source inspection until exact committed clean release. Configured gpt-6.1-sol/high CDC independently reviews/reproduces/corrects/accepts/closes/retrospective/bubble-up, then STOP03 before04/composition. Current X codex/arc07-controller-config remains clean77 at issuance; W planning. Prior09STOP and old current headers are dated history superseded only for03. Protectedrefs/main/S/I/audit and no-main/merge/push/PR/release/arbitraryendpoint/newinquiry/externalmessage/memory boundaries remain.

## Version3.32 —03 setup diagnostic/refinement01,2026-11-26

Project v3.107 / Arc07 v3.32. Deliberately partial Xde26d44/Wb0996ad checkpoint is NOT accepted; all9CC/all3arc/P01–06 OPEN/P07 unchanged. SAME selected Luna6/high CC pauses/restarts only on preserved `arc07-live-interface/slice03-controller-config/cc-prompt-iteration01.md`; configuredSol6.1/high CDC owns source-guided planning/review, root coordinates. Budget0/5→1/5 on actual01execution, no reset. Boundedlast-valid receivedCC status enables actualfirstslider/knob setup without an assumedEditor or generalMIDI monitor; original unfinished callbackfilter/decode/order/cancel/epoch/formatter/query/Float/proof obligations are consolidated. No partialtest acceptance.

Actual Duncan selects nanoKONTROL2 firstslider/firstknob and MIDI Bus1→PatchWork→Zebra omni, notes nano keyboard also connected. Availability/intent/route are recorded; exact current CCassignments/portnames and seeing/hearing witness remain pending. User will do final nativewitness after independent software review; current software checks open NO endpoint and never infer keyboard/transport support. Source remains codex/arc07-controller-config local only; protectedmain/refs/S/I and forbiddenaudit remain protected. CDC's earlier overbroad artifact-root READ query may have traversed forbiddenaudit (no auditoutput returned); unknownreadexposure and CCguard/rawreceipt qualifications are preserved in signedcheckpointreview, not erased or relabelled.

CDCownsW/index through01issue. On dispatch CCsoleX/index+named03executionrecords/newartifacts; CDC/rootHOLDuntil exactcleancommittedrelease. Initialpromptimmutable/allattemptsidentifiable. Fulloriginalcurrentvalidation and freshliteralprocessproof remainbinding. ONLY03 throughindependentclose/retro/bubble-up thenSTOP before04/composition/main/merge/push/PR/release/newinquiry/memory/externalmessages. No newdependency/runtime/worker/generalmonitor or hardwareacceptance implied.

## Version3.37 — user-requested instrumentation10

Duncan2026-11-27: “is there any instrumentation you could add that would help you debug output to the terminal, our terminal 'UI'?” This explicitly authorizes IMPLEMENTATION of bounded useful diagnostics under the already selected Autonomous Two Contributors: CDC /root/cdc_controller_config configuredgpt-6.1-sol/high; ONE fresh CC configuredgpt-6-luna/high/fork_none. Root coordinates only. Endpoint: instrumentation implemented, independently reviewed/corrected/accepted, usable recording command/artifact, retrospective and versioned bubble-up; then STOP. No actual repaint/root-cause fix, UX redesign, library swap, registry patch, new emulator/PTY platform, successor04/external transport, native endpoint, main/merge/push/PR/release or external message/memory mutation. Ordinary local commits/current affected checks and exact necessary host routes remain authorized. No new model/budget question. Scope is a separately requested observability capability, not Slice03 iteration05 or a reset: original03 stays8DONE/CC09OPEN/4of5used/oneleft, visual fault unresolved and human seeing/hearing/save-reload/clean-stop witness incomplete. All3arc/P01–06 OPEN/P07unchanged.

Slice10 observes the existing terminal Scope/editor/supervisor only; its own five-row ledger and sourcebranch separate capability delivery from unresolved03/visual defect. No implicit reorder/authorization of04 or arc composition.

## Version3.38 —10 finite01 after independent092review

Project3.113/Arc07v3.38: independent092review acceptsUD04 only (3Recordercontrols+source); UD01/02/03/05OPEN, Slice10UNCLOSED. Actualdefaultoffmetadataallocation/contextualstartup/harnesscoalescing+freshresize/nativehookfree-runbook corrections consolidated in preserved10/cc-prompt-iteration01.md;0of5→1of5onexecution/noreset. FreshCDCfmt/build/3+1controls pass; actualnewharnessfalse-failsvalidLIVE13→FROZEN14coalescing, alloriginalraw+laterderivedanalysis retained. Source092/W021fe20 cleanreleasedexceptprotectedREADMEhashc479...; CDCownsplanninguntil01dispatch, thenSAMECCsoleX/index+named10records, root/CDC HOLDuntilcommitrelease. ONErootauthorizedCURRENTcapturedfulltraceafter01 ownedbyCDC (oldFileExistscause/PID/rawunknown, no cleanup/repair). Original03 remains8DONE/CC09OPEN/4of5used/oneleft; oldvisualfaultunresolved, futureRatatui/viewsunimplemented. All3arc/P01–06OPEN/P07unchanged; onlyinstrumentationendpointthenSTOP, no04/main/native/push/release.

Addedindependentexplicitraw/predicate/metadata corrections withinrequestedobservability; no rendererrepair/scopeor03budgetchange. ExistingScopecoalescing retained, onecapturedcurrenttrace delegatedCDC byroot.


## Version3.40 — Slice10 closed, Arc07 still open

Slice10 all5UD acceptedsource762,2of5corrections, signedreview/closing/CDCretro and standalone source runbook delivered. It observes application-boundary Scope/geometry/correlation without changing renderer/owners/credits/budgets/lifecycle/native routing. All8currentfullprocessmains/ONEtrace6cases pass; current365/363/22/158Rustproof retainedthroughonlyPython/doc delta, oldlibraryproof dated. Priortracecause and visualfaultremainunresolved; no privateANSI/cursor/screencell/humanpaintclaim.

Compositionrows remainOPEN. Original03 keeps8DONE/CC09OPEN/4of5used; actualusercapture/listening/savedreload/cleanstop disposition is still separate. Rootmaydeliver --ui-diagnostics NEW_DIR recordinginstructions; no currentCC/successor, STOP10. FutureRatatui/panes/virtualscreens are preference/proposal only.04externalSTART/STOP/CONTINUE/clock bridge remainslateroutline; no arccomposition/main/merge/push/PR/release/nativeendpoint/inquiry/memory/externalmessage action.

- v3.44 (2026-11-29 CST): Arc16 independently closed; record the Operator-selected opt-in Scope/command layout and separate logs for planning only. Strategic implementation hold and all VP/CC09 obligations remain intact.

- v3.45 (2026-11-29 CST): record reviewed planning proposal and explicit pending compatibility-check/implementation decisions; no new assignment or acceptance.

- v3.46 (2026-11-29 CST): Operator requests strategic UI research break and RatCN-first foundation. Link source notes and bounded programme proposal; preserve partial prior inquiry and all obligations, without a new implementation assignment.

- v3.47 (2026-11-29 CST): Operator approves bounded reading/tutorial notes using rust-guidelines; record reusable handbook and distinguish inspected APIs from uncompiled sketches. Production and code-spike execution remain held.
