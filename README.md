<p align="center">
  <img src="https://img.shields.io/badge/version-0.2.0-blue?style=for-the-badge" alt="Version 0.2.0">
  <img src="https://img.shields.io/badge/nagara__ecs-0.2.1-brightgreen?style=for-the-badge" alt="nagara_ecs 0.2.1">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-lightgrey?style=for-the-badge" alt="MIT OR Apache-2.0">
</p>

# nagara_ecs_bench — Cross-Framework Rust ECS Benchmarks

Standalone, reproducible benchmark suite comparing [`nagara_ecs`](https://github.com/EgorLin/nagara_ecs) (`0.2.1`) against [`hecs`](https://github.com/Ralith/hecs), [`bevy_ecs`](https://github.com/bevyengine/bevy), [`shipyard`](https://github.com/leudz/shipyard), and [`flecs_ecs`](https://github.com/Indra-db/Flecs-Rust). All frameworks are installed automatically via Cargo.

[Leaderboards](#leaderboards) · [Results by Workload](#results-by-workload) · [Running Benchmarks](#running-benchmarks) · [Methodology](FAIRNESS.md)

## Compared Frameworks

| Framework | Crate & Version | Role | Storage Model |
|---|---|---|---|
| `nagara_ecs` | `nagara_ecs 0.2.1` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |
| `hecs` | `hecs 0.11.2` | `gate` | Archetype |
| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |
| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |
| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C `flecs`) |

See [`matrix.toml`](matrix.toml) for capability descriptors and [`FAIRNESS.md`](FAIRNESS.md) for the sampling, interleaving, and validity rules.

## Leaderboards

The results below use `nagara_ecs` `0.2.1`. See [result provenance](results/README.md).

- **Host:** Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz (`linux x86_64`), `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `system` allocator, pinned core `2` for single-core runs
- **Coverage:** `249` measured cells (`3735` raw rows), `225` gate-valid, `0` count mismatches (`24` cells flagged for instability only)

Lower is better (`1.00` = fastest / smallest); visual bars are capped at `6x`; `—` means unsupported.

### Speed Leaderboard

![Speed Leaderboard](assets/charts/speed_leaderboard.svg)

<details>
<summary>View Speed Leaderboard table (geometric mean ratio)</summary>

| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|
| `creation [base]` | 23 | 1.095 | 1.001 | 1.728 | **1.000** | 5.316 |
| `creation [types]` | 12 | 2.005 | 1.098 | 2.000 | **1.000** | 3.266 |
| `mutation [base]` | 26 | **1.000** | 2.643 | 4.128 | 1.739 | 8.427 |
| `despawn [base]` | 6 | **1.000** | 1.216 | 4.311 | 4.365 | 5.450 |
| `despawn [types]` | 12 | 4.350 | **1.000** | 3.958 | 128.955 | 2.327 |
| `read [base]` | 12 | 1.396 | 1.185 | 1.082 | 3.488 | **1.000** |
| `read [block]` | 3 | **1.000** | — | — | — | 1.139 |
| `read [types]` | 12 | **1.000** | 2.036 | 2.197 | 1.419 | 1.252 |
| `read [types+block]` | 10 | **1.000** | — | — | — | 2.527 |
| `write [base]` | 8 | 1.634 | 1.608 | 2.668 | 6.383 | **1.000** |
| `write [block]` | 2 | **1.000** | — | — | — | 1.411 |
| `write [types]` | 12 | **1.000** | 2.151 | 2.499 | 1.343 | 1.335 |
| `write [types+block]` | 10 | **1.000** | — | — | — | 2.515 |
| `query [base]` | 22 | 1.663 | 1.603 | **1.000** | 3.351 | 1.717 |
| `query [block]` | 12 | 2.102 | — | — | — | **1.000** |
| `tracking [base]` | 3 | **1.000** | — | 3.476 | — | — |
| `structural_iter [base]` | 5 | 1.884 | **1.000** | 2.053 | 2.278 | 2.517 |
| `parallel [parallel]` | 5 | **1.000** | — | 2.518 | 5.384 | 5.282 |
| `parallel [block+parallel]` | 3 | 1.197 | — | — | — | **1.000** |
| `parallel [types+parallel]` | 21 | **1.000** | — | 3.090 | 1.097 | 1.178 |
| `lookup [base]` | 6 | **1.000** | 2.295 | 1.248 | 3.539 | 5.537 |

</details>

### Memory Footprint Leaderboard

![Memory Footprint Leaderboard](assets/charts/memory_leaderboard.svg)

<details>
<summary>View Memory Footprint table (live heap bytes/entity)</summary>

| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---|---:|---:|---:|---:|---:|---:|
| `creation [base]` | 23 | 1.048 | **1.000** | 2.425 | 1.359 | 8.734 |
| `creation [types]` | 12 | 10.843 | **1.000** | 2.966 | 2.250 | 2.604 |
| `mutation [base]` | 26 | **1.000** | 1.003 | 3.245 | 1.393 | 6.425 |
| `despawn [base]` | 6 | **1.000** | 1.054 | 3.126 | 1.607 | 7.192 |
| `despawn [types]` | 12 | 9.837 | **1.000** | 3.315 | 2.064 | 2.413 |
| `read [base]` | 12 | **1.000** | 1.019 | 2.353 | 1.716 | 6.131 |
| `read [block]` | 3 | **1.000** | — | — | — | 7.193 |
| `read [types]` | 12 | 10.798 | **1.000** | 2.954 | 2.240 | 2.593 |
| `read [types+block]` | 10 | 4.380 | — | — | — | **1.000** |
| `write [base]` | 8 | 1.044 | **1.000** | 2.270 | 1.886 | 5.781 |
| `write [block]` | 2 | **1.000** | — | — | — | 7.763 |
| `write [types]` | 12 | 10.798 | **1.000** | 2.954 | 2.240 | 2.593 |
| `write [types+block]` | 10 | 4.380 | — | — | — | **1.000** |
| `query [base]` | 22 | 1.119 | **1.000** | 2.422 | 1.488 | 10.711 |
| `query [block]` | 12 | **1.000** | — | — | — | 6.975 |
| `tracking [base]` | 3 | **1.000** | — | 2.286 | — | — |
| `structural_iter [base]` | 5 | **1.000** | 1.195 | 2.871 | 1.810 | 5.444 |
| `parallel [parallel]` | 5 | **1.000** | — | 2.449 | 1.601 | 7.524 |
| `parallel [block+parallel]` | 3 | **1.000** | — | — | — | 7.524 |
| `parallel [types+parallel]` | 21 | 4.493 | — | 1.123 | 1.049 | **1.000** |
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
  - `types+grouped`: one-ID-at-a-time despawn after spawning entities grouped by component set.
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
| 1,000 | 21.58 | **14.09** | 34.68 | 14.41 | 36.49 |
| 10,000 | 21.22 | **13.71** | 55.09 | 14.33 | 40.97 |
| 100,000 | 21.32 | **13.69** | 59.49 | 14.09 | 34.15 |

#### `spawn_bundle`

Spawn `N` entities one-by-one with a `C`-component bundle (standard or across `T` registered types).

| Entities | Types (`T`) | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 1 | 39.76 | **22.46** | 47.95 | 36.02 | 227.67 |
| 1,000 | — | 2 | 50.41 | **34.15** | 51.17 | 58.98 | 399.34 |
| 1,000 | — | 4 | 76.29 | **54.07** | 62.03 | 105.28 | 797.91 |
| 1,000 | — | 8 | 127.29 | 106.17 | **87.14** | 203.48 | 1790.09 |
| 1,000 | 64 | 2 | **142.01** | 189.14 | 377.21 | 213.37 | 791.29 |
| 1,000 | 256 | 2 | 955.21 | 461.41 | 722.68 | **303.48** | 1235.03 |
| 1,000 | 512 | 2 | 1478.20 | 681.35 | 1990.80 | **278.00** | 1507.89 |
| 1,000 | 1024 | 2 | 1983.41 | 1113.76 | 5602.99 | **213.68** | 2164.07 |
| 10,000 | — | 1 | 39.33 | **21.85** | 70.59 | 35.14 | 200.04 |
| 10,000 | — | 2 | 49.47 | **33.53** | 76.66 | 57.70 | 369.79 |
| 10,000 | — | 4 | 75.11* | 53.85* | 96.31* | 138.78* | 752.33* |
| 10,000 | — | 8 | **125.91** | 142.60 | 144.34 | 249.40 | 1710.66 |
| 10,000 | 64 | 2 | 147.43 | **140.98** | 210.70 | 178.31 | 585.46 |
| 10,000 | 256 | 2 | 417.92 | **229.13** | 356.47 | 270.27 | 670.91 |
| 10,000 | 512 | 2 | 475.64 | **258.96** | 459.28 | 309.91 | 739.53 |
| 10,000 | 1024 | 2 | 563.62 | **332.27** | 695.04 | 369.36 | 852.87 |
| 100,000 | — | 1 | 46.61 | **22.13** | 66.78 | 34.44 | 185.05 |
| 100,000 | — | 2 | 49.15* | 32.80* | 78.67* | 78.25* | 365.84* |
| 100,000 | — | 4 | **74.65** | 77.83 | 101.30 | 135.32 | 737.10 |
| 100,000 | — | 8 | **146.10** | 156.89 | 167.23 | 267.00 | 1672.90 |
| 100,000 | 64 | 2 | 188.58 | **132.77** | 176.13 | 168.91 | 576.50 |
| 100,000 | 256 | 2 | 594.13 | **212.22** | 263.98 | 255.66 | 628.03 |
| 100,000 | 512 | 2 | 655.89 | **221.86** | 293.62 | 286.72 | 660.94 |
| 100,000 | 1024 | 2 | 783.12 | **238.43** | 363.31 | 337.68 | 688.75 |

#### `spawn_batch`

Batch-spawn `N` entities with `C` components in a single batch call.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 9.54 | 12.29 | 18.91 | **3.40** | 53.17 |
| 1,000 | 2 | 10.85 | 22.63 | 22.86 | **7.45** | 62.63 |
| 1,000 | 4 | **13.80** | 42.50 | 31.03 | 14.55 | 93.10 |
| 1,000 | 8 | **20.33** | 88.87 | 48.31 | 27.88 | 153.67 |
| 10,000 | 1 | 8.67* | 11.82* | 29.80* | 3.35* | 29.68* |
| 10,000 | 2 | 9.69 | 22.21 | 21.45 | **7.19** | 25.74 |
| 10,000 | 4 | 12.25* | 42.33* | 28.00* | 13.31* | 35.89* |
| 10,000 | 8 | 17.21* | 87.80* | 67.80* | 52.49* | 80.52* |
| 100,000 | 1 | 8.58 | 12.01 | 32.74 | **3.28** | 27.88 |
| 100,000 | 2 | 9.50 | 22.19 | 41.25 | **7.07** | 32.45 |
| 100,000 | 4 | 11.77* | 41.91* | 59.77* | 14.34* | 42.66* |
| 100,000 | 8 | 17.29* | 88.23* | 44.87* | 29.72* | 27.77* |

#### `spawn_mixed`

Spawn `N` entities rotating 4 distinct component shapes (`(C0, C1)`, `(C0, C1, C2)`, `(C0, C2, C3)`, `(C0..C3)`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 70.06 | **46.66** | 74.55 | 84.68 | 626.68 |
| 10,000 | 67.98 | **44.08** | 55.56 | 79.39 | 545.33 |
| 100,000 | 67.71 | **44.09** | 58.37 | 78.61 | 535.40 |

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
| 1,000 | 1 | **17.87** | 29.37 | 48.42 | 33.30 | 206.20 |
| 1,000 | 2 | **34.23** | 72.20 | 103.23 | 67.71 | 400.36 |
| 1,000 | 4 | **70.41** | 220.96 | 236.99 | 137.55 | 800.62 |
| 1,000 | 8 | **160.49** | 828.64 | 587.50 | 290.37 | 1727.73 |
| 10,000 | 1 | **17.53** | 29.05 | 59.07 | 32.63 | 165.34 |
| 10,000 | 2 | **33.59** | 71.21 | 117.94 | 65.76 | 334.68 |
| 10,000 | 4 | **69.15** | 238.93 | 258.66 | 165.60 | 709.98 |
| 10,000 | 8 | **158.97** | 844.37 | 613.90 | 337.18 | 1653.37 |
| 100,000 | 1 | **17.51** | 28.93 | 66.18 | 31.86 | 160.62 |
| 100,000 | 2 | **33.64** | 70.96 | 116.49 | 65.82 | 324.85 |
| 100,000 | 4 | **68.83** | 237.86 | 262.95 | 165.90 | 705.18 |
| 100,000 | 8 | **158.26** | 867.63 | 623.85 | 348.75 | 1654.79 |

#### `remove_components`

Remove `C` components one-by-one from `N` entities.

| Entities | Components (`C`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1 | 13.25* | 25.97* | 59.28* | 22.23* | 73.78* |
| 1,000 | 2 | **27.41** | 60.95 | 120.67 | 45.43 | 170.90 |
| 1,000 | 4 | **54.29** | 178.69 | 267.92 | 81.82 | 422.83 |
| 1,000 | 8 | **114.58** | 615.62 | 669.73 | 174.73 | 1056.66 |
| 10,000 | 1 | **13.08** | 25.95 | 74.18 | 20.20 | 79.14 |
| 10,000 | 2 | **27.46** | 61.45 | 145.23 | 42.39 | 174.23 |
| 10,000 | 4 | **54.06** | 179.95 | 309.21 | 88.64 | 398.67 |
| 10,000 | 8 | **113.77** | 609.19 | 721.02 | 175.19 | 1016.70 |
| 100,000 | 1 | **13.12** | 26.11 | 78.57 | 20.32 | 71.60 |
| 100,000 | 2 | **27.10** | 60.49 | 147.52 | 42.99 | 172.35 |
| 100,000 | 4 | **53.89** | 176.99 | 309.80 | 89.95 | 400.02 |
| 100,000 | 8 | **113.69** | 614.85 | 728.54 | 196.14 | 1016.39 |

#### `add_remove_c2`

Add `C1` then remove `C1` on `N` entities carrying `C0` (structural churn).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **63.48** | 134.28 | 221.59 | 102.59 | 535.89 |
| 10,000 | **62.68** | 133.51 | 229.55 | 102.81 | 489.22 |
| 100,000 | **62.68** | 133.68 | 226.96 | 104.25 | 490.23 |

</details>

</details>

<details>
<summary><strong>Despawn</strong> — <code>despawn_all_entities</code>, <code>despawn_filtered_50pct</code></summary>

Full-world and filtered entity teardown.

![Despawn Benchmarks](assets/charts/family_despawn.svg)

<details>
<summary>View exact ns/entity tables (2 workloads)</summary>

#### `despawn_all_entities`

Despawn all `N` entities one ID at a time. The type-count lane supports the default round-robin fixture and [`--layout grouped`](FAIRNESS.md#wide-despawn_all_entities-layouts).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 29.52 | **16.54** | 42.53 | 54.75 | 51.08 |
| 1,000 | 64 | 55.52 | **20.66** | 78.56 | 442.12 | 54.13 |
| 1,000 | 256 | 86.70 | **24.26** | 82.11 | 2094.54 | 55.37 |
| 1,000 | 512 | 119.40 | **24.91** | 71.86 | 5521.99 | 57.56 |
| 1,000 | 1024 | 226.86 | **35.34** | 179.70 | 19854.05 | 51.99 |
| 10,000 | — | 29.60 | **15.77** | 64.15 | 56.31 | 53.23 |
| 10,000 | 64 | 52.16 | **20.97** | 70.28 | 476.64 | 56.56 |
| 10,000 | 256 | 99.42 | **25.55** | 83.94 | 2070.55 | 61.00 |
| 10,000 | 512 | 126.36 | **25.83** | 89.12 | 5798.59 | 61.50 |
| 10,000 | 1024 | 186.76 | **27.75** | 115.09 | 21140.55 | 60.28 |
| 100,000 | — | 29.63 | **15.69** | 58.77 | 56.46 | 51.81 |
| 100,000 | 64 | 66.25 | **21.62** | 93.64 | 550.73 | 60.58 |
| 100,000 | 256 | 137.97 | **27.73** | 128.56 | 2271.05 | 66.86 |
| 100,000 | 512 | 160.79 | **30.72** | 140.43 | 5991.22 | 69.53 |
| 100,000 | 1024 | 185.06 | **30.29** | 163.86 | 21725.21 | 71.45 |

#### `despawn_filtered_50pct`

Despawn the 50% of entities carrying `C2` (`Query::despawn_batch` on `nagara_ecs`, ID-collect or `defer` on comparators).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **3.83** | 10.23 | 27.63 | 34.36 | 62.10 |
| 10,000 | **3.49** | 9.49 | 40.62 | 35.99 | 61.78 |
| 100,000 | **3.42** | 9.61 | 42.38 | 37.71 | 57.62 |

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
| 1,000 | — | 1 | 1.57 | 1.27 | **1.06** | 1.10 | 1.78 |
| 1,000 | — | 2 | 1.55 | **1.32** | **1.32** | 6.09 | 1.85 |
| 1,000 | — | 4 | 2.30 | 2.38 | **1.36** | 7.62 | 1.98 |
| 1,000 | — | 8 | 4.01 | 3.69 | 3.15 | 15.24 | **2.80** |
| 1,000 | 64 | 2 | **1.92** | 5.38 | 4.83 | 2.81 | 3.62 |
| 1,000 | 256 | 2 | **2.39** | 18.89 | 12.19 | 2.96 | 11.57 |
| 1,000 | 512 | 2 | **2.80** | 37.34 | 27.40 | 2.99 | 21.79 |
| 1,000 | 1024 | 2 | **2.91** | 104.31 | 129.88 | 3.00 | 45.96 |
| 10,000 | — | 1 | 1.47 | 1.04 | 1.02 | **1.02** | 1.13 |
| 10,000 | — | 2 | 1.44 | **1.06** | 1.27 | 6.00 | 1.10 |
| 10,000 | — | 4 | 2.21 | 2.06 | 1.34 | 7.43 | **1.13** |
| 10,000 | — | 8 | 3.94 | 3.95 | 3.67 | 15.85 | **1.75** |
| 10,000 | 64 | 2 | 1.64 | 1.33 | 1.29 | 2.61 | **0.70** |
| 10,000 | 256 | 2 | 2.49 | 2.93 | 2.70 | 2.81 | **1.68** |
| 10,000 | 512 | 2 | **2.66** | 5.08 | 5.91 | 3.25 | 2.87 |
| 10,000 | 1024 | 2 | **2.77** | 11.19 | 14.40 | 4.30 | 5.51 |
| 100,000 | — | 1 | 1.47 | 1.01 | 1.03 | **1.01** | 1.02 |
| 100,000 | — | 2 | 1.42 | 1.11 | 1.40 | 6.13 | **1.09** |
| 100,000 | — | 4 | 2.30 | 2.19 | 1.71 | 8.36 | **1.28** |
| 100,000 | — | 8 | 5.03 | 4.37 | 5.02 | 20.09 | **2.83** |
| 100,000 | 64 | 2 | 2.91 | 0.87 | 1.19 | 5.04 | **0.65** |
| 100,000 | 256 | 2 | 3.05 | 1.18 | 1.71 | 5.40 | **1.03** |
| 100,000 | 512 | 2 | 3.05 | 1.94 | 2.36 | 5.41 | **1.37** |
| 100,000 | 1024 | 2 | 3.01 | 2.75 | 3.92 | 5.51 | **1.99** |

#### `read_components_block`

Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | **1.21** | — | — | — | 1.89 |
| 1,000 | 64 | **0.97** | — | — | — | 4.06 |
| 1,000 | 256 | **1.25** | — | — | — | 13.04 |
| 1,000 | 512 | **1.89** | — | — | — | 25.07 |
| 1,000 | 1024 | **2.03** | — | — | — | 50.29 |
| 10,000 | — | 1.15 | — | — | — | **1.10** |
| 10,000 | 64 | 0.65* | — | — | — | 0.75* |
| 10,000 | 256 | 1.52* | — | — | — | 2.14* |
| 10,000 | 512 | **1.67** | — | — | — | 3.01 |
| 10,000 | 1024 | **1.79** | — | — | — | 5.99 |
| 100,000 | — | 1.11 | — | — | — | **1.09** |
| 100,000 | 64 | 1.64 | — | — | — | **0.63** |
| 100,000 | 256 | 2.13 | — | — | — | **1.04** |
| 100,000 | 512 | 2.12 | — | — | — | **1.39** |
| 100,000 | 1024 | 2.06 | — | — | — | **2.04** |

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
| 1,000 | — | 2 | 1.56 | 1.80 | 3.07 | 5.53 | **1.27** |
| 1,000 | — | 4 | 2.00 | 1.89 | 2.86 | 7.50 | **1.59** |
| 1,000 | — | 8 | 3.94 | **3.50** | 4.93 | 15.85 | 3.80 |
| 1,000 | 64 | 2 | **1.82** | 5.70 | 4.93 | 2.59 | 4.03 |
| 1,000 | 256 | 2 | **2.12** | 19.88 | 12.61 | 2.73 | 12.25 |
| 1,000 | 512 | 2 | 2.84 | 37.99 | 27.62 | **2.74** | 23.24 |
| 1,000 | 1024 | 2 | 2.94 | 104.77 | 162.65 | **2.74** | 48.79 |
| 10,000 | — | 2 | 1.48 | 1.55 | 3.02 | 5.55 | **0.55** |
| 10,000 | — | 4 | 1.94* | 1.63* | 2.82* | 7.39* | 0.74* |
| 10,000 | — | 8 | 3.84 | 3.98 | 5.88 | 15.92 | **3.00** |
| 10,000 | 64 | 2 | 1.57 | 1.38 | 1.68 | 2.41 | **0.75** |
| 10,000 | 256 | 2 | 2.50 | 3.05 | 2.82 | 2.57 | **1.85** |
| 10,000 | 512 | 2 | **2.67** | 5.37 | 5.60 | 2.94 | 2.94 |
| 10,000 | 1024 | 2 | **2.77** | 11.48 | 15.83 | 4.09 | 5.71 |
| 100,000 | — | 2 | 1.46 | 1.56 | 3.14 | 5.67 | **0.51** |
| 100,000 | — | 4 | 2.04 | 1.73 | 3.10 | 8.24 | **0.90** |
| 100,000 | — | 8 | 4.79 | 4.22 | 6.69 | 19.60 | **3.35** |
| 100,000 | 64 | 2 | 2.93 | 0.94 | 1.63 | 4.81 | **0.63** |
| 100,000 | 256 | 2 | 3.09 | 1.27 | 2.13 | 5.21 | **1.08** |
| 100,000 | 512 | 2 | 3.10 | 2.03 | 2.73 | 5.40 | **1.41** |
| 100,000 | 1024 | 2 | 3.05 | 2.83 | 4.29 | 5.33 | **2.07** |

#### `write_components_block`

Mutable contiguous block/slice scan updating `C0` (`nagara_ecs` & `flecs`).

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | **0.55** | — | — | — | 1.30 |
| 1,000 | 64 | **0.96** | — | — | — | 4.24 |
| 1,000 | 256 | **1.25** | — | — | — | 13.30 |
| 1,000 | 512 | **2.00** | — | — | — | 25.40 |
| 1,000 | 1024 | **2.14** | — | — | — | 51.07 |
| 10,000 | — | 0.54* | — | — | — | 0.47* |
| 10,000 | 64 | 0.66* | — | — | — | 0.77* |
| 10,000 | 256 | 1.55* | — | — | — | 2.55* |
| 10,000 | 512 | **1.67** | — | — | — | 3.16 |
| 10,000 | 1024 | **1.79** | — | — | — | 6.13 |
| 100,000 | — | 0.58 | — | — | — | **0.50** |
| 100,000 | 64 | 1.69 | — | — | — | **0.58** |
| 100,000 | 256 | 2.22 | — | — | — | **1.12** |
| 100,000 | 512 | 2.21 | — | — | — | **1.43** |
| 100,000 | 1024 | 2.13 | — | — | — | **2.10** |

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
| 1,000 | `dense` | 1.78 | **1.29** | 1.58 | 6.30 | 1.84 |
| 1,000 | `modular` | 1.32 | **0.77** | 0.82 | 3.36 | 1.34 |
| 1,000 | `random` | 0.75 | 0.53 | **0.43** | 2.64 | 1.07 |
| 1,000 | `sparse` | 1.31 | **0.78** | 0.83 | 3.44 | 1.35 |
| 10,000 | `dense` | 1.66 | **1.04** | 1.52 | 5.99 | 1.24 |
| 10,000 | `modular` | 1.26 | **0.54** | 0.76 | 3.30 | 0.60 |
| 10,000 | `random` | 0.77 | **0.28** | 0.38 | 4.53 | 0.34 |
| 10,000 | `sparse` | 1.28 | **0.54** | 0.77 | 3.31 | 0.66 |
| 100,000 | `dense` | 1.65 | **1.04** | 1.64 | 6.15 | 1.09 |
| 100,000 | `modular` | 1.28 | **0.51** | 0.77 | 3.30 | 0.52 |
| 100,000 | `random` | 0.82 | **0.26** | 0.38 | 4.74 | 0.28 |
| 100,000 | `sparse` | 1.32 | **0.51** | 0.78 | 3.30 | 0.55 |

#### `read_fragmented_block`

Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`).

