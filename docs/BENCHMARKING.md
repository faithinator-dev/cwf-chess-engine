# Benchmarking

Benchmarks must be repeatable and describe their environment.

## Metrics
- Search: nodes, NPS, completed depth, selective depth when available, elapsed time, principal variation, transposition-table hits/fullness.
- Runtime: startup time, peak memory, transposition-table memory, CPU use.
- Playing strength: wins/draws/losses, color-balanced score, rating estimate with uncertainty when sample size supports it, tactical-suite diagnostics.

## Procedure
1. Record source commit and build profile.
2. Record CPU, core count, RAM, OS, and Rust version.
3. Use the same hardware/configuration for comparisons.
4. Warm up where appropriate and repeat runs.
5. Use fixed positions and limits for search benchmarks.
6. Separate speed tests from playing-strength matches.
7. Preserve raw output and game logs.
8. Qualify comparisons made under different conditions.

## Result template

| Field | Value |
|---|---|
| Date / commit / engine version | |
| Rust version | |
| CPU / RAM / operating system | |
| Build profile and flags | |
| Test suite / positions | |
| Search limit | |
| Runs / games | |
| Nodes / NPS | |
| Time / memory | |
| W-D-L | |
| Notes | |

Never publish performance claims without conditions or Elo claims from a handful of games. Preserve historical baselines.
