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

Run `./scripts/run-frameworks-sweep.sh` on a quiet host and generate [`results/README.md`](results/README.md) summaries with:

```sh
python3 scripts/report.py results --output results/report
```

## License

Dual-licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
