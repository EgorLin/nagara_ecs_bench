//! Shared component definitions, traits, and verification helpers for adapters.

pub(super) use super::generated::{
    BEVY_INSERT, FLECS_SET, HECS_INSERT, NAGARA_CREATE, SHIPYARD_ADD,
    Ty0, Ty1, Ty2, Ty3, Ty4, Ty5, Ty6, Ty7, Ty8, Ty9, nagara_declare_types,
};
pub(super) use crate::harness::chunk_aligned_capacity;
pub(super) use crate::harness::report::{
    Observation, black_box,
};
pub(super) use crate::harness::workloads::{
    Layout, WorkloadKind, WorkloadKind as K, present, shuffled, value,
};

// ---------------------------------------------------------------- standard

/// One arm's fixture state for the standard workload set.
pub trait Backend {
    type Fixture;

    const NAME: &'static str;

    fn setup(spec: &FixtureSpec) -> Self::Fixture;
    fn supports(spec: &FixtureSpec) -> bool;
    fn run(fx: &mut Self::Fixture, spec: &FixtureSpec) -> u64;

    /// Whether this arm selects the untimed observer for `spec`.
    ///
    /// The default is `false`, so arms and lanes outside the scoped read/write
    /// validation keep the previous measurement path.
    fn observes(_spec: &FixtureSpec) -> bool {
        false
    }

    /// Untimed observation of the data the timed run produced or mutated.
    ///
    /// Called after the timer and the timed allocation snapshot, before the
    /// fixture is dropped. The default observes nothing.
    fn observe(_fx: &mut Self::Fixture, _spec: &FixtureSpec) -> Observation {
        Observation::default()
    }

    /// Untimed postcondition over the fixture state left by the timed run.
    ///
    /// The validation pass calls this after the independent expected-count
    /// check, so a lane can prove the operation touched or removed the actual
    /// rows instead of only returning the advertised count. The default has no
    /// extra checks.
    fn validate_run(_fx: &mut Self::Fixture, _spec: &FixtureSpec) -> Result<(), String> {
        Ok(())
    }
}

/// Physical spec passed to a backend. `components` is the query/build arity;
/// `types` is 1 for the normal lane and N for the generated type lane.
#[derive(Clone, Copy, Debug)]
pub struct FixtureSpec {
    pub kind: WorkloadKind,
    pub entities: usize,
    pub components: usize,
    pub types: usize,
    pub layout: Layout,
    pub density: f32,
    pub capacity: usize,
}

impl FixtureSpec {
    pub fn entities_only(&self) -> bool {
        matches!(
            self.kind,
            K::AddComponents | K::AddRemoveC2
        )
    }

    pub fn builds_entities(&self) -> bool {
        !matches!(
            self.kind,
            K::SpawnEmpty
                | K::SpawnBundle
                | K::SpawnBatch
                | K::SpawnMixed
                | K::AddComponents
                | K::AddRemoveC2
        )
    }

    pub fn world_components(&self) -> usize {
        match self.kind {
            K::UnusedQuery => 1,
            K::MultiQuery
            | K::RandomEntityGet
            | K::RandomEntityWrite
            | K::DespawnAllEntities
            | K::ReadChanged
            | K::ReadOptional
            | K::IterDespawn10Pct
            | K::UpdateAndReap => 2,
            K::ReadFiltered | K::DespawnFiltered50Pct => 3,
            K::SpawnMixed => 4,
            _ => self.components,
        }
    }

    pub fn shuffle(&self) -> bool {
        matches!(self.kind, K::RandomEntityGet | K::RandomEntityWrite)
    }

    /// Rows the timed arm must visit for this spec.
    ///
    /// The count is computed from the shared generators, never from the arm's
    /// own query, so the untimed check can catch an arm that silently does
    /// less work than the workload promises.
    pub fn expected_count(&self) -> u64 {
        let n = self.entities as u64;
        match self.kind {
            K::SpawnEmpty
            | K::SpawnBundle
            | K::SpawnBatch
            | K::SpawnMixed
            | K::DespawnAllEntities
            | K::ReadComponents
            | K::ReadComponentsBlock
            | K::ReadOptional
            | K::WriteComponents
            | K::WriteComponentsBlock
            | K::IterDespawn10Pct
            | K::UpdateAndReap
            | K::ParWriteComponents
            | K::ParWriteHeavy
            | K::ParWriteHeavyBlock
            | K::ParReadHeavy
            | K::RandomEntityGet
            | K::RandomEntityWrite => n,
            K::AddComponents | K::RemoveComponents => n * self.components as u64,
            K::AddRemoveC2 => n * self.components as u64 * 2,
            K::MultiQuery => n * 3,
            K::UnusedQuery => 0,
            K::DespawnFiltered50Pct => (0..self.entities)
                .filter(|&i| filtered_has_decoy(i))
                .count() as u64,
            K::ReadFiltered => (0..self.entities).filter(|&i| i % 2 != 0).count() as u64,
            K::ReadChanged => (0..self.entities)
                .filter(|&i| (i / 64) % 10 == 0)
                .count() as u64,
            K::ReadFragmented | K::ReadFragmentedBlock => (0..self.entities)
                .filter(|&i| {
                    present(self.layout, i, 0, self.density)
                        && present(self.layout, i, 1, self.density)
                })
                .count() as u64,
        }
    }

