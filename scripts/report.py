#!/usr/bin/env python3
"""Build descriptive reports from raw `nagara_ecs_bench` sweep CSVs.

The harness owns measurement; this script only reads raw round rows.  It never
reads or writes ``*-derived.csv`` files and never runs a benchmark.  Inputs are
raw CSVs from a single host/revision/commit/allocator; mixed provenance is
rejected instead of silently ranked together.

Example:
    python3 scripts/report.py results \
        --output results/frameworks-sweep-report
"""

from __future__ import annotations

import argparse
import csv
import datetime as _dt
import math
import statistics
import sys
from collections import Counter, defaultdict
from pathlib import Path

CELL_FIELDS = (
    "family",
    "workload",
    "entities",
    "components",
    "types",
    "layout",
)

PROVENANCE_FIELDS = (
    "checklist_revision",
    "host",
    "rustc",
    "commit",
    "allocator",
)

REQUIRED_FIELDS = set(
    CELL_FIELDS
    + (
        "arm",
        "arm_version",
        "role",
        "round",
        "samples",
        "warmup",
        "ns_op",
        "ns_entity",
        "cv",
        "ratio",
        "allocs_op",
        "bytes_op",
        "setup_allocs",
        "setup_bytes",
        "live_bytes_entity",
        "peak_bytes_entity",
        "after_drop_bytes",
        "allocs_observable",
        "protocol",
        "validity",
        "note",
    )
)

MEMORY_FIELDS = (
    "allocs_op",
    "bytes_op",
    "setup_allocs",
    "setup_bytes",
    "live_bytes_entity",
    "peak_bytes_entity",
    "after_drop_bytes",
)

# metric, class, unit
LEADERBOARD_METRICS = (
    ("ns_op", "timing", "ns/pass"),
    ("live_bytes_entity", "live_bytes", "bytes/entity"),
    ("allocs_op", "timed_allocs", "allocs/pass"),
    ("bytes_op", "timed_bytes", "bytes/pass"),
)

REPORT_FILE_NAMES = {
    "rounds.csv",
    "timings.csv",
    "memory.csv",
    "leaderboard.csv",
    "issues.csv",
    "report.md",
}

TIE_TOLERANCE = 1e-9


class ReportError(RuntimeError):
    """A report input or aggregation problem that should stop the run."""


# ---------------------------------------------------------------------------
# Input discovery and loading


def _is_derived(path: Path) -> bool:
    return path.name.lower().endswith("-derived.csv")


def _source_label(path: Path) -> str:
    """A stable, readable source label, preferring cwd-relative paths."""

    try:
        return path.resolve().relative_to(Path.cwd().resolve()).as_posix()
    except ValueError:
        return path.as_posix()


def discover_inputs(inputs: list[str]) -> list[Path]:
    """Resolve files, or sweep CSVs in a directory.

    A directory is searched as follows:
      1. If it contains ``sweep-*.csv`` raw files, use those.
      2. Otherwise use every ``*.csv`` that is not ``*-derived.csv`` and not a
         report output name.

    Individual files are accepted as-is.  Duplicate paths are removed.
    """

    found: list[Path] = []
    seen: set[Path] = set()

    def add(path: Path) -> None:
        resolved = path.resolve()
        if resolved not in seen:
            seen.add(resolved)
            found.append(path)

    for raw in inputs:
        path = Path(raw)
        if path.is_dir():
            sweep = [p for p in sorted(path.glob("sweep-*.csv")) if not _is_derived(p)]
            if sweep:
                candidates = sweep
            else:
                candidates = [
                    p
                    for p in sorted(path.glob("*.csv"))
                    if not _is_derived(p) and p.name not in REPORT_FILE_NAMES
                ]
            for candidate in candidates:
                add(candidate)
        elif path.is_file():
            if _is_derived(path):
                raise ReportError(
                    f"refusing derived input {path}; use raw sweep CSVs only"
                )
            add(path)
        else:
            raise ReportError(f"input not found: {path}")

    if not found:
        raise ReportError("no raw CSV inputs found")
    return sorted(found)


def load_raw_rows(files: list[Path]) -> tuple[list[dict[str, str]], list[str]]:
    """Load every raw row, preserving every field exactly."""

    raw_fields: list[str] | None = None
    rows: list[dict[str, str]] = []

    for path in files:
        try:
            handle = path.open(newline="", encoding="utf-8-sig")
        except OSError as exc:
            raise ReportError(f"cannot read {path}: {exc}") from exc
        with handle:
            reader = csv.DictReader(handle)
            if not reader.fieldnames:
                raise ReportError(f"{path}: empty CSV header")
            fields = list(reader.fieldnames)
            missing = sorted(REQUIRED_FIELDS.difference(fields))
            if missing:
                raise ReportError(
                    f"{path}: missing required columns: {', '.join(missing)}"
                )
            if raw_fields is None:
                raw_fields = fields
            elif fields != raw_fields:
                raise ReportError(f"{path}: CSV schema differs from the first input")
            for line, record in enumerate(reader, start=2):
                if None in record:
                    raise ReportError(f"{path}:{line}: too many CSV fields")
                row = {field: ("" if record.get(field) is None else record[field]) for field in raw_fields}
                row["_source"] = _source_label(path)
                row["_source_path"] = path.resolve().as_posix()
                row["_line"] = str(line)
                rows.append(row)

    if raw_fields is None:
        raise ReportError("no rows loaded")
    return rows, raw_fields


# ---------------------------------------------------------------------------
# Cell identity and row de-duplication


def cell_key(row: dict[str, str]) -> tuple[str, ...]:
    return tuple(row[field] for field in CELL_FIELDS)


def round_key(row: dict[str, str]) -> str:
    return row.get("round", "")


def make_cell_id(params: dict[str, str]) -> str:
    return (
        f"{params['family']}/{params['workload']}"
        f"|N={params['entities']}"
        f"|C={params['components']}"
        f"|T={params['types']}"
        f"|L={params['layout']}"
    )


def deduplicate_rows(
    rows: list[dict[str, str]], raw_fields: list[str]
) -> tuple[list[dict[str, str]], list[dict[str, str]], list[tuple[dict[str, str], dict[str, str]]]]:
    """Remove exact duplicate rows and duplicate (cell, arm, round) keys.

    Exact duplicates are dropped.  A second row with the same cell/arm/round
    but different values is a conflict: the first source wins for aggregation,
    the later row is dropped, and the affected cell is marked invalid.
    """

    kept: list[dict[str, str]] = []
    exact_seen: set[tuple[str, ...]] = set()
    round_seen: dict[tuple[tuple[str, ...], str, str], dict[str, str]] = {}
    duplicates: list[dict[str, str]] = []
    conflicts: list[tuple[dict[str, str], dict[str, str]]] = []

    for row in rows:
        signature = tuple(row[field] for field in raw_fields)
        if signature in exact_seen:
            duplicates.append(row)
            continue
        exact_seen.add(signature)

        key = (cell_key(row), row["arm"], round_key(row))
        previous = round_seen.get(key)
        if previous is not None:
            # Exact duplicates were already caught above; this is a value
            # conflict between two sources or repeated keys.
            conflicts.append((previous, row))
            continue
        round_seen[key] = row
        kept.append(row)

    return kept, duplicates, conflicts


