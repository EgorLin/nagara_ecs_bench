# Benchmark sweep report

Generated: **2026-12-10 00:05:46 UTC**

This is a descriptive report of the raw `nagara_ecs_bench` sweep rows in this input. It does not add gate claims, run benchmarks, or compare across hosts, commits, matrix revisions, or fairness revisions.

## Files

| File | Contents |
|---|---|
| [rounds.csv](rounds.csv) | every distinct raw row, with its source file |
| [timings.csv](timings.csv) | one row per cell and arm; absolute ns/pass and ns/in-world entity; round-median range |
| [memory.csv](memory.csv) | allocation, setup, live, peak, and after-drop values with `0`/`n/a`/blank preserved |
| [leaderboard.csv](leaderboard.csv) | timing and memory rankings by workload and family/lane |
| [issues.csv](issues.csv) | invalid and unsupported cell/arm rows with notes |

## Provenance

- Input files: **54**
- Source file mtimes: 2026-12-09 23:36:03 to 2026-12-10 00:05:46 UTC (the raw CSV has no run timestamp)
- `checklist_revision`: `v2`
- Host: Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz
- `rustc`: rustc 1.99.1 (58cf8f9c3 2026-10-13)
- `commit`: `87d6418`
- Allocator: `system`
- Protocol values present: `gate`

## Validation

| Check | Value |
|---|---:|
| Raw rows loaded | 3735 |
| Distinct raw rows in `rounds.csv` | 3735 |
| Exact duplicate rows removed | 0 |
| Conflicting duplicate rounds removed | 0 |
| Cells | 249 |
| Gate-valid cells | 225 |
| Invalid cells | 24 |
| Cells with a count mismatch | 0 |
| Cells invalid by instability only (no mismatch) | 24 |
| Timing rows | 1245 |
| Memory rows | 1245 |
| Issue rows | 275 |
| Leaderboard rows | 944 |

Arm-cell status counts: `gate`=970, `instability`=98, `unsupported`=177.

### Coverage by family

| Family | Cells | Gate-valid | Invalid | Workloads |
|---|---:|---:|---:|---:|
| creation | 42 | 35 | 7 | 4 |
| despawn | 18 | 18 | 0 | 2 |
| lookup | 6 | 6 | 0 | 2 |
| mutation | 27 | 26 | 1 | 3 |
| parallel | 36 | 29 | 7 | 4 |
| query | 36 | 34 | 2 | 6 |
| read | 39 | 37 | 2 | 2 |
| structural_iter | 6 | 5 | 1 | 2 |
| tracking | 3 | 3 | 0 | 1 |
| write | 36 | 32 | 4 | 2 |

### Invalid cells

| Cell | Arms with issues |
|---|---|
| `creation/spawn_batch\|N=100000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=100000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_bundle\|N=100000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_bundle\|N=10000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `mutation/remove_components\|N=1000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=100000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=512\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `query/unused_query\|N=100000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `query/unused_query\|N=10000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `read/read_components_block\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `read/read_components_block\|N=10000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `structural_iter/update_and_reap\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `write/write_components_block\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components_block\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components_block\|N=10000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components\|N=10000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |

### Unsupported reasons

| Reason | Arm-cells |
|---|---:|
| no built-in parallel query API | 36 |
| no dynamic per-component Changed query filter | 9 |
| no public contiguous-block API | 132 |

### Issue types

| Issue type | Rows |
|---|---:|
| instability | 98 |
| unsupported | 177 |

