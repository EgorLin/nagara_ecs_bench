use super::common::*;
use super::generated::{TYPE_COUNT, TYPE_SIZE};
use super::*;
use super::nagara::{nagara_arm, type_nagara};
use super::hecs::{hecs_arm, type_hecs};
use super::bevy::{bevy_arm, type_bevy};
use super::shipyard::{shipyard_arm, type_shipyard};
use super::flecs::{flecs_arm, type_flecs};

#[allow(clippy::module_inception)]
mod tests {
    use super::*;

    #[test]
    fn expected_count_follows_the_workload_contract() {
        let spec = |kind, entities, components, layout, density| FixtureSpec {
            kind,
            entities,
            components,
            types: 1,
            layout,
            density,
            capacity: entities,
        };
        assert_eq!(
            spec(K::ReadComponents, 100, 2, Layout::Dense, 1.0).expected_count(),
            100
        );
        assert_eq!(
            spec(K::AddComponents, 100, 4, Layout::Dense, 1.0).expected_count(),
            400
        );
        assert_eq!(
            spec(K::AddRemoveC2, 100, 2, Layout::Dense, 1.0).expected_count(),
            400
        );
        assert_eq!(
            spec(K::MultiQuery, 100, 2, Layout::Dense, 1.0).expected_count(),
            300
        );
        assert_eq!(
            spec(K::UnusedQuery, 100, 1, Layout::Dense, 1.0).expected_count(),
            0
        );
        assert_eq!(
            spec(K::ReadFragmented, 100, 2, Layout::Modular, 1.0).expected_count(),
            50
        );
        assert_eq!(
            spec(K::ReadFragmented, 100, 2, Layout::Sparse, 1.0).expected_count(),
            100
        );
        assert_eq!(
            spec(K::ReadFragmented, 100, 2, Layout::Random, 0.0).expected_count(),
            0
        );
    }

    #[test]
    fn count_check_catches_an_arm_that_returns_no_rows() {
        let spec = FixtureSpec {
            kind: K::ReadComponents,
            entities: 64,
            components: 3,
            types: 1,
            layout: Layout::Dense,
            density: 1.0,
            capacity: 64,
        };
        let error = validate_standard(ArmKind::Hecs, &spec)
            .expect("hecs builds C3 fixtures but has no C3 read arm");
        assert!(error.contains("expected 64"), "{error}");
        assert!(error.contains("observed 0"), "{error}");
    }

    #[test]
    fn generated_table_covers_the_lane_axis() {
        const { assert!(TYPE_COUNT >= 1024); }
        assert_eq!(TYPE_SIZE, 8);
    }

    #[test]
    fn varying_type_never_collides_with_the_query_tuple() {
        for types in [3usize, 64, 256, 512, 1024] {
            let mut seen = vec![false; types];
            for i in 0..types * 2 {
                let k = varying_type(i, types);
                assert!((2..types).contains(&k), "types={types} k={k}");
                seen[k] = true;
            }
            for (k, was_seen) in seen.iter().enumerate().take(types).skip(2) {
                assert!(*was_seen, "decoy type {k} unused at types={types}");
            }
        }
    }

    fn exercise<A: TypeBackend>() {
        let n = 16usize;
        let types = 64usize;
        for op in [
            TypeOp::Spawn,
            TypeOp::Despawn,
            TypeOp::Read,
            TypeOp::ReadBlock,
            TypeOp::Write,
            TypeOp::WriteBlock,
            TypeOp::ParWriteHeavy,
            TypeOp::ParReadHeavy,
        ] {
            if !A::supports(op) {
                continue;
            }
            let mut fx = A::empty(n, types, op);
            assert_eq!(A::register(&mut fx, types), types as u64);
            A::clear_scratch(&mut fx);
            match op {
                TypeOp::Spawn => assert_eq!(A::spawn(&mut fx, n, types), n as u64, "{op:?}"),
                TypeOp::Despawn => {
                    assert_eq!(A::spawn_for_despawn(&mut fx, n, types, Layout::Dense), n as u64);
                    assert_eq!(A::despawn(&mut fx, n), n as u64, "{op:?}");
                }
                TypeOp::Read => {
                    assert_eq!(A::spawn(&mut fx, n, types), n as u64);
                    assert_eq!(A::read(&mut fx, n), n as u64, "{op:?}");
                }
                TypeOp::ReadBlock => {
                    assert_eq!(A::spawn(&mut fx, n, types), n as u64);
                    assert_eq!(A::read_block(&mut fx, n), n as u64, "{op:?}");
                }
                TypeOp::Write => {
                    assert_eq!(A::spawn(&mut fx, n, types), n as u64);
                    assert_eq!(A::write(&mut fx, n), n as u64, "{op:?}");
                }
                TypeOp::WriteBlock => {
                    assert_eq!(A::spawn(&mut fx, n, types), n as u64);
                    assert_eq!(A::write_block(&mut fx, n), n as u64, "{op:?}");
                }
                TypeOp::ParWriteHeavy => {
                    assert_eq!(A::spawn(&mut fx, n, types), n as u64);
                    assert_eq!(A::par_write_heavy(&mut fx, n), n as u64, "{op:?}");
                }
                TypeOp::ParReadHeavy => {
                    assert_eq!(A::spawn(&mut fx, n, types), n as u64);
                    assert_eq!(A::par_read_heavy(&mut fx, n), n as u64, "{op:?}");
                }
            }
        }
    }

