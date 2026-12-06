//! Gate 0 micro-benchmark harness for `nagara_ecs` (crates.io 0.2.0).
//!
//! Lightweight standalone crate: the only dependency is `nagara_ecs`, so a
//! release build takes seconds instead of the full cross-framework tree.
//! nagara-only micro cells; this is *not* a cross-framework ranking. Every
//! cell exists to isolate one cost (query construction, iteration style,
//! block iteration, despawn paths, block-granular change marks, type-lane
//! memory, bundle-shape spawn) at small and medium N.
//!
//! Usage:
//!
//! ```text
//! cargo run --release -p nagara_ecs_micro -- --cell all --n 100000 --rounds 5 --csv results/micro.csv
//! ```

use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use nagara_ecs::{
    Changed, Entity, Query, Read, TrackMask, With, World, WorldBuilder, WorldConfig, Write,
};

mod alloc;

/// Build-generated `TyK` types for the `clustered_types` cell.
#[allow(dead_code)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/type_defs.rs"));
}

use crate::alloc::{CountingAllocator, alloc_snapshot};
use crate::generated::{NAGARA_CREATE, Ty0, Ty1, nagara_declare_types};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

const CELLS: &[&str] = &[
    "docs_pattern",
    "fold",
    "blocks",
    "bulk_despawn",
    "sparse_changed",
    "clustered_types",
    "mixed_bundle",
    "bulk_spawn",
    "par_dispatch",
];

/// Warmup passes run before the measured rounds for every variant.
const WARMUP_PASSES: usize = 2;

// ------------------------------------------------------------------ fixtures

#[derive(Clone, Copy, Debug)]
struct C0([f32; 2]);
#[derive(Clone, Copy, Debug)]
struct C1([f32; 2]);
/// `C2` is spawned by the `mixed_bundle` cell but never read back.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
struct C2([f32; 2]);

impl nagara_ecs::Component for C0 {}
impl nagara_ecs::Component for C1 {}
impl nagara_ecs::Component for C2 {}

/// Rounds `n` up to a `nagara_ecs` chunk-aligned world capacity (4096 slots).
/// Local copy of `nagara_ecs_bench::harness::chunk_aligned_capacity`.
fn chunk_aligned_capacity(n: usize) -> usize {
    n.max(4096).div_ceil(4096) * 4096
}

/// Chunk-aligned builder with `base_clusters: 1`, matching the main harness.
fn builder_for(n: usize) -> WorldBuilder {
    World::builder().config(WorldConfig {
        entity_capacity: chunk_aligned_capacity(n.max(1)),
        base_clusters: 1,
    })
}

/// N entities, every one carrying `(C0, C1)`.
fn dense2(n: usize) -> (World, Vec<Entity>) {
    let mut world = builder_for(n).types::<(C0, C1)>().build();
    let mut ids = Vec::with_capacity(n);
    for i in 0..n {
        let v = [i as f32, 0.0];
        ids.push(world.spawn_id((C0(v), C1(v))));
    }
    (world, ids)
}

/// N entities, `C0` on all of them, `C1` on every other (odd) entity.
fn frag2(n: usize) -> (World, Vec<Entity>) {
    let mut world = builder_for(n).types::<(C0, C1)>().build();
    let mut ids = Vec::with_capacity(n);
    for i in 0..n {
        let v = [i as f32, 0.0];
        let e = if i % 2 == 1 {
            world.spawn_id((C0(v), C1(v)))
        } else {
            world.spawn_id((C0(v),))
        };
        ids.push(e);
    }
    (world, ids)
}

// ------------------------------------------------------------------ results

#[derive(Clone, Debug)]
struct Row {
    cell: &'static str,
    variant: String,
    n: usize,
    metric: &'static str,
    value: f64,
    unit: &'static str,
    notes: String,
}

#[derive(Clone, Copy, Debug)]
struct PassStats {
    median_ns: f64,
    min_ns: f64,
    max_ns: f64,
    median_allocs: f64,
    work: u64,
}

fn push_row(
    rows: &mut Vec<Row>,
    cell: &'static str,
    variant: impl Into<String>,
    n: usize,
    metric: &'static str,
    value: f64,
    unit: &'static str,
    notes: impl Into<String>,
) {
    rows.push(Row {
        cell,
        variant: variant.into(),
        n,
        metric,
        value,
        unit,
        notes: notes.into(),
    });
}

fn skip_row(rows: &mut Vec<Row>, cell: &'static str) {
    push_row(rows, cell, "-", 0, "skipped", 0.0, "-", "n=0; cell skipped");
}

