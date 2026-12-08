# Match Testing

## Purpose

The built-in match runner compares the current CWF Engine search against a prior UCI-compatible CWF binary. It is a diagnostic comparison, not an Elo estimator.

## Reproducible command

On Linux, Windows, or macOS, build both versions and run:

```sh
cargo build --release -p cwf-engine
./target/release/cwf-engine --match /path/to/baseline-cwf-engine 24 3 100
```

Arguments are baseline executable path, an even game count from 2 to 24, search depth (1–8), and maximum plies per game. The runner uses twelve fixed opening lines (Ruy Lopez, Queen's Gambit, English, Réti, Italian, Sicilian, French, Caro-Kann, Slav, King's Indian, Nimzo-Indian, and Scandinavian), playing each line twice with the current engine on opposite colours. It validates every baseline move against the current legal move generator and applies the same referee draw rules to both sides. Games reaching the ply cap are recorded as capped draws.

## CI diagnostic baseline

CI builds the 0.8 baseline from commit `e7beb187673f59acedd2f6f53dcf895f848bfe93` and runs 24 games (twelve openings, both colours) at depth 3 with a 100-ply cap against the current release build.

**Previous diagnostic result (run #210):** current engine 2 wins, baseline 2 wins, 4 draws. This eight-game result is retained as historical evidence only; it is not the expanded sample.

The 24-game run is a larger diagnostic comparison, not a statistically conclusive strength rating. It uses fixed hardware, depth, openings, a 100-ply cap, and recorded engine commits. Do not publish an Elo claim from this sample alone.
