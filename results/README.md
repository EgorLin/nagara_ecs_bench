# Benchmark Results

Raw CSVs and generated reports are produced from a single quiet-host sweep:

```sh
./scripts/run-frameworks-sweep.sh
python3 scripts/report.py results --output results/report
```

This generates `results/report/report.md`, `timings.csv`, `memory.csv`, `leaderboard.csv`, `issues.csv`, and `rounds.csv`.

## Provenance policy

Every recorded sweep must pin its inputs (see "Sweep provenance" in `../AGENTS.md`):

- `nagara_ecs` and `nagara_ecs_bench` commits, plus `git status --porcelain` for both worktrees;
- SHA-256 of both `Cargo.lock` files and of the benchmark binary;
- `rustc -Vv`, host/CPU, pinning, governor/turbo, allocator;
- baseline commit and patch for A/B runs.

The `commit` column inside a CSV records the harness commit reported by the binary at run time. It is not, by itself, enough to reproduce a sweep.
