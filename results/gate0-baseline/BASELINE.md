# Gate 0 baseline — freeze note

- **Commit:** `ce0248f` (bench repo, branch `gate0`)
- **Host:** Intel Core i5-8300H (4C/8T)
- **rustc:** 1.99.1 (58cf8f9c3 2026-10-13)
- **Protocol:** gate (30 samples, 5 warmup, 3 measured rounds)
- **Allocator:** system
- **Input files:** 42
- **Cells:** 231 — 214 gate-valid, 17 invalid (17 instability, 0 count mismatch)
- **Arm-cell status:** 908 gate, 70 instability, 177 unsupported

## What is in this directory

- `sweep-*.csv` — raw per-workload rows from the full sweep.
- `report/` — generated timings, memory, leaderboard, issues, and Markdown summary.

The full sweep was run once. The `parallel` family was rerun afterwards from the
same commit, with `PARALLEL_CORES=0-7` (all logical CPUs), because the first run
pinned it to `0-3` and starved the library's 8 workers. The report was regenerated
from the combined CSVs. Non-parallel data is from the original run.

## Key nagara scores (timing geomean, lower is better; best arm = 1.000)

| Group | nagara score | Place |
|---|---:|---:|
| `mutation/types` | 14.151 | 4 |
| `iteration/read_filtered` | 3.688 | 4 |
| `iteration/read_fragmented` | 3.001 | 4 |
| `creation/spawn_batch` | 3.481 | 4 |
| `iteration/read_fragmented_block` | 2.366 | 2 |
| `creation/spawn_bundle/types` | 1.786 | 3 |
| `write/write_components` | 1.770 | 3 |
| `parallel/par_write_heavy` | 1.252 | 4 |
| `iteration/read_components` | 1.449 | 4 |
| `creation` | 1.436 | 3 |
| `mutation/despawn_all_entities` | 1.491 | 2 |
| `lookup/random_entity_get` | 1.087 | 2 |

Wins (nagara 1.000): `iteration/types`, `write/types`, `write/block`,
`read_components_block`, `par_read_heavy`, `types+parallel`, `mutation/base`,
`mutation/add_components`, `mutation/add_remove_c2`, `mutation/remove_components`.

## What Gate 0 fixed in the measurements

- Type-lane plan rebuild is out of the timed pass: nagara `allocs_op=0` for
  `read_components`/`write_components` type lanes. The allocation leaderboard
  now shows nagara tied at 1.000 for `read_components/types` and
  `write_components/types` (previously 2.000).
- Type payloads are fair and nonzero for all arms: `Ty0(1)`, `Ty1(2)`,
  `TyK(k+3)`.
- Block loops use `iter()`/`iter().zip()`; block-cell numbers are stable.
- Creation/type payload postconditions are active for all five arms.
- Per-arm instability is reported; `excluded_config_count` is correct.
- Parallel runs are pinned to all logical CPUs.

## Caveats — read before comparing

1. **17 invalid cells.** They are instability-only, not count mismatches. Do not
   rank those cells. See `report/report.md` for the exact list.
2. **Parallel group scores are not comparable across runs with different valid
   sets.** `par_write_components` 5.356 comes from a single valid N=10k cell;
   N=1k and N=100k were invalid. Use per-cell valid data, not the group score,
   for Phase 2.
3. **Cross-run deltas of 10–30% are not causal.** The Nov 28 and Dec 6 runs use
   different harness code, which shifts code layout. Example:
   `read_components` C=2 is ~15% slower while C=1/4/8 are unchanged; this is a
   harness/codegen artifact, not a library regression. `read_fragmented` dense
   is ~30% faster in the other direction.
4. **Use the same harness build for A/B.** Phase 1 must compare baseline and
   patched library with the same bench revision; otherwise code-layout noise can
   dominate the effect.
5. **Flecs allocator values are `n/a`.** Its C allocator is not visible to the
   Rust counting allocator.

## Recommendation for Phase 1

Use stable cells:

- `read_filtered` N=100k (CV ~1.2%)
- `read_fragmented` random/sparse N=100k
- `write_components` base N=100k
- creation cells with valid N (`spawn_bundle`, `spawn_batch` where gate-valid)
- `lookup` N=100k

Avoid:

- `parallel` group scores until Phase 2 dispatch rewrite.
- invalid cells listed in `report/report.md`.
- cross-build absolute comparisons; run baseline and patched library in the same
  harness revision.

Full baseline reruns are manual only. This directory is the reference for
Phase 1; do not overwrite it without a new freeze note.
