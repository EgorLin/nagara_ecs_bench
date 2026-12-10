use super::common::*;

pub(super) mod hecs_arm {
    use super::*;
    use hecs::{Entity, World};

    pub struct Fixture {
        pub world: World,
        pub entities: Vec<Entity>,
        pub order: Vec<usize>,
    }

    pub struct B;

    impl Backend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "hecs";

        fn setup(spec: &FixtureSpec) -> Fixture {
            let mut world = hecs::World::new();
            let mut entities = Vec::with_capacity(spec.entities);
            if spec.entities_only() {
                for _ in 0..spec.entities {
                    entities.push(world.spawn(()));
                }
            } else if spec.builds_entities() {
                for i in 0..spec.entities {
                    let e = if matches!(spec.kind, K::ReadFiltered | K::DespawnFiltered50Pct) {
                        if filtered_has_decoy(i) {
                            world.spawn((C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2))))
                        } else {
                            world.spawn((C0(value(i, 0)), C1(value(i, 1))))
                        }
                    } else if spec.kind == K::ReadOptional {
                        if optional_has_c1(i) {
                            world.spawn((C0(value(i, 0)), C1(value(i, 1))))
                        } else {
                            world.spawn((C0(value(i, 0)),))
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
                K::ReadComponents => spec.components <= 8,
                K::WriteComponents => spec.components <= 8,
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
                        black_box(fx.world.spawn(()));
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
                            0 => fx.world.spawn((C0(value(i, 0)), C1(value(i, 1)))),
                            1 => fx
                                .world
                                .spawn((C0(value(i, 0)), C1(value(i, 1)), C2(value(i, 2)))),
                            2 => fx
                                .world
                                .spawn((C0(value(i, 0)), C2(value(i, 2)), C3(value(i, 3)))),
                            _ => fx.world.spawn((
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
                            let count = fx
                                .world
                                .spawn_batch((0..n).map(|i| (C0(value(i, 0)),)))
                                .count();
                            black_box(count);
                        }
                        2 => {
                            let count = fx
                                .world
                                .spawn_batch((0..n).map(|i| (C0(value(i, 0)), C1(value(i, 1)))))
                                .count();
                            black_box(count);
                        }
                        4 => {
                            let count = fx
                                .world
                                .spawn_batch((0..n).map(|i| {
                                    (
                                        C0(value(i, 0)),
                                        C1(value(i, 1)),
                                        C2(value(i, 2)),
                                        C3(value(i, 3)),
                                    )
                                }))
                                .count();
                            black_box(count);
                        }
                        8 => {
                            let count = fx
                                .world
                                .spawn_batch((0..n).map(|i| {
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
                                .count();
                            black_box(count);
                        }
                        _ => unreachable!("hecs spawn_batch arity"),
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
                    match components {
                        1 => {
                            for a in fx.world.query::<&C0>().iter() {
                                sum += a.0[0] as f64;
                                count += 1;
                            }
                        }
                        2 => {
                            for (a, b) in fx.world.query::<(&C0, &C1)>().iter() {
                                sum += (a.0[0] + b.0[0]) as f64;
                                count += 1;
                            }
                        }
                        4 => {
                            for (a, b, c, d) in
                                fx.world.query::<(&C0, &C1, &C2, &C3)>().iter()
                            {
                                sum += (a.0[0] + b.0[0] + c.0[0] + d.0[0]) as f64;
                                count += 1;
                            }
                        }
                        8 => {
                            for (a, b, c, d, e, f, g, h) in fx
                                .world
                                .query::<(&C0, &C1, &C2, &C3, &C4, &C5, &C6, &C7)>()
                                .iter()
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
                        1 => {
                            for a in fx.world.query::<&mut C0>().iter() {
                                a.0[0] += 1.0;
                                count += 1;
                            }
                        }
                        2 => {
                            for (a, b) in fx.world.query::<(&mut C0, &C1)>().iter() {
                                a.0[0] += b.0[0];
                                count += 1;
                            }
                        }
                        4 => {
                            for (a, b, c, d) in
                                fx.world.query::<(&mut C0, &C1, &C2, &C3)>().iter()
                            {
                                a.0[0] += b.0[0] + c.0[0] + d.0[0];
                                count += 1;
                            }
                        }
                        8 => {
                            for (a, b, c, d, e, f, g, h) in fx
                                .world
                                .query::<(&mut C0, &C1, &C2, &C3, &C4, &C5, &C6, &C7)>()
                                .iter()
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
                K::ReadFragmented => {
                    let mut sum = 0.0f64;
                    let count = fx
                        .world
                        .query::<(&C0, &C1)>()
                        .iter()
                        .map(|(a, b)| {
                            sum += (a.0[0] + b.0[0]) as f64;
                            1u64
                        })
                        .sum();
                    black_box(sum);
                    count
                }
                K::ReadFiltered => {
                    let mut sum = 0.0f64;
                    let count = fx
                        .world
                        .query::<(&C0, &C1)>()
                        .without::<&C2>()
                        .iter()
                        .map(|(a, b)| {
                            sum += (a.0[0] + b.0[0]) as f64;
                            1u64
                        })
                        .sum();
                    black_box(sum);
                    count
                }
                K::ReadOptional => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    for (a, b) in fx.world.query::<(&C0, Option<&C1>)>().iter() {
                        sum += a.0[0] as f64 + b.map_or(0.0, |b| b.0[0] as f64);
                        count += 1;
                    }
                    black_box(sum);
                    count
                }
                K::UnusedQuery => {
                    let count = fx
                        .world
                        .query::<&C0>()
                        .with::<&C7>()
                        .iter()
                        .count() as u64;
                    black_box(count);
                    count
                }
                K::MultiQuery => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    for a in fx.world.query::<&C0>().iter() {
                        sum += a.0[0] as f64;
                        count += 1;
                    }
                    for b in fx.world.query::<&C1>().iter() {
                        sum += b.0[0] as f64;
                        count += 1;
                    }
                    for (a, b) in fx.world.query::<(&C0, &C1)>().iter() {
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
                        fx.world.despawn(e).ok();
                    }
                    n as u64
                }
                K::DespawnFiltered50Pct => {
                    let ids: Vec<Entity> = fx
                        .world
                        .query::<(Entity, &C2)>()
                        .iter()
                        .map(|(e, _)| e)
                        .collect();
                    let mut despawned = 0u64;
                    for e in ids {
                        if fx.world.despawn(e).is_ok() {
                            despawned += 1;
                        }
                    }
                    despawned
                }
                K::IterDespawn10Pct | K::UpdateAndReap => {
                    let mut to_despawn = Vec::new();
                    let mut count = 0u64;
                    for (e, (a, b)) in fx.world.query_mut::<(Entity, (&mut C0, &C1))>() {
                        if iter_despawn_hit(a.0[0] as usize) {
                            to_despawn.push(e);
                        } else {
                            a.0[0] += b.0[0];
                        }
                        count += 1;
                    }
                    for e in to_despawn {
                        fx.world.despawn(e).ok();
                    }
                    count
                }
                _ => unreachable!("unsupported hecs workload"),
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
                    check_despawned(&fx.entities, |entity| fx.world.contains(entity))
                }
                K::DespawnFiltered50Pct => check_partial_despawn(
                    "despawn_filtered_50pct",
                    &fx.entities,
                    filtered_has_decoy,
                    |entity| fx.world.contains(entity),
                ),
                K::IterDespawn10Pct => check_partial_despawn(
                    "iter_despawn_10pct",
                    &fx.entities,
                    iter_despawn_hit,
                    |entity| fx.world.contains(entity),
                ),
                K::UpdateAndReap => check_update_and_reap(
                    &fx.entities,
                    |entity| fx.world.contains(entity),
                    |entity| {
                        Some((
                            fx.world.get::<&C0>(entity).ok()?.0,
                            fx.world.get::<&C1>(entity).ok()?.0,
                        ))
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
        let e = if present(layout, i, 0, density) {
            world.spawn((C0(value(i, 0)),))
        } else {
            world.spawn(())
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
            0 => world.spawn(()),
            1 => world.spawn((C0(value(i, 0)),)),
            2 => world.spawn((C0(value(i, 0)), C1(value(i, 1)))),
            4 => world.spawn((
                C0(value(i, 0)),
                C1(value(i, 1)),
                C2(value(i, 2)),
                C3(value(i, 3)),
            )),
            8 => world.spawn((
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
                let e = world.spawn((C0(value(i, 0)),));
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
                .spawn_batch((0..sample).map(|i| (C0(value(i, 0)),)))
                .collect(),
            (K::SpawnBatch, 2) => fx
                .world
                .spawn_batch((0..sample).map(|i| (C0(value(i, 0)), C1(value(i, 1)))))
                .collect(),
            (K::SpawnBatch, 4) => fx
                .world
                .spawn_batch((0..sample).map(|i| {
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
                .spawn_batch((0..sample).map(|i| {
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

    pub(in crate::harness::adapters) fn add_comp(world: &mut World, e: Entity, k: usize, i: usize) {        match k {
            0 => { world.insert_one(e, C0(value(i, 0))).unwrap(); }
            1 => { world.insert_one(e, C1(value(i, 1))).unwrap(); }
            2 => { world.insert_one(e, C2(value(i, 2))).unwrap(); }
            3 => { world.insert_one(e, C3(value(i, 3))).unwrap(); }
            4 => { world.insert_one(e, C4(value(i, 4))).unwrap(); }
            5 => { world.insert_one(e, C5(value(i, 5))).unwrap(); }
            6 => { world.insert_one(e, C6(value(i, 6))).unwrap(); }
            7 => { world.insert_one(e, C7(value(i, 7))).unwrap(); }
            _ => unreachable!("component index"),
        }
    }

    pub(in crate::harness::adapters) fn remove_comp(world: &mut World, e: Entity, k: usize) {
        match k {
            0 => { world.remove_one::<C0>(e).unwrap(); }
            1 => { world.remove_one::<C1>(e).unwrap(); }
            2 => { world.remove_one::<C2>(e).unwrap(); }
            3 => { world.remove_one::<C3>(e).unwrap(); }
            4 => { world.remove_one::<C4>(e).unwrap(); }
            5 => { world.remove_one::<C5>(e).unwrap(); }
            6 => { world.remove_one::<C6>(e).unwrap(); }
            7 => { world.remove_one::<C7>(e).unwrap(); }
            _ => unreachable!("component index"),
        }
    }
}

pub(super) mod type_hecs {
    use super::*;

    fn generated_value(world: &hecs::World, entity: hecs::Entity, k: usize) -> Option<u64> {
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
        pub world: hecs::World,
        scratch: Vec<hecs::Entity>,
        entities: Vec<hecs::Entity>,
        types: usize,
    }

    pub struct B;

    impl TypeBackend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "hecs";

        fn supports(op: TypeOp) -> bool {
            matches!(op, TypeOp::Spawn | TypeOp::Despawn | TypeOp::Read | TypeOp::Write)
        }

        fn empty(_n: usize, types: usize, _op: TypeOp) -> Fixture {
            Fixture {
                world: hecs::World::new(),
                scratch: Vec::new(),
                entities: Vec::new(),
                types,
            }
        }

        fn register(fx: &mut Fixture, types: usize) -> u64 {
            for insert in HECS_INSERT.iter().take(types) {
                let e = fx.world.spawn(());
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
                let e = fx.world.spawn((Ty0(1), Ty1(2)));
                HECS_INSERT[varying_type(i, types)](&mut fx.world, e);
            }
            n as u64
        }

        fn spawn_for_despawn(fx: &mut Fixture, n: usize, types: usize, layout: Layout) -> u64 {
            spawn_despawn_fixture(&mut fx.entities, n, types, layout, |ty| {
                let e = fx.world.spawn((Ty0(1), Ty1(2)));
                HECS_INSERT[ty](&mut fx.world, e);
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
            for (a, b) in fx.world.query::<(&Ty0, &Ty1)>().iter() {
                sum = sum.wrapping_add(a.0 ^ b.0);
                count += 1;
            }
            black_box(sum);
            count
        }

        fn write(fx: &mut Fixture, _n: usize) -> u64 {
            let mut count = 0u64;
            for (a, b) in fx.world.query::<(&mut Ty0, &Ty1)>().iter() {
                a.0 = a.0.wrapping_add(b.0);
                count += 1;
            }
            count
        }

        fn validate_run(fx: &mut Fixture, op: TypeOp) -> Result<(), String> {
            match op {
                TypeOp::Despawn => {
                    check_despawned(&fx.entities, |entity| fx.world.contains(entity))?;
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
