# Arc16 assembled verification

CDC `/root/cdc_controller_config`, gpt-6.1-sol/high,2026-11-29. **All four children are independently accepted. Root's fresh local composition check passes below; main delivery and final arc disposition remain pending.** Accepted product source is `d88c124632ce0e4b93adee1f70c5671c346e36c7` on codex/terminal-tech-debt-cleanup. Shared maintenance corrections are5/5, not reset by slicing.

| Child | Accepted source | Signed evidence |
| --- | --- | --- |
| 01 ordinary CLI libraries |50c1546|[CDC verification](slice01-cli-test-libraries/cdc-verification.md)|
| 02 ordinary terminal libraries |0b4be59|[CDC verification](slice02-terminal-test-libraries/cdc-verification.md)|
| 03 minimal owned-process fixtures |3bae6e4|[CDC verification](slice03-owned-process-fixtures/cdc-verification.md)|
| 04 application/parity/removal |d88c124|[CDC verification](slice04-application-migration-closeout/cdc-verification.md)|

Current independent d88 evidence is1370/0/4 across45 workspace/all-target/doc blocks and405/0/1 across22 graph-off blocks, including168 bin units and58/0/1 actual app cases in both modes. Fresh make-build/copy, true-Null empty, preload and same-LFO10000 legacy/current stdout/CSV comparisons pass. Source-qualified8b no-app library, strict docs, release and selected-signal evidence remains applicable to unchanged product source. See the child review for precise inputs, hashes, failures, retention and limitations.

All nine original RTA/RUST findings are independently DONE through03; TD01–07 are DONE through04. TD08/presentation remains deferred. No Scope WIP, renderer feature, external transport, native endpoint or physical witness is included. The termlens risk disposition remains dev-only and nonblocking; CI timeouts are containment, not a claim that library waits bound spawn.

## Issued root composition and delivery handoff

Root receives explicit X/W/index release after the child closeout commit. Install the exact independently reviewed proposal SHA `de969bb563176f7d33db23fad2a4c4a51c3bd65695cda8842cf0e33430d55d35` as `.github/workflows/ci.yml` (matching the existing badge), run actionlint and commit only that file. Record actual installed hash/ref and independently check assembled Make/copied-binary empty/preload/finite/CSV behavior here, retaining the full child matrix instead of repeating the specialized campaign. Main integration/push/meaningful hosted CI remains the already-authorized root endpoint; no publication/tags. Arc A16-04 cannot close from child acceptance alone.

X's original873-byte README whitespace line remains unstaged; unknown cache and forbidden audit are not inputs or cleanup targets. Preserve all refs and parked41ec357. Scope remains paused after delivery. CDC resumes only the serial final arc disposition/retrospective/bubble-up after root's committed composition evidence; no successor feature work is authorized.

## Root independent composition — PASS; main delivery pending

Signed `/root` (Sofie), 2026-11-29. I independently executed the assembled application after reviewing CDC's four child dispositions and the changed source, complete coverage map, Make/API boundaries and CI proposal. I did not implement CC's product/test refactor or assemble CDC's child acceptance. This entry proves local composition; it does not yet claim main integration or hosted CI success.

Source is `ef727105865b6d13243621a17811ef07546b4466`, whose parent is exactly accepted `d88c124`. Its only added path is `.github/workflows/ci.yml`, 100 lines. Installed SHA256 is `de969bb563176f7d33db23fad2a4c4a51c3bd65695cda8842cf0e33430d55d35`, byte-identical to the independently reviewed proposal; actionlint and staged whitespace check both exit 0. CDC independently verified that Git-object identity and one-file delta. The path matches the existing README workflow badge. There are no release, registry publication, deployment or tag actions.