    pub fn type_lane(&self) -> bool {
        self.types > 1
    }
}

/// Operations supported by the type lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeOp {
    Spawn,
    Despawn,
    Read,
    ReadBlock,
    Write,
    WriteBlock,
    ParWriteHeavy,
    ParReadHeavy,
}

// ------------------------------------------------------------------ shared

macro_rules! define_components {
    ($($name:ident),* $(,)?) => {
        $(
            #[derive(Clone, Copy, Debug, shipyard::Component)]
            pub struct $name(pub [f32; 2]);
        )*
    };
}

define_components!(C0, C1, C2, C3, C4, C5, C6, C7);

impl nagara_ecs::Component for C0 {}
impl nagara_ecs::Component for C1 {}
impl nagara_ecs::Component for C2 {}
impl nagara_ecs::Component for C3 {}
impl nagara_ecs::Component for C4 {}
impl nagara_ecs::Component for C5 {}
impl nagara_ecs::Component for C6 {}
impl nagara_ecs::Component for C7 {}

pub(super) fn capacity_for(n: usize) -> usize {
    chunk_aligned_capacity(n.max(1))
}

pub(super) fn parallel_threads() -> usize {
    static PARALLEL_THREADS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *PARALLEL_THREADS.get_or_init(|| {
        std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(8)
    })
}

#[inline(always)]
pub(super) fn heavy_step(a: &mut [f32; 2], b: [f32; 2]) {
    let mut x = a[0] + b[0];
    let mut y = a[1] + b[1];
    for _ in 0..8 {
        let s = x.sin();
        let c = y.cos();
        x = x * 0.999_9 + s * 0.001 + c * 0.000_5;
        y = y * 0.999_9 + c * 0.001 - s * 0.000_5;
    }
    a[0] = x;
    a[1] = y;
}

#[inline(always)]
pub(super) fn heavy_read(a: [f32; 2], b: [f32; 2]) -> f64 {
    let mut x = a[0] + b[0];
    let mut y = a[1] + b[1];
    for _ in 0..8 {
        let s = x.sin();
        let c = y.cos();
        x = x * 0.999_9 + s * 0.001 + c * 0.000_5;
        y = y * 0.999_9 + c * 0.001 - s * 0.000_5;
    }
    (x + y) as f64
}

#[inline(always)]
pub(super) fn heavy_step_u64(a: &mut u64, b: u64) {
    let mut x = ((*a & 0xFFFF) as f32) + ((b & 0xFFFF) as f32);
    let mut y = ((*a >> 16) as f32) + ((b >> 16) as f32);
    for _ in 0..8 {
        let s = x.sin();
        let c = y.cos();
        x = x * 0.999_9 + s * 0.001 + c * 0.000_5;
        y = y * 0.999_9 + c * 0.001 - s * 0.000_5;
    }
    *a = (x as u64).wrapping_add(y as u64);
}

#[inline(always)]
pub(super) fn heavy_read_u64(a: u64, b: u64) -> f64 {
    let mut x = ((a & 0xFFFF) as f32) + ((b & 0xFFFF) as f32);
    let mut y = ((a >> 16) as f32) + ((b >> 16) as f32);
    for _ in 0..8 {
        let s = x.sin();
        let c = y.cos();
        x = x * 0.999_9 + s * 0.001 + c * 0.000_5;
        y = y * 0.999_9 + c * 0.001 - s * 0.000_5;
    }
    (x + y) as f64
}

#[inline(always)]
pub(super) fn filtered_has_decoy(i: usize) -> bool {
    i.is_multiple_of(2)
}

#[inline(always)]
pub(super) fn optional_has_c1(i: usize) -> bool {
    i.is_multiple_of(2)
}

#[inline(always)]
pub(super) fn iter_despawn_hit(i: usize) -> bool {
    i.is_multiple_of(10)
}

#[inline(always)]
pub(super) fn changed_block_hit(i: usize) -> bool {
    (i / 64).is_multiple_of(10)
}

