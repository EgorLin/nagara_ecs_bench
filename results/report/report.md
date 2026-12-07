# Benchmark sweep report

Generated: **2026-12-07 01:05:28 UTC**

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
- Source file mtimes: 2026-12-07 00:25:03 to 2026-12-07 00:54:32 UTC (the raw CSV has no run timestamp)
- `checklist_revision`: `v2`
- Host: Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz
- `rustc`: rustc 1.99.1 (58cf8f9c3 2026-10-13) (Fedora 1.99.1-2.fc44)
- `commit`: `5646e48`
- Allocator: `system`
- Protocol values present: `gate`

## Validation

| Check | Value |
|---|---:|
| Raw rows loaded | 3690 |
| Distinct raw rows in `rounds.csv` | 3690 |
| Exact duplicate rows removed | 0 |
| Conflicting duplicate rounds removed | 0 |
| Cells | 246 |
| Gate-valid cells | 228 |
| Invalid cells | 18 |
| Cells with a count mismatch | 0 |
| Cells invalid by instability only (no mismatch) | 18 |
| Timing rows | 1230 |
| Memory rows | 1230 |
| Issue rows | 257 |
| Leaderboard rows | 924 |

Arm-cell status counts: `gate`=973, `instability`=80, `unsupported`=177.

### Coverage by family

| Family | Cells | Gate-valid | Invalid | Workloads |
|---|---:|---:|---:|---:|
| creation | 42 | 37 | 5 | 4 |
| despawn | 18 | 18 | 0 | 2 |
| lookup | 6 | 6 | 0 | 2 |
| mutation | 27 | 26 | 1 | 3 |
| parallel | 36 | 29 | 7 | 4 |
| query | 36 | 35 | 1 | 6 |
| read | 39 | 38 | 1 | 2 |
| structural_iter | 3 | 2 | 1 | 1 |
| tracking | 3 | 2 | 1 | 1 |
| write | 36 | 35 | 1 | 2 |

### Invalid cells

| Cell | Arms with issues |
|---|---|
| `creation/spawn_batch\|N=100000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=100000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_bundle\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_mixed\|N=1000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `mutation/remove_components\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=100000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=512\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `query/unused_query\|N=100000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `read/read_components\|N=1000\|C=2\|T=1024\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `structural_iter/iter_despawn_10pct\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `tracking/read_changed\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: unsupported; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components\|N=100000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |

### Unsupported reasons

| Reason | Arm-cells |
|---|---:|
| no built-in parallel query API | 36 |
| no dynamic per-component Changed query filter | 9 |
| no public contiguous-block API | 132 |

### Issue types

| Issue type | Rows |
|---|---:|
| instability | 80 |
| unsupported | 177 |

