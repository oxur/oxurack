> **Local documentation-gap report for a separate conversation; not filed upstream.**
> Title: **Rust testing guide: route interactive and supervised CLI integration tests explicitly**
> Labels: `documentation`, `testing`. Reviewed 2026-11-28 CST against the installed
> `rust-guidelines` 2.0.0. Testing chapter SHA-256:
> `71ac2f567b2f08a54d6bc2c8b97d9c3506702570d8e730ff66181b6c5c5a3e02`.
> Skill entrypoint SHA-256:
> `41aff6f5bc33e219045383316e7b375750d536da44124090c2422ae284da1fdb`.

---

The CLI testing chapter gives a useful starting point for ordinary commands, but it needs an explicit route for interactive applications that supervise child processes and produce continuing output. A short advanced section with links to the existing ownership and concurrency rules would help authors choose an appropriate test boundary before building custom infrastructure.

### Verified documentation boundary

- [SKILL.md:132](</Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/SKILL.md:132>) routes CLI testing to the five CLI-34–38 patterns.
- [06-testing.md:7](</Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/guides/14-cli-tools/06-testing.md:7>) recommends `assert_cmd`; the chapter also covers argument tests, errors, snapshots and temporary files.
- [06-testing.md:553](</Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/guides/14-cli-tools/06-testing.md:553>) links to CLI error rules, but provides no route for process-tree lifetime, bounded stream I/O, PTYs or parallel resource isolation. A full read and targeted search of the 564-line chapter confirmed those omissions.
- Relevant general guidance already exists: API-19 in [02-api-design.md:565](</Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/rust-guidelines/guides/02-api-design.md:565>) covers nonpanicking/nonblocking destructors; CA-01 covers joining threads; PS-21 covers test placement. The gap is applying and routing these rules to integration-test resources, rather than a complete absence of ownership/testing guidance.

### Why the missing route matters

A test can put a deadline around a loop while blocking indefinitely inside a pipe write, process wait or reader join. A child can survive an assertion failure, a truncated capture can satisfy a substring assertion, or a forced cleanup can be mistaken for the product exiting correctly. Fixed sleeps and serial-only successes can also conceal poor observation/isolation under Cargo's normal parallel execution.

These were concrete failure classes encountered while replacing Oxurack's eight Python harnesses with Rust. They motivate this report; they do **not** establish that missing documentation caused our implementation mistakes.

### Suggested bounded addition

1. Keep `assert_cmd`/`assert_fs` as the ordinary CLI default. Explain the threshold for extending them with a small PTY/process fixture, and require a concrete reason for custom helpers instead of defaulting to a general harness.
2. Show Cargo-provided binary discovery, per-test directories and command-local environment/configuration. Link the Rust Book's parallel-test isolation guidance; distinguish public CLI tests, library integration tests and private worker-component tests.
3. Add a lifecycle checklist: own children immediately after spawn; drain relevant streams; use monotonic deadlines that cover actual I/O; distinguish natural exit/code, signal, timeout, cap and capture error; reap owned children; make panic-time cleanup best effort and nonpanicking.
4. For interactive tests, describe observing complete fresh replies after the stimulus, separating active-session pumping from post-exit draining, and preserving required input/output read fences. Route PTY/session/process-group details to platform-specific guidance rather than implementing a terminal emulator in this chapter.
5. For large/dynamic output, recommend bounded semantic/schema assertions and limited evidence retention. Explain when stable wire/CSV bytes warrant exact comparison and when human text should use predicates/snapshots. Make normal parallel execution, filtered tests, feature gates and doctests explicit in the validation checklist.

One ordinary subprocess example plus a compact advanced decision/checklist section would be sufficient; a reusable supervisor implementation is not requested.

### Primary references for the addition

- [Cargo's integration-test target reference](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests) documents `CARGO_BIN_EXE_<name>` for locating the tested binary.
- [Rust Book: running tests](https://doc.rust-lang.org/book/ch11-02-running-tests.html) explains default parallelism and shared-state hazards.
- [std::process::Child](https://doc.rust-lang.org/std/process/struct.Child.html) documents that dropping the handle does not stop/reap the child.
- [std::thread::JoinHandle](https://doc.rust-lang.org/std/thread/struct.JoinHandle.html) documents detachment on drop and the blocking/completion semantics of joining.

### Separate responsibility on the Oxurack side

Our initial assignment only generically required relevant Rust guidance and prescribed `std::process` plus existing `nix`, with additional test crates requiring a stated need. Neither contributor could substantiate the exact testing-chapter read before this work; both completed and recorded prospective reads after the operator asked. The chapter's existing `assert_cmd` recommendation should have been considered and any departure justified before the custom harness grew. Those are briefing/design failures to address in our audit, not omissions to attribute to this guide.

No installed skill or application source was changed for this report. The wider Rust guide collection was searched for routing and relevant existing rules; this is not an exhaustive audit of every example in that collection.
