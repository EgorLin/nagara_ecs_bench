use super::common::*;

pub(super) mod nagara_arm {
    use super::*;
    use nagara_ecs::{
        Changed, Entity, Query, Read, TrackMask, With, Without, World, WorldBuilder, WorldConfig,
        Write,
    };

    pub(in crate::harness::adapters) fn entry_set(world: &mut World, id: Entity, k: usize, i: usize) {
        let mut entry = world.entity_mut(id).expect("live entity");
        match k {
            0 => { entry.set(C0(value(i, 0))); }
            1 => { entry.set(C1(value(i, 1))); }
            2 => { entry.set(C2(value(i, 2))); }
            3 => { entry.set(C3(value(i, 3))); }
            4 => { entry.set(C4(value(i, 4))); }
            5 => { entry.set(C5(value(i, 5))); }
            6 => { entry.set(C6(value(i, 6))); }
            7 => { entry.set(C7(value(i, 7))); }
            _ => unreachable!("component index outside C0..C7"),
        }
    }

    pub(in crate::harness::adapters) fn entry_delete(world: &mut World, id: Entity, k: usize) {
        let mut entry = world.entity_mut(id).expect("live entity");
        match k {
            0 => { entry.delete::<C0>(); }
            1 => { entry.delete::<C1>(); }
            2 => { entry.delete::<C2>(); }
            3 => { entry.delete::<C3>(); }
            4 => { entry.delete::<C4>(); }
            5 => { entry.delete::<C5>(); }
            6 => { entry.delete::<C6>(); }
            7 => { entry.delete::<C7>(); }
            _ => unreachable!("component index outside C0..C7"),
        }
    }

    pub(in crate::harness::adapters) fn entry_read_c0(world: &World, id: Entity) -> Option<[f32; 2]> {
        world.entity(id)?.get::<C0>().map(|c| c.0)
    }

    pub(in crate::harness::adapters) enum Prepared {
        None,
        Read1(Query<Read<C0>, ()>),
        Read2(Query<(Read<C0>, Read<C1>), ()>),
        Read4(Query<(Read<C0>, Read<C1>, Read<C2>, Read<C3>), ()>),
        Read8(
            Query<
                (
                    Read<C0>,
                    Read<C1>,
                    Read<C2>,
                    Read<C3>,
                    Read<C4>,
                    Read<C5>,
                    Read<C6>,
                    Read<C7>,
                ),
                (),
            >,
        ),
        ReadFiltered(Query<(Read<C0>, Read<C1>), Without<C2>>),
        ReadOptional(Query<(Read<C0>, Option<Read<C1>>), ()>),
        ReadChanged(Query<(Read<C0>, Read<C1>), Changed<C0>>),
        DespawnFiltered(Query<(), With<C2>>),
        IterDespawn(Query<(Read<C0>, Read<C1>), ()>),
        Write2(Query<(Write<C0>, Read<C1>), ()>),
        Write4(Query<(Write<C0>, Read<C1>, Read<C2>, Read<C3>), ()>),
        Write8(
            Query<
                (
                    Write<C0>,
                    Read<C1>,
                    Read<C2>,
                    Read<C3>,
                    Read<C4>,
                    Read<C5>,
                    Read<C6>,
                    Read<C7>,
                ),
                (),
            >,
        ),
        Unused(Query<(Read<C0>, Read<C7>), ()>),
        Multi(Box<MultiPrepared>),
    }

    pub(in crate::harness::adapters) struct MultiPrepared {
        c0: Query<Read<C0>, ()>,
        c1: Query<Read<C1>, ()>,
        both: Query<(Read<C0>, Read<C1>), ()>,
    }

    pub struct Fixture {
        pub world: World,
        pub entities: Vec<Entity>,
        pub order: Vec<usize>,
        prepared: Prepared,
        /// Reduction captured by the timed C=2 read arm, for the untimed observer.
        read_sum: Option<f64>,
    }

    pub struct B;

    /// Test-only: overwrite one scoped component field in the actual world.
    /// Used to prove the observer digest covers each field; not part of the
    /// timed path.
    #[cfg(test)]
    pub(crate) fn overwrite_scope_field(
        fx: &mut Fixture,
        entity: usize,
        component: usize,
        field: usize,
        value: f32,
    ) {
        let e = fx.entities[entity];
        let mut entry = fx.world.entity_mut(e).unwrap();
        match component {
            0 => {
                let mut c = *entry.read::<C0>();
                c.0[field] = value;
                entry.set(c);
            }
            1 => {
                let mut c = *entry.read::<C1>();
                c.0[field] = value;
                entry.set(c);
            }
            _ => unreachable!("scoped component index"),
        }
    }

    /// Builds the standard-lane world with exactly the component prefix the
    /// workload writes. Schema registration is untimed setup; the timed loops
    /// only operate on already-declared types.
    pub(in crate::harness::adapters) fn configured_world(n: usize, components: usize) -> World {
        standard_schema(
            World::builder().config(WorldConfig {
                entity_capacity: capacity_for(n),
                base_clusters: 1,
            }),
            components,
        )
        .build()
    }

