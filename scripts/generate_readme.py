#!/usr/bin/env python3
"""Generate README.md and SVG leaderboard charts from results/report/."""

from __future__ import annotations

import collections
import csv
import re
from pathlib import Path

import generate_charts

ROOT = Path(__file__).resolve().parents[1]
REPORT_DIR = ROOT / "results" / "report"

ARMS = ["nagara_ecs", "hecs", "bevy_ecs", "shipyard", "flecs"]

FAMILY_ORDER = [
    "creation",
    "mutation",
    "despawn",
    "read",
    "write",
    "query",
    "tracking",
    "structural_iter",
    "parallel",
    "lookup",
]

LANE_ORDER = [
    "base",
    "block",
    "types",
    "types+grouped",
    "types+block",
    "parallel",
    "block+parallel",
    "types+parallel",
]

FAMILY_INFO: dict[str, tuple[str, str]] = {
    "creation": (
        "Creation",
        "Entity allocation and initial component population from an empty world.",
    ),
    "mutation": (
        "Mutation",
        "Per-entity structural transitions: adding and removing components.",
    ),
    "despawn": (
        "Despawn",
        "Full-world and filtered entity teardown.",
    ),
    "read": (
        "Read",
        "Linear read-only component scan throughput across dense and wide-type worlds.",
    ),
    "write": (
        "Write",
        "Single-threaded mutable query throughput updating component payloads in place.",
    ),
    "query": (
        "Query",
        "Selective, fragmented, optional, multi-query, and empty-match traversal patterns.",
    ),
    "tracking": (
        "Tracking",
        "Opt-in change-detection query filtering (`Changed<T>`).",
    ),
    "structural_iter": (
        "Structural Iteration",
        "Iterating entities while performing mid-loop structural mutations (`despawn`).",
    ),
    "parallel": (
        "Parallel",
        "Multi-threaded query scaling across all available worker threads (unpinned).",
    ),
    "lookup": (
        "Lookup",
        "Random-access component read and write by entity handle in shuffled order.",
    ),
}