# ---------------------------------------------------------------------------
# Token preservation and aggregation


def token_kind(token: str) -> str:
    text = token.strip()
    if text == "":
        return "blank"
    if text.lower() == "n/a":
        return "n/a"
    if text.lower() in {"true", "false"}:
        return "bool"
    try:
        float(text)
    except ValueError:
        return "text"
    return "numeric"


def numeric_token(token: str) -> float | None:
    if token_kind(token) != "numeric":
        return None
    return float(token)


def _status_from_kinds(kinds: list[str]) -> str:
    if not kinds:
        return "blank"
    if all(kind == "blank" for kind in kinds):
        return "blank"
    if all(kind == "n/a" for kind in kinds):
        return "n/a"
    if all(kind == "numeric" for kind in kinds):
        return "observed"
    if all(kind == "bool" for kind in kinds):
        return "bool"
    if all(kind == "text" for kind in kinds):
        return "text"
    return "mixed"


def aggregate_field(rows: list[dict[str, str]], field: str) -> dict[str, object]:
    tokens = [row.get(field, "") for row in rows]
    kinds = [token_kind(token) for token in tokens]
    values = [
        float(token)
        for token, kind in zip(tokens, kinds)
        if kind == "numeric"
    ]
    status = _status_from_kinds(kinds)
    return {
        "status": status,
        "median": statistics.median(values) if values else None,
        "min": min(values) if values else None,
        "max": max(values) if values else None,
        "values": values,
        "tokens": ";".join(tokens),
        "token_count": len(tokens),
    }


def aggregate_bool(rows: list[dict[str, str]], field: str) -> dict[str, object]:
    tokens = [row.get(field, "") for row in rows]
    kinds = [token_kind(token) for token in tokens]
    unique = sorted({token.strip().lower() for token in tokens if token.strip()})
    if all(kind == "blank" for kind in kinds):
        status = "blank"
        value = ""
    elif len(unique) == 1 and unique[0] in {"true", "false"}:
        status = "bool"
        value = unique[0]
    elif all(kind in {"bool", "blank"} for kind in kinds):
        status = "mixed"
        value = ""
    else:
        status = "mixed"
        value = ""
    return {
        "status": status,
        "value": value,
        "tokens": ";".join(tokens),
    }


def fmt_number(value: float | None) -> str:
    if value is None:
        return ""
    if value == 0:
        return "0"
    if abs(value) < 1e-6:
        return f"{value:.9g}"
    if math.isfinite(value) and abs(value - round(value)) < 1e-9:
        return str(int(round(value)))
    return f"{value:.6f}".rstrip("0").rstrip(".")


def fmt_score(value: float | None) -> str:
    if value is None:
        return ""
    return f"{value:.9f}"


def _round_sort_key(value: str) -> tuple[int, float | str]:
    try:
        return (0, float(value))
    except ValueError:
        return (1, value)


# ---------------------------------------------------------------------------
# Cell and arm status


def classify_arm(rows: list[dict[str, str]]) -> tuple[str, str]:
    """Return (status, human reason) for one arm in one cell."""

    notes = [row.get("note", "") for row in rows]
    validity = [row.get("validity", "") for row in rows]
    protocols = {row.get("protocol", "") for row in rows}
    ns_tokens = [row.get("ns_op", "") for row in rows]

    if any(note.startswith("unsupported:") for note in notes):
        detail = next(note for note in notes if note.startswith("unsupported:"))
        return "unsupported", detail
    if any("duplicate_round_conflict" in note for note in notes):
        return "conflict", "duplicate round key with conflicting values"
    if any(note.startswith("count mismatch") for note in notes):
        detail = next(note for note in notes if note.startswith("count mismatch"))
        return "mismatch", detail
    postcondition = next(
        (note for note in notes if note.startswith(("par_write_components entity ",
                                                    "despawn_all_entities left original entity "))),
        None,
    )
    if postcondition is not None:
        return "postcondition_failed", postcondition
    if protocols and not all(protocol == "gate" for protocol in protocols):
        if all(protocol == "probe" for protocol in protocols):
            return "probe", "probe protocol; not gate evidence"
        return "invalid", "mixed or non-gate protocol"
    if any(value != "gate" for value in validity):
        if any("subject_spread" in note or "ratio_spread" in note for note in notes):
            detail = next(
                note
                for note in notes
                if "subject_spread" in note or "ratio_spread" in note
            )
            return "instability", detail
        detail = next(
            (note for note in notes if note),
            "invalid without a note",
        )
        return "invalid", detail
    if all(token_kind(token) == "blank" for token in ns_tokens):
        return "blank_timing", "validity is gate but ns_op is blank"
    if any(token_kind(token) != "numeric" for token in ns_tokens):
        return "mixed_timing", "ns_op is not numeric for every measured round"
    return "gate", ""


ISSUE_TYPES = {
    "unsupported": "unsupported",
    "mismatch": "count_mismatch",
    "postcondition_failed": "postcondition_failed",
    "blocked": "blocked_by_correctness",
    "instability": "instability",
    "invalid": "invalid",
    "blank_timing": "missing_timing",
    "mixed_timing": "missing_timing",
    "probe": "non_gate_protocol",
    "conflict": "duplicate_round_conflict",
}


def build_cells(
    rows: list[dict[str, str]],
    conflict_cells: set[tuple[str, ...]],
) -> dict[tuple[str, ...], dict[str, object]]:
    cells: dict[tuple[str, ...], dict[str, object]] = {}
    for row in rows:
        key = cell_key(row)
        cell = cells.get(key)
        if cell is None:
            params = {field: row[field] for field in CELL_FIELDS}
            lane = lane_info(params)
            cell = {
                "key": key,
                "id": make_cell_id(params),
                "params": params,
                "lane": lane["lane"],
                "flags": lane,
                "rows_by_arm": defaultdict(list),
                "sources": set(),
            }
            cells[key] = cell
        cell["rows_by_arm"][row["arm"]].append(row)
        cell["sources"].add(row["_source"])

    for key, cell in cells.items():
        arms = sorted(cell["rows_by_arm"])
        cell["arms"] = arms
        arm_meta: dict[str, dict[str, object]] = {}
        for arm in arms:
            arm_rows = sorted(
                cell["rows_by_arm"][arm],
                key=lambda row: _round_sort_key(row["round"]),
            )
            status, reason = classify_arm(arm_rows)
            arm_meta[arm] = {
                "status": status,
                "reason": reason,
                "rows": arm_rows,
                "version": arm_rows[0].get("arm_version", ""),
                "role": arm_rows[0].get("role", ""),
                "rounds": [row.get("round", "") for row in arm_rows],
                "notes": sorted({row.get("note", "") for row in arm_rows if row.get("note", "")}),
                "validity": sorted({row.get("validity", "") for row in arm_rows}),
                "sources": sorted({row["_source"] for row in arm_rows}),
            }
        # The harness marks all measured arms invalid when any arm fails its
        # correctness check. A spread note on another arm is not the cause.
        failed = [
            arm for arm, meta in arm_meta.items()
            if meta["status"] in {"mismatch", "postcondition_failed"}
        ]
        if failed:
            for meta in arm_meta.values():
                if meta["status"] == "instability" and all(not row["ratio"] for row in meta["rows"]):
                    meta["status"] = "blocked"
                    meta["reason"] = f"cell excluded by correctness failure in {', '.join(failed)}"
        cell["arm_meta"] = arm_meta
        cell["sources"] = sorted(cell["sources"])

        supported = [
            arm for arm in arms if arm_meta[arm]["status"] not in {"unsupported"}
        ]
        supported_statuses = {arm_meta[arm]["status"] for arm in supported}
        if key in conflict_cells:
            status = "invalid"
        elif not supported:
            status = "unsupported"
        elif any(
            value in {"mismatch", "postcondition_failed", "blocked", "instability", "invalid",
                      "conflict", "blank_timing", "mixed_timing"}
            for value in supported_statuses
        ):
            status = "invalid"
        elif supported_statuses and all(value == "gate" for value in supported_statuses):
            status = "gate"
        elif supported_statuses and all(value == "probe" for value in supported_statuses):
            status = "probe"
        else:
            status = "invalid"
        cell["status"] = status

    return cells