    pub(in crate::harness::adapters) fn standard_schema(builder: WorldBuilder, components: usize) -> WorldBuilder {
        match components {
            0 => builder,
            1 => builder.types::<C0>(),
            2 => builder.types::<(C0, C1)>(),
            3 => builder.types::<(C0, C1, C2)>(),
            4 => builder.types::<(C0, C1, C2, C3)>(),
            5 => builder.types::<(C0, C1, C2, C3, C4)>(),
            6 => builder.types::<(C0, C1, C2, C3, C4, C5)>(),
            7 => builder.types::<(C0, C1, C2, C3, C4, C5, C6)>(),
            8 => builder.types::<(C0, C1, C2, C3, C4, C5, C6, C7)>(),
            _ => unreachable!("standard schema supports 0..=8 components"),
        }
    }

    pub(in crate::harness::adapters) fn prepare(world: &mut World, kind: WorkloadKind, components: usize) -> Prepared {
        match kind {
            K::ReadComponents | K::ReadComponentsBlock | K::ParReadHeavy => match components {
                1 => {
                    let mut q = Query::<Read<C0>, ()>::new();
                    let _ = q.iter(world).next();
                    Prepared::Read1(q)
                }
                2 => {
                    let mut q = Query::<(Read<C0>, Read<C1>), ()>::new();
                    let _ = q.iter(world).next();
                    Prepared::Read2(q)
                }
                4 => {
                    let mut q = Query::<(Read<C0>, Read<C1>, Read<C2>, Read<C3>), ()>::new();
                    let _ = q.iter(world).next();
                    Prepared::Read4(q)
                }
                8 => {
                    let mut q = Query::<
                        (
                            Read<C0>,
                            Read<C1>,
                            Read<C2>,
                            Read<C3>,
                            Read<C4>,
                            Read<C5>,
                            Read<C6>,
                            Read<C7>,
                        ),
                        (),
                    >::new();
                    let _ = q.iter(world).next();
                    Prepared::Read8(q)
                }
                _ => Prepared::None,
            },
            K::ReadFragmented | K::ReadFragmentedBlock => {
                let mut q = Query::<(Read<C0>, Read<C1>), ()>::new();
                let _ = q.iter(world).next();
                Prepared::Read2(q)
            }
            K::ReadFiltered => {
                let mut q = Query::<(Read<C0>, Read<C1>), Without<C2>>::new();
                let _ = q.iter(world).next();
                Prepared::ReadFiltered(q)
            }
            K::ReadOptional => {
                let mut q = Query::<(Read<C0>, Option<Read<C1>>), ()>::new();
                let _ = q.iter(world).next();
                Prepared::ReadOptional(q)
            }
            K::ReadChanged => {
                let mut q = Query::<(Read<C0>, Read<C1>), Changed<C0>>::new();
                let _ = q.iter(world).next();
                Prepared::ReadChanged(q)
            }
            K::DespawnFiltered50Pct => {
                let mut q = Query::<(), With<C2>>::new();
                q.update(world);
                Prepared::DespawnFiltered(q)
            }
            K::IterDespawn10Pct => {
                let mut q = Query::<(Read<C0>, Read<C1>), ()>::new();
                q.update(world);
                Prepared::IterDespawn(q)
            }
            K::UpdateAndReap => {
                let mut q = Query::<(Write<C0>, Read<C1>), ()>::new();
                q.update(world);
                Prepared::Write2(q)
            }
            K::WriteComponents => match components {
                2 => {
                    let mut q = Query::<(Write<C0>, Read<C1>), ()>::new();
                    let _ = q.iter_mut(world).next();
                    Prepared::Write2(q)
                }
                4 => {
                    let mut q = Query::<(Write<C0>, Read<C1>, Read<C2>, Read<C3>), ()>::new();
                    let _ = q.iter_mut(world).next();
                    Prepared::Write4(q)
                }
                8 => {
                    let mut q = Query::<
                        (
                            Write<C0>,
                            Read<C1>,
                            Read<C2>,
                            Read<C3>,
                            Read<C4>,
                            Read<C5>,
                            Read<C6>,
                            Read<C7>,
                        ),
                        (),
                    >::new();
                    let _ = q.iter_mut(world).next();
                    Prepared::Write8(q)
                }
                _ => Prepared::None,
            },
            K::WriteComponentsBlock | K::ParWriteComponents | K::ParWriteHeavy | K::ParWriteHeavyBlock => {
                let mut q = Query::<(Write<C0>, Read<C1>), ()>::new();
                let _ = q.iter_mut(world).next();
                Prepared::Write2(q)
            }
            K::UnusedQuery => {
                let mut q = Query::<(Read<C0>, Read<C7>), ()>::new();
                let _ = q.iter(world).next();
                Prepared::Unused(q)
            }
            K::MultiQuery => {
                let mut c0 = Query::<Read<C0>, ()>::new();
                let mut c1 = Query::<Read<C1>, ()>::new();
                let mut both = Query::<(Read<C0>, Read<C1>), ()>::new();
                let _ = c0.iter(world).next();
                let _ = c1.iter(world).next();
                let _ = both.iter(world).next();
                Prepared::Multi(Box::new(MultiPrepared { c0, c1, both }))
            }
            _ => Prepared::None,
        }
    }

    impl Backend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "nagara_ecs";

