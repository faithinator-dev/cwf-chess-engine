# Project Specification

## Identity
- Name: CodeWithFaith Chess Engine (CWF Engine)
- Repository: faithinator-dev/cwf-chess-engine
- Language: Rust
- License: Apache-2.0
- Initial interface: native executable using UCI

## Mission
Build an independently implemented, CPU-first chess engine whose correctness, performance, and playing strength are demonstrated through reproducible testing.

## Initial scope
The first phase is engine-only. Do not build web, mobile, desktop UI, online multiplayer, accounts, cloud APIs, or GPU-dependent features. Native Rust and UCI come first; WebAssembly and mobile/desktop bindings are future integration targets.

## Functional requirements
1. Parse and represent positions, initially through FEN.
2. Generate legal moves including castling, en passant, and all promotions.
3. Apply and reverse moves without losing position state.
4. Detect check, checkmate, stalemate, repetition, and draw conditions.
5. Search and evaluate positions.
6. Communicate through UCI and respect configured search limits.

## Technical direction
Use stable Rust. Start with a bitboard-oriented representation, compact moves, Zobrist hashing, reversible make/unmake, Negamax with alpha-beta, iterative deepening, move ordering, quiescence search, and a transposition table. Begin with handcrafted classical evaluation. Consider magic bitboards only after correctness and benchmarks. Single-threaded search comes before parallel search. These are staged design choices, not reasons to skip measurement.

## Crate boundaries
- `cwf-core`: board state, move representation, attacks, legal moves, rules.
- `cwf-search`: search tree, pruning, move ordering, transposition table, limits.
- `cwf-eval`: static evaluation and later evaluation backends.
- `cwf-uci`: protocol parsing and output.
- `cwf-engine`: executable and component orchestration.

Dependencies flow toward the rules core; `cwf-core` must not depend on protocol or application layers.

## Quality requirements
Correctness is a release blocker. Add regression tests for fixed bugs. Avoid unsafe Rust unless narrowly justified and reviewed. Review dependency maintenance and licensing. Document performance conditions. Playing-strength claims require repeated games, balanced colors, and statistical caution.

## Independence and licensing
Write the implementation independently. Public research and algorithm descriptions may inform design, but do not copy source code from Stockfish or other engines. Do not introduce GPL engine source into this Apache-2.0 repository. Track third-party dependency licenses.

## Initial completion
Sprint 1 is complete when the specification, architecture, roadmap, testing and benchmark plans, contribution/security guidance, Rust toolchain policy, and basic CI are committed. No engine implementation is expected in Sprint 1.
