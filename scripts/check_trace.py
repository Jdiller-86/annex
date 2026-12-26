"""Recompute the published benchmark numbers from Annex --trace CSV files."""

import argparse
import csv
import json
from math import ceil, isclose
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
    check("mean FPS", result["mean_fps"], 1000 / fmean(ms))
    check("1% low", result["low_1pct_fps"], 1000 / slowest_mean(ms))
    check("mean frame", result["mean_ms"], fmean(ms))
    check("p99", result["p99_ms"], sorted(ms)[ceil(n * 0.99) - 1])
    check("slowest frame", result["worst_ms"], max(ms))
    check("mean draws", result["mean_draws"], fmean(draws))
    check("max draws", result["max_draws"], max(draws))
    check("edit frames", result["edit_frames"], sum(int(row["edit"]) for row in rows))
    late = sum(t > 1000 / 165 for t in ms)
    check("over budget", result["frames_over_165_budget"], late)
    if result["gpu"] is not None:
        gpu_ms = [float(row["gpu_ms"]) for row in rows]
        check("mean GPU", result["gpu"]["mean_ms"], fmean(gpu_ms))
        check("slowest GPU", result["gpu"]["worst_ms"], max(gpu_ms))

    note = ""
    if display := result.get("dxgi"):
        observed = sum(bool(row["shown_refresh"]) for row in rows)
        check("observed frames", display["observed_frames"], observed)
        check("missing frames", display["missing_frames"], n - observed)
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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path, help="JSON reports with companion CSVs")
    args = parser.parse_args()
    for path in args.reports:
        data = json.loads(path.read_text(encoding="utf-8"))
        if not data["samples"]:
            raise ValueError(f"{path}: empty report")
        print(f"{path.name} ({data['mode']}, {data['residents']:,} residents)")
        for view in data["samples"]:
            check_view(path.with_suffix(f".{view['view']}.csv"), view)


if __name__ == "__main__":
    main()
