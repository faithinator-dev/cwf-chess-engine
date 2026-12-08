# Running and watching CWF Engine

## Current development build: repetition-aware 0.9 search milestone

The executable now starts in UCI mode by default. It reads commands from standard input and writes protocol responses to standard output. It supports the UCI handshake, readiness checks, start-position and FEN positions, coordinate move histories, depth-limited search, move-time search, basic clock allocation, stopping a search, and clean shutdown.

The search is single-threaded iterative-deepening negamax with alpha-beta/PVS, killer/history quiet-move ordering, bounded quiescence, a handcrafted classical evaluation, and repetition-aware draw scoring. UCI search uses a repetition-history signature in its transposition keys, so cached scores are only reused when the repetition context matches. It is a development engine, not a strength-rated opponent.

## Download the Windows executable without installing Rust

1. Open the [CWF Engine GitHub Actions page](https://github.com/faithinator-dev/cwf-chess-engine/actions).
2. Open the latest successful **Repository checks** workflow run.
3. Under Artifacts, download **cwf-engine-windows-latest**.
4. Extract the ZIP. It contains cwf-engine.exe.
5. Keep the extracted executable in a folder you can find.

CI artifacts are temporary and retained for 14 days. The latest verified cross-platform binaries are from [CI run #229](https://github.com/faithinator-dev/cwf-chess-engine/actions/runs/48035504177). They are unsigned development binaries, not installers.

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

From the extracted executable's folder, start an interactive UCI session:

```powershell
.\cwf-engine.exe --uci
```

Type these commands one at a time. Wait for `bestmove` before entering `quit`:

```text
uci
isready
position startpos
go depth 3
quit
```

Expected responses include engine identification, `uciok`, `readyok`, an `info depth 3` line, and a legal `bestmove`. The exact move and score depend on the search. Sending `quit` immediately after `go` stops the active search and may return only its legal fallback move.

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

- There is no opening book, NNUE, or parallel search.
- The engine does not yet support node-limited searches, searchmoves, pondering, or configurable UCI options.
- UCI move histories supplied after `position startpos` are tracked for repetition-aware search. A FEN-only session cannot recover positions played before that FEN. Explicit draw-claim commands are not part of the supported UCI subset.
- The board representation and move generator prioritize correctness and clarity over speed.
- The repetition-aware engine passed full CI run #229: formatting, Clippy, all workspace tests, self-play, fixed-position benchmark, UCI smoke tests, and Linux/Windows/macOS release builds. The 24-game depth-4 diagnostic scored 1 win, 2 losses and 21 draws against 0.8; this is not an Elo estimate. Manual desktop-GUI validation remains before stable 1.0.
