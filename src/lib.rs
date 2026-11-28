//! Cross-framework Rust ECS benchmark harness.

pub mod harness;
pub mod manifest;

pub use harness::alloc::{
    AllocSnapshot, CountingAllocator, alloc_snapshot, reset_counters, reset_peak,
};
pub use harness::adapters::{ArmKind, FixtureSpec, TypeOp};
pub use harness::params::Params;
pub use harness::protocol::{Config, Protocol, ProtocolKind, Validity};
pub use harness::report::{
    CSV_HEADER, Report, Row, Stats, black_box, combine_reports, csv_text, summarize, write_csv,
};
pub use harness::workloads::{Layout, WorkloadDef, WorkloadKind};
pub use harness::{RunEnv, chunk_aligned_capacity, read_load1, spawn_bundle};
pub use manifest::Manifest;
