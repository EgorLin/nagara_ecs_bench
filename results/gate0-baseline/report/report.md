# Benchmark sweep report

Generated: **2026-12-05 22:32:18 UTC**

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
- Source file mtimes: 2026-12-05 21:35:12 to 2026-12-05 22:32:15 UTC (the raw CSV has no run timestamp)
- `checklist_revision`: `v1`
- Host: Intel(R) Core(TM) i5-8300H CPU @ 2.30GHz
- `rustc`: rustc 1.99.1 (58cf8f9c3 2026-10-13)
- `commit`: `ce0248f`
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
| Gate-valid cells | 214 |
| Invalid cells | 17 |
| Cells with a count mismatch | 0 |
| Cells invalid by instability only (no mismatch) | 17 |
| Timing rows | 1155 |
| Memory rows | 1155 |
| Issue rows | 247 |
| Leaderboard rows | 604 |

Arm-cell status counts: `gate`=908, `instability`=70, `unsupported`=177.

### Coverage by family

| Family | Cells | Gate-valid | Invalid | Workloads |
|---|---:|---:|---:|---:|
| creation | 39 | 34 | 5 | 3 |
| iteration | 75 | 73 | 2 | 8 |
| lookup | 3 | 3 | 0 | 1 |
| mutation | 42 | 40 | 2 | 4 |
| parallel | 36 | 30 | 6 | 4 |
| write | 36 | 34 | 2 | 2 |

### Invalid cells

| Cell | Arms with issues |
|---|---|
| `creation/spawn_batch\|N=100000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_batch\|N=10000\|C=8\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `creation/spawn_bundle\|N=100000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `iteration/read_components_block\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `iteration/read_components\|N=100000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `mutation/remove_components\|N=100000\|C=1\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `mutation/remove_components\|N=100000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: instability; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_read_heavy\|N=1000\|C=2\|T=512\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=100000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_components\|N=1000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=10000\|C=2\|T=1\|L=dense` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `parallel/par_write_heavy\|N=1000\|C=2\|T=512\|L=type_fragmented` | bevy_ecs: instability; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: instability |
| `write/write_components_block\|N=10000\|C=2\|T=256\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |
| `write/write_components_block\|N=10000\|C=2\|T=64\|L=type_fragmented` | bevy_ecs: unsupported; flecs: instability; hecs: unsupported; nagara_ecs: instability; shipyard: unsupported |

### Unsupported reasons

| Reason | Arm-cells |
|---|---:|
| no built-in parallel query API | 36 |
| no dynamic per-component Changed query filter | 9 |
| no public contiguous-block API | 132 |

### Issue types

| Issue type | Rows |
|---|---:|
| instability | 70 |
| unsupported | 177 |