| Entities | Layout | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---|---:|---:|---:|---:|---:|
| 1,000 | `dense` | **1.21** | — | — | — | 1.86 |
| 1,000 | `modular` | 2.44 | — | — | — | **1.38** |
| 1,000 | `random` | **1.09** | — | — | — | 1.14 |
| 1,000 | `sparse` | 1.45 | — | — | — | **1.39** |
| 10,000 | `dense` | 1.13 | — | — | — | **1.10** |
| 10,000 | `modular` | 2.39 | — | — | — | **0.60** |
| 10,000 | `random` | 1.29 | — | — | — | **0.34** |
| 10,000 | `sparse` | 2.12 | — | — | — | **0.60** |
| 100,000 | `dense` | 1.12 | — | — | — | **1.08** |
| 100,000 | `modular` | 2.39 | — | — | — | **0.52** |
| 100,000 | `random` | 1.47 | — | — | — | **0.28** |
| 100,000 | `sparse` | 2.56 | — | — | — | **0.55** |

#### `read_filtered`

Read-only scan of `(C0, C1)` excluding entities carrying `C2` (50% decoy).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 1.36 | 0.78 | **0.64** | 3.46 | 1.41 |
| 10,000 | 1.29 | **0.54** | 0.60 | 3.29 | 0.60 |
| 100,000 | 1.32 | **0.53** | 0.67 | 3.70 | 0.58 |

