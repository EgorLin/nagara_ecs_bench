use super::common::*;

pub(super) mod shipyard_arm {
    use super::*;
    use rayon::prelude::ParallelIterator;
    use shipyard::{EntitiesView, EntityId, Get, IntoIter, View, ViewMut, World};

    pub struct Fixture {
        pub world: World,
        pub entities: Vec<EntityId>,
        pub order: Vec<usize>,
    }

    pub struct B;

    impl Backend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "shipyard";

        fn setup(spec: &FixtureSpec) -> Fixture {
            if spec.kind.is_parallel() {
                let _ = rayon::ThreadPoolBuilder::new()
                    .num_threads(parallel_threads())
                    .build_global();
            }
            let mut world = World::new();
            let mut entities = Vec::with_capacity(spec.entities);
            if spec.entities_only() {
                for _ in 0..spec.entities {
                    entities.push(world.add_entity(()));
                }
            } else if spec.builds_entities() {
                for i in 0..spec.entities {
                    let e = if matches!(spec.kind, K::ReadFiltered | K::DespawnFiltered50Pct) {
                        if filtered_has_decoy(i) {
                            world.add_entity((C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2))))
                        } else {
                            world.add_entity((C0(value(i, 0)), C1(value(i, 1))))
                        }
                    } else if spec.kind == K::ReadOptional {
                        if optional_has_c1(i) {
                            world.add_entity((C0(value(i, 0)), C1(value(i, 1))))
                        } else {
                            world.add_entity((C0(value(i, 0)),))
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
            Fixture {
                world,
                entities,
                order,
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
                K::WriteComponents => matches!(spec.components, 2 | 4 | 8),
                K::ParWriteComponents | K::ParWriteHeavy | K::ParReadHeavy => spec.components == 2,
                K::ReadFragmented
                | K::ReadFiltered
                | K::ReadOptional
                | K::IterDespawn10Pct
                | K::UpdateAndReap => spec.components == 2,
                K::ReadComponentsBlock
                | K::ReadFragmentedBlock
                | K::WriteComponentsBlock
                | K::ParWriteHeavyBlock => false,
                K::UnusedQuery | K::MultiQuery | K::RandomEntityGet | K::RandomEntityWrite => true,
                _ => false,
            }
        }

        fn run(fx: &mut Fixture, spec: &FixtureSpec) -> u64 {
            let n = spec.entities;
            let components = spec.components;
            match spec.kind {
                K::SpawnEmpty => {
                    for _ in 0..n {
                        black_box(fx.world.add_entity(()));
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
                            0 => fx.world.add_entity((C0(value(i, 0)), C1(value(i, 1)))),
                            1 => fx
                                .world
                                .add_entity((C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2)))),
                            2 => fx
                                .world
                                .add_entity((C0(value(i, 0)), C2(value(i, 2)), C3(value(i, 3)))),
                            _ => fx.world.add_entity((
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
                            let count = fx.world.bulk_add_entity((0..n).map(|i| (C0(value(i, 0)),))).count();
                            black_box(count);
                        }
                        2 => {
                            let count = fx.world.bulk_add_entity((0..n).map(|i| (C0(value(i, 0)), C1(value(i, 1))))).count();
                            black_box(count);
                        }
                        4 => {
                            let count = fx.world.bulk_add_entity((0..n).map(|i| (C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2)), C3(value(i, 3))))).count();
                            black_box(count);
                        }
                        8 => {
                            let count = fx.world.bulk_add_entity((0..n).map(|i| (C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2)), C3(value(i, 3)), C4(value(i, 4)), C5(value(i, 5)), C6(value(i, 6)), C7(value(i, 7))))).count();
                            black_box(count);
                        }
                        _ => unreachable!("shipyard spawn_batch arity"),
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
                    let world = &fx.world;
                    match components {
                        1 => {
                            let v0 = world.borrow::<View<C0>>().unwrap();
                            for a in (&v0).iter() {
                                sum += a.0[0] as f64;
                                count += 1;
                            }
                        }
                        2 => {
                            let (v0, v1) = world.borrow::<(View<C0>, View<C1>)>().unwrap();
                            for (a, b) in (&v0, &v1).iter() {
                                sum += (a.0[0] + b.0[0]) as f64;
                                count += 1;
                            }
                        }
                        4 => {
                            let (v0, v1, v2, v3) = world
                                .borrow::<(View<C0>, View<C1>, View<C2>, View<C3>)>()
                                .unwrap();
                            for (a, b, c, d) in (&v0, &v1, &v2, &v3).iter() {
                                sum += (a.0[0] + b.0[0] + c.0[0] + d.0[0]) as f64;
                                count += 1;
                            }
                        }
                        8 => {
                            let (v0, v1, v2, v3, v4, v5, v6, v7) = world
                                .borrow::<(
                                    View<C0>,
                                    View<C1>,
                                    View<C2>,
                                    View<C3>,
                                    View<C4>,
                                    View<C5>,
                                    View<C6>,
                                    View<C7>,
                                )>()
                                .unwrap();
                            for (a, b, c, d, e, f, g, h) in
                                (&v0, &v1, &v2, &v3, &v4, &v5, &v6, &v7).iter()
                            {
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
                    match components {
                        2 => {
                            let (mut v0, v1) =
                                fx.world.borrow::<(ViewMut<C0>, View<C1>)>().unwrap();
                            for (a, b) in (&mut v0, &v1).iter() {
                                a.0[0] += b.0[0];
                                count += 1;
                            }
                        }
                        4 => {
                            let (mut v0, v1, v2, v3) = fx
                                .world
                                .borrow::<(ViewMut<C0>, View<C1>, View<C2>, View<C3>)>()
                                .unwrap();
                            for (a, b, c, d) in (&mut v0, &v1, &v2, &v3).iter() {
                                a.0[0] += b.0[0] + c.0[0] + d.0[0];
                                count += 1;
                            }
                        }
                        8 => {
                            let (mut v0, v1, v2, v3, v4, v5, v6, v7) = fx
                                .world
                                .borrow::<(
                                    ViewMut<C0>,
                                    View<C1>,
                                    View<C2>,
                                    View<C3>,
                                    View<C4>,
                                    View<C5>,
                                    View<C6>,
                                    View<C7>,
                                )>()
                                .unwrap();
                            for (a, b, c, d, e, f, g, h) in
                                (&mut v0, &v1, &v2, &v3, &v4, &v5, &v6, &v7).iter()
                            {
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
                    let (mut v0, v1) = fx.world.borrow::<(ViewMut<C0>, View<C1>)>().unwrap();
                    (&mut v0, &v1).par_iter().for_each(|(a, b)| {
                        a.0[0] += b.0[0];
                    });
                    n as u64
                }
                K::ParWriteHeavy => {
                    let (mut v0, v1) = fx.world.borrow::<(ViewMut<C0>, View<C1>)>().unwrap();
                    (&mut v0, &v1).par_iter().for_each(|(a, b)| {
                        heavy_step(&mut a.0, b.0);
                    });
                    n as u64
                }
                K::ParReadHeavy => {
                    let (v0, v1) = fx.world.borrow::<(View<C0>, View<C1>)>().unwrap();
                    let (sum, count) = (&v0, &v1)
                        .par_iter()
                        .map(|(a, b)| (heavy_read(a.0, b.0), 1u64))
                        .reduce(|| (0.0f64, 0u64), |(s1, c1), (s2, c2)| (s1 + s2, c1 + c2));
                    black_box(sum);
                    count
                }
                K::ReadFragmented => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let (v0, v1) = fx.world.borrow::<(View<C0>, View<C1>)>().unwrap();
                    for (a, b) in (&v0, &v1).iter() {
                        sum += (a.0[0] + b.0[0]) as f64;
                        count += 1;
                    }
                    black_box(sum);
                    count
                }
                K::ReadFiltered => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let (v0, v1, v2) = fx.world.borrow::<(View<C0>, View<C1>, View<C2>)>().unwrap();
                    for (a, b, _) in (&v0, &v1, !&v2).iter() {
                        sum += (a.0[0] + b.0[0]) as f64;
                        count += 1;
                    }
                    black_box(sum);
                    count
                }
                K::ReadOptional => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let (v0, v1) = fx.world.borrow::<(View<C0>, View<C1>)>().unwrap();
                    for (id, a) in (&v0).iter().with_id() {
                        let b = v1.get(id).ok();
                        sum += a.0[0] as f64 + b.map_or(0.0, |b| b.0[0] as f64);
                        count += 1;
                    }
                    black_box(sum);
                    count
                }
                K::UnusedQuery => {
                    let (v0, v7) = fx.world.borrow::<(View<C0>, View<C7>)>().unwrap();
                    let count = (&v0, &v7).iter().count() as u64;
                    black_box(count);
                    count
                }
                K::MultiQuery => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    let (v0, v1) = fx.world.borrow::<(View<C0>, View<C1>)>().unwrap();
                    for a in (&v0).iter() {
                        sum += a.0[0] as f64;
                        count += 1;
                    }
                    for b in (&v1).iter() {
                        sum += b.0[0] as f64;
                        count += 1;
                    }
                    for (a, b) in (&v0, &v1).iter() {
                        sum += (a.0[0] + b.0[0]) as f64;
                        count += 1;
                    }
                    black_box(sum);
                    count
                }
                K::RandomEntityGet => {
                    let mut sum = 0.0f64;
                    let mut hits = 0u64;
                    for i in &fx.order {
                        let e = fx.entities[*i];
                        if let Ok(p) = fx.world.get::<&C0>(e) {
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
                        if let Ok(mut p) = fx.world.get::<&mut C0>(e) {
                            p.0[0] += 1.0;
                            hits += 1;
                        }
                    }
                    hits
                }
                K::DespawnAllEntities => {
                    for i in 0..fx.entities.len() {
                        let e = fx.entities[i];
                        fx.world.delete_entity(e);
                    }
                    n as u64
                }
                K::DespawnFiltered50Pct => {
                    let ids: Vec<EntityId> = {
                        let v2 = fx.world.borrow::<View<C2>>().unwrap();
                        (&v2).iter().with_id().map(|(id, _)| id).collect()
                    };
                    let mut despawned = 0u64;
                    for id in ids {
                        if fx.world.delete_entity(id) {
                            despawned += 1;
                        }
                    }
                    despawned
                }
                K::IterDespawn10Pct | K::UpdateAndReap => {
                    let mut to_despawn = Vec::new();
                    let mut count = 0u64;
                    {
                        let (mut v0, v1) = fx.world.borrow::<(ViewMut<C0>, View<C1>)>().unwrap();
                        for (id, (a, b)) in (&mut v0, &v1).iter().with_id() {
                            if iter_despawn_hit(a.0[0] as usize) {
                                to_despawn.push(id);
                            } else {
                                a.0[0] += b.0[0];
                            }
                            count += 1;
                        }
                    }
                    for id in to_despawn {
                        fx.world.delete_entity(id);
                    }
                    count
                }
                _ => unreachable!("unsupported shipyard workload"),
            }
        }

        fn validate_run(fx: &mut Fixture, spec: &FixtureSpec) -> Result<(), String> {
            match spec.kind {
                K::SpawnBundle | K::SpawnBatch => validate_creation_sample(fx, spec),
                K::ParWriteComponents => {
                    let entities = &fx.entities;
                    let world = &fx.world;
                    check_par_write_values(spec.entities, |i| {
                        Some((
                            world.get::<&C0>(entities[i]).ok()?.0,
                            world.get::<&C1>(entities[i]).ok()?.0,
                        ))
                    })
                }
                K::DespawnAllEntities => {
                    let entities = &fx.entities;
                    check_despawned(entities, |entity| fx.world.is_entity_alive(entity))
                }
                K::DespawnFiltered50Pct => check_partial_despawn(
                    "despawn_filtered_50pct",
                    &fx.entities,
                    filtered_has_decoy,
                    |entity| fx.world.is_entity_alive(entity),
                ),
                K::IterDespawn10Pct => check_partial_despawn(
                    "iter_despawn_10pct",
                    &fx.entities,
                    iter_despawn_hit,
                    |entity| fx.world.is_entity_alive(entity),
                ),
                K::UpdateAndReap => {
                    let (entities, c0, c1) =
                        fx.world.borrow::<(EntitiesView, View<C0>, View<C1>)>().unwrap();
                    check_update_and_reap(
                        &fx.entities,
                        |entity| entities.is_alive(entity),
                        |entity| Some((c0.get(entity).ok()?.0, c1.get(entity).ok()?.0)),
                    )
                }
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
    ) -> EntityId {
        if layout == Layout::Dense {
            return spawn_dense(world, i, components);
        }
        let e = if present(layout, i, 0, density) {
            world.add_entity((C0(value(i, 0)),))
        } else {
            world.add_entity(())
        };
        for k in 1..components {
            if present(layout, i, k, density) {
                add_comp(world, e, k, i);
            }
        }
        e
    }

    pub(in crate::harness::adapters) fn spawn_dense(world: &mut World, i: usize, components: usize) -> EntityId {
        match components {
            0 => world.add_entity(()),
            1 => world.add_entity((C0(value(i, 0)),)),
            2 => world.add_entity((C0(value(i, 0)), C1(value(i, 1)))),
            4 => world.add_entity((
                C0(value(i, 0)),
                C1(value(i, 1)),
                C2(value(i, 2)),
                C3(value(i, 3)),
            )),
            8 => world.add_entity((
                C0(value(i, 0)),
                C1(value(i, 1)),
                C2(value(i, 2)),
                C3(value(i, 3)),
                C4(value(i, 4)),
                C5(value(i, 5)),
                C6(value(i, 6)),
                C7(value(i, 7)),
            )),
            _ => {
                let e = world.add_entity((C0(value(i, 0)),));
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
        let entities: Vec<EntityId> = match (spec.kind, spec.components) {
            (K::SpawnBatch, 1) => fx
                .world
                .bulk_add_entity((0..sample).map(|i| (C0(value(i, 0)),)))
                .collect(),
            (K::SpawnBatch, 2) => fx
                .world
                .bulk_add_entity((0..sample).map(|i| (C0(value(i, 0)), C1(value(i, 1)))))
                .collect(),
            (K::SpawnBatch, 4) => fx
                .world
                .bulk_add_entity((0..sample).map(|i| {
                    (
                        C0(value(i, 0)),
                        C1(value(i, 1)),
                        C2(value(i, 2)),
                        C3(value(i, 3)),
                    )
                }))
                .collect(),
            (K::SpawnBatch, 8) => fx
                .world
                .bulk_add_entity((0..sample).map(|i| {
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
                }))
                .collect(),
            _ => (0..sample)
                .map(|i| spawn_dense(&mut fx.world, i, spec.components))
                .collect(),
        };
        for (i, &e) in entities.iter().enumerate() {
            if spec.components >= 1 {
                expect_creation_component(
                    i,
                    "C0",
                    fx.world.get::<&C0>(e).ok().map(|c| c.0),
                    value(i, 0),
                )?;
            }
            if spec.components >= 2 {
                expect_creation_component(
                    i,
                    "C1",
                    fx.world.get::<&C1>(e).ok().map(|c| c.0),
                    value(i, 1),
                )?;
            }
            if spec.components >= 4 {
                expect_creation_component(
                    i,
                    "C2",
                    fx.world.get::<&C2>(e).ok().map(|c| c.0),
                    value(i, 2),
                )?;
                expect_creation_component(
                    i,
                    "C3",
                    fx.world.get::<&C3>(e).ok().map(|c| c.0),
                    value(i, 3),
                )?;
            }
        }
        Ok(())
    }

    pub(in crate::harness::adapters) fn add_comp(world: &mut World, e: EntityId, k: usize, i: usize) {
        match k {
            0 => { world.add_component(e, (C0(value(i, 0)),)); }
            1 => { world.add_component(e, (C1(value(i, 1)),)); }
            2 => { world.add_component(e, (C2(value(i, 2)),)); }
            3 => { world.add_component(e, (C3(value(i, 3)),)); }
            4 => { world.add_component(e, (C4(value(i, 4)),)); }
            5 => { world.add_component(e, (C5(value(i, 5)),)); }
            6 => { world.add_component(e, (C6(value(i, 6)),)); }
            7 => { world.add_component(e, (C7(value(i, 7)),)); }
            _ => unreachable!("component index"),
        }
    }

    pub(in crate::harness::adapters) fn remove_comp(world: &mut World, e: EntityId, k: usize) {
        match k {
            0 => { world.delete_component::<(C0,)>(e); }
            1 => { world.delete_component::<(C1,)>(e); }
            2 => { world.delete_component::<(C2,)>(e); }
            3 => { world.delete_component::<(C3,)>(e); }
            4 => { world.delete_component::<(C4,)>(e); }
            5 => { world.delete_component::<(C5,)>(e); }
            6 => { world.delete_component::<(C6,)>(e); }
            7 => { world.delete_component::<(C7,)>(e); }
            _ => unreachable!("component index"),
        }
    }
}

pub(super) mod type_shipyard {
    use super::*;
    use rayon::prelude::ParallelIterator;
    use shipyard::{IntoIter, View, ViewMut, World};

    fn generated_value(world: &World, entity: shipyard::EntityId, k: usize) -> Option<u64> {
        match k {
            2 => world.get::<&Ty2>(entity).ok().map(|c| c.0),
            3 => world.get::<&Ty3>(entity).ok().map(|c| c.0),
            4 => world.get::<&Ty4>(entity).ok().map(|c| c.0),
            5 => world.get::<&Ty5>(entity).ok().map(|c| c.0),
            6 => world.get::<&Ty6>(entity).ok().map(|c| c.0),
            7 => world.get::<&Ty7>(entity).ok().map(|c| c.0),
            8 => world.get::<&Ty8>(entity).ok().map(|c| c.0),
            9 => world.get::<&Ty9>(entity).ok().map(|c| c.0),
            _ => None,
        }
    }

    pub struct Fixture {
        pub world: World,
        scratch: Vec<shipyard::EntityId>,
        entities: Vec<shipyard::EntityId>,
        types: usize,
    }

    pub struct B;

    impl TypeBackend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "shipyard";

        fn supports(op: TypeOp) -> bool {
            !matches!(op, TypeOp::ReadBlock | TypeOp::WriteBlock)
        }

        fn empty(_n: usize, types: usize, op: TypeOp) -> Fixture {
            if matches!(op, TypeOp::ParWriteHeavy | TypeOp::ParReadHeavy) {
                let _ = rayon::ThreadPoolBuilder::new()
                    .num_threads(parallel_threads())
                    .build_global();
            }
            Fixture {
                world: World::new(),
                scratch: Vec::new(),
                entities: Vec::new(),
                types,
            }
        }

        fn register(fx: &mut Fixture, types: usize) -> u64 {
            for add in SHIPYARD_ADD.iter().take(types) {
                let e = fx.world.add_entity(());
                fx.scratch.push(e);
                add(&mut fx.world, e);
            }
            types as u64
        }

        fn clear_scratch(fx: &mut Fixture) {
            for e in fx.scratch.drain(..) {
                let _ = fx.world.delete_entity(e);
            }
        }

        fn spawn(fx: &mut Fixture, n: usize, types: usize) -> u64 {
            for i in 0..n {
                let e = fx.world.add_entity((Ty0(1), Ty1(2)));
                SHIPYARD_ADD[varying_type(i, types)](&mut fx.world, e);
            }
            n as u64
        }

        fn spawn_for_despawn(fx: &mut Fixture, n: usize, types: usize, layout: Layout) -> u64 {
            spawn_despawn_fixture(&mut fx.entities, n, types, layout, |ty| {
                let e = fx.world.add_entity((Ty0(1), Ty1(2)));
                SHIPYARD_ADD[ty](&mut fx.world, e);
                e
            })
        }

        fn despawn(fx: &mut Fixture, n: usize) -> u64 {
            for &e in &fx.entities {
                let _ = fx.world.delete_entity(e);
            }
            n as u64
        }

        fn read(fx: &mut Fixture, _n: usize) -> u64 {
            let (v0, v1) = fx
                .world
                .borrow::<(View<Ty0>, View<Ty1>)>()
                .expect("read views");
            let mut sum = 0u64;
            let mut count = 0u64;
            for (a, b) in (&v0, &v1).iter() {
                sum = sum.wrapping_add(a.0 ^ b.0);
                count += 1;
            }
            black_box(sum);
            count
        }

        fn write(fx: &mut Fixture, _n: usize) -> u64 {
            let (mut v0, v1) = fx
                .world
                .borrow::<(ViewMut<Ty0>, View<Ty1>)>()
                .expect("write views");
            let mut count = 0u64;
            for (a, b) in (&mut v0, &v1).iter() {
                a.0 = a.0.wrapping_add(b.0);
                count += 1;
            }
            count
        }

        fn par_write_heavy(fx: &mut Fixture, n: usize) -> u64 {
            let (mut v0, v1) = fx
                .world
                .borrow::<(ViewMut<Ty0>, View<Ty1>)>()
                .expect("write views");
            (&mut v0, &v1).par_iter().for_each(|(a, b)| {
                heavy_step_u64(&mut a.0, b.0);
            });
            n as u64
        }

        fn par_read_heavy(fx: &mut Fixture, _n: usize) -> u64 {
            let (v0, v1) = fx
                .world
                .borrow::<(View<Ty0>, View<Ty1>)>()
                .expect("read views");
            let (sum, count) = (&v0, &v1)
                .par_iter()
                .map(|(a, b)| (heavy_read_u64(a.0, b.0), 1u64))
                .reduce(|| (0.0f64, 0u64), |(s1, c1), (s2, c2)| (s1 + s2, c1 + c2));
            black_box(sum);
            count
        }

        fn validate_run(fx: &mut Fixture, op: TypeOp) -> Result<(), String> {
            match op {
                TypeOp::Despawn => {
                    let entities = &fx.entities;
                    check_despawned(entities, |entity| fx.world.is_entity_alive(entity))?;
                }
                TypeOp::Spawn => {
                    let sample = fx.entities.len().min(8);
                    for (i, &entity) in fx.entities.iter().take(sample).enumerate() {
                        expect_type_payload(
                            i,
                            "Ty0",
                            fx.world.get::<&Ty0>(entity).ok().map(|c| c.0),
                            1,
                        )?;
                        expect_type_payload(
                            i,
                            "Ty1",
                            fx.world.get::<&Ty1>(entity).ok().map(|c| c.0),
                            2,
                        )?;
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