WORKLOAD_INFO: list[tuple[str, str, str, str]] = [
    (
        "creation",
        "spawn_empty",
        "`N`",
        "Spawn `N` empty entities with zero components.",
    ),
    (
        "creation",
        "spawn_bundle",
        "`N`, `C`, `T`",
        "Spawn `N` entities one-by-one with a `C`-component bundle (standard or across `T` registered types).",
    ),
    (
        "creation",
        "spawn_batch",
        "`N`, `C`",
        "Batch-spawn `N` entities with `C` components in a single batch call.",
    ),
    (
        "creation",
        "spawn_mixed",
        "`N`",
        "Spawn `N` entities rotating 4 distinct component shapes (`(C0, C1)`, `(C0, C1, C2)`, `(C0, C2, C3)`, `(C0..C3)`).",
    ),
    (
        "mutation",
        "add_components",
        "`N`, `C`",
        "Add `C` components one-by-one to `N` existing empty entities.",
    ),
    (
        "mutation",
        "remove_components",
        "`N`, `C`",
        "Remove `C` components one-by-one from `N` entities.",
    ),
    (
        "mutation",
        "add_remove_c2",
        "`N`",
        "Add `C1` then remove `C1` on `N` entities carrying `C0` (structural churn).",
    ),
    (
        "despawn",
        "despawn_all_entities",
        "`N`, `T`, layout",
        "Despawn all `N` entities one ID at a time. The type-count lane supports the default round-robin fixture and [`--layout grouped`](FAIRNESS.md#wide-despawn_all_entities-layouts).",
    ),
    (
        "despawn",
        "despawn_filtered_50pct",
        "`N`",
        "Despawn the 50% of entities carrying `C2` (`Query::despawn_batch` on `nagara_ecs`, ID-collect or `defer` on comparators).",
    ),
    (
        "read",
        "read_components",
        "`N`, `C`, `T`",
        "Read-only per-entity scan of `C` components across `N` entities (standard or `T` types).",
    ),
    (
        "read",
        "read_components_block",
        "`N`, `T`",
        "Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`).",
    ),
    (
        "write",
        "write_components",
        "`N`, `C`, `T`",
        "Mutable per-entity scan updating `C0` in place (`a.0[0] += ...`).",
    ),
    (
        "write",
        "write_components_block",
        "`N`, `T`",
        "Mutable contiguous block/slice scan updating `C0` (`nagara_ecs` & `flecs`).",
    ),
    (
        "query",
        "read_fragmented",
        "`N`, `layout`",
        "Read-only scan of 2 components under `dense`, `modular`, `sparse`, and `random` presence.",
    ),
    (
        "query",
        "read_fragmented_block",
        "`N`, `layout`",
        "Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`).",
    ),
    (
        "query",
        "read_filtered",
        "`N`",
        "Read-only scan of `(C0, C1)` excluding entities carrying `C2` (50% decoy).",
    ),
    (
        "query",
        "read_optional",
        "`N`",
        "Read-only scan of `(C0, Option<&C1>)` where `C1` is present on 50% of entities.",
    ),
    (
        "query",
        "unused_query",
        "`N`",
        "Prepared query matching 0 entities (`C0` with absent `C7`) over `N` live entities.",
    ),
    (
        "query",
        "multi_query",
        "`N`",
        "Three sequential queries per pass (`C0`, `C1`, and `(C0, C1)`) over `N` entities.",
    ),
    (
        "tracking",
        "read_changed",
        "`N`",
        "Read-only scan filtered by `Changed<C0>` with 10% of 64-slot blocks modified.",
    ),
    (
        "structural_iter",
        "iter_despawn_10pct",
        "`N`",
        "Iterate `(C0, C1)`, despawning 10% of matching entities and mutating survivors (`Query::entities` on `nagara_ecs`).",
    ),
    (
        "structural_iter",
        "update_and_reap",
        "`N`",
        "Same update and despawn workload using `Query::retain_mut` on `nagara_ecs`. See [methodology and run command](FAIRNESS.md#running-update_and_reap).",
    ),
    (
        "parallel",
        "par_write_components",
        "`N`",
        "Multi-threaded mutable update of `(C0, C1)` across all worker threads.",
    ),
    (
        "parallel",
        "par_write_heavy",
        "`N`, `T`",
        "Multi-threaded compute-heavy mutable update across `N` entities.",
    ),
    (
        "parallel",
        "par_write_heavy_block",
        "`N`",
        "Multi-threaded compute-heavy contiguous block write (`nagara_ecs` & `flecs`).",
    ),
    (
        "parallel",
        "par_read_heavy",
        "`N`, `T`",
        "Multi-threaded compute-heavy read reduction across `N` entities.",
    ),
    (
        "lookup",
        "random_entity_get",
        "`N`",
        "Random-access `C0` read by `Entity` handle in deterministic shuffled order.",
    ),
    (
        "lookup",
        "random_entity_write",
        "`N`",
        "Random-access `C0` mutable update by `Entity` handle in deterministic shuffled order.",
    ),
]


def parse_report_provenance(path: Path) -> dict[str, str]:
    text = path.read_text(encoding="utf-8")
    info: dict[str, str] = {}
    patterns = {
        "host": r"- Host:\s*(.+)",
        "rustc": r"- `rustc`:\s*(.+)",
        "allocator": r"- Allocator:\s*`([^`]+)`",
        "cells": r"\|\s*Cells\s*\|\s*(\d+)\s*\|",
        "raw_rows": r"\|\s*Raw rows loaded\s*\|\s*(\d+)\s*\|",
        "gate_valid": r"\|\s*Gate-valid cells\s*\|\s*(\d+)\s*\|",
        "mismatches": r"\|\s*Cells with a count mismatch\s*\|\s*(\d+)\s*\|",
        "invalid_cells": r"\|\s*Invalid cells\s*\|\s*(\d+)\s*\|",
    }
    for k, pat in patterns.items():
        m = re.search(pat, text)
        if m:
            info[k] = m.group(1).strip()
    return info


