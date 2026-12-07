#!/usr/bin/env python3
"""Cross-platform sweep runner for nagara_ecs_bench (Linux, macOS, Windows)."""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

ENTITIES = [1000, 10000, 100000]
FAMILIES = [
    "creation",
    "mutation",
    "despawn",
    "read",
    "write",
    "query",
    "tracking",
    "structural_iter",
    "lookup",
]
TYPES = "64,256,512,1024"
SINGLE_CORE_TYPE_LANES = [
    ("creation", "spawn_bundle"),
    ("despawn", "despawn_all_entities"),
    ("read", "read_components"),
    ("read", "read_components_block"),
    ("write", "write_components"),
    ("write", "write_components_block"),
]
PARALLEL_TYPE_LANES = ["par_write_heavy", "par_read_heavy"]


def binary_path() -> Path:
    exe = "nagara_ecs_bench.exe" if os.name == "nt" else "nagara_ecs_bench"
    return ROOT / "target" / "release" / exe


def run_step(cmd: list[str]) -> None:
    subprocess.run(cmd, cwd=ROOT, check=True)


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Run the full cross-framework sweep across Linux, macOS, and Windows."
    )
    parser.add_argument("--manifest", default="matrix.toml", help="Path to matrix manifest")
    parser.add_argument("--output-dir", default="results", help="Directory for sweep CSVs")
    parser.add_argument(
        "--protocol",
        choices=["gate", "probe"],
        default="gate",
        help="Sampling profile (default: gate)",
    )
    parser.add_argument(
        "--no-pin",
        action="store_true",
        help="Do not wrap runs with taskset even if available",
    )
    parser.add_argument(
        "--parallel-cores",
        default=os.environ.get("PARALLEL_CORES"),
        help=(
            "CPU set for parallel-family runs (taskset syntax, e.g. 0-3). "
            "Defaults to PARALLEL_CORES or 0-3 when the host has >=4 CPUs."
        ),
    )
    parser.add_argument(
        "--report",
        action="store_true",
        help="Generate Markdown/CSV summary report into <output-dir>/report after the sweep",
    )
    args = parser.parse_args()

    print("Building nagara_ecs_bench in release mode...", file=sys.stderr)
    run_step(["cargo", "build", "--release", "--bin", "nagara_ecs_bench"])

    bin_path = binary_path()
    core = subprocess.check_output(
        [str(bin_path), "--manifest", args.manifest, "--print-pinned-core"],
        cwd=ROOT,
        text=True,
    ).strip()

    taskset = None if args.no_pin else shutil.which("taskset")
    parallel_cores = args.parallel_cores
    if taskset and not parallel_cores:
        ncpu = os.cpu_count() or 1
        # Parallel cells use the library's full thread count. Restricting this
        # to physical cores (e.g. 0-3 on a 4C/8T host) starves 8 workers and
        # makes the comparison invalid.
        parallel_cores = f"0-{ncpu - 1}" if ncpu > 1 else "0"
    out_dir = Path(args.output_dir)
    if not out_dir.is_absolute():
        out_dir = ROOT / out_dir
    out_dir.mkdir(parents=True, exist_ok=True)

    jobs: list[tuple[int, str, str | None]] = []
    for n in ENTITIES:
        for fam in FAMILIES:
            jobs.append((n, fam, None))
    for n in ENTITIES:
        for fam, wl in SINGLE_CORE_TYPE_LANES:
            jobs.append((n, fam, wl))
    for n in ENTITIES:
        jobs.append((n, "parallel", None))
        for wl in PARALLEL_TYPE_LANES:
            jobs.append((n, "parallel", wl))

    total = len(jobs)
    for idx, (n, fam, wl) in enumerate(jobs, 1):
        label = f"N={n} {fam}"
        stem = f"sweep-{n}-{fam}"
        cmd = [
            str(bin_path),
            "--manifest",
            args.manifest,
            "--family",
            fam,
            "--entities",
            str(n),
            "--protocol",
            args.protocol,
        ]
        if wl is not None:
            label += f"/{wl} types={TYPES}"
            stem = f"sweep-{n}-t-{wl}"
            cmd.extend(["--workload", wl, "--components", "2", "--types", TYPES])

        if fam == "parallel":
            if taskset:
                label += f" cores={parallel_cores}"
                cmd = [taskset, "-c", parallel_cores, *cmd, "--core", core]
            else:
                label += " unpinned (taskset unavailable)"
        elif taskset:
            label += f" core={core}"
            cmd = [taskset, "-c", core, *cmd, "--core", core]
        else:
            label += " unpinned (taskset unavailable)"

        csv_path = out_dir / f"{stem}.csv"
        derived_path = out_dir / f"{stem}-derived.csv"
        cmd.extend(["--csv", str(csv_path), "--derived", str(derived_path)])

        print(f"[{idx}/{total}] {label}", file=sys.stderr)
        run_step(cmd)

    print(f"Completed {total} runs. CSVs written to {out_dir}", file=sys.stderr)

    if args.report:
        report_out = out_dir / "report"
        print(f"Generating report into {report_out}...", file=sys.stderr)
        run_step(
            [
                sys.executable,
                str(ROOT / "scripts" / "report.py"),
                str(out_dir),
                "--output",
                str(report_out),
            ]
        )


if __name__ == "__main__":
    main()
