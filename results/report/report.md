# Benchmark sweep report

Generated: **2026-11-28 13:42:42 UTC**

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

- Input files: **42**
- Source file mtimes: 2026-11-28 12:55:51 to 2026-11-28 13:36:58 UTC (the raw CSV has no run timestamp)
- `checklist_revision`: `v1`
- Host: Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz
- `rustc`: rustc 1.99.1 (58cf8f9c3 2026-10-13)
- `commit`: `e6a96d8`
- Allocator: `system`
- Protocol values present: `gate`

## Validation

| Check | Value |
|---|---:|
| Raw rows loaded | 3465 |
| Distinct raw rows in `rounds.csv` | 3465 |
| Exact duplicate rows removed | 0 |
| Conflicting duplicate rounds removed | 0 |
| Cells | 231 |
| Gate-valid cells | 211 |
| Invalid cells | 20 |
| Cells with a count mismatch | 0 |
| Cells invalid by instability only (no mismatch) | 20 |
| Timing rows | 1155 |
| Memory rows | 1155 |
| Issue rows | 261 |
| Leaderboard rows | 604 |

Arm-cell status counts: `gate`=894, `instability`=84, `unsupported`=177.

### Coverage by family

| Family | Cells | Gate-valid | Invalid | Workloads |
|---|---:|---:|---:|---:|
| creation | 39 | 33 | 6 | 3 |
| iteration | 75 | 72 | 3 | 8 |
| lookup | 3 | 3 | 0 | 1 |
| mutation | 42 | 41 | 1 | 4 |
| parallel | 36 | 29 | 7 | 4 |
| write | 36 | 33 | 3 | 2 |

### Invalid cells

| Cell | Arms with issues |
|---|---|
| `creation/spawn_batch\|N=100000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=1000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_bundle\|N=100000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_bundle\|N=100000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `iteration/read_components_block\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `iteration/read_fragmented\|N=1000\|C=2\|T=1\|L=random` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `iteration/unused_query\|N=1000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `mutation/remove_components\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=512\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=512\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `write/write_components_block\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components_block\|N=10000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components\|N=100000\|C=4\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |

### Unsupported reasons

| Reason | Arm-cells |
|---|---:|
| no built-in parallel query API | 36 |
| no dynamic per-component Changed query filter | 9 |
| no public contiguous-block API | 132 |

### Issue types

| Issue type | Rows |
|---|---:|
| instability | 84 |
| unsupported | 177 |

## Timing leaderboard by family and lane (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/base` | 21 | shipyard (1.000) | hecs (1.084) | nagara_ecs (1.376) | bevy_ecs (2.074) | flecs (4.070) |
| `creation/types` | 12 | shipyard (1.000) | hecs (1.080) | nagara_ecs (1.750) | bevy_ecs (1.959) | flecs (3.213) |
| `iteration/base` | 34 | bevy_ecs (1.000) | nagara_ecs (1.017) | — | — | — |
| `iteration/block` | 15 | flecs (1.000) | nagara_ecs (1.459) | — | — | — |
| `iteration/types` | 12 | nagara_ecs (1.000) | flecs (1.279) | shipyard (1.479) | hecs (2.153) | bevy_ecs (2.469) |
| `iteration/types+block` | 11 | nagara_ecs (1.000) | flecs (2.000) | — | — | — |
| `lookup/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.001) | hecs (1.797) | shipyard (3.686) | flecs (5.776) |
| `mutation/base` | 29 | nagara_ecs (1.000) | hecs (1.793) | shipyard (1.804) | bevy_ecs (3.457) | flecs (5.735) |
| `mutation/types` | 12 | hecs (1.000) | flecs (2.480) | bevy_ecs (3.955) | nagara_ecs (14.089) | shipyard (129.848) |
| `parallel/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.188) | — | — | — |
| `parallel/parallel` | 6 | flecs (1.000) | nagara_ecs (1.000) | bevy_ecs (1.014) | shipyard (1.443) | — |
| `parallel/types+parallel` | 20 | nagara_ecs (1.000) | shipyard (1.223) | flecs (1.302) | bevy_ecs (3.746) | — |
| `write/base` | 8 | flecs (1.000) | hecs (1.243) | bevy_ecs (1.661) | nagara_ecs (1.703) | shipyard (5.430) |
| `write/block` | 3 | nagara_ecs (1.000) | flecs (1.146) | — | — | — |
| `write/types` | 12 | nagara_ecs (1.000) | shipyard (1.109) | flecs (1.115) | hecs (1.860) | bevy_ecs (2.000) |
| `write/types+block` | 10 | nagara_ecs (1.000) | flecs (1.984) | — | — | — |

