# Match Testing

## Purpose

The built-in match runner compares the current CWF Engine search against a prior UCI-compatible CWF binary. It is a diagnostic comparison, not an Elo estimator.

## Reproducible command

On Linux, Windows, or macOS, build both versions and run:

```sh
cargo build --release -p cwf-engine
./target/release/cwf-engine --match /path/to/baseline-cwf-engine 8 3 80
```

Arguments are baseline executable path, an even game count of at least two, search depth (1–8), and maximum plies per game. The runner alternates the current engine's colour each game, validates every baseline move against the current legal move generator, and applies the same referee draw rules to both sides. Games reaching the ply cap are recorded as capped draws.

## CI diagnostic baseline

CI builds the 0.8 baseline from commit `e7beb187673f59d69615a37c2c15068865993ffe` and runs eight games at depth 3 with an 80-ply cap against the current release build. Results are uploaded as a temporary artifact.

Eight games are only an initial smoke comparison. They are not enough to establish a reliable strength difference or publish an Elo rating. A stable release still needs a larger, repeated, color-balanced match sample with fixed hardware, time/depth settings, and recorded engine commits.
