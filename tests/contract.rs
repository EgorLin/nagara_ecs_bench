//! Contract tests for `nagara_ecs_bench`, driven through the public harness API.

use nagara_ecs_bench::harness::runner;
use nagara_ecs_bench::harness::{CountingAllocator, Params, Protocol, ProtocolKind, RunEnv};
use nagara_ecs_bench::manifest::Manifest;
use nagara_ecs_bench::CSV_HEADER;

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn env() -> RunEnv {
    RunEnv::capture(0, "system")
}

fn params(args: &[&str]) -> Params {
    Params::parse_from(&args.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
        .expect("params parse")
}

#[test]
fn gate_round_zero_is_not_emitted_and_three_rounds_are_measured() {
    let mut manifest = Manifest::load("matrix.toml").expect("manifest");
    manifest.protocol.samples = 1;
    manifest.protocol.min_samples = Some(1);
    manifest.protocol.warmup = 0;
    assert_eq!(manifest.protocol.rounds, 4);

    let params = params(&[
        "--family",
        "write",
        "--workload",
        "write_components",
        "--components",
        "2",
        "--entities",
        "1000",
        "--protocol",
        "gate",
        "--arms",
        "nagara_ecs,hecs,bevy_ecs,shipyard,flecs",
    ]);
    let output = runner::run(
        &params,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Gate),
    )
    .expect("gate run");

    let rounds: Vec<usize> = output.raw.iter().filter_map(|row| row.round).collect();
    assert!(
        rounds.iter().all(|round| (1..=3).contains(round)),
        "round 0 must not be emitted: {rounds:?}"
    );
    assert_eq!(rounds.len(), 5 * 3);

    let summaries: Vec<_> = output
        .derived
        .iter()
        .filter(|row| row.round.is_none())
        .collect();
    assert_eq!(summaries.len(), 5);
    assert!(
        summaries
            .iter()
            .all(|row| row.note == "summary of 3 measured rounds")
    );
}

#[test]
fn probe_without_a_gate_is_labelled_probe() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let params = params(&[
        "--family",
        "write",
        "--workload",
        "write_components",
        "--components",
        "2",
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
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .expect("probe run");

    for row in &output.raw {
        assert_eq!(row.validity, "probe");
    }
}

#[test]
fn types_defaults_components_to_two() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let params = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_bundle",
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
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .expect("type lane defaults to arity 2");
    assert!(!output.raw.is_empty());
    assert!(output.raw.iter().all(|row| row.components == 2 && row.types == 64));
}

#[test]
fn types_rejects_explicit_wrong_components() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let params = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_bundle",
        "--types",
        "64",
        "--components",
        "4",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    let error = runner::run(
        &params,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .unwrap_err();
    assert!(error.contains("2 components"), "{error}");
}

#[test]
fn types_rejects_unsupported_workload() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let params = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_empty",
        "--types",
        "64",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    let error = runner::run(
        &params,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .unwrap_err();
    assert!(error.contains("not supported"), "{error}");
}

#[test]
fn rejects_inapplicable_layout_and_density() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let layout = params(&[
        "--family",
        "iteration",
        "--workload",
        "read_components",
        "--layout",
        "sparse",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    let error = runner::run(
        &layout,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .unwrap_err();
    assert!(error.contains("--layout"), "{error}");

    let density = params(&[
        "--family",
        "iteration",
        "--workload",
        "read_components",
        "--density",
        "0.5",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    let error = runner::run(
        &density,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .unwrap_err();
    assert!(error.contains("--density"), "{error}");
}

#[test]
fn gate_requires_subject_and_all_gate_arms() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let missing_subject = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_empty",
        "--entities",
        "100",
        "--protocol",
        "gate",
        "--arms",
        "hecs",
    ]);
    let err = runner::run(
        &missing_subject,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Gate),
    )
    .unwrap_err();
    assert!(err.contains("subject"), "{err}");

    let missing_gate = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_empty",
        "--entities",
        "100",
        "--protocol",
        "gate",
        "--arms",
        "nagara_ecs,hecs",
    ]);
    let err = runner::run(
        &missing_gate,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Gate),
    )
    .unwrap_err();
    assert!(err.contains("missing"), "{err}");
}

#[test]
fn component_arity_validation_is_enforced() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");

    let non_zero_empty = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_empty",
        "--components",
        "1",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    assert!(
        runner::run(
            &non_zero_empty,
            &manifest,
            &env(),
            Protocol::from_kind(ProtocolKind::Probe),
        )
        .is_err()
    );

    let zero_bundle = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_bundle",
        "--components",
        "0",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    assert!(
        runner::run(
            &zero_bundle,
            &manifest,
            &env(),
            Protocol::from_kind(ProtocolKind::Probe),
        )
        .is_err()
    );

    let write_one = params(&[
        "--family",
        "write",
        "--workload",
        "write_components",
        "--components",
        "1",
        "--entities",
        "100",
        "--protocol",
        "probe",
    ]);
    assert!(
        runner::run(
            &write_one,
            &manifest,
            &env(),
            Protocol::from_kind(ProtocolKind::Probe),
        )
        .is_err()
    );
}

#[test]
fn csv_output_matches_33_column_header() {
    let manifest = Manifest::load("matrix.toml").expect("manifest");
    let params = params(&[
        "--family",
        "creation",
        "--workload",
        "spawn_empty",
        "--entities",
        "100",
        "--protocol",
        "probe",
        "--arms",
        "nagara_ecs",
    ]);
    let output = runner::run(
        &params,
        &manifest,
        &env(),
        Protocol::from_kind(ProtocolKind::Probe),
    )
    .expect("probe run");
    assert_eq!(CSV_HEADER.split(',').count(), 33);
    assert_eq!(output.raw[0].checklist_revision, "v2");
    assert_eq!(output.raw[0].csv_line().split(',').count(), 33);
}