#### `read_optional`

Read-only scan of `(C0, Option<&C1>)` where `C1` is present on 50% of entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 3.00 | 2.57 | **1.50** | 1.79 | 1.97 |
| 10,000 | 2.91 | 2.31 | 1.45 | 1.76 | **1.12** |
| 100,000 | 2.91 | 2.27 | 1.50 | 1.76 | **1.05** |

#### `unused_query`

Prepared query matching 0 entities (`C0` with absent `C7`) over `N` live entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.0650 | 0.18 | **0.0360** | 0.20 | 0.55 |
| 10,000 | 0.0075* | 0.0245* | 0.0141* | 0.0242* | 0.0623* |
| 100,000 | 0.0008* | 0.0035* | 0.0052* | 0.0032* | 0.0102* |

#### `multi_query`

Three sequential queries per pass (`C0`, `C1`, and `(C0, C1)`) over `N` entities.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 4.54 | 7.46 | **3.98** | 8.94 | 4.47 |
| 10,000 | 4.34 | 6.88 | 3.89 | 8.85 | **3.18** |
| 100,000 | 4.32 | 6.87 | 4.07 | 9.08 | **3.12** |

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
| 1,000 | **0.40** | — | 1.11 | — | — |
| 10,000 | **0.27** | — | 1.01 | — | — |
| 100,000 | **0.25** | — | 1.02 | — | — |

