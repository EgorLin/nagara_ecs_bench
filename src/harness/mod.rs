//! Shared benchmark harness modules.

pub mod adapters;
pub mod alloc;
pub mod params;
pub mod protocol;
pub mod report;
pub mod runner;
pub mod workloads;

pub use alloc::{CountingAllocator, alloc_snapshot, reset_counters, reset_peak};
pub use params::Params;
pub use protocol::{Config, Protocol, ProtocolKind, Validity};
pub use report::{Report, Row, Stats, black_box, combine_reports, summarize};

/// Builds the runtime protocol from `manifest` for `Gate`, or uses the light
/// 3/1/1 profile for `Probe`.
pub fn protocol_for(manifest: &crate::manifest::Manifest, kind: ProtocolKind) -> Protocol {
    let mut protocol = Protocol::from_kind(kind);
    if kind == ProtocolKind::Gate {
        protocol.samples = manifest.protocol.samples;
        protocol.warmup = manifest.protocol.warmup;
        protocol.discard_rounds = 1;
        protocol.measured_rounds = manifest.protocol.rounds.saturating_sub(1).max(1);
    }
    protocol
}

#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(debug_assertions)]
static BUNDLE_SPAWNS: AtomicU64 = AtomicU64::new(0);

/// Spawns one entity through `nagara_ecs::World::spawn_id`.
#[inline]
pub fn spawn_bundle<B: nagara_ecs::Bundle>(
    world: &mut nagara_ecs::World,
    bundle: B,
) -> nagara_ecs::Entity {
    #[cfg(debug_assertions)]
    BUNDLE_SPAWNS.fetch_add(1, Ordering::Relaxed);
    world.spawn_id(bundle)
}

/// Number of entities spawned through [`spawn_bundle`] in debug/test builds.
#[cfg(debug_assertions)]
pub fn bundle_spawn_count() -> u64 {
    BUNDLE_SPAWNS.load(Ordering::Relaxed)
}

/// Rounds `n` up to a `nagara_ecs` chunk-aligned world capacity (4096 slots).
pub fn chunk_aligned_capacity(n: usize) -> usize {
    n.max(4096).div_ceil(4096) * 4096
}

/// Process environment recorded with every run.
#[derive(Clone, Debug)]
pub struct RunEnv {
    pub rustc: String,
    pub host: String,
    pub commit: String,
    pub allocator: String,
    pub core: usize,
}

impl RunEnv {
    pub fn capture(core: usize, allocator: impl Into<String>) -> Self {
        Self {
            rustc: rustc_version(),
            host: cpu_model(),
            commit: repo_commit(),
            allocator: allocator.into(),
            core,
        }
    }
}

fn rustc_version() -> String {
    std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "rustc unavailable".into())
}

fn cpu_model() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(s) = std::fs::read_to_string("/proc/cpuinfo") {
            for key in ["model name", "Hardware"] {
                if let Some(model) = s
                    .lines()
                    .find(|l| l.starts_with(key))
                    .and_then(|l| l.split(':').nth(1))
                    .map(|v| v.trim().to_string())
                    .filter(|v| !v.is_empty())
                {
                    return model;
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        for key in ["machdep.cpu.brand_string", "hw.model"] {
            if let Some(model) = std::process::Command::new("sysctl")
                .args(["-n", key])
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
            {
                return model;
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(model) = std::env::var("PROCESSOR_IDENTIFIER") {
            let trimmed = model.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

fn repo_commit() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "no-commit".into())
}

pub fn read_load1() -> Option<f64> {
    std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse().ok()))
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    #[test]
    fn bundle_helper_uses_the_public_bundle_path() {
        #[derive(Debug, PartialEq)]
        struct Position(f32);
        #[derive(Debug, PartialEq)]
        struct Velocity(f32);
        impl nagara_ecs::Component for Position {}
        impl nagara_ecs::Component for Velocity {}

        let mut world = nagara_ecs::World::builder()
            .types::<(Position, Velocity)>()
            .build();
        let before = bundle_spawn_count();
        let entity = spawn_bundle(&mut world, (Position(1.0), Velocity(2.0)));
        assert!(bundle_spawn_count() > before);
        assert!(world.is_alive(entity));
        let (id, position, velocity) = nagara_ecs::Query::<(nagara_ecs::Entity, &Position, &Velocity), ()>::new()
            .iter(&world)
            .next()
            .unwrap();
        assert_eq!(id, entity);
        assert_eq!(position, &Position(1.0));
        assert_eq!(velocity, &Velocity(2.0));
    }

    #[test]
    fn capacity_is_chunk_aligned() {
        assert_eq!(chunk_aligned_capacity(1), 4096);
        assert_eq!(chunk_aligned_capacity(4096), 4096);
        assert_eq!(chunk_aligned_capacity(4097), 8192);
    }
}
