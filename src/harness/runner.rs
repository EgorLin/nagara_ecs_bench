//! Cross-framework benchmark runner.
//!
//! Each cell is `(workload, entities, components, types, layout)`. Within a
//! cell, arms are interleaved round-major with a rotated starting arm.

use super::RunEnv;
use super::adapters::{
    ArmKind, FixtureSpec, TypeOp, measure_standard, measure_type, type_allocs_observable,
    validate_standard, validate_type,
};
use super::params::Params;
use super::protocol::{
    Protocol, ProtocolKind, Validity, spread, validity as protocol_validity,
};
use super::report::{Report, Row, summarize};
use super::workloads::{Layout, WorkloadDef, WorkloadKind};
use crate::manifest::{Arm, Manifest};

#[derive(Debug)]
pub struct Output {
    pub raw: Vec<Row>,
    pub derived: Vec<Row>,
}

struct Cell {
    spec: FixtureSpec,
    type_op: Option<TypeOp>,
}

pub fn run(
    params: &Params,
    manifest: &Manifest,
    env: &RunEnv,
    mut protocol: Protocol,
) -> Result<Output, String> {
    if protocol.kind == ProtocolKind::Gate {
        protocol.samples = manifest.protocol.samples;
        protocol.min_samples = manifest
            .protocol
            .min_samples
            .unwrap_or(manifest.protocol.samples);
        protocol.warmup = manifest.protocol.warmup;
        protocol.discard_rounds = 1;
        protocol.measured_rounds = manifest.protocol.rounds.saturating_sub(1).max(1);
        protocol.max_round_ms = manifest.protocol.max_round_ms;
        protocol.slow_warmup_ms = manifest.protocol.slow_warmup_ms;
    }

    let defs = super::workloads::select(
        params.family.as_deref(),
        params.workload.as_deref(),
    )?;
    let arms = select_arms(manifest, params.arms.as_deref())?;
    if protocol.kind == ProtocolKind::Gate {
        let is_selected = |name: &str| arms.iter().any(|arm| arm.name == name);
        if !manifest
            .arms
            .iter()
            .any(|arm| arm.role == "subject" && is_selected(&arm.name))
        {
            return Err("gate protocol requires the subject arm; add it to --arms".into());
        }
        let missing: Vec<&str> = manifest
            .arms
            .iter()
            .filter(|arm| arm.role == "gate" && !is_selected(&arm.name))
            .map(|arm| arm.name.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "gate protocol requires every gate arm; missing: {}",
                missing.join(", ")
            ));
        }
    }
    let entities = params.entities.unwrap_or(100_000);
    let mut raw = Vec::new();
    for def in defs {
        let cells = expand(def, params, entities)?;
        for cell in cells {
            let rows = measure_cell(def, cell, &arms, manifest, env, protocol)?;
            raw.extend(rows);
        }
    }
    if raw.is_empty() {
        return Err("no benchmark rows selected".into());
    }
    let derived = derived_rows(&raw);
    Ok(Output { raw, derived })
}

fn select_arms<'a>(
    manifest: &'a Manifest,
    filters: Option<&[String]>,
) -> Result<Vec<&'a Arm>, String> {
    for arm in &manifest.arms {
        if ArmKind::from_name(&arm.name).is_none() {
            return Err(format!("unknown arm `{}` in manifest", arm.name));
        }
    }
    let arms: Vec<&Arm> = manifest
        .arms
        .iter()
        .filter(|arm| {
            filters.is_none_or(|filters| {
                filters.iter().any(|filter| arm.name.contains(filter.as_str()))
            })
        })
        .collect();
    if arms.is_empty() {
        return Err("no arms selected".into());
    }
    Ok(arms)
}

