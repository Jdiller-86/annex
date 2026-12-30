"""Recompute the published benchmark numbers from Annex --trace CSV files."""

import argparse
import csv
import json
from math import ceil, isclose, isfinite
from pathlib import Path
from statistics import fmean


def slowest_mean(samples):
    return fmean(sorted(samples, reverse=True)[:ceil(len(samples) / 100)])


def check_view(path, result):
    with path.open(encoding="utf-8", newline="") as file:
        rows = list(csv.DictReader(file))

    def check(name, reported, measured):
        # CSV time columns have six decimal places and JSON metrics have three.
        if not isclose(reported, measured, rel_tol=0, abs_tol=0.0015):
            raise ValueError(f"{path}: {name} reports {reported}, measured {measured}")

    n = len(rows)
    check("frames", result["frames"], n)
    if not n or any(int(row["frame"]) != i for i, row in enumerate(rows)):
        raise ValueError(f"{path}: missing, repeated or out-of-order samples")

    ms = [float(row["elapsed_ms"]) for row in rows]
    draws = [int(row["draws"]) for row in rows]
    if any(not isfinite(t) or t <= 0 for t in ms):
        raise ValueError(f"{path}: invalid frame interval")
    check("mean FPS", result["mean_fps"], 1000 / fmean(ms))
    check("1% low", result["low_1pct_fps"], 1000 / slowest_mean(ms))
    check("mean frame", result["mean_ms"], fmean(ms))
    ordered = sorted(ms)
    check("p95", result["p95_ms"], ordered[ceil(n * 0.95) - 1])
    check("p99", result["p99_ms"], ordered[ceil(n * 0.99) - 1])
    check("slowest frame", result["worst_ms"], max(ms))
    check("mean draws", result["mean_draws"], fmean(draws))
    check("max draws", result["max_draws"], max(draws))
    edits = [t for t, row in zip(ms, rows) if int(row["edit"])]
    check("edit frames", result["edit_frames"], len(edits))
    check("slowest edit", result["slowest_edit_ms"], max(edits, default=0))
    check("slowest tick", result["max_tick_ms"], max(float(row["tick_ms"]) for row in rows))
    for key in ("hud_draws", "instances", "chunks", "triangles"):
        check(key, result[f"mean_{key}"], fmean(int(row[key]) for row in rows))
    check("scene draws", result["mean_scene_draws"],
          fmean(total - int(row["hud_draws"]) for total, row in zip(draws, rows)))
    late = sum(t > 1000 / 165 for t in ms)
    check("over budget", result["frames_over_165_budget"], late)
    check("long intervals", result["intervals_above_1_5_refresh"], sum(t > 1500 / 165 for t in ms))
    if result["gpu"] is not None:
        gpu_ms = [float(row["gpu_ms"]) for row in rows]
        if any(not isfinite(t) or t < 0 for t in gpu_ms):
            raise ValueError(f"{path}: invalid GPU timing")
        check("mean GPU", result["gpu"]["mean_ms"], fmean(gpu_ms))
        check("p99 GPU", result["gpu"]["p99_ms"], sorted(gpu_ms)[ceil(n * 0.99) - 1])
        check("slowest GPU", result["gpu"]["worst_ms"], max(gpu_ms))
        check("GPU over budget", result["gpu"]["frames_over_165_budget"],
              sum(t > 1000 / 165 for t in gpu_ms))

    note = ""
    if "pacing_ms" in rows[0]:
        paced = [float(row["pacing_ms"]) for row in rows]
        if any(not isfinite(t) or t < 0 or t > total + 0.000002 for t, total in zip(paced, ms)):
            raise ValueError(f"{path}: invalid frame limiter timing")
        if any(paced):
            note = f", {fmean(paced):.3f} ms mean limiter wait (included)"
    if display := result.get("dxgi"):
        observed = sum(bool(row["shown_refresh"]) for row in rows)
        check("observed frames", display["observed_frames"], observed)
        check("missing frames", display["missing_frames"], n - observed)
        pairs = [(int(b["shown_refresh"]) - int(a["shown_refresh"])) % 2**32
                 for a, b in zip(rows, rows[1:]) if a["shown_refresh"] and b["shown_refresh"]]
        check("single refresh", display["single"], pairs.count(1))
        check("extra presents", display["extra_presents"], pairs.count(0))
        check("extra refreshes", display["extra_refreshes"], sum(d - 1 for d in pairs if 1 < d < 2**31))
        note = f", {observed}/{n} display observations"
        if display["every_frame_one_refresh"] or display["displayed_1pct_low_fps"] is not None:
            ids = [int(row["dxgi_submitted"]) for row in rows]
            refresh = [int(row["shown_refresh"]) for row in rows]
            check("first ID", display["first_id"], ids[0])
            check("last ID", display["last_id"], ids[-1])
            for i in range(1, n):
                if (ids[i] - ids[i - 1]) % 2**32 != 1:
                    raise ValueError(f"{path}: submission gap at frame {i}")
                if display["every_frame_one_refresh"] and (refresh[i] - refresh[i - 1]) % 2**32 != 1:
                    raise ValueError(f"{path}: display gap at frame {i}")
            if (low := display["displayed_1pct_low_fps"]) is not None:
                if any(int(row["sync_refresh"]) != r for row, r in zip(rows, refresh)):
                    raise ValueError(f"{path}: unmatched refresh timestamps")
                clock = [int(row["sync_qpc"]) for row in rows]
                delta = [b - a for a, b in zip(clock, clock[1:])]
                if min(delta) <= 0:
                    raise ValueError(f"{path}: non-increasing display timestamps")
                hz = display["qpc_frequency_hz"]
                check("display low", low, hz / slowest_mean(delta))
                check("refresh rate", display["measured_hz"],
                      hz * ((refresh[-1] - refresh[0]) % 2**32) / sum(delta))
                note += f", displayed low {low:.2f} FPS"

    print(f"{path.name}: {1000 / fmean(ms):.2f} FPS, 1% low {1000 / slowest_mean(ms):.2f}, "
          f"{fmean(draws):.2f} draws, {late}/{n} app intervals > 1000/165 ms{note}")


