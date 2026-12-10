//! Cross-framework ECS benchmark runner: `nagara_ecs` vs `hecs`, `bevy_ecs`,
//! `shipyard`, and `flecs_ecs`.

use nagara_ecs_bench::harness::report::{print_table, write_csv};
use nagara_ecs_bench::harness::runner;
use nagara_ecs_bench::harness::workloads::{families, names};
use nagara_ecs_bench::harness::{CountingAllocator, Params, RunEnv, protocol_for};
use nagara_ecs_bench::manifest::Manifest;

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn main() {
    let params = Params::parse().unwrap_or_else(|error| {
        eprintln!("nagara_ecs_bench: {error}");
        std::process::exit(2);
    });
    if params.help {
        print_help();
        return;
    }
    if params.list_workloads {
        list_workloads();
        return;
    }
    let manifest = Manifest::load(&params.manifest_path).unwrap_or_else(|error| {
        eprintln!("manifest: {error}");
        std::process::exit(2);
    });
    if params.print_pinned_core {
        println!("{}", manifest.environment.pinned_core);
        return;
    }
    let core = params.core.unwrap_or(manifest.environment.pinned_core);
    let env = RunEnv::capture(core, manifest.environment.allocator.clone());
    let protocol = protocol_for(&manifest, params.protocol);
    println!(
        "nagara_ecs_bench — manifest={} checklist={} profile={} protocol={} core={}",
        params.manifest_path,
        manifest.checklist_revision,
        manifest.profile.name,
        protocol.kind.as_str(),
        core
    );
    println!(
        "env: {} | {} | {} {} | commit {} | allocator {}",
        env.rustc,
        env.host,
        std::env::consts::OS,
        std::env::consts::ARCH,
        env.commit,
        env.allocator
    );
    println!(
        "protocol: samples={} warmup={} discard_rounds={} measured_rounds={}",
        protocol.samples, protocol.warmup, protocol.discard_rounds, protocol.measured_rounds
    );

    let output = runner::run(&params, &manifest, &env, protocol).unwrap_or_else(|error| {
        eprintln!("nagara_ecs_bench: {error}");
        std::process::exit(2);
    });

    match &params.csv {
        Some(path) => {
            write_csv(&output.raw, path).unwrap_or_else(|error| {
                eprintln!("nagara_ecs_bench: {error}");
                std::process::exit(2);
            });
            println!("CSV written to {path}");
        }
        None => print_table(&output.raw),
    }
    if let Some(path) = &params.derived {
        write_csv(&output.derived, path).unwrap_or_else(|error| {
            eprintln!("nagara_ecs_bench: {error}");
            std::process::exit(2);
        });
        println!("derived CSV written to {path}");
    }
}

fn list_workloads() {
    for family in families() {
        for name in names(Some(family)) {
            println!("{family}/{name}");
        }
    }
}

fn print_help() {
    println!(
        "nagara_ecs_bench — cross-framework Rust ECS benchmark suite\n\
         \n\
         --manifest <path>       matrix manifest (default matrix.toml)\n\
         --family <family>       creation | mutation | despawn | read | write | query | tracking | structural_iter | parallel | lookup\n\
         --workload <name>       one workload from the selected family\n\
         --entities <n>          entities per cell (default 100000)\n\
         --components <list>     comma-separated component arities, e.g. 1,2,4,8\n\
         --types <list>          type-count lane, e.g. 64,256,512,1024\n\
         --layout <layout>       dense | modular | sparse | random (fragmentation)\n\
                                grouped (despawn_all_entities with --types >= 3)\n\
         --density <0.0..=1.0>   fragmentation density (for read_fragmented*)\n\
         --protocol <profile>    gate (default) | probe\n\
         --arms <list>           comma-separated arm filter, e.g. nagara_ecs,hecs\n\
         --csv <path>            write raw per-round CSV\n\
         --derived <path>        write per-cell summary CSV\n\
         --core <n>              recorded pinned core (default from matrix.toml)\n\
         --list-workloads        print family/workload names\n\
         --print-pinned-core     print the manifest pinned core\n\
         --help, -h              show this help\n\
         \n\
         Examples:\n\
           nagara_ecs_bench --family mutation\n\
           nagara_ecs_bench --family read --workload read_components --components 2 --types 64\n\
           nagara_ecs_bench --family write --workload write_components --protocol probe\n"
    );
}