## Timing leaderboard by family and lane (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/base` | 22 | shipyard (1.000) | hecs (1.164) | nagara_ecs (1.436) | bevy_ecs (2.157) | flecs (4.720) |
| `creation/types` | 12 | shipyard (1.000) | hecs (1.126) | nagara_ecs (1.786) | bevy_ecs (2.001) | flecs (3.286) |
| `iteration/base` | 36 | bevy_ecs (1.000) | nagara_ecs (1.249) | — | — | — |
| `iteration/block` | 15 | flecs (1.000) | nagara_ecs (1.441) | — | — | — |
| `iteration/types` | 11 | nagara_ecs (1.000) | shipyard (1.763) | flecs (1.857) | hecs (3.111) | bevy_ecs (3.414) |
| `iteration/types+block` | 11 | nagara_ecs (1.000) | flecs (2.686) | — | — | — |
| `lookup/base` | 3 | bevy_ecs (1.000) | nagara_ecs (1.087) | hecs (2.015) | shipyard (4.136) | flecs (6.426) |
| `mutation/base` | 28 | nagara_ecs (1.000) | shipyard (1.659) | hecs (1.682) | bevy_ecs (3.203) | flecs (5.353) |
| `mutation/types` | 12 | hecs (1.000) | flecs (2.335) | bevy_ecs (4.006) | nagara_ecs (14.151) | shipyard (129.867) |
| `parallel/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.218) | — | — | — |
| `parallel/parallel` | 5 | bevy_ecs (1.000) | flecs (1.725) | nagara_ecs (1.758) | shipyard (1.933) | — |
| `parallel/types+parallel` | 22 | nagara_ecs (1.000) | shipyard (1.071) | flecs (1.185) | bevy_ecs (3.127) | — |
| `write/base` | 9 | flecs (1.000) | hecs (1.450) | nagara_ecs (1.770) | bevy_ecs (2.185) | shipyard (5.396) |
| `write/block` | 3 | nagara_ecs (1.000) | flecs (1.169) | — | — | — |
| `write/types` | 12 | nagara_ecs (1.000) | flecs (1.354) | shipyard (1.366) | hecs (2.219) | bevy_ecs (2.590) |
| `write/types+block` | 10 | nagara_ecs (1.000) | flecs (2.841) | — | — | — |

## Timing leaderboard by workload (lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 | #5 |
|---|---:|---|---|---|---|---|
| `creation/spawn_batch/base` | 8 | shipyard (1.000) | hecs (2.805) | bevy_ecs (3.263) | nagara_ecs (3.481) | flecs (6.113) |
| `creation/spawn_bundle/base` | 11 | hecs (1.000) | nagara_ecs (1.219) | bevy_ecs (1.615) | shipyard (1.745) | flecs (11.379) |
| `creation/spawn_bundle/types` | 12 | shipyard (1.000) | hecs (1.126) | nagara_ecs (1.786) | bevy_ecs (2.001) | flecs (3.286) |
| `creation/spawn_empty/base` | 3 | hecs (1.000) | shipyard (1.019) | nagara_ecs (1.242) | flecs (2.689) | bevy_ecs (3.386) |
| `iteration/multi_query/base` | 3 | flecs (1.000) | bevy_ecs (1.030) | nagara_ecs (1.092) | hecs (1.997) | shipyard (2.540) |
| `iteration/read_changed/base` | 3 | nagara_ecs (1.000) | bevy_ecs (3.525) | — | — | — |
| `iteration/read_components/base` | 12 | flecs (1.000) | bevy_ecs (1.007) | hecs (1.048) | nagara_ecs (1.449) | shipyard (3.751) |
| `iteration/read_components/types` | 11 | nagara_ecs (1.000) | shipyard (1.763) | flecs (1.857) | hecs (3.111) | bevy_ecs (3.414) |
| `iteration/read_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.139) | — | — | — |
| `iteration/read_components_block/types+block` | 11 | nagara_ecs (1.000) | flecs (2.686) | — | — | — |
| `iteration/read_filtered/base` | 3 | bevy_ecs (1.000) | hecs (1.085) | flecs (1.409) | nagara_ecs (3.688) | shipyard (5.445) |
| `iteration/read_fragmented/base` | 12 | bevy_ecs (1.000) | hecs (1.098) | flecs (1.410) | nagara_ecs (3.001) | shipyard (7.385) |
| `iteration/read_fragmented_block/block` | 12 | flecs (1.000) | nagara_ecs (2.366) | — | — | — |
| `iteration/unused_query/base` | 3 | nagara_ecs (1.000) | bevy_ecs (1.261) | hecs (2.731) | shipyard (3.018) | flecs (8.520) |
| `lookup/random_entity_get/base` | 3 | bevy_ecs (1.000) | nagara_ecs (1.087) | hecs (2.015) | shipyard (4.136) | flecs (6.426) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | shipyard (1.762) | hecs (2.441) | bevy_ecs (3.020) | flecs (8.878) |
| `mutation/add_remove_c2/base` | 3 | nagara_ecs (1.000) | shipyard (1.351) | hecs (1.761) | bevy_ecs (3.062) | flecs (6.781) |
| `mutation/despawn_all_entities/base` | 3 | hecs (1.000) | nagara_ecs (1.491) | flecs (3.217) | shipyard (3.473) | bevy_ecs (3.573) |
| `mutation/despawn_all_entities/types` | 12 | hecs (1.000) | flecs (2.335) | bevy_ecs (4.006) | nagara_ecs (14.151) | shipyard (129.867) |
| `mutation/remove_components/base` | 10 | nagara_ecs (1.000) | shipyard (1.367) | hecs (2.776) | bevy_ecs (4.750) | flecs (6.322) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) | flecs (1.008) | shipyard (1.133) | bevy_ecs (1.223) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | nagara_ecs (1.000) | shipyard (1.086) | flecs (1.183) | bevy_ecs (3.183) | — |
| `parallel/par_write_components/parallel` | 1 | bevy_ecs (1.000) | nagara_ecs (5.356) | flecs (6.279) | shipyard (7.614) | — |
| `parallel/par_write_heavy/parallel` | 2 | flecs (1.000) | bevy_ecs (1.009) | shipyard (1.032) | nagara_ecs (1.252) | — |
| `parallel/par_write_heavy/types+parallel` | 11 | nagara_ecs (1.000) | shipyard (1.057) | flecs (1.187) | bevy_ecs (3.073) | — |
| `parallel/par_write_heavy_block/block+parallel` | 3 | flecs (1.000) | nagara_ecs (1.218) | — | — | — |
| `write/write_components/base` | 9 | flecs (1.000) | hecs (1.450) | nagara_ecs (1.770) | bevy_ecs (2.185) | shipyard (5.396) |
| `write/write_components/types` | 12 | nagara_ecs (1.000) | flecs (1.354) | shipyard (1.366) | hecs (2.219) | bevy_ecs (2.590) |
| `write/write_components_block/block` | 3 | nagara_ecs (1.000) | flecs (1.169) | — | — | — |
| `write/write_components_block/types+block` | 10 | nagara_ecs (1.000) | flecs (2.841) | — | — | — |