def lane_info(params: dict[str, str]) -> dict[str, object]:
    try:
        types = int(params.get("types") or "0")
    except ValueError:
        types = 0
    layout = params.get("layout", "")
    workload = params.get("workload", "")
    family = params.get("family", "")
    is_types = types > 1 or layout == "type_fragmented"
    is_block = "_block" in workload
    is_parallel = family == "parallel" or workload.startswith("par_")
    flags: list[str] = []
    if is_types:
        flags.append("types")
    if layout == "grouped":
        flags.append("grouped")
    if is_block:
        flags.append("block")
    if is_parallel:
        flags.append("parallel")
    lane = "+".join(flags) if flags else "base"
    return {
        "lane": lane,
        "is_types": is_types,
        "is_block": is_block,
        "is_parallel": is_parallel,
    }


# ---------------------------------------------------------------------------
# Flat report tables


def build_timings_rows(
    cells: dict[tuple[str, ...], dict[str, object]]
) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    for cell in sorted(cells.values(), key=lambda item: item["id"]):
        params = cell["params"]
        for arm in cell["arms"]:
            meta = cell["arm_meta"][arm]
            arm_rows = meta["rows"]
            timing = aggregate_field(arm_rows, "ns_op")
            cv = aggregate_field(arm_rows, "cv")
            entities = int(params["entities"]) if params["entities"] else 0
            entity_values = [
                value / entities
                for value in timing["values"]
                if entities > 0
            ]
            ns_median = timing["median"]
            ns_min = timing["min"]
            ns_max = timing["max"]
            entity_median = ns_median / entities if ns_median is not None and entities else None
            entity_min = ns_min / entities if ns_min is not None and entities else None
            entity_max = ns_max / entities if ns_max is not None and entities else None
            row = {
                "cell_id": cell["id"],
                "source_files": ";".join(cell["sources"]),
                "family": params["family"],
                "workload": params["workload"],
                "entities": params["entities"],
                "components": params["components"],
                "types": params["types"],
                "layout": params["layout"],
                "lane": cell["lane"],
                "arm": arm,
                "arm_version": meta["version"],
                "role": meta["role"],
                "arm_status": meta["status"],
                "cell_status": cell["status"],
                "rounds": ",".join(meta["rounds"]),
                "round_count": str(len(meta["rounds"])),
                "ns_op_round_medians": timing["tokens"],
                "ns_op_median": fmt_number(ns_median),
                "ns_op_min": fmt_number(ns_min),
                "ns_op_max": fmt_number(ns_max),
                "ns_op_range": fmt_number(
                    ns_max - ns_min
                    if ns_max is not None and ns_min is not None
                    else None
                ),
                "ns_entity_in_world_round_values": ";".join(
                    fmt_number(value) for value in entity_values
                ),
                "ns_entity_in_world_median": fmt_number(entity_median),
                "ns_entity_in_world_min": fmt_number(entity_min),
                "ns_entity_in_world_max": fmt_number(entity_max),
                "cv_round_values": cv["tokens"],
                "cv_median": fmt_number(cv["median"]),
                "timing_status": timing["status"],
                "protocol": ";".join(sorted({r["protocol"] for r in arm_rows})),
                "samples": ";".join(sorted({r["samples"] for r in arm_rows})),
                "warmup": ";".join(sorted({r["warmup"] for r in arm_rows})),
                "note": " | ".join(meta["notes"]),
            }
            out.append(row)
    return out


def build_memory_rows(
    cells: dict[tuple[str, ...], dict[str, object]]
) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    for cell in sorted(cells.values(), key=lambda item: item["id"]):
        params = cell["params"]
        for arm in cell["arms"]:
            meta = cell["arm_meta"][arm]
            arm_rows = meta["rows"]
            row = {
                "cell_id": cell["id"],
                "source_files": ";".join(cell["sources"]),
                "family": params["family"],
                "workload": params["workload"],
                "entities": params["entities"],
                "components": params["components"],
                "types": params["types"],
                "layout": params["layout"],
                "lane": cell["lane"],
                "arm": arm,
                "arm_version": meta["version"],
                "role": meta["role"],
                "arm_status": meta["status"],
                "cell_status": cell["status"],
            }
            for field in MEMORY_FIELDS:
                agg = aggregate_field(arm_rows, field)
                row[f"{field}_median"] = fmt_number(agg["median"])
                row[f"{field}_min"] = fmt_number(agg["min"])
                row[f"{field}_max"] = fmt_number(agg["max"])
                row[f"{field}_status"] = agg["status"]
                row[f"{field}_tokens"] = agg["tokens"]
            observable = aggregate_bool(arm_rows, "allocs_observable")
            row["allocs_observable"] = observable["value"]
            row["allocs_observable_status"] = observable["status"]
            row["allocs_observable_tokens"] = observable["tokens"]
            row["note"] = " | ".join(meta["notes"])
            out.append(row)
    return out


