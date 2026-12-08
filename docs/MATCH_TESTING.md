# Match Testing

## Purpose

The built-in match runner compares the current CWF Engine search against a prior UCI-compatible CWF binary. It is a diagnostic comparison, not an Elo estimator.

## Reproducible command

On Linux, Windows, or macOS, build both versions and run:

```sh
cargo build --release -p cwf-engine
./target/release/cwf-engine --match /path/to/baseline-cwf-engine 24 4 100
```

Arguments are baseline executable path, an even game count from 2 to 24, search depth (1–8), and maximum plies per game. The runner uses twelve fixed opening lines (Ruy Lopez, Queen's Gambit, English, Réti, Italian, Sicilian, French, Caro-Kann, Slav, King's Indian, Nimzo-Indian, and Scandinavian), playing each line twice with the current engine on opposite colours. It validates every baseline move against the current legal move generator and applies the same referee draw rules to both sides. Games reaching the ply cap are recorded as capped draws.

## CI diagnostic baseline

CI builds the 0.8 baseline from commit `e7beb187673f59acedd2f6f53dcf895f848bfe93` and runs 24 games (twelve openings, both colours) at depth 4 with a 100-ply cap against the current release build.

**Depth-3 diagnostic result (run #223):** current engine 4 wins, baseline 6 wins, 14 draws across 24 games. Current scored 11/24 points (45.8%); baseline scored 13/24 (54.2%).

**Depth-4 diagnostic result (run #229):** current engine 1 win, baseline 2 wins, 21 draws across 24 games. Current scored 11.5/24 points (47.9%); baseline scored 12.5/24 (52.1%). Only three games were decisive, so this is not a statistically reliable strength estimate. The full UCI move transcripts are retained in the [run #229 match artifact](https://github.com/faithinator-dev/cwf-chess-engine/actions/runs/48035504177).

The 24-game depth-4 run retains full UCI move transcripts for every game. The results do not demonstrate a playing-strength improvement over 0.8. Do not publish an Elo claim; inspect the transcripts and repeat the experiment before drawing a strength conclusion.
