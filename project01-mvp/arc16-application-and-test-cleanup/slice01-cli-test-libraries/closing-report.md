# Slice01 candidate closing report — CC

Current CDC disposition: **accepted at50c1546**, with the explicit scoped Clippy carry and evidence qualifications in [independent verification](cdc-verification.md). The original CC proposal below is retained. [Retrospective](cdc-retrospective.md) complete. All six rows independently disposed; source remains a local candidate, not main-integrated. This delivers Arc16's ordinary-CLI replacement; specialized support and final broad quality remain03/04. No other silent drop or Scope change. Supporting evidence inventory: original `artifacts/cc-initial/` records and new raw `artifacts/cdc-initial/` gate logs; first-class plans/prompts/close documents are separate.

Status: proposed-do, awaiting independent CDC review. This is the initial Slice01 assignment only; Slice02 has not started. Shared maintenance correction allowance remains 0/5.

## Delivered

- Added pinned dev dependencies assert_cmd 2.2.2, assert_fs 1.1.4 and predicates 3.1.4, with the necessary lock entries. Normal dependency edges do not contain any of the three test libraries.
- Wired one private app_cli::cli module into the existing app_cli integration target. Moved the seven assigned ordinary CLI/config/finite cases into it, kept the exact seeded MIDI and CSV outputs, and added compiled-binary missing/malformed patch rejection cases.
- Replaced only the now-dead original SEEDED_MIDI constant and scope_panel_for_status helper. Specialized run/run_with_env, Output, custom TempDir, capture and PTY/process consumers remain in app_cli.rs for later slices; RTA-04 is partial here as designed.
- Source paths changed: Cargo.lock, crates/oxurack/Cargo.toml, crates/oxurack/tests/app_cli.rs and new crates/oxurack/tests/app_cli/cli.rs. The README's opening digest remains fd88f54936291d050b1f224ec995cb198130204204137f26ce36d7a5944ccf79. Unknown cache content was not inspected or changed. The forbidden original audit was not accessed.

## Validation

See execution-notes.md for complete intake/readback, commands, artifacts and failure history. Raw command outputs are under artifacts/cc-initial/.

- cargo fmt --all -- --check — passed.
- App CLI family, app feature graph on — 8 passed, 47 filtered.
- App CLI family, app feature graph off — 8 passed, 47 filtered.
- App binary tests — 168 passed.
- No-default-feature library check — passed.
- Normal-edge cargo tree — passed; test dependencies absent from the normal graph.
- Filtered seeded MIDI test with OXURACK_TEST_KEEP_FILES=1 — 1 passed, 54 filtered. Retained fixture: /var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/.tmpYGf5iq. This mode is intentionally persistent; close does not delete it.
- Strict all-target Clippy — failed with 30 distinct findings in retained app_cli support/product regions, with no finding in the new cli.rs. CDC directed that these findings carry to Slice03/04; the final Arc16 strict gate remains owed. The full failure and exact file/rule population are preserved in clippy-all.log and execution-notes.md. CL05 remains open.

The first full app_cli family attempt also failed one assertion because missing-patch runtime stderr does not include the input path. The assertion now checks the actual useful patch error message. The failure is preserved; both final feature-graph runs pass. An earlier formatter attempt caught an accidental duplicate dependency block, which was removed before final checks; its failure is also preserved.

## Evidence and disposition

Rows CL01–CL04 are CC proposed-done, supported by the source diff, nonzero test populations, persistence run, dependency-edge inspection and protected hash/status checks. CL05 remains open as above. CL06 remains open until CDC reviews this exact committed candidate, reproduces applicable evidence, and disposes each row. This report does not claim independent acceptance.

Source commit: 50c1546bbafa68cf386e1e593f3b6e17d7902176 on codex/terminal-tech-debt-cleanup, parent fe5916157e582b4d22ef1063ffe78a8ba3c83608. The source status is clean except the protected README modification and unknown untracked cache; README's digest matches its opening value. The planning/evidence records are committed on W; the exact W branch tip and status are included in the handoff. Independent CDC review is pending.
