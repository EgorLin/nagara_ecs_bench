# Benchmark Results

Raw CSVs and generated reports are produced from a single quiet-host sweep:

```sh
./scripts/run-frameworks-sweep.sh
python3 scripts/report.py results --output results/report
```

This generates `results/report/report.md`, `timings.csv`, `memory.csv`, `leaderboard.csv`, `issues.csv`, and `rounds.csv`.
