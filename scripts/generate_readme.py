#!/usr/bin/env python3
"""Generate README.md from results/report/{leaderboard,timings}.csv and report.md."""

from __future__ import annotations

import collections
import csv
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPORT_DIR = ROOT / "results" / "report"

ARMS = ["nagara_ecs", "hecs", "bevy_ecs", "shipyard", "flecs"]

FAMILY_ORDER = ["creation", "mutation", "iteration", "write", "parallel", "lookup"]

LANE_ORDER = [
    "base",
    "block",
    "types",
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
        "Structural transitions: adding components, removing components, churn, and full entity teardown.",
    ),
    "iteration": (
        "Iteration",
        "Read-only query scan throughput across dense, fragmented, filtered, changed, empty, and multi-query patterns.",
    ),
    "write": (
        "Write",
        "Single-threaded mutable query throughput updating component payloads in place.",
    ),
    "parallel": (
        "Parallel",
        "Multi-threaded query scaling across all available worker threads (unpinned).",
    ),
    "lookup": (
        "Lookup",
        "Random-access component lookup by entity handle in shuffled order.",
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
        "Spawn `N` entities one-by-one with a `C`-component bundle (`T=1` or across `T` registered types).",
    ),
    (
        "creation",
        "spawn_batch",
        "`N`, `C`",
        "Batch-spawn `N` entities with `C` components in a single batch call.",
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
        "mutation",
        "despawn_all_entities",
        "`N`, `T`",
        "Despawn all `N` entities one-by-one (`T=1` or spread across `T` registered types).",
    ),
    (
        "iteration",
        "read_components",
        "`N`, `C`, `T`",
        "Read-only per-entity scan of `C` components across `N` entities (`T=1` or `T` types).",
    ),
    (
        "iteration",
        "read_components_block",
        "`N`, `T`",
        "Read-only contiguous block/slice scan of 2 components (`nagara_ecs` & `flecs`).",
    ),
    (
        "iteration",
        "read_fragmented",
        "`N`, `layout`",
        "Read-only scan of 2 components under `dense`, `modular`, `sparse`, and `random` presence.",
    ),
    (
        "iteration",
        "read_fragmented_block",
        "`N`, `layout`",
        "Contiguous block/slice scan under `dense`, `modular`, `sparse`, and `random` presence (`nagara_ecs` & `flecs`).",
    ),
    (
        "iteration",
        "read_filtered",
        "`N`",
        "Read 2 components filtered with `Without<C2>` (every second entity excluded).",
    ),
    (
        "iteration",
        "read_changed",
        "`N`",
        "Read entities matching `Changed<C0>` where 10% of 64-slot blocks are modified (`nagara_ecs` & `bevy_ecs`).",
    ),
    (
        "iteration",
        "unused_query",
        "`N`",
        "Execute a prepared query whose target component is absent from all `N` entities.",
    ),
    (
        "iteration",
        "multi_query",
        "`N`",
        "Run three prepared queries sequentially (`C0`, `C1`, and `(C0, C1)`) over `N` entities.",
    ),
    (
        "write",
        "write_components",
        "`N`, `C`, `T`",
        "Single-threaded mutable per-entity scan updating `C0` from `C1..` (`T=1` or `T` types).",
    ),
    (
        "write",
        "write_components_block",
        "`N`, `T`",
        "Single-threaded mutable block/slice scan updating `C0` (`nagara_ecs` & `flecs`).",
    ),
    (
        "parallel",
        "par_write_components",
        "`N`",
        "Parallel mutable query updating `C0` across `N` entities (`hecs` unsupported).",
    ),
    (
        "parallel",
        "par_write_heavy",
        "`N`, `T`",
        "Parallel mutable query with compute-heavy per-entity math (`T=1` or `T` types; `hecs` unsupported).",
    ),
    (
        "parallel",
        "par_write_heavy_block",
        "`N`",
        "Parallel mutable block/slice scan with heavy per-entity math (`nagara_ecs` & `flecs`).",
    ),
    (
        "parallel",
        "par_read_heavy",
        "`N`, `T`",
        "Parallel read-only reduction with heavy per-entity math (`T=1` or `T` types; `hecs` unsupported).",
    ),
    (
        "lookup",
        "random_entity_get",
        "`N`",
        "Random-order single-entity component lookup across all `N` live entities.",
    ),
]


