//! Per-framework adapters for `nagara_ecs`, `hecs`, `bevy_ecs`, `shipyard`, and `flecs`.

pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/type_defs.rs"));
}

mod bevy;
mod common;
mod flecs;
mod hecs;
mod nagara;
mod shipyard;

#[cfg(test)]
mod tests;

pub use common::{C0, C1, C2, C3, C4, C5, C6, C7, FixtureSpec, TypeOp, varying_type};

use common::{Backend, TypeBackend};
use bevy::{bevy_arm, type_bevy};
use flecs::{flecs_arm, type_flecs};
use hecs::{hecs_arm, type_hecs};
use nagara::{nagara_arm, type_nagara};
use shipyard::{shipyard_arm, type_shipyard};
use crate::harness::report::Report;
use crate::harness::workloads::Layout;

// ------------------------------------------------------------------ dispatch

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmKind {
    Nagara,
    Hecs,
    Bevy,
    Shipyard,
    Flecs,
}

impl ArmKind {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "nagara" | "nagara_ecs" => Some(Self::Nagara),
            "hecs" => Some(Self::Hecs),
            "bevy" | "bevy_ecs" => Some(Self::Bevy),
            "shipyard" => Some(Self::Shipyard),
            "flecs" | "flecs_ecs" => Some(Self::Flecs),
            _ => None,
        }
    }

    /// Every arm's heap allocations are observed by `CountingAllocator` (including
    /// `flecs` via `ecs_os_api` allocator hooks).
    pub fn allocs_observable(self) -> bool {
        true
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Nagara => "nagara_ecs",
            Self::Hecs => "hecs",
            Self::Bevy => "bevy_ecs",
            Self::Shipyard => "shipyard",
            Self::Flecs => "flecs",
        }
    }
}

fn measure_backend<B: Backend>(
    spec: &FixtureSpec,
    cfg: &super::protocol::Config,
) -> Option<Report> {
    if !B::supports(spec) {
        return None;
    }
    let name = format!("{} {:?}", B::NAME, spec.kind);
    Some(if B::observes(spec) {
        super::report::run_batched_observed(
            &name,
            cfg,
            || B::setup(spec),
            |fx| B::run(fx, spec),
            |fx| B::observe(fx, spec),
        )
    } else {
        super::report::run_batched(&name, cfg, || B::setup(spec), |fx| B::run(fx, spec))
    })
}

pub fn measure_standard(
    kind: ArmKind,
    spec: &FixtureSpec,
    cfg: &super::protocol::Config,
) -> Option<Report> {
    match kind {
        ArmKind::Nagara => measure_backend::<nagara_arm::B>(spec, cfg),
        ArmKind::Hecs => measure_backend::<hecs_arm::B>(spec, cfg),
        ArmKind::Bevy => measure_backend::<bevy_arm::B>(spec, cfg),
        ArmKind::Shipyard => measure_backend::<shipyard_arm::B>(spec, cfg),
        ArmKind::Flecs => measure_backend::<flecs_arm::B>(spec, cfg),
    }
}

/// Runs one untimed fixture and compares the returned row count with the
/// workload contract. `None` means the arm is unsupported or the count
/// matches; `Some` carries the mismatch for the caller to mark cell-invalid.
fn standard_count_error<B: Backend>(spec: &FixtureSpec) -> Option<String> {
    if !B::supports(spec) {
        return None;
    }
    let mut fx = B::setup(spec);
    let observed = B::run(&mut fx, spec);
    let expected = spec.expected_count();
    if observed != expected {
        return Some(format!(
            "count mismatch: expected {expected}, observed {observed}"
        ));
    }
    B::validate_run(&mut fx, spec).err()
}

pub fn validate_standard(kind: ArmKind, spec: &FixtureSpec) -> Option<String> {
    match kind {
        ArmKind::Nagara => standard_count_error::<nagara_arm::B>(spec),
        ArmKind::Hecs => standard_count_error::<hecs_arm::B>(spec),
        ArmKind::Bevy => standard_count_error::<bevy_arm::B>(spec),
        ArmKind::Shipyard => standard_count_error::<shipyard_arm::B>(spec),
        ArmKind::Flecs => standard_count_error::<flecs_arm::B>(spec),
    }
}

fn type_count_error<A: TypeBackend>(op: TypeOp, n: usize, types: usize, layout: Layout) -> Option<String> {
    if !A::supports(op) {
        return None;
    }
    let mut fx = A::empty(n, types, op);
    A::register(&mut fx, types);
    A::clear_scratch(&mut fx);
    let observed = match op {
        TypeOp::Spawn => A::spawn_for_despawn(&mut fx, n, types, layout),
        TypeOp::Despawn => {
            A::spawn_for_despawn(&mut fx, n, types, layout);
            A::despawn(&mut fx, n)
        }
        TypeOp::Read => {
            A::spawn(&mut fx, n, types);
            A::read(&mut fx, n)
        }
        TypeOp::ReadBlock => {
            A::spawn(&mut fx, n, types);
            A::read_block(&mut fx, n)
        }
        TypeOp::Write => {
            A::spawn(&mut fx, n, types);
            A::write(&mut fx, n)
        }
        TypeOp::WriteBlock => {
            A::spawn(&mut fx, n, types);
            A::write_block(&mut fx, n)
        }
        TypeOp::ParWriteHeavy => {
            A::spawn(&mut fx, n, types);
            A::par_write_heavy(&mut fx, n)
        }
        TypeOp::ParReadHeavy => {
            A::spawn(&mut fx, n, types);
            A::par_read_heavy(&mut fx, n)
        }
    };
    let expected = n as u64;
    if observed != expected {
        return Some(format!(
            "count mismatch: expected {expected}, observed {observed}"
        ));
    }
    A::validate_run(&mut fx, op).err()
}

