# Testing Strategy

Correctness is a release blocker. Playing strength is measured only after legal complete games are possible.

## Unit tests
Cover square indexing, piece/move encoding, FEN round-trips, attacks, side-to-move, castling-right updates, en-passant, all promotion choices, check/checkmate/stalemate, counters, hashing, and hash restoration.

## Move generation
Use perft with established reference positions and counts. The initial position reference counts are depth 1: 20, depth 2: 400, depth 3: 8,902, and depth 4: 197,281. Kiwipete reference counts are depth 1: 48, depth 2: 2,039, and depth 3: 97,862. Test positions exercising castling, checks, pins, en passant, and promotions. Use perft divide to isolate mismatches. Do not optimize search while required perft cases fail. Keep reference positions and depths documented with each suite.

## State integrity
For selected positions and every legal move: save position/hash, make move, unmake move, then assert all fields and hash match the original. Also test move sequences and complete undo to root.

## Property and regression tests
Where useful, test FEN round-trips, make/unmake invariants, hash consistency, and the invariant that no legal move leaves the moving side's king in check. Every fixed bug should receive a regression test.

## First playable engine tests
Test that the baseline selector always returns a generated legal move, finds a mate-in-one in a fixed position, and returns no move in terminal positions. Test complete short games, replay every coordinate move against the legal move list, and verify the final FEN. Keep deterministic transcripts as regressions. Draw detection tests distinguish claimable fifty-move draws from automatic seventy-five-move draws; repetition is not inferred without game history.

## Search tests
Search returns a legal move when one exists; terminal positions are reported correctly; depth/time limits are respected; tactical positions behave sensibly; root state is unchanged; deterministic mode repeats consistently. Add regression coverage for transposition-table bound reuse, mate-score normalization, PVS re-searches, killer/history ordering, and quiescence while in check.

## UCI tests
Test `uci`, `isready`, `ucinewgame`, startpos and FEN setup, move lists, repetition history across knight cycles, `go`, `stop`, `quit`, legal bestmove output, repeated sessions, and interruption.

## Match testing
Use fixed hardware and documented time controls. Play repeated games with colors balanced. Compare each candidate with the previous known-good version. Document openings, game logs, W/D/L, and uncertainty. A tiny sample is not evidence of a reliable rating change. External engines may be opponents under their own terms; do not copy their code.

## Release blockers
Known legal-move failures, state/hash invariant failures, reproducible illegal moves, supported UCI test failures, or unresolved critical regressions block a release.