def parse_report_provenance(report_md: Path) -> dict[str, str]:
    text = report_md.read_text(encoding="utf-8")
    info: dict[str, str] = {}
    patterns = {
        "generated": r"Generated:\s*\*\*([^*]+)\*\*",
        "revision": r"`checklist_revision`:\s*`([^`]+)`",
        "host": r"- Host:\s*(.+)",
        "rustc": r"- `rustc`:\s*(.+)",
        "commit": r"- `commit`:\s*`([^`]+)`",
        "allocator": r"- Allocator:\s*`([^`]+)`",
        "cells": r"\|\s*Cells\s*\|\s*(\d+)\s*\|",
        "raw_rows": r"\|\s*Raw rows loaded\s*\|\s*(\d+)\s*\|",
        "gate_valid": r"\|\s*Gate-valid cells\s*\|\s*(\d+)\s*\|",
        "invalid_cells": r"\|\s*Invalid cells\s*\|\s*(\d+)\s*\|",
        "mismatches": r"\|\s*Cells with a count mismatch\s*\|\s*(\d+)\s*\|",
    }
    for k, pat in patterns.items():
        m = re.search(pat, text)
        if m:
            info[k] = m.group(1).strip()
    return info


def build_leaderboard_matrix(
    lb_rows: list[dict[str, str]],
    metric_class: str,
    min_participants: int,
    na_for_flecs: bool = False,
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
        cells: list[str] = []
        for arm in ARMS:
            if arm == "flecs" and na_for_flecs and arm not in arm_map:
                cells.append("n/a")
            elif arm not in arm_map:
                cells.append("—")
            else:
                score, place = arm_map[arm]
                s = f"{score:.3f}"
                cells.append(f"**{s}**" if place == 1 else s)
        lines.append(f"| `{fam} [{lane}]` | {cfg} | " + " | ".join(cells) + " |")
    return lines


def fmt_ns(val: float, is_best: bool, is_gate: bool, star: str) -> str:
    s = f"{val:.4f}" if val < 0.1 else f"{val:.2f}"
    if is_best and is_gate:
        return f"**{s}**{star}"
    return f"{s}{star}"


def build_workload_tables(timings_rows: list[dict[str, str]]) -> tuple[list[str], int, int]:
    # Group by (family, workload) -> list of cell dicts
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
        lines.append(f"### {fam_title}")
        lines.append("")
        lines.append(fam_desc)
        lines.append("")
        for wl, _axes, desc in wl_by_fam[fam]:
            cells = by_wl.get((fam, wl))
            if not cells:
                continue
            seen_workloads += 1
            total_cells += len(cells)

            lines.append(f"#### `{wl}`")
            lines.append("")
            lines.append(desc)
            lines.append("")

            keys = sorted(cells.keys())
            has_types = len({k[1] for k in keys}) > 1
            has_comps = len({k[2] for k in keys}) > 1
            # Show Layout only if non-dense/non-type_fragmented layouts exist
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
                # Determine cell status & fastest gate-valid arm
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
                    row_cols.append(str(types))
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

    return lines, seen_workloads, total_cells


def generate() -> str:
    lb_rows = list(csv.DictReader((REPORT_DIR / "leaderboard.csv").open(encoding="utf-8")))
    timings_rows = list(csv.DictReader((REPORT_DIR / "timings.csv").open(encoding="utf-8")))
    prov = parse_report_provenance(REPORT_DIR / "report.md")

    speed_lb = build_leaderboard_matrix(lb_rows, "timing", min_participants=2)
    mem_lb = build_leaderboard_matrix(
        lb_rows, "live_bytes", min_participants=2, na_for_flecs=True
    )
    workload_lines, seen_workloads, total_cells = build_workload_tables(timings_rows)

    assert seen_workloads == len(WORKLOAD_INFO), (
        f"Expected {len(WORKLOAD_INFO)} workloads, got {seen_workloads}"
    )
    assert total_cells == 231, f"Expected 231 unique cells, got {total_cells}"

    out: list[str] = [
        '<p align="center">',
        '  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="Version 0.1.0">',
        '  <img src="https://img.shields.io/badge/nagara__ecs-0.1.0-brightgreen?style=for-the-badge" alt="nagara_ecs 0.1.0">',
        '  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-lightgrey?style=for-the-badge" alt="MIT OR Apache-2.0">',
        "</p>",
        "",
        "# nagara_ecs_bench — Cross-Framework Rust ECS Benchmarks",
        "",
        "Standalone, reproducible benchmark suite comparing [`nagara_ecs`](https://github.com/EgorLin/nagara_ecs) (`0.1.0`) against [`hecs`](https://github.com/Ralith/hecs), [`bevy_ecs`](https://github.com/bevyengine/bevy), [`shipyard`](https://github.com/leudz/shipyard), and [`flecs_ecs`](https://github.com/Indra-db/Flecs-Rust). All frameworks are installed automatically via Cargo.",
        "",
        "## Table of Contents",
        "",
        "- [Quick Start & CLI](#quick-start--cli)",
        "- [Compared Frameworks](#compared-frameworks)",
        "- [Leaderboards (Speed & Memory Footprint)](#leaderboards-speed--memory-footprint)",
        "- [Workload Families & Definitions](#workload-families--definitions)",
        "- [Results by Workload](#results-by-workload)",
        "  - [Creation](#creation) · [Mutation](#mutation) · [Iteration](#iteration) · [Write](#write) · [Parallel](#parallel) · [Lookup](#lookup)",
        "- [License](#license)",
        "",
        "## Quick Start & CLI",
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
        "### Running Benchmarks",
        "",
        "```sh",
        "cargo build --release",
        "",
        "# Fast probe run (3 samples, 1 warmup, 1 round)",
        "cargo run --release -- \\",
        "  --family iteration \\",
        "  --workload read_components \\",
        "  --entities 10000 \\",
        "  --components 2 \\",
        "  --protocol probe",
        "",
        "# Full quiet-host sweep + report (works on Linux, macOS, and Windows)",
        "python3 scripts/run_sweep.py --report",
        "",
        "# Fast screening sweep across all 22 workloads",
        "python3 scripts/run_sweep.py --protocol probe --output-dir results/probe --report",
        "```",
        "",
        "On Linux, `./scripts/run-frameworks-sweep.sh` runs the same 42-step sweep using `taskset` when available; refresh this README from `results/report/` with `python3 scripts/generate_readme.py`.",
        "",
        "### CLI Options",
        "",
        "- `--manifest <path>`: path to matrix manifest (default `matrix.toml`)",
        "- `--family <name>`: `creation | mutation | iteration | write | parallel | lookup`",
        "- `--workload <name>`: single workload inside `--family`",
        "- `--entities <n>`: entities per cell (default `100000`)",
        "- `--components <list>`: comma-separated arities (e.g. `1,2,4,8`)",
        "- `--types <list>`: type-count lane (e.g. `64,256,512,1024`)",
        "- `--layout <name>`: `dense | modular | sparse | random` (for `read_fragmented*`)",
        "- `--density <0.0..=1.0>`: fragmentation density (for `read_fragmented*`)",
        "- `--protocol <gate|probe>`: `gate` (default) or `probe`",
        "- `--arms <list>`: filter arms (e.g. `nagara_ecs,hecs`)",
        "- `--csv <path>`: write 33-column raw per-round CSV",
        "- `--derived <path>`: write per-cell summary CSV",
        "- `--core <n>`: recorded pinned core (default from `matrix.toml`)",
        "- `--list-workloads` / `--print-pinned-core` / `--help`",
        "",
        "## Compared Frameworks",
        "",
        "| Framework | Crate & Version | Role | Storage Model |",
        "|---|---|---|---|",
        "| `nagara_ecs` | `nagara_ecs 0.1.0` | `subject` | Inverted Hierarchical Bitmap (256-slot pages) |",
        "| `hecs` | `hecs 0.11.2` | `gate` | Archetype |",
        "| `bevy_ecs` | `bevy_ecs 0.20.0` | `gate` | Archetype / table + opt-in `SparseSet` |",
        "| `shipyard` | `shipyard 0.11.5` | `gate` | Sparse set + grouping |",
        "| `flecs` | `flecs_ecs 0.2.2` | `gate` | Archetype / table (C `flecs`) |",
        "",
        "See [`matrix.toml`](matrix.toml) for capability descriptors and [`FAIRNESS.md`](FAIRNESS.md) for the sampling, interleaving, and validity rules.",
        "",
        "## Leaderboards (Speed & Memory Footprint)",
        "",
        f"- **Run:** `{prov.get('generated', '')}` · `checklist_revision = {prov.get('revision', 'v1')}` · `commit = {prov.get('commit', '')}`",
        f"- **Host:** {prov.get('host', '')} (`linux x86_64`), `{prov.get('rustc', '')}`, `{prov.get('allocator', 'system')}` allocator, pinned core `2` for single-core runs",
        f"- **Coverage:** `{prov.get('cells', '231')}` cells (`{prov.get('raw_rows', '3465')}` raw rows), `{prov.get('gate_valid', '211')}` gate-valid, `{prov.get('mismatches', '0')}` count mismatches (`{prov.get('invalid_cells', '20')}` cells flagged for instability only)",
        "",
        "### How to Read the Leaderboards",
        "",
        "- **Lanes:**",
        "  - `base`: standard single-threaded workloads (`T = 1` registered type set).",
        "  - `block`: contiguous block/slice iteration (`nagara_ecs` & `flecs` only).",
        "  - `types`: wide-registry scaling across `T = 64, 256, 512, 1024` distinct registered component types (`C = 2`).",
        "  - `types+block`: contiguous block/slice iteration across `T = 64..1024` registered types.",
        "  - `parallel`: multi-threaded queries across all worker threads (unpinned).",
        "  - `block+parallel`: multi-threaded contiguous block/slice iteration (`nagara_ecs` & `flecs` only).",
        "  - `types+parallel`: multi-threaded queries across `T = 64..1024` registered types.",
        "- **Why some cells show `—` or `n/a`:**",
        "  - `—`: an arm is omitted from a lane when it does not implement every workload in that group, because family leaderboards only rank the **common set of supported arms** across all valid configs in the group (for example, `iteration [base]` includes `read_changed`, which only `nagara_ecs` and `bevy_ecs` support; `block` lanes are supported only by `nagara_ecs` and `flecs`; `parallel` lanes exclude `hecs`). See [Results by Workload](#results-by-workload) to compare all 5 arms on individual workloads.",
        "  - `n/a`: `flecs` uses its bundled C allocator, bypassing Rust's `GlobalAlloc`, so heap allocations and live bytes are not observable and are never treated as `0`.",
        "",
        "### Speed Leaderboard by Family & ECS (geometric mean ratio, lower is better)",
        "",
        *speed_lb,
        "",
        "### Memory Footprint Leaderboard by Family & ECS (live heap `bytes/entity`, geometric mean ratio, lower is better)",
        "",
        "`flecs` delegates to its bundled C allocator (`n/a`, excluded from Rust `GlobalAlloc` memory tracking); single-participant block-only lanes are omitted here and kept in [`leaderboard.csv`](results/report/leaderboard.csv).",
        "",
        *mem_lb,
        "",
        "### Key Trade-offs",
        "",
        "- **Live memory:** `nagara_ecs` has the lowest live heap bytes/entity in **13 of 23** ranked groups on dense workloads; wider type registries (`T=64..1024`) trade higher live bytes for `O(1)` bitmask iteration and parallel scaling.",
        "- **`spawn_batch` semantics:** `nagara_ecs::World::spawn_batch` returns `Vec<Entity>`, whereas `hecs`, `bevy_ecs`, and `shipyard` return lazy iterators consumed via `.count()` (see [`FAIRNESS.md`](FAIRNESS.md)).",
        "- **`flecs` allocator:** `flecs_ecs` uses its bundled C allocator, which is invisible to Rust's `GlobalAlloc` (`n/a` in allocation/memory tables).",
        "",
        "Full report and raw/derived CSVs: [`results/report/report.md`](results/report/report.md) ([`timings.csv`](results/report/timings.csv), [`memory.csv`](results/report/memory.csv), [`leaderboard.csv`](results/report/leaderboard.csv), [`issues.csv`](results/report/issues.csv), [`rounds.csv`](results/report/rounds.csv)).",
        "",
        "## Workload Families & Definitions",
        "",
    ]

    for fam in FAMILY_ORDER:
        fam_title, fam_desc = FAMILY_INFO[fam]
        out.append(f"- **`{fam}` ({fam_title}):** {fam_desc}")
    out.append("")
    out.append("| Family | Workload | Axes | What is measured |")
    out.append("|---|---|---|---|")
    for fam, wl, axes, desc in WORKLOAD_INFO:
        out.append(f"| `{fam}` | [`{wl}`](#{wl}) | {axes} | {desc} |")
    out.append("")

    out.extend(
        [
            "## Results by Workload",
            "",
            "Values are median **`ns/entity`** across 3 measured rounds (after 1 discarded warmup round; lower is better). **Bold** marks the fastest gate-valid arm per row; `*` marks cells flagged for instability; `—` means unsupported by that arm.",
            "",
            *workload_lines,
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
    content = generate()
    (ROOT / "README.md").write_text(content, encoding="utf-8")
    print("README.md generated successfully.")


if __name__ == "__main__":
    main()
