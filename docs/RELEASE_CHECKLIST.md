# Version 1.0 Release Checklist

This checklist is intentionally evidence-based. Do not tag or describe a build as stable 1.0 until every required gate below has a recorded passing result.

## 1. Source and build quality
- [ ] GitHub Actions formatting check passes on the release commit.
- [ ] Clippy passes for the complete workspace with warnings denied.
- [ ] All workspace unit and integration tests pass.
- [ ] Linux, Windows, and macOS release executables build successfully.
- [ ] Repository hygiene and required-document checks pass.
- [ ] No unreviewed dependencies or unexplained unsafe Rust are introduced.

## 2. Chess correctness
- [ ] Initial-position perft reference counts pass through depth 4.
- [ ] Kiwipete perft reference counts pass through depth 3.
- [ ] Castling, en-passant, promotion, pins, checks, checkmate, and stalemate regressions pass.
- [ ] Make/unmake restores the complete position state.
- [ ] Hashes distinguish relevant position state and restore after make/unmake.
- [ ] Search always returns a legal move when one exists.
- [ ] Search handles terminal positions, threefold repetition, fivefold repetition, and automatic draw conditions consistently.

## 3. Search quality and safety
- [ ] PVS, transposition-table, killer/history ordering, and quiescence regression tests pass.
- [ ] Search cancellation returns the last completed iteration or a legal fallback.
- [ ] Fixed-position search measurements are recorded for the release commit.
- [ ] Color-balanced engine matches are recorded; no Elo claim is made without a sufficiently large, controlled sample.
- [ ] Known limitations, including unsupported UCI draw-claim commands, are documented.

## 4. UCI and integration
- [ ] UCI handshake and readiness checks pass.
- [ ] Start-position and FEN sessions return valid bestmove responses.
- [ ] Move histories reject illegal moves without corrupting the accepted position.
- [ ] UCI move history is preserved for repetition-aware search; FEN-only sessions start history at the supplied FEN.
- [ ] stop, ucinewgame, EOF, and quit lifecycle checks pass.
- [ ] At least one supported desktop UCI GUI can load and play the release executable.

## 5. Release documentation
- [ ] README and playing guide describe the exact release capabilities.
- [ ] UCI documentation lists supported and unsupported commands accurately.
- [ ] Apache-2.0 LICENSE and NOTICE are present.
- [ ] Dependency license review is recorded.
- [ ] Release notes identify the exact commit and platform artifacts.
- [ ] No unsupported playing-strength, Elo, or performance claims appear.

## Release decision

**Current status:** Not yet approved for stable 1.0. Repetition-history support has been added to the core game history, search, UCI move replay, and self-play status handling. A fresh successful CI run and measured search/match evidence are still required.

When every required checkbox is supported by evidence, create the 1.0 tag and publish the Linux, Windows, and macOS artifacts from that exact release commit.
