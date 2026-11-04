# CC correction01 — bounded turns, ordered EOF and delivered workflow proof

2026-11-04 local. Execute this numbered correction from clean
X0a6ec83033901b596a3be79def08b922c9e52253, branch
codex/arc15-interactive-runtime-foundations. Initial cc-prompt.md SHA
953648a0228390bbc6a502fcf5d284f173e9ccddd0ceea0374a995263e8e0843 remains immutable.
Initial return W39c12f282f9696b2b3b8d25993313318d85c6ec4. Current independent
review supports CS01/03/05/06/07 at0a6/date; CS02/04/08 remain open, all7 arc rows
open.0/5 corrections executed; this becomes1/5 on execution.01’s3/5 and02’s1/5
remain historical. No budget/model/Operator decision or architecture question.

R=/Users/oubiwann/lab/oxur/oxurack; X=R/.worktrees/codex-arc15-interactive-runtime-foundations;
W=R/.worktrees/planning; P=W/project01-mvp; A=P/arc15-interactive-runtime-foundations;
D=A/slice03-coordinated-session-shutdown. Whole-Arc15 actual authorization and
approved supervisedA persist; same CDC /root/cdc_slice02 selected Sol6.1/high,
SAME resumed CC /root/cdc_slice02/arc15_slice03_cc selected Luna6/high(initial
fork_none), backend beyond configuration unknown. Parent coordinates only.
CDC owns W/index through issue; afterward CC solely owns mutable X/index plus
ONLY D execution notes/ledger proposals/dated CC closing-report update/new
artifacts/cc-iteration01. CDC/root freeze writes/unstable-source review until
explicit clean committed handback. No competing reviewer/implementer context.

No main/PoC merge/push/PR/release/endpoint, Arc07/06 execution, new investigation,
library/dependency/global runtime choice, debug hook, inherited-FD flag change,
raw detach or closed-research timer reset. Protect main5b/S9b/I7f and sole
original untracked audit. Preserve issued prompts/original raw CC/CDC evidence.
Allowed source ONLY control.rs,supervisor.rs,shutdown_regression.py under
crates/oxurack/examples/rack_live/ and README.md. Editor/protocol/trace/playback/
input/libraries/RT/modules/fixtures/manifests/lock are read-only. Actual source
need outside these four paths goes to CDC BEFORE edit.

## Required intake before edits

Read bounded complete text; recover every omitted range before use. Preserve
actual readback/source/chronology in D/slice-plan.md, no backdating. Revalidate
branch/prompt/index on recovery; do not repeat unchanged full history merely
for a small dependency. Existing reliable guidance loads may be retained.

| Order | Exact material | Scope / purpose |
| --- | --- | --- |
|1|This prompt; D/slice-plan.md; D/ledger.md|Required-full; current assignment/rows/ownership|
|2|D/cdc-verification.md; D/artifacts/cdc-0a6ec83/README.md|Required-full; active independent verdict, accepted scope/retention and exact F01–F04 below|
|3|D/artifacts/cdc-0a6ec83/{eof-probe-three-request-fixed.rs,eof-probe-three-request-fixed.log,budget-probe-added.rs,budget-probe.log}|Required-full; actual production-method peer negatives. First two-request pass and cap2/expected3 setup failure are separately retained, not relabeled as target failures|
|4|Same gates.jsonl/process.jsonl/make-{restricted,host}-population.json,shutdown.log; closing-report current proposal|Required-data all11 gate records/all3 process records/all27+37 make populations, exits/source/binary and full raw shutdown witnesses; CC close required-full112lines/current exactEOF. Observe witness method limits, not a claim of actual S+ where none captured|
|5|X control.rs|Required-sections RendererLiveness/current run_supervised through777, service_control_events777–889, actual cleanup/LiveFailure, changed95-test native/Cancel/health/helper definitions. Complete symbols/dependencies before change|
|6|X supervisor.rs|Required-sections SocketPump1–345, take_events/pumps/publication700–890, actual private-peer fixture, data-turn budget test near1430–end; restoration unchanged/referenced only|
|7|X shutdown_regression.py1–577 and README new interactive block; pty_regression.py|Shutdown required-full; README complete live/rehearsal sections; canonical required-sections wait_visible_suffix and run_sample_fixture489–531 plus helpers used. Retain actual fixed menu/paint/cancel tests untouched|
|8|A/arc-plan current03/D4/authorization; W/AGENTS current; project Current direction; initial prompt binding D4|Required-sections; same whole-arc scope/limits, only this correction changes implementation method, not guarantees|
|9|Installed K=/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills: engineering-methods guide07/template, PM02/03, work-verification05, testing validation gates; Rust EH01–03/OB17/CA01–10/CLI27/43|Required-sections corrective intake/retention/issuing/actual-substrate/ownership/bounds/errors. Earlier complete entrypoints/mode loads may be retained if still available; reload lost applicable contracts|

