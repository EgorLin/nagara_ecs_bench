<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/nagara__ecs-0.1.0-brightgreen?style=for-the-badge" alt="nagara_ecs 0.1.0">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-lightgrey?style=for-the-badge" alt="MIT OR Apache-2.0">
</p>

# nagara_ecs_bench — Cross-Framework Rust ECS Benchmarks

Standalone, reproducible benchmark suite comparing [`nagara_ecs`](https://github.com/EgorLin/nagara_ecs) (`0.1.0`) against [`hecs`](https://github.com/Ralith/hecs), [`bevy_ecs`](https://github.com/bevyengine/bevy), [`shipyard`](https://github.com/leudz/shipyard), and [`flecs_ecs`](https://github.com/Indra-db/Flecs-Rust). All frameworks are installed automatically via Cargo.

## Table of Contents

- [Quick Start & CLI](#quick-start--cli)
- [Compared Frameworks](#compared-frameworks)
- [Leaderboards (Speed & Memory Footprint)](#leaderboards-speed--memory-footprint)
- [Workload Families & Definitions](#workload-families--definitions)
- [Results by Workload](#results-by-workload)
  - [Creation](#creation) · [Mutation](#mutation) · [Iteration](#iteration) · [Write](#write) · [Parallel](#parallel) · [Lookup](#lookup)
- [License](#license)

## Quick Start & CLI

### Prerequisites

- **Rust toolchain `1.95+`** (`rustup update stable`) and **Python 3** (for sweep & report scripts).
- **C compiler + `libclang`** (required by `flecs_ecs_sys` / `bindgen`):
  - **Debian / Ubuntu:** `sudo apt install build-essential clang libclang-dev`
  - **Fedora:** `sudo dnf install clang clang-devel`
  - **macOS:** `xcode-select --install`
  - **Windows:** Visual Studio C++ Build Tools + LLVM (with `LIBCLANG_PATH` set to the LLVM `bin` directory)

### Running Benchmarks

```sh
cargo build --release

# Fast probe run (3 samples, 1 warmup, 1 round)
cargo run --release -- \
  --family iteration \
  --workload read_components \
  --entities 10000 \
  --components 2 \
  --protocol probe

# Full quiet-host sweep + report (works on Linux, macOS, and Windows)
python3 scripts/run_sweep.py --report

# Fast screening sweep across all 22 workloads
python3 scripts/run_sweep.py --protocol probe --output-dir results/probe --report
```

On Linux, `./scripts/run-frameworks-sweep.sh` runs the same 42-step sweep using `taskset` when available; refresh this README from `results/report/` with `python3 scripts/generate_readme.py`.

### CLI Options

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

## Compared Frameworks

| Framework | Crate & Version | Role | Storage Model |
|---|---|---|---|
| `nagara_ecs` | `nagara_ecs 0.1.0` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |
| `hecs` | `hecs 0.11.2` | `gate` | Archetype |
| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |
| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |
| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C `flecs`) |

See [`matrix.toml`](matrix.toml) for capability descriptors and [`FAIRNESS.md`](FAIRNESS.md) for the sampling, interleaving, and validity rules.

## Leaderboards (Speed & Memory Footprint)

- **Run:** `2026-11-28 13:42:42 UTC` · `checklist_revision = v1` · `commit = e6a96d8`
- **Host:** Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz (`linux x86_64`), `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `system` allocator, pinned core `2` for single-core runs
- **Coverage:** `231` cells (`3465` raw rows), `211` gate-valid, `0` count mismatches (`20` cells flagged for instability only)

### How to Read the Leaderboards

- **Lanes:**
  - `base`: standard single-threaded workloads (`T = 1` registered type set).
  - `block`: contiguous block/slice iteration (`nagara_ecs` & `flecs` only).
  - `types`: wide-registry scaling across `T = 64, 256, 512, 1024` distinct registered component types (`C = 2`).
  - `types+block`: contiguous block/slice iteration across `T = 64..1024` registered types.
  - `parallel`: multi-threaded queries across all worker threads (unpinned).
  - `block+parallel`: multi-threaded contiguous block/slice iteration (`nagara_ecs` & `flecs` only).
  - `types+parallel`: multi-threaded queries across `T = 64..1024` registered types.
- **Why some cells show `—` or `n/a`:**
  - `—`: an arm is omitted from a lane when it does not implement every workload in that group, because family leaderboards only rank the **common set of supported arms** across all valid configs in the group (for example, `iteration [base]` includes `read_changed`, which only `nagara_ecs` and `bevy_ecs` support; `block` lanes are supported only by `nagara_ecs` and `flecs`; `parallel` lanes exclude `hecs`). See [Results by Workload](#results-by-workload) to compare all 5 arms on individual workloads.
  - `n/a`: `flecs` uses its bundled C allocator, bypassing Rust's `GlobalAlloc`, so heap allocations and live bytes are not observable and are never treated as `0`.

### Speed Leaderboard by Family & ECS (geometric mean ratio, lower is better)

| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|
| `creation [base]` | 21 | 1.376 | 1.084 | 2.074 | **1.000** | 4.070 |
| `creation [types]` | 12 | 1.750 | 1.080 | 1.959 | **1.000** | 3.213 |
| `mutation [base]` | 29 | **1.000** | 1.793 | 3.457 | 1.804 | 5.735 |
| `mutation [types]` | 12 | 14.089 | **1.000** | 3.955 | 129.848 | 2.480 |
| `iteration [base]` | 34 | 1.017 | — | **1.000** | — | — |
| `iteration [block]` | 15 | 1.459 | — | — | — | **1.000** |
| `iteration [types]` | 12 | **1.000** | 2.153 | 2.469 | 1.479 | 1.279 |
| `iteration [types+block]` | 11 | **1.000** | — | — | — | 2.000 |
| `write [base]` | 8 | 1.703 | 1.243 | 1.661 | 5.430 | **1.000** |
| `write [block]` | 3 | **1.000** | — | — | — | 1.146 |
| `write [types]` | 12 | **1.000** | 1.860 | 2.000 | 1.109 | 1.115 |
| `write [types+block]` | 10 | **1.000** | — | — | — | 1.984 |
| `parallel [parallel]` | 6 | 1.000 | — | 1.014 | 1.443 | **1.000** |
| `parallel [block+parallel]` | 3 | 1.188 | — | — | — | **1.000** |
| `parallel [types+parallel]` | 20 | **1.000** | — | 3.746 | 1.223 | 1.302 |
| `lookup [base]` | 3 | **1.000** | 1.797 | 1.001 | 3.686 | 5.776 |

### Memory Footprint Leaderboard by Family & ECS (live heap `bytes/entity`, geometric mean ratio, lower is better)

`flecs` delegates to its bundled C allocator (`n/a`, excluded from Rust `GlobalAlloc` memory tracking); single-participant block-only lanes are omitted here and kept in [`leaderboard.csv`](results/report/leaderboard.csv).

| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|
| `creation [base]` | 21 | **1.000** | 1.101 | 2.711 | 1.348 | n/a |
| `creation [types]` | 12 | 10.758 | **1.000** | 2.966 | 2.250 | n/a |
| `mutation [base]` | 29 | **1.000** | 1.058 | 3.384 | 1.467 | n/a |
| `mutation [types]` | 12 | 9.760 | **1.000** | 3.315 | 2.064 | n/a |
| `iteration [base]` | 34 | **1.000** | — | 2.635 | — | n/a |
| `iteration [types]` | 12 | 10.713 | **1.000** | 2.954 | 2.240 | n/a |
| `write [base]` | 8 | **1.000** | 1.029 | 2.342 | 1.932 | n/a |
| `write [types]` | 12 | 10.713 | **1.000** | 2.954 | 2.240 | n/a |
| `parallel [parallel]` | 6 | **1.000** | — | 2.976 | 1.982 | n/a |
| `parallel [types+parallel]` | 20 | 4.121 | — | 1.041 | **1.000** | n/a |
| `lookup [base]` | 3 | **1.000** | 1.104 | 2.397 | 1.622 | n/a |

### Key Trade-offs

- **Live memory:** `nagara_ecs` has the lowest live heap bytes/entity in **13 of 23** ranked groups on dense workloads; wider type registries (`T=64..1024`) trade higher live bytes for `O(1)` bitmask iteration and parallel scaling.
- **`spawn_batch` semantics:** `nagara_ecs::World::spawn_batch` returns `Vec<Entity>`, whereas `hecs`, `bevy_ecs`, and `shipyard` return lazy iterators consumed via `.count()` (see [`FAIRNESS.md`](FAIRNESS.md)).
- **`flecs` allocator:** `flecs_ecs` uses its bundled C allocator, which is invisible to Rust's `GlobalAlloc` (`n/a` in allocation/memory tables).

Full report and raw/derived CSVs: [`results/report/report.md`](results/report/report.md) ([`timings.csv`](results/report/timings.csv), [`memory.csv`](results/report/memory.csv), [`leaderboard.csv`](results/report/leaderboard.csv), [`issues.csv`](results/report/issues.csv), [`rounds.csv`](results/report/rounds.csv)).

## Workload Families & Definitions

- **`creation` (Creation):** Entity allocation and initial component population from an empty world.
- **`mutation` (Mutation):** Structural transitions: adding components, removing components, churn, and full entity teardown.
- **`iteration` (Iteration):** Read-only query scan throughput across dense, fragmented, filtered, changed, empty, and multi-query patterns.
- **`write` (Write):** Single-threaded mutable query throughput updating component payloads in place.
- **`parallel` (Parallel):** Multi-threaded query scaling across all available worker threads (unpinned).
- **`lookup` (Lookup):** Random-access component lookup by entity handle in shuffled order.

| Family | Workload | Axes | What is measured |
|---|---|---|---|
| `creation` | [`spawn_empty`](#spawn_empty) | `N` | Spawn `N` empty entities with zero components. |
| `creation` | [`spawn_bundle`](#spawn_bundle) | `N`, `C`, `T` | Spawn `N` entities one-by-one with a `C`-component bundle (`T=1` or across `T` registered types). |
| `creation` | [`spawn_batch`](#spawn_batch) | `N`, `C` | Batch-spawn `N` entities with `C` components in a single batch call. |
| `mutation` | [`add_components`](#add_components) | `N`, `C` | Add `C` components one-by-one to `N` existing empty entities. |
| `mutation` | [`remove_components`](#remove_components) | `N`, `C` | Remove `C` components one-by-one from `N` entities. |
| `mutation` | [`add_remove_c2`](#add_remove_c2) | `N` | Add `C1` then remove `C1` on `N` entities carrying `C0` (structural churn). |
| `mutation` | [`despawn_all_entities`](#despawn_all_entities) | `N`, `T` | Despawn all `N` entities one-by-one (`T=1` or spread across `T` registered types). |
| `iteration` | [`read_components`](#read_components) | `N`, `C`, `T` | Read-only per-entity scan of `C` components across `N` entities (`T=1` or `T` types). |
| `iteration` | [`read_components_block`](#read_components_block) | `N`, `T` | Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`). |
| `iteration` | [`read_fragmented`](#read_fragmented) | `N`, `layout` | Read-only scan of 2 components under `dense`, `modular`, `sparse`, and `random` presence. |
| `iteration` | [`read_fragmented_block`](#read_fragmented_block) | `N`, `layout` | Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`). |
| `iteration` | [`read_filtered`](#read_filtered) | `N` | Read 2 components filtered with `Without<C2>` (every second entity excluded). |
| `iteration` | [`read_changed`](#read_changed) | `N` | Read entities matching `Changed<C0>` where 10% of 64-slot blocks are modified (`nagara_ecs` & `bevy_ecs`). |
| `iteration` | [`unused_query`](#unused_query) | `N` | Execute a prepared query whose target component is absent from all `N` entities. |
| `iteration` | [`multi_query`](#multi_query) | `N` | Run three prepared queries sequentially (`C0`, `C1`, and `(C0, C1)`) over `N` entities. |
| `write` | [`write_components`](#write_components) | `N`, `C`, `T` | Single-threaded mutable per-entity scan updating `C0` from `C1..` (`T=1` or `T` types). |
| `write` | [`write_components_block`](#write_components_block) | `N`, `T` | Single-threaded mutable block/slice scan updating `C0` (`nagara_ecs` & `flecs`). |
| `parallel` | [`par_write_components`](#par_write_components) | `N` | Parallel mutable query updating `C0` across `N` entities (`hecs` unsupported). |
| `parallel` | [`par_write_heavy`](#par_write_heavy) | `N`, `T` | Parallel mutable query with compute-heavy per-entity math (`T=1` or `T` types; `hecs` unsupported). |
| `parallel` | [`par_write_heavy_block`](#par_write_heavy_block) | `N` | Parallel mutable block/slice scan with heavy per-entity math (`nagara_ecs` & `flecs`). |
| `parallel` | [`par_read_heavy`](#par_read_heavy) | `N`, `T` | Parallel read-only reduction with heavy per-entity math (`T=1` or `T` types; `hecs` unsupported). |
| `lookup` | [`random_entity_get`](#random_entity_get) | `N` | Random-order single-entity component lookup across all `N` live entities. |

## Results by Workload

Values are median **`ns/entity`** across 3 measured rounds (after 1 discarded warmup round; lower is better). **Bold** marks the fastest gate-valid arm per row; `*` marks cells flagged for instability; `—` means unsupported by that arm.

### Creation

Entity allocation and initial component population from an empty world.

#### `spawn_empty`

Spawn `N` empty entities with zero components.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 15.75 | **14.47** | 34.39 | 15.34 | 36.53 |
| 10,000 | 16.04 | **14.40** | 51.49 | 15.06 | 41.55 |
| 100,000 | 20.93 | **13.72** | 59.11 | 14.38 | 34.29 |

#### `spawn_bundle`

Spawn `N` entities one-by-one with a `C`-component bundle (`T=1` or across `T` registered types).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 1 | 35.88 | **22.03** | 46.85 | 36.10 | 238.85 |
| 1,000 | 1 | 2 | 45.79 | **33.35** | 51.89 | 60.78 | 430.75 |
| 1,000 | 1 | 4 | 65.37 | **53.67** | 62.53 | 108.03 | 791.09 |
| 1,000 | 1 | 8 | 118.32 | 107.39 | **86.90** | 203.27 | 1773.72 |
| 1,000 | 64 | 2 | **110.22** | 190.26 | 374.46 | 216.71 | 798.57 |
| 1,000 | 256 | 2 | 854.85 | 454.22 | 810.02 | **305.12** | 1244.77 |
| 1,000 | 512 | 2 | 1231.83 | 682.24 | 2015.33 | **280.43** | 1512.70 |
| 1,000 | 1024 | 2 | 1546.34 | 1126.34 | 5660.48 | **215.57** | 2142.07 |
| 10,000 | 1 | 1 | 36.21 | **21.48** | 65.18 | 35.98 | 191.21 |
| 10,000 | 1 | 2 | 45.82 | **32.32** | 76.29 | 58.90 | 375.23 |
| 10,000 | 1 | 4 | 64.13 | **54.02** | 93.22 | 128.58 | 746.69 |
| 10,000 | 1 | 8 | **116.71** | 136.53 | 140.45 | 254.31 | 1663.56 |
| 10,000 | 64 | 2 | **129.65** | 141.91 | 208.55 | 188.49 | 592.83 |
| 10,000 | 256 | 2 | 384.40 | **228.21** | 345.90 | 285.76 | 673.99 |
| 10,000 | 512 | 2 | 424.51 | **258.70** | 449.94 | 322.25 | 742.37 |
| 10,000 | 1024 | 2 | 489.80 | **335.68** | 689.96 | 387.61 | 850.36 |
| 100,000 | 1 | 1 | 40.45 | **20.89** | 65.63 | 35.86 | 183.13 |
| 100,000 | 1 | 2 | 49.94* | 50.21* | 78.47* | 77.93* | 365.44* |
| 100,000 | 1 | 4 | **67.96** | 78.46 | 99.58 | 136.89 | 738.61 |
| 100,000 | 1 | 8 | 141.58* | 146.66* | 165.96* | 267.77* | 1655.90* |
| 100,000 | 64 | 2 | 179.91 | **134.18** | 171.72 | 169.56 | 572.38 |
| 100,000 | 256 | 2 | 576.71 | **211.95** | 252.37 | 254.02 | 633.34 |
| 100,000 | 512 | 2 | 631.77 | **219.69** | 286.36 | 285.40 | 656.39 |
| 100,000 | 1024 | 2 | 745.99 | **238.75** | 365.33 | 334.87 | 682.95 |

#### `spawn_batch`

Batch-spawn `N` entities with `C` components in a single batch call.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 20.24 | 11.95 | 18.87 | **3.31** | 52.21 |
| 1,000 | 2 | 28.15* | 20.12* | 22.68* | 7.47* | 75.67* |
| 1,000 | 4 | 42.98 | 39.88 | 30.39 | **14.67** | 119.19 |
| 1,000 | 8 | 73.90* | 91.88* | 47.74* | 27.96* | 155.65* |
| 10,000 | 1 | 19.86* | 11.64* | 32.69* | 3.35* | 29.37* |
| 10,000 | 2 | 27.57 | 20.23 | 21.32 | **7.19** | 25.36 |
| 10,000 | 4 | 42.18 | 39.57 | 28.32 | **13.29** | 35.33 |
| 10,000 | 8 | 71.81 | 90.08 | 74.11 | **52.56** | 88.86 |
| 100,000 | 1 | 24.08 | 11.65 | 32.68 | **3.29** | 30.56 |
| 100,000 | 2 | 31.73 | 20.27 | 40.43 | **7.04** | 32.40 |
| 100,000 | 4 | 46.13 | **39.26** | 64.59 | 40.09 | 50.12 |
| 100,000 | 8 | 75.76* | 90.14* | 43.75* | 30.22* | 27.27* |

### Mutation

Structural transitions: adding components, removing components, churn, and full entity teardown.

#### `add_components`

Add `C` components one-by-one to `N` existing empty entities.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | **19.88** | 30.48 | 51.03 | 34.17 | 205.37 |
| 1,000 | 2 | **36.67** | 69.27 | 105.46 | 72.62 | 392.38 |
| 1,000 | 4 | **72.96** | 212.78 | 240.04 | 140.85 | 775.94 |
| 1,000 | 8 | **149.29** | 805.75 | 581.43 | 296.40 | 1782.27 |
| 10,000 | 1 | **18.66** | 30.10 | 61.33 | 33.37 | 166.30 |
| 10,000 | 2 | **36.21** | 69.06 | 115.47 | 66.40 | 334.38 |
| 10,000 | 4 | **72.24** | 228.78 | 257.31 | 155.41 | 708.47 |
| 10,000 | 8 | **148.11** | 854.75 | 617.41 | 339.60 | 1646.02 |
| 100,000 | 1 | **18.52** | 28.95 | 64.46 | 32.49 | 161.06 |
| 100,000 | 2 | **36.10** | 78.76 | 125.59 | 83.46 | 326.17 |
| 100,000 | 4 | **72.13** | 232.70 | 268.52 | 165.04 | 702.94 |
| 100,000 | 8 | **151.54** | 840.32 | 619.81 | 344.89 | 1633.84 |

#### `remove_components`

Remove `C` components one-by-one from `N` entities.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | **13.27** | 26.90 | 60.76 | 20.17 | 77.17 |
| 1,000 | 2 | **27.12** | 61.65 | 123.64 | 41.46 | 176.24 |
| 1,000 | 4 | **55.86** | 171.93 | 277.90 | 83.22 | 416.07 |
| 1,000 | 8 | **113.97** | 572.08 | 686.14 | 178.12 | 1042.89 |
| 10,000 | 1 | **13.28** | 26.77 | 73.37 | 20.24 | 80.62 |
| 10,000 | 2 | 26.52* | 61.75* | 152.84* | 41.33* | 175.50* |
| 10,000 | 4 | **54.84** | 175.56 | 318.28 | 87.76 | 403.59 |
| 10,000 | 8 | **111.64** | 575.89 | 742.02 | 181.17 | 1036.83 |
| 100,000 | 1 | **13.37** | 27.11 | 75.68 | 20.48 | 72.03 |
| 100,000 | 2 | **26.99** | 61.94 | 149.25 | 41.09 | 165.96 |
| 100,000 | 4 | **53.99** | 171.15 | 324.41 | 89.84 | 398.45 |
| 100,000 | 8 | **112.33** | 573.16 | 746.20 | 196.76 | 1008.70 |

#### `add_remove_c2`

Add `C1` then remove `C1` on `N` entities carrying `C0` (structural churn).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **65.28** | 131.12 | 223.68 | 105.14 | 539.27 |
| 10,000 | **65.05** | 129.91 | 231.17 | 103.37 | 483.04 |
| 100,000 | **65.13** | 129.90 | 232.21 | 102.40 | 485.63 |

#### `despawn_all_entities`

Despawn all `N` entities one-by-one (`T=1` or spread across `T` registered types).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 26.62 | **17.25** | 45.60 | 55.53 | 51.34 |
| 1,000 | 64 | 378.80 | **21.09** | 78.41 | 438.89 | 54.66 |
| 1,000 | 256 | 306.53 | **24.66** | 82.83 | 2181.53 | 55.65 |
| 1,000 | 512 | 341.93 | **24.69** | 73.77 | 5645.15 | 57.72 |
| 1,000 | 1024 | 395.06 | **34.49** | 179.69 | 19771.42 | 51.34 |
| 10,000 | 1 | 26.62 | **16.65** | 64.52 | 56.03 | 53.15 |
| 10,000 | 64 | 374.43 | **21.33** | 70.33 | 480.37 | 70.64 |
| 10,000 | 256 | 311.76 | **25.50** | 84.23 | 2126.28 | 74.95 |
| 10,000 | 512 | 346.66 | **25.70** | 89.95 | 5828.24 | 74.51 |
| 10,000 | 1024 | 413.26 | **28.10** | 115.44 | 20928.35 | 73.32 |
| 100,000 | 1 | 26.44 | **16.64** | 60.38 | 56.33 | 52.35 |
| 100,000 | 64 | 382.72 | **21.95** | 92.27 | 552.44 | 60.40 |
| 100,000 | 256 | 353.90 | **27.30** | 128.88 | 2307.71 | 66.77 |
| 100,000 | 512 | 388.42 | **30.26** | 139.04 | 5959.25 | 69.13 |
| 100,000 | 1024 | 427.84 | **30.49** | 161.61 | 21611.70 | 71.59 |

### Iteration

Read-only query scan throughput across dense, fragmented, filtered, changed, empty, and multi-query patterns.

#### `read_components`

Read-only per-entity scan of `C` components across `N` entities (`T=1` or `T` types).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 1 | 1.63 | **1.29** | 1.56 | 1.58 | 1.81 |
| 1,000 | 1 | 2 | 1.60 | 1.32 | **1.31** | 5.81 | 1.94 |
| 1,000 | 1 | 4 | 2.36 | **1.63** | 2.07 | 6.73 | 1.99 |
| 1,000 | 1 | 8 | 4.08 | **2.28** | 3.58 | 14.97 | 2.81 |
| 1,000 | 64 | 2 | **2.16** | 5.58 | 4.88 | 2.84 | 3.70 |
| 1,000 | 256 | 2 | **2.58** | 18.94 | 12.33 | 2.97 | 11.48 |
| 1,000 | 512 | 2 | 4.13 | 38.18 | 27.30 | **2.98** | 21.76 |
| 1,000 | 1024 | 2 | 4.49 | 108.03 | 133.46 | **3.01** | 45.68 |
| 10,000 | 1 | 1 | 1.47 | **1.04** | 1.52 | 1.52 | 1.10 |
| 10,000 | 1 | 2 | 1.44 | **1.04** | 1.28 | 5.73 | 1.11 |
| 10,000 | 1 | 4 | 2.23 | 1.35 | 2.04 | 6.71 | **1.14** |
| 10,000 | 1 | 8 | 3.93 | 2.38 | 4.27 | 15.99 | **1.82** |
| 10,000 | 64 | 2 | 1.18 | 1.35 | 1.70 | 2.64 | **0.71** |
| 10,000 | 256 | 2 | 2.25 | 2.95 | 2.82 | 2.77 | **1.74** |
| 10,000 | 512 | 2 | **2.32** | 5.12 | 5.77 | 3.26 | 2.73 |
| 10,000 | 1024 | 2 | **2.42** | 11.36 | 14.21 | 4.33 | 5.41 |
| 100,000 | 1 | 1 | 1.46 | **1.01** | 1.52 | 1.51 | 1.02 |
| 100,000 | 1 | 2 | 1.43 | **1.01** | 1.40 | 5.86 | 1.09 |
| 100,000 | 1 | 4 | 2.30 | 1.45 | 2.27 | 7.62 | **1.26** |
| 100,000 | 1 | 8 | 4.78 | 3.00 | 5.31 | 20.03 | **2.83** |
| 100,000 | 64 | 2 | 2.41 | 0.88 | 1.57 | 5.02 | **0.52** |
| 100,000 | 256 | 2 | 2.45 | 1.21 | 1.98 | 5.35 | **1.00** |
| 100,000 | 512 | 2 | 2.47 | 1.89 | 2.58 | 5.39 | **1.33** |
| 100,000 | 1024 | 2 | 2.46 | 2.72 | 4.05 | 5.40 | **1.97** |

#### `read_components_block`

Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | **1.25** | — | — | — | 1.90 |
| 1,000 | 64 | **1.43** | — | — | — | 4.14 |
| 1,000 | 256 | **2.11** | — | — | — | 12.90 |
| 1,000 | 512 | **3.34** | — | — | — | 24.37 |
| 1,000 | 1024 | **3.72** | — | — | — | 50.78 |
| 10,000 | 1 | 1.13 | — | — | — | **1.10** |
| 10,000 | 64 | **0.68** | — | — | — | 0.73 |
| 10,000 | 256 | 1.55* | — | — | — | 2.60* |
| 10,000 | 512 | **1.64** | — | — | — | 3.09 |
| 10,000 | 1024 | **1.78** | — | — | — | 6.09 |
| 100,000 | 1 | 1.13 | — | — | — | **1.10** |
| 100,000 | 64 | 1.51 | — | — | — | **0.58** |
| 100,000 | 256 | 1.87 | — | — | — | **1.03** |
| 100,000 | 512 | 1.87 | — | — | — | **1.36** |
| 100,000 | 1024 | **1.85** | — | — | — | 2.05 |

#### `read_fragmented`

Read-only scan of 2 components under `dense`, `modular`, `sparse`, and `random` presence.

| Entities | Layout | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---|---:|---:|---:|---:|---:|
| 1,000 | `dense` | 1.83 | **1.27** | 1.56 | 6.28 | 1.89 |
| 1,000 | `modular` | 2.04 | **0.78** | 0.81 | 3.30 | 1.35 |
| 1,000 | `random` | 1.20* | 0.50* | 0.43* | 2.85* | 1.10* |
| 1,000 | `sparse` | 2.08 | **0.77** | 0.82 | 3.39 | 1.35 |
| 10,000 | `dense` | 1.66 | **1.04** | 1.52 | 6.18 | 1.10 |
| 10,000 | `modular` | 1.99 | **0.54** | 0.77 | 3.24 | 0.60 |
| 10,000 | `random` | 1.20 | **0.28** | 0.39 | 4.42 | 0.34 |
| 10,000 | `sparse` | 2.00 | **0.53** | 0.76 | 3.24 | 0.59 |
| 100,000 | `dense` | 1.66 | **1.01** | 1.64 | 6.31 | 1.09 |
| 100,000 | `modular` | 1.98 | **0.51** | 0.78 | 3.25 | 0.52 |
| 100,000 | `random` | 1.23 | **0.26** | 0.39 | 4.69 | 0.27 |
| 100,000 | `sparse` | 2.02 | **0.51** | 0.77 | 3.25 | 0.53 |

#### `read_fragmented_block`

Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`).

| Entities | Layout | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---|---:|---:|---:|---:|---:|
| 1,000 | `dense` | **1.24** | — | — | — | 1.87 |
| 1,000 | `modular` | 2.92 | — | — | — | **1.36** |
| 1,000 | `random` | 1.28 | — | — | — | **1.10** |
| 1,000 | `sparse` | 1.66 | — | — | — | **1.37** |
| 10,000 | `dense` | 1.14 | — | — | — | **1.10** |
| 10,000 | `modular` | 2.84 | — | — | — | **0.59** |
| 10,000 | `random` | 1.55 | — | — | — | **0.34** |
| 10,000 | `sparse` | 2.63 | — | — | — | **0.59** |
| 100,000 | `dense` | 1.12 | — | — | — | **1.09** |
| 100,000 | `modular` | 2.83 | — | — | — | **0.52** |
| 100,000 | `random` | 1.66 | — | — | — | **0.28** |
| 100,000 | `sparse` | 2.88 | — | — | — | **0.54** |

#### `read_filtered`

Read 2 components filtered with `Without<C2>` (every second entity excluded).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 2.09 | **0.78** | 0.81 | 2.98 | 1.38 |
| 10,000 | 2.05 | **0.54** | 0.77 | 2.83 | 0.60 |
| 100,000 | 2.07 | **0.51** | 0.84 | 3.26 | 0.58 |

#### `read_changed`

Read entities matching `Changed<C0>` where 10% of 64-slot blocks are modified (`nagara_ecs` & `bevy_ecs`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **0.37** | — | 0.75 | — | — |
| 10,000 | **0.24** | — | 0.66 | — | — |
| 100,000 | **0.23** | — | 0.68 | — | — |

#### `unused_query`

Execute a prepared query whose target component is absent from all `N` entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.0730* | 0.17* | 0.0310* | 0.20* | 0.55* |
| 10,000 | **0.0079** | 0.0196 | 0.0106 | 0.0236 | 0.0560 |
| 100,000 | **0.0009** | 0.0037 | 0.0038 | 0.0036 | 0.0076 |

#### `multi_query`

Run three prepared queries sequentially (`C0`, `C1`, and `(C0, C1)`) over `N` entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 4.64 | 7.44 | **3.61** | 7.67 | 4.46 |
| 10,000 | 4.22 | 6.86 | 3.54 | 7.65 | **3.18** |
| 100,000 | 4.22 | 6.85 | 3.76 | 7.86 | **3.11** |

### Write

Single-threaded mutable query throughput updating component payloads in place.

#### `write_components`

Single-threaded mutable per-entity scan updating `C0` from `C1..` (`T=1` or `T` types).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 2 | 1.59 | **1.05** | 1.08 | 3.68 | 1.28 |
| 1,000 | 1 | 4 | 2.14 | **1.42** | 1.90 | 6.71 | 1.64 |
| 1,000 | 1 | 8 | 4.01 | **3.51** | 4.82 | 14.73 | 3.85 |
| 1,000 | 64 | 2 | 2.72 | 5.81 | 4.86 | **2.42** | 3.92 |
| 1,000 | 256 | 2 | 3.63 | 20.01 | 12.67 | **2.54** | 12.03 |
| 1,000 | 512 | 2 | 5.00 | 38.68 | 27.50 | **2.58** | 22.69 |
| 1,000 | 1024 | 2 | 5.37 | 108.42 | 167.88 | **2.56** | 47.86 |
| 10,000 | 1 | 2 | 1.46 | 0.80 | 1.04 | 3.61 | **0.46** |
| 10,000 | 1 | 4 | 2.02 | 1.37 | 1.87 | 7.00 | **0.75** |
| 10,000 | 1 | 8 | 3.84 | 3.98 | 5.64 | 15.65 | **2.85** |
| 10,000 | 64 | 2 | 1.65 | 1.39 | 1.30 | 2.30 | **0.73** |
| 10,000 | 256 | 2 | 2.57 | 3.03 | 2.62 | 2.47 | **1.83** |
| 10,000 | 512 | 2 | **2.66** | 5.45 | 5.56 | 2.98 | 2.90 |
| 10,000 | 1024 | 2 | **2.80** | 11.72 | 15.58 | 3.98 | 5.59 |
| 100,000 | 1 | 2 | 1.45 | 0.81 | 1.18 | 3.77 | **0.48** |
| 100,000 | 1 | 4 | 2.12* | 1.43* | 2.19* | 7.72* | 0.87* |
| 100,000 | 1 | 8 | 4.64 | 4.48 | 6.53 | 20.06 | **3.82** |
| 100,000 | 64 | 2 | 2.78 | 0.97 | 1.32 | 4.70 | **0.60** |
| 100,000 | 256 | 2 | 2.84 | 1.26 | 1.88 | 5.18 | **1.04** |
| 100,000 | 512 | 2 | 2.86 | 2.02 | 2.53 | 5.20 | **1.38** |
| 100,000 | 1024 | 2 | 2.82 | 2.81 | 4.12 | 5.27 | **2.05** |

#### `write_components_block`

Single-threaded mutable block/slice scan updating `C0` (`nagara_ecs` & `flecs`).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | **0.59** | — | — | — | 1.29 |
| 1,000 | 64 | **1.78** | — | — | — | 4.21 |
| 1,000 | 256 | **2.25** | — | — | — | 13.42 |
| 1,000 | 512 | **4.11** | — | — | — | 25.43 |
| 1,000 | 1024 | **4.47** | — | — | — | 52.23 |
| 10,000 | 1 | 0.56 | — | — | — | **0.46** |
| 10,000 | 64 | 0.76* | — | — | — | 0.78* |
| 10,000 | 256 | 1.58* | — | — | — | 2.15* |
| 10,000 | 512 | **1.71** | — | — | — | 3.14 |
| 10,000 | 1024 | **1.84** | — | — | — | 6.18 |
| 100,000 | 1 | 0.58 | — | — | — | **0.48** |
| 100,000 | 64 | 1.57 | — | — | — | **0.59** |
| 100,000 | 256 | 1.96 | — | — | — | **1.01** |
| 100,000 | 512 | 1.97 | — | — | — | **1.43** |
| 100,000 | 1024 | **1.94** | — | — | — | 2.11 |

### Parallel

Multi-threaded query scaling across all available worker threads (unpinned).

#### `par_write_components`

Parallel mutable query updating `C0` across `N` entities (`hecs` unsupported).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.93* | — | 8.49* | 63.12* | 89.00* |
| 10,000 | 7.41* | — | 1.30* | 7.36* | 8.77* |
| 100,000 | 0.97 | — | **0.95** | 2.56 | 1.15 |

#### `par_write_heavy`

Parallel mutable query with compute-heavy per-entity math (`T=1` or `T` types; `hecs` unsupported).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 152.52* | — | 89.30* | 94.68* | 106.88* |
| 1,000 | 64 | **90.89** | — | 176.80 | 109.99 | 112.35 |
| 1,000 | 256 | 92.17* | — | 659.97* | 115.23* | 146.57* |
| 1,000 | 512 | 91.89* | — | 756.25* | 116.84* | 193.24* |
| 1,000 | 1024 | **94.40** | — | 845.52 | 142.00 | 205.07 |
| 10,000 | 1 | 33.53 | — | 42.43 | 39.88 | **31.53** |
| 10,000 | 64 | **23.60** | — | 35.25 | 27.38 | 24.63 |
| 10,000 | 256 | 22.03* | — | 161.06* | 26.44* | 29.12* |
| 10,000 | 512 | **24.59** | — | 260.51 | 29.04 | 36.71 |
| 10,000 | 1024 | **24.73** | — | 422.76 | 31.00 | 41.45 |
| 100,000 | 1 | 27.02 | — | 30.49 | 31.08 | **25.51** |
| 100,000 | 64 | **14.92** | — | 16.22 | 16.23 | 14.93 |
| 100,000 | 256 | **15.07** | — | 20.17 | 16.13 | 15.24 |
| 100,000 | 512 | **15.09** | — | 29.07 | 16.29 | 16.37 |
| 100,000 | 1024 | **15.28** | — | 63.20 | 16.23 | 17.17 |

#### `par_write_heavy_block`

Parallel mutable block/slice scan with heavy per-entity math (`nagara_ecs` & `flecs`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 150.74 | — | — | — | **107.65** |
| 10,000 | 32.51 | — | — | — | **30.52** |
| 100,000 | 25.39 | — | — | — | **22.56** |

#### `par_read_heavy`

Parallel read-only reduction with heavy per-entity math (`T=1` or `T` types; `hecs` unsupported).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 151.38 | — | **91.17** | 109.82 | 110.48 |
| 1,000 | 64 | **84.41** | — | 188.37 | 115.52 | 112.25 |
| 1,000 | 256 | **85.31** | — | 660.12 | 135.23 | 141.37 |
| 1,000 | 512 | 86.36* | — | 803.22* | 140.15* | 184.36* |
| 1,000 | 1024 | **87.22** | — | 848.74 | 143.86 | 207.90 |
| 10,000 | 1 | **34.70** | — | 41.77 | 41.54 | 36.04 |
| 10,000 | 64 | **20.18** | — | 34.88 | 27.37 | 22.72 |
| 10,000 | 256 | **21.43** | — | 151.21 | 26.54 | 26.93 |
| 10,000 | 512 | **22.01** | — | 265.60 | 26.05 | 32.37 |
| 10,000 | 1024 | **22.80** | — | 423.03 | 30.59 | 39.67 |
| 100,000 | 1 | **25.34** | — | 26.53 | 27.24 | 25.59 |
| 100,000 | 64 | **14.02** | — | 15.81 | 15.57 | 14.05 |
| 100,000 | 256 | 14.12 | — | 19.87 | 15.57 | **14.08** |
| 100,000 | 512 | **14.33** | — | 29.87 | 15.57 | 14.92 |
| 100,000 | 1024 | **14.18** | — | 61.92 | 15.61 | 15.95 |

### Lookup

Random-access component lookup by entity handle in shuffled order.

#### `random_entity_get`

Random-order single-entity component lookup across all `N` live entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 11.09 | 20.42 | **8.08** | 47.93 | 69.42 |
| 10,000 | **12.65** | 22.77 | 13.35 | 48.45 | 77.58 |
| 100,000 | **18.86** | 32.94 | 24.47 | 56.96 | 94.47 |

## License

Dual-licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
