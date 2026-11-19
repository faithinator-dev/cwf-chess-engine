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
- [x] Obtain a successful GitHub Actions run for formatting, Clippy, tests, smoke test, and all three binary builds (run #109).

**Exit gate:** no illegal moves in the test-game suite; terminal outcomes and cross-platform builds verified in CI.

## 0.4 — Search foundation
- [x] Implement negamax with alpha-beta pruning.
- [x] Add iterative deepening and retain the last completed result when stopped.
- [x] Add basic capture/promotion move ordering.
- [x] Add capture quiescence with a bounded extension.
- [x] Support depth and move-time limits plus cooperative cancellation.
- [x] Add tactical, legal-result, depth-completion, and stop-fallback tests.

**Exit gate:** search returns legal moves, respects depth/time limits, and passes tactical sanity tests.

## 0.5 — Classical evaluation
- [x] Add centipawn material values.
- [x] Add simple piece-square/centralization and pawn-advance terms.
- [x] Add bishop-pair bonus.
- [x] Provide side-to-move score conversion and evaluation tests.

**Scope note:** mobility, detailed king safety, pawn-structure analysis, tuning, and match-based comparisons remain future evaluation improvements. A first opening-principles layer is tracked separately below.

**Exit gate:** deterministic evaluation tests pass and scores are documented as a baseline, not an Elo claim.

## 0.6 — UCI executable
- [x] Add a dedicated cwf-uci crate outside the chess core.
- [x] Implement engine identification handshake and readiness response.
- [x] Parse startpos/FEN positions and validate every supplied coordinate move against legal moves.
- [x] Support go depth, go movetime, and basic remaining-time/increment allocation.
- [x] Run search asynchronously so isready and stop remain processable.
- [x] Return info and bestmove responses, including terminal-position handling.
- [x] Handle new-game lifecycle, quit, EOF, and protocol parser regressions.
- [x] Obtain a successful GitHub Actions run for formatting, Clippy, workspace tests, UCI smoke test, and Windows/Linux/macOS release builds (run #109).

**Exit gate:** stable sessions and correct supported search-limit handling verified in CI.

## 0.7 — Opening principles
- [x] Add a phase-weighted opening score that fades after move twelve.
- [x] Reward developing knights and bishops away from their original squares.
- [x] Reward central pawns on the d/e files on ranks four/five.
- [x] Reward a king that has castled and discourage premature queen development.
- [x] Add regression tests for minor-piece development and early queen movement.
- [x] Add opening-position evaluation fixtures for development, queen timing, phase fade, and colour symmetry.
- [x] Validate formatting, Clippy, and the complete workspace test suite in CI run #191.
- [ ] Compare actual search move choices and playing results before/after the evaluation change.

**Scope note:** these are lightweight evaluation preferences, not a forced opening book or proof of stronger play. Measure results in games before tuning the weights.

## 0.8 — Position hashing and transposition table
- [x] Add deterministic Zobrist-style hashing for piece placement, side to move, castling rights, and en-passant file.
- [x] Exclude move clocks from the position hash.
- [x] Add a bounded search transposition table with exact/lower/upper bounds.
- [x] Normalize mate scores when storing and probing table entries.
- [x] Reuse cached best moves for move ordering.
- [x] Add hash-state and transposition-reuse regression tests.
- [x] Verify formatting, Clippy, and full tests in CI run #191.
- [ ] Benchmark node counts and playing results against the pre-table baseline.

**Scope note:** the initial table is a bounded HashMap cleared at capacity; replacement policies, incremental hashing, and benchmark-driven sizing remain future work. Repetition history is now tracked by the game-history layer and supplied to repetition-aware search. The core Zobrist hash recomputes from the board and excludes clocks; the search-table key additionally includes the halfmove clock because the automatic 75-move draw affects search scores.

## 0.9 — Search efficiency and tactical ordering
- [x] Add principal variation search with null-window probes and full-window re-searches.
- [x] Add two killer-move slots per search ply.
- [x] Add side-aware history scores for quiet-move cutoffs.
- [x] Keep captures and promotions ahead of quiet-move heuristics.
- [x] Prevent quiescence search from standing pat while in check at its hard ply limit.
- [x] Add a killer-ordering regression test.
- [x] Verify formatting, Clippy, full tests, UCI behaviour, and all release builds in CI run #191.
- [ ] Compare fixed-position node counts and run color-balanced games against the 0.8 baseline.

**Scope note:** PVS and ordering heuristics are implementation improvements, not proof of higher playing strength. Aspiration windows, SEE, incremental hashing, and optimized transposition-table storage remain outside this milestone.

## 0.95 — Repetition and draw-history correctness
- [x] Track position hashes through supplied UCI move histories.
- [x] Score threefold repetitions as draws inside repetition-aware search.
- [x] Include a repetition-history multiset signature in transposition keys so scores are not reused across different repetition contexts.
- [x] Detect claimable threefold repetition and automatic fivefold repetition in core game history.
- [x] Stop self-play games on automatic fivefold repetition.
- [x] Verify repetition and draw-rule regressions in CI run #191.
- [x] Record a fixed-position release benchmark artifact; repetition-aware mode remains intentionally separate from the history-free benchmark.

## 1.0 — Stable engine
Complete rules/perft/tactical/protocol/regression suites, repeated color-balanced matches, build instructions, benchmark methodology, dependency-license review, and release artifacts.
**Exit gate:** all criteria pass; no unsupported rating claim.

## 2.0 — Strength and performance
Improve search/evaluation using match evidence, profile hot paths and memory, assess transposition-table policies, and consider parallel search with correctness/scaling tests.

## 3.0 — Experimental NNUE
Research public methods and data licensing, define a separate backend, retain classical evaluation as baseline, and measure inference cost, memory, portability, and playing strength.

## Future platforms
After the core and UCI executable are stable, evaluate WebAssembly, Android/iOS bindings, desktop clients, and an SDK as separate integration milestones.