def check_crossings(path, report):
    """Verify the whole visit including all time behind the entry plan."""
    if not isinstance(report, dict) or len(report.get("events", [])) != 10:
        raise ValueError(f"{path}: missing household events")
    events = report["events"]
    with path.open(encoding="utf-8", newline="") as file:
        times = [float(row["elapsed_ms"]) for row in csv.DictReader(file)]
    first, second = events[0]["household"], events[5]["household"]
    if not first or not second or first == second:
        raise ValueError(f"{path}: expected two households")
    sequence = (first, first, None, first, None, second, None, first, first, None)
    cursor = 0
    cold, warm = [], []
    for i, (e, household) in enumerate(zip(events, sequence)):
        n, waiting = e["frames"], e["preparing_frames"]
        if (e["first"] != cursor or n <= 0 or cursor + n > len(times)
                or e["household"] != household or not 0 <= waiting < n):
            raise ValueError(f"{path}: wrong or incomplete transition {i}")
        if not isclose(e["first_frame_ms"], times[cursor], abs_tol=0.000002):
            raise ValueError(f"{path}: first frame omitted at {i}")
        live = sum(times[cursor:cursor + waiting + 1])
        cursor += n
        if e["incomplete_frames"] or e["blank_portrait_frames"]:
            raise ValueError(f"{path}: exposed unfinished people at {i}")
        if household is None:
            if e["residents"] or waiting or e["first_live_ms"] is not None:
                raise ValueError(f"{path}: household still active after leaving")
            continue
        if (not e["residents"] or not e["first_live_ms"]
                or not isclose(e["first_live_ms"], live, abs_tol=(waiting + 1) * 1e-6)
                or any(not t or not 0 < t <= e["first_live_ms"] for t in
                       (e["residents_ready_ms"], e["portraits_ready_ms"]))):
            raise ValueError(f"{path}: no complete first live frame at {i}")
        if i in (0, 5):
            cold.append(live)
        else:
            if waiting:
                raise ValueError(f"{path}: cached address had to be prepared again")
            warm.append(live)
    if cursor != len(times):
        raise ValueError(f"{path}: frames outside visit trace")
    print(f"  First visits {cold[0]:.1f} / {cold[1]:.1f} ms, "
          f"longest warm switch {max(warm):.1f} ms, no missing residents or portraits")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    require = parser.add_mutually_exclusive_group()
    require.add_argument("--require-budget", action="store_true",
                         help="Fail on VSync, a frame cap or any app or measured GPU interval over 1000/165 ms")
    require.add_argument("--require-refresh", action="store_true",
                         help="Require DXGI observations of every frame exactly one refresh apart")
    require.add_argument("--require-hz", type=int, metavar="HZ",
                         help="Require consecutive DXGI observations and a measured rate "
                              "rounding to HZ in every view (e.g. 165)")
    parser.add_argument("reports", nargs="+", type=Path, help="JSON reports with companion CSVs")
    args = parser.parse_args()
    if args.require_hz is not None and args.require_hz <= 0:
        parser.error("--require-hz requires a positive whole number")
    failed = []
    for path in args.reports:
        data = json.loads(path.read_text(encoding="utf-8"))
        if not data["samples"]:
            raise ValueError(f"{path}: empty report")
        print(f"{path.name} ({data['mode']}, {data['residents']:,} residents)")
        for view in data["samples"]:
            trace = path.with_suffix(f".{view['view']}.csv")
            check_view(trace, view)
            if view["view"] == "handoff":
                check_crossings(trace, data.get("crossings"))
            if args.require_budget:
                if (data["mode"] not in ("native-uncapped", "offscreen-gpu-wait")
                        or view["frames_over_165_budget"]
                        or (view["gpu"] and view["gpu"]["frames_over_165_budget"])):
                    failed.append(trace.name)
            if args.require_refresh or args.require_hz:
                display = view.get("dxgi") or {}
                if not display.get("every_frame_one_refresh"):
                    failed.append(f"{trace.name} (incomplete refresh sequence)")
                elif args.require_hz:
                    # Adaptive refresh can halve the rate without skipping any
                    # IDs. Require the complete clock series checked above.
                    measured = display.get("measured_hz")
                    if measured is None or display.get("displayed_1pct_low_fps") is None:
                        failed.append(f"{trace.name} (incomplete display timestamps)")
                    elif abs(measured - args.require_hz) >= 0.5:
                        failed.append(f"{trace.name} ({measured:.3f} Hz)")
    if failed:
        raise SystemExit("Target failed or could not be verified in " + ", ".join(failed))


if __name__ == "__main__":
    main()