        fn setup(spec: &FixtureSpec) -> Fixture {
            let mut world =
                configured_world(spec.entities.max(spec.capacity), spec.world_components());
            if spec.kind == K::ReadChanged {
                world.track::<C0>(TrackMask::CHANGED);
                world.begin_step();
            }
            let mut entities = Vec::with_capacity(spec.entities);
            if spec.entities_only() {
                for _ in 0..spec.entities {
                    entities.push(world.spawn_id(()));
                }
            } else if spec.builds_entities() {
                for i in 0..spec.entities {
                    let e = if matches!(spec.kind, K::ReadFiltered | K::DespawnFiltered50Pct) {
                        if filtered_has_decoy(i) {
                            world.spawn_id((C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2))))
                        } else {
                            world.spawn_id((C0(value(i, 0)), C1(value(i, 1))))
                        }
                    } else if spec.kind == K::ReadOptional {
                        if optional_has_c1(i) {
                            world.spawn_id((C0(value(i, 0)), C1(value(i, 1))))
                        } else {
                            world.spawn_id((C0(value(i, 0)),))
                        }
                    } else {
                        spawn_fixture(
                            &mut world,
                            i,
                            spec.world_components(),
                            spec.layout,
                            spec.density,
                        )
                    };
                    entities.push(e);
                }
            }
            if spec.kind == K::ReadChanged {
                world.end_step();
                world.begin_step();
                for (i, &e) in entities.iter().enumerate() {
                    if changed_block_hit(i) {
                        world
                            .entity_mut(e)
                            .unwrap()
                            .get_mut::<C0>()
                            .unwrap()
                            .0[0] += 1.0;
                    }
                }
                world.end_step();
            }
            let order = if spec.shuffle() {
                shuffled(spec.entities)
            } else {
                Vec::new()
            };
            let prepared = prepare(&mut world, spec.kind, spec.components);
            Fixture {
                world,
                entities,
                order,
                prepared,
                read_sum: None,
            }
        }

        fn supports(spec: &FixtureSpec) -> bool {
            match spec.kind {
                K::SpawnEmpty | K::SpawnMixed => true,
                K::SpawnBundle
                | K::SpawnBatch
                | K::AddComponents
                | K::RemoveComponents
                | K::AddRemoveC2
                | K::DespawnAllEntities => spec.components <= 8,
                K::DespawnFiltered50Pct => spec.components == 3,
                K::ReadComponents => matches!(spec.components, 1 | 2 | 4 | 8),
                K::ReadComponentsBlock => matches!(spec.components, 1 | 2),
                K::ReadFragmented
                | K::ReadFragmentedBlock
                | K::ReadFiltered
                | K::ReadOptional
                | K::ReadChanged
                | K::IterDespawn10Pct
                | K::UpdateAndReap
                | K::WriteComponentsBlock => spec.components == 2,
                K::ParWriteComponents
                | K::ParWriteHeavy
                | K::ParWriteHeavyBlock
                | K::ParReadHeavy => spec.components == 2,
                K::WriteComponents => matches!(spec.components, 2 | 4 | 8),
                K::UnusedQuery | K::MultiQuery | K::RandomEntityGet | K::RandomEntityWrite => true,
            }
        }

        fn run(fx: &mut Fixture, spec: &FixtureSpec) -> u64 {
            let n = spec.entities;
            let components = spec.components;
            match spec.kind {
                K::SpawnEmpty => {
                    for _ in 0..n {
                        black_box(fx.world.spawn_id(()));
                    }
                    n as u64
                }
                K::SpawnBundle => {
                    for i in 0..n {
                        black_box(spawn_dense(&mut fx.world, i, components));
                    }
                    n as u64
                }
                K::SpawnMixed => {
                    for i in 0..n {
                        let e = match i % 4 {
                            0 => fx.world.spawn_id((C0(value(i, 0)), C1(value(i, 1)))),
                            1 => fx
                                .world
                                .spawn_id((C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2)))),
                            2 => fx
                                .world
                                .spawn_id((C0(value(i, 0)), C2(value(i, 2)), C3(value(i, 3)))),
                            _ => fx.world.spawn_id((
                                C0(value(i, 0)),
                                C1(value(i, 1)),
                                C2(value(i, 2)),
                                C3(value(i, 3)),
                            )),
                        };
                        black_box(e);
                    }
                    n as u64
                }
                K::SpawnBatch => {
                    match components {
                        1 => {
                            let ids = fx.world.spawn_batch((0..n).map(|i| (C0(value(i, 0)),)));
                            black_box(ids);
                        }
                        2 => {
                            let ids = fx
                                .world
                                .spawn_batch((0..n).map(|i| (C0(value(i, 0)), C1(value(i, 1)))));
                            black_box(ids);
                        }
                        4 => {
                            let ids = fx.world.spawn_batch((0..n).map(|i| {
                                (
                                    C0(value(i, 0)),
                                    C1(value(i, 1)),
                                    C2(value(i, 2)),
                                    C3(value(i, 3)),
                                )
                            }));
                            black_box(ids);
                        }
                        8 => {
                            let ids = fx.world.spawn_batch((0..n).map(|i| {
                                (
                                    C0(value(i, 0)),
                                    C1(value(i, 1)),
                                    C2(value(i, 2)),
                                    C3(value(i, 3)),
                                    C4(value(i, 4)),
                                    C5(value(i, 5)),
                                    C6(value(i, 6)),
                                    C7(value(i, 7)),
                                )
                            }));
                            black_box(ids);
                        }
                        _ => unreachable!("nagara spawn_batch arity"),
                    }
                    n as u64
                }
                K::AddComponents => {
                    for (i, e) in fx.entities.iter().enumerate() {
                        for k in 0..components {
                            add_comp(&mut fx.world, *e, k, i, spec.world_components());
                        }
                    }
                    (n * components) as u64
                }
                K::RemoveComponents => {
                    for e in &fx.entities {
                        for k in 0..components {
                            remove_comp(&mut fx.world, *e, k, spec.world_components());
                        }
                    }
                    (n * components) as u64
                }
                K::AddRemoveC2 => {
                    for (i, e) in fx.entities.iter().enumerate() {
                        for k in 0..components {
                            add_comp(&mut fx.world, *e, k, i, spec.world_components());
                        }
                        for k in 0..components {
                            remove_comp(&mut fx.world, *e, k, spec.world_components());
                        }
                    }
                    (n * components * 2) as u64
                }
                K::ReadComponents => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    match (&mut fx.prepared, components) {
                        (Prepared::Read1(state), 1) => {
                            for a in state.iter(world) {
                                sum += a.0[0] as f64;
                                count += 1;
                            }
                        }
                        (Prepared::Read2(state), 2) => {
                            for (a, b) in state.iter(world) {
                                sum += (a.0[0] + b.0[0]) as f64;
                                count += 1;
                            }
                            if scoped_observation(spec) {
                                fx.read_sum = Some(sum);
                            }
                        }
                        (Prepared::Read4(state), 4) => {
                            for (a, b, c, d) in state.iter(world) {
                                sum += (a.0[0] + b.0[0] + c.0[0] + d.0[0]) as f64;
                                count += 1;
                            }
                        }
                        (Prepared::Read8(state), 8) => {
                            for (a, b, c, d, e, f, g, h) in state.iter(world) {
                                sum += (a.0[0]
                                    + b.0[0]
                                    + c.0[0]
                                    + d.0[0]
                                    + e.0[0]
                                    + f.0[0]
                                    + g.0[0]
                                    + h.0[0]) as f64;
                                count += 1;
                            }
                        }
                        _ => {}
                    }
                    black_box(sum);
                    count
                }
                K::ReadComponentsBlock => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    match (&mut fx.prepared, components) {
                        (Prepared::Read1(state), 1) => {
                            for (meta, run) in state.dense(world) {
                                for a in run.iter() {
                                    sum += a.0[0] as f64;
                                }
                                count += meta.len() as u64;
                            }
                        }
                        (Prepared::Read2(state), 2) => {
                            for (meta, (a, b)) in state.dense(world) {
                                for (x, y) in a.iter().zip(b.iter()) {
                                    sum += (x.0[0] + y.0[0]) as f64;
                                }
                                count += meta.len() as u64;
                            }
                        }
                        _ => {}
                    }
                    black_box(sum);
                    count
                }
                K::ReadFragmented | K::ReadFragmentedBlock => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    if let Prepared::Read2(state) = &mut fx.prepared {
                        if spec.kind == K::ReadFragmentedBlock {
                            for (meta, (a, b)) in state.dense(world) {
                                for (x, y) in a.iter().zip(b.iter()) {
                                    sum += (x.0[0] + y.0[0]) as f64;
                                }
                                count += meta.len() as u64;
                            }
                        } else {
                            for (a, b) in state.iter(world) {
                                sum += (a.0[0] + b.0[0]) as f64;
                                count += 1;
                            }
                        }
                    }
                    black_box(sum);
                    count
                }
                K::ReadFiltered => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    if let Prepared::ReadFiltered(state) = &mut fx.prepared {
                        for (a, b) in state.iter(world) {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        }
                    }
                    black_box(sum);
                    count
                }
                K::ReadOptional => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    if let Prepared::ReadOptional(state) = &mut fx.prepared {
                        for (a, b) in state.iter(world) {
                            sum += a.0[0] as f64 + b.map_or(0.0, |b| b.0[0] as f64);
                            count += 1;
                        }
                    }
                    black_box(sum);
                    count
                }
                K::ReadChanged => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    if let Prepared::ReadChanged(state) = &mut fx.prepared {
                        for (a, b) in state.iter(world) {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        }
                    }
                    black_box(sum);
                    count
                }
                K::WriteComponents => {
                    let mut count = 0u64;
                    let world = &mut fx.world;
                    match (&mut fx.prepared, components) {
                        (Prepared::Write2(state), 2) => {
                            for (a, b) in state.iter_mut(world) {
                                a.0[0] += b.0[0];
                                count += 1;
                            }
                        }
                        (Prepared::Write4(state), 4) => {
                            for (a, b, c, d) in state.iter_mut(world) {
                                a.0[0] += b.0[0] + c.0[0] + d.0[0];
                                count += 1;
                            }
                        }
                        (Prepared::Write8(state), 8) => {
                            for (a, b, c, d, e, f, g, h) in state.iter_mut(world) {
                                a.0[0] += b.0[0]
                                    + c.0[0]
                                    + d.0[0]
                                    + e.0[0]
                                    + f.0[0]
                                    + g.0[0]
                                    + h.0[0];
                                count += 1;
                            }
                        }
                        _ => {}
                    }
                    count
                }
                K::WriteComponentsBlock => {
                    let mut count = 0u64;
                    let world = &mut fx.world;
                    if let Prepared::Write2(state) = &mut fx.prepared {
                        for (meta, (a, b)) in state.dense_mut(world) {
                            for (a, b) in a.iter_mut().zip(b.iter()) {
                                a.0[0] += b.0[0];
                            }
                            count += meta.len() as u64;
                        }
                    }
                    count
                }
                K::ParWriteComponents => {
                    let world = &mut fx.world;
                    if let Prepared::Write2(state) = &mut fx.prepared {
                        state
                            .par_iter_mut(world)
                            .threads(parallel_threads())
                            .for_each(|(a, b)| {
                                a.0[0] += b.0[0];
                            });
                    }
                    n as u64
                }
                K::ParWriteHeavy => {
                    let world = &mut fx.world;
                    if let Prepared::Write2(state) = &mut fx.prepared {
                        state
                            .par_iter_mut(world)
                            .threads(parallel_threads())
                            .for_each(|(a, b)| {
                                heavy_step(&mut a.0, b.0);
                            });
                    }
                    n as u64
                }
                K::ParWriteHeavyBlock => {
                    let world = &mut fx.world;
                    if let Prepared::Write2(state) = &mut fx.prepared {
                        state
                            .par_dense_mut(world)
                            .threads(parallel_threads())
                            .for_each(|_meta, (a, b)| {
                                for (x, y) in a.iter_mut().zip(b.iter()) {
                                    heavy_step(&mut x.0, y.0);
                                }
                            });
                    }
                    n as u64
                }
                K::ParReadHeavy => {
                    let world = &fx.world;
                    let (sum, count) = match &mut fx.prepared {
                        Prepared::Read2(state) => state
                            .par_iter(world)
                            .threads(parallel_threads())
                            .fold(
                                || (0.0f64, 0u64),
                                |(sum, count), (a, b)| {
                                    (sum + heavy_read(a.0, b.0), count + 1)
                                },
                                |(s1, c1), (s2, c2)| (s1 + s2, c1 + c2),
                            ),
                        _ => (0.0, 0),
                    };
                    black_box(sum);
                    count
                }
                K::UnusedQuery => {
                    let world = &fx.world;
                    let count = match &mut fx.prepared {
                        Prepared::Unused(state) => state.iter(world).count() as u64,
                        _ => 0,
                    };
                    black_box(count);
                    count
                }
                K::MultiQuery => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let world = &fx.world;
                    if let Prepared::Multi(prepared) = &mut fx.prepared {
                        for a in prepared.c0.iter(world) {
                            sum += a.0[0] as f64;
                            count += 1;
                        }
                        for b in prepared.c1.iter(world) {
                            sum += b.0[0] as f64;
                            count += 1;
                        }
                        for (a, b) in prepared.both.iter(world) {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        }
                    }
                    black_box(sum);
                    count
                }
                K::RandomEntityGet => {
                    let mut sum = 0.0f64;
                    let mut hits = 0u64;
                    for i in &fx.order {
                        let e = fx.entities[*i];
                        if let Some(p) = entry_read_c0(&fx.world, e) {
                            sum += p[0] as f64;
                            hits += 1;
                        }
                    }
                    black_box(sum);
                    hits
                }
                K::RandomEntityWrite => {
                    let mut hits = 0u64;
                    for i in &fx.order {
                        let e = fx.entities[*i];
                        if let Some(mut entry) = fx.world.entity_mut(e)
                            && let Some(p) = entry.get_mut::<C0>()
                        {
                            p.0[0] += 1.0;
                            hits += 1;
                        }
                    }
                    hits
                }
                K::DespawnAllEntities => {
                    for i in 0..fx.entities.len() {
                        let e = fx.entities[i];
                        fx.world.despawn(e);
                    }
                    n as u64
                }
                K::DespawnFiltered50Pct => {
                    let world = &mut fx.world;
                    if let Prepared::DespawnFiltered(state) = &mut fx.prepared {
                        state.despawn_batch(world) as u64
                    } else {
                        0
                    }
                }
                K::IterDespawn10Pct => {
                    let mut count = 0u64;
                    let world = &mut fx.world;
                    if let Prepared::IterDespawn(state) = &mut fx.prepared {
                        for mut entity in state.entities(world) {
                            let x = entity.read::<C0>().0[0];
                            if iter_despawn_hit(x as usize) {
                                entity.despawn();
                            } else {
                                let b = entity.read::<C1>().0[0];
                                entity.write::<C0>().0[0] += b;
                            }
                            count += 1;
                        }
                    }
                    count
                }
                K::UpdateAndReap => {
                    let Prepared::Write2(q) = &mut fx.prepared else {
                        unreachable!("update_and_reap requires a mutable query");
                    };
                    let mut count = 0u64;
                    q.retain_mut(&mut fx.world, |(a, b)| {
                        count += 1;
                        if iter_despawn_hit(a.0[0] as usize) {
                            return false;
                        }
                        a.0[0] += b.0[0];
                        true
                    });
                    count
                }
            }
        }

        fn observes(spec: &FixtureSpec) -> bool {
            scoped_observation(spec)
        }

        fn observe(fx: &mut Fixture, spec: &FixtureSpec) -> Observation {
            if !scoped_observation(spec) {
                return Observation::default();
            }
            let timed_read_sum = if spec.kind == K::ReadComponents {
                fx.read_sum
            } else {
                None
            };
            let world = &fx.world;
            // Scoped fixtures keep ascending ids; merge once, including holes
            // and stale generations, without per-entity entry allocations.
            let mut q = Query::<(Entity, &C0, &C1), ()>::new();
            let mut rows = q.iter(world).peekable();
            observe_scope(
                &fx.entities,
                |e| {
                    while rows.peek().is_some_and(|(id, _, _)| id.local_index() < e.local_index()) {
                        rows.next();
                    }
                    if rows.peek().is_some_and(|(id, _, _)| *id == e) {
                        rows.next().map(|(_, a, b)| (a.0, b.0))
                    } else {
                        None
                    }
                },
                timed_read_sum,
            )
        }

        fn validate_run(fx: &mut Fixture, spec: &FixtureSpec) -> Result<(), String> {
            match spec.kind {
                K::SpawnBundle | K::SpawnBatch => validate_creation_sample(fx, spec),
                K::ParWriteComponents => {
                    let entities = &fx.entities;
                    let world = &fx.world;
                    check_par_write_values(spec.entities, |i| {
                        let entry = world.entity(entities[i])?;
                        Some((entry.get::<C0>()?.0, entry.get::<C1>()?.0))
                    })
                }
                K::DespawnAllEntities => {
                    check_despawned(&fx.entities, |entity| fx.world.entity(entity).is_some())
                }
                K::DespawnFiltered50Pct => check_partial_despawn(
                    "despawn_filtered_50pct",
                    &fx.entities,
                    filtered_has_decoy,
                    |entity| fx.world.entity(entity).is_some(),
                ),
                K::IterDespawn10Pct => check_partial_despawn(
                    "iter_despawn_10pct",
                    &fx.entities,
                    iter_despawn_hit,
                    |entity| fx.world.entity(entity).is_some(),
                ),
                K::UpdateAndReap => check_update_and_reap(
                    &fx.entities,
                    |entity| fx.world.entity(entity).is_some(),
                    |id| {
                        let entity = fx.world.entity(id)?;
                        Some((entity.get::<C0>()?.0, entity.get::<C1>()?.0))
                    },
                ),
                _ => Ok(()),
            }
        }
    }

    pub(in crate::harness::adapters) fn spawn_fixture(
        world: &mut World,
        i: usize,
        components: usize,
        layout: Layout,
        density: f32,
    ) -> Entity {
        if layout == Layout::Dense {
            return spawn_dense(world, i, components);
        }
        match components {
            0 => crate::harness::spawn_bundle(world, ()),
            1 => {
                if present(layout, i, 0, density) {
                    spawn_dense(world, i, 1)
                } else {
                    crate::harness::spawn_bundle(world, ())
                }
            }
            _ => {
                let entity = if present(layout, i, 0, density) {
                    spawn_dense(world, i, 1)
                } else {
                    crate::harness::spawn_bundle(world, ())
                };
                for k in 1..components {
                    if present(layout, i, k, density) {
                        add_comp(world, entity, k, i, components);
                    }
                }
                entity
            }
        }
    }

    pub(in crate::harness::adapters) fn spawn_dense(world: &mut World, i: usize, components: usize) -> Entity {
        match components {
            0 => crate::harness::spawn_bundle(world, ()),
            1 => crate::harness::spawn_bundle(world, (C0(value(i, 0)),)),
            2 => crate::harness::spawn_bundle(
                world,
                (C0(value(i, 0)), C1(value(i, 1))),
            ),
            3 => crate::harness::spawn_bundle(
                world,
                (C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2))),
            ),
            4 => crate::harness::spawn_bundle(
                world,
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                ),
            ),
            5 => crate::harness::spawn_bundle(
                world,
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                    C4(value(i, 4)),
                ),
            ),
            6 => crate::harness::spawn_bundle(
                world,
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                    C4(value(i, 4)),
                    C5(value(i, 5)),
                ),
            ),
            7 => crate::harness::spawn_bundle(
                world,
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                    C4(value(i, 4)),
                    C5(value(i, 5)),
                    C6(value(i, 6)),
                ),
            ),
            8 => crate::harness::spawn_bundle(
                world,
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                    C4(value(i, 4)),
                    C5(value(i, 5)),
                    C6(value(i, 6)),
                    C7(value(i, 7)),
                ),
            ),
            _ => unreachable!("dense bundle arity"),
        }
    }

    /// Untimed creation-payload postcondition: spawn a small sample of the
    /// standard creation cells and read the C0/C1 values back.
    pub(in crate::harness::adapters) fn validate_creation_sample(
        fx: &mut Fixture,
        spec: &FixtureSpec,
    ) -> Result<(), String> {
        let sample = spec.entities.min(8);
        let entities: Vec<Entity> = match (spec.kind, spec.components) {
            (K::SpawnBatch, 1) => fx
                .world
                .spawn_batch((0..sample).map(|i| (C0(value(i, 0)),))),
            (K::SpawnBatch, 2) => fx.world.spawn_batch(
                (0..sample).map(|i| (C0(value(i, 0)), C1(value(i, 1)))),
            ),
            (K::SpawnBatch, 4) => fx.world.spawn_batch((0..sample).map(|i| {
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                )
            })),
            (K::SpawnBatch, 8) => fx.world.spawn_batch((0..sample).map(|i| {
                (
                    C0(value(i, 0)),
                    C1(value(i, 1)),
                    C2(value(i, 2)),
                    C3(value(i, 3)),
                    C4(value(i, 4)),
                    C5(value(i, 5)),
                    C6(value(i, 6)),
                    C7(value(i, 7)),
                )
            })),
            _ => (0..sample)
                .map(|i| spawn_dense(&mut fx.world, i, spec.components))
                .collect(),
        };
        for (i, &e) in entities.iter().enumerate() {
            let entry = fx
                .world
                .entity(e)
                .ok_or_else(|| format!("creation sample entity {i} is missing"))?;
            if spec.components >= 1 {
                let c0 = entry
                    .get::<C0>()
                    .map(|c| c.0)
                    .ok_or_else(|| format!("creation sample entity {i} has no C0"))?;
                let expected = value(i, 0);
                if c0 != expected {
                    return Err(format!(
                        "creation sample entity {i} C0={c0:?}; expected {expected:?}"
                    ));
                }
            }
            if spec.components >= 2 {
                let c1 = entry
                    .get::<C1>()
                    .map(|c| c.0)
                    .ok_or_else(|| format!("creation sample entity {i} has no C1"))?;
                let expected = value(i, 1);
                if c1 != expected {
                    return Err(format!(
                        "creation sample entity {i} C1={c1:?}; expected {expected:?}"
                    ));
                }
            }
        }
        Ok(())
    }

    pub(in crate::harness::adapters) fn add_comp(world: &mut World, e: Entity, k: usize, i: usize, _components: usize) {
        entry_set(world, e, k, i);
    }

    pub(in crate::harness::adapters) fn remove_comp(world: &mut World, e: Entity, k: usize, _components: usize) {
        entry_delete(world, e, k);
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn entry_dispatch_preserves_values_and_deletion_for_every_schema_prefix() {
            for components in 1..=8 {
                let mut world = configured_world(260, components);
                let entities: Vec<_> = (0..260).map(|_| world.spawn_id(())).collect();
                for (i, &id) in entities.iter().enumerate() {
                    assert_eq!(entry_read_c0(&world, id), None);
                    for k in 0..components {
                        add_comp(&mut world, id, k, i, components);
                    }
                    assert_eq!(entry_read_c0(&world, id), Some(value(i, 0)));
                }
                macro_rules! check {
                    ($index:literal, $component:ty) => {
                        if $index < components {
                            let mut q = Query::<(Entity, &$component), ()>::new();
                            let rows: Vec<_> = q
                                .iter(&world)
                                .map(|(id, c)| (id, c.0))
                                .collect();
                            assert_eq!(rows.len(), entities.len());
                            for (i, (id, val)) in rows.into_iter().enumerate() {
                                assert_eq!(id, entities[i]);
                                assert_eq!(val, value(i, $index));
                            }
                        }
                    };
                }
                check!(0, C0);
                check!(1, C1);
                check!(2, C2);
                check!(3, C3);
                check!(4, C4);
                check!(5, C5);
                check!(6, C6);
                check!(7, C7);
                for &id in &entities {
                    for k in 0..components {
                        remove_comp(&mut world, id, k, components);
                    }
                    assert_eq!(entry_read_c0(&world, id), None);
                }
                assert_eq!(world.len(), entities.len(), "last deletion retains the entity");
                world.despawn(entities[0]);
                assert_eq!(entry_read_c0(&world, entities[0]), None);
            }
        }
    }
}