def build_leaderboard_matrix(
    lb_rows: list[dict[str, str]],
    metric_class: str,
    min_participants: int = 2,
) -> list[str]:
    grouped: dict[tuple[str, str], dict[str, tuple[float, int]]] = collections.defaultdict(dict)
    configs_map: dict[tuple[str, str], int] = {}

    for r in lb_rows:
        if r["group_level"] != "family" or r["metric_class"] != metric_class:
            continue
        if int(r["participant_count"]) < min_participants:
            continue
        fam = r["family"]
        lane = r["lane"]
        grouped[(fam, lane)][r["arm"]] = (float(r["score"]), int(r["place"]))
        configs_map[(fam, lane)] = int(r["ranked_config_count"])

    # Ensure unmeasured families appear as clean placeholder rows (`—`)
    for fam in FAMILY_ORDER:
        if not any(f == fam for f, _ in grouped):
            configs_map[(fam, "base")] = 0
            grouped[(fam, "base")] = {}

    def sort_key(item: tuple[str, str]) -> tuple[int, int]:
        fam, lane = item
        fi = FAMILY_ORDER.index(fam) if fam in FAMILY_ORDER else 99
        li = LANE_ORDER.index(lane) if lane in LANE_ORDER else 99
        return (fi, li)

    lines = [
        "| Family / Lane | Configs | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |",
        "|---|---:|---:|---:|---:|---:|---:|",
    ]
    for fam, lane in sorted(grouped, key=sort_key):
        arm_map = grouped[(fam, lane)]
        cfg = configs_map[(fam, lane)]
        cfg_str = str(cfg) if cfg > 0 else "—"
        cells: list[str] = []
        for arm in ARMS:
            if not arm_map:
                cells.append("—")
            elif arm not in arm_map:
                cells.append("—")
            else:
                score, place = arm_map[arm]
                s = f"{score:.3f}"
                cells.append(f"**{s}**" if place == 1 else s)
        lines.append(f"| `{fam} [{lane}]` | {cfg_str} | " + " | ".join(cells) + " |")
    return lines


def fmt_ns(val: float, is_best: bool, is_gate: bool, star: str) -> str:
    s = f"{val:.4f}" if val < 0.1 else f"{val:.2f}"
    if is_best and is_gate:
        return f"**{s}**{star}"
    return f"{s}{star}"


