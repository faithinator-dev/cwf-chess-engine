# Development Roadmap

Dates and Elo targets are intentionally omitted until the project has a validated baseline.

## Sprint 1 — Foundations
- [x] Private repository created.
- [ ] Project specification and architecture reviewed.
- [ ] Roadmap, testing, and benchmarking plans committed.
- [ ] Contribution and security guidance committed.
- [ ] Stable Rust toolchain policy committed.
- [ ] Documentation CI verified.
- [ ] Local Rust installation and clone verified.

**Exit gate:** reviewed documentation and a repository ready for implementation. No engine code required.

## 0.1 — Position and rules
Define square, piece, move, and position representations; FEN parsing/serialization; state tracking; attack detection; make/unmake; focused tests.
**Exit gate:** position round-trips and state restoration tests pass.

## 0.2 — Legal move generation
- [x] Generate piece moves using board geometry.
- [x] Filter moves that leave the moving king in check.
- [x] Handle castling rights, attacked transit squares, en passant, and all four promotion choices.
- [x] Add recursive perft and root perft-divide helpers.
- [x] Add initial-position and Kiwipete reference-count tests, plus pin/castling regressions.
- [x] Obtain a successful CI run for formatting, Clippy, and the complete workspace test suite.

**Exit gate:** required perft suites and edge-case regressions pass in CI.

## 0.3 — First playable engine
- [x] Add a deterministic legality-first move selector (baseline only; not a strength claim).
- [x] Detect checkmate, stalemate, conservative insufficient-material cases, and the automatic seventy-five-move draw.
- [x] Expose the fifty-move rule as a claim check rather than an automatic result.
- [x] Add self-play orchestration and coordinate-notation game transcripts.
- [x] Add terminal-game and transcript-legality regression tests.
- [x] Add a command-line self-play demo and CI smoke test.
- [x] Configure Linux, Windows, and macOS release executable artifacts.
- [ ] Obtain a successful GitHub Actions run for formatting, Clippy, tests, smoke test, and all three binary builds.

**Exit gate:** no illegal moves in the test-game suite; terminal outcomes and cross-platform builds verified in CI.

## 0.4 — Search foundation
Implement negamax/alpha-beta, iterative deepening, move ordering, quiescence, and search instrumentation.
**Exit gate:** legal results, respected limits, and tactical sanity tests.

## 0.5 — Classical evaluation
Add material and piece-square terms, then evaluate mobility, king safety, and pawn structure with tests and match evidence.
**Exit gate:** stable evaluation tests and recorded comparisons with the previous baseline.

## 0.6 — UCI executable
Implement UCI handshake, position, go, stop, new-game lifecycle, and protocol tests.
**Exit gate:** stable sessions and correct search-limit handling.

## 1.0 — Stable engine
Complete rules/perft/tactical/protocol/regression suites, repeated color-balanced matches, build instructions, benchmark methodology, dependency-license review, and release artifacts.
**Exit gate:** all criteria pass; no unsupported rating claim.

## 2.0 — Strength and performance
Improve search/evaluation using match evidence, profile hot paths and memory, assess transposition-table policies, and consider parallel search with correctness/scaling tests.

## 3.0 — Experimental NNUE
Research public methods and data licensing, define a separate backend, retain classical evaluation as baseline, and measure inference cost, memory, portability, and playing strength.

## Future platforms
After the core and UCI executable are stable, evaluate WebAssembly, Android/iOS bindings, desktop clients, and an SDK as separate integration milestones.