/// ns/alloc rows for one timed variant measured with [`measure`].
fn push_pass_stats(
    rows: &mut Vec<Row>,
    cell: &'static str,
    variant: &str,
    n: usize,
    stats: &PassStats,
    rounds: usize,
) {
    push_row(
        rows,
        cell,
        variant,
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds} passes; min {:.0}; max {:.0}; work {}",
            stats.min_ns, stats.max_ns, stats.work
        ),
    );
    push_row(
        rows,
        cell,
        variant,
        n,
        "allocs_pass",
        stats.median_allocs,
        "allocs/pass",
        "median allocations per timed pass (counting allocator)",
    );
}

// ------------------------------------------------------------------ timing

fn median_of(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        (values[mid - 1] + values[mid]) / 2.0
    }
}

fn pass_stats(ns: &mut Vec<f64>, allocs: &mut Vec<f64>, work: u64) -> PassStats {
    let min_ns = ns.iter().copied().fold(f64::INFINITY, f64::min);
    let max_ns = ns.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    PassStats {
        median_ns: median_of(ns),
        min_ns,
        max_ns,
        median_allocs: median_of(allocs),
        work,
    }
}

/// Runs `WARMUP_PASSES` untimed passes, then `rounds` timed passes.
/// Each pass is timed with `Instant` and its allocation count captured
/// around the timed region only.
fn measure(rounds: usize, pass: &mut dyn FnMut() -> u64) -> PassStats {
    for _ in 0..WARMUP_PASSES {
        black_box(pass());
    }
    let rounds = rounds.max(1);
    let mut ns: Vec<f64> = Vec::with_capacity(rounds);
    let mut allocs: Vec<f64> = Vec::with_capacity(rounds);
    let mut work = 0u64;
    for _ in 0..rounds {
        let before = alloc_snapshot().allocs;
        let t0 = Instant::now();
        work = black_box(pass());
        ns.push(t0.elapsed().as_secs_f64() * 1e9);
        allocs.push(alloc_snapshot().allocs.saturating_sub(before) as f64);
    }
    pass_stats(&mut ns, &mut allocs, work)
}

// ------------------------------------------------------------------ cells

/// `docs_pattern`: fresh `Query` per pass (the documented usage pattern)
/// versus a stored `Query` warmed once. Read and write forms.
fn cell_docs_pattern(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "docs_pattern");
        return;
    }
    let (mut world, _ids) = dense2(n);

    // Fresh read: construct the query inside every pass.
    let stats = measure(rounds, &mut || {
        let mut q = Query::<(&C0, &C1), ()>::new();
        q.iter(&world).count() as u64
    });
    push_pass_stats(rows, "docs_pattern", "read_fresh", n, &stats, rounds);

    // Stored read: one query, `update` once after spawn, reused each pass.
    let mut q = Query::<(Read<C0>, Read<C1>), ()>::new();
    q.update(&world);
    let stats = measure(rounds, &mut || q.iter(&world).count() as u64);
    push_pass_stats(rows, "docs_pattern", "read_stored", n, &stats, rounds);

    // Fresh write: fresh query plus an `iter_mut` write loop per pass.
    let stats = measure(rounds, &mut || {
        let mut q = Query::<(&mut C0, &C1), ()>::new();
        let mut c = 0u64;
        for (a, b) in q.iter_mut(&mut world) {
            a.0[0] += b.0[0];
            c += 1;
        }
        c
    });
    push_pass_stats(rows, "docs_pattern", "write_fresh", n, &stats, rounds);

    // Stored write: stored query, `iter_mut` write loop each pass.
    let mut qw = Query::<(Write<C0>, Read<C1>), ()>::new();
    qw.update(&world);
    let stats = measure(rounds, &mut || {
        let mut c = 0u64;
        for (a, b) in qw.iter_mut(&mut world) {
            a.0[0] += b.0[0];
            c += 1;
        }
        c
    });
    push_pass_stats(rows, "docs_pattern", "write_stored", n, &stats, rounds);
}

