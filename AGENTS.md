# AGENTS.md — nagara_ecs_bench

## Why this repo is slow

The cross-framework binary compiles five ECS stacks (`bevy_ecs`, `flecs_ecs`, `shipyard`, `hecs`, `nagara_ecs`), 147 packages, flecs' C build (`bindgen` + `cc`), and 1024 generated `Ty*` component types. The micro crate compiles only `nagara_ecs` and is the fast loop.

## Fast build

Use `check` while editing; build only the binary you need:

```sh
cargo check -p nagara_ecs_bench

# main cross-framework bench, no tests/examples/micro
cargo build --release -p nagara_ecs_bench --bin nagara_ecs_bench

# nagara-only micro bench (seconds, not minutes)
cargo build --release -p nagara_ecs_micro
cargo run --release -p nagara_ecs_micro -- --cell all --n 1000 --rounds 2
```

`cargo build --release` without `-p`/`--bin` also builds the micro member; `--all-targets` also builds every test and example. Avoid both for routine iteration.

### Local type-lane builds

`build.rs` generates `Ty0..Ty1023` by default. For local runs that only use `--types 64` (or less), lower the generated count:

```sh
NAGARA_TYPE_COUNT=64 cargo build --release -p nagara_ecs_bench --bin nagara_ecs_bench
```

This is an opt-in build-cache change: Cargo rebuilds when the variable changes, and `--types` above the generated count fails at runtime. **Before a gate/baseline run, rebuild with the default 1024** (unset `NAGARA_TYPE_COUNT`).

### Fast profile (smoke/typecheck only)

```sh
cargo build --profile release-fast -p nagara_ecs_bench --bin nagara_ecs_bench
```

`release-fast` uses `opt-level = 2`, `codegen-units = 256`, and incremental codegen to compile faster. **Never use it for numbers that will be compared**; use `--release`.

### Optional environment

Not forced, but useful if installed:

```sh
export RUSTC_WRAPPER=sccache
export RUSTFLAGS="-C link-arg=-fuse-ld=lld"   # or mold
cargo build --release -j 4 -p nagara_ecs_bench --bin nagara_ecs_bench
```

On a 4C/8T host, `-j4` is often more stable; try `-j8` if memory/disk allow.

## RUSTFLAGS and A/B builds

Changing `RUSTFLAGS` invalidates all 147 dependency artifacts. Do not switch alignment flags between runs in the same target directory. Either:

- keep the same flags for both baseline and patched builds, or
- use a separate target directory:

```sh
CARGO_TARGET_DIR=target-align \
  RUSTFLAGS="-C llvm-args=-align-all-functions=5" \
  cargo build --release -p nagara_ecs_bench --bin nagara_ecs_bench
```

## Fast run

`probe` is the light protocol: 3 samples + 1 warmup, 1 round (~4 passes). `gate` is 30 samples + 5 warmup, 4 rounds (~140 passes per arm/cell), and is the only protocol for recorded comparisons.

```sh
# one workload, nagara only, small N
cargo run --release -p nagara_ecs_bench -- \
  --family iteration --workload read_filtered \
  --entities 10000 --components 2 --layout dense \
  --arms nagara_ecs --protocol probe

# local type lane without T=1024
cargo run --release -p nagara_ecs_bench -- \
  --family mutation --workload despawn_all_entities \
  --entities 10000 --components 2 --types 64 \
  --arms nagara_ecs --protocol probe
```

Filters that cut time: `--family`, `--workload`, `--entities`, `--components`, `--types`, `--layout`, `--arms`.

Why some cells are slow even with `probe`: `run_batched` calls `setup()` before **every** sample and warmup (`src/harness/report.rs`), so read/write/despawn type-lane cells rebuild the whole world (100k entities × T components) 140 times under `gate`. Avoid T=1024 locally; use `nagara_ecs_micro` for nagara-only timing.

## Tests

The library tests are in `../nagara_ecs` and are much faster:

```sh
cd ../nagara_ecs && cargo test --lib
```

Bench tests compile the five-framework lib first:

```sh
cargo test -p nagara_ecs_bench --test alloc       # lightest
cargo test -p nagara_ecs_bench --test contract    # harness contracts
cargo test -p nagara_ecs_bench --test smoke       # full-family smoke, slow
```

Prefer `cargo check` and the micro crate while changing adapters; run `contract`/`smoke` only when the harness changes.

## Target size

`target/debug` can exceed 40 GB after building all test targets. Reclaim it without touching the release cache:

```sh
cargo clean --profile dev
```

Do not clean `target/release` immediately before a benchmark run.

## Guardrails

- Do not run the full sweep or start a baseline automatically; owner-only.
- Do not change `release` profile, LTO, codegen units, or `target-cpu` for recorded measurements.
- Do not use `release-fast`, `NAGARA_TYPE_COUNT<1024`, or debug builds for published numbers.
- Do not remove arms/features from a comparison run; local experiments only.
- Do not rewrite git history or move the frozen baseline commit.
