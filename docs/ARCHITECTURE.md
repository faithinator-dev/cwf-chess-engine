# Architecture

## Goals
- Isolate chess-rule correctness.
- Separate search from evaluation.
- Keep UCI and process I/O outside the chess core.
- Make performance decisions measurable.
- Reuse the same engine core across future platforms.

## Dependency direction
```text
UCI clients -> cwf-uci -> cwf-engine -> cwf-search / cwf-eval -> cwf-core
```
The actual Rust dependency graph must be acyclic. The core must not depend on higher layers.

## Crates

### cwf-core
Square, piece, move, and position representations; FEN; attack detection; legal move generation; make/unmake; rule-state hashing; perft. No search strategy, evaluation heuristics, or UCI I/O.

### cwf-search
The first milestone provides a deterministic legality-first move selector. Later work adds negamax, alpha-beta, search limits/results, iterative deepening, move ordering, quiescence, principal variation search, transposition table, and instrumentation. Consumes core position operations and evaluation.

### cwf-eval
Static evaluation, material and piece-square terms, later mobility/king-safety/pawn-structure terms, tuning tools, and a future experimental NNUE interface.

### cwf-uci
UCI parsing/formatting, command lifecycle, stop handling, and protocol tests. It must not duplicate chess rules.

### cwf-engine
Executable entry point, configuration, and wiring of the other components. The first playable version runs deterministic self-play games and prints coordinate-notation transcripts.

## Position state
Preserve piece placement, side to move, castling rights, en-passant state, halfmove clock, fullmove number, and hash state. Make/unmake must restore every field and the hash exactly.

## Search progression
1. Correct legal move generation.
2. Simple legal move selector.
3. Negamax with alpha-beta.
4. Iterative deepening and move ordering.
5. Quiescence.
6. Transposition table.
7. PVS and further pruning after validation.
8. Parallel search after a stable single-threaded baseline.

## Evaluation progression
Start with transparent handcrafted evaluation. Keep a reproducible match baseline before tuning. NNUE is a later experiment.

## Performance
Profile before adding low-level complexity. Bitboards and magic-bitboard tables are candidates, not dogma.

## Architecture decision records
Record major decisions under `docs/DECISIONS/` with context, alternatives, decision, consequences, and validation plan.


## Current core rules pipeline

`cwf-core` now owns structural position state, FEN, geometric attack queries, reversible move application, and legal move generation. Legal generation builds pseudo-legal candidates, applies each candidate to a temporary position, and rejects moves that leave the moving king attacked. Castling additionally checks the king's origin, transit, and destination squares. Recursive perft and root divide are exposed from the same crate for rules validation.

This first legal generator prioritizes clarity and regression coverage over speed. It clones positions while filtering candidates; later optimization must preserve the perft reference suite.
