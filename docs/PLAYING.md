# Running and watching CWF Engine

## Version 0.6: UCI engine

The executable now starts in UCI mode by default. It reads commands from standard input and writes protocol responses to standard output. It supports the UCI handshake, readiness checks, start-position and FEN positions, coordinate move histories, depth-limited search, move-time search, basic clock allocation, stopping a search, and clean shutdown.

The search is a single-threaded iterative-deepening negamax/alpha-beta baseline with capture quiescence and a handcrafted classical evaluation. It is a development engine, not a strength-rated opponent.

## Download the Windows executable without installing Rust

1. Open the [CWF Engine GitHub Actions page](https://github.com/faithinator-dev/cwf-chess-engine/actions).
2. Open the latest successful **Repository checks** workflow run.
3. Under Artifacts, download **cwf-engine-windows-latest**.
4. Extract the ZIP. It contains cwf-engine.exe.
5. Keep the extracted executable in a folder you can find.

CI artifacts are temporary and retained for 14 days. Run #109 produced Windows, Linux, and macOS builds. They are unsigned development binaries, not installers.

## Connect it to a chess GUI

Use a desktop chess GUI that supports external UCI engines.

1. Open the GUI's engine-management or analysis-engine settings.
2. Choose the option to add/register an external engine.
3. Browse to the extracted cwf-engine.exe.
4. Select UCI as the engine protocol if the GUI asks.
5. Save the engine profile and start a new analysis or game against the engine.
6. If the GUI offers engine options, leave them at defaults; CWF Engine does not expose configurable UCI options yet.

The GUI owns the board and clock. It sends the current position to CWF Engine, and CWF Engine responds with its chosen move. UCI communicates using text commands over standard input/output; see the [UCI protocol reference](https://backscattering.de/chess/uci/).

## Test UCI manually in PowerShell

From the extracted executable's folder:

```powershell
@"
uci
isready
position startpos
go depth 3
quit
"@ | .\cwf-engine.exe
```

Expected protocol responses include engine identification, uciok, readyok, an info line, and bestmove. The exact move and score depend on the search.

For a position after a few moves:

```text
position startpos moves e2e4 e7e5 g1f3
go depth 4
```

For a fixed time budget:

```text
position startpos
go movetime 1000
```

## Build locally

If Rust is installed:

```sh
cargo run --release -p cwf-engine -- --uci
```

The older self-play transcript remains available:

```sh
cargo run --release -p cwf-engine -- --self-play 120
```

## Current limitations

- The search has no transposition table, opening book, NNUE, or parallel search.
- The engine does not yet support node-limited searches, searchmoves, pondering, or configurable UCI options.
- Repetition history is not tracked yet.
- The existing board representation and move generator prioritize correctness and clarity over speed.
- Version 0.6 passed formatting, Clippy, workspace tests, self-play and UCI smoke tests, and all three operating-system release builds in GitHub Actions run #109.