pub fn validate_type(kind: ArmKind, op: TypeOp, n: usize, types: usize, layout: Layout) -> Option<String> {
    match kind {
        ArmKind::Nagara => type_count_error::<type_nagara::B>(op, n, types, layout),
        ArmKind::Hecs => type_count_error::<type_hecs::B>(op, n, types, layout),
        ArmKind::Bevy => type_count_error::<type_bevy::B>(op, n, types, layout),
        ArmKind::Shipyard => type_count_error::<type_shipyard::B>(op, n, types, layout),
        ArmKind::Flecs => type_count_error::<type_flecs::B>(op, n, types, layout),
    }
}

fn measure_type_backend<A: TypeBackend>(
    op: TypeOp,
    n: usize,
    types: usize,
    layout: Layout,
    cfg: &super::protocol::Config,
) -> Option<Report> {
    if !A::supports(op) {
        return None;
    }
    let name = format!("{} type_{:?} t{types}", A::NAME, op);
    let setup_read_write = |op: TypeOp| {
        let mut fx = A::empty(n, types, op);
        A::register(&mut fx, types);
        A::clear_scratch(&mut fx);
        A::spawn(&mut fx, n, types);
        A::prepare(&mut fx);
        fx
    };
    Some(match op {
        TypeOp::Spawn => super::report::run_batched(
            &name,
            cfg,
            || {
                let mut fx = A::empty(n, types, op);
                A::register(&mut fx, types);
                A::clear_scratch(&mut fx);
                fx
            },
            |fx| A::spawn(fx, n, types),
        ),
        TypeOp::Despawn => super::report::run_batched(
            &name,
            cfg,
            || {
                let mut fx = A::empty(n, types, op);
                A::register(&mut fx, types);
                A::clear_scratch(&mut fx);
                A::spawn_for_despawn(&mut fx, n, types, layout);
                fx
            },
            |fx| A::despawn(fx, n),
        ),
        TypeOp::Read => super::report::run_batched(&name, cfg, || setup_read_write(op), |fx| A::read(fx, n)),
        TypeOp::ReadBlock => {
            super::report::run_batched(&name, cfg, || setup_read_write(op), |fx| A::read_block(fx, n))
        }
        TypeOp::Write => {
            super::report::run_batched(&name, cfg, || setup_read_write(op), |fx| A::write(fx, n))
        }
        TypeOp::WriteBlock => {
            super::report::run_batched(&name, cfg, || setup_read_write(op), |fx| A::write_block(fx, n))
        }
        TypeOp::ParWriteHeavy => super::report::run_batched(
            &name,
            cfg,
            || setup_read_write(op),
            |fx| A::par_write_heavy(fx, n),
        ),
        TypeOp::ParReadHeavy => super::report::run_batched(
            &name,
            cfg,
            || setup_read_write(op),
            |fx| A::par_read_heavy(fx, n),
        ),
    })
}

pub fn measure_type(
    kind: ArmKind,
    op: TypeOp,
    n: usize,
    types: usize,
    layout: Layout,
    cfg: &super::protocol::Config,
) -> Option<Report> {
    match kind {
        ArmKind::Nagara => measure_type_backend::<type_nagara::B>(op, n, types, layout, cfg),
        ArmKind::Hecs => measure_type_backend::<type_hecs::B>(op, n, types, layout, cfg),
        ArmKind::Bevy => measure_type_backend::<type_bevy::B>(op, n, types, layout, cfg),
        ArmKind::Shipyard => measure_type_backend::<type_shipyard::B>(op, n, types, layout, cfg),
        ArmKind::Flecs => measure_type_backend::<type_flecs::B>(op, n, types, layout, cfg),
    }
}

pub fn type_allocs_observable(kind: ArmKind) -> bool {
    match kind {
        ArmKind::Nagara => type_nagara::B::ALLOCS_OBSERVABLE,
        ArmKind::Hecs => type_hecs::B::ALLOCS_OBSERVABLE,
        ArmKind::Bevy => type_bevy::B::ALLOCS_OBSERVABLE,
        ArmKind::Shipyard => type_shipyard::B::ALLOCS_OBSERVABLE,
        ArmKind::Flecs => type_flecs::B::ALLOCS_OBSERVABLE,
    }
}