/// `fold`: per-entity iteration styles (`for`, `Iterator::for_each`,
/// `Iterator::fold`) over a stored query, read and write forms.
fn cell_fold(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "fold");
        return;
    }
    let (mut world, _ids) = dense2(n);
    let mut qr = Query::<(Read<C0>, Read<C1>), ()>::new();
    qr.update(&world);
    let mut qw = Query::<(Write<C0>, Read<C1>), ()>::new();
    qw.update(&world);

    let stats = measure(rounds, &mut || {
        let mut sum = 0.0f64;
        let mut c = 0u64;
        for (a, b) in qr.iter(&world) {
            sum += a.0[0] as f64 + b.0[0] as f64;
            c += 1;
        }
        black_box(sum);
        c
    });
    push_row(
        rows,
        "fold",
        "read_for",
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds}; min {:.0}; max {:.0}",
            stats.min_ns, stats.max_ns
        ),
    );

    let stats = measure(rounds, &mut || {
        let mut sum = 0.0f64;
        let mut c = 0u64;
        qr.iter(&world).for_each(|(a, b)| {
            sum += a.0[0] as f64 + b.0[0] as f64;
            c += 1;
        });
        black_box(sum);
        c
    });
    push_row(
        rows,
        "fold",
        "read_for_each",
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds}; min {:.0}; max {:.0}",
            stats.min_ns, stats.max_ns
        ),
    );

    let stats = measure(rounds, &mut || {
        let (sum, c) = qr.iter(&world).fold(
            (0.0f64, 0u64),
            |(s, c), (a, b)| (s + a.0[0] as f64 + b.0[0] as f64, c + 1),
        );
        black_box(sum);
        c
    });
    push_row(
        rows,
        "fold",
        "read_fold",
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds}; min {:.0}; max {:.0}",
            stats.min_ns, stats.max_ns
        ),
    );

    let stats = measure(rounds, &mut || {
        let mut c = 0u64;
        for (a, b) in qw.iter_mut(&mut world) {
            a.0[0] += b.0[0];
            c += 1;
        }
        c
    });
    push_row(
        rows,
        "fold",
        "write_for",
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds}; min {:.0}; max {:.0}",
            stats.min_ns, stats.max_ns
        ),
    );

    let stats = measure(rounds, &mut || {
        let mut c = 0u64;
        qw.iter_mut(&mut world).for_each(|(a, b)| {
            a.0[0] += b.0[0];
            c += 1;
        });
        c
    });
    push_row(
        rows,
        "fold",
        "write_for_each",
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds}; min {:.0}; max {:.0}",
            stats.min_ns, stats.max_ns
        ),
    );

    let stats = measure(rounds, &mut || {
        let (sum, c) = qw.iter_mut(&mut world).fold(
            (0.0f64, 0u64),
            |(s, c), (a, b)| {
                a.0[0] += b.0[0];
                (s + b.0[0] as f64, c + 1)
            },
        );
        black_box(sum);
        c
    });
    push_row(
        rows,
        "fold",
        "write_fold",
        n,
        "ns_pass",
        stats.median_ns,
        "ns/pass",
        format!(
            "median of {rounds}; min {:.0}; max {:.0}",
            stats.min_ns, stats.max_ns
        ),
    );
}

/// Read styles over a stored query for the `blocks` cell.
#[derive(Clone, Copy)]
enum ReadMode {
    Iter,
    Dense,
    Blocks,
}

fn read_mode(q: &mut Query<(Read<C0>, Read<C1>), ()>, world: &World, mode: ReadMode) -> u64 {
    let mut sum = 0.0f64;
    let mut count = 0u64;
    match mode {
        ReadMode::Iter => {
            for (a, b) in q.iter(world) {
                sum += a.0[0] as f64 + b.0[0] as f64;
                count += 1;
            }
        }
        ReadMode::Dense => {
            for (meta, (a, b)) in q.dense(world) {
                for i in 0..meta.len() {
                    sum += a[i].0[0] as f64 + b[i].0[0] as f64;
                }
                count += meta.len() as u64;
            }
        }
        ReadMode::Blocks => {
            for view in q.blocks(world) {
                let len = view.len() as u64;
                for (a, b) in view {
                    sum += a.0[0] as f64 + b.0[0] as f64;
                }
                count += len;
            }
        }
    }
    black_box(sum);
    count
}

/// `blocks`: `iter` vs `dense` vs `blocks` on a dense world and a world
/// where `C1` is present on only 50% of entities.
fn cell_blocks(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "blocks");
        return;
    }
    let (dense, _) = dense2(n);
    let (frag, _) = frag2(n);

    for (world_name, world) in [("dense", &dense), ("frag", &frag)] {
        for (mode_name, mode) in [
            ("iter", ReadMode::Iter),
            ("dense", ReadMode::Dense),
            ("blocks", ReadMode::Blocks),
        ] {
            let variant = format!("{world_name}_{mode_name}");
            let mut q = Query::<(Read<C0>, Read<C1>), ()>::new();
            let stats = measure(rounds, &mut || read_mode(&mut q, world, mode));
            push_pass_stats(rows, "blocks", &variant, n, &stats, rounds);
            push_row(
                rows,
                "blocks",
                &variant,
                n,
                "items",
                stats.work as f64,
                "entities/pass",
                "median items visited per pass",
            );
        }
    }
}