/// Expected `(C0, C1)` row after the C=2 parallel write `a.0[0] += b.0[0]`.
pub(super) fn par_write_expected(i: usize) -> ([f32; 2], [f32; 2]) {
    let a = value(i, 0);
    let b = value(i, 1);
    ([a[0] + b[0], a[1]], b)
}

/// Independent untimed check of every original fixture id after the parallel
/// write. `lookup` returns the row the arm actually left in its world.
pub(super) fn check_par_write_values(
    n: usize,
    mut lookup: impl FnMut(usize) -> Option<([f32; 2], [f32; 2])>,
) -> Result<(), String> {
    for i in 0..n {
        let expected = par_write_expected(i);
        match lookup(i) {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                return Err(format!(
                    "par_write_components entity {i} left {actual:?}, expected {expected:?}"
                ));
            }
            None => return Err(format!("par_write_components entity {i} is missing")),
        }
    }
    Ok(())
}

pub(super) fn check_despawned<E: Copy>(
    entities: &[E],
    mut is_alive: impl FnMut(E) -> bool,
) -> Result<(), String> {
    for (i, &entity) in entities.iter().enumerate() {
        if is_alive(entity) {
            return Err(format!("despawn_all_entities left original entity {i} alive"));
        }
    }
    Ok(())
}

pub(super) fn check_partial_despawn<E: Copy>(
    workload: &str,
    entities: &[E],
    mut should_despawn: impl FnMut(usize) -> bool,
    mut is_alive: impl FnMut(E) -> bool,
) -> Result<(), String> {
    for (i, &entity) in entities.iter().enumerate() {
        let expected_dead = should_despawn(i);
        let alive = is_alive(entity);
        if expected_dead && alive {
            return Err(format!("{workload} left entity {i} alive"));
        }
        if !expected_dead && !alive {
            return Err(format!("{workload} despawned surviving entity {i}"));
        }
    }
    Ok(())
}

/// Check the fate of every original ID and both fields of both survivor components.
pub(super) fn check_update_and_reap<E: Copy>(
    entities: &[E],
    mut is_alive: impl FnMut(E) -> bool,
    mut lookup: impl FnMut(E) -> Option<([f32; 2], [f32; 2])>,
) -> Result<(), String> {
    for (i, &entity) in entities.iter().enumerate() {
        let alive = is_alive(entity);
        if iter_despawn_hit(value(i, 0)[0] as usize) {
            if alive {
                return Err(format!("update_and_reap left entity {i} alive"));
            }
        } else {
            if !alive {
                return Err(format!("update_and_reap despawned surviving entity {i}"));
            }
            let expected = par_write_expected(i);
            let actual = lookup(entity);
            if actual != Some(expected) {
                return Err(format!(
                    "update_and_reap entity {i} left {actual:?}, expected {expected:?}"
                ));
            }
        }
    }
    Ok(())
}

/// Untimed creation-sample postcondition for one `[f32; 2]` component.
pub(super) fn expect_creation_component(
    entity: usize,
    component: &str,
    actual: Option<[f32; 2]>,
    expected: [f32; 2],
) -> Result<(), String> {
    match actual {
        Some(value) if value == expected => Ok(()),
        Some(value) => Err(format!(
            "creation sample entity {entity} {component}={value:?}; expected {expected:?}"
        )),
        None => Err(format!("creation sample entity {entity} has no {component}")),
    }
}

/// Untimed type-lane postcondition for one generated `u64` payload.
pub(super) fn expect_type_payload(
    entity: usize,
    component: &str,
    actual: Option<u64>,
    expected: u64,
) -> Result<(), String> {
    match actual {
        Some(value) if value == expected => Ok(()),
        Some(value) => Err(format!(
            "type spawn entity {entity} {component}={value}; expected {expected}"
        )),
        None => Err(format!("type spawn entity {entity} has no {component}")),
    }
}

// --------------------------------------------------------- scoped observation

/// The scoped validation lane: normal type count, two components, dense
/// fixture, read or write. Block and type-count workloads are out of scope.
pub(super) fn scoped_observation(spec: &FixtureSpec) -> bool {
    spec.types == 1
        && spec.components == 2
        && spec.layout == Layout::Dense
        && matches!(spec.kind, K::ReadComponents | K::WriteComponents)
}

pub(super) const DIGEST_SEED: u64 = 0xcbf2_9ce4_8422_2325;
pub(super) const DIGEST_PRIME: u64 = 0x0000_0100_0000_01b3;

#[inline]
pub(super) fn mix_digest_word(mut acc: u64, word: u32) -> u64 {
    for byte in word.to_le_bytes() {
        acc ^= u64::from(byte);
        acc = acc.wrapping_mul(DIGEST_PRIME);
    }
    acc
}

