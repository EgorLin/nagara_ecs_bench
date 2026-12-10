#!/usr/bin/env python3
"""Generate pure-Python vertical SVG leaderboard charts from results/report/leaderboard.csv."""

from __future__ import annotations

import collections
import csv
import html
import math
from pathlib import Path
from typing import Callable

ROOT = Path(__file__).resolve().parents[1]
REPORT_DIR = ROOT / "results" / "report"
CHART_DIR = ROOT / "assets" / "charts"

ARMS = ["nagara_ecs", "hecs", "bevy_ecs", "shipyard", "flecs"]

ARM_SHORT = {
    "nagara_ecs": "nag",
    "hecs": "hecs",
    "bevy_ecs": "bevy",
    "shipyard": "ship",
    "flecs": "flecs",
}

ARM_COLORS = {
    "nagara_ecs": "#f59e0b",  # amber/orange
    "hecs": "#f87171",        # red
    "bevy_ecs": "#a78bfa",    # purple
    "shipyard": "#34d399",    # green
    "flecs": "#60a5fa",       # blue
}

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

FAMILY_WORKLOADS: dict[str, tuple[str, list[str]]] = {
    "creation": ("Creation", ["spawn_empty", "spawn_bundle", "spawn_batch", "spawn_mixed"]),
    "mutation": ("Mutation", ["add_components", "remove_components", "add_remove_c2"]),
    "despawn": ("Despawn", ["despawn_all_entities", "despawn_filtered_50pct"]),
    "read": ("Read", ["read_components", "read_components_block"]),
    "write": ("Write", ["write_components", "write_components_block"]),
    "query": (
        "Query",
        [
            "read_fragmented",
            "read_fragmented_block",
            "read_filtered",
            "read_optional",
            "unused_query",
            "multi_query",
        ],
    ),
    "tracking": ("Tracking", ["read_changed"]),
    "structural_iter": ("Structural Iteration", ["iter_despawn_10pct", "update_and_reap"]),
    "parallel": (
        "Parallel",
        ["par_write_components", "par_write_heavy", "par_write_heavy_block", "par_read_heavy"],
    ),
    "lookup": ("Lookup", ["random_entity_get", "random_entity_write"]),
}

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

CAP_RATIO = 6.0


def _sort_key(item: tuple[str, str]) -> tuple[int, int]:
    fam, lane = item
    fi = FAMILY_ORDER.index(fam) if fam in FAMILY_ORDER else 99
    li = LANE_ORDER.index(lane) if lane in LANE_ORDER else 99
    return (fi, li)


def _fmt_ratio(score: float) -> str:
    if score >= 100.0:
        return f"{score:.0f}"
    if score >= 10.0:
        return f"{score:.1f}"
    return f"{score:.2f}"