## Timing leaderboard by family and lane (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/base` | 23 | shipyard (1.000) | hecs (1.001) | nagara_ecs (1.095) | bevy_ecs (1.728) | flecs (5.316) |
| `creation/types` | 12 | shipyard (1.000) | hecs (1.098) | bevy_ecs (2.000) | nagara_ecs (2.005) | flecs (3.266) |
| `despawn/base` | 6 | nagara_ecs (1.000) | hecs (1.216) | bevy_ecs (4.311) | shipyard (4.365) | flecs (5.450) |
| `despawn/types` | 12 | hecs (1.000) | flecs (2.327) | bevy_ecs (3.958) | nagara_ecs (4.350) | shipyard (128.955) |
| `lookup/base` | 6 | nagara_ecs (1.000) | bevy_ecs (1.248) | hecs (2.295) | shipyard (3.539) | flecs (5.537) |
| `mutation/base` | 26 | nagara_ecs (1.000) | shipyard (1.739) | hecs (2.643) | bevy_ecs (4.128) | flecs (8.427) |
| `parallel/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.197) | — | — | — |
| `parallel/parallel` | 5 | nagara_ecs (1.000) | bevy_ecs (2.518) | flecs (5.282) | shipyard (5.384) | — |
| `parallel/types+parallel` | 21 | nagara_ecs (1.000) | shipyard (1.097) | flecs (1.178) | bevy_ecs (3.090) | — |
| `query/base` | 22 | bevy_ecs (1.000) | hecs (1.603) | nagara_ecs (1.663) | flecs (1.717) | shipyard (3.351) |
| `query/block` | 12 | flecs (1.000) | nagara_ecs (2.102) | — | — | — |
| `read/base` | 12 | flecs (1.000) | bevy_ecs (1.082) | hecs (1.185) | nagara_ecs (1.396) | shipyard (3.488) |
| `read/block` | 3 | nagara_ecs (1.000) | flecs (1.139) | — | — | — |
| `read/types` | 12 | nagara_ecs (1.000) | flecs (1.252) | shipyard (1.419) | hecs (2.036) | bevy_ecs (2.197) |
| `read/types+block` | 10 | nagara_ecs (1.000) | flecs (2.527) | — | — | — |
| `structural_iter/base` | 5 | hecs (1.000) | nagara_ecs (1.884) | bevy_ecs (2.053) | shipyard (2.278) | flecs (2.517) |
| `tracking/base` | 3 | nagara_ecs (1.000) | bevy_ecs (3.476) | — | — | — |
| `write/base` | 8 | flecs (1.000) | hecs (1.608) | nagara_ecs (1.634) | bevy_ecs (2.668) | shipyard (6.383) |
| `write/block` | 2 | nagara_ecs (1.000) | flecs (1.411) | — | — | — |
| `write/types` | 12 | nagara_ecs (1.000) | flecs (1.335) | shipyard (1.343) | hecs (2.151) | bevy_ecs (2.499) |
| `write/types+block` | 10 | nagara_ecs (1.000) | flecs (2.515) | — | — | — |

## Timing leaderboard by workload (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 7 | shipyard (1.000) | nagara_ecs (1.450) | hecs (3.230) | bevy_ecs (3.775) | flecs (6.765) |
| `creation/spawn_bundle/base` | 10 | hecs (1.000) | nagara_ecs (1.348) | bevy_ecs (1.578) | shipyard (1.726) | flecs (11.163) |
| `creation/spawn_bundle/types` | 12 | shipyard (1.000) | hecs (1.098) | bevy_ecs (2.000) | nagara_ecs (2.005) | flecs (3.266) |
| `creation/spawn_empty/base` | 3 | hecs (1.000) | shipyard (1.033) | nagara_ecs (1.548) | flecs (2.695) | bevy_ecs (3.514) |
| `creation/spawn_mixed/base` | 3 | hecs (1.000) | bevy_ecs (1.368) | nagara_ecs (1.527) | shipyard (1.801) | flecs (12.603) |
| `despawn/despawn_all_entities/base` | 3 | hecs (1.000) | nagara_ecs (1.850) | flecs (3.249) | bevy_ecs (3.390) | shipyard (3.488) |
| `despawn/despawn_all_entities/types` | 12 | hecs (1.000) | flecs (2.327) | bevy_ecs (3.958) | nagara_ecs (4.350) | shipyard (128.955) |
| `despawn/despawn_filtered_50pct/base` | 3 | nagara_ecs (1.000) | hecs (2.737) | shipyard (10.106) | bevy_ecs (10.144) | flecs (16.912) |
| `lookup/random_entity_get/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.115) | hecs (2.768) | shipyard (4.343) | flecs (6.445) |
| `lookup/random_entity_write/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.396) | hecs (1.902) | shipyard (2.884) | flecs (4.758) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | shipyard (2.020) | hecs (2.808) | bevy_ecs (3.504) | flecs (10.390) |
| `mutation/add_remove_c2/base` | 3 | nagara_ecs (1.000) | shipyard (1.638) | hecs (2.127) | bevy_ecs (3.595) | flecs (8.021) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) | shipyard (1.589) | hecs (3.090) | bevy_ecs (5.586) | flecs (7.181) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) | flecs (1.015) | shipyard (1.148) | bevy_ecs (1.168) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | nagara_ecs (1.000) | shipyard (1.117) | flecs (1.194) | bevy_ecs (3.258) | — |
| `parallel/par_write_components/parallel` | 1 | nagara_ecs (1.000) | bevy_ecs (10.556) | shipyard (113.392) | flecs (144.698) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) | flecs (1.003) | shipyard (1.199) | bevy_ecs (1.295) | — |
| `parallel/par_write_heavy/types+parallel` | 10 | nagara_ecs (1.000) | shipyard (1.077) | flecs (1.163) | bevy_ecs (2.931) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.197) | — | — | — |
| `query/multi_query/base` | 3 | flecs (1.000) | bevy_ecs (1.123) | nagara_ecs (1.243) | hecs (1.995) | shipyard (2.529) |
| `query/read_filtered/base` | 3 | hecs (1.000) | bevy_ecs (1.045) | flecs (1.302) | nagara_ecs (2.183) | shipyard (5.731) |
| `query/read_fragmented/base` | 12 | hecs (1.000) | flecs (1.296) | bevy_ecs (1.310) | nagara_ecs (2.016) | shipyard (6.670) |
| `query/read_fragmented_block/block` | 12 | flecs (1.000) | nagara_ecs (2.102) | — | — | — |
| `query/read_optional/base` | 3 | flecs (1.000) | bevy_ecs (1.120) | shipyard (1.336) | hecs (1.798) | nagara_ecs (2.217) |
| `query/unused_query/base` | 1 | bevy_ecs (1.000) | nagara_ecs (1.806) | hecs (5.083) | shipyard (5.639) | flecs (15.250) |
| `read/read_components/base` | 12 | flecs (1.000) | bevy_ecs (1.082) | hecs (1.185) | nagara_ecs (1.396) | shipyard (3.488) |
| `read/read_components/types` | 12 | nagara_ecs (1.000) | flecs (1.252) | shipyard (1.419) | hecs (2.036) | bevy_ecs (2.197) |
| `read/read_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.139) | — | — | — |
| `read/read_components_block/types+block` | 10 | nagara_ecs (1.000) | flecs (2.527) | — | — | — |
| `structural_iter/iter_despawn_10pct/base` | 3 | hecs (1.000) | bevy_ecs (2.022) | shipyard (2.245) | flecs (2.608) | nagara_ecs (4.012) |
| `structural_iter/update_and_reap/base` | 2 | nagara_ecs (1.000) | hecs (1.130) | bevy_ecs (2.356) | shipyard (2.612) | flecs (2.745) |
| `tracking/read_changed/base` | 3 | nagara_ecs (1.000) | bevy_ecs (3.476) | — | — | — |
| `write/write_components/base` | 8 | flecs (1.000) | hecs (1.608) | nagara_ecs (1.634) | bevy_ecs (2.668) | shipyard (6.383) |
| `write/write_components/types` | 12 | nagara_ecs (1.000) | flecs (1.335) | shipyard (1.343) | hecs (2.151) | bevy_ecs (2.499) |
| `write/write_components_block/block` | 2 | nagara_ecs (1.000) | flecs (1.411) | — | — | — |
| `write/write_components_block/types+block` | 10 | nagara_ecs (1.000) | flecs (2.515) | — | — | — |