def build_issue_rows(
    cells: dict[tuple[str, ...], dict[str, object]],
    conflicts: list[tuple[dict[str, str], dict[str, str]]],
) -> list[dict[str, str]]:
    issues: list[dict[str, str]] = []
    for cell in sorted(cells.values(), key=lambda item: item["id"]):
        params = cell["params"]
        for arm in cell["arms"]:
            meta = cell["arm_meta"][arm]
            status = meta["status"]
            if status == "gate":
                continue
            issues.append(
                {
                    "issue_scope": "cell_arm",
                    "issue_type": ISSUE_TYPES.get(status, status),
                    "arm_status": status,
                    "cell_id": cell["id"],
                    "cell_status": cell["status"],
                    "family": params["family"],
                    "workload": params["workload"],
                    "entities": params["entities"],
                    "components": params["components"],
                    "types": params["types"],
                            "layout": params["layout"],
                            "lane": cell["lane"],
                    "arm": arm,
                    "arm_version": meta["version"],
                    "role": meta["role"],
                    "rounds": ",".join(meta["rounds"]),
                    "round_count": str(len(meta["rounds"])),
                    "validity_values": ";".join(meta["validity"]),
                    "note": " | ".join(meta["notes"]),
                    "detail": meta["reason"],
                    "source_files": ";".join(meta["sources"]),
                }
            )
    for index, (kept, dropped) in enumerate(conflicts, start=1):
        params = {field: dropped[field] for field in CELL_FIELDS}
        cell_id = make_cell_id(params)
        issues.append(
            {
                "issue_scope": "round_conflict",
                "issue_type": "duplicate_round_conflict",
                "arm_status": "conflict",
                "cell_id": cell_id,
                "cell_status": "invalid",
                "family": params["family"],
                "workload": params["workload"],
                "entities": params["entities"],
                "components": params["components"],
                "types": params["types"],
                "layout": params["layout"],
                "lane": lane_info(params)["lane"],
                "arm": dropped["arm"],
                "arm_version": dropped["arm_version"],
                "role": dropped["role"],
                "rounds": dropped["round"],
                "round_count": "1",
                "validity_values": dropped["validity"],
                "note": (
                    f"conflict {index}: kept {kept['_source']}:{kept['_line']}; "
                    f"dropped {dropped['_source']}:{dropped['_line']}"
                ),
                "detail": "same cell, arm, and round has different values",
                "source_files": f"{kept['_source']};{dropped['_source']}",
            }
        )

    issues.sort(
        key=lambda row: (
            row["cell_id"],
            row["arm"],
            row["issue_scope"],
            row["issue_type"],
        )
    )
    for index, row in enumerate(issues, start=1):
        row["issue_id"] = str(index)
    return issues


# ---------------------------------------------------------------------------
# Leaderboard construction


def _metric_ready(cell: dict[str, object], arm: str, metric: str) -> bool:
    meta = cell["arm_meta"][arm]
    if meta["status"] != "gate":
        return False
    tokens = [row.get(metric, "") for row in meta["rows"]]
    return bool(tokens) and all(token_kind(token) == "numeric" for token in tokens)


def _find_row(meta: dict[str, object], round_value: str) -> dict[str, str] | None:
    for row in meta["rows"]:
        if row.get("round", "") == round_value:
            return row
    return None


def config_ratios(
    cell: dict[str, object], arms: list[str], metric: str
) -> tuple[dict[str, object] | None, str]:
    """Per-round normalisation to the fastest participant in this cell.

    Returns median round ratios for each arm.  Zero baselines are explicit:
    an all-zero cell ties everyone at 1.0.  In a mixed zero/non-zero cell the
    zero arms tie at 1.0 and the positive arms form a worse tier normalised to
    the fastest positive value (``1 + value/fastest_positive``); this preserves
    ordering without dividing by zero.
    """

    round_sets: list[set[str]] = []
    for arm in arms:
        meta = cell["arm_meta"][arm]
        round_sets.append({row.get("round", "") for row in meta["rows"]})
    if not round_sets:
        return None, "no arms"
    common_rounds = set.intersection(*round_sets)
    if not common_rounds:
        return None, "no common rounds"

    per_arm_round_ratios: dict[str, list[float]] = {arm: [] for arm in arms}
    used_rounds: list[str] = []
    zero_all = False
    zero_mixed = False

    for round_value in sorted(common_rounds, key=_round_sort_key):
        values: dict[str, float] = {}
        for arm in arms:
            meta = cell["arm_meta"][arm]
            row = _find_row(meta, round_value)
            if row is None:
                return None, f"arm {arm} missing round {round_value}"
            value = numeric_token(row.get(metric, ""))
            if value is None:
                return None, f"arm {arm} has no numeric {metric} in round {round_value}"
            values[arm] = value
        best = min(values.values())
        if best > 0:
            for arm, value in values.items():
                per_arm_round_ratios[arm].append(value / best)
        elif best == 0 and all(value == 0 for value in values.values()):
            zero_all = True
            for arm in arms:
                per_arm_round_ratios[arm].append(1.0)
        elif best == 0:
            zero_mixed = True
            positive = [value for value in values.values() if value > 0]
            fastest_positive = min(positive)
            for arm, value in values.items():
                ratio = 1.0 if value == 0 else 1.0 + (value / fastest_positive)
                per_arm_round_ratios[arm].append(ratio)
        else:
            return None, "negative baseline"
        used_rounds.append(round_value)

    if not used_rounds:
        return None, "no usable rounds"
    ratios = {
        arm: statistics.median(values) if values else None
        for arm, values in per_arm_round_ratios.items()
    }
    if any(value is None or value <= 0 for value in ratios.values()):
        return None, "non-positive median ratio"
    return {
        "ratios": ratios,
        "rounds": used_rounds,
        "round_count": len(used_rounds),
        "zero_all": zero_all,
        "zero_mixed": zero_mixed,
    }, ""


def geomean(values: list[float]) -> float | None:
    if not values:
        return None
    if any(value <= 0 or not math.isfinite(value) for value in values):
        return None
    return math.exp(sum(math.log(value) for value in values) / len(values))


def rank_scores(scores: dict[str, float]) -> list[dict[str, object]]:
    """Competition ranking with explicit ties (1, 2, 2, 4)."""

    arms = sorted(scores)
    ranked: list[dict[str, object]] = []
    for arm in arms:
        score = scores[arm]
        place = 1 + sum(
            1 for other in arms if scores[other] < score - TIE_TOLERANCE
        )
        tie_count = sum(
            1 for other in arms if abs(scores[other] - score) <= TIE_TOLERANCE
        )
        ranked.append(
            {
                "arm": arm,
                "score": score,
                "place": place,
                "tie_count": tie_count,
                "tied": tie_count > 1,
                "is_best": place == 1,
            }
        )
    ranked.sort(key=lambda item: (item["place"], item["arm"]))
    return ranked


def _group_configs(
    cells: dict[tuple[str, ...], dict[str, object]],
    level: str,
    family: str,
    workload: str,
    lane: str,
) -> list[dict[str, object]]:
    result = []
    for cell in cells.values():
        if cell["status"] != "gate":
            continue
        params = cell["params"]
        if params["family"] != family or cell["lane"] != lane:
            continue
        if level == "workload" and params["workload"] != workload:
            continue
        result.append(cell)
    return sorted(result, key=lambda item: item["id"])


def _group_candidates(
    cells: dict[tuple[str, ...], dict[str, object]],
    level: str,
    family: str,
    workload: str,
    lane: str,
) -> list[dict[str, object]]:
    """Every config belonging to the group, including non-gate cells.

    ``_group_configs`` keeps only gate-valid cells for ranking, so it silently
    drops invalid and unsupported configs.  The exclusion counters need the
    full candidate set to explain why fewer configs were ranked.
    """

    result = []
    for cell in cells.values():
        params = cell["params"]
        if params["family"] != family or cell["lane"] != lane:
            continue
        if level == "workload" and params["workload"] != workload:
            continue
        result.append(cell)
    return sorted(result, key=lambda item: item["id"])


