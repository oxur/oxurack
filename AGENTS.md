# Repository guidance

## Implementation and tests

Do not use Python for first-party application, test, build, or tool code. Write integration tests in Rust using Rust testing best practices and exercise the actual compiled application binary.

Preserve useful behavior coverage in the completed migration from the eight
tracked Python harnesses to Rust tests. Those tracked sources have been removed
after mapping their obligations to current Rust owners. Historical planning
documents and raw evidence remain unchanged, and unknown untracked bytecode
remains protected from migration cleanup.

## Examples

The `crates/oxurack/examples` directory is reserved for small Rust demonstrations of public features and APIs. Examples should teach basic usage or clearly highlight an agreed feature.

Discuss each proposed example with Duncan and obtain his agreement before adding it. The UX and API are still being settled, so do not introduce new examples without that prior discussion and agreement.

Do not add Python or any other programming language's source code to the examples directory. Rust is the only programming language permitted there.

Test harnesses belong in appropriate test or tool directories. Prototype and application implementation belongs in an appropriate source or tool location, rather than using examples as its permanent home.

The application now lives in the umbrella crate's private `src/app` modules,
and regression coverage belongs in Rust tests under `crates/oxurack/tests`.
Do not add implementation or test scaffolding under examples. Keep the
application distinct from the supported library API, and preserve its
iterative-development boundary described below.

## Application development

The primary application is an `oxurack` binary provided by the `oxurack` umbrella crate alongside its library. Do not create a separate application crate as a substitute for this agreed package boundary.

Iterating on and evolving the application is a basic operating premise. The UX and application design will develop through small, usable increments as we learn; their provisional state is not a reason to accumulate application implementation in examples. Keep private application code distinct from the supported library API.

`make build` must build the application and copy its executable from Cargo's target output into the repository's `./bin` directory as `oxurack`. Treat this copy as generated build output.
