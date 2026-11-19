# CodeWithFaith Chess Engine (CWF Engine)

An independently implemented, CPU-first chess engine written in Rust.

**Status:** 0.3 implementation — deterministic legal move selection, terminal-position detection, self-play runner, and cross-platform CI binaries are being added. The new milestone is not complete until GitHub Actions passes.
**License:** Apache-2.0.

## Mission

Build a strong, portable chess engine with correctness, performance, and playing strength demonstrated through reproducible tests. The engine comes first; graphical clients are later integration projects.

## Principles

- Implement the engine independently; do not copy source code from other chess engines.
- Correctness before optimization; measure every performance claim.
- Target ordinary CPUs and keep the core portable.
- Keep protocol, search, evaluation, and chess rules in separate layers.
- Review dependency purpose and license before adoption.
- Make no Elo claims until controlled match testing supports them.

## Planned crates

| Crate | Responsibility |
|---|---|
| `cwf-core` | Board representation, chess rules, legal move generation |
| `cwf-search` | Search algorithms and move selection |
| `cwf-eval` | Position evaluation |
| `cwf-uci` | Universal Chess Interface communication |
| `cwf-engine` | Executable and orchestration |

Crates are added as milestones begin. `cwf-core` contains board state, FEN, attacks, reversible special-move transitions, legal move generation, perft, and rules-level outcome detection. `cwf-search` currently provides a deterministic legality-first baseline selector. `cwf-engine` runs reproducible engine-vs-itself games.

## Roadmap

- **0.1** Position representation and chess rules
- **0.2** Legal move generation verified with perft
- **0.3** Basic engine plays complete games
- **0.4** Search improvements
- **0.5** Classical evaluation
- **0.6** UCI executable
- **1.0** Stable, independently tested engine
- **2.0** Advanced evaluation and strength improvements
- **3.0** Experimental NNUE evaluation

See [how to run and watch the engine](docs/PLAYING.md), [the roadmap](docs/ROADMAP.md), [project specification](docs/PROJECT_SPEC.md), [architecture](docs/ARCHITECTURE.md), [testing strategy](docs/TESTING_STRATEGY.md), [move generation and perft](docs/MOVE_GENERATION.md), and [benchmarking plan](docs/BENCHMARKING.md).

## Development setup

Install stable Rust from https://www.rust-lang.org/tools/install. Verify with `rustc --version`, `cargo --version`, and `rustup show`.

## License

Apache-2.0. See [LICENSE](LICENSE).
