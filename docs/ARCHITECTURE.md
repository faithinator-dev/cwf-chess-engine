# Architecture

## Goals
- Isolate chess-rule correctness.
- Separate search from evaluation.
- Keep UCI and process I/O outside the chess core.
- Make performance decisions measurable.
- Reuse the same engine core across future platforms.

## Dependency direction
```text
Chess GUI -> cwf-engine -> cwf-uci -> cwf-search -> cwf-eval -> cwf-core
                       └──────────────────────────────-> cwf-core
```
The actual Rust dependency graph must be acyclic. The core must not depend on higher layers.

## Crates

### cwf-core
Square, piece, move, and position representations; FEN; attack detection; legal move generation; make/unmake; rule-state hashing; perft. No search strategy, evaluation heuristics, or UCI I/O.

### cwf-search
The current implementation provides iterative-deepening negamax, alpha-beta/PVS, a bounded transposition table with repetition-context-aware keys, capture quiescence, killer/history quiet-move ordering, depth/time limits, cancellation, and repetition-aware search. UCI passes hashes for the supplied move sequence. Repetition-aware searches include a signature of the position-history multiset in the transposition key, preventing score reuse across different repetition contexts. Aspiration windows, SEE, incremental hashing, optimized table storage, and richer instrumentation remain future work.

### cwf-eval
Static evaluation, material and piece-square terms, later mobility/king-safety/pawn-structure terms, tuning tools, and a future experimental NNUE interface.

### cwf-uci
UCI parsing/formatting, command lifecycle, asynchronous search coordination, stop handling, and protocol tests. It depends on core/search and must not duplicate chess rules.

### cwf-engine
Executable entry point, configuration, and wiring of the other components. It starts the UCI adapter by default and retains a self-play transcript command.

## Position state
Preserve piece placement, side to move, castling rights, en-passant state, halfmove clock, fullmove number, and hash state. Make/unmake must restore every field and the hash exactly.

## Search progression
1. Correct legal move generation.
2. Simple legal move selector.
3. Negamax with alpha-beta.
4. Iterative deepening and move ordering.
5. Quiescence.
6. Transposition table.
7. PVS and killer/history move ordering.
8. Repetition-aware search with path history and context-sensitive transposition keys.
9. Further pruning after validation.
10. Parallel search after a stable single-threaded baseline.

## Evaluation progression
Start with transparent handcrafted evaluation. Keep a reproducible match baseline before tuning. NNUE is a later experiment.

## Performance
Profile before adding low-level complexity. Bitboards and magic-bitboard tables are candidates, not dogma.

## Architecture decision records
Record major decisions under `docs/DECISIONS/` with context, alternatives, decision, consequences, and validation plan.


## Current core rules pipeline

`cwf-core` now owns structural position state, FEN, geometric attack queries, reversible move application, and legal move generation. Legal generation builds pseudo-legal candidates, applies each candidate to a temporary position, and rejects moves that leave the moving king attacked. Castling additionally checks the king's origin, transit, and destination squares. Recursive perft and root divide are exposed from the same crate for rules validation.

This first legal generator prioritizes clarity and regression coverage over speed. It clones positions while filtering candidates; later optimization must preserve the perft reference suite.


## Game-history and draw rules

`cwf-core::GameHistory` records the Zobrist hash after the initial position and every accepted move. It exposes occurrence counts, a threefold-claim check, and automatic fivefold detection. The rules status helper gives checkmate/stalemate and existing automatic draw rules precedence, then checks fivefold repetition. A FEN contains only one position and cannot reconstruct earlier game history.

The UCI adapter builds this history from `position startpos moves ...` or from the supplied FEN plus subsequent moves. It passes prior hashes to `cwf-search::search_with_history`. Search scores a third occurrence as a draw in descendant nodes. The engine does not send a special UCI draw-claim command; the GUI remains responsible for adjudicating the game.