/// Despawn styles for the `bulk_despawn` cell.
#[derive(Clone, Copy)]
enum DespawnMode {
    PerEntity,
    WorldBatch,
    QueryBatch,
}

fn despawn_mode(world: &mut World, ids: &[Entity], mode: DespawnMode) -> u64 {
    match mode {
        DespawnMode::PerEntity => {
            let mut c = 0u64;
            for e in ids {
                c += world.despawn(*e) as u64;
            }
            c
        }
        DespawnMode::WorldBatch => world.despawn_batch(ids.iter().copied()) as u64,
        DespawnMode::QueryBatch => {
            let mut q = Query::<(), ()>::new();
            q.despawn_batch(world) as u64
        }
    }
}

/// `bulk_despawn`: despawn N two-component entities one by one, through
/// `World::despawn_batch`, and through `Query::despawn_batch`. The world
/// is rebuilt (untimed) before every pass; only the despawn is timed.
fn cell_bulk_despawn(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "bulk_despawn");
        return;
    }
    let rounds = rounds.max(1);
    for (name, mode) in [
        ("per_entity", DespawnMode::PerEntity),
        ("world_batch", DespawnMode::WorldBatch),
        ("query_batch", DespawnMode::QueryBatch),
    ] {
        let mut ns: Vec<f64> = Vec::with_capacity(rounds);
        let mut allocs: Vec<f64> = Vec::with_capacity(rounds);
        let mut despawned = 0u64;
        for _ in 0..WARMUP_PASSES {
            let (mut w, ids) = dense2(n);
            black_box(despawn_mode(&mut w, &ids, mode));
        }
        for _ in 0..rounds {
            let (mut w, ids) = dense2(n);
            let before = alloc_snapshot().allocs;
            let t0 = Instant::now();
            despawned = black_box(despawn_mode(&mut w, &ids, mode));
            ns.push(t0.elapsed().as_secs_f64() * 1e9);
            allocs.push(alloc_snapshot().allocs.saturating_sub(before) as f64);
        }
        let stats = pass_stats(&mut ns, &mut allocs, despawned);
        push_row(
            rows,
            "bulk_despawn",
            name,
            n,
            "ns_pass",
            stats.median_ns,
            "ns/pass",
            format!(
                "total despawn of n entities; median of {rounds}; min {:.0}; max {:.0}",
                stats.min_ns, stats.max_ns
            ),
        );
        push_row(
            rows,
            "bulk_despawn",
            name,
            n,
            "ns_per_entity",
            stats.median_ns / n as f64,
            "ns/entity",
            "ns_pass divided by n",
        );
        push_row(
            rows,
            "bulk_despawn",
            name,
            n,
            "allocs_pass",
            stats.median_allocs,
            "allocs/pass",
            "median allocations during the timed despawn only",
        );
        push_row(
            rows,
            "bulk_despawn",
            name,
            n,
            "despawned",
            despawned as f64,
            "count",
            "entities removed in the last pass (expected = n)",
        );
    }
}

/// `sparse_changed`: block-granular change marking. One entity mutated per
/// 64-slot block makes the whole block match `Changed<C0>`, so the query
/// reports ~64x the number of actually-mutated entities regardless of the
/// offset of the mutated slot inside the block.
fn cell_sparse_changed(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "sparse_changed");
        return;
    }
    let rounds = rounds.max(1);
    let mut world = builder_for(n).types::<C0>().build();
    black_box(world.track::<C0>(TrackMask::CHANGED));
    let mut ids = Vec::with_capacity(n);
    world.begin_step();
    for i in 0..n {
        ids.push(world.spawn_id((C0([i as f32, 0.0]),)));
    }
    world.end_step();

    for (name, offset) in [("block_aligned", 0usize), ("sparse", 17usize)] {
        // Entities whose slot index inside their 64-slot block equals `offset`.
        let targets: Vec<Entity> = (0..n).filter(|i| i % 64 == offset).map(|i| ids[i]).collect();
        let mutated = targets.len() as u64;
        let mut ns: Vec<f64> = Vec::with_capacity(rounds);
        let mut matched = 0u64;
        for _ in 0..rounds {
            world.begin_step();
            for e in &targets {
                world
                    .entity_mut(*e)
                    .expect("live entity")
                    .get_mut::<C0>()
                    .expect("tracked C0")
                    .0[0] += 1.0;
            }
            world.end_step();
            let t0 = Instant::now();
            let mut q = Query::<Entity, Changed<C0>>::new();
            matched = q.iter(&world).count() as u64;
            ns.push(t0.elapsed().as_secs_f64() * 1e9);
        }
        let stats = pass_stats(&mut ns, &mut [0.0; 0].to_vec(), matched);
        let ratio = if mutated > 0 {
            matched as f64 / mutated as f64
        } else {
            0.0
        };
        push_row(
            rows,
            "sparse_changed",
            name,
            n,
            "matched",
            matched as f64,
            "count",
            "entities matched by Query::<Entity, Changed<C0>>::new() after the step",
        );
        push_row(
            rows,
            "sparse_changed",
            name,
            n,
            "mutated",
            mutated as f64,
            "count",
            format!("one entity mutated per 64-slot block at offset {offset}"),
        );
        push_row(
            rows,
            "sparse_changed",
            name,
            n,
            "over_report_ratio",
            ratio,
            "x",
            "matched / mutated; 64 means whole-block marking",
        );
        push_row(
            rows,
            "sparse_changed",
            name,
            n,
            "ns_pass",
            stats.median_ns,
            "ns/pass",
            format!(
                "Changed<C0> count query; median of {rounds}; min {:.0}; max {:.0}",
                stats.min_ns, stats.max_ns
            ),
        );
    }
}

