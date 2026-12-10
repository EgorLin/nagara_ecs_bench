# Fairness & Methodology (`v2`)

This document defines the measurement rules for `nagara_ecs_bench`. Every gate comparison must satisfy these rules so reported timings and memory numbers reflect framework behavior rather than harness artifacts.

## 1. Sampling & Interleaving Protocol

- **Gate profile (`--protocol gate`, default):**
  - `4` rounds total: round `0` is a full discarded warmup round; rounds `1..=3` are measured.
  - Up to `30` timed samples per round (`min_samples = 5`, stopping early once a round exceeds `1,500 ms` wall-clock including setup/teardown) and up to `5` warmup samples (capped to `1` when a warmup pass takes `>= 100 ms`), applied identically to all arms with actual `samples` and `warmup` recorded per CSV row.
  - Arms are interleaved round-major, rotating the starting arm (`(round + i) % n`) to cancel thermal or cache drift.
  - Stability limits: subject round-median spread (`max / min`) `<= 1.15`, and same-run ratio spread `<= 1.25`. Cells exceeding either limit are marked `invalid`.
- **Probe profile (`--protocol probe`):**
  - `1` round, `3` timed samples, `1` warmup sample. Never emits `validity = gate`.
- **Ratios:**
  - Same-run only: each round's `ratio` divides an arm's round median by the fastest `gate` arm in that same round. Cross-run denominators are never used.

## 2. Comparator Pinning

All frameworks are installed from crates.io and pinned in [`Cargo.toml`](Cargo.toml) + `Cargo.lock` and [`matrix.toml`](matrix.toml):

| Arm | Crate & Version | Role | Model |
|---|---|---|---|
| `nagara_ecs` | `nagara_ecs 0.2.1` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |
| `hecs` | `hecs 0.11.2` | `gate` | Archetype |
| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |
| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |
| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C flecs) |

## 3. Documented-Path Policy & API Differences

Each workload uses the framework's documented, idiomatic public API with identical entity counts, component payloads, layouts, seeds, and thread counts (`parallel_threads()`):

- **`spawn_batch` return type:** `hecs::World::spawn_batch`, `bevy_ecs::World::spawn_batch`, and `shipyard::World::bulk_add_entity` return lazy iterators consumed via `.count()`, whereas `nagara_ecs::World::spawn_batch` returns `Vec<Entity>`. Both are measured using their idiomatic APIs and documented in [`matrix.toml`](matrix.toml).
- **Pre-sizing:** `nagara_ecs` configures fixed `WorldConfig::entity_capacity` (a hard slot ceiling) at build time, whereas archetype/sparse-set comparators allocate dynamically on demand.
- **C allocator visibility (`flecs_ecs`):** `flecs_ecs` C allocations are routed through `ecs_os_api` (`malloc_`, `calloc_`, `realloc_`, `free_`, `strdup_`) into `CountingAllocator` with exact requested-byte accounting (excluding the 16-byte internal size header), so all 5 frameworks report observable heap metrics.
- **Unsupported workloads:** If a comparator lacks a required capability (e.g., `hecs` has no built-in parallel query API; only `nagara_ecs` and `flecs` expose contiguous block APIs; only `nagara_ecs` and `bevy_ecs` support dynamic per-component `Changed` filters), it is explicitly marked `unsupported` rather than emulated or silently omitted.

### Wide `despawn_all_entities` layouts

With `--types 1024`, `despawn_all_entities` still defaults to the round-robin fixture (`type_fragmented` in CSV). Add `--layout grouped` for a separate result: the same entities spawn in runs by decoy type, but handles are restored to the original logical order before timing. In both layouts, every framework despawns one ID at a time; setup and grouping are untimed. Use `--layout grouped` only with the type-count lane.

### Running `update_and_reap`

Visit all entities with `(C0, C1)`. Despawn when the original `C0[0]` is divisible by 10 (including zero); otherwise add `C1[0]` to `C0[0]`. All selection and deletion work, including any queue or ID collection and its application, is timed. An untimed validation pass checks every original entity's liveness and both fields of both components on each survivor.

Nagara uses `Query::retain_mut`. Flecs uses deferred destruction, Bevy and hecs collect query IDs and despawn them, and Shipyard collects IDs under its view borrows and deletes them after releasing the views. `iter_despawn_10pct` remains available with its original implementation.

```sh
cargo run --release -p nagara_ecs_bench -- \
  --family structural_iter --workload update_and_reap --entities 10000 --protocol probe
```

## 4. Verification & Reproducibility

- Timed iterations run an untimed post-work observation/validation pass where applicable to ensure mutated/read values and entity counts match across all arms.
- Every CSV row records `checklist_revision`, `load`, `host`, `rustc`, `commit`, `allocator`, `protocol`, and `validity`.
- Never rank or combine results across different hosts, `rustc` versions, or `checklist_revision` values.