pub(super) mod type_nagara {
    use super::*;
    use nagara_ecs::{Query, Read, World, WorldConfig, Write};

    /// Read the varying generated `TyK` payload for the first sample entities.
    ///
    /// `varying_type` keeps the first eight samples inside `Ty2..=Ty9` for every
    /// supported type count, so this small match is enough for validation.
    fn generated_value(world: &World, entity: nagara_ecs::Entity, k: usize) -> Option<u64> {
        let entry = world.entity(entity)?;
        match k {
            2 => entry.get::<Ty2>().map(|c| c.0),
            3 => entry.get::<Ty3>().map(|c| c.0),
            4 => entry.get::<Ty4>().map(|c| c.0),
            5 => entry.get::<Ty5>().map(|c| c.0),
            6 => entry.get::<Ty6>().map(|c| c.0),
            7 => entry.get::<Ty7>().map(|c| c.0),
            8 => entry.get::<Ty8>().map(|c| c.0),
            9 => entry.get::<Ty9>().map(|c| c.0),
            _ => None,
        }
    }

    pub struct Fixture {
        pub world: World,
        scratch: Vec<nagara_ecs::Entity>,
        entities: Vec<nagara_ecs::Entity>,
        types: usize,
        read: Query<(Read<Ty0>, Read<Ty1>), ()>,
        write: Query<(Write<Ty0>, Read<Ty1>), ()>,
    }