/// Type counts exercised by `clustered_types`. The generated `TyK` types
/// come from this crate's `OUT_DIR`. T=1024 (supported by the bench crate,
/// which compiles its table inside the lib) is intentionally capped at 64
/// here to keep the release build at seconds; see README.
const CLUSTERED_TS: &[usize] = &[8, 32, 64];

/// `clustered_types`: N entities each carrying fixed `(Ty0, Ty1)` plus one
/// decoy type. `interleaved` rotates the decoy per entity; `clustered`
/// assigns contiguous entity ranges to each decoy. Compares allocator-live
/// bytes per entity and the read time of the fixed pair for T in {8, 32, 64}.
fn cell_clustered_types(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "clustered_types");
        return;
    }
    for &t in CLUSTERED_TS {
        let decoys = t - 2;
        let per = (n / decoys).max(1);
        for (clustered, cname) in [(false, "interleaved"), (true, "clustered")] {
            let variant = format!("t{t}_{cname}");
            let mut world = nagara_declare_types(builder_for(n), t).build();
            let before = alloc_snapshot().live;
            for i in 0..n {
                let k = if clustered {
                    (2 + i / per).min(t - 1)
                } else {
                    2 + i % decoys
                };
                black_box(NAGARA_CREATE[k](&mut world, true));
            }
            let after = alloc_snapshot().live;
            let live_delta = after.saturating_sub(before);
            push_row(
                rows,
                "clustered_types",
                &variant,
                n,
                "live_bytes_per_entity",
                live_delta as f64 / n as f64,
                "bytes/entity",
                "counting-allocator live delta across the spawn of n entities",
            );
            push_row(
                rows,
                "clustered_types",
                &variant,
                n,
                "allocated_pages",
                world.stats().allocated_pages as f64,
                "pages",
                "world.stats().allocated_pages (256-slot pages)",
            );

            let mut q = Query::<(Read<Ty0>, Read<Ty1>), ()>::new();
            let stats = measure(rounds, &mut || {
                let mut sum = 0u64;
                let mut c = 0u64;
                for (a, b) in q.iter(&world) {
                    sum = sum.wrapping_add(a.0 ^ b.0);
                    c += 1;
                }
                black_box(sum);
                c
            });
            push_row(
                rows,
                "clustered_types",
                &variant,
                n,
                "ns_per_entity",
                stats.median_ns / n as f64,
                "ns/entity",
                format!(
                    "read of (Ty0; Ty1) over n entities; median of {rounds}; min {:.0}; max {:.0}",
                    stats.min_ns, stats.max_ns
                ),
            );
        }
    }
}

/// Bundle shapes for the `mixed_bundle` cell.
#[derive(Clone, Copy)]
enum Shape {
    Single2,
    Single3,
    Mixed,
}

fn spawn_shape(world: &mut World, ids: &mut Vec<Entity>, n: usize, shape: Shape) -> u64 {
    ids.clear();
    for i in 0..n {
        let v = [i as f32, 0.0];
        let e = match shape {
            Shape::Single2 => world.spawn_id((C0(v), C1(v))),
            Shape::Single3 => world.spawn_id((C0(v), C1(v), C2(v))),
            Shape::Mixed => {
                if i % 2 == 0 {
                    world.spawn_id((C0(v), C1(v)))
                } else {
                    world.spawn_id((C0(v), C1(v), C2(v)))
                }
            }
        };
        ids.push(e);
    }
    n as u64
}