    fn standard_spec(kind: WorkloadKind, components: usize) -> FixtureSpec {
        FixtureSpec {
            kind,
            entities: 32,
            components,
            types: 1,
            layout: Layout::Dense,
            density: 1.0,
            capacity: 32,
        }
    }

    fn exercise_standard<B: Backend>() {
        let n = 32u64;
        let cases: &[(WorkloadKind, usize, u64)] = &[
            (K::SpawnEmpty, 0, n),
            (K::SpawnBundle, 2, n),
            (K::SpawnBatch, 2, n),
            (K::AddComponents, 2, n * 2),
            (K::RemoveComponents, 2, n * 2),
            (K::AddRemoveC2, 2, n * 4),
            (K::ReadComponents, 2, n),
            (K::WriteComponents, 2, n),
            (K::ReadFragmented, 2, n),
            (K::ReadFiltered, 2, n / 2),
            (K::ReadChanged, 2, n),
            (K::UnusedQuery, 1, 0),
            (K::MultiQuery, 2, n * 3),
            (K::RandomEntityGet, 2, n),
            (K::DespawnAllEntities, 2, n),
        ];
        for &(kind, components, expected) in cases {
            let spec = standard_spec(kind, components);
            if !B::supports(&spec) {
                continue;
            }
            let mut fixture = B::setup(&spec);
            assert_eq!(
                B::run(&mut fixture, &spec),
                expected,
                "{} {kind:?} c{components}",
                B::NAME
            );
        }
        for (kind, expected) in [
            (K::ReadComponentsBlock, n),
            (K::ReadFragmentedBlock, n),
            (K::WriteComponentsBlock, n),
            (K::ParWriteComponents, n),
            (K::ParWriteHeavy, n),
            (K::ParWriteHeavyBlock, n),
            (K::ParReadHeavy, n),
        ] {
            let spec = standard_spec(kind, 2);
            if !B::supports(&spec) {
                continue;
            }
            let mut fixture = B::setup(&spec);
            assert_eq!(
                B::run(&mut fixture, &spec),
                expected,
                "{} {kind:?}",
                B::NAME
            );
        }
    }

    #[test]
    fn every_standard_arm_counts_every_workload() {
        exercise_standard::<nagara_arm::B>();
        exercise_standard::<hecs_arm::B>();
        exercise_standard::<bevy_arm::B>();
        exercise_standard::<shipyard_arm::B>();
        exercise_standard::<flecs_arm::B>();
    }

    #[derive(Clone, Copy, Debug)]
    struct UndeclaredSentinel;

    impl nagara_ecs::Component for UndeclaredSentinel {}