def build_workload_tables(timings_rows: list[dict[str, str]]) -> tuple[list[str], int, int]:
    by_wl: dict[tuple[str, str], dict[tuple[int, int, int, str], dict[str, tuple[str, str, str]]]] = (
        collections.defaultdict(lambda: collections.defaultdict(dict))
    )
    for r in timings_rows:
        key = (r["family"], r["workload"])
        cell_key = (
            int(r["entities"]),
            int(r["types"]),
            int(r["components"]),
            r["layout"],
        )
        by_wl[key][cell_key][r["arm"]] = (
            r["ns_entity_in_world_median"],
            r["arm_status"],
            r["cell_status"],
        )

    lines: list[str] = []
    total_cells = 0
    seen_workloads = 0

    wl_by_fam: dict[str, list[tuple[str, str, str]]] = collections.defaultdict(list)
    for fam, wl, axes, desc in WORKLOAD_INFO:
        wl_by_fam[fam].append((wl, axes, desc))

    for fam in FAMILY_ORDER:
        fam_title, fam_desc = FAMILY_INFO[fam]
        wl_codes = ", ".join(f"<code>{wl}</code>" for wl, _, _ in wl_by_fam[fam])
        lines.append("<details>")
        lines.append(f"<summary><strong>{fam_title}</strong> — {wl_codes}</summary>")
        lines.append("")
        lines.append(fam_desc)
        lines.append("")
        n_wl = len(wl_by_fam[fam])
        wl_noun = "workload" if n_wl == 1 else "workloads"
        lines.append(f"![{fam_title} Benchmarks](assets/charts/family_{fam}.svg)")
        lines.append("")
        lines.append("<details>")
        lines.append(f"<summary>View exact ns/entity tables ({n_wl} {wl_noun})</summary>")
        lines.append("")
        for wl, _axes, desc in wl_by_fam[fam]:
            cells = by_wl.get((fam, wl))
            seen_workloads += 1
            lines.append(f"#### `{wl}`")
            lines.append("")
            lines.append(desc)
            lines.append("")

            if not cells:
                lines.append("| Status | `nagara_ecs` | `hecs` | `bevy_ecs` | `shipyard` | `flecs` |")
                lines.append("|---|---:|---:|---:|---:|---:|")
                lines.append("| pending sweep | — | — | — | — | — |")
                lines.append("")
                continue

            total_cells += len(cells)
            keys = sorted(cells.keys())
            has_types = len({k[1] for k in keys}) > 1 or any(k[3] == "grouped" for k in keys)
            has_comps = len({k[2] for k in keys}) > 1
            has_layout = any(k[3] not in ("dense", "type_fragmented") for k in keys)

            headers = ["Entities"]
            aligns = ["---:"]
            if has_types:
                headers.append("Types (`T`)")
                aligns.append("---:")
            if has_comps:
                headers.append("Components (`C`)")
                aligns.append("---:")
            if has_layout:
                headers.append("Layout")
                aligns.append("---")
            for a in ARMS:
                headers.append(f"`{a}`")
                aligns.append("---:")

            lines.append("| " + " | ".join(headers) + " |")
            lines.append("|" + "|".join(aligns) + "|")

            for ck in keys:
                entities, types, comps, layout = ck
                arm_data = cells[ck]
                is_gate = all(
                    st in ("gate", "unsupported") for _, st, _ in arm_data.values()
                ) and any(cs == "gate" for _, _, cs in arm_data.values())
                numeric: dict[str, float] = {}
                for a in ARMS:
                    v_str, st, _ = arm_data.get(a, ("", "unsupported", ""))
                    if v_str:
                        numeric[a] = float(v_str)
                min_val = min(numeric.values()) if numeric else None

                row_cols = [f"{entities:,}"]
                if has_types:
                    row_cols.append("—" if types == 1 else str(types))
                if has_comps:
                    row_cols.append(str(comps))
                if has_layout:
                    row_cols.append(f"`{layout}`")

                for a in ARMS:
                    v_str, st, _ = arm_data.get(a, ("", "unsupported", ""))
                    if not v_str:
                        row_cols.append("—")
                    else:
                        v = float(v_str)
                        is_best = min_val is not None and abs(v - min_val) <= 1e-12
                        star = "*" if st != "gate" else ""
                        row_cols.append(fmt_ns(v, is_best, is_gate, star))

                lines.append("| " + " | ".join(row_cols) + " |")
            lines.append("")

        lines.append("</details>")
        lines.append("")
        lines.append("</details>")
        lines.append("")

    return lines, seen_workloads, total_cells