</details>

</details>

<details>
<summary><strong>Structural Iteration</strong> — <code>iter_despawn_10pct</code>, <code>update_and_reap</code></summary>

Iterating entities while performing mid-loop structural mutations (`despawn`).

![Structural Iteration Benchmarks](assets/charts/family_structural_iter.svg)

<details>
<summary>View exact ns/entity tables (2 workloads)</summary>

#### `iter_despawn_10pct`

Iterate `(C0, C1)`, despawning 10% of matching entities and mutating survivors (`Query::entities` on `nagara_ecs`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 23.37 | **6.17** | 11.78 | 12.98 | 18.79 |
| 10,000 | 23.27 | **5.61** | 10.73 | 13.00 | 12.44 |
| 100,000 | 23.04 | **5.61** | 12.74 | 12.99 | 14.64 |

#### `update_and_reap`

Same update and despawn workload using `Query::retain_mut` on `nagara_ecs`. See [methodology and run command](FAIRNESS.md#running-update_and_reap).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 5.32* | 6.17* | 11.55* | 12.99* | 13.04* |
| 10,000 | **5.01** | 5.64 | 10.76 | 13.08 | 12.85 |
| 100,000 | **4.96** | 5.62 | 12.81 | 12.97 | 14.60 |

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
| 1,000 | **0.60** | — | 6.32 | 68.54 | 88.90 |
| 10,000 | 1.11* | — | 1.32* | 9.83* | 8.61* |
| 100,000 | 0.54* | — | 0.95* | 2.65* | 1.27* |

#### `par_write_heavy`

Multi-threaded compute-heavy mutable update across `N` entities.

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 116.05* | — | 95.86* | 109.91* | 111.55* |
| 1,000 | 64 | 137.62 | — | 188.89 | 120.74 | **119.18** |
| 1,000 | 256 | 138.72* | — | 794.09* | 118.85* | 156.08* |
| 1,000 | 512 | 139.45* | — | 702.33* | 123.74* | 211.29* |
| 1,000 | 1024 | **139.49** | — | 873.58 | 148.05 | 257.45 |
| 10,000 | — | **29.51** | — | 42.89 | 37.46 | 30.59 |
| 10,000 | 64 | **26.72** | — | 41.39 | 32.27 | 28.60 |
| 10,000 | 256 | **28.29** | — | 152.96 | 34.09 | 32.78 |
| 10,000 | 512 | **28.91** | — | 270.12 | 34.77 | 41.61 |
| 10,000 | 1024 | **28.73** | — | 422.43 | 36.09 | 48.72 |
| 100,000 | — | 23.83 | — | 27.13 | 26.81 | **23.00** |
| 100,000 | 64 | 21.47 | — | 21.46 | 21.65 | **20.20** |
| 100,000 | 256 | 21.58 | — | 24.45 | 21.62 | **20.39** |
| 100,000 | 512 | **21.58** | — | 31.68 | 21.68 | 21.63 |
| 100,000 | 1024 | **21.62** | — | 62.60 | 21.79 | 22.65 |

#### `par_write_heavy_block`

Multi-threaded compute-heavy contiguous block write (`nagara_ecs` & `flecs`).

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 151.28 | — | — | — | **107.59** |
| 10,000 | 31.76 | — | — | — | **30.27** |
| 100,000 | 26.66 | — | — | — | **23.08** |

#### `par_read_heavy`

Multi-threaded compute-heavy read reduction across `N` entities.

| Entities | Types (`T`) | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | — | 151.43* | — | 79.96* | 96.75* | 110.64* |
| 1,000 | 64 | 128.61 | — | 197.79 | 121.40 | **117.47** |
| 1,000 | 256 | 129.32* | — | 745.93* | 121.45* | 150.48* |
| 1,000 | 512 | **130.37** | — | 696.41 | 145.17 | 193.01 |
| 1,000 | 1024 | **127.90** | — | 851.52 | 147.34 | 245.19 |
| 10,000 | — | **32.39** | — | 42.32 | 36.89 | 32.94 |
| 10,000 | 64 | **25.68** | — | 41.08 | 32.90 | 27.30 |
| 10,000 | 256 | **28.61** | — | 152.70 | 32.59 | 30.95 |
| 10,000 | 512 | **28.81** | — | 273.95 | 34.11 | 39.15 |
| 10,000 | 1024 | **29.08** | — | 422.09 | 35.84 | 45.70 |
| 100,000 | — | **25.76** | — | 26.67 | 29.62 | 26.00 |
| 100,000 | 64 | 19.21 | — | 21.35 | 20.73 | **18.87** |
| 100,000 | 256 | 19.39 | — | 24.20 | 20.84 | **19.30** |
| 100,000 | 512 | **19.42** | — | 31.46 | 20.84 | 19.96 |
| 100,000 | 1024 | **19.41** | — | 59.64 | 20.91 | 21.34 |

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
| 1,000 | 9.35 | 28.16 | **7.63** | 48.21 | 64.47 |
| 10,000 | **11.18** | 31.61 | 12.51 | 48.76 | 73.76 |
| 100,000 | **15.62** | 38.88 | 23.63 | 57.07 | 90.69 |

#### `random_entity_write`

Random-access `C0` mutable update by `Entity` handle in deterministic shuffled order.

| Entities | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |
|---:|---:|---:|---:|---:|---:|
| 1,000 | **13.74** | 26.67 | 14.50 | 44.19 | 66.68 |
| 10,000 | **14.60** | 30.03 | 22.26 | 44.69 | 75.79 |
| 100,000 | **21.58** | 37.38 | 36.44 | 52.59 | 91.95 |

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
- `--layout <name>`: `dense | modular | sparse | random` (for `read_fragmented*`), or `grouped` (for `despawn_all_entities` with `--types >= 3`)
- `--density <0.0..=1.0>`: fragmentation density (for `read_fragmented*`)
- `--protocol <gate|probe>`: `gate` (default) or `probe`
- `--arms <list>`: filter arms (e.g. `nagara_ecs,hecs`)
- `--csv <path>`: write 33-column raw per-round CSV
- `--derived <path>`: write per-cell summary CSV
- `--core <n>`: recorded pinned core (default from `matrix.toml`)
- `--list-workloads` / `--print-pinned-core` / `--help`

</details>

<details>
<summary>Workload definitions (28 workloads across 10 families)</summary>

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
| `despawn` | `despawn_all_entities` | `N`, `T`, layout | Despawn all `N` entities one ID at a time. The type-count lane supports the default round-robin fixture and [`--layout grouped`](FAIRNESS.md#wide-despawn_all_entities-layouts). |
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
| `structural_iter` | `update_and_reap` | `N` | Same update and despawn workload using `Query::retain_mut` on `nagara_ecs`. See [methodology and run command](FAIRNESS.md#running-update_and_reap). |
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