The initial manifest playback alias was author error: actual read-only module is
X/crates/oxurack/examples/turing_machine_midi/playback.rs, declared by main119–128.
Main actual EOF609, not562. Existing qualified recovery remains; do not invent
pristine intake. No playback edit/re-reading unrelated finite runner needed.

## F01 — one owner turn owns every prepass budget (CS02)

Demonstrated product defect: control calls take_events(8), then up to eight
service_control_events→take_events(0). Each call allocates a fresh data64KiB
and control-frame64 allowance. The real private-peer negative queues valid
protected replies and observes73728 data bytes across nine prepasses in ONE
owner turn, against65536. This is a true byte-count failure, not telemetry.

Binding repair: allocate ONE private UiTurnBudget at the start of each actual
outer owner loop. Carry its remaining combined UI data read+write bytes65536,
control-read bytes65536, control-write bytes65536 and control frames64 through
ALL initial/per-command/control-only prepasses. Preserve trace’s separate16KiB
combined turn. No lower helper may reset an exhausted allowance. Partial
frames/decoded data/publication tags survive budget exhaustion unchanged.
Recommended private shape in supervisor.rs: `UiTurnBudget { data_left,
control_read_left, control_write_left, control_frames_left }`; actual
`take_events_with_budget(max_requests,&mut budget)`/pump methods decrement
actual bytes/frames and service_control_events borrows the SAME object.
Keep a standalone wrapper only for startup/cleanup/isolated tests where one
call is genuinely one turn; run_supervised MUST use the shared object.

Controls/ACK/progress remain before deadline decisions and commands. Preserve
at most8 commands/1 due sample; no extra tick/catch-up. If an allowance is
exhausted, retain work for the next outer turn rather than executing new work
before service/deadline adjudication or dropping already-fetched IDs. Ordinary
valid control populations fit existing bounds; an abnormal flood is not license
to process unlimited control frames. Explain the finite exhausted-budget flow;
no new queue beyond bounded existing fetched batch/retained transport storage.

Permanent real-peer test: adapt the supplied byte-counting negative to share
ONE budget across the exact initial+per-command calls, drain peer between calls,
assert cumulative bytes<=65536 and budget never increases. Include both read
and write consumption in that same data allowance, control bytes/frame limits
and an exhausted second call making no progress. Existing one-byte private
pump test is useful but only checks one lower pump; preserve it. No public
high-water accessor or generic verifier.

## F02 — control prepass cannot consume ordered EOF ahead of fetched tail (CS02)

Executed negative: real peer queues three valid requests; owner fetches all3,
completes1, then peer sends frontend_eof. Newly seen EOF defers one pump; after
request2 the second actual control-only service sets stopping despite fetched
request3 still pending. It would become CancelledBeforeExecution although EOF
must execute every already-submitted request. The supplied cfg(test) probe uses
actual encode_frame/take_events/service_control_events, not another protocol.
The two-request/one-prepass case PASSED; preserve that contrary observation.

Binding repair: distinguish ordered frontend_eof from immediate Cancel in the
control-only prepass. Carry an owned pending-EOF marker until EVERY previously
fetched request in the outer batch (and data preceding EOF) has been executed/
accounted for; stop before the next sample when that ordered boundary is
reached. Urgent cancel/Fatal/Shutdown still stop before the next operation and
retain CancelledBeforeExecution for unstarted fetched IDs. A request already
executing stays atomic. Publication before ACK, ACK/progress before deadlines,
original framed-Cancel/native cleanup and the retained32/33 book remain.

Recommended: control prepass returns/updates `ordered_eof_pending` separately
from `stopping`; owner discharges it only after its fetched batch is empty.
If budget exhaustion retains a batch, EOF stays behind that batch across the
next service turn; do not hide pending requests merely because supervisor.data
is empty. The original trailing-EOF path must still work. Use actual available
types; private helper names are local discretion, no public API/ID change.
Permanent regression uses three fetched requests and EOF arriving after1;
verify2/3 execute in order once, never become cancelled due solely to EOF,
and EOF only then triggers cleanup. Keep the original final-unterminated12/64
canonical populations, immediate/full-book Cancel and real native cleanup tests.

## F03 — finish the issued recovery witness predicates (CS04)

No new runtime failure is asserted. Current independent script repeats bounded
failure/reaps/full state, but initial/combined/partial functions only bracket
termios with Popen.poll(None). They do NOT capture the claimed S+ state strings;
initial/combined also accept ANY nonzero rack code, including panic101 or a
signal exit. The permanent oracle therefore misses binding conditions.

