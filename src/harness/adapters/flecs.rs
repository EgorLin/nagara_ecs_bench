use super::common::*;

pub(in crate::harness::adapters) fn install_flecs_allocator() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        use std::alloc::{GlobalAlloc, Layout as AllocLayout, System};
        use std::ffi::{CStr, c_char, c_void};

        const HEADER: usize = 16;
        const ALIGN: usize = 16;

        #[inline]
        unsafe fn layout_for(req: usize) -> AllocLayout {
            unsafe { AllocLayout::from_size_align_unchecked(HEADER + req.max(1), ALIGN) }
        }

        unsafe extern "C-unwind" fn flecs_malloc(size: flecs_ecs::sys::ecs_size_t) -> *mut c_void {
            let req = size.max(0) as usize;
            let layout = unsafe { layout_for(req) };
            let base = unsafe { System.alloc(layout) };
            if base.is_null() {
                return std::ptr::null_mut();
            }
            unsafe {
                *(base as *mut usize) = req;
                crate::harness::alloc::record_alloc(req);
                base.add(HEADER) as *mut c_void
            }
        }

        unsafe extern "C-unwind" fn flecs_calloc(size: flecs_ecs::sys::ecs_size_t) -> *mut c_void {
            let req = size.max(0) as usize;
            let layout = unsafe { layout_for(req) };
            let base = unsafe { System.alloc_zeroed(layout) };
            if base.is_null() {
                return std::ptr::null_mut();
            }
            unsafe {
                *(base as *mut usize) = req;
                crate::harness::alloc::record_alloc(req);
                base.add(HEADER) as *mut c_void
            }
        }

        unsafe extern "C-unwind" fn flecs_free(ptr: *mut c_void) {
            if ptr.is_null() {
                return;
            }
            unsafe {
                let base = (ptr as *mut u8).sub(HEADER);
                let old = *(base as *const usize);
                System.dealloc(base, layout_for(old));
                crate::harness::alloc::record_dealloc(old);
            }
        }

        unsafe extern "C-unwind" fn flecs_realloc(
            ptr: *mut c_void,
            size: flecs_ecs::sys::ecs_size_t,
        ) -> *mut c_void {
            if ptr.is_null() {
                return unsafe { flecs_malloc(size) };
            }
            if size <= 0 {
                unsafe { flecs_free(ptr) };
                return std::ptr::null_mut();
            }
            let new_req = size as usize;
            unsafe {
                let base = (ptr as *mut u8).sub(HEADER);
                let old = *(base as *const usize);
                let new_base = System.realloc(base, layout_for(old), HEADER + new_req.max(1));
                if new_base.is_null() {
                    return std::ptr::null_mut();
                }
                *(new_base as *mut usize) = new_req;
                crate::harness::alloc::record_realloc(old, new_req);
                new_base.add(HEADER) as *mut c_void
            }
        }

        unsafe extern "C-unwind" fn flecs_strdup(s: *const c_char) -> *mut c_char {
            if s.is_null() {
                return std::ptr::null_mut();
            }
            unsafe {
                let bytes = CStr::from_ptr(s).to_bytes_with_nul();
                let dst = flecs_malloc(bytes.len() as flecs_ecs::sys::ecs_size_t) as *mut u8;
                if !dst.is_null() {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
                }
                dst as *mut c_char
            }
        }

        let _ = flecs_ecs::core::ecs_os_api::try_add_init_hook(Box::new(|api| {
            api.malloc_ = Some(flecs_malloc);
            api.calloc_ = Some(flecs_calloc);
            api.realloc_ = Some(flecs_realloc);
            api.free_ = Some(flecs_free);
            api.strdup_ = Some(flecs_strdup);
        }));
        flecs_ecs::core::ecs_os_api::ensure_initialized();
    });
}

pub(super) mod flecs_arm {
    use super::*;
    use flecs_ecs::prelude::*;