def build_leaderboard_for_group(
    cells: dict[tuple[str, ...], dict[str, object]],
    level: str,
    family: str,
    workload: str,
    lane: str,
    metric: str,
    metric_class: str,
    unit: str,
) -> tuple[list[dict[str, str]], str]:
    configs = _group_configs(cells, level, family, workload, lane)
    if not configs:
        return [], "no gate-valid configs"

    arm_sets = [set(cell["arms"]) for cell in configs]
    common_arms = set.intersection(*arm_sets) if arm_sets else set()
    participants = sorted(
        arm
        for arm in common_arms
        if all(_metric_ready(cell, arm, metric) for cell in configs)
    )
    if not participants:
        return [], "no common measured participants"
    participants = [
        arm
        for arm in participants
        if all(cell["arm_meta"][arm]["status"] == "gate" for cell in configs)
    ]
    if not participants:
        return [], "no common gate-valid participants"

    included: dict[tuple[str, ...], dict[str, object]] = {}
    candidates = _group_candidates(cells, level, family, workload, lane)
    excluded: list[tuple[dict[str, object], str]] = [
        (cell, f"{cell['status']} config")
        for cell in candidates
        if cell["status"] != "gate"
    ]
    all_zero_configs: list[str] = []
    mixed_zero_configs: list[str] = []
    total_rounds = 0
    for cell in configs:
        ratios, reason = config_ratios(cell, participants, metric)
        if ratios is None:
            excluded.append((cell, reason))
            continue
        included[cell["key"]] = ratios
        total_rounds += int(ratios["round_count"])
        if ratios["zero_all"]:
            all_zero_configs.append(cell["id"])
        if ratios["zero_mixed"]:
            mixed_zero_configs.append(cell["id"])
    if not included:
        return [], "all configs excluded from ratio normalisation"

    if level == "workload":
        group_geomeans: dict[str, float] = {}
        for arm in participants:
            value = geomean(
                [float(included[key]["ratios"][arm]) for key in included]
            )
            if value is None:
                return [], "non-positive geomean"
            group_geomeans[arm] = value
        ranked_workloads: list[str] = []
        workload_count = 1 if included else 0
    else:
        by_workload: dict[str, list[dict[str, object]]] = defaultdict(list)
        for cell in configs:
            if cell["key"] in included:
                by_workload[cell["params"]["workload"]].append(included[cell["key"]])
        workload_geomeans: dict[str, dict[str, float]] = {}
        for workload_name, ratio_sets in by_workload.items():
            values: dict[str, float] = {}
            for arm in participants:
                value = geomean(
                    [float(item["ratios"][arm]) for item in ratio_sets]
                )
                if value is None:
                    return [], f"non-positive geomean for {workload_name}"
                values[arm] = value
            workload_geomeans[workload_name] = values
        ranked_workloads = sorted(workload_geomeans)
        workload_count = len(ranked_workloads)
        group_geomeans = {}
        for arm in participants:
            value = geomean(
                [workload_geomeans[name][arm] for name in ranked_workloads]
            )
            if value is None:
                return [], "non-positive group geomean"
            group_geomeans[arm] = value

    best_geomean = min(group_geomeans.values())
    if best_geomean <= 0:
        return [], "non-positive best geomean"
    scaled = {
        arm: group_geomeans[arm] / best_geomean for arm in participants
    }
    ranked = rank_scores(scaled)

    group_id = (
        f"{family}/{workload}/{lane}"
        if level == "workload"
        else f"{family}/{lane}"
    )
    group_label = (
        f"{family}/{workload} [{lane}]"
        if level == "workload"
        else f"{family} [{lane}]"
    )
    excluded_ids = ";".join(cell["id"] for cell, _reason in excluded)
    excluded_reasons = Counter(reason for _cell, reason in excluded)
    zero_policy = (
        "zero arms tie at 1.0; positive arms in a mixed-zero cell use "
        "1 + value/fastest_positive"
    )

    rows: list[dict[str, str]] = []
    for item in ranked:
        arm = str(item["arm"])
        score = float(item["score"])
        notes: list[str] = []
        if len(participants) == 1:
            notes.append("single participant; no comparative ranking")
        if excluded:
            notes.append(
                "excluded configs: "
                + "; ".join(f"{reason}={count}" for reason, count in sorted(excluded_reasons.items()))
            )
        if all_zero_configs:
            notes.append(f"all-zero baseline configs={len(all_zero_configs)}")
        if mixed_zero_configs:
            notes.append(f"mixed-zero baseline configs={len(mixed_zero_configs)}")
        rows.append(
            {
                "group_level": level,
                "group_id": group_id,
                "group_label": group_label,
                "family": family,
                "workload": workload if level == "workload" else "",
                "workloads": ";".join(ranked_workloads),
                "lane": lane,
                "is_types": str(bool(next(cell for cell in configs)["flags"]["is_types"])).lower(),
                "is_block": str(bool(next(cell for cell in configs)["flags"]["is_block"])).lower(),
                "is_parallel": str(bool(next(cell for cell in configs)["flags"]["is_parallel"])).lower(),
                "metric": metric,
                "metric_class": metric_class,
                "unit": unit,
                "lower_is_better": "true",
                "place": str(item["place"]),
                "arm": arm,
                "arm_version": str(next(cell for cell in configs)["arm_meta"][arm]["version"]),
                "role": str(next(cell for cell in configs)["arm_meta"][arm]["role"]),
                "is_best": str(bool(item["is_best"])).lower(),
                "tied": str(bool(item["tied"])).lower(),
                "tie_count": str(item["tie_count"]),
                "score": fmt_score(score),
                "geomean_ratio": fmt_score(group_geomeans[arm]),
                "best_geomean_ratio": fmt_score(best_geomean),
                "participant_count": str(len(participants)),
                "participants": ";".join(participants),
                "valid_config_count": str(len(configs)),
                "ranked_config_count": str(len(included)),
                "excluded_config_count": str(len(excluded)),
                "excluded_configs": excluded_ids,
                "workload_count": str(workload_count),
                "round_count": str(total_rounds),
                "zero_baseline_config_count": str(
                    len(all_zero_configs) + len(mixed_zero_configs)
                ),
                "all_zero_config_count": str(len(all_zero_configs)),
                "mixed_zero_config_count": str(len(mixed_zero_configs)),
                "normalization": "per-round fastest; median round ratios; equal-weight geomean; best scaled to 1.0",
                "zero_baseline_policy": zero_policy,
                "note": " | ".join(notes),
            }
        )
    return rows, ""


def build_leaderboard(
    cells: dict[tuple[str, ...], dict[str, object]]
) -> tuple[list[dict[str, str]], list[str]]:
    group_specs: list[tuple[str, str, str, str]] = []
    seen: set[tuple[str, str, str, str]] = set()
    for cell in cells.values():
        params = cell["params"]
        for spec in (
            ("workload", params["family"], params["workload"], cell["lane"]),
            ("family", params["family"], "", cell["lane"]),
        ):
            if spec not in seen:
                seen.add(spec)
                group_specs.append(spec)

    rows: list[dict[str, str]] = []
    skipped: list[str] = []
    for level, family, workload, lane in sorted(group_specs):
        for metric, metric_class, unit in LEADERBOARD_METRICS:
            produced, reason = build_leaderboard_for_group(
                cells,
                level,
                family,
                workload,
                lane,
                metric,
                metric_class,
                unit,
            )
            if produced:
                rows.extend(produced)
            elif reason not in {"no gate-valid configs"}:
                target = f"{family}/{workload}/{lane}" if level == "workload" else f"{family}/{lane}"
                skipped.append(f"{level}:{target}:{metric}: {reason}")

    level_order = {"workload": 0, "family": 1}
    metric_order = {metric: index for index, (metric, _cls, _unit) in enumerate(LEADERBOARD_METRICS)}
    rows.sort(
        key=lambda row: (
            level_order.get(row["group_level"], 99),
            row["group_id"],
            metric_order.get(row["metric"], 99),
            int(row["place"]),
            row["arm"],
        )
    )
    return rows, skipped


