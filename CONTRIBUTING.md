# Contributing

CWF Engine prioritizes correctness, clarity, and measured performance. The engine is in active pre-1.0 development. Keep `main` buildable and use focused changes with regression tests.

## Setup
Install stable Rust using https://www.rust-lang.org/tools/install, then verify:

```sh
rustc --version
cargo --version
rustup show
rustup component add rustfmt clippy
```

## Branches
Use focused branches such as `docs/<topic>`, `feat/<topic>`, `fix/<topic>`, `test/<topic>`, and `perf/<topic>`. Keep `main` stable and use pull requests for review as implementation begins.

## Commit messages
Use concise conventional-style messages:
- `docs: explain move-generation invariants`
- `feat(core): add FEN parser`
- `fix(core): restore castling rights on unmake`
- `test(core): add en-passant regression case`
- `perf(search): reduce move-ordering overhead`

## Expectations
Add tests for behavior changes and bug fixes. Keep rules in `cwf-core`; do not mix protocol parsing into core. Benchmark performance-sensitive changes. Document non-obvious invariants. Avoid unsafe Rust unless necessary and reviewed. Review dependency purpose, maintenance, and license. Never copy another engine's source code.

## Before a pull request
Run applicable checks:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

Run these checks before submitting changes; CI runs the workspace gates on pushes and pull requests.

## Decisions
Significant architecture changes should have a record in `docs/DECISIONS/` describing context, alternatives, decision, consequences, and validation.