## Timing leaderboard by family and lane (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/base` | 25 | hecs (1.000) | shipyard (1.041) | nagara_ecs (1.183) | bevy_ecs (1.798) | flecs (5.412) |
| `creation/types` | 12 | shipyard (1.000) | hecs (1.126) | nagara_ecs (1.962) | bevy_ecs (2.063) | flecs (3.346) |
| `despawn/base` | 6 | nagara_ecs (1.000) | hecs (1.252) | bevy_ecs (4.276) | shipyard (4.390) | flecs (5.398) |
| `despawn/types` | 12 | hecs (1.000) | flecs (2.333) | bevy_ecs (3.986) | nagara_ecs (4.349) | shipyard (126.948) |
| `lookup/base` | 6 | nagara_ecs (1.000) | bevy_ecs (1.017) | hecs (1.448) | shipyard (2.873) | flecs (4.543) |
| `mutation/base` | 26 | nagara_ecs (1.000) | shipyard (1.417) | hecs (2.294) | bevy_ecs (3.484) | flecs (7.289) |
| `parallel/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.252) | — | — | — |
| `parallel/parallel` | 6 | bevy_ecs (1.000) | nagara_ecs (1.219) | flecs (1.285) | shipyard (1.600) | — |
| `parallel/types+parallel` | 20 | nagara_ecs (1.000) | shipyard (1.258) | flecs (1.389) | bevy_ecs (3.696) | — |
| `query/base` | 23 | bevy_ecs (1.000) | hecs (1.534) | nagara_ecs (1.543) | flecs (1.652) | shipyard (3.054) |
| `query/block` | 12 | flecs (1.000) | nagara_ecs (2.152) | — | — | — |
| `read/base` | 12 | flecs (1.000) | hecs (1.123) | bevy_ecs (1.128) | nagara_ecs (1.277) | shipyard (3.294) |
| `read/block` | 3 | nagara_ecs (1.000) | flecs (1.163) | — | — | — |
| `read/types` | 11 | nagara_ecs (1.000) | flecs (1.058) | shipyard (1.522) | hecs (1.647) | bevy_ecs (1.792) |
| `read/types+block` | 12 | nagara_ecs (1.000) | flecs (2.531) | — | — | — |
| `structural_iter/base` | 2 | hecs (1.000) | bevy_ecs (2.066) | shipyard (2.452) | flecs (2.482) | nagara_ecs (5.449) |
| `tracking/base` | 2 | nagara_ecs (1.000) | bevy_ecs (3.117) | — | — | — |
| `write/base` | 9 | flecs (1.000) | hecs (1.540) | bevy_ecs (1.658) | nagara_ecs (1.922) | shipyard (7.980) |
| `write/block` | 3 | nagara_ecs (1.000) | flecs (1.226) | — | — | — |
| `write/types` | 11 | nagara_ecs (1.000) | shipyard (1.344) | flecs (1.605) | hecs (2.640) | bevy_ecs (2.728) |
| `write/types+block` | 12 | nagara_ecs (1.000) | flecs (2.528) | — | — | — |

## Timing leaderboard by workload (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 9 | shipyard (1.000) | nagara_ecs (2.307) | hecs (2.703) | bevy_ecs (3.870) | flecs (6.154) |
| `creation/spawn_bundle/base` | 11 | hecs (1.000) | nagara_ecs (1.298) | bevy_ecs (1.607) | shipyard (1.738) | flecs (11.340) |
| `creation/spawn_bundle/types` | 12 | shipyard (1.000) | hecs (1.126) | nagara_ecs (1.962) | bevy_ecs (2.063) | flecs (3.346) |
| `creation/spawn_empty/base` | 3 | hecs (1.000) | shipyard (1.023) | nagara_ecs (1.158) | flecs (2.649) | bevy_ecs (3.535) |
| `creation/spawn_mixed/base` | 2 | hecs (1.000) | bevy_ecs (1.284) | nagara_ecs (1.527) | shipyard (1.786) | flecs (12.542) |
| `despawn/despawn_all_entities/base` | 3 | hecs (1.000) | nagara_ecs (1.837) | flecs (3.244) | bevy_ecs (3.362) | shipyard (3.440) |
| `despawn/despawn_all_entities/types` | 12 | hecs (1.000) | flecs (2.333) | bevy_ecs (3.986) | nagara_ecs (4.349) | shipyard (126.948) |
| `despawn/despawn_filtered_50pct/base` | 3 | nagara_ecs (1.000) | hecs (2.880) | bevy_ecs (9.990) | shipyard (10.296) | flecs (16.502) |
| `lookup/random_entity_get/base` | 3 | bevy_ecs (1.000) | nagara_ecs (1.119) | hecs (1.936) | shipyard (3.955) | flecs (5.866) |
| `lookup/random_entity_write/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.157) | hecs (1.212) | shipyard (2.336) | flecs (3.936) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | shipyard (1.748) | hecs (2.506) | bevy_ecs (3.119) | flecs (9.192) |
| `mutation/add_remove_c2/base` | 3 | nagara_ecs (1.000) | shipyard (1.322) | hecs (1.880) | bevy_ecs (3.022) | flecs (7.140) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) | shipyard (1.232) | hecs (2.563) | bevy_ecs (4.489) | flecs (5.902) |
| `parallel/par_read_heavy/parallel` | 2 | flecs (1.000) | nagara_ecs (1.007) | shipyard (1.103) | bevy_ecs (1.139) | — |
| `parallel/par_read_heavy/types+parallel` | 10 | nagara_ecs (1.000) | shipyard (1.112) | flecs (1.232) | bevy_ecs (3.515) | — |
| `parallel/par_write_components/parallel` | 2 | bevy_ecs (1.000) | nagara_ecs (2.335) | flecs (3.226) | shipyard (4.388) | — |
| `parallel/par_write_heavy/parallel` | 2 | flecs (1.000) | nagara_ecs (1.170) | shipyard (1.286) | bevy_ecs (1.334) | — |
| `parallel/par_write_heavy/types+parallel` | 10 | nagara_ecs (1.000) | shipyard (1.423) | flecs (1.566) | bevy_ecs (3.886) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.252) | — | — | — |
| `query/multi_query/base` | 3 | bevy_ecs (1.000) | flecs (1.133) | nagara_ecs (1.414) | hecs (2.237) | shipyard (2.454) |
| `query/read_filtered/base` | 3 | bevy_ecs (1.000) | hecs (1.074) | flecs (1.432) | nagara_ecs (2.401) | shipyard (5.706) |
| `query/read_fragmented/base` | 12 | bevy_ecs (1.000) | hecs (1.087) | flecs (1.419) | nagara_ecs (2.177) | shipyard (7.077) |
| `query/read_fragmented_block/block` | 12 | flecs (1.000) | nagara_ecs (2.152) | — | — | — |
| `query/read_optional/base` | 3 | flecs (1.000) | shipyard (1.339) | bevy_ecs (1.723) | hecs (1.781) | nagara_ecs (1.827) |
| `query/unused_query/base` | 2 | bevy_ecs (1.000) | nagara_ecs (1.117) | hecs (3.149) | shipyard (3.449) | flecs (9.211) |
| `read/read_components/base` | 12 | flecs (1.000) | hecs (1.123) | bevy_ecs (1.128) | nagara_ecs (1.277) | shipyard (3.294) |
| `read/read_components/types` | 11 | nagara_ecs (1.000) | flecs (1.058) | shipyard (1.522) | hecs (1.647) | bevy_ecs (1.792) |
| `read/read_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.163) | — | — | — |
| `read/read_components_block/types+block` | 12 | nagara_ecs (1.000) | flecs (2.531) | — | — | — |
| `structural_iter/iter_despawn_10pct/base` | 2 | hecs (1.000) | bevy_ecs (2.066) | shipyard (2.452) | flecs (2.482) | nagara_ecs (5.449) |
| `tracking/read_changed/base` | 2 | nagara_ecs (1.000) | bevy_ecs (3.117) | — | — | — |
| `write/write_components/base` | 9 | flecs (1.000) | hecs (1.540) | bevy_ecs (1.658) | nagara_ecs (1.922) | shipyard (7.980) |
| `write/write_components/types` | 11 | nagara_ecs (1.000) | shipyard (1.344) | flecs (1.605) | hecs (2.640) | bevy_ecs (2.728) |
| `write/write_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.226) | — | — | — |
| `write/write_components_block/types+block` | 12 | nagara_ecs (1.000) | flecs (2.528) | — | — | — |

