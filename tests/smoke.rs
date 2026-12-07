//! Smoke runs at `--entities 1000` across every workload family.

use std::sync::Mutex;

use nagara_ecs_bench::harness::runner;
use nagara_ecs_bench::harness::{CountingAllocator, Params, Protocol, RunEnv};
use nagara_ecs_bench::manifest::Manifest;

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

static LOCK: Mutex<()> = Mutex::new(());

fn params(args: &[&str]) -> Params {
    Params::parse_from(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
        .expect("params parse")
}

fn env() -> RunEnv {
    RunEnv::capture(0, "system")
}

#[test]
fn smoke_every_family() {
    let _guard = LOCK.lock().unwrap();
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let run_env = env();
    let cases = [
        ("creation", "spawn_empty"),
        ("mutation", "add_remove_c2"),
        ("despawn", "despawn_all_entities"),
        ("read", "read_components"),
        ("write", "write_components"),
        ("query", "read_filtered"),
        ("tracking", "read_changed"),
        ("structural_iter", "iter_despawn_10pct"),
        ("parallel", "par_write_components"),
        ("lookup", "random_entity_get"),
    ];
    for (family, workload) in cases {
        let params = params(&[
            "--family",
            family,
            "--workload",
            workload,
            "--entities",
            "1000",
            "--protocol",
            "probe",
        ]);
        let output = runner::run(
            &params,
            &manifest,
            &run_env,
            Protocol::from_kind(params.protocol),
        )
        .unwrap_or_else(|error| panic!("{family}/{workload}: {error}"));
        assert!(!output.raw.is_empty(), "{family}/{workload}: no rows");
        assert!(
            output.raw.iter().all(|row| row.family == family),
            "{family}/{workload}: wrong family"
        );
        assert!(
            output.raw.iter().all(|row| row.entities == 1000),
            "{family}/{workload}: wrong entity count"
        );
        assert!(
            output.derived.len() >= output.raw.len(),
            "{family}/{workload}: derived summary missing"
        );
    }
}

#[test]
fn type_lane_smoke() {
    let _guard = LOCK.lock().unwrap();
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let run_env = env();
    let params = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_bundle",
        "--components",
        "2",
        "--types",
        "64",
        "--entities",
        "1000",
        "--protocol",
        "probe",
        "--arms",
        "nagara_ecs",
    ]);
    let output = runner::run(
        &params,
        &manifest,
        &run_env,
        Protocol::from_kind(params.protocol),
    )
    .expect("type lane");
    assert!(!output.raw.is_empty());
    assert!(output.raw.iter().all(|row| row.types == 64));
    assert!(
        output
            .raw
            .iter()
            .all(|row| row.layout == "type_fragmented")
    );
}
