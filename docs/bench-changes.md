# Gate 0 harness changes

This log tracks the Gate 0 measurement fixes. Gate 0 does not change library
performance; it makes the benchmark trustworthy and adds the missing cells.

## Harness and measurement

| Change | Area | Status |
| --- | --- | --- |
| Type-lane query plan preparation moved after spawn; timed pass no longer pays the rebuild (probe: `allocs_op=0`) | iteration / type lanes | Implemented |
| Seed type-lane payloads consistently: `Ty0(1)`, `Ty1(2)`, `TyK(k+3)` for every arm (nagara, hecs, bevy, shipyard, flecs) | type lanes | Implemented |
| Block loops use `iter()` / `iter().zip()` instead of indexed access | block-iteration cells | Implemented |
| Per-arm instability reporting (`arm_spreads=...`) in row notes; `excluded_config_count` fixed and covered by a Python regression test | reporting | Implemented |
| Parallel cells pinned via `PARALLEL_CORES` in both `run_sweep.py` and `run-frameworks-sweep.sh`; single-thread cells pinned to `--print-pinned-core` | parallel cells | Implemented |
| Creation payload postconditions for `SpawnBundle`/`SpawnBatch` for all five arms (sample of 8, read back C0/C1, C2/C3 when present) | creation cells | Implemented |
| Type-lane Spawn payload postconditions for all five arms (`Ty0=1`, `Ty1=2`, varying `TyK=k+3`) | type lanes | Implemented |

## New cells

The cross-framework matrix is unchanged. The new cells are nagara-only micro
cells in the lightweight `nagara_ecs_micro` workspace member. They are not
cross-framework rankings; they measure patterns the main matrix does not cover.

| Cell | Purpose | Status |
| --- | --- | --- |
| docs-pattern | Fresh `query::<F>()` per pass vs stored query handle | Implemented in `nagara_ecs_micro` |
| fold / for_each | `for` vs `for_each`/`fold` on identical work | Implemented in `nagara_ecs_micro` |
| blocks | `iter` vs `dense` vs `blocks` on dense/fragmented data | Implemented in `nagara_ecs_micro` |
| bulk despawn | `World::despawn_batch` vs per-entity vs `Query::despawn_batch` | Implemented in `nagara_ecs_micro` |
| sparse Changed | Non-block-aligned `Changed` over-reporting | Implemented in `nagara_ecs_micro` |
| clustered types | Interleaved vs clustered decoy types, live bytes/pages, T=8/32/64. T=1024 stays in the main bench type lane because 1024 monomorphized `spawn_id` instantiations cost ~2m in the micro crate. | Implemented in `nagara_ecs_micro` |
| mixed bundles | Alternating bundle shapes vs single shape | Implemented in `nagara_ecs_micro` |

Run them with:

```sh
cargo run --release -p nagara_ecs_micro -- --cell all --n 10000 --rounds 3 \
  --csv results/micro.csv
```

The split crate depends only on `nagara_ecs`. Measured release build: ~10 s
cold, ~6.5 s with `nagara_ecs` cached, 0.04 s no-op, versus ~12 min when the
micro binary lived inside the bench crate and pulled bevy/flecs/shipyard/rayon.
The memory cells (`clustered_types`) are best run in isolation or at a fixed N;
per-entity bytes include fixed per-column overhead and are not comparable across
different N.

## CI and Miri

| Change | File | Status |
| --- | --- | --- |
| Bench CI `bench-smoke`: builds release and runs two probes (creation `spawn_batch` 1k, iteration `read_components` 10k), checks non-empty CSVs | `.github/workflows/ci.yml` (bench) | Implemented |
| Library CI `release` job: `cargo test --release --all-targets` | `nagara_ecs/.github/workflows/ci.yml` | Implemented |
| Library CI `aarch64-check`: `cargo check --target aarch64-unknown-linux-gnu --all-targets` | `nagara_ecs/.github/workflows/ci.yml` | Implemented |
| PR Miri: `page`, `column`, `directory`, `wide_despawn`, `filtered_batch_despawn`, `parallel_query`, `public_api`, `structural_traversal` | `nagara_ecs/.github/workflows/ci.yml` | Implemented |
| Weekly/manual `miri-regression`: representative regression subset (`dense_iter`, `query_mut`, `query_read`, `structural_edits`, `batch`) | `nagara_ecs/.github/workflows/ci.yml` | Implemented |
| `SAFETY.md` documents unsafe invariants and Miri commands | `nagara_ecs/SAFETY.md` | Implemented |
| Fast local builds (`cargo check`, targeted `-p`, lld/sccache, `-j4`, no LTO/codegen changes) | `docs/fast-builds.md` | Implemented |

## Running the Gate 0 baseline

The full gate sweep is a long, manual run. It is part of Gate 0, but it is not
started automatically by CI or by an agent. Run it only on explicit request:

```sh
python3 scripts/run_sweep.py --protocol gate --output-dir results/gate0-baseline --report
```

`run_sweep.py` now builds only `nagara_ecs_bench` and pins the parallel family
with `PARALLEL_CORES` (default: all logical CPUs, `0..nproc-1`). Do not restrict
it to physical cores: the library runs `available_parallelism` capped at 8
workers, and starving them changes the result by ~2.4x. Single-thread cells are
pinned to the core reported by `--print-pinned-core`. Do not run this command as
part of CI.

## Miri targets

Run locally with nightly. The PR job runs the core list; the regression subset
is scheduled weekly or via `workflow_dispatch`.

```sh
cargo +nightly miri setup

# PR core
cargo +nightly miri test --lib storage::page::tests
cargo +nightly miri test --lib storage::column::tests
cargo +nightly miri test --lib storage::directory::tests
cargo +nightly miri test --lib world::entities::tests::wide_despawn
cargo +nightly miri test --lib world::entities::tests::filtered_batch_despawn
cargo +nightly miri test --test parallel_query
cargo +nightly miri test --test public_api
cargo +nightly miri test --test structural_traversal

# Weekly / manual regression subset
cargo +nightly miri test --lib regression::dense_iter
cargo +nightly miri test --lib regression::query_mut
cargo +nightly miri test --lib regression::query_read
cargo +nightly miri test --lib regression::structural_edits
cargo +nightly miri test --lib regression::batch
```

## Known gaps

- Full sweep results are not yet produced for the Gate 0 branch. The baseline is
  pending an explicit owner request.
- The micro cells are nagara-only by design; they do not produce cross-framework
  rankings.
- Tag-presence writes are not covered by the query `check_access` audit. See
  `nagara_ecs/SAFETY.md` section 3.
- Test-only instrumentation counters for despawn probe count / allocator scan
  count were not added in Gate 0; they are scheduled as F6 pre-work.
