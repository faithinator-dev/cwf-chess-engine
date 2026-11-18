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
Generate pseudo-legal moves and filter self-check; cover castling, en passant, and promotions; add perft and divide tooling; compare standard reference counts.
**Exit gate:** required perft suites and edge-case regressions pass.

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
