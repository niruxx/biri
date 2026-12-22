"""Summarize a single steady-state Niri trace from stdin."""

import argparse
import math
import re
import statistics
import sys
from collections import defaultdict

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output")
parser.add_argument("hz", type=float)
args = parser.parse_args()
if not math.isfinite(args.hz) or args.hz <= 0:
    parser.error("expected positive refresh rate in Hz")
period = 1000 / args.hz
events = defaultdict(list)
ansi = re.compile(r"\x1b\[[0-9;]*m")
for line in sys.stdin:
    line = ansi.sub("", line)
    if "virtual presentation" in line:
        kind = "presentation"
    elif "screencopy ready" in line:
        kind = "screencopy"
    else:
        continue
    if f"output={args.output} " not in line.rstrip() + " ":
        continue
    fields = dict(re.findall(r"\b(\w+)=([0-9]+|true|false)\b", line))
    if "time_ns" not in fields:
        continue
    if kind == "screencopy":
        kind += f" dmabuf={fields['dmabuf']} damage={fields['damage']}"
    events[kind].append(fields)


def p99(values):
    return sorted(values)[math.ceil(len(values) * 0.99) - 1]


if not events:
    sys.exit("No matching events. Check output name and trace filters.")
for kind, rows in events.items():
    times = [int(r["time_ns"]) for r in rows]
    intervals = [(b - a) / 1e6 for a, b in zip(times, times[1:])]
    if not intervals:
        print(kind, "only one event")
        continue
    if min(intervals) <= 0:
        sys.exit("Expected increasing timestamps. Check for mixed sessions.")
    errors = [abs(d - period) for d in intervals]
    print(f"{kind} ({len(intervals)} intervals)")
    print(f"  {1000 / statistics.mean(intervals):.2f} fps, "
          f"median {statistics.median(intervals):.3f} ms, p99 {p99(intervals):.3f} ms, "
          f"max {max(intervals):.3f} ms")
    print(f"  p99 absolute error {p99(errors):.3f} ms, "
          f"gaps over 1.5 periods {sum(d > 1.5 * period for d in intervals)}")
    if kind == "presentation":
        seq = [int(r["sequence"]) for r in rows]
        if any(b <= a for a, b in zip(seq, seq[1:])):
            sys.exit("Sequence reset or duplicate. Check for output recreation.")
        print(f"  skipped slots {seq[-1] - seq[0] - len(intervals)}")
    else:
        delays = [(t - int(r["submit_ns"])) / 1e6 for t, r in zip(times, rows)]
        print(f"  p99 submit-to-ready {p99(delays):.3f} ms")