def render_leaderboard_svg(
    lb_rows: list[dict[str, str]],
    metric_class: str,
    title: str,
    subtitle: str,
    out_path: Path,
    min_participants: int = 2,
) -> None:
    grouped: dict[tuple[str, str], dict[str, tuple[float, int]]] = collections.defaultdict(dict)
    configs_map: dict[tuple[str, str], int] = {}

    for r in lb_rows:
        if r["group_level"] != "family" or r["metric_class"] != metric_class:
            continue
        if int(r["participant_count"]) < min_participants:
            continue
        key = (r["family"], r["lane"])
        grouped[key][r["arm"]] = (float(r["score"]), int(r["place"]))
        configs_map[key] = int(r["ranked_config_count"])

    # Ensure unmeasured families still render a panel matching the table
    for fam in FAMILY_ORDER:
        if not any(f == fam for f, _ in grouped):
            grouped[(fam, "base")] = {}
            configs_map[(fam, "base")] = 0

    keys = sorted(grouped, key=_sort_key)
    if not keys:
        return

    cols = 4
    rows = math.ceil(len(keys) / cols)
    width = 980
    outer_pad = 16
    header_h = 84
    col_gap = 12
    row_gap = 12
    panel_w = (width - 2 * outer_pad - (cols - 1) * col_gap) / cols
    panel_h = 186
    height = int(header_h + rows * panel_h + (rows - 1) * row_gap + outer_pad)

    svg: list[str] = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-label="{html.escape(title)}">',
        "  <defs>",
        "    <style>",
        "      .bg { fill: #0d1117; }",
        "      .outer { fill: #161b22; stroke: #30363d; stroke-width: 1; }",
        "      .panel { fill: #0d1117; stroke: #30363d; stroke-width: 1; }",
        "      .title { font: 700 18px system-ui, -apple-system, Segoe UI, sans-serif; fill: #f0f6fc; }",
        "      .sub { font: 400 12px system-ui, -apple-system, Segoe UI, sans-serif; fill: #8b949e; }",
        "      .ptitle { font: 700 12px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #e6edf3; }",
        "      .pcfg { font: 400 10.5px system-ui, -apple-system, Segoe UI, sans-serif; fill: #8b949e; }",
        "      .grid { stroke: #21262d; stroke-width: 0.9; stroke-dasharray: 2,2; }",
        "      .base { stroke: #30363d; stroke-width: 1.2; }",
        "      .yaxis { font: 500 9px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #6e7681; }",
        "      .xaxis { font: 600 9.5px system-ui, -apple-system, Segoe UI, sans-serif; fill: #9ca3af; }",
        "      .val { font: 600 9.5px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #c9d1d9; }",
        "      .val-best { font: 700 9.5px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #f0f6fc; }",
        "      .missing-box { fill: #161b22; stroke: #30363d; stroke-width: 1; stroke-dasharray: 2.5,2.5; }",
        "      .missing-txt { font: 600 9px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #6e7681; }",
        "      .legend { font: 600 11.5px system-ui, -apple-system, Segoe UI, sans-serif; fill: #e6edf3; }",
        "    </style>",
        "  </defs>",
        f'  <rect class="bg" width="{width}" height="{height}"/>',
        f'  <rect class="outer" x="6" y="6" width="{width - 12}" height="{height - 12}" rx="10"/>',
        f'  <text class="title" x="22" y="32">{html.escape(title)}</text>',
        f'  <text class="sub" x="22" y="50">{html.escape(subtitle)}</text>',
    ]

    # Legend (all 5 frameworks in fixed order)
    lx = 22
    for arm in ARMS:
        color = ARM_COLORS[arm]
        stroke = ' stroke="#fde68a" stroke-width="1"' if arm == "nagara_ecs" else ""
        svg.append(f'  <rect x="{lx}" y="61" width="12" height="12" rx="3" fill="{color}"{stroke}/>')
        svg.append(f'  <text class="legend" x="{lx + 17}" y="71">{html.escape(arm)}</text>')
        lx += 124

    for idx, (fam, lane) in enumerate(keys):
        r_idx = idx // cols
        c_idx = idx % cols
        px = outer_pad + c_idx * (panel_w + col_gap)
        py = header_h + r_idx * (panel_h + row_gap)

        arm_map = grouped[(fam, lane)]
        cfg = configs_map[(fam, lane)]
        cfg_label = f"{cfg} cfg" if cfg > 0 else "pending"

        svg.append(f'  <rect class="panel" x="{px:.1f}" y="{py:.1f}" width="{panel_w:.1f}" height="{panel_h:.1f}" rx="8"/>')
        svg.append(f'  <text class="ptitle" x="{px + 10:.1f}" y="{py + 19:.1f}">{html.escape(fam)} [{html.escape(lane)}]</text>')
        svg.append(f'  <text class="pcfg" x="{px + panel_w - 10:.1f}" y="{py + 19:.1f}" text-anchor="end">{html.escape(cfg_label)}</text>')

        plot_left = px + 26
        plot_right = px + panel_w - 10
        plot_top = py + 38
        plot_bot = py + panel_h - 24
        plot_h = plot_bot - plot_top
        plot_w = plot_right - plot_left

        def y_pos(ratio: float) -> float:
            clamped = min(max(ratio, 0.0), CAP_RATIO)
            return plot_bot - (clamped / CAP_RATIO) * plot_h

        # Horizontal reference gridlines at 1x, 2x, 4x, 6x
        for tick in (1, 2, 4, 6):
            gy = y_pos(float(tick))
            svg.append(f'  <line class="grid" x1="{plot_left:.1f}" y1="{gy:.1f}" x2="{plot_right:.1f}" y2="{gy:.1f}"/>')
            lbl = f"{tick}x+" if tick == 6 else f"{tick}x"
            svg.append(f'  <text class="yaxis" x="{plot_left - 4:.1f}" y="{gy + 3:.1f}" text-anchor="end">{lbl}</text>')

        svg.append(f'  <line class="base" x1="{plot_left:.1f}" y1="{plot_bot:.1f}" x2="{plot_right:.1f}" y2="{plot_bot:.1f}"/>')

        slot_w = plot_w / len(ARMS)
        bar_w = min(22.0, slot_w * 0.62)

        for a_idx, arm in enumerate(ARMS):
            cx = plot_left + (a_idx + 0.5) * slot_w
            bx = cx - bar_w / 2.0

            # Always render the arm tick label at the bottom
            svg.append(f'  <text class="xaxis" x="{cx:.1f}" y="{plot_bot + 13:.1f}" text-anchor="middle">{ARM_SHORT[arm]}</text>')

            if arm in arm_map:
                score, place = arm_map[arm]
                by = y_pos(score)
                bh = max(4.0, plot_bot - by)
                color = ARM_COLORS[arm]
                stroke = ' stroke="#fde68a" stroke-width="1"' if arm == "nagara_ecs" else ""
                svg.append(
                    f'  <rect x="{bx:.1f}" y="{by:.1f}" width="{bar_w:.1f}" height="{bh:.1f}" rx="2.5" fill="{color}"{stroke}/>'
                )
                if score > CAP_RATIO:
                    # Subtle cap notch at the top of a capped bar
                    svg.append(
                        f'  <line x1="{bx:.1f}" y1="{by + 4:.1f}" x2="{bx + bar_w:.1f}" y2="{by + 1:.1f}" stroke="#0d1117" stroke-width="1.5"/>'
                    )
                cls = "val-best" if place == 1 else "val"
                val_txt = _fmt_ratio(score)
                svg.append(
                    f'  <text class="{cls}" x="{cx:.1f}" y="{by - 4:.1f}" text-anchor="middle">{html.escape(val_txt)}</text>'
                )
            else:
                # Reserved empty slot clearly marking no data
                stub_h = 18.0
                stub_y = plot_bot - stub_h
                svg.append(
                    f'  <rect class="missing-box" x="{bx:.1f}" y="{stub_y:.1f}" width="{bar_w:.1f}" height="{stub_h:.1f}" rx="2"/>'
                )
                miss_lbl = "—"
                svg.append(
                    f'  <text class="missing-txt" x="{cx:.1f}" y="{stub_y + 12:.1f}" text-anchor="middle">{miss_lbl}</text>'
                )

    svg.append("</svg>\n")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text("\n".join(svg), encoding="utf-8")


