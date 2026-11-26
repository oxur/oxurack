# CC correction02 execution log — 2026-11-25

## Prospective intake before source edit

- Issuance: `cc-prompt-iteration02.md`, planning `c514626131d72b85a1ea5017ddfd7a8419d776ee`, SHA256 `e3b61aeaa029a220894fdea069b2be633e0a256e91c0282bd9b8a019a1047840`.
- Source starting ref: `321939db8dcab403a9ff65210b58d13393ec0f72`, branch `codex/arc07-terminal-completion`; only cfg(test) region of `trace.rs` is in scope.
- Intake/readback was appended to `slice-plan.md` before the source edit. It cites exact EOF/WouldBlock semantics, intended and sensitivity result strings, the failing original parallel denominator, prior positive correction01 proof, protected paths and bounds.
- Old parallel default run: exit101, 280 passed/1 failed/0 ignored,18 populations reached,4 downstream not run; no serial substitute or blind retry. Prior logs and metadata remain preserved.
- Initial read-only typo tried prompt filenames relative to W; corrected to exact packet path. No source changed during the failed read.

## Correction and preserved attempts

- Test-only code edit: one local exact-error predicate loops on the real ProcessTrace::service with a single fixed deadline and 1ms yield. It requires exact truncated-header EOF text before deadline, rejects all other errors, and reports missing EOF at deadline. The two-byte fixture uses250ms. Same predicate rejects a real still-open peer at10ms and rejects a dropped empty complete EOF containing trace IPC peer closed before shutdown. Existing malformed JSON and oversized controls/empty-row assertions remain.
- First focused host IPC run passed1 selected/110 filtered in rack-live. Raw: focused-trace-eof.log.
- cargo fmt --all -- --check initially returned a formatting diff in the added test only; preserved at pre-freeze-fmt-check.log. Applied rustfmt to the one allowlisted source file. Follow-up whole-workspace format check passed; pre-freeze-fmt-check02.log.
- Frozen source/harness manifest source-freeze-01.sha256: base321939d; trace hash 4cb68e8457eb141d6529784935b803d78705191d71870b5c1b0716bb2cdae595; unchanged PTY harness hash a00f15567e16d0607ce6a270546293519270b83a40a9be33fce9175cd853375c.
- Frozen focused rerun passed1 selected/110 filtered. Full default parallel all-targets passed313/0/0 across22 populations. Full no-default parallel all-targets passed311/0/0 across22 populations. Exact ordered population counts and commands are preserved in final-gate-populations.txt, complete raw logs in final-all-targets-*.log. No serial-only override was used.
- make lint passed its Clippy and format checks. Strict workspace Clippy with all features/all targets and -D warnings passed. Raw receipts: final-make-lint.log, final-clippy-strict.log.
- No-default full suite reported existing unused_mut in crates/oxurack/src/cables.rs:414; dependency block 0.1.6 emitted the existing future-compatibility notice. These are not altered or hidden.
- Source freeze remained exact through gates. retained-input-walk.txt shows the only change from321939d is the test-only trace.rs hunk (47 insertions/1 deletion); README, package/workspace manifests, lockfile, library, integration tests, completion/editor, PTY harness and protocol are unchanged. No production trace/process deadline or runtime file changed.
- The previous default-parallel failure and correction01 formatting/diagnostic failures remain at their historical hashes/paths; they were not overwritten, reinterpreted, or blindly retried. Old broad core/graph/runtime evidence stays source/date-qualified at2026-11-04 as previously recorded. F01–F04 actual PTY/Right-key proof remains at321/date, not represented as rerun here.

- Planning-commit attempt chronology: initial exact-path staging was denied by the filesystem sandbox creating .git/worktrees/planning/index.lock; no lock/index mutation occurred. The authorized host retry staged only the three named slice records and enumerated artifacts. Its optional git diff --cached --check reported the captured raw command logs' terminal blank lines and the preserved rustfmt diff's whitespace, plus a trailing space in the generated input-walk line. These are retained verbatim evidence, not normalized; the W source records themselves passed git diff --check before staging. The exact allowlisted staged path list was inspected before commit; the protected audit was never staged.