# ---------------------------------------------------------------------------
# Provenance and validation counters


def check_provenance(rows: list[dict[str, str]]) -> dict[str, list[str]]:
    values = {
        field: sorted({row.get(field, "") for row in rows})
        for field in PROVENANCE_FIELDS
    }
    for field in PROVENANCE_FIELDS:
        if len(values[field]) > 1:
            raise ReportError(
                "refusing to mix provenance: "
                f"{field} has values {', '.join(repr(value) for value in values[field])}"
            )
    values["protocol"] = sorted({row.get("protocol", "") for row in rows})
    return values


def compute_stats(
    files: list[Path],
    raw_rows: list[dict[str, str]],
    kept_rows: list[dict[str, str]],
    duplicates: list[dict[str, str]],
    conflicts: list[tuple[dict[str, str], dict[str, str]]],
    cells: dict[tuple[str, ...], dict[str, object]],
    timings: list[dict[str, str]],
    memory: list[dict[str, str]],
    issues: list[dict[str, str]],
    leaderboard: list[dict[str, str]],
) -> dict[str, object]:
    cell_status = Counter(str(cell["status"]) for cell in cells.values())
    arm_status = Counter(
        str(meta["status"])
        for cell in cells.values()
        for meta in cell["arm_meta"].values()
    )
    issue_types = Counter(row["issue_type"] for row in issues)
    mismatch_cells = sum(
        1
        for cell in cells.values()
        if any(meta["status"] == "mismatch" for meta in cell["arm_meta"].values())
    )
    instability_cells = sum(
        1
        for cell in cells.values()
        if any(meta["status"] == "instability" for meta in cell["arm_meta"].values())
        and not any(meta["status"] in {"mismatch", "postcondition_failed"}
                    for meta in cell["arm_meta"].values())
    )
    unsupported_reasons = Counter(
        meta["reason"].removeprefix("unsupported: ").strip()
        for cell in cells.values()
        for meta in cell["arm_meta"].values()
        if meta["status"] == "unsupported"
    )
    families = sorted({cell["params"]["family"] for cell in cells.values()})
    family_rows = []
    for family in families:
        family_cells = [
            cell for cell in cells.values() if cell["params"]["family"] == family
        ]
        family_rows.append(
            {
                "family": family,
                "cells": len(family_cells),
                "gate": sum(1 for cell in family_cells if cell["status"] == "gate"),
                "invalid": sum(1 for cell in family_cells if cell["status"] == "invalid"),
                "workloads": len({cell["params"]["workload"] for cell in family_cells}),
            }
        )
    return {
        "files": len(files),
        "raw_rows": len(raw_rows),
        "kept_rows": len(kept_rows),
        "duplicate_rows_removed": len(duplicates),
        "conflict_rows_removed": len(conflicts),
        "cells": len(cells),
        "cell_status": dict(cell_status),
        "arm_status": dict(arm_status),
        "mismatch_cells": mismatch_cells,
        "instability_cells": instability_cells,
        "issue_types": dict(issue_types),
        "unsupported_reasons": dict(unsupported_reasons),
        "timings_rows": len(timings),
        "memory_rows": len(memory),
        "issue_rows": len(issues),
        "leaderboard_rows": len(leaderboard),
        "family_rows": family_rows,
    }


# ---------------------------------------------------------------------------
# CSV/Markdown output


def write_csv(path: Path, fieldnames: list[str], rows: list[dict[str, str]]) -> None:
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames, lineterminator="\n")
        writer.writeheader()
        for row in rows:
            writer.writerow({field: row.get(field, "") for field in fieldnames})


def _md(value: object) -> str:
    return str(value).replace("|", "\\|").replace("\n", " ")


def _cell_issue_summary(cell: dict[str, object], issue_types: dict[str, str]) -> str:
    parts = []
    for arm, meta in sorted(cell["arm_meta"].items()):
        status = str(meta["status"])
        if status == "gate":
            continue
        parts.append(f"{arm}: {issue_types.get(status, status)}")
    return "; ".join(parts)


def _leaderboard_lookup(
    leaderboard: list[dict[str, str]], level: str, metric: str
) -> list[dict[str, str]]:
    return [
        row
        for row in leaderboard
        if row["group_level"] == level and row["metric"] == metric
    ]


