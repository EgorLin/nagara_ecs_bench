use super::common::*;

pub(super) mod bevy_arm {
    use super::*;
    use bevy_ecs::prelude::*;
    use bevy_ecs::query::QueryState;

    #[derive(Component, Clone, Copy, Debug)]
    pub struct B0(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B1(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B2(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B3(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B4(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B5(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B6(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct B7(pub [f32; 2]);

    #[allow(clippy::type_complexity)]
    pub enum Prepared {
        None,
        Read1(QueryState<&'static B0>),
        Read2(QueryState<(&'static B0, &'static B1)>),
        Read4(QueryState<(&'static B0, &'static B1, &'static B2, &'static B3)>),
        Read8(QueryState<(
            &'static B0,
            &'static B1,
            &'static B2,
            &'static B3,
            &'static B4,
            &'static B5,
            &'static B6,
            &'static B7,
        )>),
        Write1(QueryState<&'static mut B0>),
        Write2(QueryState<(&'static mut B0, &'static B1)>),
        Write4(QueryState<(&'static mut B0, &'static B1, &'static B2, &'static B3)>),
        Write8(QueryState<(
            &'static mut B0,
            &'static B1,
            &'static B2,
            &'static B3,
            &'static B4,
            &'static B5,
            &'static B6,
            &'static B7,
        )>),
        ReadFiltered(QueryState<(&'static B0, &'static B1), Without<B2>>),
        ReadOptional(QueryState<(&'static B0, Option<&'static B1>)>),
        ReadChanged(QueryState<(&'static B0, &'static B1), Changed<B0>>),
        DespawnFiltered(QueryState<Entity, With<B2>>),
        IterDespawn(QueryState<(Entity, &'static mut B0, &'static B1)>),
        Unused(QueryState<&'static B0, With<B7>>),
        Multi(Box<MultiPrepared>),
    }

    pub struct MultiPrepared {
        c0: QueryState<&'static B0>,
        c1: QueryState<&'static B1>,
        both: QueryState<(&'static B0, &'static B1)>,
    }

    pub(in crate::harness::adapters) fn prepare(world: &mut World, kind: WorkloadKind, components: usize) -> Prepared {
        match kind {
            K::ReadComponents | K::ParReadHeavy => match components {
                1 => Prepared::Read1(world.query::<&'static B0>()),
                2 => Prepared::Read2(world.query::<(&'static B0, &'static B1)>()),
                4 => Prepared::Read4(
                    world.query::<(&'static B0, &'static B1, &'static B2, &'static B3)>(),
                ),
                8 => Prepared::Read8(world.query::<(
                    &'static B0,
                    &'static B1,
                    &'static B2,
                    &'static B3,
                    &'static B4,
                    &'static B5,
                    &'static B6,
                    &'static B7,
                )>()),
                _ => Prepared::None,
            },
            K::WriteComponents | K::ParWriteComponents | K::ParWriteHeavy => match components {
                1 => Prepared::Write1(world.query::<&'static mut B0>()),
                2 => Prepared::Write2(world.query::<(&'static mut B0, &'static B1)>()),
                4 => Prepared::Write4(
                    world.query::<(&'static mut B0, &'static B1, &'static B2, &'static B3)>(),
                ),
                8 => Prepared::Write8(world.query::<(
                    &'static mut B0,
                    &'static B1,
                    &'static B2,
                    &'static B3,
                    &'static B4,
                    &'static B5,
                    &'static B6,
                    &'static B7,
                )>()),
                _ => Prepared::None,
            },
            K::ReadFragmented => {
                Prepared::Read2(world.query::<(&'static B0, &'static B1)>())
            }
            K::ReadFiltered => {
                Prepared::ReadFiltered(world.query_filtered::<(&'static B0, &'static B1), Without<B2>>())
            }
            K::ReadOptional => {
                Prepared::ReadOptional(world.query::<(&'static B0, Option<&'static B1>)>())
            }
            K::ReadChanged => {
                Prepared::ReadChanged(world.query_filtered::<(&'static B0, &'static B1), Changed<B0>>())
            }
            K::DespawnFiltered50Pct => {
                Prepared::DespawnFiltered(world.query_filtered::<Entity, With<B2>>())
            }
            K::IterDespawn10Pct | K::UpdateAndReap => {
                Prepared::IterDespawn(world.query::<(Entity, &'static mut B0, &'static B1)>())
            }
            K::UnusedQuery => {
                Prepared::Unused(world.query_filtered::<&'static B0, With<B7>>())
            }
            K::MultiQuery => Prepared::Multi(Box::new(MultiPrepared {
                c0: world.query::<&'static B0>(),
                c1: world.query::<&'static B1>(),
                both: world.query::<(&'static B0, &'static B1)>(),
            })),
            _ => Prepared::None,
        }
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
        match component {
            0 => {
                let mut c = *fx.world.get::<B0>(e).expect("B0 present");
                c.0[field] = value;
                fx.world.entity_mut(e).insert(c);
            }
            1 => {
                let mut c = *fx.world.get::<B1>(e).expect("B1 present");
                c.0[field] = value;
                fx.world.entity_mut(e).insert(c);
            }
            _ => unreachable!("scoped component index"),
        }
    }

    impl Backend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "bevy_ecs";

        fn setup(spec: &FixtureSpec) -> Fixture {
            if spec.kind.is_parallel() {
                bevy_tasks::ComputeTaskPool::get_or_init(|| {
                    bevy_tasks::TaskPoolBuilder::new()
                        .num_threads(parallel_threads())
                        .build()
                });
            }
            let mut world = World::new();
            let mut entities = Vec::with_capacity(spec.entities);
            if spec.entities_only() {
                for _ in 0..spec.entities {
                    entities.push(world.spawn(()).id());
                }
            } else if spec.builds_entities() {
                for i in 0..spec.entities {
                    let e = if matches!(spec.kind, K::ReadFiltered | K::DespawnFiltered50Pct) {
                        if filtered_has_decoy(i) {
                            world.spawn((B0(value(i, 0)), B1(value(i, 1)), B2(value(i, 2)))).id()
                        } else {
                            world.spawn((B0(value(i, 0)), B1(value(i, 1)))).id()
                        }
                    } else if spec.kind == K::ReadOptional {
                        if optional_has_c1(i) {
                            world.spawn((B0(value(i, 0)), B1(value(i, 1)))).id()
                        } else {
                            world.spawn((B0(value(i, 0)),)).id()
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
            let order = if spec.shuffle() {
                shuffled(spec.entities)
            } else {
                Vec::new()
            };
            let prepared = prepare(&mut world, spec.kind, spec.components);
            if spec.kind == K::ReadChanged {
                // Reset Bevy's change cursor after fixture spawn and query
                // preparation, before the targeted mutations. Only the rows
                // touched below may satisfy `Changed<B0>`.
                world.clear_trackers();
                for (i, &e) in entities.iter().enumerate() {
                    if changed_block_hit(i) {
                        world.get_mut::<B0>(e).unwrap().0[0] += 1.0;
                    }
                }
            }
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
                K::ReadComponents => spec.components <= 8,
                K::WriteComponents => spec.components <= 8,
                K::ParWriteComponents | K::ParWriteHeavy | K::ParReadHeavy => spec.components == 2,
                K::ReadFragmented
                | K::ReadFiltered
                | K::ReadOptional
                | K::ReadChanged
                | K::IterDespawn10Pct
                | K::UpdateAndReap => spec.components == 2,
                K::ReadComponentsBlock
                | K::ReadFragmentedBlock
                | K::WriteComponentsBlock
                | K::ParWriteHeavyBlock => false,
                K::UnusedQuery | K::MultiQuery | K::RandomEntityGet | K::RandomEntityWrite => true,
            }
        }

        fn run(fx: &mut Fixture, spec: &FixtureSpec) -> u64 {
            let n = spec.entities;
            let components = spec.components;
            match spec.kind {
                K::SpawnEmpty => {
                    for _ in 0..n {
                        black_box(fx.world.spawn(()).id());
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
                            0 => fx.world.spawn((B0(value(i, 0)), B1(value(i, 1)))).id(),
                            1 => fx
                                .world
                                .spawn((B0(value(i, 0)), B1(value(i, 1)), B2(value(i, 2))))
                                .id(),
                            2 => fx
                                .world
                                .spawn((B0(value(i, 0)), B2(value(i, 2)), B3(value(i, 3))))
                                .id(),
                            _ => fx
                                .world
                                .spawn((
                                    B0(value(i, 0)),
                                    B1(value(i, 1)),
                                    B2(value(i, 2)),
                                    B3(value(i, 3)),
                                ))
                                .id(),
                        };
                        black_box(e);
                    }
                    n as u64
                }
                K::SpawnBatch => {
                    match components {
                        1 => {
                            let count = fx.world.spawn_batch((0..n).map(|i| (B0(value(i, 0)),))).count();
                            black_box(count);
                        }
                        2 => {
                            let count = fx.world.spawn_batch((0..n).map(|i| (B0(value(i, 0)), B1(value(i, 1))))).count();
                            black_box(count);
                        }
                        4 => {
                            let count = fx.world.spawn_batch((0..n).map(|i| (B0(value(i, 0)), B1(value(i, 1)), B2(value(i, 2)), B3(value(i, 3))))).count();
                            black_box(count);
                        }
                        8 => {
                            let count = fx.world.spawn_batch((0..n).map(|i| (B0(value(i, 0)), B1(value(i, 1)), B2(value(i, 2)), B3(value(i, 3)), B4(value(i, 4)), B5(value(i, 5)), B6(value(i, 6)), B7(value(i, 7))))).count();
                            black_box(count);
                        }
                        _ => unreachable!("bevy spawn_batch arity"),
                    }
                    n as u64
                }
                K::AddComponents => {
                    for (i, e) in fx.entities.iter().enumerate() {
                        for k in 0..components {
                            add_comp(&mut fx.world, *e, k, i);
                        }
                    }
                    (n * components) as u64
                }
                K::RemoveComponents => {
                    for e in &fx.entities {
                        for k in 0..components {
                            remove_comp(&mut fx.world, *e, k);
                        }
                    }
                    (n * components) as u64
                }
                K::AddRemoveC2 => {
                    for (i, e) in fx.entities.iter().enumerate() {
                        for k in 0..components {
                            add_comp(&mut fx.world, *e, k, i);
                        }
                        for k in 0..components {
                            remove_comp(&mut fx.world, *e, k);
                        }
                    }
                    (n * components * 2) as u64
                }
                K::ReadComponents => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    match &mut fx.prepared {
                        Prepared::Read1(q) => {
                            for a in q.iter(&fx.world) {
                                sum += a.0[0] as f64;
                                count += 1;
                            }
                        }
                        Prepared::Read2(q) => {
                            for (a, b) in q.iter(&fx.world) {
                                sum += (a.0[0] + b.0[0]) as f64;
                                count += 1;
                            }
                            if scoped_observation(spec) {
                                fx.read_sum = Some(sum);
                            }
                        }
                        Prepared::Read4(q) => {
                            for (a, b, c, d) in q.iter(&fx.world) {
                                sum += (a.0[0] + b.0[0] + c.0[0] + d.0[0]) as f64;
                                count += 1;
                            }
                        }
                        Prepared::Read8(q) => {
                            for (a, b, c, d, e, f, g, h) in q.iter(&fx.world) {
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
                K::WriteComponents => {
                    let mut count = 0u64;
                    match &mut fx.prepared {
                        Prepared::Write1(q) => {
                            for mut a in q.iter_mut(&mut fx.world) {
                                a.0[0] += 1.0;
                                count += 1;
                            }
                        }
                        Prepared::Write2(q) => {
                            for (mut a, b) in q.iter_mut(&mut fx.world) {
                                a.0[0] += b.0[0];
                                count += 1;
                            }
                        }
                        Prepared::Write4(q) => {
                            for (mut a, b, c, d) in q.iter_mut(&mut fx.world) {
                                a.0[0] += b.0[0] + c.0[0] + d.0[0];
                                count += 1;
                            }
                        }
                        Prepared::Write8(q) => {
                            for (mut a, b, c, d, e, f, g, h) in q.iter_mut(&mut fx.world) {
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
                K::ParWriteComponents => {
                    if let Prepared::Write2(q) = &mut fx.prepared {
                        q.par_iter_mut(&mut fx.world).for_each(|(mut a, b)| {
                            a.0[0] += b.0[0];
                        });
                    }
                    n as u64
                }
                K::ParWriteHeavy => {
                    if let Prepared::Write2(q) = &mut fx.prepared {
                        q.par_iter_mut(&mut fx.world).for_each(|(mut a, b)| {
                            heavy_step(&mut a.0, b.0);
                        });
                    }
                    n as u64
                }
                K::ParReadHeavy => {
                    struct LocalAcc<'a> {
                        sum: f64,
                        count: u64,
                        out: &'a std::sync::Mutex<(f64, u64)>,
                    }
                    impl Drop for LocalAcc<'_> {
                        fn drop(&mut self) {
                            let mut guard = self.out.lock().unwrap();
                            guard.0 += self.sum;
                            guard.1 += self.count;
                        }
                    }
                    let total = std::sync::Mutex::new((0.0f64, 0u64));
                    if let Prepared::Read2(q) = &mut fx.prepared {
                        q.par_iter(&fx.world).for_each_init(
                            || LocalAcc {
                                sum: 0.0,
                                count: 0,
                                out: &total,
                            },
                            |acc, (a, b)| {
                                acc.sum += heavy_read(a.0, b.0);
                                acc.count += 1;
                            },
                        );
                    }
                    let (sum, count) = total.into_inner().unwrap();
                    black_box(sum);
                    count
                }
                K::ReadFragmented => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::Read2(q) = &mut fx.prepared {
                        for (a, b) in q.iter(&fx.world) {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        }
                    }
                    black_box(sum);
                    count
                }
                K::ReadFiltered => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::ReadFiltered(q) = &mut fx.prepared {
                        for (a, b) in q.iter(&fx.world) {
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
                    if let Prepared::ReadOptional(q) = &mut fx.prepared {
                        for (a, b) in q.iter(&fx.world) {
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
                    if let Prepared::ReadChanged(q) = &mut fx.prepared {
                        for (a, b) in q.iter(&fx.world) {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        }
                    }
                    black_box(sum);
                    count
                }
                K::UnusedQuery => {
                    let mut count = 0u64;
                    if let Prepared::Unused(q) = &mut fx.prepared {
                        count = q.iter(&fx.world).count() as u64;
                    }
                    black_box(count);
                    count
                }
                K::MultiQuery => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::Multi(prepared) = &mut fx.prepared {
                        for a in prepared.c0.iter(&fx.world) {
                            sum += a.0[0] as f64;
                            count += 1;
                        }
                        for b in prepared.c1.iter(&fx.world) {
                            sum += b.0[0] as f64;
                            count += 1;
                        }
                        for (a, b) in prepared.both.iter(&fx.world) {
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
                        if let Some(p) = fx.world.get::<B0>(e) {
                            sum += p.0[0] as f64;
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
                        if let Some(mut p) = fx.world.get_mut::<B0>(e) {
                            p.0[0] += 1.0;
                            hits += 1;
                        }
                    }
                    hits
                }
                K::DespawnAllEntities => {
                    for i in 0..fx.entities.len() {
                        let e = fx.entities[i];
                        let _ = fx.world.despawn(e);
                    }
                    n as u64
                }
                K::DespawnFiltered50Pct => {
                    let ids: Vec<Entity> = if let Prepared::DespawnFiltered(q) = &mut fx.prepared {
                        q.iter(&fx.world).collect()
                    } else {
                        Vec::new()
                    };
                    let mut despawned = 0u64;
                    for e in ids {
                        if fx.world.despawn(e) {
                            despawned += 1;
                        }
                    }
                    despawned
                }
                K::IterDespawn10Pct | K::UpdateAndReap => {
                    let mut to_despawn = Vec::new();
                    let mut count = 0u64;
                    if let Prepared::IterDespawn(q) = &mut fx.prepared {
                        for (e, mut a, b) in q.iter_mut(&mut fx.world) {
                            if iter_despawn_hit(a.0[0] as usize) {
                                to_despawn.push(e);
                            } else {
                                a.0[0] += b.0[0];
                            }
                            count += 1;
                        }
                    }
                    for e in to_despawn {
                        let _ = fx.world.despawn(e);
                    }
                    count
                }
                _ => unreachable!("unsupported bevy workload"),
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
            // Immutable component reads: the observer must not touch Bevy's
            // change ticks. The timed write remains the only mutation track.
            let world = &fx.world;
            observe_scope(
                &fx.entities,
                |e| match (world.get::<B0>(e), world.get::<B1>(e)) {
                    (Some(a), Some(b)) => Some((a.0, b.0)),
                    _ => None,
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
                        Some((
                            world.get::<B0>(entities[i])?.0,
                            world.get::<B1>(entities[i])?.0,
                        ))
                    })
                }
                K::DespawnAllEntities => {
                    check_despawned(&fx.entities, |entity| {
                        fx.world.get_entity(entity).is_ok()
                    })
                }
                K::DespawnFiltered50Pct => check_partial_despawn(
                    "despawn_filtered_50pct",
                    &fx.entities,
                    filtered_has_decoy,
                    |entity| fx.world.get_entity(entity).is_ok(),
                ),
                K::IterDespawn10Pct => check_partial_despawn(
                    "iter_despawn_10pct",
                    &fx.entities,
                    iter_despawn_hit,
                    |entity| fx.world.get_entity(entity).is_ok(),
                ),
                K::UpdateAndReap => check_update_and_reap(
                    &fx.entities,
                    |entity| fx.world.get_entity(entity).is_ok(),
                    |entity| Some((fx.world.get::<B0>(entity)?.0, fx.world.get::<B1>(entity)?.0)),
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
        let e = if present(layout, i, 0, density) {
            world.spawn((B0(value(i, 0)),)).id()
        } else {
            world.spawn(()).id()
        };
        for k in 1..components {
            if present(layout, i, k, density) {
                add_comp(world, e, k, i);
            }
        }
        e
    }

    pub(in crate::harness::adapters) fn spawn_dense(world: &mut World, i: usize, components: usize) -> Entity {
        match components {
            0 => world.spawn(()).id(),
            1 => world.spawn((B0(value(i, 0)),)).id(),
            2 => world.spawn((B0(value(i, 0)), B1(value(i, 1)))).id(),
            4 => world
                .spawn((
                    B0(value(i, 0)),
                    B1(value(i, 1)),
                    B2(value(i, 2)),
                    B3(value(i, 3)),
                ))
                .id(),
            8 => world
                .spawn((
                    B0(value(i, 0)),
                    B1(value(i, 1)),
                    B2(value(i, 2)),
                    B3(value(i, 3)),
                    B4(value(i, 4)),
                    B5(value(i, 5)),
                    B6(value(i, 6)),
                    B7(value(i, 7)),
                ))
                .id(),
            _ => {
                let e = world.spawn((B0(value(i, 0)),)).id();
                for k in 1..components {
                    add_comp(world, e, k, i);
                }
                e
            }
        }
    }

    pub(in crate::harness::adapters) fn validate_creation_sample(
        fx: &mut Fixture,
        spec: &FixtureSpec,
    ) -> Result<(), String> {
        let sample = spec.entities.min(8);
        let entities: Vec<Entity> = match (spec.kind, spec.components) {
            (K::SpawnBatch, 1) => fx
                .world
                .spawn_batch((0..sample).map(|i| (B0(value(i, 0)),)))
                .collect(),
            (K::SpawnBatch, 2) => fx
                .world
                .spawn_batch((0..sample).map(|i| (B0(value(i, 0)), B1(value(i, 1)))))
                .collect(),
            (K::SpawnBatch, 4) => fx
                .world
                .spawn_batch((0..sample).map(|i| {
                    (
                        B0(value(i, 0)),
                        B1(value(i, 1)),
                        B2(value(i, 2)),
                        B3(value(i, 3)),
                    )
                }))
                .collect(),
            (K::SpawnBatch, 8) => fx
                .world
                .spawn_batch((0..sample).map(|i| {
                    (
                        B0(value(i, 0)),
                        B1(value(i, 1)),
                        B2(value(i, 2)),
                        B3(value(i, 3)),
                        B4(value(i, 4)),
                        B5(value(i, 5)),
                        B6(value(i, 6)),
                        B7(value(i, 7)),
                    )
                }))
                .collect(),
            _ => (0..sample)
                .map(|i| spawn_dense(&mut fx.world, i, spec.components))
                .collect(),
        };
        for (i, &e) in entities.iter().enumerate() {
            if spec.components >= 1 {
                expect_creation_component(i, "B0", fx.world.get::<B0>(e).map(|c| c.0), value(i, 0))?;
            }
            if spec.components >= 2 {
                expect_creation_component(i, "B1", fx.world.get::<B1>(e).map(|c| c.0), value(i, 1))?;
            }
            if spec.components >= 4 {
                expect_creation_component(i, "B2", fx.world.get::<B2>(e).map(|c| c.0), value(i, 2))?;
                expect_creation_component(i, "B3", fx.world.get::<B3>(e).map(|c| c.0), value(i, 3))?;
            }
        }
        Ok(())
    }

    pub(in crate::harness::adapters) fn add_comp(world: &mut World, e: Entity, k: usize, i: usize) {
        match k {
            0 => { world.entity_mut(e).insert(B0(value(i, 0))); }
            1 => { world.entity_mut(e).insert(B1(value(i, 1))); }
            2 => { world.entity_mut(e).insert(B2(value(i, 2))); }
            3 => { world.entity_mut(e).insert(B3(value(i, 3))); }
            4 => { world.entity_mut(e).insert(B4(value(i, 4))); }
            5 => { world.entity_mut(e).insert(B5(value(i, 5))); }
            6 => { world.entity_mut(e).insert(B6(value(i, 6))); }
            7 => { world.entity_mut(e).insert(B7(value(i, 7))); }
            _ => unreachable!("component index"),
        }
    }

    pub(in crate::harness::adapters) fn remove_comp(world: &mut World, e: Entity, k: usize) {
        match k {
            0 => { world.entity_mut(e).remove::<B0>(); }
            1 => { world.entity_mut(e).remove::<B1>(); }
            2 => { world.entity_mut(e).remove::<B2>(); }
            3 => { world.entity_mut(e).remove::<B3>(); }
            4 => { world.entity_mut(e).remove::<B4>(); }
            5 => { world.entity_mut(e).remove::<B5>(); }
            6 => { world.entity_mut(e).remove::<B6>(); }
            7 => { world.entity_mut(e).remove::<B7>(); }
            _ => unreachable!("component index"),
        }
    }
}

pub(super) mod type_bevy {
    use super::*;
    use bevy_ecs::query::QueryState;

    fn generated_value(
        world: &bevy_ecs::world::World,
        entity: bevy_ecs::entity::Entity,
        k: usize,
    ) -> Option<u64> {
        match k {
            2 => world.get::<Ty2>(entity).map(|c| c.0),
            3 => world.get::<Ty3>(entity).map(|c| c.0),
            4 => world.get::<Ty4>(entity).map(|c| c.0),
            5 => world.get::<Ty5>(entity).map(|c| c.0),
            6 => world.get::<Ty6>(entity).map(|c| c.0),
            7 => world.get::<Ty7>(entity).map(|c| c.0),
            8 => world.get::<Ty8>(entity).map(|c| c.0),
            9 => world.get::<Ty9>(entity).map(|c| c.0),
            _ => None,
        }
    }

    pub struct Fixture {
        pub world: bevy_ecs::world::World,
        scratch: Vec<bevy_ecs::entity::Entity>,
        entities: Vec<bevy_ecs::entity::Entity>,
        types: usize,
        read: QueryState<(&'static Ty0, &'static Ty1)>,
        write: QueryState<(&'static mut Ty0, &'static Ty1)>,
    }

    pub struct B;

    impl TypeBackend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "bevy_ecs";

        fn supports(op: TypeOp) -> bool {
            !matches!(op, TypeOp::ReadBlock | TypeOp::WriteBlock)
        }

        fn empty(_n: usize, types: usize, op: TypeOp) -> Fixture {
            if matches!(op, TypeOp::ParWriteHeavy | TypeOp::ParReadHeavy) {
                bevy_tasks::ComputeTaskPool::get_or_init(|| {
                    bevy_tasks::TaskPoolBuilder::new()
                        .num_threads(parallel_threads())
                        .build()
                });
            }
            let mut world = bevy_ecs::world::World::new();
            let read = world.query::<(&'static Ty0, &'static Ty1)>();
            let write = world.query::<(&'static mut Ty0, &'static Ty1)>();
            Fixture {
                world,
                scratch: Vec::new(),
                entities: Vec::new(),
                types,
                read,
                write,
            }
        }

        fn register(fx: &mut Fixture, types: usize) -> u64 {
            for insert in BEVY_INSERT.iter().take(types) {
                let e = fx.world.spawn(()).id();
                fx.scratch.push(e);
                insert(&mut fx.world, e);
            }
            types as u64
        }

        fn clear_scratch(fx: &mut Fixture) {
            for e in fx.scratch.drain(..) {
                let _ = fx.world.despawn(e);
            }
        }

        fn spawn(fx: &mut Fixture, n: usize, types: usize) -> u64 {
            for i in 0..n {
                let e = fx.world.spawn((Ty0(1), Ty1(2))).id();
                BEVY_INSERT[varying_type(i, types)](&mut fx.world, e);
            }
            n as u64
        }

        fn spawn_for_despawn(fx: &mut Fixture, n: usize, types: usize, layout: Layout) -> u64 {
            spawn_despawn_fixture(&mut fx.entities, n, types, layout, |ty| {
                let e = fx.world.spawn((Ty0(1), Ty1(2))).id();
                BEVY_INSERT[ty](&mut fx.world, e);
                e
            })
        }

        fn despawn(fx: &mut Fixture, n: usize) -> u64 {
            for &e in &fx.entities {
                let _ = fx.world.despawn(e);
            }
            n as u64
        }

        fn read(fx: &mut Fixture, _n: usize) -> u64 {
            let mut sum = 0u64;
            let mut count = 0u64;
            for (a, b) in fx.read.iter(&fx.world) {
                sum = sum.wrapping_add(a.0 ^ b.0);
                count += 1;
            }
            black_box(sum);
            count
        }

        fn write(fx: &mut Fixture, _n: usize) -> u64 {
            let state = &mut fx.write;
            let world = &mut fx.world;
            let mut count = 0u64;
            for (mut a, b) in state.iter_mut(world) {
                a.0 = a.0.wrapping_add(b.0);
                count += 1;
            }
            count
        }

        fn par_write_heavy(fx: &mut Fixture, n: usize) -> u64 {
            fx.write.par_iter_mut(&mut fx.world).for_each(|(mut a, b)| {
                heavy_step_u64(&mut a.0, b.0);
            });
            n as u64
        }

        fn par_read_heavy(fx: &mut Fixture, _n: usize) -> u64 {
            struct LocalAcc<'a> {
                sum: f64,
                count: u64,
                out: &'a std::sync::Mutex<(f64, u64)>,
            }
            impl Drop for LocalAcc<'_> {
                fn drop(&mut self) {
                    let mut guard = self.out.lock().unwrap();
                    guard.0 += self.sum;
                    guard.1 += self.count;
                }
            }
            let total = std::sync::Mutex::new((0.0f64, 0u64));
            fx.read.par_iter(&fx.world).for_each_init(
                || LocalAcc {
                    sum: 0.0,
                    count: 0,
                    out: &total,
                },
                |acc, (a, b)| {
                    acc.sum += heavy_read_u64(a.0, b.0);
                    acc.count += 1;
                },
            );
            let (sum, count) = total.into_inner().unwrap();
            black_box(sum);
            count
        }

        fn validate_run(fx: &mut Fixture, op: TypeOp) -> Result<(), String> {
            match op {
                TypeOp::Despawn => {
                    check_despawned(&fx.entities, |entity| {
                        fx.world.get_entity(entity).is_ok()
                    })?;
                }
                TypeOp::Spawn => {
                    let sample = fx.entities.len().min(8);
                    for (i, &entity) in fx.entities.iter().take(sample).enumerate() {
                        expect_type_payload(i, "Ty0", fx.world.get::<Ty0>(entity).map(|c| c.0), 1)?;
                        expect_type_payload(i, "Ty1", fx.world.get::<Ty1>(entity).map(|c| c.0), 2)?;
                        let k = varying_type(i, fx.types);
                        expect_type_payload(
                            i,
                            &format!("Ty{k}"),
                            generated_value(&fx.world, entity, k),
                            k as u64 + 3,
                        )?;
                    }
                }
                _ => {}
            }
            Ok(())
        }
    }
}