    pub struct B;

    impl TypeBackend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "nagara_ecs";

        fn empty(n: usize, types: usize, _op: TypeOp) -> Fixture {
            let world = nagara_declare_types(
                World::builder().config(WorldConfig {
                    entity_capacity: capacity_for((n + types).max(1)),
                    base_clusters: 1,
                }),
                types,
            )
            .build();
            Fixture {
                world,
                scratch: Vec::new(),
                entities: Vec::new(),
                types,
                read: Query::new(),
                write: Query::new(),
            }
        }

        fn prepare(fx: &mut Fixture) {
            // `update` only binds the filter state; the cached chunk/data plan is
            // built lazily by the first iterator. Construct throwaway iterators
            // here so the timed pass pays neither the filter bind nor the plan
            // rebuild.
            fx.read.update(&fx.world);
            {
                let _ = fx.read.iter(&fx.world);
            }
            fx.write.update(&fx.world);
            {
                let _ = fx.write.iter_mut(&mut fx.world);
            }
        }

        fn register(fx: &mut Fixture, types: usize) -> u64 {
            for create in NAGARA_CREATE.iter().take(types) {
                let e = create(&mut fx.world, false);
                fx.scratch.push(e);
            }
            types as u64
        }

        fn clear_scratch(fx: &mut Fixture) {
            for e in fx.scratch.drain(..) {
                fx.world.despawn(e);
            }
        }

