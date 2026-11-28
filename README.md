<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/nagara__ecs-0.1.0-brightgreen?style=for-the-badge" alt="nagara_ecs 0.1.0">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-lightgrey?style=for-the-badge" alt="MIT OR Apache-2.0">
</p>

# nagara_ecs_bench — Cross-Framework Rust ECS Benchmarks

Standalone, reproducible benchmark suite comparing [`nagara_ecs`](https://github.com/EgorLin/nagara_ecs) (`0.1.0`) against `hecs`, `bevy_ecs`, `shipyard`, and `flecs_ecs`. All frameworks are installed automatically via Cargo.

## Compared Frameworks

| Framework | Crate & Version | Role | Storage Model |
|---|---|---|---|
| `nagara_ecs` | `nagara_ecs 0.1.0` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |
| `hecs` | `hecs 0.11.2` | `gate` | Archetype |
| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |
| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |
| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C `flecs`) |

See [`matrix.toml`](matrix.toml) for capability descriptors and [`FAIRNESS.md`](FAIRNESS.md) for the sampling, interleaving, and validity rules.

## Quick Start

```sh
cargo build --release

# Fast probe run (3 samples, 1 warmup, 1 round)
./target/release/nagara_ecs_bench \
  --family iteration \
  --workload read_components \
  --entities 10000 \
  --components 2 \
  --protocol probe

# Pinned gate run on CPU core 2
taskset -c 2 ./target/release/nagara_ecs_bench \
  --family mutation \
  --entities 100000 \
  --core 2 \
  --csv results/mutation.csv \
  --derived results/mutation-derived.csv

# Full quiet-host gate sweep + Markdown/CSV report
./scripts/run-frameworks-sweep.sh
python3 scripts/report.py results --output results/report
```

## Workload Families

| Family | Workloads |
|---|---|
| `creation` | `spawn_empty`, `spawn_bundle`, `spawn_batch` |
| `mutation` | `add_components`, `remove_components`, `add_remove_c2`, `despawn_all_entities` |
| `iteration` | `read_components`, `read_components_block`, `read_fragmented`, `read_fragmented_block`, `read_filtered`, `read_changed`, `unused_query`, `multi_query` |
| `write` | `write_components`, `write_components_block` |
| `parallel` | `par_write_components`, `par_write_heavy`, `par_write_heavy_block`, `par_read_heavy` |
| `lookup` | `random_entity_get` |

Use `--types 64,256,512,1024` on type-lane workloads (`spawn_bundle`, `despawn_all_entities`, `read_components`, `read_components_block`, `write_components`, `write_components_block`, `par_write_heavy`, `par_read_heavy`) to measure scaling across registered component types.

## CLI Options

- `--manifest <path>`: path to matrix manifest (default `matrix.toml`)
- `--family <name>`: `creation | mutation | iteration | write | parallel | lookup`
- `--workload <name>`: single workload inside `--family`
- `--entities <n>`: entities per cell (default `100000`)
- `--components <list>`: comma-separated arities (e.g. `1,2,4,8`)
- `--types <list>`: type-count lane (e.g. `64,256,512,1024`)
- `--layout <name>`: `dense | modular | sparse | random` (for `read_fragmented*`)
- `--density <0.0..=1.0>`: fragmentation density (for `read_fragmented*`)
- `--protocol <gate|probe>`: `gate` (default) or `probe`
- `--arms <list>`: filter arms (e.g. `nagara_ecs,hecs`)
- `--csv <path>`: write 33-column raw per-round CSV
- `--derived <path>`: write per-cell summary CSV
- `--core <n>`: recorded pinned core (default from `matrix.toml`)
- `--list-workloads` / `--print-pinned-core` / `--help`

## Results

Measured on **2026-11-28** (`checklist_revision = v1`, `commit = e6a96d8`, `nagara_ecs 0.1.0`):

- **Host:** Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz (`linux x86_64`), `rustc 1.99.1`, `system` allocator, pinned core `2` for single-core runs
- **Coverage:** `231` cells (`3,465` raw rows), `211` gate-valid, `0` count mismatches (`20` cells marked invalid by instability only)

