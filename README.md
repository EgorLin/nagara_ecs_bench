<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="Version 0.1.0">
  <img src="https://img.shields.io/badge/nagara__ecs-0.2.0-brightgreen?style=for-the-badge" alt="nagara_ecs 0.2.0">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-lightgrey?style=for-the-badge" alt="MIT OR Apache-2.0">
</p>

# nagara_ecs_bench — Cross-Framework Rust ECS Benchmarks

Standalone, reproducible benchmark suite comparing [`nagara_ecs`](https://github.com/EgorLin/nagara_ecs) (`0.2.0`) against [`hecs`](https://github.com/Ralith/hecs), [`bevy_ecs`](https://github.com/bevyengine/bevy), [`shipyard`](https://github.com/leudz/shipyard), and [`flecs_ecs`](https://github.com/Indra-db/Flecs-Rust). All frameworks are installed automatically via Cargo.

[Leaderboards](#leaderboards) · [Results by Workload](#results-by-workload) · [Running Benchmarks](#running-benchmarks) · [Methodology](FAIRNESS.md)

## Compared Frameworks

| Framework | Crate & Version | Role | Storage Model |
|---|---|---|---|
| `nagara_ecs` | `nagara_ecs 0.2.0` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |
| `hecs` | `hecs 0.11.2` | `gate` | Archetype |
| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |
| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |
| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C `flecs`) |

See [`matrix.toml`](matrix.toml) for capability descriptors and [`FAIRNESS.md`](FAIRNESS.md) for the sampling, interleaving, and validity rules.

## Leaderboards

- **Host:** Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz (`linux x86_64`), `rustc 1.99.1 (58cf8f9c3 2026-10-13) (Fedora 1.99.1-2.fc44)`, `system` allocator, pinned core `2` for single-core runs
- **Coverage:** `246` measured cells (`3690` raw rows), `228` gate-valid, `0` count mismatches (`18` cells flagged for instability only)

Lower is better (`1.00` = fastest / smallest); visual bars are capped at `6x`; `—` means unsupported.

### Speed Leaderboard

![Speed Leaderboard](assets/charts/speed_leaderboard.svg)

<details>
<summary>View Speed Leaderboard table (geometric mean ratio)</summary>

| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|
| `creation [base]` | 25 | 1.183 | **1.000** | 1.798 | 1.041 | 5.412 |
| `creation [types]` | 12 | 1.962 | 1.126 | 2.063 | **1.000** | 3.346 |
| `mutation [base]` | 26 | **1.000** | 2.294 | 3.484 | 1.417 | 7.289 |
| `despawn [base]` | 6 | **1.000** | 1.252 | 4.276 | 4.390 | 5.398 |
| `despawn [types]` | 12 | 4.349 | **1.000** | 3.986 | 126.948 | 2.333 |
| `read [base]` | 12 | 1.277 | 1.123 | 1.128 | 3.294 | **1.000** |
| `read [block]` | 3 | **1.000** | — | — | — | 1.163 |
| `read [types]` | 11 | **1.000** | 1.647 | 1.792 | 1.522 | 1.058 |
| `read [types+block]` | 12 | **1.000** | — | — | — | 2.531 |
| `write [base]` | 9 | 1.922 | 1.540 | 1.658 | 7.980 | **1.000** |
| `write [block]` | 3 | **1.000** | — | — | — | 1.226 |
| `write [types]` | 11 | **1.000** | 2.640 | 2.728 | 1.344 | 1.605 |
| `write [types+block]` | 12 | **1.000** | — | — | — | 2.528 |
| `query [base]` | 23 | 1.543 | 1.534 | **1.000** | 3.054 | 1.652 |
| `query [block]` | 12 | 2.152 | — | — | — | **1.000** |
| `tracking [base]` | 2 | **1.000** | — | 3.117 | — | — |
| `structural_iter [base]` | 2 | 5.449 | **1.000** | 2.066 | 2.452 | 2.482 |
| `parallel [parallel]` | 6 | 1.219 | — | **1.000** | 1.600 | 1.285 |
| `parallel [block+parallel]` | 3 | 1.252 | — | — | — | **1.000** |
| `parallel [types+parallel]` | 20 | **1.000** | — | 3.696 | 1.258 | 1.389 |
| `lookup [base]` | 6 | **1.000** | 1.448 | 1.017 | 2.873 | 4.543 |

</details>

### Memory Footprint Leaderboard

![Memory Footprint Leaderboard](assets/charts/memory_leaderboard.svg)

<details>
<summary>View Memory Footprint table (live heap bytes/entity)</summary>

| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|
| `creation [base]` | 25 | **1.000** | 1.029 | 2.484 | 1.384 | 6.615 |
| `creation [types]` | 12 | 10.843 | **1.000** | 2.966 | 2.250 | 2.604 |
| `mutation [base]` | 26 | 1.020 | **1.000** | 3.236 | 1.381 | 6.913 |
| `despawn [base]` | 6 | **1.000** | 1.054 | 3.126 | 1.607 | 7.192 |
| `despawn [types]` | 12 | 9.837 | **1.000** | 3.315 | 2.064 | 2.413 |
| `read [base]` | 12 | **1.000** | 1.019 | 2.353 | 1.716 | 6.131 |
| `read [block]` | 3 | **1.000** | — | — | — | 7.193 |
| `read [types]` | 11 | 11.880 | **1.000** | 2.820 | 2.770 | 2.726 |
| `read [types+block]` | 12 | 4.164 | — | — | — | **1.000** |
| `write [base]` | 9 | 1.000 | **1.000** | 2.265 | 1.881 | 5.441 |
| `write [block]` | 3 | **1.000** | — | — | — | 7.193 |
| `write [types]` | 11 | 10.831 | **1.000** | 3.012 | 2.022 | 2.671 |
| `write [types+block]` | 12 | 4.164 | — | — | — | **1.000** |
| `query [base]` | 23 | 1.038 | **1.000** | 2.402 | 1.479 | 8.447 |
| `query [block]` | 12 | **1.000** | — | — | — | 6.975 |
| `tracking [base]` | 2 | **1.000** | — | 2.855 | — | — |
| `structural_iter [base]` | 2 | **1.000** | 1.361 | 3.224 | 2.047 | 3.918 |
| `parallel [parallel]` | 6 | **1.000** | — | 3.089 | 2.047 | 3.775 |
| `parallel [block+parallel]` | 3 | **1.000** | — | — | — | 7.524 |
| `parallel [types+parallel]` | 20 | 4.525 | — | 1.139 | **1.000** | 1.019 |
| `lookup [base]` | 6 | **1.000** | 1.029 | 2.233 | 1.512 | 6.386 |

</details>

<details>
<summary>How to read lanes, symbols &amp; trade-offs</summary>

- **Lanes:**
  - `base`: standard single-threaded workloads (`C` component types in a single dense/sparse archetype; `—` in `Types (T)` means standard lane).
  - `block`: contiguous block/slice iteration (`nagara_ecs` & `flecs` only).
  - `types`: wide-registry scaling across `T = 64, 256, 512, 1024` distinct registered component types (`C = 2`).
  - `types+block`: contiguous block/slice iteration across `T = 64..1024` registered types.
  - `parallel`: multi-threaded queries across all worker threads (unpinned).
  - `block+parallel`: multi-threaded contiguous block/slice iteration (`nagara_ecs` & `flecs` only).
  - `types+parallel`: multi-threaded queries across `T = 64..1024` registered types.
- **Live memory:** `nagara_ecs` achieves the lowest live heap bytes/entity across dense workloads; wider type registries (`T=64..1024`) trade higher live bytes for `O(1)` bitmask iteration and parallel scaling.
- **`flecs` allocator:** `flecs_ecs` C allocations are routed through `ecs_os_api` into `CountingAllocator` with exact requested-byte accounting (excluding internal size headers). `flecs_ecs::World::new()` with default features initializes ~1.81 MB of built-in C modules/metadata per world, which dominates `live_bytes/entity` at `N=1,000` and amortizes at `N=100,000`.
- **Full CSVs:** [`results/report/report.md`](results/report/report.md) ([`timings.csv`](results/report/timings.csv), [`memory.csv`](results/report/memory.csv), [`leaderboard.csv`](results/report/leaderboard.csv), [`issues.csv`](results/report/issues.csv), [`rounds.csv`](results/report/rounds.csv)).

</details>

## Results by Workload

Values are median **`ns/entity`** across 3 measured rounds (after 1 discarded warmup round; lower is better). **Bold** marks the fastest gate-valid arm per row; `*` marks cells flagged for instability; `—` means unsupported.

<details>
<summary><strong>Creation</strong> — <code>spawn_empty</code>, <code>spawn_bundle</code>, <code>spawn_batch</code>, <code>spawn_mixed</code></summary>

Entity allocation and initial component population from an empty world.

![Creation Benchmarks](assets/charts/family_creation.svg)

<details>
<summary>View exact ns/entity tables (4 workloads)</summary>

#### `spawn_empty`

Spawn `N` empty entities with zero components.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 16.12 | 14.53 | 34.91 | **14.28** | 36.42 |
| 10,000 | 16.11 | **13.82** | 57.87 | 14.38 | 40.64 |
| 100,000 | 16.23 | **13.40** | 59.35 | 14.02 | 33.78 |

#### `spawn_bundle`

Spawn `N` entities one-by-one with a `C`-component bundle (standard or across `T` registered types).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 1 | 42.22 | **22.27** | 47.46 | 34.38 | 226.18 |
| 1,000 | — | 2 | 48.66 | **32.38** | 51.48 | 57.20 | 416.71 |
| 1,000 | — | 4 | 71.24 | **53.90** | 62.68 | 99.86 | 828.25 |
| 1,000 | — | 8 | 125.44 | 105.64 | **87.83** | 190.36 | 1761.95 |
| 1,000 | 64 | 2 | **137.97** | 193.15 | 383.60 | 205.58 | 807.63 |
| 1,000 | 256 | 2 | 938.76 | 458.65 | 723.66 | **299.89** | 1257.91 |
| 1,000 | 512 | 2 | 1411.15 | 685.24 | 1974.42 | **280.30** | 1546.32 |
| 1,000 | 1024 | 2 | 1863.98 | 1127.42 | 5619.59 | **230.22** | 2231.26 |
| 10,000 | — | 1 | 41.05 | **21.93** | 70.33 | 34.40 | 193.30 |
| 10,000 | — | 2 | 47.75* | 32.57* | 78.33* | 71.10* | 361.25* |
| 10,000 | — | 4 | **69.85** | 70.10 | 102.29 | 124.20 | 759.07 |
| 10,000 | — | 8 | **122.23** | 149.95 | 149.83 | 240.71 | 1694.40 |
| 10,000 | 64 | 2 | 146.09 | **141.74** | 214.61 | 169.16 | 589.26 |
| 10,000 | 256 | 2 | 411.04 | **227.95** | 367.33 | 263.68 | 677.97 |
| 10,000 | 512 | 2 | 460.11 | **266.43** | 461.02 | 308.61 | 751.05 |
| 10,000 | 1024 | 2 | 542.68 | **348.88** | 721.88 | 384.74 | 868.55 |
| 100,000 | — | 1 | 41.49 | **21.22** | 66.30 | 33.97 | 183.63 |
| 100,000 | — | 2 | 47.57 | **31.43** | 78.74 | 74.68 | 367.36 |
| 100,000 | — | 4 | **69.73** | 78.39 | 102.93 | 131.50 | 738.46 |
| 100,000 | — | 8 | **143.42** | 147.27 | 165.46 | 254.18 | 1678.08 |
| 100,000 | 64 | 2 | 181.17 | **133.33** | 177.63 | 162.08 | 585.78 |
| 100,000 | 256 | 2 | 588.63 | **210.46** | 276.40 | 247.59 | 636.10 |
| 100,000 | 512 | 2 | 640.47 | **229.19** | 300.85 | 279.54 | 667.08 |
| 100,000 | 1024 | 2 | 764.71 | **257.78** | 405.53 | 343.19 | 703.24 |

#### `spawn_batch`

Batch-spawn `N` entities with `C` components in a single batch call.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 11.93 | 11.98 | 19.34 | **3.40** | 53.28 |
| 1,000 | 2 | 19.95 | 20.42 | 23.04 | **8.41** | 62.57 |
| 1,000 | 4 | 33.14 | 42.19 | 30.99 | **13.71** | 92.66 |
| 1,000 | 8 | 60.82 | 89.28 | 50.09 | **28.83** | 173.61 |
| 10,000 | 1 | 11.02 | 11.47 | 29.80 | **3.39** | 29.61 |
| 10,000 | 2 | 17.50 | 20.05 | 36.16 | **8.06** | 35.14 |
| 10,000 | 4 | **29.25** | 41.58 | 51.67 | 32.83 | 60.14 |
| 10,000 | 8 | 53.14* | 88.13* | 73.36* | 66.71* | 52.64* |
| 100,000 | 1 | 10.83 | 11.65 | 32.90 | **3.28** | 28.06 |
| 100,000 | 2 | 17.05 | 19.89 | 40.78 | **7.97** | 35.76 |
| 100,000 | 4 | 28.67* | 40.80* | 28.70* | 15.05* | 17.33* |
| 100,000 | 8 | 52.70* | 88.55* | 45.70* | 30.11* | 26.80* |

#### `spawn_mixed`

Spawn `N` entities rotating 4 distinct component shapes (`(C0, C1)`, `(C0, C1, C2)`, `(C0, C2, C3)`, `(C0..C3)`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 68.30* | 44.73* | 75.90* | 82.94* | 603.92* |
| 10,000 | 66.01 | **42.96** | 55.05 | 75.82 | 555.04 |
| 100,000 | 66.05 | **43.49** | 56.33 | 78.99 | 535.05 |

</details>

</details>

<details>
<summary><strong>Mutation</strong> — <code>add_components</code>, <code>remove_components</code>, <code>add_remove_c2</code></summary>

Per-entity structural transitions: adding and removing components.

![Mutation Benchmarks](assets/charts/family_mutation.svg)

<details>
<summary>View exact ns/entity tables (3 workloads)</summary>

#### `add_components`

Add `C` components one-by-one to `N` existing empty entities.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | **20.04** | 33.59 | 49.98 | 31.78 | 205.55 |
| 1,000 | 2 | **40.49** | 77.93 | 103.07 | 64.03 | 386.98 |
| 1,000 | 4 | **81.49** | 237.30 | 238.83 | 131.17 | 786.69 |
| 1,000 | 8 | **168.99** | 847.68 | 577.17 | 280.02 | 1804.66 |
| 10,000 | 1 | **19.94** | 30.02 | 60.64 | 31.38 | 165.60 |
| 10,000 | 2 | **39.76** | 69.83 | 117.64 | 78.37 | 337.56 |
| 10,000 | 4 | **80.65** | 228.54 | 257.02 | 151.58 | 715.93 |
| 10,000 | 8 | **168.00** | 820.58 | 609.31 | 321.51 | 1675.73 |
| 100,000 | 1 | **19.85** | 28.39 | 66.71 | 30.65 | 160.76 |
| 100,000 | 2 | **39.82** | 67.39 | 124.78 | 78.42 | 330.09 |
| 100,000 | 4 | **80.36** | 234.48 | 269.26 | 162.01 | 708.47 |
| 100,000 | 8 | **167.71** | 846.14 | 611.64 | 300.97 | 1634.20 |

#### `remove_components`

Remove `C` components one-by-one from `N` entities.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | **16.82** | 27.27 | 57.50 | 19.42 | 73.52 |
| 1,000 | 2 | **32.81** | 62.96 | 117.63 | 37.52 | 176.33 |
| 1,000 | 4 | **64.80** | 176.70 | 262.26 | 77.57 | 415.74 |
| 1,000 | 8 | **126.83** | 595.12 | 654.53 | 167.14 | 1049.88 |
| 10,000 | 1 | **16.71** | 27.03 | 71.14 | 19.13 | 80.25 |
| 10,000 | 2 | 32.61* | 62.98* | 147.38* | 38.74* | 171.63* |
| 10,000 | 4 | **65.07** | 176.56 | 303.21 | 78.83 | 395.75 |
| 10,000 | 8 | **129.19** | 585.44 | 738.68 | 159.75 | 1017.69 |
| 100,000 | 1 | **16.83** | 27.18 | 73.54 | 20.31 | 72.43 |
| 100,000 | 2 | **32.63** | 63.92 | 144.60 | 40.03 | 166.48 |
| 100,000 | 4 | **64.97** | 175.83 | 307.76 | 84.98 | 396.13 |
| 100,000 | 8 | **128.29** | 593.12 | 721.06 | 183.68 | 1013.27 |

#### `add_remove_c2`

Add `C1` then remove `C1` on `N` entities carrying `C0` (structural churn).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **72.18** | 142.00 | 214.46 | 95.69 | 573.10 |
| 10,000 | **71.83** | 132.42 | 218.48 | 95.03 | 488.33 |
| 100,000 | **72.11** | 132.09 | 219.44 | 94.90 | 488.29 |

</details>

</details>

<details>
<summary><strong>Despawn</strong> — <code>despawn_all_entities</code>, <code>despawn_filtered_50pct</code></summary>

Full-world and filtered entity teardown.

![Despawn Benchmarks](assets/charts/family_despawn.svg)

<details>
<summary>View exact ns/entity tables (2 workloads)</summary>

#### `despawn_all_entities`

Despawn all `N` entities one-by-one (standard or spread across `T` registered types).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 30.28 | **16.64** | 46.27 | 56.55 | 52.44 |
| 1,000 | 64 | 57.52 | **21.31** | 81.50 | 436.45 | 55.41 |
| 1,000 | 256 | 88.63 | **24.48** | 84.61 | 2155.72 | 56.15 |
| 1,000 | 512 | 123.77 | **24.75** | 76.19 | 5697.28 | 58.57 |
| 1,000 | 1024 | 190.85 | **36.62** | 183.70 | 19461.12 | 53.66 |
| 10,000 | — | 30.18 | **16.33** | 56.78 | 55.75 | 53.50 |
| 10,000 | 64 | 56.14 | **21.56** | 71.75 | 470.48 | 57.60 |
| 10,000 | 256 | 109.68 | **25.40** | 85.70 | 2298.06 | 62.29 |
| 10,000 | 512 | 133.36 | **25.88** | 91.46 | 5815.46 | 62.04 |
| 10,000 | 1024 | 180.99 | **28.96** | 118.23 | 20202.05 | 60.50 |
| 100,000 | — | 30.17 | **16.32** | 67.37 | 57.11 | 53.87 |
| 100,000 | 64 | 69.73 | **22.66** | 95.59 | 547.58 | 62.45 |
| 100,000 | 256 | 143.10 | **28.31** | 134.74 | 2350.16 | 70.56 |
| 100,000 | 512 | 167.20 | **31.68** | 144.29 | 5978.37 | 73.66 |
| 100,000 | 1024 | 185.44 | **31.35** | 167.50 | 21019.40 | 74.86 |

#### `despawn_filtered_50pct`

Despawn the 50% of entities carrying `C2` (`Query::despawn_batch` on `nagara_ecs`, ID-collect or `defer` on comparators).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **3.90** | 10.99 | 27.96 | 36.23 | 60.13 |
| 10,000 | **3.51** | 10.12 | 41.29 | 36.97 | 59.71 |
| 100,000 | **3.46** | 10.14 | 40.61 | 38.58 | 58.89 |

</details>

</details>

<details>
<summary><strong>Read</strong> — <code>read_components</code>, <code>read_components_block</code></summary>

Linear read-only component scan throughput across dense and wide-type worlds.

![Read Benchmarks](assets/charts/family_read.svg)

<details>
<summary>View exact ns/entity tables (2 workloads)</summary>

#### `read_components`

Read-only per-entity scan of `C` components across `N` entities (standard or `T` types).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 1 | 1.57 | 1.30 | **1.05** | 1.11 | 1.83 |
| 1,000 | — | 2 | 1.57 | 1.80 | **1.25** | 5.87 | 1.92 |
| 1,000 | — | 4 | 1.84 | **1.54** | 2.08 | 7.15 | 2.00 |
| 1,000 | — | 8 | 3.64 | 3.68 | 3.14 | 14.98 | **2.81** |
| 1,000 | 64 | 2 | **1.82** | 5.51 | 4.87 | 2.87 | 3.76 |
| 1,000 | 256 | 2 | **2.40** | 19.31 | 12.11 | 3.03 | 11.78 |
| 1,000 | 512 | 2 | **2.64** | 38.28 | 27.86 | 3.05 | 22.33 |
| 1,000 | 1024 | 2 | 2.90* | 110.48* | 131.29* | 3.27* | 50.26* |
| 10,000 | — | 1 | 1.47 | 1.04 | 1.02 | **1.02** | 1.09 |
| 10,000 | — | 2 | 1.46 | 1.55 | 1.19 | 5.79 | **1.10** |
| 10,000 | — | 4 | 1.81 | 1.29 | 2.03 | 6.97 | **1.15** |
| 10,000 | — | 8 | 3.58 | 3.96 | 3.59 | 16.11 | **1.80** |
| 10,000 | 64 | 2 | 1.61 | 1.34 | 1.49 | 2.64 | **0.75** |
| 10,000 | 256 | 2 | 2.50 | 2.91 | 2.79 | 2.89 | **1.84** |
| 10,000 | 512 | 2 | **2.62** | 5.19 | 5.98 | 3.40 | 2.99 |
| 10,000 | 1024 | 2 | **2.73** | 11.52 | 15.20 | 4.54 | 5.77 |
| 100,000 | — | 1 | 1.47 | 1.01 | 1.03 | **1.01** | 1.03 |
| 100,000 | — | 2 | 1.48 | 1.58 | 1.31 | 6.08 | **1.12** |
| 100,000 | — | 4 | 2.10 | 1.44 | 2.30 | 7.95 | **1.35** |
| 100,000 | — | 8 | 4.97 | 4.47 | 5.02 | 20.07 | **3.57** |
| 100,000 | 64 | 2 | 2.88 | 0.92 | 1.38 | 5.07 | **0.61** |
| 100,000 | 256 | 2 | 3.00 | 1.25 | 1.83 | 5.33 | **1.13** |
| 100,000 | 512 | 2 | 2.98 | 2.00 | 2.47 | 5.41 | **1.42** |
| 100,000 | 1024 | 2 | 2.96 | 2.75 | 4.05 | 5.45 | **2.02** |

#### `read_components_block`

Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | **1.20** | — | — | — | 1.96 |
| 1,000 | 64 | **0.74** | — | — | — | 4.01 |
| 1,000 | 256 | **0.95** | — | — | — | 13.02 |
| 1,000 | 512 | **1.42** | — | — | — | 24.50 |
| 1,000 | 1024 | **1.73** | — | — | — | 50.36 |
| 10,000 | — | 1.13 | — | — | — | **1.11** |
| 10,000 | 64 | **0.67** | — | — | — | 0.80 |
| 10,000 | 256 | **1.52** | — | — | — | 1.97 |
| 10,000 | 512 | **1.59** | — | — | — | 3.27 |
| 10,000 | 1024 | **1.76** | — | — | — | 6.09 |
| 100,000 | — | 1.14 | — | — | — | **1.12** |
| 100,000 | 64 | 1.58 | — | — | — | **0.68** |
| 100,000 | 256 | 2.02 | — | — | — | **1.06** |
| 100,000 | 512 | 2.02 | — | — | — | **1.41** |
| 100,000 | 1024 | **1.96** | — | — | — | 2.09 |

</details>

</details>

<details>
<summary><strong>Write</strong> — <code>write_components</code>, <code>write_components_block</code></summary>

Single-threaded mutable query throughput updating component payloads in place.

![Write Benchmarks](assets/charts/family_write.svg)

<details>
<summary>View exact ns/entity tables (2 workloads)</summary>

#### `write_components`

Mutable per-entity scan updating `C0` in place (`a.0[0] += ...`).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 2 | 1.55 | 1.07 | **0.94** | 6.00 | 1.29 |
| 1,000 | — | 4 | 1.86 | **1.58** | 1.60 | 7.64 | 1.60 |
| 1,000 | — | 8 | 3.40 | 3.46 | 3.38 | 15.14 | **2.20** |
| 1,000 | 64 | 2 | **1.76** | 5.85 | 4.80 | 2.59 | 4.00 |
| 1,000 | 256 | 2 | **2.39** | 19.70 | 12.84 | 2.74 | 12.23 |
| 1,000 | 512 | 2 | 2.88 | 38.68 | 28.75 | **2.80** | 23.00 |
| 1,000 | 1024 | 2 | 3.13 | 113.14 | 167.62 | **3.12** | 49.25 |
| 10,000 | — | 2 | 1.48 | 0.81 | 0.91 | 5.89 | **0.46** |
| 10,000 | — | 4 | 1.81 | 1.54 | 1.56 | 7.57 | **0.74** |
| 10,000 | — | 8 | 3.32 | 3.94 | 4.15 | 15.68 | **1.23** |
| 10,000 | 64 | 2 | 1.55 | 1.39 | 1.30 | 2.36 | **0.77** |
| 10,000 | 256 | 2 | 2.47 | 3.03 | 2.61 | 2.64 | **1.86** |
| 10,000 | 512 | 2 | **2.62** | 5.39 | 5.64 | 3.15 | 3.08 |
| 10,000 | 1024 | 2 | **2.74** | 12.16 | 15.71 | 4.24 | 5.95 |
| 100,000 | — | 2 | 1.49 | 0.85 | 1.07 | 6.11 | **0.53** |
| 100,000 | — | 4 | 2.05 | 1.65 | 1.97 | 8.54 | **1.03** |
| 100,000 | — | 8 | 4.73 | 4.51 | 5.53 | 19.48 | **3.55** |
| 100,000 | 64 | 2 | 2.93* | 1.00* | 1.40* | 4.91* | 0.84* |
| 100,000 | 256 | 2 | 3.07 | 1.35 | 1.93 | 5.14 | **1.17** |
| 100,000 | 512 | 2 | 3.10 | 2.36 | 2.70 | 5.35 | **1.59** |
| 100,000 | 1024 | 2 | 3.05 | 2.89 | 4.20 | 5.39 | **2.13** |

#### `write_components_block`

Mutable contiguous block/slice scan updating `C0` (`nagara_ecs` & `flecs`).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | **0.54** | — | — | — | 1.33 |
| 1,000 | 64 | **0.77** | — | — | — | 4.31 |
| 1,000 | 256 | **1.24** | — | — | — | 13.61 |
| 1,000 | 512 | **1.60** | — | — | — | 25.94 |
| 1,000 | 1024 | **1.73** | — | — | — | 54.81 |
| 10,000 | — | 0.55 | — | — | — | **0.47** |
| 10,000 | 64 | **0.67** | — | — | — | 0.81 |
| 10,000 | 256 | **1.50** | — | — | — | 2.05 |
| 10,000 | 512 | **1.59** | — | — | — | 3.44 |
| 10,000 | 1024 | **1.73** | — | — | — | 6.37 |
| 100,000 | — | 0.60 | — | — | — | **0.53** |
| 100,000 | 64 | 1.63 | — | — | — | **0.73** |
| 100,000 | 256 | 2.15 | — | — | — | **1.15** |
| 100,000 | 512 | 2.12 | — | — | — | **1.49** |
| 100,000 | 1024 | **2.07** | — | — | — | 2.14 |

</details>

</details>

<details>
<summary><strong>Query</strong> — <code>read_fragmented</code>, <code>read_fragmented_block</code>, <code>read_filtered</code>, <code>read_optional</code>, <code>unused_query</code>, <code>multi_query</code></summary>

Selective, fragmented, optional, multi-query, and empty-match traversal patterns.

![Query Benchmarks](assets/charts/family_query.svg)

<details>
<summary>View exact ns/entity tables (6 workloads)</summary>

#### `read_fragmented`

Read-only scan of 2 components under `dense`, `modular`, `sparse`, and `random` presence.

| Entities | Layout | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---|---:|---:|---:|---:|---:|
| 1,000 | `dense` | 1.57 | 1.29 | **1.05** | 5.74 | 1.86 |
| 1,000 | `modular` | 1.33 | 0.74 | **0.57** | 3.32 | 1.35 |
| 1,000 | `random` | 0.76 | 0.49 | **0.31** | 2.52 | 1.10 |
| 1,000 | `sparse` | 1.32 | 0.76 | **0.57** | 3.41 | 1.36 |
| 10,000 | `dense` | 1.46 | 1.04 | **1.03** | 5.66 | 1.11 |
| 10,000 | `modular` | 1.25 | 0.53 | **0.52** | 3.23 | 0.60 |
| 10,000 | `random` | 0.79 | 0.28 | **0.26** | 4.22 | 0.34 |
| 10,000 | `sparse` | 1.29 | 0.53 | **0.52** | 3.24 | 0.59 |
| 100,000 | `dense` | 1.47 | **1.05** | 1.16 | 5.82 | 1.15 |
| 100,000 | `modular` | 1.28 | **0.51** | 0.55 | 3.27 | 0.54 |
| 100,000 | `random` | 0.87 | **0.26** | 0.27 | 4.50 | 0.29 |
| 100,000 | `sparse` | 1.35 | **0.51** | 0.56 | 3.31 | 0.56 |

#### `read_fragmented_block`

Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`).

| Entities | Layout | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---|---:|---:|---:|---:|---:|
| 1,000 | `dense` | **1.20** | — | — | — | 1.88 |
| 1,000 | `modular` | 2.59 | — | — | — | **1.38** |
| 1,000 | `random` | 1.12 | — | — | — | **1.12** |
| 1,000 | `sparse` | 1.50 | — | — | — | **1.38** |
| 10,000 | `dense` | 1.13 | — | — | — | **1.10** |
| 10,000 | `modular` | 2.53 | — | — | — | **0.60** |
| 10,000 | `random` | 1.27 | — | — | — | **0.34** |
| 10,000 | `sparse` | 2.07 | — | — | — | **0.59** |
| 100,000 | `dense` | 1.16 | — | — | — | **1.12** |
| 100,000 | `modular` | 2.55 | — | — | — | **0.54** |
| 100,000 | `random` | 1.61 | — | — | — | **0.29** |
| 100,000 | `sparse` | 2.66 | — | — | — | **0.55** |

#### `read_filtered`

Read-only scan of `(C0, C1)` excluding entities carrying `C2` (50% decoy).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 1.38 | 0.78 | **0.56** | 3.13 | 1.41 |
| 10,000 | 1.30 | 0.54 | **0.52** | 2.97 | 0.60 |
| 100,000 | 1.33 | **0.51** | 0.59 | 3.47 | 0.60 |

#### `read_optional`

Read-only scan of `(C0, Option<&C1>)` where `C1` is present on 50% of entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 2.49 | 2.57 | 2.33 | **1.79** | 2.00 |
| 10,000 | 2.40 | 2.30 | 2.27 | 1.75 | **1.12** |
| 100,000 | 2.42 | 2.27 | 2.31 | 1.82 | **1.07** |

#### `unused_query`

Prepared query matching 0 entities (`C0` with absent `C7`) over `N` live entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.0600 | 0.17 | **0.0320** | 0.20 | 0.57 |
| 10,000 | **0.0080** | 0.0218 | 0.0120 | 0.0230 | 0.0587 |
| 100,000 | 0.0008* | 0.0034* | 0.0040* | 0.0038* | 0.0121* |

#### `multi_query`

Three sequential queries per pass (`C0`, `C1`, and `(C0, C1)`) over `N` entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 4.56 | 7.42 | **3.11** | 7.65 | 4.52 |
| 10,000 | 4.40 | 6.92 | **3.04** | 7.66 | 3.18 |
| 100,000 | 4.41 | 6.87 | 3.32 | 7.91 | **3.16** |

</details>

</details>

<details>
<summary><strong>Tracking</strong> — <code>read_changed</code></summary>

Opt-in change-detection query filtering (`Changed<T>`).

![Tracking Benchmarks](assets/charts/family_tracking.svg)

<details>
<summary>View exact ns/entity tables (1 workload)</summary>

#### `read_changed`

Read-only scan filtered by `Changed<C0>` with 10% of 64-slot blocks modified.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.35* | — | 1.29* | — | — |
| 10,000 | **0.23** | — | 0.71 | — | — |
| 100,000 | **0.23** | — | 0.75 | — | — |

</details>

</details>

<details>
<summary><strong>Structural Iteration</strong> — <code>iter_despawn_10pct</code></summary>

Iterating entities while performing mid-loop structural mutations (`despawn`).

![Structural Iteration Benchmarks](assets/charts/family_structural_iter.svg)

<details>
<summary>View exact ns/entity tables (1 workload)</summary>

#### `iter_despawn_10pct`

Iterate `(C0, C1)`, despawning 10% of matching entities and mutating survivors (`Query::entities` on `nagara_ecs`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 29.98* | 6.03* | 11.48* | 13.26* | 18.02* |
| 10,000 | 29.72 | **5.51** | 10.46 | 13.26 | 12.65 |
| 100,000 | 30.49 | **5.66** | 12.73 | 13.70 | 14.82 |

</details>

</details>

<details>
<summary><strong>Parallel</strong> — <code>par_write_components</code>, <code>par_write_heavy</code>, <code>par_write_heavy_block</code>, <code>par_read_heavy</code></summary>

Multi-threaded query scaling across all available worker threads (unpinned).

![Parallel Benchmarks](assets/charts/family_parallel.svg)

<details>
<summary>View exact ns/entity tables (4 workloads)</summary>

#### `par_write_components`

Multi-threaded mutable update of `(C0, C1)` across all worker threads.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.63* | — | 7.21* | 40.96* | 86.92* |
| 10,000 | 7.20 | — | **1.32** | 9.60 | 8.48 |
| 100,000 | 0.91 | — | **0.91** | 2.33 | 1.43 |

#### `par_write_heavy`

Multi-threaded compute-heavy mutable update across `N` entities.

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 157.41* | — | 75.35* | 87.10* | 107.29* |
| 1,000 | 64 | **85.14** | — | 193.14 | 116.01 | 117.08 |
| 1,000 | 256 | 85.78* | — | 742.49* | 114.74* | 152.38* |
| 1,000 | 512 | 86.64* | — | 666.44* | 132.34* | 189.93* |
| 1,000 | 1024 | **87.16** | — | 849.61 | 145.28 | 248.08 |
| 10,000 | — | 34.26 | — | 43.16 | 39.41 | **30.16** |
| 10,000 | 64 | **21.56** | — | 41.20 | 30.19 | 29.58 |
| 10,000 | 256 | **24.23** | — | 145.50 | 32.93 | 33.61 |
| 10,000 | 512 | **24.45** | — | 255.27 | 34.76 | 43.11 |
| 10,000 | 1024 | **24.99** | — | 407.76 | 36.21 | 48.72 |
| 100,000 | — | 27.64 | — | 28.50 | 29.04 | **22.94** |
| 100,000 | 64 | **15.41** | — | 21.42 | 21.58 | 19.93 |
| 100,000 | 256 | **15.75** | — | 24.45 | 21.50 | 20.41 |
| 100,000 | 512 | **15.54** | — | 31.72 | 21.78 | 21.60 |
| 100,000 | 1024 | **15.63** | — | 62.18 | 21.66 | 22.89 |

#### `par_write_heavy_block`

Multi-threaded compute-heavy contiguous block write (`nagara_ecs` & `flecs`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 157.30 | — | — | — | **107.02** |
| 10,000 | 33.69 | — | — | — | **30.10** |
| 100,000 | 26.91 | — | — | — | **22.50** |

#### `par_read_heavy`

Multi-threaded compute-heavy read reduction across `N` entities.

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 163.16* | — | 87.69* | 94.97* | 110.62* |
| 1,000 | 64 | 133.73 | — | 193.17 | 117.57 | **116.48** |
| 1,000 | 256 | 134.32* | — | 719.26* | 140.84* | 159.45* |
| 1,000 | 512 | **135.12** | — | 685.73 | 140.58 | 202.16 |
| 1,000 | 1024 | **135.35** | — | 827.26 | 147.55 | 254.30 |
| 10,000 | — | 34.85 | — | 43.30 | 39.67 | **34.82** |
| 10,000 | 64 | **26.11** | — | 39.36 | 33.27 | 28.31 |
| 10,000 | 256 | **27.60** | — | 146.76 | 31.92 | 32.82 |
| 10,000 | 512 | **28.42** | — | 263.32 | 35.09 | 40.76 |
| 10,000 | 1024 | **29.40** | — | 412.24 | 36.42 | 45.69 |
| 100,000 | — | 27.86 | — | 28.63 | 29.32 | **27.49** |
| 100,000 | 64 | 19.80* | — | 21.30* | 21.61* | 19.56* |
| 100,000 | 256 | 20.25 | — | 24.39 | 21.77 | **19.88** |
| 100,000 | 512 | **19.86** | — | 31.49 | 21.67 | 20.78 |
| 100,000 | 1024 | **19.86** | — | 60.67 | 21.76 | 22.16 |

</details>

</details>

<details>
<summary><strong>Lookup</strong> — <code>random_entity_get</code>, <code>random_entity_write</code></summary>

Random-access component read and write by entity handle in shuffled order.

![Lookup Benchmarks](assets/charts/family_lookup.svg)

<details>
<summary>View exact ns/entity tables (2 workloads)</summary>

#### `random_entity_get`

Random-access `C0` read by `Entity` handle in deterministic shuffled order.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 11.55 | 20.43 | **7.50** | 48.02 | 64.75 |
| 10,000 | 13.78 | 23.19 | **12.47** | 48.62 | 73.71 |
| 100,000 | **19.96** | 33.96 | 23.80 | 59.08 | 94.00 |

#### `random_entity_write`

Random-access `C0` mutable update by `Entity` handle in deterministic shuffled order.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 19.49 | 19.96 | **14.63** | 43.86 | 68.41 |
| 10,000 | **17.70** | 22.44 | 23.08 | 44.35 | 76.06 |
| 100,000 | **23.81** | 32.67 | 37.50 | 53.58 | 96.99 |

</details>

</details>

## Running Benchmarks

```sh
cargo build --release

# Fast probe run (3 samples, 1 warmup, 1 round)
cargo run --release -- --family read --workload read_components --entities 10000 --components 2 --protocol probe

# Full quiet-host sweep + report (Linux, macOS, Windows)
python3 scripts/run_sweep.py --report

# Refresh README and SVG charts from results/report/
python3 scripts/generate_readme.py
```

<details>
<summary>Prerequisites &amp; CLI options</summary>

### Prerequisites

- **Rust toolchain `1.95+`** (`rustup update stable`) and **Python 3** (for sweep & report scripts).
- **C compiler + `libclang`** (required by `flecs_ecs_sys` / `bindgen`):
  - **Debian / Ubuntu:** `sudo apt install build-essential clang libclang-dev`
  - **Fedora:** `sudo dnf install clang clang-devel`
  - **macOS:** `xcode-select --install`
  - **Windows:** Visual Studio C++ Build Tools + LLVM (with `LIBCLANG_PATH` set to the LLVM `bin` directory)

### CLI Options

- `--manifest <path>`: path to matrix manifest (default `matrix.toml`)
- `--family <name>`: `creation | mutation | despawn | read | write | query | tracking | structural_iter | parallel | lookup`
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

</details>

<details>
<summary>Workload definitions (27 workloads across 10 families)</summary>

- **`creation` (Creation):** Entity allocation and initial component population from an empty world.
- **`mutation` (Mutation):** Per-entity structural transitions: adding and removing components.
- **`despawn` (Despawn):** Full-world and filtered entity teardown.
- **`read` (Read):** Linear read-only component scan throughput across dense and wide-type worlds.
- **`write` (Write):** Single-threaded mutable query throughput updating component payloads in place.
- **`query` (Query):** Selective, fragmented, optional, multi-query, and empty-match traversal patterns.
- **`tracking` (Tracking):** Opt-in change-detection query filtering (`Changed<T>`).
- **`structural_iter` (Structural Iteration):** Iterating entities while performing mid-loop structural mutations (`despawn`).
- **`parallel` (Parallel):** Multi-threaded query scaling across all available worker threads (unpinned).
- **`lookup` (Lookup):** Random-access component read and write by entity handle in shuffled order.

| Family | Workload | Axes | What is measured |
|---|---|---|---|
| `creation` | `spawn_empty` | `N` | Spawn `N` empty entities with zero components. |
| `creation` | `spawn_bundle` | `N`, `C`, `T` | Spawn `N` entities one-by-one with a `C`-component bundle (standard or across `T` registered types). |
| `creation` | `spawn_batch` | `N`, `C` | Batch-spawn `N` entities with `C` components in a single batch call. |
| `creation` | `spawn_mixed` | `N` | Spawn `N` entities rotating 4 distinct component shapes (`(C0, C1)`, `(C0, C1, C2)`, `(C0, C2, C3)`, `(C0..C3)`). |
| `mutation` | `add_components` | `N`, `C` | Add `C` components one-by-one to `N` existing empty entities. |
| `mutation` | `remove_components` | `N`, `C` | Remove `C` components one-by-one from `N` entities. |
| `mutation` | `add_remove_c2` | `N` | Add `C1` then remove `C1` on `N` entities carrying `C0` (structural churn). |
| `despawn` | `despawn_all_entities` | `N`, `T` | Despawn all `N` entities one-by-one (standard or spread across `T` registered types). |
| `despawn` | `despawn_filtered_50pct` | `N` | Despawn the 50% of entities carrying `C2` (`Query::despawn_batch` on `nagara_ecs`, ID-collect or `defer` on comparators). |
| `read` | `read_components` | `N`, `C`, `T` | Read-only per-entity scan of `C` components across `N` entities (standard or `T` types). |
| `read` | `read_components_block` | `N`, `T` | Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`). |
| `write` | `write_components` | `N`, `C`, `T` | Mutable per-entity scan updating `C0` in place (`a.0[0] += ...`). |
| `write` | `write_components_block` | `N`, `T` | Mutable contiguous block/slice scan updating `C0` (`nagara_ecs` & `flecs`). |
| `query` | `read_fragmented` | `N`, `layout` | Read-only scan of 2 components under `dense`, `modular`, `sparse`, and `random` presence. |
| `query` | `read_fragmented_block` | `N`, `layout` | Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`). |
| `query` | `read_filtered` | `N` | Read-only scan of `(C0, C1)` excluding entities carrying `C2` (50% decoy). |
| `query` | `read_optional` | `N` | Read-only scan of `(C0, Option<&C1>)` where `C1` is present on 50% of entities. |
| `query` | `unused_query` | `N` | Prepared query matching 0 entities (`C0` with absent `C7`) over `N` live entities. |
| `query` | `multi_query` | `N` | Three sequential queries per pass (`C0`, `C1`, and `(C0, C1)`) over `N` entities. |
| `tracking` | `read_changed` | `N` | Read-only scan filtered by `Changed<C0>` with 10% of 64-slot blocks modified. |
| `structural_iter` | `iter_despawn_10pct` | `N` | Iterate `(C0, C1)`, despawning 10% of matching entities and mutating survivors (`Query::entities` on `nagara_ecs`). |
| `parallel` | `par_write_components` | `N` | Multi-threaded mutable update of `(C0, C1)` across all worker threads. |
| `parallel` | `par_write_heavy` | `N`, `T` | Multi-threaded compute-heavy mutable update across `N` entities. |
| `parallel` | `par_write_heavy_block` | `N` | Multi-threaded compute-heavy contiguous block write (`nagara_ecs` & `flecs`). |
| `parallel` | `par_read_heavy` | `N`, `T` | Multi-threaded compute-heavy read reduction across `N` entities. |
| `lookup` | `random_entity_get` | `N` | Random-access `C0` read by `Entity` handle in deterministic shuffled order. |
| `lookup` | `random_entity_write` | `N` | Random-access `C0` mutable update by `Entity` handle in deterministic shuffled order. |

</details>

## License

Dual-licensed under either of:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
