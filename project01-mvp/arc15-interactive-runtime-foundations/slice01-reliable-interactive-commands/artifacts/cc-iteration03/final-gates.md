# Correction03 final affected gates — 2026-11-03 local

All commands ran from source X after the final product edits. The final
normal-default binary rebuild followed no-default example compilation and
supplies the binary identity used by the final canonical runtime receipt.

| Gate | Exact command | Exit / population |
| --- | --- | --- |
| Default all targets | `cargo test --locked -p oxurack --all-targets` | 0; 22 test binaries `[73,3,5,6,14,4,12,11,2,5,12,2,5,6,1,9,0,74,2,0,4,26]`, 276 passed, 0 failed |
| No-default all targets | `cargo test --locked -p oxurack --no-default-features --all-targets` | 0; 22 binaries `[71,3,5,6,14,4,12,11,2,5,12,2,5,6,1,9,0,74,2,0,4,26]`, 274 passed, 0 failed |
| Doctests | `cargo test --locked -p oxurack --doc` | 0; 1 executable +3 compile-fail passed |
| Focused live example | `cargo test --locked -p oxurack --example rack-live` | 0; 74 passed, 0 failed |
| No-default live example build | `cargo build --locked -p oxurack --no-default-features --example rack-live` | 0 |
| MIDI example build | `cargo build --locked -p oxurack --example turing-machine-midi` | 0 |
| Repository lint | `make lint` | 0; Clippy and formatting checks passed |
| Strict Clippy | `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings` | 0 |
| Strict docs | `RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps` | 0 |
| Format | `cargo fmt --all -- --check` | 0 |
| Python syntax | `python3 -m py_compile crates/oxurack/examples/rack_live/pty_regression.py` | 0; generated `__pycache__` removed |
| Diff whitespace | `git diff --check` | 0 |
| Final default binary | `cargo build --locked -p oxurack --example rack-live` | 0; SHA256 `79754c06187993a798133aa39060b280660f6b33f75fa90f17e5f8eb279616b6` |
| Final supported runtime | `python3 crates/oxurack/examples/rack_live/pty_regression.py` | 0 on authorized actual host; complete case receipt in `final-runtime.md` |

The default all-targets gate was first displayed clipped by the tool. To recover
the entire population without treating the clip as complete, the same
prescribed gate was run again into
`/tmp/oxurack-slice01-c03-default-gate.log`; it exited0 and contains the22
population summaries above. Log SHA256:
`e1ea29bde2ab4d21d51da45263d44dc82b6e3c914bad06ff0baa9bad2a5889f4`.
The no-default all-targets gate was also redirected to
`/tmp/oxurack-slice01-c03-no-default-gate.log` after its first display clipped;
it exited0 with the22 population summaries in the table, SHA256
`6f815d36d2fa997778254018d96b11942a50b5585de1cfb07910ac77e5393154`.

The no-default test retains its existing `crates/oxurack/src/cables.rs:414`
`unused_mut` warning. Rust commands retain the upstream `block v0.1.6`
future-incompatibility notice. Neither was suppressed or edited. No full
workspace `make test`, native endpoint, unchanged broad host cycle, manifest,
lockfile, or dependency change was used.

Independent library/RT retention is exactly as directed, not fresh: at the
original9f/date, core479, graph69, workspace1129/0/3 and restricted RT146/4/3
remain attributed to `artifacts/cdc-9f91203/`. This correction did not edit
libraries, real-time code, modules, manifest/lock, feature configuration, or
fixtures. No Windows target was installed or cross-build claimed.

The restricted first canonical runtime attempt failed before pipe case1 at the
Unix data-socket bind with EPERM. Actual-host retries were performed under the
previously authorized local-host capability. An unchanged-host attempt then
failed at test-harness `os.setsid()` before hosted rack launch; after the private
fork fixture correction, two harness-oracle failures were repaired and
preserved in `final-runtime.md`. The final supported default run used no
external drain/kill. The opt-in self-session-leader boundary was not repeated.

Pre-commit tracked source diff identity (binary `git diff --binary` SHA256):
`e9f2c50c116c9960376951fb663f2b321f3ba7e85551b061ac26ddc5d181926b`.
Exact five changed source-file SHA256 values at this point:

| X path | SHA256 |
| --- | --- |
| `README.md` | `e49bf67504171d2831eee6f8620645bb777fe8ce6d2cd2bfb331edab49ccd26c` |
| `crates/oxurack/examples/rack-live.rs` | `849bd12ddfb5d400f71ad45089babaaa89dddd9f1d812a98d7d81adb7bd90ed7` |
| `crates/oxurack/examples/rack_live/control.rs` | `4eb8bc326d53573d845526e852c6959aeb2038953cee6776260923bec45d44e9` |
| `crates/oxurack/examples/rack_live/editor.rs` | `dcc5db88c6800b8bc33a5b43402a1cdb68977cd4daa81003680ec1c6ff9a1fb1` |
| `crates/oxurack/examples/rack_live/pty_regression.py` | `4d0419d8ea80888878dfc9a498249645d4caea0667704ec985a3e6595412ee1e` |