## Live-bytes leaderboard (bytes/entity, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 |
|---|---:|---|---|---|---|
| `creation/spawn_batch/base` | 8 | hecs (1.000) | nagara_ecs (1.225) | shipyard (1.730) | bevy_ecs (2.425) |
| `creation/spawn_bundle/base` | 11 | nagara_ecs (1.000) | hecs (1.071) | shipyard (1.821) | bevy_ecs (2.479) |
| `creation/spawn_bundle/types` | 12 | hecs (1.000) | shipyard (2.250) | bevy_ecs (2.966) | nagara_ecs (10.758) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | nagara_ecs (1.129) | hecs (1.561) | bevy_ecs (4.093) |
| `iteration/multi_query/base` | 3 | nagara_ecs (1.000) | hecs (1.123) | shipyard (1.731) | bevy_ecs (2.663) |
| `iteration/read_changed/base` | 3 | nagara_ecs (1.000) | bevy_ecs (2.468) | — | — |
| `iteration/read_components/base` | 12 | nagara_ecs (1.000) | hecs (1.093) | shipyard (1.840) | bevy_ecs (2.524) |
| `iteration/read_components/types` | 11 | hecs (1.000) | shipyard (2.022) | bevy_ecs (3.012) | nagara_ecs (10.742) |
| `iteration/read_filtered/base` | 3 | hecs (1.000) | nagara_ecs (1.009) | shipyard (1.738) | bevy_ecs (2.326) |
| `iteration/read_fragmented/base` | 12 | nagara_ecs (1.000) | hecs (1.020) | shipyard (1.495) | bevy_ecs (2.449) |
| `iteration/unused_query/base` | 3 | nagara_ecs (1.000) | hecs (1.205) | shipyard (1.460) | bevy_ecs (2.952) |
| `lookup/random_entity_get/base` | 3 | nagara_ecs (1.000) | hecs (1.104) | shipyard (1.622) | bevy_ecs (2.397) |
| `mutation/add_components/base` | 12 | nagara_ecs (1.000) | hecs (1.229) | shipyard (1.842) | bevy_ecs (3.116) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | shipyard (1.154) | nagara_ecs (1.440) | bevy_ecs (3.867) |
| `mutation/despawn_all_entities/base` | 3 | nagara_ecs (1.000) | hecs (1.240) | shipyard (1.736) | bevy_ecs (3.824) |
| `mutation/despawn_all_entities/types` | 12 | hecs (1.000) | shipyard (2.064) | bevy_ecs (3.315) | nagara_ecs (9.760) |
| `mutation/remove_components/base` | 10 | nagara_ecs (1.000) | hecs (1.170) | shipyard (1.839) | bevy_ecs (4.081) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (2.167) | bevy_ecs (3.270) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | shipyard (1.000) | bevy_ecs (1.097) | nagara_ecs (4.343) | — |
| `parallel/par_write_components/parallel` | 1 | nagara_ecs (1.000) | shipyard (2.269) | bevy_ecs (3.526) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) | shipyard (1.520) | bevy_ecs (2.308) | — |
| `parallel/par_write_heavy/types+parallel` | 11 | shipyard (1.000) | bevy_ecs (1.097) | nagara_ecs (4.343) | — |
| `write/write_components/base` | 9 | nagara_ecs (1.000) | hecs (1.058) | shipyard (1.990) | bevy_ecs (2.395) |
| `write/write_components/types` | 12 | hecs (1.000) | shipyard (2.240) | bevy_ecs (2.954) | nagara_ecs (10.713) |

## Timed-allocation leaderboard (allocs/pass, lower is better)