        fn spawn(fx: &mut Fixture, n: usize, types: usize) -> u64 {
            for i in 0..n {
                black_box(NAGARA_CREATE[varying_type(i, types)](&mut fx.world, true));
            }
            n as u64
        }

        fn spawn_for_despawn(fx: &mut Fixture, n: usize, types: usize, layout: Layout) -> u64 {
            spawn_despawn_fixture(&mut fx.entities, n, types, layout, |ty| {
                NAGARA_CREATE[ty](&mut fx.world, true)
            })
        }

        fn despawn(fx: &mut Fixture, n: usize) -> u64 {
            for &e in &fx.entities {
                fx.world.despawn(e);
            }
            n as u64
        }

        fn read(fx: &mut Fixture, _n: usize) -> u64 {
            let world = &fx.world;
            let mut sum = 0u64;
            let mut count = 0u64;
            for (a, b) in fx.read.iter(world) {
                sum = sum.wrapping_add(a.0 ^ b.0);
                count += 1;
            }
            black_box(sum);
            count
        }

        fn read_block(fx: &mut Fixture, _n: usize) -> u64 {
            let world = &fx.world;
            let mut sum = 0u64;
            let mut count = 0u64;
            for (meta, (a, b)) in fx.read.dense(world) {
                for (x, y) in a.iter().zip(b.iter()) {
                    sum = sum.wrapping_add(x.0 ^ y.0);
                }
                count += meta.len() as u64;
            }
            black_box(sum);
            count
        }

