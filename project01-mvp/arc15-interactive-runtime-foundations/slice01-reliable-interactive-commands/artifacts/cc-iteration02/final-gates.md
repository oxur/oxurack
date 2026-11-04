# Correction02 final gate receipts — 2026-11-03

Source X branch `codex/arc15-interactive-runtime-foundations`, baseline HEAD
`9f91203134eaa570761e39ce53c942fc2f19869f`; all commands below ran after the
last implementation edit. Default/no-default native suites were rerun after
the final strict-clippy borrow-shape repair.

| Command | Result |
| --- | --- |
| `cargo test --locked -p oxurack --all-targets` | exit 0; library 73, all integration/example populations pass, rack-live 74, rack-session 2, save-live-patch 4, turing-machine-midi 26 |
| `cargo test --locked -p oxurack --no-default-features --all-targets` | exit 0; library 71, all integration/example populations pass, rack-live 74, rack-session 2, save-live-patch 4, turing-machine-midi 26; existing `cables.rs:414 unused_mut` remains visible |
| `cargo test --locked -p oxurack --doc` | exit 0; 1 executable doctest and 3 compile-fail doctests |
| `cargo build --locked -p oxurack --example rack-live` | exit 0 |
| `cargo build --locked -p oxurack --no-default-features --example rack-live` | exit 0 |
| `cargo build --locked -p oxurack --example turing-machine-midi` | exit 0 |
| `make lint` | exit 0; clippy and formatting checks passed |
| `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings` | exit 0 after one recorded initial `unnecessary_unwrap` repair |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --all-features --no-deps` | exit 0 |
| `cargo fmt --all -- --check` | exit 0 after rustfmt on the seven scoped source/doc-code files |
| `git diff --check` | exit 0 |
| `PYTHONDONTWRITEBYTECODE=1 python3 -m py_compile crates/oxurack/examples/rack_live/pty_regression.py` | exit 0; generated `__pycache__` removed immediately |

Feature/native sources, manifests, lockfile, dependency features, and fixtures
are unchanged from the independently verified9f candidate. As instructed, no
`make test` or broad unchanged native host cycles were repeated. Their
independent baseline receipts remain at the recorded source/date. Default
`cargo test` reports the existing upstream `block v0.1.6` future-incompatibility
notice; this packet adds no warning suppression.

One restricted-sandbox actual-host PTY/socket run failed before product startup
at AF_UNIX bind with `PermissionError: [Errno 1] Operation not permitted`.
The exact authorized `require_escalated` host rerun passed and is recorded in
the final affected-runtime artifact. CoreMIDI was not opened and no endpoint
was selected.