## Live-bytes leaderboard (bytes/entity, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 7 | hecs (1.000) | nagara_ecs (1.377) | shipyard (1.639) | bevy_ecs (2.472) | flecs (12.990) |
| `creation/spawn_bundle/base` | 10 | hecs (1.000) | nagara_ecs (1.039) | shipyard (1.687) | bevy_ecs (2.324) | flecs (7.225) |
| `creation/spawn_bundle/types` | 12 | hecs (1.000) | shipyard (2.250) | flecs (2.604) | bevy_ecs (2.966) | nagara_ecs (10.843) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | nagara_ecs (1.129) | hecs (1.561) | bevy_ecs (4.093) | flecs (15.841) |
| `creation/spawn_mixed/base` | 3 | hecs (1.000) | nagara_ecs (1.165) | shipyard (1.926) | bevy_ecs (2.297) | flecs (6.110) |
| `despawn/despawn_all_entities/base` | 3 | nagara_ecs (1.000) | hecs (1.142) | shipyard (1.600) | bevy_ecs (3.524) | flecs (7.158) |
| `despawn/despawn_all_entities/types` | 12 | hecs (1.000) | shipyard (2.064) | flecs (2.413) | bevy_ecs (3.315) | nagara_ecs (9.837) |
| `despawn/despawn_filtered_50pct/base` | 3 | hecs (1.000) | nagara_ecs (1.029) | shipyard (1.660) | bevy_ecs (2.852) | flecs (7.434) |
| `lookup/random_entity_get/base` | 3 | nagara_ecs (1.000) | hecs (1.029) | shipyard (1.512) | bevy_ecs (2.233) | flecs (6.386) |
| `lookup/random_entity_write/base` | 3 | nagara_ecs (1.000) | hecs (1.029) | shipyard (1.512) | bevy_ecs (2.233) | flecs (6.386) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | hecs (1.228) | shipyard (1.841) | bevy_ecs (3.115) | flecs (6.924) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | shipyard (1.154) | nagara_ecs (1.440) | bevy_ecs (3.867) | flecs (9.938) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) | hecs (1.182) | shipyard (1.831) | bevy_ecs (4.085) | flecs (5.553) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.047) | bevy_ecs (3.089) | flecs (3.775) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | shipyard (1.000) | flecs (1.046) | bevy_ecs (1.190) | nagara_ecs (4.530) | — |
| `parallel/par_write_components/parallel` | 1 | shipyard (1.000) | nagara_ecs (1.021) | bevy_ecs (1.572) | flecs (30.522) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.047) | bevy_ecs (3.089) | flecs (3.775) | — |
| `parallel/par_write_heavy/types+parallel` | 10 | flecs (1.000) | bevy_ecs (1.108) | shipyard (1.152) | nagara_ecs (4.662) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | nagara_ecs (1.000) | flecs (7.524) | — | — | — |
| `query/multi_query/base` | 3 | nagara_ecs (1.000) | hecs (1.036) | shipyard (1.597) | bevy_ecs (2.455) | flecs (7.215) |
| `query/read_filtered/base` | 3 | hecs (1.000) | nagara_ecs (1.077) | shipyard (1.738) | bevy_ecs (2.326) | flecs (6.504) |
| `query/read_fragmented/base` | 12 | hecs (1.000) | nagara_ecs (1.065) | shipyard (1.466) | bevy_ecs (2.402) | flecs (7.429) |
| `query/read_fragmented_block/block` | 12 | nagara_ecs (1.000) | flecs (6.975) | — | — | — |
| `query/read_optional/base` | 3 | hecs (1.000) | nagara_ecs (1.074) | shipyard (1.488) | bevy_ecs (2.401) | flecs (7.503) |
| `query/unused_query/base` | 1 | hecs (1.000) | shipyard (1.248) | nagara_ecs (1.474) | bevy_ecs (2.619) | flecs (55.829) |
| `read/read_components/base` | 12 | nagara_ecs (1.000) | hecs (1.019) | shipyard (1.716) | bevy_ecs (2.353) | flecs (6.131) |
| `read/read_components/types` | 12 | hecs (1.000) | shipyard (2.240) | flecs (2.593) | bevy_ecs (2.954) | nagara_ecs (10.798) |
| `read/read_components_block/block` | 3 | nagara_ecs (1.000) | flecs (7.193) | — | — | — |
| `read/read_components_block/types+block` | 10 | flecs (1.000) | nagara_ecs (4.380) | — | — | — |
| `structural_iter/iter_despawn_10pct/base` | 3 | nagara_ecs (1.000) | hecs (1.049) | shipyard (1.601) | bevy_ecs (2.556) | flecs (7.565) |
| `structural_iter/update_and_reap/base` | 2 | nagara_ecs (1.000) | hecs (1.361) | shipyard (2.047) | bevy_ecs (3.224) | flecs (3.918) |
| `tracking/read_changed/base` | 3 | nagara_ecs (1.000) | bevy_ecs (2.286) | — | — | — |
| `write/write_components/base` | 8 | hecs (1.000) | nagara_ecs (1.044) | shipyard (1.886) | bevy_ecs (2.270) | flecs (5.781) |
| `write/write_components/types` | 12 | hecs (1.000) | shipyard (2.240) | flecs (2.593) | bevy_ecs (2.954) | nagara_ecs (10.798) |
| `write/write_components_block/block` | 2 | nagara_ecs (1.000) | flecs (7.763) | — | — | — |
| `write/write_components_block/types+block` | 10 | flecs (1.000) | nagara_ecs (4.380) | — | — | — |

