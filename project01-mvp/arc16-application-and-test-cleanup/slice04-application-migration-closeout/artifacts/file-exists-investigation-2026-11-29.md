# Bounded FileExists inquiry — 2026-11-29

Operator approved a 30-minute investigation after the terminal-test cleanup retrospective. Started 2026-11-30 00:35:43 UTC (Nov29 CST); stop no later than 01:05:43 UTC. Source is `5590507cd0b9cfc83086e1b217b6baf21143fa22`; planning intake `aa2039aa2d21d405253515a4129f8f2d8e49cbd1`. Root owns execution/records; the existing CDC independently reviews source/evidence read-only. Product implementation, Scope, main, push and CI remain held.

## Question and method

Identify the filesystem operation behind the two retained `File exists` startup outcomes, distinguishing established observations from historical causal inference. Read the original CC graph-off history failure and CDC default maximum-line failure, follow the startup paths, and inspect only named relevant IPC paths. Do not remove or alter historical temporary directories.

Provisional mechanism: both IPC allocators name directories under `/tmp` using PID and a process-local counter starting at one. A leftover path can collide after PID reuse. Trace allocation propagates the bare OS error before editor/history setup; the editor allocator wraps its stage.

Before executing, define two existing-binary startup conditions: ordinary empty stdin, and deliberately pre-created trace directory for the exact PID preserved through shell `exec`. Use fresh isolated HOME/XDG paths, no endpoint, same binary hash and empty stdin. Record status, stdout/stderr, exact owned collision path and sentinel preservation. No source modification, new harness, dependency, broad suite or repeated search for green. This establishes the mechanism, not the origin of historical leftovers or the unrecorded PID in the maximum-line failure. Stop on unexpected results and reassess from captured evidence.

Known binary SHA-256: `6fd6668187d0a0fcfefa760ae555ce7a19d3f140e4d0817ac61644c20612c3b9`. Protected README remains `ecca19bd32760b79d208236e7738fe4a2b9c1fe49056ae5b6e0dbaa967b4291f`. Unknown bytecode and the forbidden original audit directory are excluded from reading, traversal and cleanup.

## Findings

1. **Confirmed startup defect:** `src/app/live/trace.rs:812–825` creates `/tmp/oxurack-trace-{PID}-{process-local-counter}` once; the counter starts at one. Its raw directory-creation error passes through `ProcessTrace::spawn` and `live/mod.rs:515` before editor/history startup. The application therefore fails when a previous process lifetime left its first trace-directory name behind and that PID is reused. `supervisor.rs:1293–1308` has the same naming weakness for editor IPC, with a stage-qualified error.
2. **Controlled actual-binary evidence:** a fresh isolated empty-stdin startup exited zero. A shell then exclusively created `/tmp/oxurack-trace-71087-1`, wrote a sentinel, and `exec` replaced itself with the same application binary while preserving PID71087. This invocation exited one, with zero stdout bytes and the exact stderr `oxurack: File exists (os error 17)\n`. The sentinel remained unchanged. Only this inquiry-created collision path was removed after verification. No product code was changed. [Captured outcomes](file-exists-investigation-2026-11-29.log); original probe files remain at `/tmp/oxurack-fileexists-inquiry.K5fQgf`.
3. **History incident strongly supported:** the retained CC `artifacts/cc-iteration05/graph-off-make.stdout:317–325` identifies history-open product PID64029 (the fixed shell wrapper uses exec). Exact `/tmp/oxurack-trace-64029-1` and `/tmp/oxurack-ui-64029-1`, including their t/d/c socket entries, are present, owned by uid501, with birth/mtime Nov28 21:12:00, predating the Nov29 failed launch. The observed bare trace error matches the source path and controlled result. No syscall trace from that historical launch exists, and the prior entries' originating process/termination are unknown. Neither historical directory was altered or deleted.
4. **Maximum-line incident remains qualified:** CDC's retained `artifacts/cdc-iteration05/default-app.stdout:324–329` has the same product-prefixed OS error, but no application PID or colliding path. Source and the probe support the mechanism as an explanation; they do not prove that particular historical cause. No retry of either failed case or suite was used to declare it resolved.
5. **Application allocation is the confirmed issue:** the controlled reproduction uses the existing compiled application with true-Null (`/dev/null`) stdin, without termlens or an interactive editor. The history harness reports the application's failure correctly. This can prevent a user's REPL from starting; there is no measured incidence rate or MIDI timing conclusion.
6. **Four specialized test setup blocks repeat the naming pattern:** `tests/app_cli.rs:5027,5411,5878,6239`. They create private editor-worker socket directories using test PID plus process-local counter, followed by the existing `OwnedIpcDir` owner. They are analogous maintenance sites, not established sources of these two failures.

## Concrete repair proposal — not implemented

Use the established `tempfile` directory allocator for the two application allocators. Version3.27.0 is already in Cargo.lock through test dependencies; make it an explicit optional Unix/application dependency and wire it into `app`, without enabling it for ordinary library consumers. Review the actual resulting lock/feature change; existing transitive presence is not a no-change guarantee.

```rust
use std::os::unix::fs::PermissionsExt;

let directory = tempfile::Builder::new()
    .prefix("oxurack-trace-") // editor role uses oxurack-ui-
    .permissions(std::fs::Permissions::from_mode(0o700))
    .tempdir_in("/tmp")?;
// Validate the existing Unix-socket path bound while TempDir still owns cleanup.
let path = directory.keep(); // existing PathBuf owner now controls cleanup
```

Use stock random naming and collision retries; remove the two obsolete PID/counter allocators. Explicit0700 is required: tempfile directory permissions default to0777 before umask. Retain short `/tmp` roots for Unix socket limits. Keep existing actual-reap-before-removal and owned-path-only cleanup; do not add a TempDir field, new supervisor, retry loop, PID scavenger, stale-directory deletion or protocol. Add concise operation/path context to allocation failures, preserving real errors.

The four specialized test setup blocks can use the same established Builder followed immediately by their existing `OwnedIpcDir` owner. This proposal does not justify another generic fixture layer or a cleanup redesign.

API/implementation checked against the installed locked crate: `tempfile-3.27.0/src/lib.rs` (Builder permissions and tempdir_in), `src/dir/imp/unix.rs` (exclusive directory creation), `src/util.rs` (collision retries), and `src/dir/mod.rs:418–421` (keep transfers cleanup ownership). [Versioned API](https://docs.rs/tempfile/3.27.0/tempfile/struct.Builder.html).

Verification after separate implementation approval: retain the existing private-directory uniqueness/permissions/path-length checks; add or adapt Rust regression coverage using the existing test infrastructure for startup in the presence of legacy entries and sentinel preservation; repeat this controlled same-PID reproduction against the repaired real binary; execute the two affected test cases and default/graph-off application matrices plus relevant quality/dependency gates once, preserving failures. Require independent changed-source/evidence review before delivery. No assertion weakening or pressure/timing-policy change is proposed.

## Review, limits and stop

Existing selected CDC `/root/cdc_controller_config` (gpt-6.1-sol/high) independently reviewed relevant source and the original/raw probe files read-only, endorsing the mechanism and minimal proposal; CDC did not execute the application or change any files. This is a reviewed investigation, not implementation acceptance, a full green validation result, or proof of all original CI causes. Source remains5590507; main/origin remains ebc0f3f. Scope stays paused.

Retrospective: an exact retained PID, existing OS metadata and two short existing-binary probes were enough to localize a real startup defect. No repeated broad campaign or new test support was needed. Stop early once the concrete decision is supported; await approval of the bounded repair. End time is recorded in the canonical verification entry.