fn expand(def: &WorkloadDef, params: &Params, entities: usize) -> Result<Vec<Cell>, String> {
    if params.types.is_some() && !def.kind.supports_types() {
        return Err(format!("--types is not supported by workload `{}`", def.name));
    }
    let grouped = params.layout == Some(Layout::Grouped);
    if grouped
        && (def.kind != WorkloadKind::DespawnAllEntities
            || !params.types.as_ref().is_some_and(|types| types.iter().all(|&count| count >= 3)))
    {
        return Err("--layout grouped requires despawn_all_entities and --types >= 3".into());
    }
    if params.layout.is_some() && !grouped && !def.kind.supports_layout() {
        return Err(format!(
            "--layout is only valid for read_fragmented / read_fragmented_block; `{}` does not use it",
            def.name
        ));
    }
    if params.density.is_some() && !def.kind.supports_layout() {
        return Err(format!(
            "--density is only valid for read_fragmented / read_fragmented_block; `{}` does not use it",
            def.name
        ));
    }

    let fixed_components = def.kind.fixed_components();
    if let Some(fixed) = fixed_components
        && let Some(requested) = &params.components
        && (requested.len() != 1 || requested[0] != fixed)
    {
        return Err(format!(
            "--components is fixed at {fixed} for `{}`; got {}",
            def.name,
            requested
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    let type_lane_requested = params
        .types
        .as_ref()
        .is_some_and(|types| types.iter().any(|&types| types > 1));
    let components = match fixed_components {
        Some(fixed) => vec![fixed],
        None => match &params.components {
            Some(components) => components.clone(),
            None if type_lane_requested => vec![2],
            None => def.default_components.to_vec(),
        },
    };
    if fixed_components.is_none() && components.contains(&0) {
        return Err(format!(
            "--components must be >= 1 for workload `{}`; 0 is only valid for spawn_empty",
            def.name
        ));
    }
    if let Some(allowed) = def.kind.component_arities() {
        let unsupported: Vec<String> = components
            .iter()
            .filter(|count| !allowed.contains(*count))
            .map(usize::to_string)
            .collect();
        if !unsupported.is_empty() {
            return Err(format!(
                "--components {} {} not supported by `{}`; allowed: {}",
                unsupported.join(","),
                if unsupported.len() > 1 { "are" } else { "is" },
                def.name,
                allowed
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
    }
    let types = params.types.clone().unwrap_or_else(|| vec![1]);
    let layouts: Vec<Layout> = match def.kind {
        WorkloadKind::ReadFragmented | WorkloadKind::ReadFragmentedBlock => params
            .layout
            .map(|layout| vec![layout])
            .unwrap_or_else(|| {
                vec![
                    Layout::Dense,
                    Layout::Modular,
                    Layout::Sparse,
                    Layout::Random,
                ]
            }),
        _ => vec![Layout::Dense],
    };
    let fragmented = def.kind.supports_layout();

    let mut cells = Vec::new();
    for &components in &components {
        for &types in &types {
            if types > 1 {
                if !(3..=super::adapters::generated::TYPE_COUNT).contains(&types) {
                    return Err(format!(
                        "type count {types} outside the generated 3..={} table",
                        super::adapters::generated::TYPE_COUNT
                    ));
                }
                if components != 2 {
                    return Err(format!(
                        "--types keeps the query tuple fixed at 2 components; pass --components 2 or omit it (got {components})"
                    ));
                }
                cells.push(Cell {
                    spec: FixtureSpec {
                        kind: def.kind,
                        entities,
                        components: 2,
                        types,
                        layout: if grouped { Layout::Grouped } else { Layout::Dense },
                        density: 1.0,
                        capacity: entities,
                    },
                    type_op: Some(match def.kind {
                        WorkloadKind::SpawnBundle => TypeOp::Spawn,
                        WorkloadKind::DespawnAllEntities => TypeOp::Despawn,
                        WorkloadKind::ReadComponents => TypeOp::Read,
                        WorkloadKind::ReadComponentsBlock => TypeOp::ReadBlock,
                        WorkloadKind::WriteComponents => TypeOp::Write,
                        WorkloadKind::WriteComponentsBlock => TypeOp::WriteBlock,
                        WorkloadKind::ParWriteHeavy => TypeOp::ParWriteHeavy,
                        WorkloadKind::ParReadHeavy => TypeOp::ParReadHeavy,
                        _ => return Err(format!("no type op for `{}`", def.name)),
                    }),
                });
                continue;
            }
            for &layout in &layouts {
                let density = if fragmented {
                    params.density.unwrap_or(layout.density())
                } else {
                    1.0
                };
                cells.push(Cell {
                    spec: FixtureSpec {
                        kind: def.kind,
                        entities,
                        components,
                        types: 1,
                        layout,
                        density,
                        capacity: entities,
                    },
                    type_op: None,
                });
            }
        }
    }
    Ok(cells)
}

struct MeasuredArm<'a> {
    arm: &'a Arm,
    kind: ArmKind,
    report: Option<Report>,
    load: Option<f64>,
    ratio: Option<f64>,
    count_error: Option<String>,
}

/// Same-run ratio: the denominator is the fastest gate arm in that round.
fn assign_ratios(rounds: &mut [Vec<MeasuredArm<'_>>], count_failed: bool) -> bool {
    let mut any_gate = false;
    if count_failed {
        return any_gate;
    }
    for round in rounds.iter_mut() {
        let best = round
            .iter()
            .filter(|row| row.arm.role == "gate")
            .filter(|row| row.count_error.is_none())
            .filter_map(|row| row.report.as_ref().map(|r| r.ns_per_op.median))
            .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if let Some(best) = best {
            any_gate = true;
            for row in round.iter_mut() {
                if let Some(report) = &row.report {
                    row.ratio = Some(report.ns_per_op.median / best);
                }
            }
        }
    }
    any_gate
}

fn measure_cell(
    def: &WorkloadDef,
    cell: Cell,
    arms: &[&Arm],
    manifest: &Manifest,
    env: &RunEnv,
    protocol: Protocol,
) -> Result<Vec<Row>, String> {
    let cfg = protocol.config();
    let count_errors: Vec<Option<String>> = arms
        .iter()
        .map(|arm| {
            let kind = ArmKind::from_name(&arm.name).expect("arm name validated");
            match cell.type_op {
                Some(op) => validate_type(kind, op, cell.spec.entities, cell.spec.types, cell.spec.layout),
                None => validate_standard(kind, &cell.spec),
            }
        })
        .collect();
    let count_failed = count_errors.iter().any(Option::is_some);
    let mut rounds: Vec<Vec<MeasuredArm<'_>>> = Vec::new();
    for round in 0..protocol.total_rounds() {
        let mut measured = Vec::new();
        for idx in super::protocol::rotated_arm_order(round, arms.len()) {
            let arm = arms[idx];
            let kind = ArmKind::from_name(&arm.name)
                .ok_or_else(|| format!("unknown arm `{}`", arm.name))?;
            let load = super::read_load1();
            let report = match cell.type_op {
                Some(op) => measure_type(kind, op, cell.spec.entities, cell.spec.types, cell.spec.layout, &cfg),
                None => measure_standard(kind, &cell.spec, &cfg),
            };
            measured.push(MeasuredArm {
                arm,
                kind,
                report,
                load,
                ratio: None,
                count_error: count_errors[idx].clone(),
            });
        }
        if protocol.is_measured(round) {
            rounds.push(measured);
        }
    }
    if rounds.is_empty() {
        return Err(format!("{} produced no measured rounds", def.name));
    }

    let any_gate = assign_ratios(&mut rounds, count_failed);

    let subject_values: Vec<f64> = rounds
        .iter()
        .flat_map(|round| {
            round
                .iter()
                .filter(|row| row.arm.role == "subject")
                .filter_map(|row| row.report.as_ref().map(|r| r.ns_per_op.median))
        })
        .collect();
    let subject_spread = spread(&subject_values);
    let mut ratio_spread = 1.0f64;
    let mut arm_spreads = Vec::with_capacity(arms.len());
    for arm in arms {
        let ratios: Vec<f64> = rounds
            .iter()
            .filter_map(|round| {
                round
                    .iter()
                    .find(|row| row.arm.name == arm.name)
                    .and_then(|row| row.ratio)
            })
            .collect();
        let arm_spread = spread(&ratios);
        ratio_spread = ratio_spread.max(arm_spread);
        arm_spreads.push(format!("{}:{arm_spread:.3}", arm.name));
    }
    let arm_spread_note = format!("arm_spreads={}", arm_spreads.join(";"));
    let validity = if count_failed || (protocol.kind == ProtocolKind::Gate && !any_gate) {
        Validity::Invalid
    } else {
        protocol_validity(protocol, subject_spread, ratio_spread)
    };

    let mut rows = Vec::new();
    for (round_index, round) in rounds.into_iter().enumerate() {
        let round_number = protocol.discard_rounds + round_index;
        for measured in round {
            let observable = match cell.type_op {
                Some(_) => type_allocs_observable(measured.kind),
                None => measured.kind.allocs_observable(),
            };
            let mut row = base_row(def, &cell.spec, measured.arm, manifest, env, protocol);
            row.round = Some(round_number);
            row.load = measured.load;
            row.allocs_observable = observable;
            row.ratio = measured.ratio;
            if let Some(report) = &measured.report {
                row.samples = report.ns_per_op.count;
                row.warmup = report.warmup_samples;
                row.ns_op = Some(report.ns_per_op.median);
                row.ns_entity = Some(report.ns_per_op.median / cell.spec.entities as f64);
                row.cv = Some(report.cv() * 100.0);
                row.allocs_op = Some(report.allocs_per_op);
                row.bytes_op = Some(report.bytes_per_op);
                row.setup_allocs = Some(report.setup_allocs);
                row.setup_bytes = Some(report.setup_bytes);
                row.live_bytes_entity = Some(report.live_bytes_entity(cell.spec.entities));
                row.peak_bytes_entity = Some(report.peak_bytes_entity(cell.spec.entities));
                row.after_drop_bytes = Some(report.after_drop_bytes);
                row.validity = validity.as_str().to_string();
                row.note = format!(
                    "subject_spread={subject_spread:.3}; ratio_spread={ratio_spread:.3}; {arm_spread_note}"
                );
                if !observable {
                    row.note.push_str("; allocs/bytes not observable: C allocator");
                }
                if let Some(error) = &measured.count_error {
                    row.validity = Validity::Invalid.as_str().to_string();
                    row.note = error.clone();
                }
            } else {
                row.validity = Validity::Invalid.as_str().to_string();
                row.note = format!(
                    "unsupported: {}",
                    unsupported_reason(measured.kind, &cell.spec)
                );
            }
            rows.push(row);
        }
    }
    Ok(rows)
}

fn base_row(
    def: &WorkloadDef,
    spec: &FixtureSpec,
    arm: &Arm,
    manifest: &Manifest,
    env: &RunEnv,
    protocol: Protocol,
) -> Row {
    Row {
        checklist_revision: manifest.checklist_revision.clone(),
        family: def.family.to_string(),
        workload: def.name.to_string(),
        entities: spec.entities,
        components: spec.components,
        types: spec.types,
        layout: if spec.type_lane() && spec.layout != Layout::Grouped {
            "type_fragmented".to_string()
        } else {
            spec.layout.as_str().to_string()
        },
        arm: arm.name.clone(),
        arm_version: arm.version.clone(),
        role: arm.role.clone(),
        round: None,
        samples: protocol.samples,
        warmup: protocol.warmup,
        allocs_observable: true,
        load: super::read_load1(),
        host: env.host.clone(),
        rustc: env.rustc.clone(),
        commit: env.commit.clone(),
        allocator: env.allocator.clone(),
        protocol: protocol.kind.as_str().into(),
        validity: Validity::Invalid.as_str().into(),
        ..Row::default()
    }
}

fn unsupported_reason(kind: ArmKind, spec: &FixtureSpec) -> &'static str {
    if spec.kind.is_parallel() && kind == ArmKind::Hecs {
        "no built-in parallel query API"
    } else if spec.kind == WorkloadKind::ReadChanged
        && matches!(kind, ArmKind::Hecs | ArmKind::Flecs | ArmKind::Shipyard)
    {
        "no dynamic per-component Changed query filter"
    } else if spec.kind.is_block() && !matches!(kind, ArmKind::Nagara | ArmKind::Flecs) {
        "no public contiguous-block API"
    } else {
        "component count not supported"
    }
}

type DerivedGroup<'a> = (String, String, usize, usize, usize, String, String, Vec<&'a Row>);

fn derived_rows(raw: &[Row]) -> Vec<Row> {
    let mut derived = Vec::new();
    let mut groups: Vec<DerivedGroup<'_>> = Vec::new();
    for row in raw.iter().filter(|row| row.ns_op.is_some()) {
        let key = (
            row.family.clone(),
            row.workload.clone(),
            row.entities,
            row.components,
            row.types,
            row.layout.clone(),
            row.arm.clone(),
        );
        if let Some(group) = groups.iter_mut().find(|group| {
            group.0 == key.0
                && group.1 == key.1
                && group.2 == key.2
                && group.3 == key.3
                && group.4 == key.4
                && group.5 == key.5
                && group.6 == key.6
        }) {
            group.7.push(row);
        } else {
            groups.push((key.0, key.1, key.2, key.3, key.4, key.5, key.6, vec![row]));
        }
    }
    for (_, _, _, _, _, _, _, group) in groups {
        let Some(first) = group.first() else { continue };
        let mut summary = (*first).clone();
        summary.round = None;
        summary.samples = median_option(group.iter().map(|row| row.samples as f64))
            .map(|v| v.round() as usize)
            .unwrap_or(first.samples);
        summary.warmup = median_option(group.iter().map(|row| row.warmup as f64))
            .map(|v| v.round() as usize)
            .unwrap_or(first.warmup);
        summary.ns_op = median_option(group.iter().filter_map(|row| row.ns_op));
        summary.ns_entity = median_option(group.iter().filter_map(|row| row.ns_entity));
        summary.ratio = median_option(group.iter().filter_map(|row| row.ratio));
        summary.cv = median_option(group.iter().filter_map(|row| row.cv));
        summary.allocs_op = median_option(group.iter().filter_map(|row| row.allocs_op));
        summary.bytes_op = median_option(group.iter().filter_map(|row| row.bytes_op));
        summary.setup_allocs = median_option(group.iter().filter_map(|row| row.setup_allocs));
        summary.setup_bytes = median_option(group.iter().filter_map(|row| row.setup_bytes));
        summary.live_bytes_entity =
            median_option(group.iter().filter_map(|row| row.live_bytes_entity));
        summary.peak_bytes_entity =
            median_option(group.iter().filter_map(|row| row.peak_bytes_entity));
        summary.after_drop_bytes =
            median_option(group.iter().filter_map(|row| row.after_drop_bytes));
        summary.note = format!("summary of {} measured rounds", group.len());
        derived.push(summary);
    }
    derived.extend(raw.iter().cloned());
    derived
}

fn median_option(values: impl Iterator<Item = f64>) -> Option<f64> {
    let values: Vec<f64> = values.collect();
    if values.is_empty() {
        None
    } else {
        Some(summarize(&values).median)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::harness::report::Stats;
    use crate::manifest::Capabilities;

    fn capabilities() -> Capabilities {
        Capabilities {
            storage_model: String::new(),
            per_entity_add_remove: String::new(),
            batch_operations: String::new(),
            prepared_queries: String::new(),
            filters: String::new(),
            change_detection: String::new(),
            sparse_support: String::new(),
            entity_id_width: String::new(),
            last_component_deletion: String::new(),
            parallelism: String::new(),
        }
    }

    fn arm(name: &str, role: &str) -> Arm {
        Arm {
            name: name.to_string(),
            version: "test".to_string(),
            role: role.to_string(),
            capabilities: capabilities(),
        }
    }

    fn report(median: f64) -> Report {
        Report {
            name: String::new(),
            ns_per_op: Stats {
                count: 1,
                min: median,
                median,
                mean: median,
                p95: median,
                p99: median,
                max: median,
                stddev: 0.0,
            },
            samples_ns_per_op: vec![median],
            warmup_samples: 0,
            allocs_per_op: 0.0,
            bytes_per_op: 0.0,
            setup_allocs: 0.0,
            setup_bytes: 0.0,
            live_bytes: 0.0,
            peak_bytes: 0.0,
            after_drop_bytes: 0.0,
        }
    }

    fn measured<'a>(arm: &'a Arm, median: f64, count_error: Option<&str>) -> MeasuredArm<'a> {
        MeasuredArm {
            arm,
            kind: ArmKind::Nagara,
            report: Some(report(median)),
            load: None,
            ratio: None,
            count_error: count_error.map(str::to_string),
        }
    }

    #[test]
    fn count_failure_suppresses_round_and_summary_ratios() {
        let subject = arm("nagara_ecs", "subject");
        let good_gate = arm("hecs", "gate");
        let broken_gate = arm("bevy_ecs", "gate");
        let mut rounds = vec![vec![
            measured(&subject, 20.0, None),
            measured(&good_gate, 10.0, None),
            measured(&broken_gate, 1.0, Some("count mismatch: setup 10 vs run 9")),
        ]];

        let any_gate = assign_ratios(&mut rounds, true);
        assert!(!any_gate);
        for row in &rounds[0] {
            assert_eq!(row.ratio, None, "{} kept a ratio", row.arm.name);
        }

        let raw: Vec<Row> = rounds[0]
            .iter()
            .map(|row| Row {
                family: "iteration".to_string(),
                workload: "read_components".to_string(),
                arm: row.arm.name.clone(),
                round: Some(0),
                ns_op: Some(20.0),
                ratio: row.ratio,
                ..Row::default()
            })
            .collect();
        let derived = derived_rows(&raw);
        let summaries: Vec<&Row> = derived.iter().filter(|row| row.round.is_none()).collect();
        assert_eq!(summaries.len(), 3);
        for summary in summaries {
            assert_eq!(summary.ratio, None);
        }
    }

    #[test]
    fn no_count_failure_keeps_fastest_gate_denominator() {
        let subject = arm("nagara_ecs", "subject");
        let good_gate = arm("hecs", "gate");
        let fast_gate = arm("bevy_ecs", "gate");
        let mut rounds = vec![vec![
            measured(&subject, 20.0, None),
            measured(&good_gate, 10.0, None),
            measured(&fast_gate, 1.0, None),
        ]];

        let any_gate = assign_ratios(&mut rounds, false);
        assert!(any_gate);
        let ratios: Vec<Option<f64>> = rounds[0].iter().map(|row| row.ratio).collect();
        assert_eq!(ratios, vec![Some(20.0), Some(10.0), Some(1.0)]);
    }
}