def _fmt_ns(v: float) -> str:
    if v >= 10000:
        return f"{v / 1000:.0f}k"
    if v >= 1000:
        return f"{v / 1000:.1f}k"
    if v >= 100:
        return f"{v:.0f}"
    if v >= 10:
        return f"{v:.1f}"
    if v >= 1:
        return f"{v:.2f}"
    if v >= 0.01:
        return f"{v:.3f}"
    return f"{v:.4f}"


def _make_y_scale(
    values: list[float], plot_top: float, plot_bot: float
) -> tuple[bool, Callable[[float], float], list[tuple[float, str]]]:
    pos = [v for v in values if v > 0]
    if not pos:
        return (False, lambda _: plot_bot, [(0.0, "0")])

    vmin, vmax = min(pos), max(pos)
    plot_h = plot_bot - plot_top

    if vmax / vmin >= 8.0:
        lo_exp = math.floor(math.log10(vmin))
        hi_exp = math.ceil(math.log10(vmax))
        if lo_exp == hi_exp:
            hi_exp += 1
        if vmin / (10**lo_exp) < 1.18 and (hi_exp - lo_exp) <= 2:
            lo_exp -= 1

        log_min = min(float(lo_exp), math.log10(vmin * 0.65))
        log_max = max(float(hi_exp), math.log10(vmax * 1.15))
        lo_bound = 10**log_min
        hi_bound = 10**log_max

        decades = math.ceil(log_max) - math.floor(log_min)
        ticks: list[float] = []
        for e in range(math.floor(log_min), math.ceil(log_max) + 1):
            t1 = 10**e
            if lo_bound <= t1 <= hi_bound:
                ticks.append(float(t1))
            if decades <= 2:
                t3 = 3 * (10**e)
                if lo_bound <= t3 <= hi_bound:
                    ticks.append(float(t3))

        if len(ticks) > 5:
            step = (len(ticks) - 1) / 4.0
            ticks = [ticks[round(i * step)] for i in range(5)]

        def y_pos_log(v: float) -> float:
            clamped = max(v, lo_bound)
            frac = (math.log10(clamped) - log_min) / (log_max - log_min)
            return plot_bot - min(max(frac, 0.0), 1.0) * plot_h

        return (True, y_pos_log, [(t, _fmt_ns(t)) for t in ticks])

    raw = vmax * 1.15
    mag = 10 ** math.floor(math.log10(raw))
    mult = next(
        (m for m in (1.0, 1.2, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0) if m * mag >= raw),
        10.0,
    )
    y_max = mult * mag
    ticks_lin = [y_max * frac for frac in (0.25, 0.5, 0.75, 1.0)]

    def y_pos_lin(v: float) -> float:
        return plot_bot - (min(max(v, 0.0), y_max) / y_max) * plot_h

    return (False, y_pos_lin, [(t, _fmt_ns(t)) for t in ticks_lin])