def render_report(
    output_dir: Path,
    files: list[Path],
    provenance: dict[str, list[str]],
    stats: dict[str, object],
    cells: dict[tuple[str, ...], dict[str, object]],
    issues: list[dict[str, str]],
    leaderboard: list[dict[str, str]],
    skipped_leaderboards: list[str],
) -> str:
    generated = _dt.datetime.now(_dt.timezone.utc).strftime("%Y-%m-%d %H:%M:%S UTC")
    mtimes = [path.stat().st_mtime for path in files if path.exists()]
    if mtimes:
        mtime_min = _dt.datetime.fromtimestamp(min(mtimes), _dt.timezone.utc)
        mtime_max = _dt.datetime.fromtimestamp(max(mtimes), _dt.timezone.utc)
        mtime_text = (
            f"{mtime_min.strftime('%Y-%m-%d %H:%M:%S')} to "
            f"{mtime_max.strftime('%Y-%m-%d %H:%M:%S')} UTC"
        )
    else:
        mtime_text = "unavailable"

    def prov(field: str) -> str:
        values = provenance.get(field, [])
        return ", ".join(value if value else "(blank)" for value in values)

    lines: list[str] = []
    lines.append("# Benchmark sweep report")
    lines.append("")
    lines.append(f"Generated: **{generated}**")
    lines.append("")
    lines.append(
        "This is a descriptive report of the raw `nagara_ecs_bench` sweep rows in this "
        "input. It does not add gate claims, run benchmarks, or compare across "
        "hosts, commits, matrix revisions, or fairness revisions."
    )
    lines.append("")
    lines.append("## Files")
    lines.append("")
    lines.append("| File | Contents |")
    lines.append("|---|---|")
    lines.append("| [rounds.csv](rounds.csv) | every distinct raw row, with its source file |")
    lines.append("| [timings.csv](timings.csv) | one row per cell and arm; absolute ns/pass and ns/in-world entity; round-median range |")
    lines.append("| [memory.csv](memory.csv) | allocation, setup, live, peak, and after-drop values with `0`/`n/a`/blank preserved |")
    lines.append("| [leaderboard.csv](leaderboard.csv) | timing and memory rankings by workload and family/lane |")
    lines.append("| [issues.csv](issues.csv) | invalid and unsupported cell/arm rows with notes |")
    lines.append("")
    lines.append("## Provenance")
    lines.append("")
    lines.append(f"- Input files: **{stats['files']}**")
    lines.append(f"- Source file mtimes: {mtime_text} (the raw CSV has no run timestamp)")
    lines.append(f"- `checklist_revision`: `{prov('checklist_revision')}`")
    lines.append(f"- Host: {prov('host')}")
    lines.append(f"- `rustc`: {prov('rustc')}")
    lines.append(f"- `commit`: `{prov('commit')}`")
    lines.append(f"- Allocator: `{prov('allocator')}`")
    lines.append(f"- Protocol values present: `{prov('protocol')}`")
    lines.append("")
    lines.append("## Validation")
    lines.append("")
    lines.append("| Check | Value |")
    lines.append("|---|---:|")
    lines.append(f"| Raw rows loaded | {stats['raw_rows']} |")
    lines.append(f"| Distinct raw rows in `rounds.csv` | {stats['kept_rows']} |")
    lines.append(f"| Exact duplicate rows removed | {stats['duplicate_rows_removed']} |")
    lines.append(f"| Conflicting duplicate rounds removed | {stats['conflict_rows_removed']} |")
    lines.append(f"| Cells | {stats['cells']} |")
    lines.append(f"| Gate-valid cells | {stats['cell_status'].get('gate', 0)} |")
    lines.append(f"| Invalid cells | {stats['cell_status'].get('invalid', 0)} |")
    lines.append(f"| Cells with a count mismatch | {stats['mismatch_cells']} |")
    lines.append(f"| Cells invalid by instability only (no mismatch) | {stats['instability_cells']} |")
    lines.append(f"| Timing rows | {stats['timings_rows']} |")
    lines.append(f"| Memory rows | {stats['memory_rows']} |")
    lines.append(f"| Issue rows | {stats['issue_rows']} |")
    lines.append(f"| Leaderboard rows | {stats['leaderboard_rows']} |")
    lines.append("")
    lines.append("Arm-cell status counts: " + ", ".join(
        f"`{key}`={value}" for key, value in sorted(stats["arm_status"].items())
    ) + ".")
    lines.append("")
    lines.append("### Coverage by family")
    lines.append("")
    lines.append("| Family | Cells | Gate-valid | Invalid | Workloads |")
    lines.append("|---|---:|---:|---:|---:|")
    for item in stats["family_rows"]:
        lines.append(
            f"| {_md(item['family'])} | {item['cells']} | {item['gate']} | "
            f"{item['invalid']} | {item['workloads']} |"
        )
    lines.append("")
    lines.append("### Invalid cells")
    lines.append("")
    invalid_cells = [
        cell for cell in sorted(cells.values(), key=lambda item: item["id"])
        if cell["status"] == "invalid"
    ]
    if invalid_cells:
        lines.append("| Cell | Arms with issues |")
        lines.append("|---|---|")
        for cell in invalid_cells:
            lines.append(
                f"| `{_md(cell['id'])}` | {_md(_cell_issue_summary(cell, ISSUE_TYPES))} |"
            )
    else:
        lines.append("None.")
    lines.append("")
    lines.append("### Unsupported reasons")
    lines.append("")
    if stats["unsupported_reasons"]:
        lines.append("| Reason | Arm-cells |")
        lines.append("|---|---:|")
        for reason, count in sorted(stats["unsupported_reasons"].items()):
            lines.append(f"| {_md(reason)} | {count} |")
    else:
        lines.append("None.")
    lines.append("")
    lines.append("### Issue types")
    lines.append("")
    if stats["issue_types"]:
        lines.append("| Issue type | Rows |")
        lines.append("|---|---:|")
        for issue_type, count in sorted(stats["issue_types"].items()):
            lines.append(f"| {_md(issue_type)} | {count} |")
    else:
        lines.append("None.")
    lines.append("")

    def leaderboard_table(metric: str, title: str, level: str = "workload") -> None:
        rows = _leaderboard_lookup(leaderboard, level, metric)
        rows = [row for row in rows if int(row["participant_count"]) > 1]
        lines.append(f"## {title}")
        lines.append("")
        if not rows:
            lines.append(
                "No group with more than one measurable "
                "participant could be ranked for this metric."
            )
            lines.append("")
            return
        places = range(1, max(int(row["participant_count"]) for row in rows) + 1)
        lines.append("| Group | Ranked configs | " + " | ".join(f"#{place}" for place in places) + " |")
        lines.append("|---|---:|" + "---|" * len(places))
        grouped: dict[str, list[dict[str, str]]] = defaultdict(list)
        for row in rows:
            grouped[row["group_id"]].append(row)
        for group_id in sorted(grouped):
            group_rows = grouped[group_id]
            by_place: dict[int, list[str]] = defaultdict(list)
            for row in group_rows:
                by_place[int(row["place"])].append(f"{_md(row['arm'])} ({float(row['score']):.3f})")
            lines.append(
                f"| `{_md(group_id)}` | {_md(group_rows[0]['ranked_config_count'])} | "
                + " | ".join(" / ".join(by_place[place]) or "—" for place in places)
                + " |"
            )
        lines.append("")

    leaderboard_table("ns_op", "Timing leaderboard by family and lane (lower is better)", "family")
    leaderboard_table("ns_op", "Timing leaderboard by workload (lower is better)")
    leaderboard_table("live_bytes_entity", "Live-bytes leaderboard (bytes/entity, lower is better)")
    leaderboard_table("allocs_op", "Timed-allocation leaderboard (allocs/pass, lower is better)")
    lines.append(
        "`bytes_op` rankings are in [leaderboard.csv](leaderboard.csv) alongside "
        "these two memory views. Timing and each memory metric are separate "
        "rankings; `n/a` is never treated as zero. Groups with a single "
        "measurable participant are kept in `leaderboard.csv` and marked "
        "`single participant`, but are omitted from these summary tables."
    )
    lines.append("")

    lines.append("## Method and limitations")
    lines.append("")
    lines.append(
        "- `timings.csv` reports `ns_op` as the median of the measured round "
        "medians. `ns_entity_in_world` divides by the declared in-world entity "
        "count; no `ns/visited` or p95 value is invented."
    )
    lines.append(
        "- `0` is a measured zero, a blank cell is not measured, and `n/a` is "
        "not observable; any `n/a` values in `memory.csv` are excluded from "
        "memory leaderboards rather than treated as zero."
    )
    lines.append(
        "- Leaderboards use per-round normalisation to the fastest participant "
        "in each config (`nagara_ecs` included), take the median of the round ratios, "
        "give each config/workload equal weight via a geometric mean, and scale "
        "the best arm in each group to `1.0`. Places are competition ranks; ties "
        "share a place and are marked explicitly."
    )
    lines.append(
        "- Lane groups keep `base`, `types`, `block`, and `parallel` variants "
        "separate (including combinations such as `types+parallel`). A group "
        "contains only gate-valid configs and a common set of measured "
        "participants; unsupported or invalid arms are therefore absent from "
        "that comparison rather than ranked as zero."
    )
    lines.append(
        "- Memory allocation leaderboards cannot divide by a zero baseline. "
        "All-zero configs tie every participant at `1.0`; in a mixed "
        "zero/non-zero config the zero arms tie at `1.0` and the positive arms "
        "use a worse tier `1 + value/fastest_positive`, preserving order without "
        "division by zero. The tier counts are recorded per leaderboard row."
    )
    lines.append(
        "- The raw CSV records no benchmark run timestamp. The mtime range above "
        "is file metadata, not a run window. The recorded `commit` is what the "
        "harness wrote (benchmark repo HEAD); it does not fingerprint uncommitted files."
    )
    if skipped_leaderboards:
        lines.append("")
        lines.append("Leaderboard groups skipped (no common measured participants or no valid configs):")
        lines.append("")
        for item in skipped_leaderboards[:40]:
            lines.append(f"- `{_md(item)}`")
        if len(skipped_leaderboards) > 40:
            lines.append(f"- ... and {len(skipped_leaderboards) - 40} more")
    lines.append("")
    lines.append(
        "Do not rank these numbers against another host, commit, matrix "
        "revision, or fairness revision. This report describes only the raw rows "
        "in its input directory."
    )
    lines.append("")
    return "\n".join(lines)