## Live-bytes leaderboard (bytes/entity, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 9 | hecs (1.000) | nagara_ecs (1.384) | shipyard (1.629) | bevy_ecs (2.499) | flecs (11.034) |
| `creation/spawn_bundle/base` | 11 | hecs (1.000) | nagara_ecs (1.014) | shipyard (1.706) | bevy_ecs (2.310) | flecs (6.189) |
| `creation/spawn_bundle/types` | 12 | hecs (1.000) | shipyard (2.250) | flecs (2.604) | bevy_ecs (2.966) | nagara_ecs (10.843) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | nagara_ecs (1.129) | hecs (1.561) | bevy_ecs (4.093) | flecs (15.841) |
| `creation/spawn_mixed/base` | 2 | nagara_ecs (1.000) | hecs (1.139) | shipyard (2.095) | bevy_ecs (2.553) | flecs (2.804) |
| `despawn/despawn_all_entities/base` | 3 | nagara_ecs (1.000) | hecs (1.142) | shipyard (1.600) | bevy_ecs (3.524) | flecs (7.158) |
| `despawn/despawn_all_entities/types` | 12 | hecs (1.000) | shipyard (2.064) | flecs (2.413) | bevy_ecs (3.315) | nagara_ecs (9.837) |
| `despawn/despawn_filtered_50pct/base` | 3 | hecs (1.000) | nagara_ecs (1.029) | shipyard (1.660) | bevy_ecs (2.852) | flecs (7.434) |
| `lookup/random_entity_get/base` | 3 | nagara_ecs (1.000) | hecs (1.029) | shipyard (1.512) | bevy_ecs (2.233) | flecs (6.386) |
| `lookup/random_entity_write/base` | 3 | nagara_ecs (1.000) | hecs (1.029) | shipyard (1.512) | bevy_ecs (2.233) | flecs (6.386) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | hecs (1.228) | shipyard (1.841) | bevy_ecs (3.115) | flecs (6.924) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | shipyard (1.154) | nagara_ecs (1.440) | bevy_ecs (3.867) | flecs (9.938) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) | hecs (1.105) | shipyard (1.682) | bevy_ecs (3.818) | flecs (6.518) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.047) | bevy_ecs (3.089) | flecs (3.775) | — |
| `parallel/par_read_heavy/types+parallel` | 10 | shipyard (1.000) | flecs (1.196) | bevy_ecs (1.347) | nagara_ecs (5.059) | — |
| `parallel/par_write_components/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.047) | bevy_ecs (3.089) | flecs (3.775) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.047) | bevy_ecs (3.089) | flecs (3.775) | — |
| `parallel/par_write_heavy/types+parallel` | 10 | flecs (1.000) | bevy_ecs (1.108) | shipyard (1.152) | nagara_ecs (4.662) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | nagara_ecs (1.000) | flecs (7.524) | — | — | — |
| `query/multi_query/base` | 3 | nagara_ecs (1.000) | hecs (1.036) | shipyard (1.597) | bevy_ecs (2.456) | flecs (7.217) |
| `query/read_filtered/base` | 3 | hecs (1.000) | nagara_ecs (1.077) | shipyard (1.738) | bevy_ecs (2.326) | flecs (6.504) |
| `query/read_fragmented/base` | 12 | hecs (1.000) | nagara_ecs (1.065) | shipyard (1.466) | bevy_ecs (2.402) | flecs (7.429) |
| `query/read_fragmented_block/block` | 12 | nagara_ecs (1.000) | flecs (6.975) | — | — | — |
| `query/read_optional/base` | 3 | hecs (1.000) | nagara_ecs (1.074) | shipyard (1.488) | bevy_ecs (2.401) | flecs (7.503) |
| `query/unused_query/base` | 2 | hecs (1.000) | nagara_ecs (1.011) | shipyard (1.212) | bevy_ecs (2.513) | flecs (17.032) |
| `read/read_components/base` | 12 | nagara_ecs (1.000) | hecs (1.019) | shipyard (1.716) | bevy_ecs (2.353) | flecs (6.131) |
| `read/read_components/types` | 11 | hecs (1.000) | flecs (2.726) | shipyard (2.770) | bevy_ecs (2.820) | nagara_ecs (11.880) |
| `read/read_components_block/block` | 3 | nagara_ecs (1.000) | flecs (7.193) | — | — | — |
| `read/read_components_block/types+block` | 12 | flecs (1.000) | nagara_ecs (4.164) | — | — | — |
| `structural_iter/iter_despawn_10pct/base` | 2 | nagara_ecs (1.000) | hecs (1.361) | shipyard (2.047) | bevy_ecs (3.224) | flecs (3.918) |
| `tracking/read_changed/base` | 2 | nagara_ecs (1.000) | bevy_ecs (2.855) | — | — | — |
| `write/write_components/base` | 9 | hecs (1.000) | nagara_ecs (1.000) | shipyard (1.881) | bevy_ecs (2.265) | flecs (5.441) |
| `write/write_components/types` | 11 | hecs (1.000) | shipyard (2.022) | flecs (2.671) | bevy_ecs (3.012) | nagara_ecs (10.831) |
| `write/write_components_block/block` | 3 | nagara_ecs (1.000) | flecs (7.193) | — | — | — |
| `write/write_components_block/types+block` | 12 | flecs (1.000) | nagara_ecs (4.164) | — | — | — |

## Timed-allocation leaderboard (allocs/pass, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 9 | hecs (1.000) | bevy_ecs (3.343) | flecs (5.377) | nagara_ecs (13.777) | shipyard (34.599) |
| `creation/spawn_bundle/base` | 11 | hecs (1.000) | flecs (1.714) | bevy_ecs (2.771) | nagara_ecs (4.001) | shipyard (18.724) |
| `creation/spawn_bundle/types` | 12 | flecs (1.000) | hecs (10.485) | nagara_ecs (19.274) | shipyard (22.521) | bevy_ecs (36.462) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | hecs (1.748) | flecs (2.742) | bevy_ecs (2.916) | nagara_ecs (4.372) |
| `creation/spawn_mixed/base` | 2 | hecs (1.000) | flecs (1.019) | bevy_ecs (3.138) | nagara_ecs (3.568) | shipyard (20.351) |
| `despawn/despawn_all_entities/base` | 3 | flecs (1.000) / shipyard (1.000) | — | nagara_ecs (2.000) | hecs (4.762) | bevy_ecs (11.074) |
| `despawn/despawn_all_entities/types` | 12 | flecs (1.000) / shipyard (1.000) | — | nagara_ecs (1.587) | hecs (2.086) | bevy_ecs (120.668) |
| `despawn/despawn_filtered_50pct/base` | 3 | shipyard (1.000) | nagara_ecs (7.652) | hecs (16.411) | flecs (26.127) | bevy_ecs (43.096) |
| `lookup/random_entity_get/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / hecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | — |
| `lookup/random_entity_write/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / hecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | — |
| `mutation/add_components/base` | 12 | flecs (1.000) | hecs (1.097) | nagara_ecs (2.191) | bevy_ecs (3.079) | shipyard (16.068) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | flecs (1.136) | bevy_ecs (3.123) | nagara_ecs (3.154) | shipyard (20.061) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | hecs (4.646) | bevy_ecs (15.792) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (2.100) | — |
| `parallel/par_read_heavy/types+parallel` | 10 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (194.422) | — |
| `parallel/par_write_components/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (2.100) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (2.100) | — |
| `parallel/par_write_heavy/types+parallel` | 10 | nagara_ecs (1.000) / shipyard (1.000) | — | flecs (2.000) | bevy_ecs (183.273) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | nagara_ecs (1.000) | flecs (2.000) | — | — | — |
| `query/multi_query/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/read_filtered/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/read_fragmented/base` | 12 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/read_fragmented_block/block` | 12 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `query/read_optional/base` | 3 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `query/unused_query/base` | 2 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) | — | — | shipyard (2.000) | hecs (3.000) |
| `read/read_components/base` | 12 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `read/read_components/types` | 11 | flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.038) | bevy_ecs (2.067) |
| `read/read_components_block/block` | 3 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `read/read_components_block/types+block` | 12 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `structural_iter/iter_despawn_10pct/base` | 2 | nagara_ecs (1.000) | shipyard (2.000) | flecs (3.318) | hecs (3.375) | bevy_ecs (4.718) |
| `tracking/read_changed/base` | 2 | bevy_ecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `write/write_components/base` | 9 | bevy_ecs (1.000) / flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — | hecs (2.000) |
| `write/write_components/types` | 11 | flecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.025) | bevy_ecs (2.074) |
| `write/write_components_block/block` | 3 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |
| `write/write_components_block/types+block` | 12 | flecs (1.000) / nagara_ecs (1.000) | — | — | — | — |

`bytes_op` rankings are in [leaderboard.csv](leaderboard.csv) alongside these two memory views. Timing and each memory metric are separate rankings; `n/a` is never treated as zero. Groups with a single measurable participant are kept in `leaderboard.csv` and marked `single participant`, but are omitted from these summary tables.

## Method and limitations

- `timings.csv` reports `ns_op` as the median of the measured round medians. `ns_entity_in_world` divides by the declared in-world entity count; no `ns/visited` or p95 value is invented.
- `0` is a measured zero, a blank cell is not measured, and `n/a` is not observable; any `n/a` values in `memory.csv` are excluded from memory leaderboards rather than treated as zero.
- Leaderboards use per-round normalisation to the fastest participant in each config (`nagara_ecs` included), take the median of the round ratios, give each config/workload equal weight via a geometric mean, and scale the best arm in each group to `1.0`. Places are competition ranks; ties share a place and are marked explicitly.
- Lane groups keep `base`, `types`, `block`, and `parallel` variants separate (including combinations such as `types+parallel`). A group contains only gate-valid configs and a common set of measured participants; unsupported or invalid arms are therefore absent from that comparison rather than ranked as zero.
- Memory allocation leaderboards cannot divide by a zero baseline. All-zero configs tie every participant at `1.0`; in a mixed zero/non-zero config the zero arms tie at `1.0` and the positive arms use a worse tier `1 + value/fastest_positive`, preserving order without division by zero. The tier counts are recorded per leaderboard row.
- The raw CSV records no benchmark run timestamp. The mtime range above is file metadata, not a run window. The recorded `commit` is what the harness wrote (benchmark repo HEAD); it does not fingerprint uncommitted files.

Do not rank these numbers against another host, commit, matrix revision, or fairness revision. This report describes only the raw rows in its input directory.
