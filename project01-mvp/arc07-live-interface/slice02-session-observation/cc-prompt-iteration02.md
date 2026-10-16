# CC correction 02 — finish the remaining session-observation details

2026-10-15. Arc07/Slice02; Three-Contributor Workflow / Expedited Mode.
Current assignment: `arc07-live-interface/slice02-session-observation/cc-prompt-iteration02.md`.
Predecessor: immutable iteration01, SHA256
`23ef90ce97d13cf12a7a2573a4efca82bbf29fc5d650079132181d68f013bf41`.
CRC reviewed source `4e450c06fe8af9813884ce05f74beb334ab6b310` / planning
`4209ecbbe88fb2513a3601ca90847a4ec3802868`. SO-01/SO-02 are CRC-accepted
at that source. SO-03/SO-04/SO-05 remain open. One correction executed of five;
correction02 is issued, not executed. Duncan relays; CC implements; CRC reviews.

S=`/Users/oubiwann/lab/oxur/oxurack/.worktrees/codex-oxurack-module-behavior-installation`,
branch `codex/oxurack-module-behavior-installation`, exact source pin above.
W=`/Users/oubiwann/lab/oxur/oxurack/.worktrees/planning`, branch `planning`;
P=W/project01-mvp; D=P/arc07-live-interface/slice02-session-observation.
K=`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Planning intake4209ecb plus this CRC packet; protected main remains cd3119c.
Recheck roots/HEADs/dirty paths. Unexpected source drift returns to CRC, without reset.

## Outcome, authority and reading

Finish four small omissions in the already runnable session: preserve the first
observation failure, restore prescribed public enum extensibility, explain current
state recovery after a watch gap, and complete the specifically assigned TM edit
in the existing musical comparison. Existing directive14 D1–D3 and five row criteria
remain binding. No redesign, new inquiry, schema/dependency or successor work.
Delivery is a source candidate with separate planning evidence; acceptance/main
integration/release and endpoint operation are not part of this assignment.

Before dependent edits, receive every required portion below and record actual
ranges/identities, truncation recovery and a brief source-cited contract readback
in D/ledger.md. Read one file/section at a time in bounded contiguous chunks
(about120 lines); inspect the tool response before the next read. Recover clipped
text before affected edits. Grep, hashes and another context's read do not prove
received text. An intact earlier full read in this same context may be retained
with its actual extent/identity; after compaction reload unavailable contracts.
The earlier intake-order violation stays historical; no backdated receipt or
intake-only rerun is requested. No required-data queries are assigned.

| Order | Exact input | Required scope / purpose |
| --- | --- | --- |
|1| W/AGENTS.md; this prompt; D/slice-plan.md; D/ledger.md | Required-full; authority, current two accepted/three open rows, iteration and preservation boundaries. |
|2| D/crc-verification.md, section Correction01 independent review through its end; D/artifacts/crc-correction01-regressions.patch, final crc_correction_review module | Required-section; current actual first-cause failure and row dispositions. Earlier review/specimens are reference-only. |
|3| P/cdc-directive14.md entire D1 and D3 sections (stop before D2/D4 respectively); D/cc-prompt.md Recommended public and internal shapes (stop before Producer → staging → commit → journal recipe); D/cc-prompt-iteration01.md entire section 2 (stop before section 3) and the complete musical recipe paragraph beginning For the musical case | Required-section with governing definitions; preserve original policy and exact TM.25 variant. Do not reread unrelated historical arcs or predecessor recipes. |
|4| P/project-plan.md Current direction through its Version History; Arc07 arc-plan.md Current executable plan through Practical delivery constraints | Required-section; current work/order, proportionate proof and integration ownership. |
|5| K/collaboration-framework/SKILL.md; K/project-management/guides/README.md; K/engineering-methods/guides/07-implementation-prompt-authoring.md; K/rust-guidelines/SKILL.md | Required-full; framework2.7.2/Rust2.0.0 and prompt/intake rules. No new guide traversal beyond these/named sections. |
|6| K/rust-guidelines/guides/03-error-handling.md EH-01;05-type-design.md TD-07;14-cli-tools/04-output-and-ux.md CLI-27 | Required-section, complete pattern/examples/rationale; typed failure, existing non_exhaustive policy and stream separation. |
|7| S/crates/oxurack/src/observation.rs | Required-full; all public enum definitions, terminal-error callers and current inline tests. |
|8| S/crates/oxurack/examples/rack_live/control.rs SessionView definition and complete impl; flush_watch; tests module imports and build_rack/patch_path/command/direct_sample_with_scope; watch_cursor_starts_now_and_off_releases_it; scope_and_save_leave_live_control_continuous_and_replay_matches_for_2000_samples | Required-section, entire named definitions/test bodies; actual integration and existing controls. Read called definitions if needed before editing them. |
|9| S/crates/oxurack/examples/patches/turing-machine-lfo.ron and turing-machine-midi.ron | Required-full; unchanged real fixtures and source values. S/crates/oxurack-core/src/observation.rs StagingFailure definition and S/crates/oxurack/src/persistence.rs Oxurack::parameter definition are required-section for the corresponding tests. |
|10| Other historical packets, core/graph/lifecycle implementations and future note/terminal designs | Reference-only; accepted contracts stand. No05/06 probe. |

Readback: identify the single terminal-state writer, show why later staging errors
must not change its cause, and map the three TM.25 setups and real gap diagnostic
checks below. State positive preservation: successful mutation/music remains usable
after observation exhaustion, exact cursor/gap semantics stay unchanged, accepted
producer/transition proofs remain at their recorded revision/date.

## Source-grounded changes and applied Rust guidance

CRC inspected both target files and compiled a failing test in a pinned archive;
no source worktree repair was made. Paths/line numbers below are at4e450c0.

| Guidance actually read/applied | Decision / implementation and proof |
| --- | --- |
|EH-01 MUST typed recoverable errors| Keep ObservationError and counter identity; Journal::mark_unavailable is terminal first-write state. No panic or mutation rollback. Inline existing Journal test uses actual publish then publish_staged. |
|TD-07 SHOULD; original prompt binding enum policy| Add non_exhaustive to the four existing public facade data enums. No variant/field/name change, generalized API cleanup or compile-fail framework. Native downstream feature builds and direct source inspection suffice. |
|CLI-27 MUST stdout data/stderr diagnostics| Keep exact watch gap on diagnostics; append current-state recovery commands without claiming to reconstruct lost events. Exercise actual flush_watch, preserving32-record fairness/1024 shutdown bounds. |
|Framework2.7.2 proportionate proof| Extend the existing real musical test, retain its complete trace/Scope comparators and negative control; no new test harness or inquiry. |

### 1. First terminal cause and four attributes — SO-03

`crates/oxurack/src/observation.rs:260::Journal::mark_unavailable` currently
unconditionally overwrites unavailable_counter. Sequence exhaustion followed by
publish_staged(...,Some(StagingFailure::CableId)) changes Sequence to CableId.
Fix the shared setter so *every* caller preserves the first cause. Recommended
shape below is an uncompiled local sketch; naming/mechanics may adapt:

```rust
pub(super) fn mark_unavailable(&mut self, counter: ObservationCounter) {
    self.unavailable_counter.get_or_insert(counter);
}
```

Add/adapt an inline test in the existing tests module. Use production publication:
Journal{next_sequence:u64::MAX,..Default::default()}, then publish one Reset at
LifetimeId(0),sample0; assert CounterExhausted{Sequence}. Then call publish_staged
with no prefix/records/emissions and Some(core StagingFailure::CableId). Assert
exact error remains Sequence. A direct subsequent mark_unavailable(StagePosition)
must also leave it unchanged. CRC's appended regression compiled and failed before
this fix; preserve red/green attribution honestly, without changing its oracle.
Retain existing first-staging-error mapping and foreign-cursor precedence tests.
A guard in publish_staged alone is insufficient: fix the shared state writer.

Add `#[non_exhaustive]` to exactly the existing public facade enums PatchOrigin
(line43), ObservationStart(115), ObservationCounter(148), TagMatch(199). Other
facade data enums already have it. In control.rs::SessionView::refresh and
SessionView::display_path, the existing external PatchOrigin matches at225/234
need a Some(_) arm once this attribute is added. Use an explicit `<unknown-origin>`
display fallback; keep File/InMemory/None rendering unchanged. No new public
variant/test controls or new policy for core StagingFailure. Native downstream
example builds check those matches. This completes the original enum requirement.

