# CodeWithFaith Chess Engine (CWF Engine)

An independently implemented, CPU-first chess engine written in Rust.

**Status:** repetition-aware 0.9 engine passes full CI on commit `46b8013` (run #229). The 24-game depth-4 diagnostic scored 47.9% against the 0.8 baseline; no Elo or strength-superiority claim is made. Desktop-GUI validation remains before 1.0.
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

`cwf-core` contains board state, FEN, attacks, reversible special-move transitions, legal move generation, perft, rules-level outcome detection, and game-history tracking for threefold/fivefold repetition. `cwf-eval` provides transparent classical evaluation. `cwf-search` provides iterative-deepening alpha-beta/PVS search, a bounded transposition table with repetition-context-aware keys, killer/history move ordering, quiescence, and path-aware threefold repetition scoring. `cwf-uci` implements the supported UCI protocol subset. `cwf-engine` wires the executable and self-play runner.

## Roadmap

- **0.1** Position representation and chess rules
- **0.2** Legal move generation verified with perft
- **0.3** Basic engine plays complete games
- **0.4** Search improvements
- **0.5** Classical evaluation
- **0.6** UCI executable
- **0.7** Opening principles
- **0.8** Position hashing and transposition table
- **0.9** PVS and search ordering
- **1.0** Stable, independently tested engine
- **2.0** Advanced evaluation and strength improvements
- **3.0** Experimental NNUE evaluation

Run the reproducible fixed-position benchmark with `cargo run --release -p cwf-engine -- --bench 5`, or compare builds with `cwf-engine --match`. See the [dependency and license audit](docs/DEPENDENCY_AUDIT.md), [how to run and watch the engine](docs/PLAYING.md), [UCI protocol support](docs/UCI.md), [the roadmap](docs/ROADMAP.md), [project specification](docs/PROJECT_SPEC.md), [architecture](docs/ARCHITECTURE.md), [testing strategy](docs/TESTING_STRATEGY.md), [move generation and perft](docs/MOVE_GENERATION.md), and [benchmarking plan](docs/BENCHMARKING.md), plus the [1.0 release checklist](docs/RELEASE_CHECKLIST.md).

## Development setup

Install stable Rust from https://www.rust-lang.org/tools/install. Verify with `rustc --version`, `cargo --version`, and `rustup show`.

## License

Apache-2.0. See [LICENSE](LICENSE).