def generate() -> str:
    lb_rows = list(csv.DictReader((REPORT_DIR / "leaderboard.csv").open(encoding="utf-8")))
    timings_rows = list(csv.DictReader((REPORT_DIR / "timings.csv").open(encoding="utf-8")))
    prov = parse_report_provenance(REPORT_DIR / "report.md")

    speed_lb = build_leaderboard_matrix(lb_rows, "timing", min_participants=2)
    mem_lb = build_leaderboard_matrix(
        lb_rows, "live_bytes", min_participants=2
    )
    workload_lines, _seen_workloads, _total_cells = build_workload_tables(timings_rows)
    measured_versions = sorted({
        r["arm_version"]
        for r in timings_rows
        if r["arm"] == "nagara_ecs" and r["arm_version"] and r["ns_entity_in_world_median"]
    })
    measured_label = ", ".join(f"`{version}`" for version in measured_versions)

    out: list[str] = [
        '<p align="center">',
        '  <img src="https://img.shields.io/badge/version-0.2.0-blue?style=for-the-badge" alt="Version 0.2.0">',
        '  <img src="https://img.shields.io/badge/nagara__ecs-0.2.1-brightgreen?style=for-the-badge" alt="nagara_ecs 0.2.1">',
        '  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-lightgrey?style=for-the-badge" alt="MIT OR Apache-2.0">',
        "</p>",
        "",
        "# nagara_ecs_bench — Cross-Framework Rust ECS Benchmarks",
        "",
        "Standalone, reproducible benchmark suite comparing [`nagara_ecs`](https://github.com/EgorLin/nagara_ecs) (`0.2.1`) against [`hecs`](https://github.com/Ralith/hecs), [`bevy_ecs`](https://github.com/bevyengine/bevy), [`shipyard`](https://github.com/leudz/shipyard), and [`flecs_ecs`](https://github.com/Indra-db/Flecs-Rust). All frameworks are installed automatically via Cargo.",
        "",
        "[Leaderboards](#leaderboards) · [Results by Workload](#results-by-workload) · [Running Benchmarks](#running-benchmarks) · [Methodology](FAIRNESS.md)",
        "",
        "## Compared Frameworks",
        "",
        "| Framework | Crate & Version | Role | Storage Model |",
        "|---|---|---|---|",
        "| `nagara_ecs` | `nagara_ecs 0.2.1` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |",
        "| `hecs` | `hecs 0.11.2` | `gate` | Archetype |",
        "| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |",
        "| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |",
        "| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C `flecs`) |",
        "",
        "See [`matrix.toml`](matrix.toml) for capability descriptors and [`FAIRNESS.md`](FAIRNESS.md) for the sampling, interleaving, and validity rules.",
        "",
        "## Leaderboards",
        "",
        *(
            [f"The results below use `nagara_ecs` {measured_label}. See [result provenance](results/README.md).", ""]
            if measured_versions else []
        ),
        f"- **Host:** {prov.get('host', '')} (`linux x86_64`), `{prov.get('rustc', '')}`, `{prov.get('allocator', 'system')}` allocator, pinned core `2` for single-core runs",
        f"- **Coverage:** `{prov.get('cells', '0')}` measured cells (`{prov.get('raw_rows', '0')}` raw rows), `{prov.get('gate_valid', '0')}` gate-valid, `{prov.get('mismatches', '0')}` count mismatches (`{prov.get('invalid_cells', '0')}` cells flagged for instability only)",
        "",
        "Lower is better (`1.00` = fastest / smallest); visual bars are capped at `6x`; `—` means unsupported.",
        "",
        "### Speed Leaderboard",
        "",
        "![Speed Leaderboard](assets/charts/speed_leaderboard.svg)",
        "",
        "<details>",
        "<summary>View Speed Leaderboard table (geometric mean ratio)</summary>",
        "",
        *speed_lb,
        "",
        "</details>",
        "",
        "### Memory Footprint Leaderboard",
        "",
        "![Memory Footprint Leaderboard](assets/charts/memory_leaderboard.svg)",
        "",
        "<details>",
        "<summary>View Memory Footprint table (live heap bytes/entity)</summary>",
        "",
        *mem_lb,
        "",
        "</details>",
        "",
        "<details>",
        "<summary>How to read lanes, symbols &amp; trade-offs</summary>",
        "",
        "- **Lanes:**",
        "  - `base`: standard single-threaded workloads (`C` component types in a single dense/sparse archetype; `—` in `Types (T)` means standard lane).",
        "  - `block`: contiguous block/slice iteration (`nagara_ecs` & `flecs` only).",
        "  - `types`: wide-registry scaling across `T = 64, 256, 512, 1024` distinct registered component types (`C = 2`).",
        "  - `types+block`: contiguous block/slice iteration across `T = 64..1024` registered types.",
        "  - `parallel`: multi-threaded queries across all worker threads (unpinned).",
        "  - `block+parallel`: multi-threaded contiguous block/slice iteration (`nagara_ecs` & `flecs` only).",
        "  - `types+parallel`: multi-threaded queries across `T = 64..1024` registered types.",
        "  - `types+grouped`: one-ID-at-a-time despawn after spawning entities grouped by component set.",
        "- **Live memory:** `nagara_ecs` achieves the lowest live heap bytes/entity across dense workloads; wider type registries (`T=64..1024`) trade higher live bytes for `O(1)` bitmask iteration and parallel scaling.",
        "- **`flecs` allocator:** `flecs_ecs` C allocations are routed through `ecs_os_api` into `CountingAllocator` with exact requested-byte accounting (excluding internal size headers). `flecs_ecs::World::new()` with default features initializes ~1.81 MB of built-in C modules/metadata per world, which dominates `live_bytes/entity` at `N=1,000` and amortizes at `N=100,000`.",
        "- **Full CSVs:** [`results/report/report.md`](results/report/report.md) ([`timings.csv`](results/report/timings.csv), [`memory.csv`](results/report/memory.csv), [`leaderboard.csv`](results/report/leaderboard.csv), [`issues.csv`](results/report/issues.csv), [`rounds.csv`](results/report/rounds.csv)).",
        "",
        "</details>",
        "",
        "## Results by Workload",
        "",
        "Values are median **`ns/entity`** across 3 measured rounds (after 1 discarded warmup round; lower is better). **Bold** marks the fastest gate-valid arm per row; `*` marks cells flagged for instability; `—` means unsupported.",
        "",
        *workload_lines,
        "## Running Benchmarks",
        "",
        "```sh",
        "cargo build --release",
        "",
        "# Fast probe run (3 samples, 1 warmup, 1 round)",
        "cargo run --release -- --family read --workload read_components --entities 10000 --components 2 --protocol probe",
        "",
        "# Full quiet-host sweep + report (Linux, macOS, Windows)",
        "python3 scripts/run_sweep.py --report",
        "",
        "# Refresh README and SVG charts from results/report/",
        "python3 scripts/generate_readme.py",
        "```",
        "",
        "<details>",
        "<summary>Prerequisites &amp; CLI options</summary>",
        "",
        "### Prerequisites",
        "",
        "- **Rust toolchain `1.95+`** (`rustup update stable`) and **Python 3** (for sweep & report scripts).",
        "- **C compiler + `libclang`** (required by `flecs_ecs_sys` / `bindgen`):",
        "  - **Debian / Ubuntu:** `sudo apt install build-essential clang libclang-dev`",
        "  - **Fedora:** `sudo dnf install clang clang-devel`",
        "  - **macOS:** `xcode-select --install`",
        "  - **Windows:** Visual Studio C++ Build Tools + LLVM (with `LIBCLANG_PATH` set to the LLVM `bin` directory)",
        "",
        "### CLI Options",
        "",
        "- `--manifest <path>`: path to matrix manifest (default `matrix.toml`)",
        f"- `--family <name>`: `{' | '.join(FAMILY_ORDER)}`",
        "- `--workload <name>`: single workload inside `--family`",
        "- `--entities <n>`: entities per cell (default `100000`)",
        "- `--components <list>`: comma-separated arities (e.g. `1,2,4,8`)",
        "- `--types <list>`: type-count lane (e.g. `64,256,512,1024`)",
        "- `--layout <name>`: `dense | modular | sparse | random` (for `read_fragmented*`), or `grouped` (for `despawn_all_entities` with `--types >= 3`)",
        "- `--density <0.0..=1.0>`: fragmentation density (for `read_fragmented*`)",
        "- `--protocol <gate|probe>`: `gate` (default) or `probe`",
        "- `--arms <list>`: filter arms (e.g. `nagara_ecs,hecs`)",
        "- `--csv <path>`: write 33-column raw per-round CSV",
        "- `--derived <path>`: write per-cell summary CSV",
        "- `--core <n>`: recorded pinned core (default from `matrix.toml`)",
        "- `--list-workloads` / `--print-pinned-core` / `--help`",
        "",
        "</details>",
        "",
        "<details>",
        f"<summary>Workload definitions ({len(WORKLOAD_INFO)} workloads across {len(FAMILY_ORDER)} families)</summary>",
        "",
    ]

    for fam in FAMILY_ORDER:
        fam_title, fam_desc = FAMILY_INFO[fam]
        out.append(f"- **`{fam}` ({fam_title}):** {fam_desc}")
    out.append("")
    out.append("| Family | Workload | Axes | What is measured |")
    out.append("|---|---|---|---|")
    for fam, wl, axes, desc in WORKLOAD_INFO:
        out.append(f"| `{fam}` | `{wl}` | {axes} | {desc} |")
    out.extend(
        [
            "",
            "</details>",
            "",
            "## License",
            "",
            "Dual-licensed under either of:",
            "",
            "- MIT License ([LICENSE-MIT](LICENSE-MIT))",
            "- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))",
            "",
            "at your option.",
            "",
        ]
    )
    return "\n".join(out)


def main() -> None:
    generate_charts.generate_all()
    content = generate()
    (ROOT / "README.md").write_text(content, encoding="utf-8")
    print("README.md and SVG charts generated successfully.")


if __name__ == "__main__":
    main()