        fn write(fx: &mut Fixture, _n: usize) -> u64 {
            let state = &mut fx.write;
            let world = &mut fx.world;
            let mut count = 0u64;
            for (a, b) in state.iter_mut(world) {
                a.0 = a.0.wrapping_add(b.0);
                count += 1;
            }
            count
        }

        fn write_block(fx: &mut Fixture, _n: usize) -> u64 {
            let state = &mut fx.write;
            let world = &mut fx.world;
            let mut count = 0u64;
            for (meta, (a, b)) in state.dense_mut(world) {
                for (x, y) in a.iter_mut().zip(b.iter()) {
                    x.0 = x.0.wrapping_add(y.0);
                }
                count += meta.len() as u64;
            }
            count
        }

        fn par_write_heavy(fx: &mut Fixture, n: usize) -> u64 {
            let state = &mut fx.write;
            let world = &mut fx.world;
            state
                .par_iter_mut(world)
                .threads(parallel_threads())
                .for_each(|(a, b)| {
                    heavy_step_u64(&mut a.0, b.0);
                });
            n as u64
        }

        fn par_read_heavy(fx: &mut Fixture, _n: usize) -> u64 {
            let world = &fx.world;
            let (sum, count) = fx
                .read
                .par_iter(world)
                .threads(parallel_threads())
                .fold(
                    || (0.0f64, 0u64),
                    |(sum, count), (a, b)| (sum + heavy_read_u64(a.0, b.0), count + 1),
                    |(s1, c1), (s2, c2)| (s1 + s2, c1 + c2),
                );
            black_box(sum);
            count
        }

