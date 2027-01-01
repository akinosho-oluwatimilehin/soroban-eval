import json
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "runner"))

import chart


def runs(task, condition, passed, total, model="m"):
    return [{"model": model, "task": task, "condition": condition, "status": "pass" if n < passed else "fail"}
            for n in range(total)]


def read(results):
    """The chart as rows of (task, [(label, length of the bar), ...])."""
    root = ET.fromstring(chart.draw(results))
    items = [(e.tag.split("}")[1], e) for e in root]
    rows = []
    for (kind, element), following in zip(items, items[1:]):
        if kind == "text" and element.get("text-anchor") == "end":
            rows.append((element.text, []))
        elif kind == "rect" and rows and following[0] == "text" and element.get("height") == str(chart.THICK - 1):
            rows[-1][1].append((following[1].text, int(element.get("width"))))
    return rows


class Chart(unittest.TestCase):
    def test_bars_and_labels_match_the_counts(self):
        results = runs("a", "plain", 9, 10) + runs("a", "skill", 2, 10) + runs("b", "plain", 1, 1) + runs("b", "skill", 5, 5)
        self.assertEqual(read(results), [
            ("a", [("9/10", chart.BAR * 9 // 10), ("2/10", chart.BAR * 2 // 10)]),
            ("b", [("1/1", chart.BAR), ("5/5", chart.BAR)]),
            ("All tasks", [("10/11", round(chart.BAR * 10 / 11)), ("7/15", round(chart.BAR * 7 / 15))]),
        ])

    def test_no_runs_do_not_look_like_no_passes(self):
        rows = read(runs("a", "plain", 0, 10))
        self.assertEqual(rows[0], ("a", [("0/10", 0), ("no runs", 0)]))

    def test_each_model_has_its_own_rows(self):
        rows = read(runs("a", "plain", 1, 2, "x") + runs("a", "plain", 2, 2, "y"))
        self.assertEqual([(task, bars[0][0]) for task, bars in rows],
                         [("a", "1/2"), ("All tasks", "1/2"), ("a", "2/2"), ("All tasks", "2/2")])

    def test_names_are_escaped(self):
        root = ET.fromstring(chart.draw(runs("a", "plain", 1, 1, "a<b&c")))
        self.assertIn("a<b&c: passed runs / total runs", [e.text for e in root])


class Command(unittest.TestCase):
    def run_in(self, folder):
        with mock.patch.object(chart, "ROOT", Path(folder)), mock.patch("builtins.print"):
            chart.main()

    def test_draws_the_saved_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            for n, run in enumerate(runs("a", "skill", 1, 2)):
                saved = Path(tmp) / "results" / "benchmark" / "m" / "skill" / "a" / f"run-{n}" / "result.json"
                saved.parent.mkdir(parents=True)
                saved.write_text(json.dumps(run), encoding="utf-8")
            self.run_in(tmp)
            self.assertIn(">1/2<", (Path(tmp) / "results.svg").read_text(encoding="utf-8"))

    def test_writes_nothing_without_runs(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaisesRegex(SystemExit, "No saved runs"):
                self.run_in(tmp)
            self.assertFalse((Path(tmp) / "results.svg").exists())


if __name__ == "__main__":
    unittest.main()
