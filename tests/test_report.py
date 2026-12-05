#!/usr/bin/env python3
"""Report-only smoke tests for scripts/report.py.

Run from bench/:
    python3 -m unittest tests/test_report.py -v
"""

from __future__ import annotations

import csv
import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "report.py"

_spec = importlib.util.spec_from_file_location("report", SCRIPT)
assert _spec is not None and _spec.loader is not None
report = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(report)

FIELDS = [
    "checklist_revision",
    "family",
    "workload",
    "entities",
    "components",
    "types",
    "layout",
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
    "load",
    "host",
    "rustc",
    "commit",
    "allocator",
    "protocol",
    "validity",
    "note",
]

ARM_VERSION = {
    "nagara_ecs": "0.1.0",
    "hecs": "0.11.2",
    "bevy_ecs": "0.20.0",
    "flecs": "0.2.2",
}
ARM_ROLE = {
    "nagara_ecs": "subject",
    "hecs": "gate",
    "bevy_ecs": "gate",
    "flecs": "gate",
}


def make_row(
    family: str,
    workload: str,
    arm: str,
    round_number: int,
    *,
    ns_op: str = "",
    allocs_op: str = "",
    live: str = "",
    validity: str = "gate",
    note: str = "subject_spread=1.000; ratio_spread=1.000",
    protocol: str = "gate",
    entities: str = "1000",
) -> dict[str, str]:
    try:
        ns_entity = report.fmt_number(float(ns_op) / float(entities))
    except (TypeError, ValueError):
        ns_entity = ""
    return {
        "checklist_revision": "v1",
        "family": family,
        "workload": workload,
        "entities": entities,
        "components": "2",
        "types": "1",
        "layout": "dense",
        "arm": arm,
        "arm_version": ARM_VERSION.get(arm, "test"),
        "role": ARM_ROLE.get(arm, "gate"),
        "round": str(round_number),
        "samples": "30",
        "warmup": "5",
        "ns_op": ns_op,
        "ns_entity": ns_entity,
        "cv": "1.00",
        "ratio": "",
        "allocs_op": allocs_op,
        "bytes_op": allocs_op,
        "setup_allocs": "0",
        "setup_bytes": "0",
        "live_bytes_entity": live,
        "peak_bytes_entity": live,
        "after_drop_bytes": "0",
        "allocs_observable": "false" if allocs_op == "n/a" else ("true" if allocs_op else ""),
        "load": "0.10",
        "host": "test-host",
        "rustc": "rustc test",
        "commit": "deadbeef",
        "allocator": "system",
        "protocol": protocol,
        "validity": validity,
        "note": note,
    }


def add_cell(
    rows: list[dict[str, str]],
    family: str,
    workload: str,
    *,
    ns: dict[str, float | None],
    allocs: dict[str, str],
    live: dict[str, str],
    notes: dict[str, str] | None = None,
    validity: dict[str, str] | None = None,
) -> None:
    notes = notes or {}
    validity = validity or {}
    for arm, value in ns.items():
        for round_number in (1, 2, 3):
            rows.append(
                make_row(
                    family,
                    workload,
                    arm,
                    round_number,
                    ns_op="" if value is None else report.fmt_number(value),
                    allocs_op=allocs.get(arm, ""),
                    live=live.get(arm, ""),
                    validity=validity.get(arm, "gate"),
                    note=notes.get(arm, "subject_spread=1.000; ratio_spread=1.000"),
                )
            )


def write_input(directory: Path, rows: list[dict[str, str]]) -> Path:
    input_dir = directory / "input"
    input_dir.mkdir()
    path = input_dir / "sweep-synthetic.csv"
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=FIELDS, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    return input_dir


def read_csv(path: Path) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as handle:
        return list(csv.DictReader(handle))