### 2. Gap recovery guidance through the real watcher — SO-04

`control.rs:822::flush_watch` prints the exact half-open gap and only watch off/on.
Keep both; add `status`, `cables`, and `label get <target> <kind>` as ways to inspect
current state, and make clear missing history is not reconstructible. Example
wording (uncompiled text sketch; clear equivalent wording is local discretion):

```text
watch gap=[FROM,TO); missing history cannot be reconstructed; inspect current state with status, cables, or label get <target> <kind>; use watch off then watch on to resume at now
```

Extend the existing watcher test or add one adjacent. Build the actual LFO fixture,
put a Now cursor in SessionView, save the next expected sequence from the real
initial journal, perform1025 accepted alternating Clock BPM writes without watch
flush, then call actual flush_watch. Assert exact gap[base,base+1), first retained
record base+1, exactly32 record lines, and the recovery commands above. Assert
sample time/running state unchanged by this observation; diagnostics only. Reuse
real facade writes/current helpers, not a fabricated ObservationPage/formatter.
No changes to retention, cursor reset/advancement, owner scheduling or shutdown.

### 3. Complete the prescribed musical variant — SO-05

The existing long test atcontrol.rs:2533 already compares live subject/control
and fresh saved/independently edited reference, with full nonempty MIDI/Scope and
an unchanged negative control. Keep that valuable test. It currently sets only
Clock90, LFO1 and Affine.25, leaving TM write_probability at fixture0.5 in all
three setups. This is missing assigned proof, not a reproduced TM engine defect.