/// `mixed_bundle`: spawn N entities alternating two bundle shapes versus a
/// single shape. Only the spawn is timed; entities are despawned (untimed)
/// between passes so every pass spawns into the same reused world.
fn cell_mixed_bundle(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "mixed_bundle");
        return;
    }
    let rounds = rounds.max(1);
    let mut world = builder_for(n).types::<(C0, C1, C2)>().build();
    let mut ids: Vec<Entity> = Vec::with_capacity(n);

    for (name, shape) in [
        ("single_2c", Shape::Single2),
        ("single_3c", Shape::Single3),
        ("mixed_2c_3c", Shape::Mixed),
    ] {
        let mut ns: Vec<f64> = Vec::with_capacity(rounds);
        let mut allocs: Vec<f64> = Vec::with_capacity(rounds);
        for _ in 0..WARMUP_PASSES {
            black_box(spawn_shape(&mut world, &mut ids, n, shape));
            world.despawn_batch(ids.iter().copied());
        }
        for _ in 0..rounds {
            let before = alloc_snapshot().allocs;
            let t0 = Instant::now();
            black_box(spawn_shape(&mut world, &mut ids, n, shape));
            ns.push(t0.elapsed().as_secs_f64() * 1e9);
            allocs.push(alloc_snapshot().allocs.saturating_sub(before) as f64);
            // Untimed cleanup so the next pass spawns into the same world.
            world.despawn_batch(ids.iter().copied());
        }
        let stats = pass_stats(&mut ns, &mut allocs, n as u64);
        push_row(
            rows,
            "mixed_bundle",
            name,
            n,
            "ns_pass",
            stats.median_ns,
            "ns/pass",
            format!(
                "spawn of n entities; median of {rounds}; min {:.0}; max {:.0}",
                stats.min_ns, stats.max_ns
            ),
        );
        push_row(
            rows,
            "mixed_bundle",
            name,
            n,
            "ns_per_entity",
            stats.median_ns / n as f64,
            "ns/entity",
            "ns_pass divided by n",
        );
        push_row(
            rows,
            "mixed_bundle",
            name,
            n,
            "allocs_pass",
            stats.median_allocs,
            "allocs/pass",
            "median allocations during the timed spawn; warmup amortized first-touch pages",
        );
    }
}

// ------------------------------------------------------------------ output

/// `par_dispatch`: fixed cost of one parallel query dispatch.
///
/// The filter matches one marker entity per 64-slot block, so per-entity work is
/// negligible while the work-aware gate still estimates a full world and takes
/// the parallel path. The timed region is therefore dominated by dispatch.
/// `serial` (`.threads(1)`) bypasses the pool and is the subtraction baseline;
/// `thr2`/`thr4`/`thr8` show the dispatch cost at each shard count.
fn cell_par_dispatch(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "par_dispatch");
        return;
    }
    let mut world = builder_for(n).types::<(C0, C1, C2)>().build();
    let mut markers = 0u64;
    for i in 0..n {
        let v = [i as f32, 0.0];
        if i % 64 == 0 {
            world.spawn_id((C0(v), C1(v), C2(v)));
            markers += 1;
        } else {
            world.spawn_id((C0(v), C1(v)));
        }
    }
    let chunks = n.div_ceil(4096);
    let notes = format!("markers={markers}; chunks={chunks}; block-marker query");

    for (variant, threads) in [("serial", 1usize), ("thr2", 2), ("thr4", 4), ("thr8", 8)] {
        let mut q = Query::<(), With<C2>>::new();
        let hits = AtomicU64::new(0);
        let stats = measure(rounds, &mut || {
            hits.store(0, Ordering::Relaxed);
            q.par_iter(&world)
                .threads(threads)
                .for_each(|()| {
                    hits.fetch_add(1, Ordering::Relaxed);
                });
            hits.load(Ordering::Relaxed)
        });
        push_pass_stats(rows, "par_dispatch", variant, n, &stats, rounds);
        push_row(
            rows,
            "par_dispatch",
            variant,
            n,
            "items",
            stats.work as f64,
            "entities/pass",
            &notes,
        );
    }

    // Real per-entity work, used to locate the serial/parallel crossover.
    let mut q = Query::<(Read<C0>, Read<C1>), ()>::new();
    let stats = measure(rounds, &mut || {
        let mut sum = 0u64;
        let mut count = 0u64;
        for (a, b) in q.iter(&world) {
            sum = sum.wrapping_add(a.0[0] as u64).wrapping_add(b.0[0] as u64);
            count += 1;
        }
        black_box(sum);
        count
    });
    push_pass_stats(rows, "par_dispatch", "light_serial", n, &stats, rounds);

    for (variant, threads) in [("light_thr4", 4usize), ("light_thr8", 8)] {
        let stats = measure(rounds, &mut || {
            let (sum, count) = q
                .par_iter(&world)
                .threads(threads)
                .fold(
                    || (0u64, 0u64),
                    |(s, c), (a, b)| {
                        (
                            s.wrapping_add(a.0[0] as u64).wrapping_add(b.0[0] as u64),
                            c + 1,
                        )
                    },
                    |(s1, c1), (s2, c2)| (s1.wrapping_add(s2), c1 + c2),
                );
            black_box(sum);
            count
        });
        push_pass_stats(rows, "par_dispatch", variant, n, &stats, rounds);
    }
}