Fresh root HOST receipts are retained in `/tmp/oxurack-arc16-root.g1Kml7`. Each application command used the copied `./bin/oxurack`, private XDG config/data/cache paths there, and removed exactly `OXURACK_RACK_LIVE_TEST_SET_AT_SAMPLE`, `OXURACK_RACK_LIVE_TEST_CC_AT_SAMPLE` and `OXURACK_RACK_LIVE_TEST_POST_REAP_MS`. No output selector or native endpoint was used. No signal/intervention was used in these runs.

| Root check | Actual result |
| --- | --- |
| `make build`, immediately followed by `cmp target/debug/oxurack bin/oxurack` | Both exit 0; `make-build.log` retained |
| `git check-ignore bin/oxurack` | Exit 0, prints `bin/oxurack` |
| `./bin/oxurack < /dev/null` | Natural exit 0; `empty.stdout` is empty; stderr retained |
| `./bin/oxurack --patch crates/oxurack/resources/patches/turing-machine-lfo.ron`, stdin `status\nquit\n` | Natural exit 0, empty stdout; complete status identifies that loaded patch, sample 0, running=false; `preload.*` retained |
| `./bin/oxurack run --patch crates/oxurack/resources/patches/turing-machine-midi.ron --samples 0` | Exit 0, empty stdout; `zero.*` retained |
| Four-port LFO10000 invocation below | Exit 0; full stdout and CSV `cmp` each exit 0 against the separately committed CC selected-signal run |

The last invocation was `./bin/oxurack run --patch crates/oxurack/resources/patches/turing-machine-lfo.ron --samples 10000 --scope-csv /tmp/oxurack-arc16-root.g1Kml7/selected.csv --scope-port clock_main.pulse --scope-port lfo_main.bipolar_out --scope-port tm_main.change_modulation --scope-port tm_main.note --scope-capacity 100000`, with stdout/stderr captured as `selected.stdout`/`selected.stderr`. Actual output is 78 MIDI rows / 1086 bytes, SHA256 `0e140b2f6b9fe92fdb798326339e834445fc617d5aab83ad7d8bc3a4562cc6d8`; CSV is 40,079 lines including the header, SHA256 `c4c8440df6084855267bee04b63afdbd1d19a3fc7c229be2437cd1d61f147264`. Stderr reports `Scope capacity=100000 retained=40078 overwritten=0`. Both complete files match [the accepted selected-signal captures](slice04-application-migration-closeout/artifacts/cc-initial/lfo10000-selected.argv.txt); the MIDI stdout also matches the independently accepted legacy comparison. That comparison's MIDI-only 79-line CSV is a separate input configuration, not the selected-signal CSV above. Existing committed identical payloads are reused rather than copied into another archive.

