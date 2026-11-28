//! Verifies that `CountingAllocator`'s high-water mark survives deallocation.

use nagara_ecs_bench::harness::CountingAllocator;
use nagara_ecs_bench::harness::alloc::{alloc_snapshot, reset_peak};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

#[test]
fn peak_high_water_survives_deallocation() {
    let before = alloc_snapshot();
    reset_peak();
    let buffer = vec![0u8; 1_048_576];
    let during = alloc_snapshot();
    assert!(
        during.peak.saturating_sub(before.live) >= 1_048_576,
        "peak {} did not include the 1 MiB buffer over baseline {}",
        during.peak,
        before.live
    );
    drop(buffer);
    let after = alloc_snapshot();
    assert!(
        after.peak >= during.peak,
        "high-water mark must not fall after a free"
    );
    assert!(after.live < during.live, "free must lower live bytes");
}