def _deoverlap_labels(
    items: list[tuple[float, str, str]],
    min_y: float,
    max_y: float,
    min_gap: float = 11.0,
) -> list[tuple[float, str, str]]:
    if not items:
        return []
    ordered = sorted(items, key=lambda item: item[0])
    ys = [item[0] for item in ordered]
    ys[0] = max(min_y, min(max_y, ys[0]))
    for i in range(1, len(ys)):
        ys[i] = max(ys[i], ys[i - 1] + min_gap)
    if ys[-1] > max_y:
        ys[-1] = max_y
    for i in range(len(ys) - 2, -1, -1):
        ys[i] = min(ys[i], ys[i + 1] - min_gap)
    ys[0] = max(min_y, ys[0])
    return [(ys[i], ordered[i][1], ordered[i][2]) for i in range(len(ordered))]


def _family_svg_header(width: int, height: int, title: str, subtitle: str) -> list[str]:
    svg: list[str] = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" role="img" aria-label="{html.escape(title)}">',
        "  <defs>",
        "    <style>",
        "      .bg { fill: #0d1117; }",
        "      .outer { fill: #161b22; stroke: #30363d; stroke-width: 1; }",
        "      .panel { fill: #0d1117; stroke: #30363d; stroke-width: 1; }",
        "      .title { font: 700 18px system-ui, -apple-system, Segoe UI, sans-serif; fill: #f0f6fc; }",
        "      .sub { font: 400 12px system-ui, -apple-system, Segoe UI, sans-serif; fill: #8b949e; }",
        "      .ptitle { font: 700 11.5px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #e6edf3; }",
        "      .pcfg { font: 400 10px system-ui, -apple-system, Segoe UI, sans-serif; fill: #8b949e; }",
        "      .grid { stroke: #21262d; stroke-width: 0.9; stroke-dasharray: 2,2; }",
        "      .base { stroke: #30363d; stroke-width: 1.2; }",
        "      .yaxis { font: 500 9px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #6e7681; }",
        "      .xaxis { font: 600 9.5px system-ui, -apple-system, Segoe UI, sans-serif; fill: #9ca3af; }",
        "      .val { font: 600 9px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #c9d1d9; }",
        "      .val-best { font: 700 9px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #f0f6fc; }",
        "      .missing-box { fill: #161b22; stroke: #30363d; stroke-width: 1; stroke-dasharray: 2.5,2.5; }",
        "      .missing-txt { font: 600 9px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #6e7681; }",
        "      .legend { font: 600 11.5px system-ui, -apple-system, Segoe UI, sans-serif; fill: #e6edf3; }",
        "      .end-lbl { font: 600 9px ui-monospace, SFMono-Regular, Menlo, monospace; }",
        "    </style>",
        "  </defs>",
        f'  <rect class="bg" width="{width}" height="{height}"/>',
        f'  <rect class="outer" x="6" y="6" width="{width - 12}" height="{height - 12}" rx="10"/>',
        f'  <text class="title" x="22" y="32">{html.escape(title)}</text>',
        f'  <text class="sub" x="22" y="50">{html.escape(subtitle)}</text>',
    ]
    lx = 22
    for arm in ARMS:
        color = ARM_COLORS[arm]
        stroke = ' stroke="#fde68a" stroke-width="1"' if arm == "nagara_ecs" else ""
        svg.append(f'  <rect x="{lx}" y="61" width="12" height="12" rx="3" fill="{color}"{stroke}/>')
        svg.append(f'  <text class="legend" x="{lx + 17}" y="71">{html.escape(arm)}</text>')
        lx += 124
    return svg


