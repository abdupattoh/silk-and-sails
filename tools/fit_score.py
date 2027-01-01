#!/usr/bin/env python3
"""How far runs lie from history: tools/fit_score.py britain R-086 R-091 ...

Reads the result files and the bands of docs/historical_benchmarks.toml. "Off" is how far a
figure lies outside its band, as a percentage of the band's middle, averaged over all dates
and measures; 0 is inside every band. It shows where we are far off. It is not a target to
push down (D-060), and a run can score well for a wrong reason: see
docs/reviews/2027-01-01-tuning-plan-449.md.
"""
import glob
import re
import statistics
import sys
import tomllib

# The benchmark's id, and the scorecard's row that is measured the same way.
ROWS = {
    "people": "people, times day 0",
    "towns": "people in towns of 5,000 and more",
    "capital": "largest town, share of all people",
    "land": "work: the land, woods and sea",
    "industry": "work: industry, mining, building",
    "services": "work: services and carrying",
    "births": "born a year per 1,000",
}
LINE = re.compile(r"(.{42})\s*(-?[\d.]+)\S?\s+±\s+[\d.]+\s+with change\s+([+-][\d.]+)")


def read(path):
    """{year: {row: (without the change, with it)}}"""
    years = {}
    for part in re.split(r"\n(?=packs/)", open(path).read()):
        year = re.search(r"years \(to (\d+)\)", part)
        rows = [m for m in map(LINE.match, part.split("\n")) if m]
        if year and rows:
            years[int(year[1])] = {m[1].strip(): (float(m[2]), float(m[2]) + float(m[3])) for m in rows}
    return years


def band(bands, year):
    for (y0, l0, h0), (y1, l1, h1) in zip(bands, bands[1:]):
        if y0 <= year <= y1:
            f = (year - y0) / (y1 - y0)
            return l0 + f * (l1 - l0), h0 + f * (h1 - h0)


def score(years, side, region, benchmarks):
    """[(measure, year, percent off its band)]"""
    cells = []
    for b in benchmarks:
        bands = b["sets"].get(region, {}).get("bands", [])
        for year, rows in years.items():
            edges, value = band(bands, year), rows.get(ROWS.get(b["id"]))
            if edges and value:
                low, high = edges
                cells.append((b["id"], year, 200 * max(0, low - value[side], value[side] - high) / (low + high)))
    return cells


def main():
    region, runs = sys.argv[1], sys.argv[2:]
    benchmarks = tomllib.load(open("docs/historical_benchmarks.toml", "rb"))["benchmark"]
    mean = lambda values: f"{statistics.mean(values):.0f}%" if values else "-"
    print("run    side     in band  to 1750  after  " + "  ".join(ROWS))
    for run in runs:
        years = read(glob.glob(f"docs/results/{run}-*.md")[0])
        for side, name in enumerate(("without", "with")):
            cells = score(years, side, region, benchmarks)
            inside = f"{sum(off == 0 for *_, off in cells)}/{len(cells)}"
            early, late = mean([o for _, y, o in cells if y <= 1750]), mean([o for _, y, o in cells if y > 1750])
            by = "  ".join(f"{mean([o for m, _, o in cells if m == row]):>{len(row)}}" for row in ROWS)
            print(f"{run}  {name:7}  {inside:>7}  {early:>7}  {late:>5}  {by}")


if __name__ == "__main__":
    main()
