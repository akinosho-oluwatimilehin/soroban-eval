#!/usr/bin/env python3
"""Draw the pass rates of the saved benchmark runs, with and without the Stellar skill.

    python runner/chart.py      # writes results.svg

Reads results/benchmark/. It calls no model and grades nothing.
"""
import json, sys
from html import escape
from pathlib import Path

from grade import ROOT

SERIES = [("plain", "Without skill", "#9ecae1"), ("skill", "With skill", "#08519c")]
LEFT, BAR, WIDTH = 220, 400, 700  # start and full length of a bar, width of the image
TOP, ROW, THICK = 64, 38, 13      # height of a title, distance of two tasks, thickness of a bar


def load(folder: Path) -> list:
    return [json.loads(p.read_text(encoding="utf-8")) for p in sorted(folder.rglob("result.json"))]


def draw(results: list) -> str:
    parts, y = [], 16

    def text(x, y, content, extra=""):
        parts.append(f'<text x="{x}" y="{y}" {extra}>{escape(str(content))}</text>')

    for model in sorted({r["model"] for r in results}):
        mine = [r for r in results if r["model"] == model]
        rows = [(task, [r for r in mine if r["task"] == task]) for task in sorted({r["task"] for r in mine})]
        rows.append(("All tasks", mine))

        text(16, y + 12, f"{model}: passed runs / total runs", 'font-size="15" font-weight="bold"')
        for i, (_, name, colour) in enumerate(SERIES):
            parts.append(f'<rect x="{LEFT + i * 120}" y="{y + 24}" width="12" height="12" fill="{colour}"/>')
            text(LEFT + i * 120 + 18, y + 34, name)
        y += TOP
        for percent in (0, 50, 100):
            x = LEFT + BAR * percent // 100
            parts.append(f'<line x1="{x}" x2="{x}" y1="{y - 6}" y2="{y + ROW * len(rows) - 6}" stroke="#ccc"/>')
            text(x, y + ROW * len(rows) + 8, f"{percent}%", 'text-anchor="middle"')
        for task, runs in rows:
            text(LEFT - 10, y + THICK + 4, task,
                 'text-anchor="end"' + (' font-weight="bold"' if task == "All tasks" else ""))
            for i, (condition, _, colour) in enumerate(SERIES):
                scored = [r for r in runs if r["condition"] == condition]
                passed = sum(r["status"] == "pass" for r in scored)
                length = round(BAR * passed / len(scored)) if scored else 0
                top = y + i * THICK
                parts.append(f'<rect x="{LEFT}" y="{top}" width="{length}" height="{THICK - 1}" fill="{colour}"/>')
                text(LEFT + length + 6, top + 10, f"{passed}/{len(scored)}" if scored else "no runs")
            y += ROW
        y += 36
    # A background of its own keeps the text readable on a dark page.
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {y}" width="{WIDTH}" height="{y}"'
            ' font-family="sans-serif" font-size="12" fill="#222">\n<title>Pass rates with and without the skill</title>\n'
            f'<rect width="{WIDTH}" height="{y}" fill="#fff"/>\n' + "\n".join(parts) + "\n</svg>\n")


def main():
    results = load(ROOT / "results" / "benchmark")
    if not results:
        sys.exit("No saved runs in results/benchmark/. Run runner/benchmark.py first.")
    (ROOT / "results.svg").write_text(draw(results), encoding="utf-8", newline="\n")
    print(f"Chart of {len(results)} runs saved to results.svg")


if __name__ == "__main__":
    main()