## Timing leaderboard by workload (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 8 | shipyard (1.000) | hecs (2.475) | bevy_ecs (3.155) | nagara_ecs (3.212) | flecs (4.264) |
| `creation/spawn_bundle/base` | 10 | hecs (1.000) | nagara_ecs (1.283) | bevy_ecs (1.658) | shipyard (1.846) | flecs (11.704) |
| `creation/spawn_bundle/types` | 12 | shipyard (1.000) | hecs (1.080) | nagara_ecs (1.750) | bevy_ecs (1.959) | flecs (3.213) |
| `creation/spawn_empty/base` | 3 | hecs (1.000) | shipyard (1.054) | nagara_ecs (1.228) | flecs (2.627) | bevy_ecs (3.315) |
| `iteration/multi_query/base` | 3 | flecs (1.000) | bevy_ecs (1.029) | nagara_ecs (1.233) | hecs (1.993) | shipyard (2.186) |
| `iteration/read_changed/base` | 3 | nagara_ecs (1.000) | bevy_ecs (2.543) | — | — | — |
| `iteration/read_components/base` | 12 | hecs (1.000) | flecs (1.061) | bevy_ecs (1.420) | nagara_ecs (1.481) | shipyard (3.891) |
| `iteration/read_components/types` | 12 | nagara_ecs (1.000) | flecs (1.279) | shipyard (1.479) | hecs (2.153) | bevy_ecs (2.469) |
| `iteration/read_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.130) | — | — | — |
| `iteration/read_components_block/types+block` | 11 | nagara_ecs (1.000) | flecs (2.000) | — | — | — |
| `iteration/read_filtered/base` | 3 | hecs (1.000) | flecs (1.306) | bevy_ecs (1.349) | nagara_ecs (3.463) | shipyard (5.043) |
| `iteration/read_fragmented/base` | 11 | hecs (1.000) | flecs (1.225) | bevy_ecs (1.371) | nagara_ecs (2.894) | shipyard (6.823) |
| `iteration/read_fragmented_block/block` | 12 | flecs (1.000) | nagara_ecs (2.403) | — | — | — |
| `iteration/unused_query/base` | 2 | nagara_ecs (1.000) | bevy_ecs (2.410) | hecs (3.239) | shipyard (3.506) | flecs (7.864) |
| `lookup/random_entity_get/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.001) | hecs (1.797) | shipyard (3.686) | flecs (5.776) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | shipyard (2.014) | hecs (2.716) | bevy_ecs (3.447) | flecs (10.030) |
| `mutation/add_remove_c2/base` | 3 | nagara_ecs (1.000) | shipyard (1.589) | hecs (1.998) | bevy_ecs (3.517) | flecs (7.707) |
| `mutation/despawn_all_entities/base` | 3 | hecs (1.000) | nagara_ecs (1.578) | flecs (3.107) | shipyard (3.324) | bevy_ecs (3.329) |
| `mutation/despawn_all_entities/types` | 12 | hecs (1.000) | flecs (2.480) | bevy_ecs (3.955) | nagara_ecs (14.089) | shipyard (129.848) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) | shipyard (1.571) | hecs (3.002) | bevy_ecs (5.586) | flecs (7.105) |
| `parallel/par_read_heavy/parallel` | 3 | flecs (1.000) | bevy_ecs (1.007) | shipyard (1.080) | nagara_ecs (1.091) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | nagara_ecs (1.000) | shipyard (1.271) | flecs (1.329) | bevy_ecs (4.169) | — |
| `parallel/par_write_components/parallel` | 1 | bevy_ecs (1.000) | nagara_ecs (1.028) | flecs (1.214) | shipyard (2.755) | — |
| `parallel/par_write_heavy/parallel` | 2 | flecs (1.000) | nagara_ecs (1.082) | shipyard (1.225) | bevy_ecs (1.256) | — |
| `parallel/par_write_heavy/types+parallel` | 9 | nagara_ecs (1.000) | shipyard (1.177) | flecs (1.275) | bevy_ecs (3.365) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.188) | — | — | — |
| `write/write_components/base` | 8 | flecs (1.000) | hecs (1.243) | bevy_ecs (1.661) | nagara_ecs (1.703) | shipyard (5.430) |
| `write/write_components/types` | 12 | nagara_ecs (1.000) | shipyard (1.109) | flecs (1.115) | hecs (1.860) | bevy_ecs (2.000) |
| `write/write_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.146) | — | — | — |
| `write/write_components_block/types+block` | 10 | nagara_ecs (1.000) | flecs (1.984) | — | — | — |

## Live-bytes leaderboard (bytes/entity, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 |
|---|---:|---|---|---|---|
| `creation/spawn_batch/base` | 8 | hecs (1.000) | nagara_ecs (1.088) | shipyard (1.730) | bevy_ecs (2.435) |
| `creation/spawn_bundle/base` | 10 | nagara_ecs (1.000) | hecs (1.051) | shipyard (1.739) | bevy_ecs (2.455) |
| `creation/spawn_bundle/types` | 12 | hecs (1.000) | shipyard (2.250) | bevy_ecs (2.966) | nagara_ecs (10.758) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | nagara_ecs (1.129) | hecs (1.561) | bevy_ecs (4.093) |
| `iteration/multi_query/base` | 3 | nagara_ecs (1.000) | hecs (1.123) | shipyard (1.731) | bevy_ecs (2.663) |
| `iteration/read_changed/base` | 3 | nagara_ecs (1.000) | bevy_ecs (2.468) | — | — |
| `iteration/read_components/base` | 12 | nagara_ecs (1.000) | hecs (1.093) | shipyard (1.840) | bevy_ecs (2.524) |
| `iteration/read_components/types` | 12 | hecs (1.000) | shipyard (2.240) | bevy_ecs (2.954) | nagara_ecs (10.713) |
| `iteration/read_filtered/base` | 3 | hecs (1.000) | nagara_ecs (1.009) | shipyard (1.738) | bevy_ecs (2.326) |
| `iteration/read_fragmented/base` | 11 | nagara_ecs (1.000) | hecs (1.065) | shipyard (1.575) | bevy_ecs (2.533) |
| `iteration/unused_query/base` | 2 | nagara_ecs (1.000) | hecs (1.460) | shipyard (1.743) | bevy_ecs (3.460) |
| `lookup/random_entity_get/base` | 3 | nagara_ecs (1.000) | hecs (1.104) | shipyard (1.622) | bevy_ecs (2.397) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | hecs (1.229) | shipyard (1.842) | bevy_ecs (3.116) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | shipyard (1.154) | nagara_ecs (1.440) | bevy_ecs (3.867) |
| `mutation/despawn_all_entities/base` | 3 | nagara_ecs (1.000) | hecs (1.240) | shipyard (1.736) | bevy_ecs (3.824) |
| `mutation/despawn_all_entities/types` | 12 | hecs (1.000) | shipyard (2.064) | bevy_ecs (3.315) | nagara_ecs (9.760) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) | hecs (1.187) | shipyard (1.806) | bevy_ecs (4.099) |
| `parallel/par_read_heavy/parallel` | 3 | nagara_ecs (1.000) | shipyard (1.738) | bevy_ecs (2.657) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | shipyard (1.000) | bevy_ecs (1.097) | nagara_ecs (4.343) | — |
| `parallel/par_write_components/parallel` | 1 | nagara_ecs (1.000) | shipyard (2.068) | bevy_ecs (3.032) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.167) | bevy_ecs (3.270) | — |
| `parallel/par_write_heavy/types+parallel` | 9 | bevy_ecs (1.000) | shipyard (1.013) | nagara_ecs (3.960) | — |
| `write/write_components/base` | 8 | nagara_ecs (1.000) | hecs (1.029) | shipyard (1.932) | bevy_ecs (2.342) |
| `write/write_components/types` | 12 | hecs (1.000) | shipyard (2.240) | bevy_ecs (2.954) | nagara_ecs (10.713) |

## Timed-allocation leaderboard (allocs/pass, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 |
|---|---:|---|---|---|---|
| `creation/spawn_batch/base` | 8 | hecs (1.000) | bevy_ecs (3.459) | nagara_ecs (26.879) | shipyard (86.561) |
| `creation/spawn_bundle/base` | 10 | hecs (1.000) | nagara_ecs (2.486) | bevy_ecs (2.744) | shipyard (12.297) |
| `creation/spawn_bundle/types` | 12 | hecs (1.000) | nagara_ecs (1.649) | shipyard (2.148) | bevy_ecs (3.478) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | hecs (1.748) | bevy_ecs (2.916) | nagara_ecs (4.372) |
| `iteration/multi_query/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/read_changed/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) | — | — | — |
| `iteration/read_components/base` | 12 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/read_components/types` | 12 | shipyard (1.000) | nagara_ecs (2.000) | hecs (4.822) | bevy_ecs (4.960) |
| `iteration/read_filtered/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/read_fragmented/base` | 11 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/unused_query/base` | 2 | bevy_ecs (1.000) / nagara_ecs (1.000) | — | shipyard (2.000) | hecs (3.000) |
| `lookup/random_entity_get/base` | 3 | bevy_ecs (1.000) / hecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — |
| `mutation/add_components/base` | 12 | hecs (1.000) | nagara_ecs (1.994) | bevy_ecs (2.802) | shipyard (14.625) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | bevy_ecs (3.123) | nagara_ecs (3.154) | shipyard (20.061) |
| `mutation/despawn_all_entities/base` | 3 | shipyard (1.000) | nagara_ecs (2.000) | hecs (4.762) | bevy_ecs (11.074) |
| `mutation/despawn_all_entities/types` | 12 | shipyard (1.000) | nagara_ecs (1.587) | hecs (2.086) | bevy_ecs (120.668) |
| `mutation/remove_components/base` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | hecs (2.000) | bevy_ecs (5.216) |
| `parallel/par_read_heavy/parallel` | 3 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | shipyard (1.000) | nagara_ecs (2.000) | bevy_ecs (633.076) | — |
| `parallel/par_write_components/parallel` | 1 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_write_heavy/types+parallel` | 9 | shipyard (1.000) | nagara_ecs (2.000) | bevy_ecs (356.191) | — |
| `write/write_components/base` | 8 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `write/write_components/types` | 12 | shipyard (1.000) | nagara_ecs (2.000) | hecs (3.135) | bevy_ecs (3.216) |

`bytes_op` rankings are in [leaderboard.csv](leaderboard.csv) alongside these two memory views. Timing and each memory metric are separate rankings; `n/a` is never treated as zero. Groups with a single measurable participant are kept in `leaderboard.csv` and marked `single participant`, but are omitted from these summary tables.

## Method and limitations

- `timings.csv` reports `ns_op` as the median of the measured round medians. `ns_entity_in_world` divides by the declared in-world entity count; no `ns/visited` or p95 value is invented.
- `0` is a measured zero, a blank cell is not measured, and `n/a` is not observable. Flecs C-allocator values stay `n/a` in `memory.csv` and are excluded from memory leaderboards, not treated as zero.
- Leaderboards use per-round normalisation to the fastest participant in each config (`nagara_ecs` included), take the median of the round ratios, give each config/workload equal weight via a geometric mean, and scale the best arm in each group to `1.0`. Places are competition ranks; ties share a place and are marked explicitly.
- Lane groups keep `base`, `types`, `block`, and `parallel` variants separate (including combinations such as `types+parallel`). A group contains only gate-valid configs and a common set of measured participants; unsupported or invalid arms are therefore absent from that comparison rather than ranked as zero.
- Memory allocation leaderboards cannot divide by a zero baseline. All-zero configs tie every participant at `1.0`; in a mixed zero/non-zero config the zero arms tie at `1.0` and the positive arms use a worse tier `1 + value/fastest_positive`, preserving order without division by zero. The tier counts are recorded per leaderboard row.
- The raw CSV records no benchmark run timestamp. The mtime range above is file metadata, not a run window. The recorded `commit` is what the harness wrote (benchmark repo HEAD); it does not fingerprint uncommitted files.

Do not rank these numbers against another host, commit, matrix revision, or fairness revision. This report describes only the raw rows in its input directory.
