# Gate 0 micro-benchmarks (`bin/micro`)

Standalone, **nagara-only** micro benchmark harness for `nagara_ecs` 0.1.0
(crates.io build, identical to the library measured by the cross-framework
suite). Each cell isolates one specific cost at small/medium N. This is not a
cross-framework ranking; run the main `nagara_ecs_bench` binary for that.

## Usage

```sh
cargo run --release --bin micro -- --cell all --n 100000 --rounds 5 --csv results/micro.csv
```

Flags:

| flag         | meaning                                                              |
|--------------|----------------------------------------------------------------------|
| `--cell`     | `all` (default), or one of `docs_pattern`, `fold`, `blocks`, `bulk_despawn`, `sparse_changed`, `clustered_types`, `mixed_bundle` |
| `--n`        | entity count (default `100000`; `0` is handled gracefully)            |
| `--rounds`  | measured passes per variant (default `5`; 2 untimed warmup passes always run first) |
| `--csv`      | write rows as CSV with columns `cell,variant,n,metric,value,unit,notes` |
| `--help`     | usage text                                                           |

A short human-readable table is printed per cell regardless of `--csv`.

## Cells

1. **`docs_pattern`** — the documented usage pattern (construct
   `nagara_ecs::query::<()>()` inside each pass) versus a stored `Query` that
   called `update(&world)` once after spawning. Read via
   `iter::<(&C0, &C1)>().count()` and a write loop via
   `iter_mut::<(&mut C0, &C1)>()`. Reports `ns_pass` and `allocs_pass` for
   `read_fresh`, `read_stored`, `write_fresh`, `write_stored`.

2. **`fold`** — per-entity iteration style over a stored query:
   `for`, `Iterator::for_each`, `Iterator::fold`. Read sums `C0.x + C1.x`;
   write does `a[0] += b[0]`. Reports `ns_pass`.

3. **`blocks`** — `Query::iter` vs `Query::dense` (contiguous runs) vs
   `Query::blocks` (64-slot block views), each on a dense world and on a
   fragmented world where `C1` is present on only 50% of entities (every
   other entity). Reports `ns_pass` plus the item count visited.

4. **`bulk_despawn`** — despawn N two-component entities via a
   `world.despawn(e)` loop, `World::despawn_batch(&entities)`, and
   `Query::despawn_batch(&mut world)`. The world is rebuilt (untimed) before
   every pass; only the despawn is timed. Reports `ns_pass` (total),
   `ns_per_entity`, `allocs_pass`, and the removed count (sanity).

5. **`sparse_changed`** — change tracking is enabled with
   `world.track::<C0>(TrackMask::CHANGED)`. One entity per 64-slot block is
   mutated at a fixed in-block offset: `block_aligned` uses offset 0,
   `sparse` uses offset 17. `query::<Changed<C0>>().iter::<Entity>().count()`
   is then compared against the number of actually-mutated entities.
   nagara_ecs marks changes per 64-slot block, so the `over_report_ratio`
   is expected to be ~64 regardless of the mutated slot's offset; this cell
   demonstrates that block-granular marking.

6. **`clustered_types`** — N entities each carry the fixed pair
   `(Ty0, Ty1)` plus one of `T - 2` decoy types (reusing the crate's
   build-generated `TyK` types, so `T = 1024` costs no extra compile time
   here). Decoy assignment is `interleaved` (`2 + i % (T-2)`) or
   `clustered` (`2 + i / (N/(T-2))`) for `T` in {8, 32, 64, 1024}.
   Reports allocator live `bytes/entity` for the spawn, the world's
   allocated 256-slot pages, and `ns/entity` for reading `(Ty0, Ty1)`.

7. **`mixed_bundle`** — spawn N entities alternating two bundle shapes
   `(C0, C1)` / `(C0, C1, C2)` versus single-shape spawns. Entities are
   despawned (untimed) between passes so each pass spawns into the same
   reused world. Reports `ns_pass`, `ns_per_entity`, and `allocs_pass`
   (per-pass allocations after warmup amortizes first-touch pages); this
   exposes the `BundleIdCache` one-type fast path.

## Caveats

- **nagara-only.** No cross-framework conclusions can be drawn from this
  binary; it exists to quantify single-library effects.
- **Small-N noise.** At N=1000 a single pass is tens of microseconds;
  treat anything below ~100k ns/pass as noisy and prefer the median over
  min/max. Use `--n 100000` for stable numbers.
- **Warmup.** Every variant runs 2 untimed warmup passes before the
  measured rounds, so one-time costs (query plan build, first-touch page
  allocation) are amortized unless the cell deliberately measures them
  (e.g. `docs_pattern`'s `fresh` variants, where per-pass query
  construction *is* the measurement).
- **Global counting allocator.** The binary installs the harness
  `CountingAllocator` as the global allocator (same as the main bench),
  which adds atomic bookkeeping to every allocation; absolute timings are
  therefore measured under the same allocator as the cross-framework suite.
- **`clustered_types` memory.** With `T = 1024` and interleaved assignment
  every decoy column must cover the entity range, so the interleaved world
  allocates far more pages than the clustered one; at N=100000 this is
  hundreds of MB. `clustered` assignment degenerates to something
  interleaved-like when `N < T`, so use `N >> T` for a meaningful
  comparison.
- **`sparse_changed` expected values.** For N divisible by 64 the
  over-report ratio is exactly 64; otherwise the last partial block lowers
  it slightly. The `matched` count is per committed step and does not
  accumulate across passes.
- **`bulk_despawn` / `mixed_bundle` rebuild or clear the world between
  passes**; the timed region covers only the despawn/spawn itself.