class ReportFrameworksTests(unittest.TestCase):
    def test_failed_postconditions_are_not_instability(self) -> None:
        for workload, note in (
            ("par_write_components", "par_write_components entity 17 is missing"),
            ("despawn_all_entities", "despawn_all_entities left original entity 0 alive"),
        ):
            row = make_row("parallel", workload, "nagara_ecs", 1, validity="invalid", note=note)
            self.assertEqual(report.classify_arm([row]), ("postcondition_failed", note))

    def test_invalid_unsupported_dedup_and_ranking(self) -> None:
        rows: list[dict[str, str]] = []
        # Valid base cell: median 100/150/200 ns; allocation and live values
        # separate the timing and memory participants.
        add_cell(
            rows,
            "iteration",
            "read_components",
            ns={"hecs": 100, "flecs": 150, "nagara_ecs": 200},
            allocs={"hecs": "4", "flecs": "n/a", "nagara_ecs": "2"},
            live={"hecs": "10", "flecs": "n/a", "nagara_ecs": "20"},
        )
        # Valid block cell with one unsupported arm.  Unsupported must keep a
        # timing row and an issue, but must not invalidate the cell.
        add_cell(
            rows,
            "iteration",
            "read_components_block",
            ns={"hecs": None, "flecs": 150, "nagara_ecs": 300},
            allocs={"hecs": "", "flecs": "n/a", "nagara_ecs": "1"},
            live={"hecs": "", "flecs": "n/a", "nagara_ecs": "30"},
            notes={"hecs": "unsupported: no contiguous-block API"},
            validity={"hecs": "invalid"},
        )
        # Invalid cell: a count mismatch blocks the other measured arm, even
        # though its note still contains the ordinary stability metadata.
        add_cell(
            rows,
            "iteration",
            "read_changed",
            ns={"bevy_ecs": 50, "hecs": None, "nagara_ecs": 60},
            allocs={"bevy_ecs": "0", "hecs": "", "nagara_ecs": "0"},
            live={"bevy_ecs": "5", "hecs": "", "nagara_ecs": "6"},
            notes={
                "bevy_ecs": "count mismatch: expected 128, observed 1000",
                "hecs": "unsupported: no dynamic Changed filter",
                "nagara_ecs": "subject_spread=1.003; ratio_spread=1.000",
            },
            validity={
                "bevy_ecs": "invalid",
                "hecs": "invalid",
                "nagara_ecs": "invalid",
            },
        )
        # Mixed zero baseline: nagara=0, hecs=4.  Zero must be best without
        # dividing by zero.
        add_cell(
            rows,
            "mutation",
            "add_components",
            ns={"hecs": 100, "nagara_ecs": 100},
            allocs={"hecs": "4", "nagara_ecs": "0"},
            live={"hecs": "10", "nagara_ecs": "10"},
        )
        # All-zero baseline: both arms tie at the best allocation score.
        add_cell(
            rows,
            "lookup",
            "random_entity_get",
            ns={"hecs": 100, "nagara_ecs": 100},
            allocs={"hecs": "0", "nagara_ecs": "0"},
            live={"hecs": "10", "nagara_ecs": "10"},
        )

        # Exact duplicate row: rounds.csv and round aggregation must dedupe it.
        rows.append(dict(rows[0]))

        with tempfile.TemporaryDirectory() as temp:
            temp_dir = Path(temp)
            input_dir = write_input(temp_dir, rows)
            output_dir = temp_dir / "report"
            result = report.run_report([str(input_dir)], str(output_dir))
            stats = result["stats"]

            self.assertEqual(stats["files"], 1)
            self.assertEqual(stats["raw_rows"], 40)
            self.assertEqual(stats["duplicate_rows_removed"], 1)
            self.assertEqual(stats["kept_rows"], 39)
            self.assertEqual(stats["cells"], 5)
            self.assertEqual(stats["cell_status"].get("gate"), 4)
            self.assertEqual(stats["cell_status"].get("invalid"), 1)
            self.assertEqual(stats["mismatch_cells"], 1)
            self.assertEqual(stats["instability_cells"], 0)
            self.assertEqual(stats["timings_rows"], 13)
            self.assertEqual(stats["memory_rows"], 13)
            self.assertEqual(stats["issue_rows"], 4)

            rounds = read_csv(output_dir / "rounds.csv")
            self.assertEqual(len(rounds), 39)
            self.assertTrue(all(row["source"].endswith("sweep-synthetic.csv") for row in rounds))
            # Unsupported rows stay in the raw round table.
            self.assertTrue(
                any(
                    row["workload"] == "read_changed"
                    and row["arm"] == "hecs"
                    and row["ns_op"] == ""
                    for row in rounds
                )
            )

            timings = read_csv(output_dir / "timings.csv")
            timing_map = {(row["workload"], row["arm"]): row for row in timings}
            self.assertEqual(timing_map[("read_components", "hecs")]["ns_op_median"], "100")
            self.assertEqual(timing_map[("read_components", "hecs")]["ns_entity_in_world_median"], "0.1")
            self.assertEqual(timing_map[("read_components", "hecs")]["ns_op_range"], "0")
            self.assertEqual(timing_map[("read_components_block", "hecs")]["arm_status"], "unsupported")
            self.assertEqual(timing_map[("read_components_block", "hecs")]["timing_status"], "blank")
            self.assertEqual(timing_map[("read_components_block", "hecs")]["ns_op_median"], "")

            memory = read_csv(output_dir / "memory.csv")
            memory_map = {(row["workload"], row["arm"]): row for row in memory}
            self.assertEqual(memory_map[("read_components", "flecs")]["allocs_op_status"], "n/a")
            self.assertEqual(memory_map[("read_components", "flecs")]["allocs_op_tokens"], "n/a;n/a;n/a")
            self.assertEqual(memory_map[("read_components", "flecs")]["allocs_observable"], "false")
            self.assertEqual(memory_map[("read_components", "nagara_ecs")]["allocs_op_median"], "2")
            self.assertEqual(memory_map[("read_components", "nagara_ecs")]["allocs_op_status"], "observed")

            issues = read_csv(output_dir / "issues.csv")
            issue_types = {(row["workload"], row["arm"]): row["issue_type"] for row in issues}
            self.assertEqual(issue_types[("read_components_block", "hecs")], "unsupported")
            self.assertEqual(issue_types[("read_changed", "bevy_ecs")], "count_mismatch")
            self.assertEqual(issue_types[("read_changed", "nagara_ecs")], "blocked_by_correctness")
            self.assertEqual(issue_types[("read_changed", "hecs")], "unsupported")

            leaderboard = read_csv(output_dir / "leaderboard.csv")
            self.assertFalse(
                any(
                    "nan" in row["score"].lower() or "inf" in row["score"].lower()
                    for row in leaderboard
                )
            )

            def group_rows(group_id: str, metric: str) -> list[dict[str, str]]:
                return [
                    row
                    for row in leaderboard
                    if row["group_level"] == "workload"
                    and row["group_id"] == group_id
                    and row["metric"] == metric
                ]

            timing_rows = group_rows("iteration/read_components/base", "ns_op")
            self.assertEqual(
                [(row["place"], row["arm"], row["score"]) for row in timing_rows],
                [("1", "hecs", "1.000000000"), ("2", "flecs", "1.500000000"), ("3", "nagara_ecs", "2.000000000")],
            )
            self.assertEqual({row["participant_count"] for row in timing_rows}, {"3"})

            live_rows = group_rows("iteration/read_components/base", "live_bytes_entity")
            by_arm = {row["arm"]: row for row in live_rows}
            self.assertEqual(by_arm["hecs"]["score"], "1.000000000")
            self.assertEqual(by_arm["nagara_ecs"]["score"], "2.000000000")
            self.assertNotIn("flecs", by_arm)  # n/a is excluded, never zero

            mixed_zero = group_rows("mutation/add_components/base", "allocs_op")
            mixed_by_arm = {row["arm"]: row for row in mixed_zero}
            self.assertEqual(mixed_by_arm["nagara_ecs"]["score"], "1.000000000")
            self.assertEqual(mixed_by_arm["hecs"]["score"], "2.000000000")
            self.assertEqual({row["mixed_zero_config_count"] for row in mixed_zero}, {"1"})

            all_zero = group_rows("lookup/random_entity_get/base", "allocs_op")
            self.assertEqual({row["place"] for row in all_zero}, {"1"})
            self.assertEqual({row["score"] for row in all_zero}, {"1.000000000"})
            self.assertTrue(all(row["tied"] == "true" for row in all_zero))
            self.assertTrue(all(row["tie_count"] == "2" for row in all_zero))

            report_text = (output_dir / "report.md").read_text(encoding="utf-8")
            self.assertIn("Gate-valid cells | 4", report_text)
            self.assertIn("Invalid cells | 1", report_text)

    def test_excluded_config_count_includes_invalid_configs(self) -> None:
        rows: list[dict[str, str]] = []
        add_cell(
            rows,
            "iteration",
            "read_components",
            ns={"hecs": 100, "nagara_ecs": 200},
            allocs={"hecs": "1", "nagara_ecs": "2"},
            live={"hecs": "10", "nagara_ecs": "20"},
        )
        add_cell(
            rows,
            "iteration",
            "read_changed",
            ns={"hecs": None, "nagara_ecs": 50},
            allocs={"hecs": "", "nagara_ecs": "0"},
            live={"hecs": "", "nagara_ecs": "5"},
            notes={
                "hecs": "unsupported: no dynamic Changed filter",
                "nagara_ecs": "count mismatch: expected 128, observed 1000",
            },
            validity={"hecs": "invalid", "nagara_ecs": "invalid"},
        )

        with tempfile.TemporaryDirectory() as temp:
            temp_dir = Path(temp)
            input_dir = write_input(temp_dir, rows)
            output_dir = temp_dir / "report"
            report.run_report([str(input_dir)], str(output_dir))

            leaderboard = read_csv(output_dir / "leaderboard.csv")
            family_rows = [
                row
                for row in leaderboard
                if row["group_level"] == "family"
                and row["group_id"] == "iteration/base"
                and row["metric"] == "ns_op"
            ]
            self.assertTrue(family_rows)
            for row in family_rows:
                self.assertEqual(row["valid_config_count"], "1")
                self.assertEqual(row["ranked_config_count"], "1")
                self.assertEqual(row["excluded_config_count"], "1")
                self.assertIn("iteration/read_changed", row["excluded_configs"])
                self.assertIn("invalid config=1", row["note"])

    def test_conflicting_duplicate_round_marks_cell_invalid(self) -> None:
        rows: list[dict[str, str]] = []
        add_cell(
            rows,
            "mutation",
            "remove_components",
            ns={"hecs": 100, "nagara_ecs": 200},
            allocs={"hecs": "1", "nagara_ecs": "0"},
            live={"hecs": "10", "nagara_ecs": "20"},
        )
        conflict = dict(rows[0])
        conflict["ns_op"] = "9999"
        conflict["ns_entity"] = "9.999"
        rows.append(conflict)

        with tempfile.TemporaryDirectory() as temp:
            temp_dir = Path(temp)
            input_dir = write_input(temp_dir, rows)
            output_dir = temp_dir / "report"
            result = report.run_report([str(input_dir)], str(output_dir))
            self.assertEqual(result["stats"]["conflict_rows_removed"], 1)
            self.assertEqual(result["stats"]["cell_status"].get("invalid"), 1)
            issues = read_csv(output_dir / "issues.csv")
            self.assertTrue(any(row["issue_type"] == "duplicate_round_conflict" for row in issues))

    def test_rank_scores_has_explicit_ties(self) -> None:
        ranked = report.rank_scores({"a": 1.0, "b": 1.0, "c": 1.5})
        places = {row["arm"]: row["place"] for row in ranked}
        ties = {row["arm"]: row["tie_count"] for row in ranked}
        self.assertEqual(places, {"a": 1, "b": 1, "c": 3})
        self.assertEqual(ties, {"a": 2, "b": 2, "c": 1})

    def test_mixed_provenance_is_rejected(self) -> None:
        rows: list[dict[str, str]] = []
        add_cell(
            rows,
            "lookup",
            "random_entity_get",
            ns={"hecs": 100, "nagara_ecs": 100},
            allocs={"hecs": "0", "nagara_ecs": "0"},
            live={"hecs": "10", "nagara_ecs": "10"},
        )
        rows[1]["commit"] = "different-commit"

        with tempfile.TemporaryDirectory() as temp:
            temp_dir = Path(temp)
            input_dir = write_input(temp_dir, rows)
            with self.assertRaises(report.ReportError):
                report.run_report([str(input_dir)], str(temp_dir / "report"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
