# Running and watching CWF Engine

## Current milestone: 0.3

The first playable build is a command-line self-play demo. It runs the engine as White and Black and prints a move transcript plus the final FEN. Its move selector is deliberately basic: it prioritizes immediate checkmate, promotions, and captures, but it does not yet perform multi-ply search or strategic evaluation.

## Run it locally

Install the Rust stable toolchain, clone the repository, and run:

```sh
cargo run --release -p cwf-engine -- --self-play 120
```

The optional number is a maximum number of half-moves (plies). The default is 120. A reached limit is reported honestly; it is not presented as checkmate or a draw.

## Download a ready-made executable

You do not need to compile the project if you use a supported desktop computer:

1. Open the repository's [GitHub Actions runs](https://github.com/faithinator-dev/cwf-chess-engine/actions).
2. Open the latest successful **Repository checks** run.
3. Find the artifact for your operating system: Linux, Windows, or macOS.
4. Download and extract the artifact ZIP.
5. Run the executable from a terminal:
   - Windows PowerShell: `./cwf-engine.exe --self-play 120`
   - Linux/macOS: `./cwf-engine --self-play 120`

Artifacts are temporary CI builds retained for 14 days. They are development builds, not signed installers.

## See it on a graphical chessboard

Version 0.3 is a terminal transcript, not a graphical board. The next integration milestone is UCI. UCI lets a chess GUI send positions and receive the engine's chosen moves using a standard text protocol. Once CWF Engine implements and passes UCI protocol tests, we can connect it to a desktop chess GUI and watch the moves on a board. See the [UCI protocol reference](https://backscattering.de/chess/uci/).

A browser/mobile board is a later client project; the engine rules and move-selection code will remain separate from the interface.

## What continuous integration checks

Every change is checked for Rust formatting, Clippy warnings, and workspace tests. CI also runs a short self-play smoke test and builds release executables for Linux, Windows, and macOS. A successful workflow run publishes temporary operating-system-specific ZIP artifacts for 14 days.