/// `bulk_spawn`: per-entity `spawn_id` vs `spawn_batch` for identical bundles.
/// `spawn_batch` reuses one run allocation (batched alive words, one birth per
/// run), so the delta isolates that path from bundle writing.
fn cell_bulk_spawn(rows: &mut Vec<Row>, n: usize, rounds: usize) {
    if n == 0 {
        skip_row(rows, "bulk_spawn");
        return;
    }
    let rounds = rounds.max(1);
    let mut world = builder_for(n).types::<(C0, C1)>().build();
    let mut ids: Vec<Entity> = Vec::with_capacity(n);
    let me = C0([1.0, 0.0]);
    let you = C1([2.0, 0.0]);
    let c1_bundles = vec![(me,); n];
    let c2_bundles = vec![(me, you); n];

    for (variant, batch, two) in [
        ("single_c1", false, false),
        ("batch_c1", true, false),
        ("single_c2", false, true),
        ("batch_c2", true, true),
    ] {
        let mut ns: Vec<f64> = Vec::with_capacity(rounds);
        let mut allocs: Vec<f64> = Vec::with_capacity(rounds);
        for _ in 0..WARMUP_PASSES {
            bulk_spawn_pass(
                &mut world,
                &mut ids,
                &c1_bundles,
                &c2_bundles,
                batch,
                two,
                n,
                me,
                you,
            );
            world.despawn_batch(ids.iter().copied());
        }
        for _ in 0..rounds {
            let before = alloc_snapshot().allocs;
            let t0 = Instant::now();
            bulk_spawn_pass(
                &mut world,
                &mut ids,
                &c1_bundles,
                &c2_bundles,
                batch,
                two,
                n,
                me,
                you,
            );
            ns.push(t0.elapsed().as_secs_f64() * 1e9);
            allocs.push(alloc_snapshot().allocs.saturating_sub(before) as f64);
            world.despawn_batch(ids.iter().copied());
        }
        let stats = pass_stats(&mut ns, &mut allocs, n as u64);
        push_row(
            rows,
            "bulk_spawn",
            variant,
            n,
            "ns_pass",
            stats.median_ns,
            "ns/pass",
            format!(
                "spawn n entities; median of {rounds}; min {:.0}; max {:.0}",
                stats.min_ns, stats.max_ns
            ),
        );
        push_row(
            rows,
            "bulk_spawn",
            variant,
            n,
            "ns_per_entity",
            stats.median_ns / n as f64,
            "ns/entity",
            "ns_pass divided by n",
        );
        push_row(
            rows,
            "bulk_spawn",
            variant,
            n,
            "allocs_pass",
            stats.median_allocs,
            "allocs/pass",
            "median allocations during the timed spawn",
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn bulk_spawn_pass(
    world: &mut World,
    ids: &mut Vec<Entity>,
    c1_bundles: &[(C0,)],
    c2_bundles: &[(C0, C1)],
    batch: bool,
    two: bool,
    n: usize,
    me: C0,
    you: C1,
) {
    if batch {
        *ids = if two {
            world.spawn_batch(c2_bundles.iter().copied())
        } else {
            world.spawn_batch(c1_bundles.iter().copied())
        };
    } else {
        ids.clear();
        for _ in 0..n {
            ids.push(if two {
                world.spawn_id((me, you))
            } else {
                world.spawn_id((me,))
            });
        }
    }
}

fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "nan".into();
    }
    if v.abs() >= 1e5 {
        format!("{v:.0}")
    } else {
        format!("{v:.3}")
    }
}

fn print_rows(rows: &[Row]) {
    println!(
        "{:<16} {:<20} {:>12} {:<12} {}",
        "variant", "metric", "value", "unit", "notes"
    );
    for r in rows {
        println!(
            "{:<16} {:<20} {:>12} {:<12} {}",
            r.variant, r.metric, fmt_num(r.value), r.unit, r.notes
        );
    }
}

fn write_csv(path: &str, rows: &[Row]) -> std::io::Result<()> {
    use std::fmt::Write as _;
    let mut out = String::from("cell,variant,n,metric,value,unit,notes\n");
    for r in rows {
        let _ = writeln!(
            out,
            "{},{},{},{},{},{},{}",
            r.cell,
            r.variant,
            r.n,
            r.metric,
            fmt_num(r.value),
            r.unit,
            r.notes
        );
    }
    let path = std::path::Path::new(path);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(path, out)
}

// ------------------------------------------------------------------ cli

struct Cli {
    cell: String,
    n: usize,
    rounds: usize,
    csv: Option<String>,
}

fn print_usage() {
    println!("nagara_ecs micro benchmark harness (Gate 0; nagara-only; nagara_ecs_micro crate)");
    println!();
    println!("USAGE:");
    println!(
        "  cargo run --release -p nagara_ecs_micro -- --cell all --n 100000 --rounds 5 --csv results/micro.csv"
    );
    println!();
    println!("FLAGS:");
    println!("  --cell <name>    one of:");
    println!("                   all (default) | docs_pattern | fold | blocks | bulk_despawn |");
    println!("                   sparse_changed | clustered_types | mixed_bundle | bulk_spawn |");
    println!("                   par_dispatch");
    println!("  --n <count>      entity count (default 100000; cells handle 0 gracefully)");
    println!("  --rounds <r>     measured passes per variant (default 5;");
    println!("                   2 untimed warmup passes always run first)");
    println!("  --csv <path>     write all rows as CSV: cell,variant,n,metric,value,unit,notes");
    println!("  --help           show this help");
}

fn parse_args(args: &[String]) -> Result<Cli, String> {
    let mut cli = Cli {
        cell: "all".to_string(),
        n: 100_000,
        rounds: 5,
        csv: None,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--cell" => {
                cli.cell = args
                    .get(i + 1)
                    .ok_or("--cell requires a value")?
                    .clone();
                i += 1;
            }
            "--n" => {
                cli.n = args
                    .get(i + 1)
                    .ok_or("--n requires a value")?
                    .parse()
                    .map_err(|_| "--n requires a non-negative integer")?;
                i += 1;
            }
            "--rounds" => {
                cli.rounds = args
                    .get(i + 1)
                    .ok_or("--rounds requires a value")?
                    .parse()
                    .map_err(|_| "--rounds requires a non-negative integer")?;
                i += 1;
            }
            "--csv" => {
                cli.csv = Some(args.get(i + 1).ok_or("--csv requires a value")?.clone());
                i += 1;
            }
            other => return Err(format!("unknown argument {other:?}")),
        }
        i += 1;
    }
    let valid = cli.cell == "all" || CELLS.contains(&cli.cell.as_str());
    if !valid {
        return Err(format!(
            "unknown cell {:?}; valid cells: all or one of {}",
            cli.cell,
            CELLS.join(" | ")
        ));
    }
    Ok(cli)
}