| Group | Ranked configs | #1 | #2 | #3 | #4 |
|---|---:|---|---|---|---|
| `creation/spawn_batch/base` | 8 | hecs (1.000) | bevy_ecs (3.392) | nagara_ecs (17.305) | shipyard (50.384) |
| `creation/spawn_bundle/base` | 11 | hecs (1.000) | bevy_ecs (2.786) | nagara_ecs (3.083) | shipyard (15.674) |
| `creation/spawn_bundle/types` | 12 | hecs (1.000) | nagara_ecs (1.649) | shipyard (2.148) | bevy_ecs (3.478) |
| `creation/spawn_empty/base` | 3 | shipyard (1.000) | hecs (1.748) | bevy_ecs (2.916) | nagara_ecs (4.372) |
| `iteration/multi_query/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/read_changed/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) | — | — | — |
| `iteration/read_components/base` | 12 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/read_components/types` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | hecs (2.025) | bevy_ecs (2.074) |
| `iteration/read_filtered/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/read_fragmented/base` | 12 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `iteration/unused_query/base` | 3 | bevy_ecs (1.000) / nagara_ecs (1.000) | — | shipyard (2.000) | hecs (3.000) |
| `lookup/random_entity_get/base` | 3 | bevy_ecs (1.000) / hecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | — |
| `mutation/add_components/base` | 12 | hecs (1.000) | nagara_ecs (1.994) | bevy_ecs (2.802) | shipyard (14.625) |
| `mutation/add_remove_c2/base` | 3 | hecs (1.000) | bevy_ecs (3.123) | nagara_ecs (3.154) | shipyard (20.061) |
| `mutation/despawn_all_entities/base` | 3 | shipyard (1.000) | nagara_ecs (2.000) | hecs (4.762) | bevy_ecs (11.074) |
| `mutation/despawn_all_entities/types` | 12 | shipyard (1.000) | nagara_ecs (1.587) | hecs (2.086) | bevy_ecs (120.668) |
| `mutation/remove_components/base` | 10 | nagara_ecs (1.000) / shipyard (1.000) | — | hecs (2.000) | bevy_ecs (5.204) |
| `parallel/par_read_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_read_heavy/types+parallel` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_write_components/parallel` | 1 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_write_heavy/parallel` | 2 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `parallel/par_write_heavy/types+parallel` | 11 | nagara_ecs (1.000) / shipyard (1.000) | — | bevy_ecs (2.000) | — |
| `write/write_components/base` | 9 | bevy_ecs (1.000) / nagara_ecs (1.000) / shipyard (1.000) | — | — | hecs (2.000) |
| `write/write_components/types` | 12 | nagara_ecs (1.000) / shipyard (1.000) | — | hecs (2.035) | bevy_ecs (2.068) |

`bytes_op` rankings are in [leaderboard.csv](leaderboard.csv) alongside these two memory views. Timing and each memory metric are separate rankings; `n/a` is never treated as zero. Groups with a single measurable participant are kept in `leaderboard.csv` and marked `single participant`, but are omitted from these summary tables.

## Method and limitations

- `timings.csv` reports `ns_op` as the median of the measured round medians. `ns_entity_in_world` divides by the declared in-world entity count; no `ns/visited` or p95 value is invented.
- `0` is a measured zero, a blank cell is not measured, and `n/a` is not observable. Flecs C-allocator values stay `n/a` in `memory.csv` and are excluded from memory leaderboards, not treated as zero.
- Leaderboards use per-round normalisation to the fastest participant in each config (`nagara_ecs` included), take the median of the round ratios, give each config/workload equal weight via a geometric mean, and scale the best arm in each group to `1.0`. Places are competition ranks; ties share a place and are marked explicitly.
- Lane groups keep `base`, `types`, `block`, and `parallel` variants separate (including combinations such as `types+parallel`). A group contains only gate-valid configs and a common set of measured participants; unsupported or invalid arms are therefore absent from that comparison rather than ranked as zero.
- Memory allocation leaderboards cannot divide by a zero baseline. All-zero configs tie every participant at `1.0`; in a mixed zero/non-zero config the zero arms tie at `1.0` and the positive arms use a worse tier `1 + value/fastest_positive`, preserving order without division by zero. The tier counts are recorded per leaderboard row.
- The raw CSV records no benchmark run timestamp. The mtime range above is file metadata, not a run window. The recorded `commit` is what the harness wrote (benchmark repo HEAD); it does not fingerprint uncommitted files.

Do not rank these numbers against another host, commit, matrix revision, or fairness revision. This report describes only the raw rows in its input directory.