Reuse existing trace_regression.process_state/process_is_live (or equivalent
same ps-state predicate): capture actual RACK states immediately before AND
after tcgetattr, reject empty/Z/E/X states, record both strings and complete
baseline/during/final termios arrays. Host-alive/PID presence is insufficient.
Use existing150ms hook; actual reap of BOTH workers precedes this witness, then
final equality after rack exit. Require rack exit EXACTLY1 and measured elapsed
<=4000ms for initial/combined/partial, not only an expiring polling loop or any
nonzero exit. Raw key may be unread: failed display recovery, never graceful
key receipt. Preserve actual host/rack/workers SID/PGID/foreground, independent
prefill/open-file flags and no output read through actual rack reap. No new
production fixture/OS cause inquiry. Worker-death routes already reuse the
strong trace helper; retain their evidence with source/date applicability.

## F04 — usable literal partial-edit/save/fresh workflow (CS08)

README currently puts `sta` and `tus` on separate command lines in a paste block,
which submits two commands, while the script concatenates them without a held
partial/watch phase. It also uses fixed /tmp/oxurack-session.ron, which can
already exist under the nonoverwrite save contract. The script’s fresh process
asks q/status but asserts only BPM/note; those fields cannot prove q or sample0.
These are delivered-doc/proof gaps, not a new musical-engine requirement.

Binding repair: give an explicit endpoint-free interactive launch and practical
fresh unique save-path step. State that the REPL does NOT expand shell `$VAR`:
print a concrete generated absolute path for the user to paste into `save`.
Use prose/keystroke instructions for `sta` WITHOUT Enter, then append `tus` and
press Enter; do not publish them as separate submitted lines. Keep existing
no-device heredoc runbook. Test exactly the documented launch/keys/fresh paths,
not an unshipped alternative. No endpoint/model/user-choice questionnaire.

Concrete actual workflow method: reuse the ALREADY shipped debug-only sample300
fixture (default unset, no new hook) in the regression, as canonical
run_sample_fixture does. Play/observe two increasing samples, paint `sta` and
WAIT; at actual sample300 setter/watch ParameterChanged assert redraw STILL
contains the unsubmitted `sta`, then append `tus`+Enter and require a NEW status
(not a stale `patch=` from earlier output). Pause/note/save/fresh load the exact
file. Assert fresh q=.5 (actual sample300 setter), BPM1000, note+author, sample0
and empty strict stdout; both process exits0/save success. Canonical existing
sample fixture remains untouched. Human manual instructions need not expose
this test hook; the repeatable software check uses the existing actual setter
so live-watch/partial/save composition is observable. No timers guessed as
musical progress or engine phase restored from config.

## Retention, required fresh gates and return

Retain independent0a/date core479/graph69/workspace1129/0/3 includingRT150/0/3,
restricted1115/4/3 includingRT146/4/3, with unchanged library/RT/module/manifest/
lock/fixture rationale. Native/shared/controller and current music/Scope/21+22
assertions rerun through full affected facade all-targets default/no-default.
Retain CS01 renderer/partial-frame, CS03 actual health/Cancel + direct common-
cleanup first-error tests and CS05/06 facts only with explicit unchanged-input
applicability. The first-error variant calls real finish_owner_core with a
renderer cause, not run_supervised itself; preserve that attribution and the
actual full-run link, never invent a stronger executed route.

After LAST relevant edit fresh facade alltargets default/no-default, facade docs,
both rack-live builds/MIDI example, make lint, strict workspace allfeatures/
alltargets Clippy-Dwarnings, warning-denying workspace docs, Python AST/diff
check. Fresh default build immediately before EACH full canonical/trace/shutdown
script; retain full argv/exits/populations/source+binary. Literal shipped
workflow uses verified fresh paths and actual complete process outcomes.
No routine fullhost make repeat absent a delta invalidating the above retention;
no silent waiver of initial prescribed gates, which CDC reproduced at0a/date.
Preserve all failures/retries and existing warnings; actual host permissions
remain authorized where needed and must be named truthfully.

Old CC4100 receipt has only a numeric requested-duration/alive field and stale
2300 prose, no retained monotonic timing/source witness. It stays attributed
CC evidence with that limit, not independent duration proof. CDC owns its one
separate pinned-old-source check; DO NOT rerun old trials or manufacture a repair
for historical receipt labels. Preserve original bytes and current verdict.

CC writes only allowed03 execution notes/proposals/dated canonical closing-report
append/current pointer/new artifacts/cc-iteration01. Intake/readback precedes
edits. Return exact scoped source/W commits, actual path/index states and all8
row proposals with current vs retained evidence/limits. Source repairs belong
CC; CDC independently reproduces corrected transitions then closes03 if supported,
assembles/fresh-independent-gates Arc15/retrospectives/bubble-up. STOP before
Arc07/06/main actions, no self-acceptance. Exact named local --only commits;
unknown staged/dirty paths stop and reconcile. No extra proof families.