        fn validate_run(fx: &mut Fixture, op: TypeOp) -> Result<(), String> {
            match op {
                TypeOp::Despawn => {
                    check_despawned(&fx.entities, |entity| fx.world.entity(entity).is_some())?;
                }
                TypeOp::Spawn => {
                    let sample = fx.entities.len().min(8);
                    for (i, &entity) in fx.entities.iter().take(sample).enumerate() {
                        let entry = fx
                            .world
                            .entity(entity)
                            .ok_or_else(|| format!("type spawn entity {i} is missing"))?;
                        let ty0 = entry
                            .get::<Ty0>()
                            .map(|c| c.0)
                            .ok_or_else(|| format!("type spawn entity {i} has no Ty0"))?;
                        let ty1 = entry
                            .get::<Ty1>()
                            .map(|c| c.0)
                            .ok_or_else(|| format!("type spawn entity {i} has no Ty1"))?;
                        if ty0 != 1 || ty1 != 2 {
                            return Err(format!(
                                "type spawn entity {i} has Ty0={ty0}, Ty1={ty1}; expected 1, 2"
                            ));
                        }
                        let k = varying_type(i, fx.types);
                        let actual = generated_value(&fx.world, entity, k)
                            .ok_or_else(|| format!("type spawn entity {i} has no Ty{k}"))?;
                        let expected = k as u64 + 3;
                        if actual != expected {
                            return Err(format!(
                                "type spawn entity {i} has Ty{k}={actual}; expected {expected}"
                            ));
                        }
                    }
                }
                _ => {}
            }
            Ok(())
        }
    }
}