def render_family_svg(
    timings_rows: list[dict[str, str]],
    family: str,
    out_path: Path,
) -> None:
    fam_title, workloads = FAMILY_WORKLOADS[family]
    data: dict[tuple[str, int, int, int, str], dict[str, tuple[float, str]]] = collections.defaultdict(dict)
    wl_axes: dict[str, set[tuple[int, int, int, str]]] = collections.defaultdict(set)

    for r in timings_rows:
        if r["family"] != family or not r["ns_entity_in_world_median"]:
            continue
        key = (
            r["workload"],
            int(r["entities"]),
            int(r["types"]),
            int(r["components"]),
            r["layout"],
        )
        data[key][r["arm"]] = (float(r["ns_entity_in_world_median"]), r["arm_status"])
        wl_axes[r["workload"]].add((key[1], key[2], key[3], key[4]))

    workload_rows: list[list[dict[str, object]]] = []
    for wl in workloads:
        axes = wl_axes.get(wl, set())
        if not axes:
            continue
        all_t = sorted({a[1] for a in axes})
        all_c = sorted({a[2] for a in axes})
        all_l = sorted({a[3] for a in axes})
        c0 = 2 if 2 in all_c else min(all_c)
        l0 = "dense" if "dense" in all_l else all_l[0]

        c_suffix = f", C={c0}" if len(all_c) > 1 else ""
        row_panels: list[dict[str, object]] = [
            {
                "kind": "bar",
                "title": f"{wl} (N=100k{c_suffix})",
                "cell": (wl, 100000, 1, c0, l0),
            },
            {
                "kind": "line",
                "title": f"{wl} — N scaling{c_suffix}",
                "x_labels": ["1k", "10k", "100k"],
                "cells": [(wl, n, 1, c0, l0) for n in (1000, 10000, 100000)],
            },
        ]

        if len(all_t) > 1:
            row_panels.append(
                {
                    "kind": "line",
                    "title": f"{wl} — T scaling (N=100k)",
                    "x_labels": [str(t) for t in all_t],
                    "cells": [
                        (wl, 100000, t, c0, "dense" if t == 1 else "type_fragmented")
                        for t in all_t
                    ],
                }
            )
        if len(all_c) > 1:
            row_panels.append(
                {
                    "kind": "line",
                    "title": f"{wl} — C scaling (N=100k)",
                    "x_labels": [f"C={c}" for c in all_c],
                    "cells": [(wl, 100000, 1, c, l0) for c in all_c],
                }
            )
        else:
            lay_order = [lay for lay in ("dense", "modular", "sparse", "random") if lay in all_l]
            lay_short = {"dense": "dense", "modular": "mod", "sparse": "sparse", "random": "rand"}
            if len(lay_order) > 1:
                row_panels.append(
                    {
                        "kind": "line",
                        "title": f"{wl} — layout (N=100k)",
                        "x_labels": [lay_short.get(lay, lay) for lay in lay_order],
                        "cells": [(wl, 100000, 1, c0, lay) for lay in lay_order],
                    }
                )

        workload_rows.append(row_panels)
        grouped_cells = [(n, t, c) for n, t, c, layout in axes if layout == "grouped"]
        if grouped_cells:
            n, t, c = max(
                grouped_cells,
                key=lambda cell: ((wl, *cell, "type_fragmented") in data, cell),
            )
            workload_rows.append([
                {
                    "kind": "line",
                    "title": f"{wl} — wide layouts (N={n:,}, T={t}, C={c})",
                    "x_labels": ["round-robin", "grouped"],
                    "cells": [
                        (wl, n, t, c, "type_fragmented"),
                        (wl, n, t, c, "grouped"),
                    ],
                },
            ])

    if not workload_rows:
        return

    width = 980
    outer_pad = 16
    header_h = 84
    col_gap = 12
    row_gap = 12
    panel_h = 196
    height = int(
        header_h + len(workload_rows) * panel_h + max(0, len(workload_rows) - 1) * row_gap + outer_pad
    )

    title = f"{fam_title} — Absolute Latency & Scaling (ns/entity, lower is better)"
    subtitle = (
        "Median ns/entity across 3 rounds (log scale auto-enabled when spread >= 8x; "
        "hollow dot / '*' = instability; '—' = unsupported)"
    )
    svg = _family_svg_header(width, height, title, subtitle)
    draw_arms = [a for a in ARMS if a != "nagara_ecs"] + ["nagara_ecs"]

    for r_idx, row_panels in enumerate(workload_rows):
        n_cols = len(row_panels)
        panel_w = (width - 2 * outer_pad - (n_cols - 1) * col_gap) / n_cols
        py = header_h + r_idx * (panel_h + row_gap)

        for c_idx, spec in enumerate(row_panels):
            px = outer_pad + c_idx * (panel_w + col_gap)
            svg.append(
                f'  <rect class="panel" x="{px:.1f}" y="{py:.1f}" width="{panel_w:.1f}" height="{panel_h:.1f}" rx="8"/>'
            )
            svg.append(
                f'  <text class="ptitle" x="{px + 10:.1f}" y="{py + 19:.1f}">{html.escape(str(spec["title"]))}</text>'
            )

            plot_top = py + 36
            plot_bot = py + panel_h - 24
            plot_left = px + 44

            if spec["kind"] == "bar":
                plot_right = px + panel_w - 12
                cell_key = spec["cell"]
                arm_map = data.get(cell_key, {})  # type: ignore[arg-type]
                vals = [v for v, _ in arm_map.values()]
                is_log, y_pos, ticks = _make_y_scale(vals, plot_top, plot_bot)
                badge = "log scale" if is_log else "ns/entity"
                svg.append(
                    f'  <text class="pcfg" x="{px + panel_w - 10:.1f}" y="{py + 19:.1f}" text-anchor="end">{badge}</text>'
                )

                for tv, tlbl in ticks:
                    gy = y_pos(tv)
                    svg.append(
                        f'  <line class="grid" x1="{plot_left:.1f}" y1="{gy:.1f}" x2="{plot_right:.1f}" y2="{gy:.1f}"/>'
                    )
                    svg.append(
                        f'  <text class="yaxis" x="{plot_left - 5:.1f}" y="{gy + 3:.1f}" text-anchor="end">{html.escape(tlbl)}</text>'
                    )
                svg.append(
                    f'  <line class="base" x1="{plot_left:.1f}" y1="{plot_bot:.1f}" x2="{plot_right:.1f}" y2="{plot_bot:.1f}"/>'
                )

                plot_w = plot_right - plot_left
                slot_w = plot_w / len(ARMS)
                bar_w = min(32.0, slot_w * 0.56)
                min_v = min(vals) if vals else None

                for a_idx, arm in enumerate(ARMS):
                    cx = plot_left + (a_idx + 0.5) * slot_w
                    bx = cx - bar_w / 2.0
                    svg.append(
                        f'  <text class="xaxis" x="{cx:.1f}" y="{plot_bot + 13:.1f}" text-anchor="middle">{ARM_SHORT[arm]}</text>'
                    )
                    if arm in arm_map:
                        val, st = arm_map[arm]
                        by = y_pos(val)
                        bh = max(4.0, plot_bot - by)
                        if by + bh > plot_bot:
                            by = plot_bot - bh
                        color = ARM_COLORS[arm]
                        stroke = ' stroke="#fde68a" stroke-width="1"' if arm == "nagara_ecs" else ""
                        svg.append(
                            f'  <rect x="{bx:.1f}" y="{by:.1f}" width="{bar_w:.1f}" height="{bh:.1f}" rx="2.5" fill="{color}"{stroke}/>'
                        )
                        is_best = min_v is not None and abs(val - min_v) <= 1e-12
                        cls = "val-best" if is_best else "val"
                        lbl = _fmt_ns(val) + ("*" if st != "gate" else "")
                        lbl_y = max(plot_top - 3.0, by - 4.0)
                        svg.append(
                            f'  <text class="{cls}" x="{cx:.1f}" y="{lbl_y:.1f}" text-anchor="middle">{html.escape(lbl)}</text>'
                        )
                    else:
                        stub_h = 18.0
                        stub_y = plot_bot - stub_h
                        svg.append(
                            f'  <rect class="missing-box" x="{bx:.1f}" y="{stub_y:.1f}" width="{bar_w:.1f}" height="{stub_h:.1f}" rx="2"/>'
                        )
                        svg.append(
                            f'  <text class="missing-txt" x="{cx:.1f}" y="{stub_y + 12:.1f}" text-anchor="middle">—</text>'
                        )
            else:
                plot_right = px + panel_w - 46
                x_labels: list[str] = spec["x_labels"]  # type: ignore[assignment]
                cells: list[tuple[str, int, int, int, str]] = spec["cells"]  # type: ignore[assignment]
                all_vals = [
                    val
                    for ck in cells
                    for val, _ in data.get(ck, {}).values()
                ]
                is_log, y_pos, ticks = _make_y_scale(all_vals, plot_top, plot_bot)
                badge = "log scale" if is_log else "ns/entity"
                svg.append(
                    f'  <text class="pcfg" x="{px + panel_w - 10:.1f}" y="{py + 19:.1f}" text-anchor="end">{badge}</text>'
                )

                for tv, tlbl in ticks:
                    gy = y_pos(tv)
                    svg.append(
                        f'  <line class="grid" x1="{plot_left:.1f}" y1="{gy:.1f}" x2="{plot_right:.1f}" y2="{gy:.1f}"/>'
                    )
                    svg.append(
                        f'  <text class="yaxis" x="{plot_left - 5:.1f}" y="{gy + 3:.1f}" text-anchor="end">{html.escape(tlbl)}</text>'
                    )
                svg.append(
                    f'  <line class="base" x1="{plot_left:.1f}" y1="{plot_bot:.1f}" x2="{plot_right:.1f}" y2="{plot_bot:.1f}"/>'
                )

                n_pts = len(cells)
                plot_w = plot_right - plot_left
                x_coords = [
                    plot_left + (i / max(1, n_pts - 1)) * plot_w
                    if n_pts > 1
                    else plot_left + plot_w / 2.0
                    for i in range(n_pts)
                ]
                for xi, xlbl in zip(x_coords, x_labels):
                    svg.append(
                        f'  <text class="xaxis" x="{xi:.1f}" y="{plot_bot + 13:.1f}" text-anchor="middle">{html.escape(xlbl)}</text>'
                    )

                end_items: list[tuple[float, str, str]] = []
                for arm in draw_arms:
                    pts: list[tuple[float, float, float, str]] = []
                    for xi, ck in zip(x_coords, cells):
                        arm_map = data.get(ck, {})
                        if arm in arm_map:
                            val, st = arm_map[arm]
                            pts.append((xi, y_pos(val), val, st))
                    if not pts:
                        continue
                    color = ARM_COLORS[arm]
                    sw = "2.5" if arm == "nagara_ecs" else "2.0"
                    if len(pts) >= 2:
                        pt_str = " ".join(f"{px_i:.1f},{py_i:.1f}" for px_i, py_i, _, _ in pts)
                        svg.append(
                            f'  <polyline points="{pt_str}" fill="none" stroke="{color}" stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round"/>'
                        )
                    rad = "3.8" if arm == "nagara_ecs" else "3.2"
                    for px_i, py_i, _, st in pts:
                        if st == "gate":
                            svg.append(
                                f'  <circle cx="{px_i:.1f}" cy="{py_i:.1f}" r="{rad}" fill="{color}"/>'
                            )
                        else:
                            svg.append(
                                f'  <circle cx="{px_i:.1f}" cy="{py_i:.1f}" r="{rad}" fill="#0d1117" stroke="{color}" stroke-width="1.8"/>'
                            )
                    _, last_y, last_v, _ = pts[-1]
                    end_items.append((last_y, color, _fmt_ns(last_v)))

                for ly, color, txt in _deoverlap_labels(end_items, plot_top, plot_bot):
                    svg.append(
                        f'  <text class="end-lbl" x="{plot_right + 6:.1f}" y="{ly + 3:.1f}" fill="{color}">{html.escape(txt)}</text>'
                    )

    svg.append("</svg>\n")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text("\n".join(svg), encoding="utf-8")


def generate_all(report_dir: Path = REPORT_DIR, chart_dir: Path = CHART_DIR) -> None:
    lb_rows = list(csv.DictReader((report_dir / "leaderboard.csv").open(encoding="utf-8")))
    render_leaderboard_svg(
        lb_rows,
        "timing",
        "Speed Leaderboard by Family & Lane (lower is better)",
        "Geometric mean ratio vs fastest arm per config (1.00 = fastest; bars capped at 6x; '—' = unsupported)",
        chart_dir / "speed_leaderboard.svg",
    )
    render_leaderboard_svg(
        lb_rows,
        "live_bytes",
        "Memory Footprint Leaderboard by Family & Lane (lower is better)",
        "Live heap bytes/entity geometric mean ratio (1.00 = smallest; bars capped at 6x; '—' = unsupported)",
        chart_dir / "memory_leaderboard.svg",
    )
    timings_rows = list(csv.DictReader((report_dir / "timings.csv").open(encoding="utf-8")))
    for fam in FAMILY_ORDER:
        render_family_svg(timings_rows, fam, chart_dir / f"family_{fam}.svg")


if __name__ == "__main__":
    generate_all()
    print("Vertical SVG charts generated successfully.")