## Timed-allocation leaderboard (allocs/pass, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 7 | hecs (1.000) | bevy_ecs (3.359) | flecs (5.682) | nagara_ecs (10.478) | shipyard (30.932) |
| `creation/spawn_bundle/base` | 10 | hecs (1.000) | flecs (1.640) | bevy_ecs (2.772) | nagara_ecs (3.364) | shipyard (15.375) |
| `creation/spawn_bundle/types` | 12 | flecs (1.000) | hecs (10.485) | nagara_ecs (19.274) | shipyard (22.521) | bevy_ecs (36.462) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | hecs (1.748) | flecs (2.742) | bevy_ecs (2.916) | nagara_ecs (4.372) |
| `creation/spawn_mixed/base` | 3 | flecs (1.000) | hecs (1.105) | nagara_ecs (2.197) | bevy_ecs (3.859) | shipyard (11.072) |
| `despawn/despawn_all_entities/base` | 3 | flecs (1.000) / shipyard (1.000) | — | nagara_ecs (2.000) | hecs (4.762) | bevy_ecs (11.074) |
| `despawn/despawn_all_entities/types` | 12 | flecs (1.000) / shipyard (1.000) | — | nagara_ecs (1.587) | hecs (2.086) | bevy_ecs (120.668) |
| `despawn/despawn_filtered_50pct/base` | 3 | shipyard (1.000) | nagara_ecs (7.652) | hecs (16.411) | flecs (26.127) | bevy_ecs (43.096) |
| `lookup/random_entity_get/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / hecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | — |
| `lookup/random_entity_write/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / hecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | — |
| `mutation/add_components/base` | 12 | flecs (1.000) | hecs (1.097) | nagara_ecs (2.191) | bevy_ecs (3.079) | shipyard (16.068) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | flecs (1.136) | bevy_ecs (3.123) | nagara_ecs (3.154) | shipyard (20.061) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | hecs (4.696) | bevy_ecs (15.602) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (2.100) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (173.280) | — |
| `parallel/par_write_components/parallel` | 1 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (2.100) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (2.100) | — |
| `parallel/par_write_heavy/types+parallel` | 10 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (183.273) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | nagara_ecs (1.000) | flecs (2.000) | — | — | — |
| `query/multi_query/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/read_filtered/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/read_fragmented/base` | 12 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/read_fragmented_block/block` | 12 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `query/read_optional/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/unused_query/base` | 1 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) | — | — | shipyard (2.000) | hecs (3.000) |
| `read/read_components/base` | 12 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `read/read_components/types` | 12 | flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.035) | bevy_ecs (2.068) |
| `read/read_components_block/block` | 3 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `read/read_components_block/types+block` | 10 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `structural_iter/iter_despawn_10pct/base` | 3 | nagara_ecs (1.000) | shipyard (2.000) | flecs (2.951) | hecs (3.470) | bevy_ecs (4.701) |
| `structural_iter/update_and_reap/base` | 2 | nagara_ecs (1.000) | shipyard (2.550) | flecs (5.902) | hecs (6.055) | bevy_ecs (9.478) |
| `tracking/read_changed/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `write/write_components/base` | 8 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `write/write_components/types` | 12 | flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.035) | bevy_ecs (2.068) |
| `write/write_components_block/block` | 2 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `write/write_components_block/types+block` | 10 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |

