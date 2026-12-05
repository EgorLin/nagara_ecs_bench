# Fast local builds

`nagara_ecs` itself is zero-dependency and compiles quickly. The slow part is
`nagara_ecs_bench`, which pulls bevy, flecs, shipyard, rayons and their codegen.
Use the following workflow for iteration; keep the benchmark profile unchanged.

## During development

Use `cargo check`, not `cargo build --release`:

```sh
cargo check -p nagara_ecs
cargo check -p nagara_ecs_bench
cargo check -p nagara_ecs_micro
```

Build only the binary you need:

```sh
# main cross-framework bench
cargo build --release -p nagara_ecs_bench --bin nagara_ecs_bench

# lightweight micro cells (nagara_ecs only; seconds, not minutes)
cargo build --release -p nagara_ecs_micro
cargo run --release -p nagara_ecs_micro -- --cell all --n 1000 --rounds 2 --csv /tmp/micro.csv
```

`nagara_ecs_micro` is a separate workspace member with only the `nagara_ecs`
dependency, so it does not compile bevy/flecs/shipyard/rayon.

## Optional local speedups

These are environment-level conveniences. They do not change the measurement
profile and should not be committed as forced global settings:

```sh
# faster linker (if installed)
export RUSTFLAGS="-C link-arg=-fuse-ld=lld"

# compiler cache for clean rebuilds / branch switches (if installed)
export RUSTC_WRAPPER=sccache

# 4C/8T hosts are often more stable with 4 jobs
cargo build --release -j 4 -p nagara_ecs_bench --bin nagara_ecs_bench
```

## Do not change for measurements

- Do **not** enable LTO. The benchmark profile keeps `lto = false`.
- Do **not** change `codegen-units = 16`.
- Do **not** add feature flags that remove bevy/flecs/shipyard arms from a
  comparison run. Optional features are fine for local debugging only; a matrix
  with missing arms is not comparable to the published sweep.
- Do **not** change the `release` profile or `target-cpu` for a run that will be
  compared with another arm or with a previous baseline.

## Miri

Miri belongs to `nagara_ecs`, not to the bench:

```sh
cd nagara_ecs
cargo +nightly miri setup
cargo +nightly miri test --lib storage::page::tests
cargo +nightly miri test --lib storage::directory::tests
cargo +nightly miri test --lib regression::dense_iter
cargo +nightly miri test --test parallel_query
```

The bench only runs smoke probes in CI. A full Miri run over the bench would be
slow and would mostly exercise safe public APIs of bevy/flecs, not our unsafe
code. The regression subset is a scheduled job; keep PR Miri focused on
`page`, `directory`, and `parallel_query`.

## Baseline

The full gate sweep is a long, manual run. Do not start it automatically from CI
or from an agent; run it only when explicitly requested:

```sh
python3 scripts/run_sweep.py --protocol gate --output-dir results/gate0-baseline --report
```

Parallel cells are pinned by `PARALLEL_CORES` (default `0-3` on hosts with >=4
CPUs). Single-thread cells are pinned to the core reported by
`--print-pinned-core`.