Add the exact edit at sample200 in all three appropriate places:

```rust
// Representative additions, not a compiled patch; use existing imports/helpers.
// Subject's actual CLI command list:
"set tm_main write_probability 0.25",
// Direct live control:
control.set_parameter("tm_main", "write_probability", ParameterValue::Float(0.25))?;
// Independent original-Patch reference (not read from subject's saved file):
independent_patch.modules.iter_mut()
    .find(|m| m.instance_name == "tm_main").unwrap()
    .parameters.insert("write_probability".into(), ParameterValue::Float(0.25));
```

Use unwrap in the existing infallible test or equivalent idiomatic assertion,
not the sketch's ? in a unit-returning test. Assert subject/control getters equal
Float(.25) at sample200, the saved module parameter equals .25, and fresh replay/
independent getter values equal .25 before starting them. Preserve the existing
Clock90/LFO1/metadata/cable edits, 1000-sample continuation, save/Scope commands,
2000-sample fresh nonempty MIDI/Scope equality and untouched-control inequality.
No fixture/hash changes, new sampler, engine API, timing or hardware claim.

## Native validation and evidence retention

Run in S on the final source state; all commands must succeed except the separately
preserved known restricted-host attempt. A prior failure must stay in the record.

```bash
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

Restricted make test may reproduce RT146/4CoreMIDI/3ignored; unchanged host-access
retry is authorized and must pass (RT150/0/3). Preserve both. Existing block0.1.6
and no-default unused-mut warnings remain visible. Fresh finite MIDI2000 and
LFO10000 must retain13/70rows and full hashes from the current CRC review. No need
to repeat every unchanged long interactive CLI scenario: real flush_watch and the
corrected real musical test establish this delta, alongside mandatory gates.

SO-01/02 independent evidence stays accepted at4e450c0/2026-10-15. Explain retention
against the actual final diff; do not relabel old evidence as rerun. If the small
setter/attribute/diagnostic/test delta exposes a genuine impact to those contracts,
recheck that affected claim. SO-03–05 stay open, CC-proposed done pending CRC.

## Exact scope, stops and return

Only two existing source files may change:

- `crates/oxurack/src/observation.rs` — setter, four attributes, inline regression.
- `crates/oxurack/examples/rack_live/control.rs` — the two necessary external
  PatchOrigin fallback arms, gap text, real watcher test, existing musical test's
  TM.25 setup/assertions.

No other product change is necessary. All fixtures, core/lifecycle/persistence,
Scope/playback/graph/RT, Cargo/lock, docs and issued prompts are protected here.
Consequential design/scope mismatch or unavailable binding source returns to CRC
before dependent edits; do not broaden a repair into an investigation. A new
inquiry would need Duncan's usefulness/applicability/budget/stop agreement.

Planning writes only D/ledger.md, D/closing-report.md, D/slice-plan.md execution
notes and necessary named results under D/artifacts/. Preserve earlier reports/
receipts, all issued prompts, review/specimens and accepted statuses. Record actual
intake, readback, command exits/failures/retries, per-open-row proposed evidence,
self-review, inventory and bubble-up in these existing records; no new hierarchy.

Commit source and planning separately using explicit actual paths and
`git commit --only -- <named paths>`; stage new evidence paths individually.
Return prompt SHA256, source/planning commits and clean/dirty state/limitations.
No acceptance, slice advancement, main merge/push, MIDI endpoint or successor prompt.