`bytes_op` rankings are in [leaderboard.csv](leaderboard.csv) alongside these two memory views. Timing and each memory metric are separate rankings; `n/a` is never treated as zero. Groups with a single measurable participant are kept in `leaderboard.csv` and marked `single participant`, but are omitted from these summary tables.

## Method and limitations

- `timings.csv` reports `ns_op` as the median of the measured round medians. `ns_entity_in_world` divides by the declared in-world entity count; no `ns/visited` or p95 value is invented.
- `0` is a measured zero, a blank cell is not measured, and `n/a` is not observable; any `n/a` values in `memory.csv` are excluded from memory leaderboards rather than treated as zero.
- Leaderboards use per-round normalisation to the fastest participant in each config (`nagara_ecs` included), take the median of the round ratios, give each config/workload equal weight via a geometric mean, and scale the best arm in each group to `1.0`. Places are competition ranks; ties share a place and are marked explicitly.
- Lane groups keep `base`, `types`, `block`, and `parallel` variants separate (including combinations such as `types+parallel`). A group contains only gate-valid configs and a common set of measured participants; unsupported or invalid arms are therefore absent from that comparison rather than ranked as zero.
- Memory allocation leaderboards cannot divide by a zero baseline. All-zero configs tie every participant at `1.0`; in a mixed zero/non-zero config the zero arms tie at `1.0` and the positive arms use a worse tier `1 + value/fastest_positive`, preserving order without division by zero. The tier counts are recorded per leaderboard row.
- The raw CSV records no benchmark run timestamp. The mtime range above is file metadata, not a run window. The recorded `commit` is what the harness wrote (benchmark repo HEAD); it does not fingerprint uncommitted files.

Do not rank these numbers against another host, commit, matrix revision, or fairness revision. This report describes only the raw rows in its input directory.