    fn assert_undeclared_write_panics<T: nagara_ecs::Component>(
        world: &mut nagara_ecs::World,
        value: T,
    ) {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            world.spawn_id((value,));
        }));
        assert!(
            result.is_err(),
            "writing an undeclared component must panic in debug tests"
        );
    }

    fn assert_undeclared_component_panics(
        world: &mut nagara_ecs::World,
        index: usize,
    ) {
        match index {
            0 => assert_undeclared_write_panics(world, C0([0.0; 2])),
            1 => assert_undeclared_write_panics(world, C1([0.0; 2])),
            2 => assert_undeclared_write_panics(world, C2([0.0; 2])),
            3 => assert_undeclared_write_panics(world, C3([0.0; 2])),
            4 => assert_undeclared_write_panics(world, C4([0.0; 2])),
            5 => assert_undeclared_write_panics(world, C5([0.0; 2])),
            6 => assert_undeclared_write_panics(world, C6([0.0; 2])),
            7 => assert_undeclared_write_panics(world, C7([0.0; 2])),
            8 => assert_undeclared_write_panics(world, UndeclaredSentinel),
            _ => unreachable!("standard schema covers 0..=8 components"),
        }
    }

    fn check_standard_schema(kind: WorkloadKind, components: usize) {
        let spec = standard_spec(kind, components);
        assert!(
            nagara_arm::B::supports(&spec),
            "{kind:?} c{components} must be supported"
        );
        let mut fixture = nagara_arm::B::setup(&spec);
        nagara_arm::B::run(&mut fixture, &spec);
        assert_undeclared_component_panics(&mut fixture.world, spec.world_components());
    }

    #[test]
    fn nagara_standard_schema_matches_supported_writes() {
        for (kind, components) in [
            (K::SpawnEmpty, 0),
            (K::SpawnBundle, 1),
            (K::SpawnBundle, 2),
            (K::SpawnBundle, 4),
            (K::SpawnBundle, 8),
            (K::SpawnBatch, 1),
            (K::SpawnBatch, 2),
            (K::SpawnBatch, 4),
            (K::SpawnBatch, 8),
            (K::AddComponents, 1),
            (K::AddComponents, 2),
            (K::AddComponents, 4),
            (K::AddComponents, 8),
            (K::AddRemoveC2, 2),
            (K::RemoveComponents, 2),
            (K::RemoveComponents, 8),
            (K::ReadComponents, 1),
            (K::ReadComponents, 2),
            (K::ReadComponents, 4),
            (K::ReadComponents, 8),
            (K::WriteComponents, 2),
            (K::WriteComponents, 4),
            (K::WriteComponents, 8),
            (K::ReadComponentsBlock, 2),
            (K::ReadFragmented, 2),
            (K::ReadFiltered, 2),
            (K::ReadChanged, 2),
            (K::ReadFragmentedBlock, 2),
            (K::WriteComponentsBlock, 2),
            (K::ParWriteComponents, 2),
            (K::ParWriteHeavy, 2),
            (K::ParWriteHeavyBlock, 2),
            (K::ParReadHeavy, 2),
            (K::MultiQuery, 2),
            (K::RandomEntityGet, 2),
            (K::DespawnAllEntities, 2),
        ] {
            check_standard_schema(kind, components);
        }
    }

    #[test]
    fn nagara_unused_query_keeps_c7_undeclared() {
        let spec = standard_spec(K::UnusedQuery, 1);
        let mut fixture = nagara_arm::B::setup(&spec);
        assert_eq!(
            nagara_arm::B::run(&mut fixture, &spec),
            0,
            "C7 is query-only absent and must match zero entities"
        );
        assert_undeclared_write_panics(&mut fixture.world, C7([0.0; 2]));
        assert_undeclared_write_panics(&mut fixture.world, C1([0.0; 2]));
    }

    #[test]
    fn nagara_generated_schema_declares_exact_requested_prefix() {
        for types in [64usize, 256, 512, 1024] {
            let mut fixture = type_nagara::B::empty(0, types, TypeOp::Spawn);
            assert_eq!(fixture.world.len(), 0, "types={types}");
            assert_eq!(
                fixture.world.stats().allocated_pages,
                0,
                "types={types} must not allocate pages before insertion"
            );
            assert_eq!(
                fixture.world.stats().allocated_chunks,
                0,
                "types={types} must not allocate chunks before insertion"
            );

            assert_eq!(
                type_nagara::B::register(&mut fixture, types),
                types as u64,
                "types={types} must accept every requested generated insert"
            );
            assert_eq!(fixture.world.len(), types, "types={types}");

            if types < TYPE_COUNT {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    NAGARA_CREATE[types](&mut fixture.world, false);
                }));
                assert!(
                    result.is_err(),
                    "types={types} must leave Ty{types} undeclared"
                );
            }
            assert_undeclared_write_panics(&mut fixture.world, UndeclaredSentinel);
        }
    }

    #[test]
    fn every_arm_registers_and_queries_real_types() {
        exercise::<type_nagara::B>();
        exercise::<type_hecs::B>();
        exercise::<type_bevy::B>();
        exercise::<type_shipyard::B>();
        exercise::<type_flecs::B>();
    }

    // ------------------------------------------ scoped read/write observation

    const BOUNDARY_SIZES: [usize; 8] = [0, 1, 63, 64, 65, 4095, 4096, 4097];

    fn scoped_spec(kind: WorkloadKind, entities: usize) -> FixtureSpec {
        FixtureSpec {
            kind,
            entities,
            components: 2,
            types: 1,
            layout: Layout::Dense,
            density: 1.0,
            capacity: entities,
        }
    }

    /// Independent expected read reduction: C0[0] + C1[0] is `i + i` for every
    /// entity in `0..n`, so the result is `n * (n - 1)`.
    fn expected_read_sum(n: usize) -> f64 {
        if n < 2 {
            0.0
        } else {
            n as f64 * (n as f64 - 1.0)
        }
    }

    fn expected_read_digest(n: usize) -> u64 {
        let mut digest = DIGEST_SEED;
        for i in 0..n {
            digest = mix_component_digest(digest, value(i, 0), value(i, 1));
        }
        digest
    }

    fn write_digest_with(n: usize, a0_offset: f32, a1: f32, b0_offset: f32, b1: f32) -> u64 {
        let mut digest = DIGEST_SEED;
        for i in 0..n {
            let a = [value(i, 0)[0] + value(i, 1)[0] + a0_offset, a1];
            let b = [value(i, 1)[0] + b0_offset, b1];
            digest = mix_component_digest(digest, a, b);
        }
        digest
    }

    fn expected_write_digest(n: usize) -> u64 {
        write_digest_with(n, 0.0, 0.0, 0.0, 1.0)
    }

    fn validate_read(observed: Observation, n: usize) -> Result<(), String> {
        if observed.count != n as u64 {
            return Err(format!("read count {} != {n}", observed.count));
        }
        let expected_sum = expected_read_sum(n);
        if observed.read_sum != Some(expected_sum) {
            return Err(format!(
                "timed read reduction {:?} != {expected_sum}",
                observed.read_sum
            ));
        }
        let expected_digest = expected_read_digest(n);
        if observed.payload_digest != Some(expected_digest) {
            return Err(format!(
                "read payload digest {:?} != {expected_digest}",
                observed.payload_digest
            ));
        }
        Ok(())
    }

    fn validate_write(observed: Observation, n: usize) -> Result<(), String> {
        if observed.count != n as u64 {
            return Err(format!("write count {} != {n}", observed.count));
        }
        if observed.read_sum.is_some() {
            return Err("write observation must not report a read reduction".into());
        }
        let expected_digest = expected_write_digest(n);
        if observed.payload_digest != Some(expected_digest) {
            return Err(format!(
                "write payload digest {:?} != {expected_digest}",
                observed.payload_digest
            ));
        }
        Ok(())
    }

    fn check_scoped_observations<B: Backend>(kind: WorkloadKind) {
        for n in BOUNDARY_SIZES {
            let spec = scoped_spec(kind, n);
            assert!(
                B::observes(&spec),
                "{} must select the scoped observer for {kind:?}",
                B::NAME
            );

            let mut fixture = B::setup(&spec);
            let count = B::run(&mut fixture, &spec);
            assert_eq!(count, n as u64, "{} {kind:?} n={n} run count", B::NAME);
            let observed = B::observe(&mut fixture, &spec);
            let validated = match kind {
                K::ReadComponents => validate_read(observed, n),
                K::WriteComponents => validate_write(observed, n),
                _ => unreachable!("only scoped read/write kinds"),
            };
            validated.unwrap_or_else(|error| panic!("{} {kind:?} n={n}: {error}", B::NAME));

            // Fresh fixture per sample: no state may leak from the first run.
            let mut fresh = B::setup(&spec);
            assert_eq!(
                B::run(&mut fresh, &spec),
                count,
                "{} {kind:?} n={n}",
                B::NAME
            );
            assert_eq!(
                B::observe(&mut fresh, &spec),
                observed,
                "{} {kind:?} n={n} fresh fixture drift",
                B::NAME
            );

            if kind == K::ReadComponents {
                // Reading must preserve the payload; a second timed read of the
                // same fixture must reproduce both the reduction and data.
                assert_eq!(B::run(&mut fixture, &spec), count, "{} n={n}", B::NAME);
                assert_eq!(
                    B::observe(&mut fixture, &spec),
                    observed,
                    "{} n={n} read mutated the payload",
                    B::NAME
                );
            }
        }
    }

    #[test]
    fn nagara_scoped_read_write_observations_match_independent_expectations() {
        check_scoped_observations::<nagara_arm::B>(K::ReadComponents);
        check_scoped_observations::<nagara_arm::B>(K::WriteComponents);
    }

    #[test]
    fn nagara_observer_merge_skips_missing_pairs_stale_ids_and_nonfixture_rows() {
        let spec = scoped_spec(K::WriteComponents, 260);
        let mut fixture = nagara_arm::B::setup(&spec);
        let missing_component = fixture.entities[64];
        let stale = fixture.entities[255];
        fixture.world.delete_batch::<C1>([missing_component]);
        assert!(fixture.world.despawn(stale));
        let replacement = fixture.world.spawn_id((C0([91.0; 2]), C1([92.0; 2])));
        assert_eq!(replacement.local_index(), stale.local_index());
        assert_ne!(replacement, stale);
        fixture.world.spawn_id((C0([93.0; 2]), C1([94.0; 2])));
        let expected = observe_scope(
            &fixture.entities,
            |id| {
                if id == missing_component || id == stale {
                    None
                } else {
                    let i = fixture.entities.iter().position(|&e| e == id).unwrap();
                    Some((value(i, 0), value(i, 1)))
                }
            },
            None,
        );
        assert_eq!(nagara_arm::B::observe(&mut fixture, &spec), expected);
    }

    #[test]
    fn bevy_scoped_read_write_observations_match_independent_expectations() {
        check_scoped_observations::<bevy_arm::B>(K::ReadComponents);
        check_scoped_observations::<bevy_arm::B>(K::WriteComponents);
    }

    #[test]
    fn parallel_write_workloads_mutate_c0() {
        use flecs_ecs::prelude::EntityViewGet;
        for kind in [K::ParWriteComponents, K::ParWriteHeavy] {
            let spec = standard_spec(kind, 2);

            let mut nag = nagara_arm::B::setup(&spec);
            let before = nag.world.entity(nag.entities[1]).unwrap().get::<C0>().unwrap().0[0];
            assert_eq!(nagara_arm::B::run(&mut nag, &spec), 32);
            let after = nag.world.entity(nag.entities[1]).unwrap().get::<C0>().unwrap().0[0];
            assert_ne!(after, before, "nagara {kind:?} must mutate C0");

            let mut bvy = bevy_arm::B::setup(&spec);
            let before = bvy.world.get::<bevy_arm::B0>(bvy.entities[1]).unwrap().0[0];
            assert_eq!(bevy_arm::B::run(&mut bvy, &spec), 32);
            let after = bvy.world.get::<bevy_arm::B0>(bvy.entities[1]).unwrap().0[0];
            assert_ne!(after, before, "bevy {kind:?} must mutate B0");

            let mut shp = shipyard_arm::B::setup(&spec);
            let before = shp.world.get::<&C0>(shp.entities[1]).unwrap().0[0];
            assert_eq!(shipyard_arm::B::run(&mut shp, &spec), 32);
            let after = shp.world.get::<&C0>(shp.entities[1]).unwrap().0[0];
            assert_ne!(after, before, "shipyard {kind:?} must mutate C0");

            let mut flc = flecs_arm::B::setup(&spec);
            let before = flc.world.entity_from_id(flc.entities[1]).get::<&flecs_arm::F0>(|c| c.0[0]);
            assert_eq!(flecs_arm::B::run(&mut flc, &spec), 32);
            let after = flc.world.entity_from_id(flc.entities[1]).get::<&flecs_arm::F0>(|c| c.0[0]);
            assert_ne!(after, before, "flecs {kind:?} must mutate F0");
        }
    }

    fn corrupt_nagara_par_write(fx: &mut nagara_arm::Fixture, i: usize) {
        let entity = fx.entities[i];
        let mut entry = fx.world.entity_mut(entity).unwrap();
        let mut component = *entry.read::<C0>();
        component.0[0] += 1.0;
        entry.set(component);
    }

    fn corrupt_hecs_par_write(fx: &mut hecs_arm::Fixture, i: usize) {
        let entity = fx.entities[i];
        let mut component = fx.world.get::<&mut C0>(entity).unwrap();
        component.0[0] += 1.0;
    }

    fn corrupt_bevy_par_write(fx: &mut bevy_arm::Fixture, i: usize) {
        let entity = fx.entities[i];
        fx.world.get_mut::<bevy_arm::B0>(entity).unwrap().0[0] += 1.0;
    }

    fn corrupt_shipyard_par_write(fx: &mut shipyard_arm::Fixture, i: usize) {
        let entity = fx.entities[i];
        let mut component = fx.world.get::<&mut C0>(entity).unwrap();
        component.0[0] += 1.0;
    }

    fn corrupt_flecs_par_write(fx: &mut flecs_arm::Fixture, i: usize) {
        let entity = fx.entities[i];
        let _ = fx.world.entity_from_id(entity).set(flecs_arm::F0([12345.0, 0.0]));
    }

    fn check_par_write_validation<B: Backend>(corrupt: fn(&mut B::Fixture, usize)) {
        let spec = standard_spec(K::ParWriteComponents, 2);
        if !B::supports(&spec) {
            return;
        }
        let mut fixture = B::setup(&spec);
        assert!(
            B::validate_run(&mut fixture, &spec).is_err(),
            "{} must reject the unwritten fixture",
            B::NAME
        );
        assert_eq!(B::run(&mut fixture, &spec), 32, "{}", B::NAME);
        assert!(
            B::validate_run(&mut fixture, &spec).is_ok(),
            "{} must accept the parallel-write result",
            B::NAME
        );
        corrupt(&mut fixture, 5);
        assert!(
            B::validate_run(&mut fixture, &spec).is_err(),
            "{} must reject a corrupted parallel-write row",
            B::NAME
        );
    }

    #[test]
    fn par_write_validation_checks_values_and_ids() {
        check_par_write_validation::<nagara_arm::B>(corrupt_nagara_par_write);
        check_par_write_validation::<hecs_arm::B>(corrupt_hecs_par_write);
        check_par_write_validation::<bevy_arm::B>(corrupt_bevy_par_write);
        check_par_write_validation::<shipyard_arm::B>(corrupt_shipyard_par_write);
        check_par_write_validation::<flecs_arm::B>(corrupt_flecs_par_write);
    }

    fn check_standard_despawn_validation<B: Backend>() {
        let spec = standard_spec(K::DespawnAllEntities, 2);
        if !B::supports(&spec) {
            return;
        }
        let mut fixture = B::setup(&spec);
        assert!(
            B::validate_run(&mut fixture, &spec).is_err(),
            "{} must reject a fixture whose original ids are still alive",
            B::NAME
        );
        assert_eq!(B::run(&mut fixture, &spec), 32, "{}", B::NAME);
        assert!(
            B::validate_run(&mut fixture, &spec).is_ok(),
            "{} must accept a fully despawned fixture",
            B::NAME
        );
    }

    #[test]
    fn despawn_postconditions_check_every_original_id() {
        check_standard_despawn_validation::<nagara_arm::B>();
        check_standard_despawn_validation::<hecs_arm::B>();
        check_standard_despawn_validation::<bevy_arm::B>();
        check_standard_despawn_validation::<shipyard_arm::B>();
        check_standard_despawn_validation::<flecs_arm::B>();
    }

    fn check_type_despawn_validation<A: TypeBackend>() {
        if !A::supports(TypeOp::Despawn) {
            return;
        }
        let n = 16usize;
        let types = 64usize;
        let mut fixture = A::empty(n, types, TypeOp::Despawn);
        assert_eq!(A::register(&mut fixture, types), types as u64);
        A::clear_scratch(&mut fixture);
        assert_eq!(A::spawn_for_despawn(&mut fixture, n, types, Layout::Dense), n as u64);
        assert!(
            A::validate_run(&mut fixture, TypeOp::Despawn).is_err(),
            "{} must reject live type-lane original ids",
            A::NAME
        );
        assert_eq!(A::despawn(&mut fixture, n), n as u64);
        assert!(
            A::validate_run(&mut fixture, TypeOp::Despawn).is_ok(),
            "{} must accept fully deleted type-lane ids",
            A::NAME
        );
    }

    #[test]
    fn type_despawn_postconditions_check_every_original_id() {
        check_type_despawn_validation::<type_nagara::B>();
        check_type_despawn_validation::<type_hecs::B>();
        check_type_despawn_validation::<type_bevy::B>();
        check_type_despawn_validation::<type_shipyard::B>();
        check_type_despawn_validation::<type_flecs::B>();
    }

    #[test]
    fn bevy_read_changed_reports_only_targeted_blocks_with_exact_ids() {
        use bevy_ecs::prelude::{Changed, Entity};

        for &(n, expected_count) in &[(1_000usize, 128usize), (10_000, 1_024), (100_000, 10_048)] {
            let spec = scoped_spec(K::ReadChanged, n);
            assert_eq!(
                spec.expected_count(),
                expected_count as u64,
                "read_changed contract N={n}"
            );

            let mut fixture = bevy_arm::B::setup(&spec);
            assert_eq!(
                bevy_arm::B::run(&mut fixture, &spec),
                expected_count as u64,
                "bevy read_changed N={n} run count"
            );

            let mut query = fixture.world.query_filtered::<
                (Entity, &bevy_arm::B0, &bevy_arm::B1),
                Changed<bevy_arm::B0>,
            >();
            let mut actual: Vec<Entity> = query
                .iter(&fixture.world)
                .map(|(entity, _, _)| entity)
                .collect();
            let mut expected: Vec<Entity> = (0..n)
                .filter(|&i| (i / 64) % 10 == 0)
                .map(|i| fixture.entities[i])
                .collect();
            assert_eq!(
                expected.len(),
                expected_count,
                "independent read_changed fixture expectation N={n}"
            );
            actual.sort_unstable();
            expected.sort_unstable();
            assert_eq!(actual, expected, "bevy read_changed N={n} changed ids");
        }
    }

    #[test]
    fn bevy_read_changed_reports_nothing_after_clearing_trackers() {
        let spec = scoped_spec(K::ReadChanged, 4_096);
        let mut fixture = bevy_arm::B::setup(&spec);
        fixture.world.clear_trackers();
        assert_eq!(
            bevy_arm::B::run(&mut fixture, &spec),
            0,
            "clear_trackers must hide the spawn writes"
        );
        assert_eq!(
            bevy_arm::B::run(&mut fixture, &spec),
            0,
            "a read must not manufacture changes"
        );
    }

    #[test]
    fn scoped_observer_stays_off_other_lanes_and_arms() {
        let read = scoped_spec(K::ReadComponents, 64);
        assert!(nagara_arm::B::observes(&read));
        assert!(bevy_arm::B::observes(&read));

        let wide = FixtureSpec {
            components: 4,
            ..read
        };
        let typed = FixtureSpec { types: 64, ..read };
        let block = FixtureSpec {
            kind: K::ReadComponentsBlock,
            ..read
        };
        for spec in [wide, typed, block] {
            assert!(!nagara_arm::B::observes(&spec), "{spec:?}");
            assert!(!bevy_arm::B::observes(&spec), "{spec:?}");
        }
        assert!(!hecs_arm::B::observes(&read));
        assert!(!shipyard_arm::B::observes(&read));
        assert!(!flecs_arm::B::observes(&read));
    }

    fn check_negative_guards<B: Backend>() {
        let n = 65;

        let read_spec = scoped_spec(K::ReadComponents, n);
        let mut read_fixture = B::setup(&read_spec);
        B::run(&mut read_fixture, &read_spec);
        let mut read_observed = B::observe(&mut read_fixture, &read_spec);
        assert!(validate_read(read_observed, n).is_ok(), "{}", B::NAME);
        read_observed.read_sum = Some(expected_read_sum(n) + 1.0);
        assert!(
            validate_read(read_observed, n).is_err(),
            "{} must reject a wrong timed reduction",
            B::NAME
        );

        let write_spec = scoped_spec(K::WriteComponents, n);
        let mut write_fixture = B::setup(&write_spec);
        B::run(&mut write_fixture, &write_spec);
        let good = B::observe(&mut write_fixture, &write_spec);
        assert!(validate_write(good, n).is_ok(), "{}", B::NAME);

        let mut wrong_count = good;
        wrong_count.count += 1;
        assert!(
            validate_write(wrong_count, n).is_err(),
            "{} must reject a wrong write count",
            B::NAME
        );

        // Count and double-write guards stay here; per-field corruption is
        // exercised against the actual fixture by
        // `check_actual_field_corruption`.

        // A second timed write on the same fixture accumulates values; if the
        // fresh-fixture rule were broken, the guard would see it.
        B::run(&mut write_fixture, &write_spec);
        assert!(
            validate_write(B::observe(&mut write_fixture, &write_spec), n).is_err(),
            "{} must reject accumulated write state",
            B::NAME
        );
    }

    fn check_actual_field_corruption<B: Backend>(
        overwrite: fn(&mut B::Fixture, usize, usize, usize, f32),
    ) {
        let n = 65;
        let fields = [
            (0, 0, "C0[0]"),
            (0, 1, "C0[1]"),
            (1, 0, "C1[0]"),
            (1, 1, "C1[1]"),
        ];
        for kind in [K::ReadComponents, K::WriteComponents] {
            for &(component, field, label) in &fields {
                // Fresh fixture per corruption, so each field is covered
                // independently against a valid timed result.
                let spec = scoped_spec(kind, n);
                let mut fixture = B::setup(&spec);
                B::run(&mut fixture, &spec);
                let good = B::observe(&mut fixture, &spec);
                let baseline = match kind {
                    K::ReadComponents => validate_read(good, n),
                    K::WriteComponents => validate_write(good, n),
                    _ => unreachable!("only scoped read/write kinds"),
                };
                baseline.unwrap_or_else(|error| {
                    panic!("{} {kind:?} {label} baseline: {error}", B::NAME)
                });

                overwrite(&mut fixture, 7, component, field, 123.5);
                let corrupted = B::observe(&mut fixture, &spec);
                assert_eq!(corrupted.count, good.count, "{} {label}", B::NAME);
                if kind == K::ReadComponents {
                    assert_eq!(
                        corrupted.read_sum, good.read_sum,
                        "{} {label} must keep the timed reduction",
                        B::NAME
                    );
                    assert!(
                        validate_read(corrupted, n).is_err(),
                        "{} {kind:?} must reject actual {label} corruption",
                        B::NAME
                    );
                } else {
                    assert!(
                        validate_write(corrupted, n).is_err(),
                        "{} {kind:?} must reject actual {label} corruption",
                        B::NAME
                    );
                }
            }
        }
    }

    fn check_digest_golden<B: Backend>(overwrite: fn(&mut B::Fixture, usize, usize, usize, f32)) {
        // Independently derived FNV-1a 64 over the little-endian f32 bits of
        // two explicit rows in observer order:
        //   row 0: C0 = [1.0, 2.0], C1 = [3.0, 4.0]
        //   row 1: C0 = [-0.0, 0.5], C1 = [0.25, -2.0]
        // The literal was computed outside this crate (Python struct.pack
        // '<f' + FNV-1a), not by calling mix_digest* here.
        const GOLDEN: u64 = 0x8cfe_433b_6c13_7eeb;

        let spec = scoped_spec(K::WriteComponents, 2);
        assert!(B::observes(&spec), "{}", B::NAME);
        let mut fixture = B::setup(&spec);
        overwrite(&mut fixture, 0, 0, 0, 1.0);
        overwrite(&mut fixture, 0, 0, 1, 2.0);
        overwrite(&mut fixture, 0, 1, 0, 3.0);
        overwrite(&mut fixture, 0, 1, 1, 4.0);
        overwrite(&mut fixture, 1, 0, 0, -0.0);
        overwrite(&mut fixture, 1, 0, 1, 0.5);
        overwrite(&mut fixture, 1, 1, 0, 0.25);
        overwrite(&mut fixture, 1, 1, 1, -2.0);

        let observed = B::observe(&mut fixture, &spec);
        assert_eq!(observed.count, 2, "{}", B::NAME);
        assert_eq!(observed.read_sum, None, "{}", B::NAME);
        assert_eq!(
            observed.payload_digest,
            Some(GOLDEN),
            "{} digest must cover field order and float bits",
            B::NAME
        );
    }

    #[test]
    fn scoped_observation_guards_reject_corrupted_results() {
        check_negative_guards::<nagara_arm::B>();
        check_negative_guards::<bevy_arm::B>();
        check_actual_field_corruption::<nagara_arm::B>(nagara_arm::overwrite_scope_field);
        check_actual_field_corruption::<bevy_arm::B>(bevy_arm::overwrite_scope_field);
    }

    #[test]
    fn observer_digest_matches_independent_golden_vector() {
        check_digest_golden::<nagara_arm::B>(nagara_arm::overwrite_scope_field);
        check_digest_golden::<bevy_arm::B>(bevy_arm::overwrite_scope_field);
    }

    #[test]
    fn flecs_c_allocations_are_observed_by_counting_allocator() {
        let before = crate::harness::alloc::alloc_snapshot();
        let spec = FixtureSpec {
            kind: WorkloadKind::ReadComponents,
            entities: 128,
            components: 2,
            types: 1,
            layout: Layout::Dense,
            density: 1.0,
            capacity: 128,
        };
        let fx = flecs_arm::B::setup(&spec);
        let after = crate::harness::alloc::alloc_snapshot();
        assert!(after.allocs > before.allocs, "flecs C mallocs must be counted");
        assert!(after.bytes > before.bytes, "flecs C bytes must be counted");
        drop(fx);
        let after_drop = crate::harness::alloc::alloc_snapshot();
        assert!(after_drop.deallocs > after.deallocs, "flecs C frees must be counted");
    }
}
