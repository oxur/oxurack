# Arc14 / Slice04 — independent CDC verification

## Current verdict — review01, 2026-10-30

CDC requested context gpt-6.1-sol/high independently reviewed clean candidate
`7e9b5ba9a0c78a31df2a93278fa73ff4b37289f0`, parent accepted91844b3, against
[initial prompt](cc-prompt.md), SHA256978766638cbee5b5d4a7ff7fc063645d1b03f56b4a73a69fedddef36a73eab5f,
issue77bf754; CC return537a74f. Actual backend identity beyond configuration unknown.
CDC did not implement the six-file delta. Explicit clean ownership return preceded
source inspection; S/index clean, W only untouched original audit untracked, main
protected/clean cd3119ca7ca3884d4a6705904cb1dc42f9d87bad.

**Six rows accepted at7e9b5ba: F01/F02/F03/F04/F05/F07. F06/F08 remain open.**
This is not full child/arc acceptance. TM15–18 remain open until complete child
and final finding walk; all6 composition rows and Duncan's witness remain open.
No source repair by CDC, new scope, model change, endpoint or successor execution.

## Reproduced current evidence

Exact independent runner `/tmp/oxurack-arc14-cdc04-gates.py` (a copy, not alteration
of historical03 runner), commands/results/raw logs in
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc04-20261030-9gw3u75_/`.
All commands ran on held clean7e9b5ba. TM pure133/rack158/midi142 each plus1checked
doctest; allfeatures/alltargets167; explicit default/rack doctests1each; core468,
graph69; facade alltargets249/247 default/no-default (22summaries each); both
example builds; make lint; strict four-package allfeatures/alltargets Clippy-Dwarnings;
warning-denying four-package docs; metadata/tree/diff all exit0. Validated-midi
16ticks/32messages noendpoint; weighted mk2-core16steps succeeds. Former TM serde
feature exits101 specifically missing feature. Exact unchanged external enabled-
serde consumer copied to independent logroot/serde-consumer, locked offline101
specifically dependency missing-feature, not trait/compiler failure; source files
bytechecked against original pre04 consumer. Metadata confirms no TM serde feature
or direct dependency; pure dependency tree excludes rack/midi/serde. Actual lock
and manifest diff removes only the unused TM serde edge, no version/checksum or
core serde change. No runtime/test/fixture code changed.

Restricted make test exit2/RT146passed,4CoreMIDI-init failures,3ignored retained
in make-test-restricted.log. Single actual unchanged require_escalated host retry
exit0, **37anchored summaries1115passed/0failed/3ignored**, RT150/0/3, raw
make-test-host.log and JSON retained. Sessions91873/16945 completed, no lost-handle
rerun. Existing block0.1.6/no-default unused_mut notices remain visible.

Both actual aarch64 and Rosetta x86-64 mk2-core executables were file-identified,
run for18 controls×weights cases×128data rows, byte-equal per pair. Independent
primary oracle `/tmp/oxurack-arc14-cdc03-architecture-oracle.py LOGROOT` selfchecks
nine frozen RNG words and independently matches **4608rows** register/DAC/main
float/note/velocity/noise/gate/seven Pulses/four conjunctions/Volts bits/notes.
One physical64-bit host, not32-bit/crosshost/whole-LFO portability proof.
Fresh finite MIDI2000/15rows SHAa92c9648a5fe07f7b90cfe674c7d7ff9877fdd0e57972762dedb6be9ff3124fe;
LFO10000/78 SHA0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8;
expanders1000/2 SHA5f992af1ea71a24d96ab9fed04d86adcdd6e85aedc395164c0a45eeb5bdfccb3.

Independent actual live driver `/tmp/oxurack-arc14-cdc04-independent-live.py 7e9b5ba...`
uses unchanged author-v2 command recipe with candidate assertion/readiness/sample
barriers. Raw commands/streams/Scope/savedRON/analysis:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc04-independent-live-qq2v21i5/`.
Played exit0/sample10655/68MIDI/85240signals, fresh exit0/sample885/12MIDI/7080signals;
sent0/zerooverwrite/noendpoint. Full-register raw.5 at9501 and.3 at9998 verified
from complete CSV; actual invalid1.1 rejects/preserves0; live/watch/rewire/restored
routes/force/save/fresh/cleanup all exercised. Fresh starts0/376On55velocity79;
pause and quit cleanup include NoteOff/CC123/CC120 atactualsample. No listening
witness inferred. This proves software workflow, not adequacy of shipped prose.

## Row walk and two concrete omissions

| Row | Disposition at7e9b5ba | Evidence |
| --- | --- | --- |
| F01 | done | Actual metadata/lock/unchanged old consumer negative; real Patch tests/save. |
| F02 | done | Named algorithm/mapping/docs, actual public example/4608 independent rows/2ISAs and finite traces; precise envelope. |
| F03 | done | Current public migration/rejection/defaults and1000continuation/2000fresh complete-reference tests in both facade modes; actual savedtyped fields/routes/restart. |
| F04 | done | Independent complete CLI/live/save/fresh capture above and permanent nonempty unchanged tests; no endpoint. |
| F05 | done | Current actual wrapper/lifecycle/failedsender/oldchannel suites and observed panic/quit cleanup; plainstop distinct. |
| F06 | open | README main gate diagram still connects bit0 directly to gate, omitting sampledclock; shipped root sequence lacks concrete interphase waits/full-register witnesses and fresh interactive launch/commands. |
| F07 | done | Complete current matrix/failures/retry/4608oracle/traces/live above. Correction docs gates still required. |
| F08 | open | Scope/commits/raw attribution honest, but complete usable runbook claimed before binding instructions are actually shipped; corrected closeout needed. |

Root README current314–418 tells users to use sample progress but code block
immediately toggles q/rewires/force modes, gives no per-phase threshold/condition,
and has no explicit fresh rack-live command. The implemented harness did use
1200/2200/600/etc progress barriers, so this is a delivery gap rather than a
runtime defect. Initial prompt supplied those exact conditions and required
corrected gate diagram; they must be visible in the usable documentation.
Issue one bounded two-README correction; no runtime/test/fixture changes needed.

## Retention, bubble-up and record limits

Earlier01/02/03 independent acceptances remain at their actual source/date,
linked in [arc ledger](../ledger.md), not relabeled current. Current six-path
diff inspection establishes unchanged code/dependencies/fixtures/semantic
inputs for their exhaustive65536×8×2/256pulse/weighted/public MIDI negative controls;
full current native tests corroborate applicability. Current04 independent proof is separately reproduced rather than CC green inferred.
No durable supporting artifacts produced; raw/tmp inventories above, CC originals
remain at their original paths. Historical fixed-delay author failure is preserved.
CDC two initial crateREADME reads used W cwd and failed, recovered exact S ranges
before use; no content/intake claim backdated. CC records one clipped multifile
intake recovered prospectively; no clean-intake fabrication. No raw host file for
CC terminal71278 is invented; independent CDC host log is a distinct execution.
Original prompt and historical evidence immutable. No arc amendment needed: the
remaining repair fulfils the existing promise. Higher-scale assembly/fresh review/
Duncan witness/downstream reconciliation/main integration remain separate.
