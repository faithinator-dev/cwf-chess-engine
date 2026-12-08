# Version 1.0 Release Checklist

This checklist is intentionally evidence-based. Do not tag or describe a build as stable 1.0 until every required gate below has a recorded passing result.

## 1. Source and build quality
- [x] GitHub Actions formatting check passes on verification commit `f04936d` (run #210).
- [x] Clippy passes for the complete workspace with warnings denied (run #191).
- [x] All workspace tests pass (run #191).
- [x] Linux, Windows, and macOS release executables build successfully (run #191).
- [x] Repository hygiene and required-document checks pass (run #191).
- [x] Dependency/license audit recorded; no third-party runtime dependencies or unsafe Rust occurrences found in the audited source.

## 2. Chess correctness
- [x] Initial-position perft reference counts pass through depth 4.
- [x] Kiwipete perft reference counts pass through depth 3.
- [x] Castling, en-passant, promotion, pins, checks, checkmate, and stalemate regressions pass.
- [x] Make/unmake restores the complete position state.
- [x] Hashes distinguish repetition-relevant position state and restore after make/unmake.
- [ ] En-passant hashing ignores unavailable or pinned captures, matching FIDE repetition identity.
- [x] Search always returns a legal move when one exists.
- [x] Search/game-history tests cover terminal positions, threefold repetition, fivefold repetition, and automatic draw conditions.

## 3. Search quality and safety
- [x] PVS, transposition-table, killer/history ordering, and quiescence regression tests pass.
- [x] Search cancellation returns the last completed iteration or a legal fallback.
- [x] Fixed-position release measurements and runner metadata are recorded in benchmark artifact from run #210.
- [x] Expanded 24-game depth-3 color-balanced diagnostic match completed in run #223: current 4 wins, baseline 6 wins, 14 draws (45.8% score for current); no Elo claim is justified.
- [ ] Depth-4 24-game follow-up with full move transcripts is inspected; determine whether search/evaluation changes need further work.
- [x] Known limitations, including unsupported UCI draw-claim commands, are documented.

## 4. UCI and integration
- [x] UCI handshake and readiness checks pass (run #191).
- [x] Start-position and FEN sessions return valid bestmove responses (run #191).
- [x] Move histories reject illegal moves without corrupting the accepted position.
- [x] UCI move history is preserved for repetition-aware search; FEN-only sessions start history at the supplied FEN.
- [x] stop, ucinewgame, EOF, and quit lifecycle checks pass (run #191).
- [ ] At least one supported desktop UCI GUI can load and play the release executable.

## 5. Release documentation
- [x] README and playing guide describe the current development capabilities.
- [x] UCI documentation lists supported and unsupported commands accurately.
- [x] Apache-2.0 LICENSE and NOTICE are present.
- [x] Dependency license review is recorded in `docs/DEPENDENCY_AUDIT.md`.
- [ ] Release notes identify the exact commit and platform artifacts.
- [x] No unsupported playing-strength, Elo, or performance claims appear.

## Release decision

**Current status:** Not yet approved for stable 1.0. The implementation, cross-platform builds, protocol lifecycle, tests, and fixed-position benchmark pass CI run #210 on engine commit `e6b29c7`. Release gates remain: depth-4 controlled match evidence, manual supported-GUI testing of the Windows executable, final en-passant repetition-hash regression verification, and release notes tied to the final release commit.

When every required checkbox is supported by evidence, create the 1.0 tag and publish the Linux, Windows, and macOS artifacts from that exact release commit.