# ---------------------------------------------------------------------------
# Driver


WORKLOAD_FAMILY_MAP = {
    "despawn_all_entities": "despawn",
    "despawn_filtered_50pct": "despawn",
    "read_components": "read",
    "read_components_block": "read",
    "read_fragmented": "query",
    "read_fragmented_block": "query",
    "read_filtered": "query",
    "read_optional": "query",
    "unused_query": "query",
    "multi_query": "query",
    "read_changed": "tracking",
    "iter_despawn_10pct": "structural_iter",
    "update_and_reap": "structural_iter",
}


def run_report(
    inputs: list[str],
    output: str,
    remap_families: bool = False,
) -> dict[str, object]:
    files = discover_inputs(inputs)
    raw_rows, raw_fields = load_raw_rows(files)
    if remap_families:
        for row in raw_rows:
            mapped = WORKLOAD_FAMILY_MAP.get(row.get("workload", ""))
            if mapped:
                row["family"] = mapped
    provenance = check_provenance(raw_rows)
    kept_rows, duplicates, conflicts = deduplicate_rows(raw_rows, raw_fields)
    conflict_cells = {cell_key(dropped) for _kept, dropped in conflicts}
    cells = build_cells(kept_rows, conflict_cells)

    timings = build_timings_rows(cells)
    memory = build_memory_rows(cells)
    issues = build_issue_rows(cells, conflicts)
    leaderboard, skipped = build_leaderboard(cells)
    stats = compute_stats(
        files,
        raw_rows,
        kept_rows,
        duplicates,
        conflicts,
        cells,
        timings,
        memory,
        issues,
        leaderboard,
    )

    output_dir = Path(output)
    output_dir.mkdir(parents=True, exist_ok=True)

    rounds_fields = ["source", "source_line"] + list(raw_fields)
    rounds_rows = [
        {
            "source": row["_source"],
            "source_line": row["_line"],
            **{field: row.get(field, "") for field in raw_fields},
        }
        for row in kept_rows
    ]

    timing_fields = [
        "cell_id",
        "source_files",
        "family",
        "workload",
        "entities",
        "components",
        "types",
                "layout",
                "lane",
        "arm",
        "arm_version",
        "role",
        "arm_status",
        "cell_status",
        "rounds",
        "round_count",
        "ns_op_round_medians",
        "ns_op_median",
        "ns_op_min",
        "ns_op_max",
        "ns_op_range",
        "ns_entity_in_world_round_values",
        "ns_entity_in_world_median",
        "ns_entity_in_world_min",
        "ns_entity_in_world_max",
        "cv_round_values",
        "cv_median",
        "timing_status",
        "protocol",
        "samples",
        "warmup",
        "note",
    ]

    memory_fields = [
        "cell_id",
        "source_files",
        "family",
        "workload",
        "entities",
        "components",
        "types",
                "layout",
                "lane",
        "arm",
        "arm_version",
        "role",
        "arm_status",
        "cell_status",
    ]
    for field in MEMORY_FIELDS:
        memory_fields.extend(
            [
                f"{field}_median",
                f"{field}_min",
                f"{field}_max",
                f"{field}_status",
                f"{field}_tokens",
            ]
        )
    memory_fields.extend(
        [
            "allocs_observable",
            "allocs_observable_status",
            "allocs_observable_tokens",
            "note",
        ]
    )

    issue_fields = [
        "issue_id",
        "issue_scope",
        "issue_type",
        "arm_status",
        "cell_id",
        "cell_status",
        "family",
        "workload",
        "entities",
        "components",
        "types",
                "layout",
                "lane",
        "arm",
        "arm_version",
        "role",
        "rounds",
        "round_count",
        "validity_values",
        "note",
        "detail",
        "source_files",
    ]

    leaderboard_fields = [
        "group_level",
        "group_id",
        "group_label",
        "family",
        "workload",
        "workloads",
        "lane",
        "is_types",
        "is_block",
        "is_parallel",
        "metric",
        "metric_class",
        "unit",
        "lower_is_better",
        "place",
        "arm",
        "arm_version",
        "role",
        "is_best",
        "tied",
        "tie_count",
        "score",
        "geomean_ratio",
        "best_geomean_ratio",
        "participant_count",
        "participants",
        "valid_config_count",
        "ranked_config_count",
        "excluded_config_count",
        "excluded_configs",
        "workload_count",
        "round_count",
        "zero_baseline_config_count",
        "all_zero_config_count",
        "mixed_zero_config_count",
        "normalization",
        "zero_baseline_policy",
        "note",
    ]

    write_csv(output_dir / "rounds.csv", rounds_fields, rounds_rows)
    write_csv(output_dir / "timings.csv", timing_fields, timings)
    write_csv(output_dir / "memory.csv", memory_fields, memory)
    write_csv(output_dir / "issues.csv", issue_fields, issues)
    write_csv(output_dir / "leaderboard.csv", leaderboard_fields, leaderboard)
    report = render_report(
        output_dir,
        files,
        provenance,
        stats,
        cells,
        issues,
        leaderboard,
        skipped,
    )
    (output_dir / "report.md").write_text(report, encoding="utf-8")

    return {
        "output": str(output_dir),
        "stats": stats,
        "skipped_leaderboards": skipped,
    }


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=(
            "Generate raw-row timing, memory, issue, and leaderboard reports "
            "from frameworks sweep CSVs."
        )
    )
    parser.add_argument(
        "inputs",
        nargs="*",
        default=["results"],
        help="raw CSV files or directories (default: results)",
    )
    parser.add_argument(
        "--output",
        default="results/frameworks-sweep-report",
        help="report output directory (default: results/frameworks-sweep-report)",
    )
    parser.add_argument(
        "--remap-families",
        action="store_true",
        help="remap legacy family names by workload into the 10-family taxonomy",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    try:
        result = run_report(args.inputs, args.output, remap_families=args.remap_families)
    except ReportError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    stats = result["stats"]
    print(f"wrote reports to {result['output']}")
    print(
        "files={files} rows={kept_rows} cells={cells} gate={gate} invalid={invalid} "
        "mismatch_cells={mismatch_cells} instability_cells={instability_cells} "
        "timings={timings_rows} memory={memory_rows} issues={issue_rows} "
        "leaderboard={leaderboard_rows}".format(
            gate=stats["cell_status"].get("gate", 0),
            invalid=stats["cell_status"].get("invalid", 0),
            **stats,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
