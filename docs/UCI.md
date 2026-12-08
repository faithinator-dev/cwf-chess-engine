# UCI protocol support

CWF Engine exposes a UCI adapter in the standalone cwf-uci crate. The executable launches this adapter by default.

## Implemented commands

| Command | Behavior |
|---|---|
| uci | Returns engine name, author, and uciok |
| isready | Returns readyok, including while a search is running |
| ucinewgame | Stops an active search and prepares for the next position |
| position startpos | Loads the standard initial position |
| position fen ... | Loads a six-field FEN position |
| position ... moves ... | Applies a sequence of legal UCI coordinate moves |
| go depth N | Searches to a maximum depth |
| go movetime MS | Searches within a fixed move-time budget |
| go wtime/btime/winc/binc | Allocates a bounded time slice for the side to move |
| stop | Requests cancellation and returns the last completed/fallback best move |
| quit | Stops work and exits |
| debug / ponderhit / register | Accepted as no-op compatibility commands |

The engine sends info lines with depth, centipawn score, nodes, nodes-per-second, elapsed time, and a one-move principal-variation prefix, followed by bestmove.

## Not implemented yet

Node limits, mate limits, searchmoves restrictions, ponder search, MultiPV, configurable UCI options, and explicit UCI draw-claim commands are not supported. The engine preserves hashes for every position in a supplied `position ... moves ...` sequence and scores a third occurrence reached within a search line as a draw. A FEN-only session can only know history from that FEN onward. The UCI protocol does not provide a command for the engine to claim a draw on the GUI's behalf; the GUI remains responsible for game adjudication.

## Position and move handling

FEN positions are parsed by cwf-core. Every move in a position command is matched against the generated legal move list before it is applied. The engine records the Zobrist hash after the initial position and after each accepted move so search can detect threefold repetition. Coordinate notation includes the promotion suffix q, r, b, or n. Invalid FEN or illegal move sequences are reported as info string errors and do not replace the last accepted position.

## Search lifecycle

Search runs on a worker thread. The protocol loop remains available for isready and stop while the engine is thinking. A stop request sets an atomic cancellation flag; iterative deepening retains the last fully completed iteration and the initial legal fallback.

## Reference

The UCI protocol is a text interface between a chess engine and a graphical user interface. See the [UCI specification](https://backscattering.de/chess/uci/).