    #[derive(Component, Clone, Copy, Debug)]
    pub struct F0(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F1(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F2(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F3(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F4(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F5(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F6(pub [f32; 2]);
    #[derive(Component, Clone, Copy, Debug)]
    pub struct F7(pub [f32; 2]);

    pub(in crate::harness::adapters) type Read1 = Query<&'static F0>;
    pub(in crate::harness::adapters) type Read2 = Query<(&'static F0, &'static F1)>;
    pub(in crate::harness::adapters) type Read4 = Query<(&'static F0, &'static F1, &'static F2, &'static F3)>;
    pub(in crate::harness::adapters) type Read8 = Query<(
        &'static F0,
        &'static F1,
        &'static F2,
        &'static F3,
        &'static F4,
        &'static F5,
        &'static F6,
        &'static F7,
    )>;
    pub(in crate::harness::adapters) type Write2 = Query<(&'static mut F0, &'static F1)>;
    pub(in crate::harness::adapters) type Write4 = Query<(&'static mut F0, &'static F1, &'static F2, &'static F3)>;
    pub(in crate::harness::adapters) type Write8 = Query<(
        &'static mut F0,
        &'static F1,
        &'static F2,
        &'static F3,
        &'static F4,
        &'static F5,
        &'static F6,
        &'static F7,
    )>;

    pub(in crate::harness::adapters) enum Prepared {
        None,
        Read1(Read1),
        Read2(Read2),
        Read4(Read4),
        Read8(Read8),
        Write2(Write2),
        Write4(Write4),
        Write8(Write8),
        ReadFiltered(Read2),
        ReadOptional(Query<(&'static F0, Option<&'static F1>)>),
        DespawnFiltered(Query<&'static F2>),
        Unused(Read1),
        Multi(Box<MultiPrepared>),
        ParRead(std::sync::Arc<(std::sync::Mutex<f64>, std::sync::atomic::AtomicU64)>),
    }

    pub(in crate::harness::adapters) struct MultiPrepared {
        c0: Read1,
        c1: Query<&'static F1>,
        both: Read2,
    }

    /// Queries must be dropped before the world they borrow from, so the
    /// prepared query field is declared first.
    pub struct Fixture {
        prepared: Prepared,
        pub entities: Vec<Entity>,
        pub order: Vec<usize>,
        pub world: World,
    }

    pub struct B;

    pub(in crate::harness::adapters) fn cached<C: QueryTuple>(world: &World) -> Query<C> {
        world.query::<C>().set_cached().build()
    }

    pub(in crate::harness::adapters) fn prepare(world: &World, kind: WorkloadKind, components: usize) -> Prepared {
        match kind {
            K::ReadComponents | K::ParReadHeavy => match components {
                1 => Prepared::Read1(cached::<&'static F0>(world)),
                2 => Prepared::Read2(cached::<(&'static F0, &'static F1)>(world)),
                4 => Prepared::Read4(cached::<(
                    &'static F0,
                    &'static F1,
                    &'static F2,
                    &'static F3,
                )>(world)),
                8 => Prepared::Read8(cached::<(
                    &'static F0,
                    &'static F1,
                    &'static F2,
                    &'static F3,
                    &'static F4,
                    &'static F5,
                    &'static F6,
                    &'static F7,
                )>(world)),
                _ => Prepared::None,
            },
            K::ReadComponentsBlock => match components {
                1 => Prepared::Read1(cached::<&'static F0>(world)),
                2 => Prepared::Read2(cached::<(&'static F0, &'static F1)>(world)),
                _ => Prepared::None,
            },
            K::ReadFragmented | K::ReadFragmentedBlock => {
                Prepared::Read2(cached::<(&'static F0, &'static F1)>(world))
            }
            K::ReadFiltered => Prepared::ReadFiltered(
                world
                    .query::<(&'static F0, &'static F1)>()
                    .without(F2::id())
                    .set_cached()
                    .build(),
            ),
            K::WriteComponents => match components {
                2 => Prepared::Write2(cached::<(&'static mut F0, &'static F1)>(world)),
                4 => Prepared::Write4(cached::<(
                    &'static mut F0,
                    &'static F1,
                    &'static F2,
                    &'static F3,
                )>(world)),
                8 => Prepared::Write8(cached::<(
                    &'static mut F0,
                    &'static F1,
                    &'static F2,
                    &'static F3,
                    &'static F4,
                    &'static F5,
                    &'static F6,
                    &'static F7,
                )>(world)),
                _ => Prepared::None,
            },
            K::WriteComponentsBlock | K::IterDespawn10Pct | K::UpdateAndReap => {
                Prepared::Write2(cached::<(&'static mut F0, &'static F1)>(world))
            }
            K::ReadOptional => {
                Prepared::ReadOptional(cached::<(&'static F0, Option<&'static F1>)>(world))
            }
            K::DespawnFiltered50Pct => {
                Prepared::DespawnFiltered(cached::<&'static F2>(world))
            }
            K::UnusedQuery => Prepared::Unused(
                world
                    .query::<&'static F0>()
                    .with(F7::id())
                    .set_cached()
                    .build(),
            ),
            K::MultiQuery => Prepared::Multi(Box::new(MultiPrepared {
                c0: cached::<&'static F0>(world),
                c1: cached::<&'static F1>(world),
                both: cached::<(&'static F0, &'static F1)>(world),
            })),
            _ => Prepared::None,
        }
    }

    impl Backend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "flecs";

        fn setup(spec: &FixtureSpec) -> Fixture {
            install_flecs_allocator();
            let world = World::new();
            let mut entities = Vec::with_capacity(spec.entities);
            if spec.entities_only() {
                for _ in 0..spec.entities {
                    entities.push(world.entity().id());
                }
            } else if spec.builds_entities() {
                for i in 0..spec.entities {
                    let e = if matches!(spec.kind, K::ReadFiltered | K::DespawnFiltered50Pct) {
                        let ent = world.entity().set(F0(value(i, 0))).set(F1(value(i, 1)));
                        if filtered_has_decoy(i) {
                            ent.set(F2(value(i, 2))).id()
                        } else {
                            ent.id()
                        }
                    } else if spec.kind == K::ReadOptional {
                        let ent = world.entity().set(F0(value(i, 0)));
                        if optional_has_c1(i) {
                            ent.set(F1(value(i, 1))).id()
                        } else {
                            ent.id()
                        }
                    } else {
                        spawn_fixture(
                            &world,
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
            let prepared = if spec.kind.is_parallel() {
                world.set_threads(parallel_threads() as i32);
                match spec.kind {
                    K::ParWriteComponents => {
                        world
                            .system::<(&mut F0, &F1)>()
                            .par_each(|(a, b)| {
                                a.0[0] += b.0[0];
                            });
                        Prepared::None
                    }
                    K::ParWriteHeavy => {
                        world
                            .system::<(&mut F0, &F1)>()
                            .par_each(|(a, b)| {
                                heavy_step(&mut a.0, b.0);
                            });
                        Prepared::None
                    }
                    K::ParWriteHeavyBlock => {
                        world
                            .system::<(&mut F0, &F1)>()
                            .par_run(|mut it| {
                                while it.next() {
                                    let mut a = it.field_mut::<F0>(0);
                                    let b = it.field::<F1>(1);
                                    for (x, y) in a.as_mut_slice().iter_mut().zip(b.as_slice()) {
                                        heavy_step(&mut x.0, y.0);
                                    }
                                }
                            });
                        Prepared::None
                    }
                    K::ParReadHeavy => {
                        let out = std::sync::Arc::new((
                            std::sync::Mutex::new(0.0f64),
                            std::sync::atomic::AtomicU64::new(0),
                        ));
                        let out_sys = std::sync::Arc::clone(&out);
                        world
                            .system::<(&F0, &F1)>()
                            .par_run(move |mut it| {
                                let mut local_sum = 0.0f64;
                                let mut local_count = 0u64;
                                while it.next() {
                                    let a = it.field::<F0>(0);
                                    let b = it.field::<F1>(1);
                                    for (x, y) in a.as_slice().iter().zip(b.as_slice()) {
                                        local_sum += heavy_read(x.0, y.0);
                                    }
                                    local_count += a.len() as u64;
                                }
                                *out_sys.0.lock().unwrap() += local_sum;
                                out_sys
                                    .1
                                    .fetch_add(local_count, std::sync::atomic::Ordering::Relaxed);
                            });
                        Prepared::ParRead(out)
                    }
                    _ => Prepared::None,
                }
            } else {
                prepare(&world, spec.kind, spec.components)
            };
            Fixture {
                prepared,
                entities,
                order,
                world,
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
                K::ReadFragmented
                | K::ReadFiltered
                | K::ReadOptional
                | K::IterDespawn10Pct
                | K::UpdateAndReap => spec.components == 2,
                K::ReadComponentsBlock => matches!(spec.components, 1 | 2),
                K::ReadFragmentedBlock
                | K::WriteComponentsBlock
                | K::ParWriteComponents
                | K::ParWriteHeavy
                | K::ParWriteHeavyBlock
                | K::ParReadHeavy => spec.components == 2,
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
                        black_box(fx.world.entity());
                    }
                    n as u64
                }
                K::SpawnBundle => {
                    for i in 0..n {
                        black_box(spawn_dense(&fx.world, i, components));
                    }
                    n as u64
                }
                K::SpawnMixed => {
                    for i in 0..n {
                        let e = match i % 4 {
                            0 => fx.world.entity().set(F0(value(i, 0))).set(F1(value(i, 1))).id(),
                            1 => fx
                                .world
                                .entity()
                                .set(F0(value(i, 0)))
                                .set(F1(value(i, 1)))
                                .set(F2(value(i, 2)))
                                .id(),
                            2 => fx
                                .world
                                .entity()
                                .set(F0(value(i, 0)))
                                .set(F2(value(i, 2)))
                                .set(F3(value(i, 3)))
                                .id(),
                            _ => fx
                                .world
                                .entity()
                                .set(F0(value(i, 0)))
                                .set(F1(value(i, 1)))
                                .set(F2(value(i, 2)))
                                .set(F3(value(i, 3)))
                                .id(),
                        };
                        black_box(e);
                    }
                    n as u64
                }
                K::SpawnBatch => {
                    let f0: Vec<F0> = (0..n).map(|i| F0(value(i, 0))).collect();
                    let f1: Vec<F1> = if components >= 2 { (0..n).map(|i| F1(value(i, 1))).collect() } else { Vec::new() };
                    let f2: Vec<F2> = if components >= 4 { (0..n).map(|i| F2(value(i, 2))).collect() } else { Vec::new() };
                    let f3: Vec<F3> = if components >= 4 { (0..n).map(|i| F3(value(i, 3))).collect() } else { Vec::new() };
                    let f4: Vec<F4> = if components >= 8 { (0..n).map(|i| F4(value(i, 4))).collect() } else { Vec::new() };
                    let f5: Vec<F5> = if components >= 8 { (0..n).map(|i| F5(value(i, 5))).collect() } else { Vec::new() };
                    let f6: Vec<F6> = if components >= 8 { (0..n).map(|i| F6(value(i, 6))).collect() } else { Vec::new() };
                    let f7: Vec<F7> = if components >= 8 { (0..n).map(|i| F7(value(i, 7))).collect() } else { Vec::new() };
                    let ids = match components {
                        1 => fx.world.entity_bulk(n as u32).set(&f0).build(),
                        2 => fx.world.entity_bulk(n as u32).set(&f0).set(&f1).build(),
                        4 => fx.world.entity_bulk(n as u32).set(&f0).set(&f1).set(&f2).set(&f3).build(),
                        8 => fx.world.entity_bulk(n as u32).set(&f0).set(&f1).set(&f2).set(&f3).set(&f4).set(&f5).set(&f6).set(&f7).build(),
                        _ => unreachable!("flecs spawn_batch arity"),
                    };
                    black_box(ids);
                    n as u64
                }
                K::AddComponents => {
                    for (i, e) in fx.entities.iter().enumerate() {
                        for k in 0..components {
                            add_comp(&fx.world, *e, k, i);
                        }
                    }
                    (n * components) as u64
                }
                K::RemoveComponents => {
                    for e in &fx.entities {
                        for k in 0..components {
                            remove_comp(&fx.world, *e, k);
                        }
                    }
                    (n * components) as u64
                }
                K::AddRemoveC2 => {
                    for (i, e) in fx.entities.iter().enumerate() {
                        for k in 0..components {
                            add_comp(&fx.world, *e, k, i);
                        }
                        for k in 0..components {
                            remove_comp(&fx.world, *e, k);
                        }
                    }
                    (n * components * 2) as u64
                }
                K::ReadComponents => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    match (&fx.prepared, components) {
                        (Prepared::Read1(q), 1) => q.each(|a| {
                            sum += a.0[0] as f64;
                            count += 1;
                        }),
                        (Prepared::Read2(q), 2) => q.each(|(a, b)| {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        }),
                        (Prepared::Read4(q), 4) => q.each(|(a, b, c, d)| {
                            sum += (a.0[0] + b.0[0] + c.0[0] + d.0[0]) as f64;
                            count += 1;
                        }),
                        (Prepared::Read8(q), 8) => q.each(|(a, b, c, d, e, f, g, h)| {
                            sum += (a.0[0]
                                + b.0[0]
                                + c.0[0]
                                + d.0[0]
                                + e.0[0]
                                + f.0[0]
                                + g.0[0]
                                + h.0[0]) as f64;
                            count += 1;
                        }),
                        _ => {}
                    }
                    black_box(sum);
                    count
                }
                K::ReadComponentsBlock => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    match (&fx.prepared, components) {
                        (Prepared::Read1(q), 1) => q.run(|mut it| {
                            while it.next() {
                                let a = it.field::<F0>(0);
                                for v in a.as_slice() {
                                    sum += v.0[0] as f64;
                                }
                                count += a.len() as u64;
                            }
                        }),
                        (Prepared::Read2(q), 2) => q.run(|mut it| {
                            while it.next() {
                                let a = it.field::<F0>(0);
                                let b = it.field::<F1>(1);
                                for (x, y) in a.as_slice().iter().zip(b.as_slice()) {
                                    sum += (x.0[0] + y.0[0]) as f64;
                                }
                                count += a.len() as u64;
                            }
                        }),
                        _ => {}
                    }
                    black_box(sum);
                    count
                }
                K::ParWriteComponents | K::ParWriteHeavy | K::ParWriteHeavyBlock => {
                    fx.world.progress();
                    n as u64
                }
                K::ParReadHeavy => {
                    if let Prepared::ParRead(out) = &fx.prepared {
                        *out.0.lock().unwrap() = 0.0;
                        out.1.store(0, std::sync::atomic::Ordering::Relaxed);
                        fx.world.progress();
                        let sum = *out.0.lock().unwrap();
                        let count = out.1.load(std::sync::atomic::Ordering::Relaxed);
                        black_box(sum);
                        count
                    } else {
                        0
                    }
                }
                K::ReadFragmented | K::ReadFragmentedBlock => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::Read2(q) = &fx.prepared {
                        if spec.kind == K::ReadFragmentedBlock {
                            q.run(|mut it| {
                                while it.next() {
                                    let a = it.field::<F0>(0);
                                    let b = it.field::<F1>(1);
                                    for (x, y) in a.as_slice().iter().zip(b.as_slice()) {
                                        sum += (x.0[0] + y.0[0]) as f64;
                                    }
                                    count += a.len() as u64;
                                }
                            });
                        } else {
                            q.each(|(a, b)| {
                                sum += (a.0[0] + b.0[0]) as f64;
                                count += 1;
                            });
                        }
                    }
                    black_box(sum);
                    count
                }
                K::ReadFiltered => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::ReadFiltered(q) = &fx.prepared {
                        q.each(|(a, b)| {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        });
                    }
                    black_box(sum);
                    count
                }
                K::ReadOptional => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::ReadOptional(q) = &fx.prepared {
                        q.each(|(a, b)| {
                            sum += a.0[0] as f64 + b.map_or(0.0, |b| b.0[0] as f64);
                            count += 1;
                        });
                    }
                    black_box(sum);
                    count
                }
                K::WriteComponents => {
                    let mut count = 0u64;
                    match (&fx.prepared, components) {
                        (Prepared::Write2(q), 2) => q.each(|(a, b)| {
                            a.0[0] += b.0[0];
                            count += 1;
                        }),
                        (Prepared::Write4(q), 4) => q.each(|(a, b, c, d)| {
                            a.0[0] += b.0[0] + c.0[0] + d.0[0];
                            count += 1;
                        }),
                        (Prepared::Write8(q), 8) => {
                            q.each(|(a, b, c, d, e, f, g, h)| {
                                a.0[0] += b.0[0]
                                    + c.0[0]
                                    + d.0[0]
                                    + e.0[0]
                                    + f.0[0]
                                    + g.0[0]
                                    + h.0[0];
                                count += 1;
                            })
                        }
                        _ => {}
                    }
                    count
                }
                K::WriteComponentsBlock => {
                    let mut count = 0u64;
                    if let Prepared::Write2(q) = &fx.prepared {
                        q.run(|mut it| {
                            while it.next() {
                                let mut a = it.field_mut::<F0>(0);
                                let b = it.field::<F1>(1);
                                for (x, y) in a.as_mut_slice().iter_mut().zip(b.as_slice()) {
                                    x.0[0] += y.0[0];
                                }
                                count += a.len() as u64;
                            }
                        });
                    }
                    count
                }
                K::UnusedQuery => {
                    let mut count = 0u64;
                    if let Prepared::Unused(q) = &fx.prepared {
                        q.each(|_| count += 1);
                    }
                    black_box(count);
                    count
                }
                K::MultiQuery => {
                    let mut sum = 0.0f64;
                    let mut count = 0u64;
                    if let Prepared::Multi(m) = &fx.prepared {
                        m.c0.each(|a| {
                            sum += a.0[0] as f64;
                            count += 1;
                        });
                        m.c1.each(|b| {
                            sum += b.0[0] as f64;
                            count += 1;
                        });
                        m.both.each(|(a, b)| {
                            sum += (a.0[0] + b.0[0]) as f64;
                            count += 1;
                        });
                    }
                    black_box(sum);
                    count
                }
                K::RandomEntityGet => {
                    let mut sum = 0.0f64;
                    let mut hits = 0u64;
                    for i in &fx.order {
                        let e = fx.entities[*i];
                        if let Some(v) = fx.world.entity_from_id(e).try_get::<&F0>(|p| p.0[0]) {
                            sum += v as f64;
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
                        fx.world.entity_from_id(e).get::<&mut F0>(|p| {
                            p.0[0] += 1.0;
                            hits += 1;
                        });
                    }
                    hits
                }
                K::DespawnAllEntities => {
                    for i in 0..fx.entities.len() {
                        let e = fx.entities[i];
                        fx.world.entity_from_id(e).destruct();
                    }
                    n as u64
                }
                K::DespawnFiltered50Pct => {
                    let mut despawned = 0u64;
                    if let Prepared::DespawnFiltered(q) = &fx.prepared {
                        fx.world.defer(|| {
                            q.each_entity(|e, _| {
                                e.destruct();
                                despawned += 1;
                            });
                        });
                    }
                    despawned
                }
                K::IterDespawn10Pct | K::UpdateAndReap => {
                    let mut count = 0u64;
                    if let Prepared::Write2(q) = &fx.prepared {
                        fx.world.defer(|| {
                            q.each_entity(|e, (a, b)| {
                                if iter_despawn_hit(a.0[0] as usize) {
                                    e.destruct();
                                } else {
                                    a.0[0] += b.0[0];
                                }
                                count += 1;
                            });
                        });
                    }
                    count
                }
                _ => unreachable!("unsupported flecs workload"),
            }
        }

        fn validate_run(fx: &mut Fixture, spec: &FixtureSpec) -> Result<(), String> {
            match spec.kind {
                K::SpawnBundle | K::SpawnBatch => validate_creation_sample(fx, spec),
                K::ParWriteComponents => {
                    let entities = &fx.entities;
                    let world = &fx.world;
                    check_par_write_values(spec.entities, |i| {
                        let entity = world.entity_from_id(entities[i]);
                        Some((
                            entity.try_get::<&F0>(|c| c.0)?,
                            entity.try_get::<&F1>(|c| c.0)?,
                        ))
                    })
                }
                K::DespawnAllEntities => {
                    check_despawned(&fx.entities, |entity| fx.world.is_alive(entity))
                }
                K::DespawnFiltered50Pct => check_partial_despawn(
                    "despawn_filtered_50pct",
                    &fx.entities,
                    filtered_has_decoy,
                    |entity| fx.world.is_alive(entity),
                ),
                K::IterDespawn10Pct => check_partial_despawn(
                    "iter_despawn_10pct",
                    &fx.entities,
                    iter_despawn_hit,
                    |entity| fx.world.is_alive(entity),
                ),
                K::UpdateAndReap => check_update_and_reap(
                    &fx.entities,
                    |entity| fx.world.is_alive(entity),
                    |id| {
                        let entity = fx.world.entity_from_id(id);
                        Some((
                            entity.try_get::<&F0>(|c| c.0)?,
                            entity.try_get::<&F1>(|c| c.0)?,
                        ))
                    },
                ),
                _ => Ok(()),
            }
        }
    }

    pub(in crate::harness::adapters) fn spawn_fixture(
        world: &World,
        i: usize,
        components: usize,
        layout: Layout,
        density: f32,
    ) -> Entity {
        if layout == Layout::Dense {
            return spawn_dense(world, i, components);
        }
        let mut e = if present(layout, i, 0, density) {
            world.entity().set(F0(value(i, 0)))
        } else {
            world.entity()
        };
        for k in 1..components {
            if present(layout, i, k, density) {
                e = set_comp(e, k, i);
            }
        }
        e.id()
    }

    pub(in crate::harness::adapters) fn spawn_dense(world: &World, i: usize, components: usize) -> Entity {
        let e = world.entity();
        let e = match components {
            0 => e,
            1 => e.set(F0(value(i, 0))),
            2 => e.set(F0(value(i, 0))).set(F1(value(i, 1))),
            3 => e
                .set(F0(value(i, 0)))
                .set(F1(value(i, 1)))
                .set(F2(value(i, 2))),
            4 => e
                .set(F0(value(i, 0)))
                .set(F1(value(i, 1)))
                .set(F2(value(i, 2)))
                .set(F3(value(i, 3))),
            5 => e
                .set(F0(value(i, 0)))
                .set(F1(value(i, 1)))
                .set(F2(value(i, 2)))
                .set(F3(value(i, 3)))
                .set(F4(value(i, 4))),
            6 => e
                .set(F0(value(i, 0)))
                .set(F1(value(i, 1)))
                .set(F2(value(i, 2)))
                .set(F3(value(i, 3)))
                .set(F4(value(i, 4)))
                .set(F5(value(i, 5))),
            7 => e
                .set(F0(value(i, 0)))
                .set(F1(value(i, 1)))
                .set(F2(value(i, 2)))
                .set(F3(value(i, 3)))
                .set(F4(value(i, 4)))
                .set(F5(value(i, 5)))
                .set(F6(value(i, 6))),
            8 => e
                .set(F0(value(i, 0)))
                .set(F1(value(i, 1)))
                .set(F2(value(i, 2)))
                .set(F3(value(i, 3)))
                .set(F4(value(i, 4)))
                .set(F5(value(i, 5)))
                .set(F6(value(i, 6)))
                .set(F7(value(i, 7))),
            _ => unreachable!("dense bundle arity"),
        };
        e.id()
    }

    pub(in crate::harness::adapters) fn set_comp<'a>(e: EntityView<'a>, k: usize, i: usize) -> EntityView<'a> {
        match k {
            0 => e.set(F0(value(i, 0))),
            1 => e.set(F1(value(i, 1))),
            2 => e.set(F2(value(i, 2))),
            3 => e.set(F3(value(i, 3))),
            4 => e.set(F4(value(i, 4))),
            5 => e.set(F5(value(i, 5))),
            6 => e.set(F6(value(i, 6))),
            7 => e.set(F7(value(i, 7))),
            _ => unreachable!("component index"),
        }
    }

    pub(in crate::harness::adapters) fn validate_creation_sample(
        fx: &mut Fixture,
        spec: &FixtureSpec,
    ) -> Result<(), String> {
        let sample = spec.entities.min(8);
        let entities: Vec<Entity> = match (spec.kind, spec.components) {
            (K::SpawnBatch, 1) => {
                let f0: Vec<F0> = (0..sample).map(|i| F0(value(i, 0))).collect();
                fx.world.entity_bulk(sample as u32).set(&f0).build()
            }
            (K::SpawnBatch, 2) => {
                let f0: Vec<F0> = (0..sample).map(|i| F0(value(i, 0))).collect();
                let f1: Vec<F1> = (0..sample).map(|i| F1(value(i, 1))).collect();
                fx.world.entity_bulk(sample as u32).set(&f0).set(&f1).build()
            }
            (K::SpawnBatch, 4) => {
                let f0: Vec<F0> = (0..sample).map(|i| F0(value(i, 0))).collect();
                let f1: Vec<F1> = (0..sample).map(|i| F1(value(i, 1))).collect();
                let f2: Vec<F2> = (0..sample).map(|i| F2(value(i, 2))).collect();
                let f3: Vec<F3> = (0..sample).map(|i| F3(value(i, 3))).collect();
                fx.world
                    .entity_bulk(sample as u32)
                    .set(&f0)
                    .set(&f1)
                    .set(&f2)
                    .set(&f3)
                    .build()
            }
            (K::SpawnBatch, 8) => {
                let f0: Vec<F0> = (0..sample).map(|i| F0(value(i, 0))).collect();
                let f1: Vec<F1> = (0..sample).map(|i| F1(value(i, 1))).collect();
                let f2: Vec<F2> = (0..sample).map(|i| F2(value(i, 2))).collect();
                let f3: Vec<F3> = (0..sample).map(|i| F3(value(i, 3))).collect();
                let f4: Vec<F4> = (0..sample).map(|i| F4(value(i, 4))).collect();
                let f5: Vec<F5> = (0..sample).map(|i| F5(value(i, 5))).collect();
                let f6: Vec<F6> = (0..sample).map(|i| F6(value(i, 6))).collect();
                let f7: Vec<F7> = (0..sample).map(|i| F7(value(i, 7))).collect();
                fx.world
                    .entity_bulk(sample as u32)
                    .set(&f0)
                    .set(&f1)
                    .set(&f2)
                    .set(&f3)
                    .set(&f4)
                    .set(&f5)
                    .set(&f6)
                    .set(&f7)
                    .build()
            }
            _ => (0..sample)
                .map(|i| spawn_dense(&fx.world, i, spec.components))
                .collect(),
        };
        for (i, &e) in entities.iter().enumerate() {
            let entity = fx.world.entity_from_id(e);
            if spec.components >= 1 {
                expect_creation_component(
                    i,
                    "F0",
                    entity.try_get::<&F0>(|c| c.0),
                    value(i, 0),
                )?;
            }
            if spec.components >= 2 {
                expect_creation_component(
                    i,
                    "F1",
                    entity.try_get::<&F1>(|c| c.0),
                    value(i, 1),
                )?;
            }
            if spec.components >= 4 {
                expect_creation_component(
                    i,
                    "F2",
                    entity.try_get::<&F2>(|c| c.0),
                    value(i, 2),
                )?;
                expect_creation_component(
                    i,
                    "F3",
                    entity.try_get::<&F3>(|c| c.0),
                    value(i, 3),
                )?;
            }
        }
        Ok(())
    }

    pub(in crate::harness::adapters) fn add_comp(world: &World, e: Entity, k: usize, i: usize) {
        let _ = set_comp(world.entity_from_id(e), k, i);
    }

    pub(in crate::harness::adapters) fn remove_comp(world: &World, e: Entity, k: usize) {
        match k {
            0 => { world.entity_from_id(e).remove(F0::id()); }
            1 => { world.entity_from_id(e).remove(F1::id()); }
            2 => { world.entity_from_id(e).remove(F2::id()); }
            3 => { world.entity_from_id(e).remove(F3::id()); }
            4 => { world.entity_from_id(e).remove(F4::id()); }
            5 => { world.entity_from_id(e).remove(F5::id()); }
            6 => { world.entity_from_id(e).remove(F6::id()); }
            7 => { world.entity_from_id(e).remove(F7::id()); }
            _ => unreachable!("component index"),
        }
    }
}

pub(super) mod type_flecs {
    use super::*;
    use flecs_ecs::prelude::*;

    fn generated_value(
        world: &World,
        entity: flecs_ecs::prelude::Entity,
        k: usize,
    ) -> Option<u64> {
        let entity = world.entity_from_id(entity);
        match k {
            2 => entity.try_get::<&Ty2>(|c| c.0),
            3 => entity.try_get::<&Ty3>(|c| c.0),
            4 => entity.try_get::<&Ty4>(|c| c.0),
            5 => entity.try_get::<&Ty5>(|c| c.0),
            6 => entity.try_get::<&Ty6>(|c| c.0),
            7 => entity.try_get::<&Ty7>(|c| c.0),
            8 => entity.try_get::<&Ty8>(|c| c.0),
            9 => entity.try_get::<&Ty9>(|c| c.0),
            _ => None,
        }
    }

    pub struct Fixture {
        read: Query<(&'static Ty0, &'static Ty1)>,
        write: Query<(&'static mut Ty0, &'static Ty1)>,
        scratch: Vec<flecs_ecs::prelude::Entity>,
        entities: Vec<flecs_ecs::prelude::Entity>,
        types: usize,
        par_read: Option<std::sync::Arc<(std::sync::Mutex<f64>, std::sync::atomic::AtomicU64)>>,
        pub world: World,
    }

    pub struct B;

    impl TypeBackend for B {
        type Fixture = Fixture;
        const NAME: &'static str = "flecs";
        const ALLOCS_OBSERVABLE: bool = true;

        fn empty(_n: usize, types: usize, op: TypeOp) -> Fixture {
            super::install_flecs_allocator();
            let world = World::new();
            let read = world
                .query::<(&'static Ty0, &'static Ty1)>()
                .set_cached()
                .build();
            let write = world
                .query::<(&'static mut Ty0, &'static Ty1)>()
                .set_cached()
                .build();
            let par_read = match op {
                TypeOp::ParWriteHeavy => {
                    world.set_threads(parallel_threads() as i32);
                    world
                        .system::<(&mut Ty0, &Ty1)>()
                        .par_each(|(a, b)| {
                            heavy_step_u64(&mut a.0, b.0);
                        });
                    None
                }
                TypeOp::ParReadHeavy => {
                    world.set_threads(parallel_threads() as i32);
                    let out = std::sync::Arc::new((
                        std::sync::Mutex::new(0.0f64),
                        std::sync::atomic::AtomicU64::new(0),
                    ));
                    let out_sys = std::sync::Arc::clone(&out);
                    world
                        .system::<(&Ty0, &Ty1)>()
                        .par_run(move |mut it| {
                            let mut local_sum = 0.0f64;
                            let mut local_count = 0u64;
                            while it.next() {
                                let a = it.field::<Ty0>(0);
                                let b = it.field::<Ty1>(1);
                                for (x, y) in a.as_slice().iter().zip(b.as_slice()) {
                                    local_sum += heavy_read_u64(x.0, y.0);
                                }
                                local_count += a.len() as u64;
                            }
                            *out_sys.0.lock().unwrap() += local_sum;
                            out_sys
                                .1
                                .fetch_add(local_count, std::sync::atomic::Ordering::Relaxed);
                        });
                    Some(out)
                }
                _ => None,
            };
            Fixture {
                read,
                write,
                scratch: Vec::new(),
                entities: Vec::new(),
                types,
                par_read,
                world,
            }
        }

        fn register(fx: &mut Fixture, types: usize) -> u64 {
            for set in FLECS_SET.iter().take(types) {
                let e = fx.world.entity().id();
                fx.scratch.push(e);
                set(&fx.world, e);
            }
            types as u64
        }

        fn clear_scratch(fx: &mut Fixture) {
            for e in fx.scratch.drain(..) {
                fx.world.entity_from_id(e).destruct();
            }
        }

        fn spawn(fx: &mut Fixture, n: usize, types: usize) -> u64 {
            for i in 0..n {
                let e = fx.world.entity().set(Ty0(1)).set(Ty1(2)).id();
                FLECS_SET[varying_type(i, types)](&fx.world, e);
            }
            n as u64
        }

        fn spawn_for_despawn(fx: &mut Fixture, n: usize, types: usize, layout: Layout) -> u64 {
            spawn_despawn_fixture(&mut fx.entities, n, types, layout, |ty| {
                let e = fx.world.entity().set(Ty0(1)).set(Ty1(2)).id();
                FLECS_SET[ty](&fx.world, e);
                e
            })
        }

        fn despawn(fx: &mut Fixture, n: usize) -> u64 {
            for &e in &fx.entities {
                fx.world.entity_from_id(e).destruct();
            }
            n as u64
        }

        fn read(fx: &mut Fixture, _n: usize) -> u64 {
            let mut sum = 0u64;
            let mut count = 0u64;
            fx.read.each(|(a, b)| {
                sum = sum.wrapping_add(a.0 ^ b.0);
                count += 1;
            });
            black_box(sum);
            count
        }

        fn read_block(fx: &mut Fixture, _n: usize) -> u64 {
            let mut sum = 0u64;
            let mut count = 0u64;
            fx.read.run(|mut it| {
                while it.next() {
                    let a = it.field::<Ty0>(0);
                    let b = it.field::<Ty1>(1);
                    for (x, y) in a.as_slice().iter().zip(b.as_slice()) {
                        sum = sum.wrapping_add(x.0 ^ y.0);
                    }
                    count += a.len() as u64;
                }
            });
            black_box(sum);
            count
        }

        fn write(fx: &mut Fixture, _n: usize) -> u64 {
            let mut count = 0u64;
            fx.write.each(|(a, b)| {
                a.0 = a.0.wrapping_add(b.0);
                count += 1;
            });
            count
        }

        fn write_block(fx: &mut Fixture, _n: usize) -> u64 {
            let mut count = 0u64;
            fx.write.run(|mut it| {
                while it.next() {
                    let mut a = it.field_mut::<Ty0>(0);
                    let b = it.field::<Ty1>(1);
                    for (x, y) in a.as_mut_slice().iter_mut().zip(b.as_slice()) {
                        x.0 = x.0.wrapping_add(y.0);
                    }
                    count += a.len() as u64;
                }
            });
            count
        }

        fn par_write_heavy(fx: &mut Fixture, n: usize) -> u64 {
            fx.world.progress();
            n as u64
        }

        fn par_read_heavy(fx: &mut Fixture, _n: usize) -> u64 {
            let out = fx.par_read.as_ref().expect("par_read initialized");
            *out.0.lock().unwrap() = 0.0;
            out.1.store(0, std::sync::atomic::Ordering::Relaxed);
            fx.world.progress();
            let sum = *out.0.lock().unwrap();
            let count = out.1.load(std::sync::atomic::Ordering::Relaxed);
            black_box(sum);
            count
        }

        fn validate_run(fx: &mut Fixture, op: TypeOp) -> Result<(), String> {
            match op {
                TypeOp::Despawn => {
                    check_despawned(&fx.entities, |entity| fx.world.is_alive(entity))?;
                }
                TypeOp::Spawn => {
                    let sample = fx.entities.len().min(8);
                    for (i, &entity) in fx.entities.iter().take(sample).enumerate() {
                        let view = fx.world.entity_from_id(entity);
                        expect_type_payload(i, "Ty0", view.try_get::<&Ty0>(|c| c.0), 1)?;
                        expect_type_payload(i, "Ty1", view.try_get::<&Ty1>(|c| c.0), 2)?;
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

