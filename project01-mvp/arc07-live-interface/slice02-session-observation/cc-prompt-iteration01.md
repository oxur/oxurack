# CC correction 01 — finish the usable session-observation contract

2026-10-15. Arc07/Slice02, Three-Contributor Workflow / Expedited Mode.
Current assignment: `arc07-live-interface/slice02-session-observation/cc-prompt-iteration01.md`.
Predecessor: `cc-prompt.md`, returned at source 10270f9/planning f87067d.
CRC's [initial review](crc-verification.md) requires in-scope repairs F-01–F-05
and completion of E-01/E-02. All five SO rows remain open. Correction 01 issued,
0 corrections executed; existing five-iteration limit applies. Duncan relays to CC;
return the repaired candidate/evidence to CRC. No redesign or new inquiry assigned.

S=`/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-oxurack-module-behavior-installation`,
branch `codex/oxurack-module-behavior-installation`, exact source pin
`10270f9595c960702ab90c578e0cbce1e2f826d3`.
W=`/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`, branch planning;
P=W/project01-mvp; D=P/arc07-live-interface/slice02-session-observation.
K=`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Author intake planning13dd24a plus this CRC packet. Main remains clean cd3119c.
Recheck HEADs/dirty paths. Source drift or an unavailable binding input returns to
CRC; do not reset work or copy another context's receipts.

## Outcome and complete forward intake

After this correction Duncan can execute directive14's exact commands to edit,
watch, unload/reload and save a playing rack, preserving musical behavior, honest
lifetime/retention boundaries and Scope preferences. Deliver code/tests/docs as a
reviewable source candidate on S. CRC acceptance and eventual main integration by
Duncan or explicit delegate are separate; no merge/push/release/endpoint operation.

Before dependent edits, read this bounded manifest and record actual ranges,
source state, truncation recovery and a source-cited contract readback in D/ledger.md.
Do not reconstruct or erase missing initial read receipts. Complete the forward
intake, acknowledge the prior limitation, then implement under existing authority.
A separate intake-only return is unnecessary. No required-data queries assigned.

| Order | Required input | Complete extent / purpose |
| --- | --- | --- |
|1| W/AGENTS.md; this assignment; D/slice-plan.md; D/ledger.md; D/crc-verification.md | Required-full: active authority, five rows, prior limitations and reproduced failures. |
|2| P/cdc-directive14.md D1 through end of D3 (stop before D4); D/cc-prompt.md | Required-section directive; required-full predecessor: preserve all current behavior/oracles/gates, separate05/06. The manifest here replaces predecessor intake traversal for this correction; its binding implementation contract is unchanged. |
|3| P/project-plan.md Current direction v3.52 through its Version History; Arc07 arc-plan.md Current executable plan through Practical delivery constraints | Required-section: runnable scope/order/integration and no expansion. Later archived history is reference-only. |
|4| K/collaboration-framework/SKILL.md; K/project-management/guides/README.md; K/engineering-methods/guides/07-implementation-prompt-authoring.md; K/rust-guidelines/SKILL.md | Required-full: updated 2.7.2 process, authoring/intake and domain guidance. |
|5| K/rust-guidelines/guides/02-api-design.md API-02/03;05-type-design.md TD-02/03;03-error-handling.md EH-01;07-concurrency-async.md CA-01/02/07;14-cli-tools/04-output-and-ux.md CLI-27 | Required-section, complete named patterns/examples/rationale. Read related governing definitions when encountered. |
|6| S/crates/oxurack-core/src/observation.rs; S/crates/oxurack/src/observation.rs; S/crates/oxurack/tests/observations.rs; S/docs/user-testing-rack-session.md | Required-full: packet/error state, cursor publication, current tests and actual user entrypoint. |
|7| S/crates/oxurack/src/lifecycle.rs and persistence.rs all production before cfg(test); lib.rs Oxurack/build_base_app/new/start/stop and reexports; commands.rs execute_command/set_bpm; labels.rs/cables.rs all production | Required-section: authoritative identity, commit/cleanup/aliases. Read existing failed-candidate/removal/counter tests when extending them. |
|8| S/crates/oxurack/examples/rack_live/control.rs all production plus tests for owner turn/watch, native failure accounting, restart/unload, resume and save/replay; rack-live.rs all; input.rs Reader::shutdown | Required-section control/input, required-full rack-live: construct one view/owner and preserve cancellation/shutdown. |
|9| S/crates/oxurack/src/scope.rs ScopeError/configure; examples/turing_machine_midi/playback.rs Session/send_performance/finish;workbench.rs write_view; both pinned musical fixtures; README live-rack section | Required-section helpers/README, required-full fixtures: typed Scope failures, same sender, header rendering, real music. |
|10| D/artifacts/crc-initial-regressions.patch and crc-initial-observations.txt | Required-full small specimens: five actual failing assertions and CLI transcripts. Do not apply production fixes from scratch; none exist there. |
|11| Other historical packets, note schema/Rustyline APIs, earlier arc reports | Reference-only. No05/06 probe, dependency choice or release investigation now. |

Readback must connect D1 packet positions, D2 old/new envelopes and D3 typed tails/
SessionView to the concrete repair/tests below. Explicitly explain why observation
failure cannot corrupt loaded origin or terminate playback and why malformed input
must leave the owner alive. Missing required material blocks affected edits; recover
truncated outputs completely. On context recovery reload unavailable binding inputs.

## Applied guidance and exact repair route

CRC inspected the pinned production/test paths and compiled five failing tests in
a test-only archive; the source checkout was not modified. Native gates passed.
The actual defects and line references are in the review. These decisions repair
existing contracts, not add behavior. Private helper naming is local discretion.

| Guidance actually applied | Decision and target / proof |
| --- | --- |
|API-02/03 SHOULD;TD-02/03 SHOULD| Keep owned records/origin/view preferences, borrowed tail parser, typed IDs and errors. Store preferences independently of disposable Scope/World; test unload/reload capacity/selection and exact identities. |
|EH-01 MUST; AP-25/AP-33 AVOID| Recover parsing/tag/selector failures as replies; terminal I/O failures still reach combined cleanup. Preserve authoritative LoadedIdentity even if observation is unavailable. Check valid/malformed commands plus failed capture/cleanup paths. |
|CA-01 SHOULD,CA-02 MUST,CA-07 SHOULD| Keep the one synchronous rack/MIDI owner, existing bounded input thread and documented blocked-stdin detach boundary. No async sender, new queue or terminal dependency. Test existing shutdown/fairness rather than substitute a model. |
|CLI-27 MUST| MIDI rows only on stdout, replies/watch/help on stderr, typed tails reflected in docs. Exercise actual binary with stdin open and distinct output captures. |

### 1. Fix packet positions and envelopes together — F-01/F-04

`crates/oxurack-core/src/observation.rs::take_packet` currently returns cumulative emitted count;
facade `flush_staging` discards that count and surviving positions. Make packet
positions local to one drained operation: take the emitted total, reset that local
count to 0, drain the retained suffix; preserve active cable IDs, next cable ID and
terminal failure state. All initial-load/live packets then use the same position-
aware publication helper. Do not manufacture a batch for an empty packet.

Initialize Journal lifetime 0, next_lifetime 1. Before dropping the retired App,
capture its actual completed sample and PatchInfo. Recommended private prefix shape:

```rust
// Design sketch, not compiled drop-in code. Private representation may adapt.
type Retirement = (LifetimeId, u64, ObservationChange);
// publish_staged(new_lifetime, new_sample, Option<Retirement>, packet)
// New packet records use (new_lifetime,0); prefix uses its own retired envelope.
```

One successful lifetime operation still has one batch ID. Reserve the total
prefix+emitted sequence range with checked arithmetic before appending anything;
append each surviving record at `base + prefix_count + position - 1`. The prefix
is sequence base, with its captured old lifetime/sample. Candidate summary alone
has last_in_batch=true; explicit unload has a single final retirement record.
Failed candidates consume no global positions. All reservations happen only at
successful mutation/commit; observation capacity/exhaustion never rejects mutation.

For live operations transfer full emitted total/positions too, not just payloads.
Default staging and journal stay1024; no new byte budget or generic event service.
Use existing prepared cable order/descriptor-before-despawn behavior unchanged.
Make sure empty unload after admission still produces no ID/batch/history change.

### 2. Separate observation availability from authoritative state — F-05

In lifecycle.rs::restart, read origin from current LoadedIdentity rather than
Journal.current. Add a private `pub(super) origin(&self) -> &PatchOrigin` accessor
in persistence.rs if needed. Successful commit updates actual identity regardless
of any ID allocation/publication failure; patch_info may keep returning the typed
unavailable error, while has_patch/snapshot/restart/playback remain truthful.

Preserve the original public enum extensibility/owned-field contract and document
observation errors/ownership on the touched API; no unrelated API cleanup.
Check cursor identity **before** the target journal's exhaustion; both failures
leave cursor position unchanged. Keep the first terminal exhaustion cause stable.
Core staging must retain the difference between cable-ID and local-position
exhaustion. Recommended small typed adapter in the already public core observation
module: `StagingFailure::{CableId, Position}`, with an optional failure accessor;
map to facade ObservationCounter::CableId/StagePosition at publication. Preserve
existing public take_packet callers or adapt their named in-scope use explicitly.
No test-only public counter-setting API. Existing near-limit inline core tests
can inspect private fields; facade tests can force private Journal limits and
exercise real public mutations. A tiny production mapping function can be checked
against both actual core failure variants without a new dependency or test hook.

When `watch on` cannot obtain a cursor, print one unavailable reply and leave it
off, continuing the music. Existing later-read exhaustion does the same. Writer
failure remains terminal and must run ordinary MIDI cleanup/combined reporting.

### 3. Restore the exact RON command grammar — F-02

In control.rs, replace custom comma/semicolon/colon/whitespace value grammars with
ron0.12's already installed dev-dependency. Parse fixed verb/target/field tokens
first and keep the remaining UTF-8 tail intact. Recommended token helper:

```rust
// Illustrative, not compiled here; consumes one token, preserving the rest.
fn word(input: &str) -> Option<(&str, &str)> {
    let input = input.trim_start();
    if input.is_empty() { return None; }
    let end = input.find(char::is_whitespace).unwrap_or(input.len());
    Some((&input[..end], input[end..].trim_start()))
}
// fixed tokens = repeated word(); value tail = remaining slice, once.
let pairs: Vec<(String, String)> = ron::from_str(tail)?;
let tags: Vec<String> = ron::from_str(tag_tail)?;
let transform: Option<oxurack::CableTransform> = ron::from_str(transform_tail)?;
```

Bind errors at the command handler as recoverable replies before mutation; `?`
above belongs in parsing helpers, not the outer owner return. Labels use
RON String or Vec<String>; Tag::new validates decoded strings. Find owns decoded
strings then borrows `Vec<&str>` for find_tags; do not return dangling references.
Scope selectors use decoded pairs; [] is MIDI-only. A missing patch transform tail
means None; a supplied tail is an entire RON Option<CableTransform>. Reject trailing
garbage through the same parser. Preserve existing raw path/scalar setter tails,
dotted names as whole selector tokens, rack-only notes and field validation.
Restore explicit CLI unpatch through the ordinary facade occurrence API with
DirectApi provenance as the original prompt specifies; patch/label use Command.
No new CoreCommand variant or public source override is needed for the CLI.

### 4. Keep one SessionView across owner turns — F-03

Put it privately in control.rs or the optionally allowed rack_live/session.rs;
thread it through actual command/owner/watch helpers without changing the top-level
binary ownership or shared playback/Scope modules. Initialize once from startup
path/current rack and configured Scope, not on every command/turn.

```rust
// Proposed private shape. No World, MIDI sender or rack borrow is stored.
struct SessionView {
    origin: Option<oxurack::PatchOrigin>,
    display_name: Option<String>,
    selectors: Vec<oxurack::ScopeSelector>,
    capacity: usize,
    watch: Option<oxurack::ObservationCursor>,
    last_save: Option<std::path::PathBuf>,
}
```

On success only: load stores supplied File path/current display; restart retains
origin but refreshes metadata; unload clears current origin/display while retaining
selectors/capacity; save updates last_save without changing origin. Label changes
refresh display when relevant. Empty status shows `<unloaded>`, sample 0 and stopped;
play remains a recoverable rejection. Scope/write_view receives current origin
(or an explicit in-memory marker), never startup path after a replacement.

Deliver old cleanup through the same Session before configuring new Scope. After
successful replacement/restart reconfigure remembered selectors/capacity. Match
ScopeError::UnknownModule/UnknownPort/DuplicateSelector/UnsupportedKind as invalid
selection: report MIDI-only fallback, remember[] and configure[] at the same capacity.
Allocation/InvalidPortState/other failures report committed success with capture
unavailable, leave disabled/paused, and do not retry them as selector fallback.
Do not add an allocator-failure framework; the existing typed branch can be
checked inline with a private classification helper and actual selector failure.
Unload keeps preferences even though no capture exists. Remove reconfigures only
when it disabled capture; filter the removed module from remembered selections
and retain capacity, otherwise preserve existing retained Scope unchanged.
Explicit scope-select commits view preferences only after configure succeeds;
bad syntax/selector preserves old capture, preferences, time and observation stream.

Watch uses this persistent cursor,32 records/turn after replies/one sample; repeated
on preserves position. Gap replies identify [from,to) and point to status/cables/
label recovery. Find replies include lifetime/owned target; cable replies retain
stable ID/current occurrence. Final quit/EOF cleanup precedes bounded 1024 retained
watch flush; writers failing anywhere cannot skip MIDI cleanup. Keep deadline and
input fairness intact; do not rebase it for commands/watch or add catch-up ticks.

## Required checks — real use, existing helpers, no proof platform

Extend the native named files, not a permanent witness crate. The preserved patch
contains five **actually compiled and failed** baseline tests; port/adapt them into
the appropriate allowed test homes. Every new important test must fail the known
wrong behavior, not merely restate a helper's implementation.

| Rows | Setup/action | Required observable result |
| --- | --- | --- |
|SO-01|Existing21-record fixture, cursor before load, page split, equal accepted writes and aliases; two independent Bevy cursors after public reads, plus ordinary core without staging|Literal original order, every owned value/source/previous and sequence/batch/lifetime/sample; only true final marker; typed readers both see their unchanged records; core/graph consumers still work. Use existing tests/helpers rather than duplicate a typed-message platform.|
|SO-02|Real sample 300 then stop/drain→replace same fixture→restart→unload twice; initial empty reset; existing late private candidate and failed admission|Retirement sample 300/lifetime 1 followed by new sample 0/lifetime 2, correct reasons/origin/BPM/counts and batch/final markers; empty lifetime 0; failures consume no global IDs/history or old state; no-op unload unchanged.|
|SO-02/03|Original9-cable fixture, append1099 copies of modulation cable to make1100 incident LFO cables, load, cursor Now, remove LFO|1101 real removal changes, retain1024; cursor1130 gets gap[1130,1207), final sequence2230. Retained descriptors are distinct stable IDs with current occurrence0 as earlier parallels disappear; ModuleRemoved last. Separately retain small ID2/10 shifted-occurrence test.|
|SO-03|Original1025-write case;1100 actual registered Clock modules without supplied parameters/labels/cables (replace the current EmptyModule surrogate); empty/Now/Oldest/clones/foreign reader; inline near-limit counters|Exact original gaps/windows; typed named exhaustion with unchanged error cursor; foreign reader gets WrongFacade first. Actual successful edits/reloads/playback continue after exhaustion. A→exhaust→load B→restart retains B in LoadedIdentity, has_patch/snapshot truthful, never wrapped IDs.|
|SO-04/05|Run exact RON commands below plus malformed/trailing inputs, multiple prefix spaces, escaped text/dotted names|Decoded values and precise transforms, separate notes, exact tags; rejection leaves state/history/Scope/time intact and owner usable. Recoverable bad input followed by status/quit exits0. No raw-list/colon compatibility requirement for these new commands.|
|SO-04|Configured64-record LFO Scope→unload→load same fixture→different fixture→scope/status; invalid explicit selector; restart/remove with fake sender|64 capacity/selection survives compatible reload; current origin displayed, invalid new-rack selector gives explicit MIDI-only fallback; empty status truthful. Old cleanup exactly once via same Session before fresh Scope; unrelated removal preserves capture.|
|SO-04|Actual owner with advancing writer/backlog and native fake sender, including broken watch writer and shutdown backlog|At most8 commands/1 due sample/32 records per turn, due pause/quit wins; sustained watch permits samples. Final EOF/quit/SIGINT keeps bounded flush≤1024 and sends cleanup despite writer errors; errors combined. No actual endpoint.|
|SO-05|At sample200 subject/control, same changes through CLI versus direct APIs; watch/query/save only on subject; compare next 1000 samples|Complete MIDI events and selected Scope equal and nonempty. Use existing direct_sample_with_scope, command, build_rack helpers; observers cannot perturb ongoing music.|
|SO-05|Load subject's saved configuration into fresh rack and independently prepare edited original patch; run both 2000 samples, plus untouched negative control|Nonempty complete MIDI/Scope equal for edited pair; unchanged control differs. This tests current integration, not a byte-equal file or an empty stream.|

For the musical case use existing LFO fixture/Scope helper. Set Clock bpm90,
TM write_probability0.25, LFO frequency_hz1 on both, and replace only the LFO→TM
modulation cable's transform with Some(Affine{factor:0.25,offset:0.0}); set a decoded
rack description/notes/tags on both. CLI uses approved commands; independent rack
uses direct setters/labels/unpatch/patch. For fresh reference, mutate the original
Patch data to those values and write a separate fixture using existing save helper;
do not derive the reference by loading the subject's saved file. Compare complete
traces/selected Scope, not counts. Retain existing nonempty/negative-control checks.

Exact interaction fragment, each entered between samples as applicable:

```text
label set rack description "hello world\nsecond line"
label set rack notes ["alpha", "beta"]
label set rack tags ["demo", "session"]
find all ["demo", "session", "demo"]
label get rack notes
pause
scope-select [("lfo_main", "bipolar_out")]
patch lfo_main bipolar_out tm_main write_modulation Some(Affine(factor: 0.25, offset: 0.0))
unpatch lfo_main bipolar_out tm_main write_modulation 1
scope-select []
```

Update README/help/runbook to this actual grammar, including recoverable bad input,
64-capacity unload/reload/fallback/current-origin steps and restart. Keep finite
examples/tutorial value. Avoid redirecting stderr away and then telling the user
replies appear in that terminal: document a second-terminal tail or leave stderr
visible. Execute documented commands, not merely grep their presence.
Run real stdin-open default/no-graph sessions until nonempty music, covering the
original load/edit/watch/Scope/unload/rejected play/failure/reload/quit recipe and
EOF/SIGINT. Wait for observable samples/notes rather than a brittle short sleep.
Preserve any failed/zero-output attempt as such.

### Gates from S on the final candidate

Same mandatory commands as predecessor; no new release campaign:

```text
cargo test --locked -p oxurack-core --all-features
cargo test --locked -p oxurack-graph
cargo test --locked -p oxurack --all-targets
cargo test --locked -p oxurack --all-targets --no-default-features
cargo build --locked -p oxurack --examples
cargo build --locked -p oxurack --examples --no-default-features
make lint
cargo clippy --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked -p oxurack-core -p oxurack-graph -p oxurack --all-features --no-deps
make test
git diff --check
```

Retain restricted CoreMIDI failure146/4/3 and use unchanged authorized host retry
(RT 150/0/3). Keep block0.1.6 advisory and existing no-default unused-mut visible.
Fresh MIDI2000/LFO10000 retain predecessor hashes98e109…dc7b and988563…687c
(full values in original prompt/review). Existing accepted01/Arcs09–12 engine/RT
proof may retain original revision/date where unaffected; this does not waive
current changed publication/CLI/Scope/musical checks or any mandatory gate.
No SO row was accepted in initial review; green CRC native gates are useful
baseline evidence, not a retained row acceptance. No coverage/soak/terminal-library
investigation, new validator or hardware audition.

## Exact scope, stops and return

Only these 10 source paths (one optional new) may change; tests inline where named:

- crates/oxurack-core/src/observation.rs
- crates/oxurack/src/observation.rs
- crates/oxurack/src/lifecycle.rs
- crates/oxurack/src/persistence.rs
- crates/oxurack/src/lib.rs — **test regions only**
- crates/oxurack/examples/rack_live/control.rs
- crates/oxurack/examples/rack_live/session.rs — optional new private helper
- crates/oxurack/tests/observations.rs
- README.md
- docs/user-testing-rack-session.md

Core emitters, graph, Scope/shared playback/workbench, old fixtures, module engines,
RT, Cargo manifests/lock, note schema and editor dependencies remain unchanged.
A real unavailable symbol/path or consequential contract/scope change returns to
CRC before dependent work. Do not edit production outside this allowlist to make
a test feasible. No separate investigation is authorized; if one becomes necessary,
propose usefulness/applicability/budget/stop conditions to Duncan before starting.

Planning changes: only D/slice-plan.md execution notes, D/ledger.md,
D/closing-report.md and necessary named results under D/artifacts/. Preserve this
prompt, initial prompt, directive/escalation and CRC review/specimens. Product docs
belong in S, supporting records in D; no new reporting hierarchy. Use existing
records for truthful complete forward intake, commands/exits/attempts, per-row
proposed evidence, self-review, artifact inventory and bubble-up. Keep SO rows open
for CRC, with CC proposed status separate. Note history 05 and successors remain held.

Commit source/planning separately with explicit **actual** changed paths:
`git commit --only -- <named paths>`; stage new files individually first. No wildcard
staging, merge or push. Return this prompt identity/hash, source/planning hashes,
worktree status and the exact remaining limitations. CC must execute this assignment;
the previous close is context, not its completion. CRC independently reviews next.