/// Mix both fields of both scoped components in a fixed order.
#[inline]
pub(super) fn mix_component_digest(mut acc: u64, a: [f32; 2], b: [f32; 2]) -> u64 {
    acc = mix_digest_word(acc, a[0].to_bits());
    acc = mix_digest_word(acc, a[1].to_bits());
    acc = mix_digest_word(acc, b[0].to_bits());
    acc = mix_digest_word(acc, b[1].to_bits());
    acc
}

/// Read every scoped entity once, without allocating, and return the count and
/// a digest over the component values left behind by the timed run.
pub(super) fn observe_scope<E: Copy>(
    entities: &[E],
    mut components: impl FnMut(E) -> Option<([f32; 2], [f32; 2])>,
    timed_read_sum: Option<f64>,
) -> Observation {
    let mut count = 0u64;
    let mut digest = DIGEST_SEED;
    for &entity in entities {
        let Some((a, b)) = components(entity) else {
            continue;
        };
        digest = mix_component_digest(digest, a, b);
        count += 1;
    }
    Observation {
        count,
        read_sum: timed_read_sum,
        payload_digest: Some(digest),
    }
}

// ---------------------------------------------------------------- type lane

/// Index of the varying decoy type for entity `i`: decoys live in `2..types` so
/// `Ty0`/`Ty1` stay the fixed query tuple and are never inserted twice.
pub fn varying_type(i: usize, types: usize) -> usize {
    assert!(types >= 3, "type-count lane needs at least 3 types");
    let decoys = types - 2;
    2 + (i % decoys)
}

/// Keep handles in logical entity order regardless of the untimed spawn order.
pub(super) fn spawn_despawn_fixture<E: Copy>(
    entities: &mut Vec<E>,
    n: usize,
    types: usize,
    layout: Layout,
    mut spawn: impl FnMut(usize) -> E,
) -> u64 {
    entities.reserve(n);
    if layout == Layout::Grouped {
        let mut logical_order = vec![None; n];
        let decoys = types - 2;
        for offset in 0..decoys.min(n) {
            for index in (offset..n).step_by(decoys) {
                logical_order[index] = Some(spawn(offset + 2));
            }
        }
        entities.extend(logical_order.into_iter().map(Option::unwrap));
    } else {
        entities.extend((0..n).map(|index| spawn(varying_type(index, types))));
    }
    n as u64
}

/// One arm's fixture state for the generated distinct-type lane.
pub trait TypeBackend {
    type Fixture;

    const NAME: &'static str;
    const ALLOCS_OBSERVABLE: bool = true;

    fn supports(_op: TypeOp) -> bool {
        true
    }

    fn empty(n: usize, types: usize, op: TypeOp) -> Self::Fixture;

    /// Untimed query-plan preparation after the fixture has been populated.
    ///
    /// The timed pass must not pay for first-touch plan rebuilds. Backends with
    /// cached query handles override this hook; the default is a no-op.
    fn prepare(_fx: &mut Self::Fixture) {}

    /// First-touches every requested column/page through throwaway entities.
    /// For Nagara, the requested schema is declared in untimed `empty` setup;
    /// competitor registration paths are unchanged.
    fn register(fx: &mut Self::Fixture, types: usize) -> u64;
    fn clear_scratch(fx: &mut Self::Fixture);
    fn spawn(fx: &mut Self::Fixture, n: usize, types: usize) -> u64;
    fn spawn_for_despawn(fx: &mut Self::Fixture, n: usize, types: usize, layout: Layout) -> u64;
    fn despawn(fx: &mut Self::Fixture, n: usize) -> u64;
    fn read(fx: &mut Self::Fixture, n: usize) -> u64;
    fn read_block(_fx: &mut Self::Fixture, _n: usize) -> u64 {
        unreachable!("type_block unsupported")
    }
    fn write(fx: &mut Self::Fixture, n: usize) -> u64;
    fn write_block(_fx: &mut Self::Fixture, _n: usize) -> u64 {
        unreachable!("type_block unsupported")
    }
    fn par_write_heavy(_fx: &mut Self::Fixture, _n: usize) -> u64 {
        unreachable!("type_par unsupported")
    }
    fn par_read_heavy(_fx: &mut Self::Fixture, _n: usize) -> u64 {
        unreachable!("type_par unsupported")
    }

    /// Untimed postcondition over the fixture state left by the timed type
    /// operation. The default has no extra checks.
    fn validate_run(_fx: &mut Self::Fixture, _op: TypeOp) -> Result<(), String> {
        Ok(())
    }
}
