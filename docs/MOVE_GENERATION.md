# Legal Move Generation and Perft

The `cwf-core` crate exposes:

- `generate_legal_moves(&Position)`: returns legal moves for the side to move.
- `perft(&mut Position, depth)`: counts legal leaf nodes at a ply depth.
- `perft_divide(&mut Position, depth)`: reports the node count below each root move.

## Rules pipeline

1. Generate pseudo-legal moves from each piece's movement geometry.
2. Include pawn double pushes, captures, en passant, and all four promotion choices.
3. Include castling only when the corresponding right and rook exist, required squares are empty, and the king is not in check or crossing an attacked square.
4. Apply each candidate to a temporary position.
5. Reject candidates that leave the moving side's king in check.

The generator requires the moving side's king to exist. It does not validate every global FEN legality condition; FEN parsing remains a structural parser.

## Reference perft suites

### Initial position

FEN: `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1`

| Depth | Nodes |
|---:|---:|
| 1 | 20 |
| 2 | 400 |
| 3 | 8,902 |
| 4 | 197,281 |

### Kiwipete

FEN: `r3k2r/p1ppqpb1/bn2pnp1/2pPp3/1p2P3/2N2N2/PPQBBPPP/R3K2R w KQkq - 0 1`

| Depth | Nodes |
|---:|---:|
| 1 | 48 |
| 2 | 2,039 |
| 3 | 97,862 |

These counts are regression expectations, not a claim that the current implementation has passed them. CI must confirm the tests before milestone 0.2 is marked complete.

## Performance note

This first implementation favors a simple, auditable correctness path: it clones the position while filtering candidate moves and uses the existing reversible move API for perft recursion. Optimize only after the reference suites pass and a baseline is recorded.
