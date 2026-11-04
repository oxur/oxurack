# Reliable interactive commands

Status: open v1.1,2026-11-03 local. Current correction01: cc-prompt-iteration01.md from incomplete local checkpoint189edb9ba54b7c694b1f4036a93c0cd8b3e80ee2 on codex/arc15-interactive-runtime-foundations. All10IC rows open;0/5 corrections executed at issue,1/5 when this correction begins. No completed return or acceptance is invented. Original cc-prompt.md remains immutable.

## Authority, scope and ownership

Actual Duncan approved supervised editor-process OptionA and renewed entireArc15 sameAutonomousMode; [arc authority](../arc-plan.md#d2-option-a-approved-2026-11-03). CDC /root/cdc_slice02 selected gpt-6.1-sol/high authors/reviews; fresh CC selected gpt-6-luna/high fork_none implements, nofallback/backendidentityclaim. Parent onlycoordinates. Local exact-path commits authorized; no mainmutation/merge/push/PR/release/endpoint/Arc07implementation, newinvestigation or libraryselection. Closed90minresearch is historical, notreset/newimplementationcap. Stoparc afterall3/freshcomposition/retrospectives beforeArc07/06.

X=/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-arc15-interactive-runtime-foundations. W=/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning. Main5b/S9b/Iresearch7f protectedclean; originaluntrackedaudit read-only/untouched. CDCownsW/index untilissue, then CCsoleXwriter/index plus Wwrites ONLY this slice executionnotes/ledger/closing-report/artifacts; CDCholdsXstable/read-only and no Wwriter until explicitcleanhandback. Unknown dirty/staged paths stop/reconcile, no blanketstaging. Canonical activeverdict cdc-verification.md; retrospective separate atclose.

Deliver existingcommands over supervisedTTYReedline or headlesspipedfrontend, protectedtypedoutcomes, boundedadmission and ownedwatch/snapshots, with safeordinaryquit/EOF/CtrlC/owner-error cleanup immediately. Keep rack/App/Session/nativeMIDIsender in parentowner; userinterface is childstderr, stdoutMIDIonly. Fullcompletioninventory/edit/historyUX remainsArc07/06. Tracepressure policy belongs02; fullfaultmatrix03. Neither allows known unsafeordinaryshutdown or raw-worker detachment in01.

## Current correction01 contract

Recorded2026-11-03 local.

This dated amendment is CDC's current implementation decision under Duncan's
approved supervised-process OptionA and whole-Arc15 authority. It is not a new
Operator reply, an elapsed-time approval or a backdated initial contract.
The original sections/prompt below remain historical and binding except where
explicitly superseded here and in [correction01](cc-prompt-iteration01.md).

Unix pipe input is now owned by the headless frontend process, alongside its
rendering; parent still solely owns rack/App/Session/native sender. This replaces
only the earlier parent-poll-reader/headless-child-does-not-read placement.
It avoids a parent reader lifetime and shares the same frontend credit model.
Non-Unix retains the existing line frontend, without unmeasured TTY claims.

The helper has one initialized/stopped32-credit book with checked IDs and
submitted-ID set. Reserve before nonblocking enqueue, no ID/count change on Full,
and release only on a valid returned parent credit after real paint/write ACK.
Pipe parsing retains its one bounded line and512-byte chunk suffix on Full while
continuing UI/control service. TTY keeps read_line painting; a wrapper around the
actual Emacs EditMode refuses submission events at full capacity without changing
the buffer or suppressing Ctrl-C. The Prompt shows "[ready]> " or
"[busy; edit retained]> "; verified repaint_signal/request_repaint updates it
in place when credit changes. This is current editor state, not a lossy result
class or a new product protocol. Full grammar/edit/history remains Arc07/06.

Persistent urgent cancel/stop/shutdown/fatal state is outside the protected UI
queue. Return and join worker Result; no blocking UI send or discarded fatal.
Protected FIFO32, watch1, snapshot1 and bounded notice are separate. Preserve
ordered pipe watch by pausing page production rather than coalescing it.
Snapshot limits count actual serialized bytes. Retention is not publication;
only completed protected-frame write marks publication, no sentinel startup ID
or renewed first deadline. No unbounded wait fallback, cleanup bypass, parent
live stderr, inherited FD change or new debug hook. All original lifecycle,
musical/persistence/line compatibility and mandatory gates remain required.

The [preliminary CDC record](cdc-verification.md) is open and describes inspected
scope, snapshots, doer attestations and unresolved failures. In particular the
blocked-output parent-cancel case has not passed after the latest repairs.
Direct parent SIGINT and raw Ctrl-C are separate; their combined blocked-paint
interaction remains Slice03/D4. Correction01 is a finite source repair with
routine assigned regression checks, not a new investigation.

## D1 binding protocol, identity and retention contract

These private frontend types do not change facadepublic APIs or install a globalcommandservice. Existing facadeCommandId/CommandOutcome/CommandResult and64slotqueue retain their accepted contract. Currentfrontend mostly executes synchronousCoreCommand/direct/query APIs; retain those no-ack-tick routes, reuseCoreCommand and CommandResult semantics, and retain actual facadeIDs/outcomes wherever an actualqueuedfacadecommand is consumed. Do not forge facadeIDs or reroute everyquery through anewcorequeue. Introduce distinct private checkedmonotonic FrontendRequestId(u64), session-local/nonpersistent, starts1; allfrontend queries/parseerrors need this correlation. Document distinction and preserve existing facadequeue tests.

A private wireversion1 uses serde tagged enums, JSONpayload framed by4byte big-endian length. Dataframe length1..=131072bytes; reject0/oversize BEFORE payloadallocation, rejectinvalidUTF8/JSON/version/identity/truncatedEOF explicitly. Inputline<=8192bytes; protectedreplytext<=16384bytes; controlframe<=4096bytes with reasons<=1024bytes. Do not serialize arbitraryCoreError traitobjects. Carry explicit frontendstatus (ok/rejected/error/cancelled-before-execution), executiondisposition, ownedtext and requestID. Handler branches setstatus from actual parse/domain/IO result, NEVER by parsing humanprefixes. Error chains remain retained onparent asowned typedstage/code/text; libraryBox<dynError> stays onowner, not crossingthreads/IPC.

Exactly32 retainedrequestslots cover accepted-but-pending/executing/completed-awaiting-paint. Reserve slot BEFORE command canexecute; IDs/admittedcount do notadvance onFull. Atmost8commands perownerturn, then atmostonedue sample with existing no-catch-up timing. Check cancellation before EACH new command and sample. An already executing synchronous operation completes under its existing atomicity rules, retains its actual final result, then observes cancel; only never-started tickets become CancelledBeforeExecution. A frontend reset preserves its existing meaning, not global cancellation of later frontend lines. A completedreply stays in its slot until validPaintAck reachesparent; mereIPCwrite/dequeue/audit is notdelivery. ACKreleasesexactlyonecredit; replayedoldACK never grantsmorecredit, unknownfuture/never-publishedACK isprotocolfailure. Childreceivesinitial32credits, decrementsbefore submittingcommand, retains atmostone newlyenteredunadmittedline whencredits0, and cancancelwithoutwaitingforcredit. It never silentlydiscards thatline or anacceptedcommand. Invalidpeercreditoverdraw isexplicitprotocolfailure, nothiddenadmission. Cancellation andACKs use a distinct controltransport/path outside the commandmailbox.

Protectedpayload overflow becomes explicit typedReplyTooLarge/sessionfailure with truthful executionstate, not truncation calledsuccess. Smallmutations must not be rolledback/invented asunexecuted afterpresentationfailure. Limits govern newfrontend queues/display storage; existing rack/snapshot memory still depends on the loaded patch. Bound replyconstruction, not just finalserializedlength; notehistory/list andstatus builders must not firstallocate anunboundedUIstring. Apply frontenddisplaybudget to formatting/iteration, leavingstorednotes/patchcontent untouched. Retain ordinary outputtext wherefits. Empty/quit replies have a nonempty readable finalmarker inTTY so theirpaintACKhasmeaning; no new hidden dropclass. A session may end with unacknowledgedretainedoutcomes only as explicitfailure listingcounts/IDs and unknown delivery; no promise ofdurability/humanreceipt afteralloutputsbreak.

TypedWatchPage is separate: canonicalobservationjournal/order unchanged. Pipedmode retains currentorderedlines/gaphelp. TTYmay holdonependingwatchpage (max16384textbytes) and coalescelatestpresentation; count/markomittedsequenceinterval explicitly withrecoveryhelp (status/cables/labelget), distinctfromjournalgap. Nevercoalesceprotectedresult/error. Eachpagecomesfromactual read_observations limit32; boundedonependingpage/onesnapshot preventsownerblocking. Snapshotowned, deterministicallysorted, max16384serializedbytes (drop excesssuggestions withtruncated marker, notfalsefull06claim); minimalactualverbs/modules/parameters suffice now andrefreshaftermutation/load/removal. Editorneverborrowsrack or waitsforowner tosample.

## D2 binding supervised process/IO and ACK barrier

Use released reedline=0.52.1 with external_printer. Current inspectedcrate SHA256cc0282eb061a7d039435f10075f22988e0dd7468901ee247a803021786afc662; nofork/fallback. Reedline declares Rust>=1.95.0; current verified rustc1.99.1 satisfies it, root/crate have no declared olderMSRV tooverride. Document example/devtoolchain requirement without changing standalone/libraryengine contracts. Adddevdeps only: serde=1 withderive, serde_json=1.0.149, reedline exact; Unixnix=0.30.1 withterm/poll features (alreadylockedversion). NoTokio/globalruntime. Newmodulesshouldbeprivate rack_live support files, notlibrarypublicAPI. NonUnix retains workinglinefrontend behindcfg; do notclaim unmeasuredcrossplatformTTYsupport.

Parent uses std::env::current_exe + Command tolaunch SAMEactual rack-live binary in a hidden Clap-derived --editor-worker DIR --editor-mode tty|pipe mode, with noApp/MIDI initialization inchild. Validatehiddenmode/patch/list/outputselectors relationships; nohandparsedargs. Parent creates onlyownedunique0700 short /tmp/oxurack-ui-PID-NONCE directory using UnixDirBuilderExt.mode/create (failoncollision, socket paths<=80bytes so Darwin Unix path limits are respected), binds private data/control UnixListeners before spawn, childconnects both. Version/pid/mode handshake, startupdeadline3s. Parent stdin/stdout/stderr descriptors are not replaced/redirected and inheritedO_NONBLOCK is neverchanged. Child inheritsstdio; only childUI writesstderr. AllprivateUnixStreams use their own nonblockingmode with boundedframer/outbox andcancel-awarepump; these areownedIPCdescriptors, notinheriteduserFDflags. Cleanup removesonlyownsocketfiles/dir afteractualchildcompletion.

Parentactor pumpscontrolbeforedata, max64controlframes and64KiBdata bytes perturn, executes<=8admittedcommands beforeonesample. Neverblockrackowner inIPCsend; retainpartialwrites/currentframe andresults forlaterpump. Bound outboxes to32protectedframes +onewatch +onesnapshot; controlqueue64 with a separate persistentcancel slot prioritized overordinarymailbox, never silentlydropACK/fatal. SocketEOF/error/childexit setsparentcancelbeforefalliblereporting. A protected result unacknowledged for2000ms after first publication fails the editor session, retains unknown-delivery IDs and starts cancellation/cleanup; do not renew that deadline on retries. This is a declared frontend failure policy, not a hard realtime bound inside unrelated blocking legacy trace/native/FS calls. ChildIOworker isonejoined nonblocking privateIPC pump; editor thread exclusivelycallsReedline. IOworkerowns ownedqueues/mutex snapshots, no rack/MIDI. Use brief mutexguards outsidepaint/waits; invalidprotocol/IOerror sets persistentstop/break andownedfailure. Retain/jointhread beforechildexit, no detachednetwork/rawworker.

TTYconfiguration: child-local Command.env(TERM,dumb), cursorconfig/bracketedpaste/kitty/mouse featuresdisabled; parentenvunchanged. This isnecessarysource-grounded config: ReedlinePainter W::cursor_position delegatescrossterm0.29 cursor::position, whoseUnixread_position_raw writesESC[6n tostdout. Painter skipsqueryforTERM=dumb. Do not hideleaks byredirectingchildstdout. Tests captureALLstartup/paint/shutdownstdoutbytes withparentTERMsuchasxterm-256color; live mode onlystrictMIDIrows permitted.

Reedlineonlytakes ExternalPrinter<String>, withnoexplicitprint-ACKAPI. Use its pinnedsource loopordering for aconservativepaintbarrier: callbackatloopstart →breakcheck→externalmessagespaint+repaint→eventpoll/processing→nextcallback. In idlecallback, ACKONLYprotectedIDs submittedbythePREVIOUSsuccessfulloopiteration, then enqueueatmostone newprotectednonemptyrender andonewatchbundle into ExternalPrinter::new(2). Remember submittedIDs onlyaftertry_send succeeds. A subsequentcallbackisproofthatpreviouspaint/repaintreturnedOk; this isourpinned-source barrier, not aReedlinepublicACKpromise. Onread_line Err doNOTACKpendingIDs. ExternalBreak isusedonlyforfinalstop; exithelper andNEVERreenterread_line/ACKanunpaintedbatch afterthatbreak. OrdinarySuccess/CtrlC/CtrlD mayresume theloop tofinishpendingoutput. Keepackmessagesretaineduntilcontrolwrite/parentreceipt. Headlesschild instead writes+flushes eachprotectedreply thenACKs; itdoesnotreadstdin orenable rawmode. Actualhumanperception isnotasserted bywriteACK; PTYreceipts separatelyobservebytes.

Parentcaptures nix::sys::termios::tcgetattr(stdin) BEFORE TTYchildstartup. TerminalGuard explicitrestore uses tcsetattr(stdin,TCSANOW,&saved), then tcgetattr fullEq comparison; reportrestorefailure, Drop onlybackstop. APIs are safeAsFd-based; no localunsafe necessary. Child alone ownsReedline rawmode/rendering whilealive; parentrestoresonlyafterchildexit/reap. A parentguard mustnot dependonkilledchild destructors.

CtrlC: parentctrlc handler onlysetspersistentcancel; childhandler onlysetsusercancel/break flags; Signal::CtrlC sendspriorityCancel anddiscardsunsubmittedbuffer, notcontinueplayingasPoC. Signal::CtrlD/nonTTYEOF/quit alsoendthe session. Repeatedcancel idempotent; no handlerprints/exits. Pipedparentusesexistingboundedlineparser butproductionfd reader becomescancel-awarepoll(20ms) onstdin withsingle-reader read/readysend; dropReceiver releasesfullsend, actualreaderjoin. LegacygenericReader tests/APIremain; neverapplystdin-onlydetachexception toeditor/IPC worker. Private UnixStream failure isnotmadeinterruptible byassumption; loops mustactually be nonblocking/cancelaware.

Ordinaryshutdown order: stopadmission/setpersistentcancel BEFOREreport; admittedunexecutedtailgetsretainedCancelBeforeExecution; realrackstop/reset/drain + Session::finish/aggregatedcleanup; publishprotectedfinals, pumpdrain/paintACK up to1500ms; sendout-of-bandShutdownregardlesscommandmailbox; allow1000msgracefulchildexit; ontimeoutkillchild andpolltry_wait up to500ms (no inventedstd wait_timeout). Forcedtermination isrecordedfailededitor recovery andoverallnonzero, NOTgracefuljoin/success. Parentmustreapactualsupportedpipe/TTYcase; ifstillunreapedrecordexplicitunsupportedOSfailure, neverdetachclaim. Restore+verifytermios, joinIPC/inputworkers, removeownresources. Returnnonzero forunknownprotectedoutput/failedcleanup; normalquit/EOF/CtrlC success0onlyifactualgracefulcleanup. No promiseforarbitraryuninterruptibleOS/native-devicecalls. Do notblockparent tryingto eprintln finalerror todead/stalledstderr: liveerrors usechildprotected/systemfatal slot ifpossible, elseexitnonzero withretainederrorstate andno falselypromisedhumanreceipt.

Synchronoustrace/MIDInative callsremain onowner in01 and maydelaytime (known02D3input); doNOTclaimstdoutstallfixed orresetmusicsemantics. Ordinaryclosedstdoutownererror muststillcleanup (recordingsender test, noendpoint). No globalRT/nativeMIDIworker added.

## Implementation spine and source homes

1. Add protocol.rs: privatewireenums/frameparser,32slotretention/credits, bytecaps, protectedvswatch/snapshot types. Tests covercomplete/split/multipleframes and allinvalidboundaries throughsameparser, exactcapacity/ACK state (notonlyhelpersmilingatownalgorithm).
2. Add supervisor.rs: ownedtempUnixsockets, actualchildspawn/handshake/nonblockingparentpump, terminalguard, graceful/forcedreapreport. Allmethods returningfrontendoutcome/failure owntext/status/IDs. ParentownsChildhandle untilactualreap; no stdin/stdout/stderr dup2/globalflag tricks.
3. Add editor.rs: helperdispatch beforeprepare_rack, childIOpump,TT YReedline/headlessrender,ownedminimalcompletion,source-derivedACKbarrier,CtrlC/EOF/controlstop,joinedIOthread. Childno facade/rack/nativeMIDIconstruction. Keep physicalsource0.52orderingcheckedandpinned.
4. Refactor control.rs around shared owner-turn/command/cleanup primitives so both legacytestadapters and productionfrontend use SAME handler/sampling/cleanup. Do notcopyentireoldrun into anewdivergentcontroller. OwnedboundedReplyWriter separatescommandphase fromwatchphase structurally; actualbranchesmarktypederrors (get/setparse/domain,notes/labels,save/load,etc), notprefixclassify. Existinghandle_input/owner_turn testwrappers maymapnewtypedreturn backtoInputAction. Preserve8commands/turn,noacktick,no catchup, existingSessionView refresh andall eventprovenance/routes.
5. Keep actualCoreCommand/existingfacadeResult semantics,notnewpublicqueue/IDAPI. Allvalidcurrentcommandsstillworkincludingnotes/history/currentlabels/cables andsave/restart/loadcleanup. Boundedqueryformatting errorsareexplicit; no silentlimit onstoredpatch/history.
6. Wire rack-live.rs Clap/IsTerminal selection, parentcancel/session lifecycle, no session-longstderrguard; retainlist_outputs andexactoutputselectors/Scopeoptions. Parentnormalstartup messages renderthroughchildafterReady. Adaptinput.rs cancel-awareproductionpipedreader withoutlosing8192/UTF8/CRLF/EOF behavior. Unix-specificdevdepscfg; library/coreenginepublicsurfaceunchanged.
7. Add one finite realPTY regression script under rack_live/ plus inlineunit/integration tests atactualprivate APIs. No genericverifierplatform. For otherwiseunobservable live-watch-whilepartial case, one narrowly named debug-only owner fixture is permitted: OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE=300 invokesactual set handler once on SAMEowner for tm_main.inversion_probability0.5, thenordinaryflush_watch. Itisnot a frontendadmittedrequest/secondwriter; defaultunset andreleaseabsent. Recordthisprospectivefixture beforeedit/use; assertactualsample300 andrealowned ParameterChanged beforepartialredraw/status, notsyntheticwatchtext. A second debug-only fixture OXURACK_RACK_LIVE_TEST_POST_REAP_MS=150 is permitted solely to keep the parent alive AFTER actual childreap+explicittermiosrestore+workerjoins so the PTY can independently sample restoration before process exit. This linger is reported separately, never included in join latency. Neither hook is enabled by default or in release. No other test command/config surface.
8. README ships normalinteractive andpipedcommands, delivery/credit/error/TERMconfiguration/cleanup limits andsameexistingmusicalrunbook. ExistingTuringmigration/witnessdocs retained,notreplacedbyplumbingnotes. No newprompt/successartifactuntilactualresult.

## Acceptance, gates and return

Siblingledger contains10ICrows, allopenuntilCDC. Permanenttestsrejectold all-lineslossypath,unbounded/outcome-blindadmission,audit-asdelivery, falseACKbeforepaint andflag-onlyblockedwriterjoin. Runtimeunit testsuseactualcontroller/facade/recordingSession withnonemptyMIDI andpendingnote cleanup. PTYscript usesactualcompiled rack-live binary, privateTTY+separatestdout/stderr (TERMparentxterm), finitewatchdog andfulltermiosbefore/afterjoinwhilechildalive/afterexit; externalwatchdogkill isfailure. Testscriptdoesnotselect/connectMIDIendpoint. Scope is01cases;02tracepressure and03fullmatrix remainlater, not claimedpassed.

Requirednative commands fromX afterFINALedit: cargo test -p oxurack-core --all-features; cargo test -p oxurack-graph; cargo test -p oxurack --all-targets; cargo test -p oxurack --all-targets --no-default-features; cargo build -p oxurack --example rack-live (defaultand--no-default-features), cargo build -p oxurack --example turing-machine-midi; make lint; cargo clippy --all-features --workspace --all-targets -- -D warnings; RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps; make test; git diff --check; Pythonregression/syntax. Gatepreservation: actualcontinuation/freshprocess/cleanup assertionsalreadyinall-targets remainnonvacuous; no weakeningpopulations/hashoracles. Deriveactualcounts/exits. KnownrestrictedRT146pass/4CoreMIDIinitfail/3ignored history retained; actualunchanged require_escalated hostretry authorized (hostusually150/0/3), separatelyrecordactualtoolspermissions/receipts. PreserveotherfailuresincludingDNS/clippyblock0.1.6warning/oldno-defaultunused-mut whereapplicable; no suppressions/label-onlyhostclaims. Newcodewarningsdenied, finalgatefreshnessafterlastedit.

AllowedX: crates/oxurack/examples/rack-live.rs; rack_live/control.rs,input.rs; newprotocol.rs,supervisor.rs,editor.rs,pty_regression.py; crates/oxurack/Cargo.toml,Cargo.lock; README.md. Existingplayback/workbench/oracle/fixtures read-only except test-onlyadaptation mustfirstrecordandjustifywithCDC (no weakenedoracle). No core/graph/module/RT engine/publicAPI or unrelateddependencychange. Durableevidence D/artifacts only asneededforactualreceipts/intake/failures, not copiedresearchpayload. CCWwrites only slice-planexecutionnotes/ledger/closing-report/artifacts, no parentheader/currentverification/retrospective/prompts.

Afterfocusedandmandatorygates passoractualblockedgateexplicit, commitexactsourcepaths, finishproposedrowwalk+bubbleup/artifactinventory/intake/failurechronology, commitexplicitWpaths, handbackcleanstable source+W commits/modelsettings/currentprompt/remaining0..5count. CCproposed-done isnotacceptance. CDC independentlyinspects/reproduces, correctionpromptsimmutable, close+retrothen02normally. Raisegenuinecontract/API/platform conflict beforeaffectedimplementation; do notreopenapprovedA orcommissionnewinvestigation.

## Author readiness and assignment history

CDC inspected actual5bstartup/input/controlhandler/watch/cleanup andexistingopaque64slotfacadeIDs/outcomes, selectedReedline0.52.1 painter/readline/idle/break/printer andcrossterm0.29query source, nix0.30.1 safeTermios/poll APIs. Guide07+template loadedfully; CF3.0.1/PMcanonical/mode requiredsections refreshed. Rustskillfull, appliedCA01/04/07/09,OB17,EH01,CLI27/43,AP03/50 actualsections (notunreadwholechapterclaims). MUSTstreamseparation/errors,SHOULDownedboundedmessages/join/RAII andsingleowner constraintsdriveaboverecipe. CLI56 cleanBrokenPipe recommendation iscontextuallyoverridden: current musicalowner retainsfailure+cleanup/nonzero,notgenericfilter-silent0. NoTokio/anyhowmigrationorunsafeintroducedbydefault. Statusisnotauthorreadyuntilpacketchecks/source/ledger/readmanifestcohereandissuecommitexists. Sketchesareauthored,notclaimedcompiledimplementation.

Initialcc-prompt.md: freshCCLuna/high fromcleanX5b, afterD1/D2resolvedcontractandcompleteopen-setissue.0/5; no earlier01prompt. Readinessspine: protocol/slotstate andpaintbarrier above, actualentrypoint/cleanup/guards, exactbyte/capacity/failuretests below, sourcepreservationandgates; localnames/helpers mayvarybutnotbehavior/owners/capacities/reap/delivery semantics. Contextheadroom: sharedparentplansectionsbounded, sourcehandler/teardown/fixturesfocused; fullpacketintake+implementation+correctionheadroom required, normalcontextrecoverywithsource-citedreloadperguide permitted; no inventedno-compactiongate.

## Readiness result — before initial issue,2026-11-03

Ready to issue this finite production increment. Source-grounded: exact5b handler/sampling/sharedcleanup plus released0.52.1 painter/break/idle source and actualsafeNix signatures inspected. Design-complete: D1slot/byte/admission/executing-cancel/ACKexpiry invariants andD2approvedprocess/TTY/headless/restore/reapbarrier above; D3/D4 explicitly remainlater. Executable: privateprotocol/supervisor/editor modules andactualexistingcontroller/Clap/input/docs wiring, no invented writer/wait_timeout API. Falsifiable:32/33credits, replay/futureACK, phase-cancel, parserboundaries, typederrors, actualpartialwatch, nonemptyMIDI/cleanup andforced-recovery distinction in10ICrows. Guidance-applied: actualCA/OB/EH/CLI/AP sections and context-specificBrokenPipe exception recorded. Coherent/portable: completepromptmanifest named exact sections/dependencies, borrowederrorobjects stayowner, freshCCactualintake beforeedits, explicitsource/Wownership andnative/feature/host gates. Existingqueryallocation depends onloadedrack; newfrontenddisplay/storage isbounded. Sourcecode not authored or experimentallyproved byCDC; these are implementation contracts requiring CCproof/independentreview. Initialpacket leaves implementation/correctionheadroom; no ceremonial reread ofunrelatedhistory or no-compactiongate.

### Applied rule interactions

| Verified guide / strength | Applied decision and proof |
| --- | --- |
| CA-01 SHOULD; CA-04 MUST; CA-07 SHOULD; CA-09 SHOULD | Keep process/IO/input handles until actual completion, short mutex guards around owned state, bounded directional messages and separate Acquire/Release cancel flags. Credits/full-mailbox/cancel/reap tests reject detached or blocking-send success. |
| OB-17 SHOULD; EH-01 MUST | Explicit terminal restore/result plus RAII backstop, cancel before fallible reports, preserve both original and cleanup errors. A guard is not evidence a blocked write returned; actual wait/reap and termios witnesses remain necessary. |
| CLI-27 MUST; CLI-43 SHOULD | Child stderr UI, strict parent stdout data, child-local dumb configuration; signal handlers only set flags. Reject the guide's optional second-signal process::exit example here because it bypasses MIDI/terminal cleanup. |
| CLI-56 SHOULD; AP-03 AVOID; AP-50 MUST NOT | Retain current musical BrokenPipe failure/nonzero plus cleanup instead of generic filter's clean0; keep non-Send owner errors on owner and cross IPC only bounded owned codes/text. No async runtime or blocking-in-async workaround. |

Initial issue2026-11-03: arc15-interactive-runtime-foundations/slice01-reliable-interactive-commands/cc-prompt.md SHA2567d901bad9e48a09c0ca77cd1d01f53a82f2a65cc142bf31f5251dd6fed563cdc; sourceX5b, all10ICopen/0of5. Assigned fresh context /root/cdc_slice02/arc15_slice01_cc atdispatch, selectedLuna/high fork_none; CDCreleasesX/W/index serially toCC for namedsource/notespaths. Sourceauthoringchecks had a broad source grep and an aggregate output clip; exact relevant declarations/bodies and omitted planparagraph were recovered in bounded reads before issue, no backdated perfect-intake claim.

## CC execution intake and contract readback — 2026-11-03

### Actual pre-edit intake

Before the first dependent edit, this CC loaded the full current `cc-prompt.md` (SHA256 `7d901bad9e48a09c0ca77cd1d01f53a82f2a65cc142bf31f5251dd6fed563cdc`), all 85 lines of this `slice-plan.md`, and all 16 lines of `ledger.md`. X was revalidated at `codex/arc15-interactive-runtime-foundations`, exact HEAD `5bca1aa2d76ec7d39f6e0975474b4f5bfe77061c`, clean tracked/index state. W is on `planning`, with only the pre-existing protected untracked `project01-mvp/artifacts/turing-machine-deep-dive-2026-10-28/`; it remains untouched. Protected main is `5bca1aa`; protected S is clean on `codex/oxurack-module-behavior-installation`; protected I is clean on `codex/reedline-integration-poc`. No source/index mismatch or consequential recipe conflict was found.

Loaded required planning authority in bounded ranges: `AGENTS.md` (complete; current supervised-editor continuation and historical context), `project-plan.md` lines 13–22 and 99–229 (current authorization, direction v3.76, delivery roadmap and working rules), `arc-plan.md` lines 11–76 and 114–144 (autonomous scope, approved Option A, D1/D2 contract, boundaries, ownership and composition), and X `CLAUDE.md` (all 60 lines). Historical D2 alternatives were read as historical; current Option A remains approved. The authorized role/settings are CDC `/root/cdc_slice02` gpt-6.1-sol/high and this CC gpt-6-luna/high, fork_none; actual backend identity beyond tool selection is unknown. No model/architecture reapproval was requested.

Loaded collaboration-framework 3.0.1 `SKILL.md` in full (574 lines); engineering-methodology lines 81–154 and 326–550 (shared invariants, Two-Contributor and Autonomous Mode); project-management guides README (232 lines) and guide 07 lines 297–398 (required-reading/intake contract); PM guide 02 lines 89–116, 156–193 and 302–350 (record retention, slice documents/artifacts and prompt preservation); guide 03 lines 202–260 (iteration execution); guide 04 in full (slice close and bubble-up); work-verification ENTRYPOINT and guides 01, 03 and 05 in full; testing entrypoint and testing-discipline/validation-gates guides in full. Applied: retain every row and distinct receipt; proposed work stays distinct from CDC reproduction; keep source and planning ownership serial; do not soften acceptance or rewrite issued prompts.

Loaded Rust-guidelines `SKILL.md` required overview/locations/selection/workflow/critical-rules/strength-indicator ranges, including thread, CLI and error workflows; anti-patterns AP-03 and AP-50; concurrency CA-01–CA-10; ownership OB-17; error-handling EH-01–EH-03; CLI guide map plus CLI-27, CLI-43 and CLI-46. Their relevant consequences are joined owned workers, brief lock scope, atomic cancel signaling, owner-local non-Send errors, explicit fallible cleanup, child-only UI stderr, and CLI stream/TTY discipline. CLI-56's generic clean-BrokenPipe advice is overridden here by the actual musical owner contract: trace failure remains a session error while cleanup proceeds.

Loaded X source at the following actual extents before editing: `rack-live.rs` lines 1–308 (CLI, current startup/run/main and all CLI tests); `rack_live/input.rs` lines 1–205 (bounded reader, shutdown and tests); `rack_live/control.rs` lines 1–1335 (owner, session view, handler, typed rack operations, command/watch/sample/trace helpers), lines 1337–1624 (recording fixtures and parser/test support), and complete governing test functions at lines 1624–2200, 2289–2571, 2572–3123, and 3124–3659 (notes, load/snapshot, owner scheduling, bounded command turns, watch, continuation, MIDI cleanup, quit/EOF, reader failures). `commands.rs` lines 1–165 establish the opaque facade ID and 64-retained-slot queue contract. Read crate/workspace manifests and Makefile test/lint/docs bodies; README lines 204–461, 644–754, 769–797 and 896–960 cover the existing interactive, note, save/restart, playback and stream/user runbooks. Read playback `MidiSender`, `Session`, `send_performance`, `finish`, cleanup and selection code (lines 1–195 and 444–? only relevant pinned implementations); read the complete called `workbench::write_view` body (lines 7–52 plus its continuation through its helper definitions). Existing music/replay, 1000-sample continuation, fresh 2000-sample replay, 21-record watch assertions, note-loaded source/order, real sender cleanup and existing expected failures remain preservation constraints.

Loaded accepted Arc07/07 `cdc-verification.md` completely (343 lines) as research provenance and limits, not production acceptance. Loaded released Reedline 0.52.1 package source at `/tmp/oxurack-reedline-research-20261102-df0rhu0q/reedline-0.52.1/`: `engine.rs` Drop/create, break signal, `read_line` and the complete 1071–1200 helper/event-order section, external-printer/poll/idle builders and message-drain helper; complete `external_printer.rs`; painter 60–165 and 228–244; completion base `Completer`/result/suggestion declarations, `FileBackedHistory::new`, and default keybinding constructors. Read cached nix 0.30.1 termios types/`SetArg`/`tcgetattr`/`tcsetattr`, `PollFd` safe `AsFd` construction and `poll`, plus crossterm 0.29 Unix cursor query body. Reedline SHA256 is `cc0282eb061a7d039435f10075f22988e0dd7468901ee247a803021786afc662`; its Rust 1.95 minimum is satisfied by the pinned host toolchain (rustc 1.99.1 from the current plan). This source confirms child `TERM=dumb` is needed because the default cursor query writes `ESC[6n` to stdout; do not hide it with descriptor redirection.

### Conditional decisions before implementation

This host is Unix/macOS, so the approved Unix socket, nix termios/poll and actual PTY path applies. Non-Unix keeps the existing piped frontend and will not gain an unmeasured TTY-support claim. The two permitted owner-only debug fixtures are recorded prospectively here before any edit or run: `OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE=300` calls the actual set handler on the same rack owner and is absent by default and in release; `OXURACK_RACK_LIVE_TEST_POST_REAP_MS=150` is only a post-reap observation linger, measured separately from join time, absent by default and in release. Both must be exercised only through the assigned regression harness; no other helper fixture or new investigation is authorized.

### Contract readback

The existing rack/App/Session/native sender stay on one parent owner turn. A hidden Clap-derived mode launches the exact same binary before rack or MIDI setup; its child owns Reedline or piped UI only. Strict stdout remains sample-indexed MIDI rows, while child-rendered replies use stderr. Private request IDs must not be confused with opaque facade IDs. Before any command executes, the parent reserves one of exactly 32 retained outcome tickets; it processes at most eight admitted commands and then one due sample. Cancellation is checked before every next command/sample, finishes an already-entered atomic command truthfully, and marks only the never-started tail cancelled. Replies and typed errors remain protected from coalescing and stay retained until a valid parent-received ACK. For TTY the ACK follows a prior successful Reedline paint/repaint iteration; a paint error or final break cannot release credit. Headless ACK follows write+flush. Unknown delivery is failure. A watched observation page may coalesce only with explicit omitted-sequence range/recovery; canonical journal order and old piped ordering remain intact.

Owned nonblocking IPC must preserve partial frames/results under backpressure; cancellation/ACK bypasses the command mailbox. No inherited descriptor flags or global stdio redirect may change. Parent captures stdin termios before child launch, waits/reaps the actual child, restores and compares full termios, joins workers, then removes only owned socket paths. Ordinary quit, TTY EOF/Ctrl-C, pipe EOF, and owner errors stop admission and cancel before reporting, retain primary plus cleanup failures, finish/reset/drain the actual Session (including pending-note cleanup), and return success only for graceful child reap and verified restoration. Forced kill/reap is failed-editor, nonzero recovery; it cannot be relabeled graceful. Legacy synchronous MIDI/trace/filesystem calls keep their real blocking limits. The likely false-success trap is treating IPC enqueue/dequeue or a child-side queue/audit as display delivery; only the specified paint/write barrier releases credit.

The 10 slice rows remain open pending this CC's implementation evidence and independent CDC disposition. All exact mandatory core/graph/facade default/no-default builds, rack-live and Turing example builds, Make lint/test, strict workspace Clippy/docs, diff check and finite real-PTY regression remain required after the final source edit; no syntax or static pass substitutes for runtime checks.

## Correction01 author readiness and assignment history —2026-11-03 local

The initial implementation did not supply a completed return. CC made the
explicit local WIP checkpoint189edb9 after two stable CDC source holds, then
paused; the declared generated Python cache remains unstaged. The first hold
tracked diff ea4f873b and second85d7e7b1 were independently identified; exact
hashes and bounded read extents are in cdc-verification.md. No CDC product repair
occurred. Initial compile/runtime/oracle/intake failures and corrective messages
remain execution history, not a budget reset or an invented final return.

CDC refreshed the full524-line authoring guide and template, relevant CA-01–10,
OB-17/EH-01, pinned EditMode/Emacs/events/Prompt/repaint API bodies and the actual
input/worker/controller/reap source. The recipe in correction01 supplies the
nonblocking reserve/enqueue/ACK sequence, parser pause, actual EditMode gate and
Prompt/repaint construction (including non-re-exported return-type handling),
typed pending classes and worker Result/urgent-state flow. Sketches are not
claimed compiled code. Real helper controlled-peer capacity checks complement
actual controller/recording tests; they do not pretend a fake peer executed rack
commands. No new dependency or production test interface is required.

Readiness: source-grounded at189edb9; current D1/D2 choices explicit within
approvedA; CA-04/08/09/10 short owned state, CA-01 joined results and CA-07 bounded
directional data applied; OB-17 explicit fallible restoration/backstop and EH-01
common cleanup retained. Test oracles force retain/publication,32/33 credit and
renderer/input deadlocks to disagree. All ten criteria and exact final gates
remain; no prior doer run becomes independent proof. Shared document reads are
bounded and source dependencies named; context recovery remains allowed with
actual reload. A broad status cat clipped during authoring; omitted164–464 was
recovered contiguously before mutation. This recurrence is disclosed for the
closing retrospective, not erased or backdated.

Current issue: cc-prompt-iteration01.md, SHA256 a78146ef422ae966af8791ff6c8afdf9121fe67536152dd89526345dd12398b0. Exact planning issue commit supplied at dispatch.
Same selected CC context resumes after required current intake/readback.
Executed correction count remains0/5 until it begins, then1/5. CDC owns W/index
through issue; CC then solely owns X and named Slice01 execution records until
clean stable final handback. All10IC/all7arc rows stay open.
