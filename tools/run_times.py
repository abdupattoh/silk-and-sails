#!/usr/bin/env python3
"""What each run cost and how much it told: minutes from the branch `runs`, where every machine
notes the start and the end of a run, or from the `Time:` line of newer results; and how many of its figures moved
clearly, in all and by 1600.

  git fetch origin runs && tools/run_times.py [R-086 R-087 ...]
"""
import glob
import re
import subprocess
import sys

log = subprocess.run(["git", "log", "--reverse", "--format=%ct|%s", "origin/runs"], capture_output=True, text=True, check=True).stdout
start, minutes = {}, {}
for line in log.splitlines():
    at, said = line.split("|", 1)
    if took := re.search(r" takes (R-\d+)", said):
        start[took[1]] = int(at)
    elif (done := re.search(r": (R-\d+)", said)) and done[1] in start:
        minutes[done[1]] = (int(at) - start[done[1]]) / 60

asked = sys.argv[1:]
print(f"{'run':6}{'min':>5}{'world-years':>12}{'clear':>6}{'of':>5}{'by 1600':>8}{'an hour':>8}  what")
total = [0.0, 0, 0]
for path in sorted(glob.glob("docs/results/R-*.md")):
    run = re.search(r"R-\d+", path)[0]
    text = open(path).read()
    if timed := re.search(r"^- Time: (\d+) min", text, re.M):
        minutes[run] = float(timed[1])
    if run not in minutes or (asked and run not in asked):
        continue
    clear = early = figures = years = year = 0
    for line in text.splitlines():
        if at := re.search(r"(\d+) maps, (\d+) histories each, (\d+) years \(to (\d+)\)", line):
            year = int(at[4])
            years = max(years, 2 * int(at[1]) * int(at[2]) * int(at[3]))
        elif " with change " in line:
            figures += 1
            if "(noise)" not in line:
                clear += 1
                early += year <= 1600
    took = minutes[run]
    if figures:
        total = [total[0] + took, total[1] + clear, total[2] + figures]
    rate = f"{clear / took * 60:8.0f}" if figures else f"{'':8}"
    print(f"{run:6}{took:5.0f}{years or '':>12}{clear if figures else '':>6}{figures or '':>5}{early if figures else '':>8}{rate}  {path.split('/')[-1][6:-3]}")
print(f"\n{sum(m for r, m in minutes.items() if not asked or r in asked) / 60:.1f} hours in all; those with paired figures {total[0] / 60:.1f} hours, {total[1]} of {total[2]} figures moved clearly")