### Timing Leaderboard by Family & Lane (geometric mean, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/base` | 21 | shipyard (1.000) | hecs (1.084) | nagara_ecs (1.376) | bevy_ecs (2.074) | flecs (4.070) |
| `creation/types` | 12 | shipyard (1.000) | hecs (1.080) | nagara_ecs (1.750) | bevy_ecs (1.959) | flecs (3.213) |
| `iteration/base` | 34 | bevy_ecs (1.000) | nagara_ecs (1.017) | — | — | — |
| `iteration/block` | 15 | flecs (1.000) | nagara_ecs (1.459) | — | — | — |
| `iteration/types` | 12 | nagara_ecs (1.000) | flecs (1.279) | shipyard (1.479) | hecs (2.153) | bevy_ecs (2.469) |
| `iteration/types+block` | 11 | nagara_ecs (1.000) | flecs (2.000) | — | — | — |
| `lookup/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.001) | hecs (1.797) | shipyard (3.686) | flecs (5.776) |
| `mutation/base` | 29 | nagara_ecs (1.000) | hecs (1.793) | shipyard (1.804) | bevy_ecs (3.457) | flecs (5.735) |
| `mutation/types` | 12 | hecs (1.000) | flecs (2.480) | bevy_ecs (3.955) | nagara_ecs (14.089) | shipyard (129.848) |
| `parallel/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.188) | — | — | — |
| `parallel/parallel` | 6 | flecs (1.000) | nagara_ecs (1.000) | bevy_ecs (1.014) | shipyard (1.443) | — |
| `parallel/types+parallel` | 20 | nagara_ecs (1.000) | shipyard (1.223) | flecs (1.302) | bevy_ecs (3.746) | — |
| `write/base` | 8 | flecs (1.000) | hecs (1.243) | bevy_ecs (1.661) | nagara_ecs (1.703) | shipyard (5.430) |
| `write/block` | 3 | nagara_ecs (1.000) | flecs (1.146) | — | — | — |
| `write/types` | 12 | nagara_ecs (1.000) | shipyard (1.109) | flecs (1.115) | hecs (1.860) | bevy_ecs (2.000) |
| `write/types+block` | 10 | nagara_ecs (1.000) | flecs (1.984) | — | — | — |

### Headline `N = 100,000` Timings (`ns/entity`, median of 3 measured rounds, lower is better)

| Workload | `C` | `T` | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|---:|
| `spawn_empty` | 0 | 1 | 20.93 | **13.72** | 59.11 | 14.38 | 34.29 |
| `spawn_batch` | 2 | 1 | 31.73 | 20.27 | 40.43 | **7.04** | 32.40 |
| `add_components` | 2 | 1 | **36.10** | 78.76 | 125.59 | 83.46 | 326.17 |
| `remove_components` | 2 | 1 | **26.99** | 61.94 | 149.25 | 41.09 | 165.96 |
| `add_remove_c2` | 2 | 1 | **65.13** | 129.90 | 232.21 | 102.40 | 485.63 |
| `despawn_all_entities` | 2 | 1 | 26.44 | **16.64** | 60.38 | 56.33 | 52.35 |
| `despawn_all_entities` | 2 | 1024 | 427.84 | **30.49** | 161.61 | 21611.70 | 71.59 |
| `random_entity_get` | 2 | 1 | **18.86** | 32.94 | 24.47 | 56.96 | 94.47 |
| `read_changed` | 2 | 1 | **0.23** | — | 0.68 | — | — |
| `read_components` | 2 | 1 | 1.43 | **1.01** | 1.40 | 5.86 | 1.09 |
| `read_components` | 2 | 1024 | 2.46 | 2.72 | 4.05 | 5.40 | **1.97** |
| `read_components_block` | 2 | 1024 | **1.85** | — | — | — | 2.05 |
| `write_components` | 2 | 1 | 1.45 | 0.81 | 1.18 | 3.77 | **0.48** |
| `write_components_block` | 2 | 1024 | **1.94** | — | — | — | 2.11 |
| `par_write_components` | 2 | 1 | 0.97 | — | **0.95** | 2.56 | 1.15 |
| `par_read_heavy` | 2 | 1024 | **14.18** | — | 61.92 | 15.61 | 15.95 |
| `par_write_heavy` | 2 | 1024 | **15.28** | — | 63.20 | 16.23 | 17.17 |

### Memory & Key Trade-offs

- **Live memory:** `nagara_ecs` has the lowest live heap bytes/entity in **13 of 23** ranked groups on dense workloads; wider type registries (`T=64..1024`) trade higher live bytes for `O(1)` bitmask iteration and parallel scaling.
- **`spawn_batch` semantics:** `nagara_ecs::World::spawn_batch` returns `Vec<Entity>`, whereas `hecs`, `bevy_ecs`, and `shipyard` return lazy iterators consumed via `.count()` (see [`FAIRNESS.md`](FAIRNESS.md)).
- **`flecs` allocator:** `flecs_ecs` uses its bundled C allocator, which is invisible to Rust's `GlobalAlloc` (`n/a` in allocation/memory tables).

Full report and raw/derived CSVs: [`results/report/report.md`](results/report/report.md) ([`timings.csv`](results/report/timings.csv), [`memory.csv`](results/report/memory.csv), [`leaderboard.csv`](results/report/leaderboard.csv), [`issues.csv`](results/report/issues.csv), [`rounds.csv`](results/report/rounds.csv)).

## License

Dual-licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
