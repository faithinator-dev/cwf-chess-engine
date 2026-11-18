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

Implementation branch verification request: run repository CI checks against the complete current core implementation, including rustfmt automation.
- [x] Generate piece moves using board geometry.
- [x] Filter moves that leave the moving king in check.
- [x] Handle castling rights, attacked transit squares, en passant, and all four promotion choices.
- [x] Add recursive perft and root perft-divide helpers.
- [x] Add initial-position and Kiwipete reference-count tests, plus pin/castling regressions.
- [ ] Obtain a successful CI run for formatting, Clippy, and the complete workspace test suite.

**Exit gate:** required perft suites and edge-case regressions pass in CI.

## 0.3 — First playable engine
Add a simple legal-move selector, terminal-position detection, complete-game tests, and reproducible transcripts.
**Exit gate:** no illegal moves in the agreed test-game suite.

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