fn run_cell(cell: &'static str, rows: &mut Vec<Row>, n: usize, rounds: usize) {
    match cell {
        "docs_pattern" => cell_docs_pattern(rows, n, rounds),
        "fold" => cell_fold(rows, n, rounds),
        "blocks" => cell_blocks(rows, n, rounds),
        "bulk_despawn" => cell_bulk_despawn(rows, n, rounds),
        "sparse_changed" => cell_sparse_changed(rows, n, rounds),
        "clustered_types" => cell_clustered_types(rows, n, rounds),
        "mixed_bundle" => cell_mixed_bundle(rows, n, rounds),
        "bulk_spawn" => cell_bulk_spawn(rows, n, rounds),
        "par_dispatch" => cell_par_dispatch(rows, n, rounds),
        other => unreachable!("validated cell {other:?}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_usage();
        return;
    }
    let cli = parse_args(&args).unwrap_or_else(|error| {
        eprintln!("micro: {error}");
        eprintln!("run with --help for usage");
        std::process::exit(2);
    });

    let cells: Vec<&'static str> = if cli.cell == "all" {
        CELLS.to_vec()
    } else {
        vec![CELLS[CELLS.iter().position(|c| *c == cli.cell).expect("validated")]]
    };

    println!(
        "nagara_ecs micro benchmarks - n={} rounds={} warmup={}",
        cli.n, cli.rounds, WARMUP_PASSES
    );

    let mut rows: Vec<Row> = Vec::new();
    for cell in cells {
        println!("\n== cell: {cell} (n={} rounds={}) ==", cli.n, cli.rounds);
        let start = rows.len();
        run_cell(cell, &mut rows, cli.n, cli.rounds);
        print_rows(&rows[start..]);
    }

    if let Some(path) = &cli.csv {
        if let Err(error) = write_csv(path, &rows) {
            eprintln!("micro: failed to write {path}: {error}");
            std::process::exit(2);
        }
        println!("\nCSV written to {path}");
    }
}