Read-only final-source Git checks confirm exactly the eight named Python deletions and no tracked `.py` files. The examples tree contains only the four existing Rust demonstrations. Parked Scope sizing `41ec357` is not an ancestor (the ancestry command's exit 1 is the expected negative result). The source index is clean after the one-file CI commit; the sole tracked worktree delta remains the original one-line README whitespace change, SHA256 `90c574f581f4eb688820499c815eee7e3f070f8ce085a5f54bebabc8dd66d9bb` including its newline. Unknown cache and forbidden audit contents were not read, staged or cleaned.

The exact expected payloads reused for the root comparisons are [MIDI stdout](slice04-application-migration-closeout/artifacts/cc-initial/lfo10000-selected.stdout.bin) and [selected-signal CSV](slice04-application-migration-closeout/artifacts/cc-initial/lfo10000-selected.csv).

The slices compose: established ordinary CLI/UI libraries, checked specialized ownership, private umbrella application, generated binary copy, actual empty/preload/finite operation and selected signal/MIDI capture all work together on this source. I retain CDC's current full workspace/feature proof and the explicit unchanged-product release/doc/library/legacy qualifications above; I did not repeat every specialized test or historical investigation. There is no claim of final terminal cells, viewport sizing, hardware playback or new Scope acceptance. Main merge/push/hosted CI and CDC's final arc disposition are still required before this task is complete.

## Main integration — pushed; hosted CI blocked after the permitted retry

Root fast-forwarded the clean main checkout from `bcb56c5` to exact accepted `ef727105865b6d13243621a17811ef07546b4466`. A separate fresh main-checkout `make build`, immediate copied-binary byte comparison, natural true-Null empty exit and four-port LFO10000 run all exit 0; complete main stdout and CSV match the fresh root-worktree outputs above. Those distinct `main-*` receipts are retained in the same root receipt directory. Main's tracked worktree remains clean. `git push origin main:main` exits 0 and `git ls-remote` independently confirms that exact SHA. No other remote, tag or publication action was performed.

Hosted [run 46279613074](https://github.com/oxur/oxurack/actions/runs/46279613074), attempt 1, failed its workspace step: the unchanged `oxurack-rt::timing::tests::test_precision_sleep_accuracy` requests 10 ms, accepts 8–30 ms, and observed 82 ms. That target reports 151 passed / 1 failed / 3 existing ignored; the application target had already passed 58 / 0 / 1, its bin units 168 / 0, and facade units 78 / 0. Later workflow gates were skipped, so they are not claimed as hosted passes. `timing.rs` has no original-main-to-delivery delta. The log establishes the upper-bound failure, not its cause or a migration defect.

The [complete failed-step log](artifacts/ci-46279613074-attempt01.log) and [original attempt identity](artifacts/ci-46279613074-attempt01.json) preserve this significant failure durably rather than relying on hosted log retention. CDC independently reviewed the failure, unchanged source and scheduling-sensitive assertion, and approved exactly one unchanged full failed-job rerun. The rerun request completed successfully; GitHub confirms attempt 2, in progress, on the same SHA. No source, tolerance, ignore list, test ordering, push or correction allowance changed. Retry outcome is pending; a recurrence requires surfacing the timing-policy blocker rather than further retries or silently weakening the gate. Even a passing retry must retain this exposed timing-gate risk.

### Subsequent terminal observation and disposition

Attempt 2 also failed: the same sole accuracy assertion observed 40 ms, again with RT 151 passed / 1 failed / 3 ignored. Its [complete failed-step log](artifacts/ci-46279613074-attempt02.log) and [attempt identity](artifacts/ci-46279613074-attempt02.json) retain the distinct observation. No third retry was launched. All application integration cases passed on both attempts; later hosted gates remain skipped, not passed. The records above describe the earlier in-progress state and are not retroactively relabelled as successful.

CDC independently reviewed both failures and the unchanged source. The logs do not establish a scheduling/calibration cause or a migration defect. Neither the arc criteria nor PM05 literally demands green hosted CI; nevertheless, repeated failure of the required workspace command and skipped later gates are an unresolved delivery finding. Source, four child acceptances and local composition remain accepted; formal arc/task closure is on HOLD for an explicit validation-policy decision. Scope remains paused.

### Concrete proposed disposition — NOT authorized or implemented

Recommend classifying the two same-file wall-clock upper-bound measurements as opt-in controlled-host performance tests: `test_precision_sleep_accuracy` (10 ms request, unchanged 8–30 ms assertion) and `test_precision_sleep_past_target_returns_immediately` (unchanged <1 ms assertion). The latter passed both hosted attempts; it is included because it has the same upper-bound scheduling assumption, not because another failure was observed. Keep `test_precision_sleep_no_undershoot`, monotonic-clock and all ordinary correctness tests active. Existing RT jitter/drift/priority measurements already use explicit opt-in Rust test selection.

The proposed test-only change is a documented `#[ignore = "controlled-host timing measurement; run timing::tests with --ignored"]` on those two tests, with their bodies and bounds preserved. Add the ordinary Rust command `cargo test --locked -p oxurack-rt --lib timing::tests:: -- --ignored --nocapture` to their source documentation; verify it selects and executes exactly the two measurements. No new dependency, clock abstraction, benchmark harness, runtime sleep change, inflated tolerance or serial CI workaround is proposed. Default workspace counts would explicitly change from 1,370 passed / 4 ignored to 1,368 passed / 6 ignored; this policy change must not be hidden as unchanged coverage.

Operator approval must supply one bounded test-only follow-up beyond the exhausted5/5 allowance, independent selected-CDC review, and authority to integrate/push the reviewed change and run a fresh full hosted workflow. It does not reset the completed refactor's budget or reopen its source/API decisions. No such follow-up or policy change has started. Until that decision, keep the accepted main source and the red CI outcome visible.

### CDC record reconciliation —2026-11-29

CDC independently confirms root's local composition and exact CI installation; A16-04 is DONE and the separate unresolved CI01 row is OPEN. This does not claim formal arc closure or green hosted validation. Both actual upper-bound bodies are source-verified: the accuracy test accepts8–30ms; the past-target test accepts<1ms and passed both hosted attempts. The no-undershoot lower-bound check remains distinct.

The proposed count change is arithmetic, not a run: exactly two currently active tests would change the all-feature workspace total1370passed/4ignored to1368passed/6ignored, and RT152/3 to150/5, assuming every other result unchanged. The umbrella-only graph-off405/1 population would not change. The proposed `timing::tests:: -- --ignored --nocapture` command would select those two measurements after the proposed attributes are added; no such command or source change was executed in this record-only review. Formal closure remains held pending the Operator's disposition, with the original5/5 budget intact.

### Subsequent Operator approval —2026-11-29

Duncan explicitly approved: “Make both timing probes opt-in controlled-host tests, preserving their assertions and functional tests. Continue the bounded follow-up in Autonomous Mode through review, push, and CI. Keep Scope paused”. This supersedes the pre-approval HOLD only for the single [Slice04 iteration02](slice04-application-migration-closeout/cc-prompt-iteration02.md) assignment. Original shared5/5 remains exhausted, without reset. Same selected CDC/CC and serial ownership continue; no production algorithm, bound, functional test, dependency, harness or Scope change is authorized. CI01 remains OPEN pending actual proof and fresh hosted delivery. The older proposal and count arithmetic above remain historical, not executed evidence.

### Approved timing follow-up — local independent acceptance

Signed CDC `/root/cdc_controller_config`,2026-11-29. Accepted source `2ccb81ebd650da7d30dec938ec2c5ada65a2f718`, parent ef727105; CC report/raw evidence W65ef703. I read the complete one-file diff:12 added lines, comprising10 module-doc lines and exactly two reasoned ignore attributes. No existing body, bound, production statement, dependency, workflow or functional-test line changed. Root independently reviewed that same immutable diff. The original5/5 is unchanged; the single additional follow-up has explicit Operator authority, not a silent reset.

Independent HOST reproduction passes: all-feature RT library150/0/5 with active no-undershoot/monotonic/elapsed checks, exact documented ignored-only selector2/0 with153filtered, strict package all-target Clippy, warning-free package docs and workspace fmt. Both original timing assertions actually execute and pass locally; this does not establish a shared-runner or hardware latency guarantee. Raw logs/status are [iteration02 independent evidence](slice04-application-migration-closeout/artifacts/cdc-iteration02/). No broad Scope/UI/legacy campaign was repeated for this test-selection/documentation-only delta.

X index is clean, protected README hashes remain ecca19bd…4291f/90c574f…d9bb, and no unknown cache/audit was inspected or cleaned. Source is accepted for the already-authorized root integration/push/fresh complete workflow. CI01 remains OPEN until that delivery is observed; full workspace1368/6 is still a prediction, not a local full-workspace result. The earlier two failed attempts remain visible. CDC releases X/W/index after the exact acceptance commit; root owns the remaining delivery, with formal arc close after its terminal result. Scope remains paused.
