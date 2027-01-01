import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "runner"))

from benchmark import summarise, token_totals
from grade import ROOT, grade
from providers import extract_gemini_usage
from run import build_prompt, extract_code


class ExtractCode(unittest.TestCase):
    def test_picks_the_longest_rust_block(self):
        reply = "```rust\nfn a() {}\n```\ntext\n```rust\nfn longer_one() {}\n```"
        self.assertEqual(extract_code(reply), "fn longer_one() {}\n")

    def test_uses_the_whole_reply_without_a_block(self):
        self.assertEqual(extract_code("fn a() {}"), "fn a() {}")


class Prompt(unittest.TestCase):
    def test_hidden_tests_are_not_sent_to_the_model(self):
        for task in (ROOT / "tasks").iterdir():
            prompt = build_prompt(task)
            self.assertNotIn("#[test]", prompt, task.name)


class Rejection(unittest.TestCase):
    def check(self, code):
        with tempfile.TemporaryDirectory() as tmp:
            solution = Path(tmp) / "lib.rs"
            solution.write_text(code, encoding="utf-8")
            return grade(ROOT / "tasks" / "001-timelock-vault", solution)["status"]

    def test_rejects_code_that_could_cheat(self):
        self.assertEqual(self.check("fn main() {}"), "rejected")
        self.assertEqual(self.check("#![no_std]\nextern crate std;"), "rejected")


class Status(unittest.TestCase):
    """What the exit code and output of the sandbox mean. Nothing is compiled here."""

    def check(self, code, passed=None):
        task = ROOT / "tasks" / "001-timelock-vault"
        total = (task / "tests" / "hidden.rs").read_text(encoding="utf-8").count("#[test]")
        out = "" if passed is None else f"test result: ok. {total + passed} passed; 0 failed"
        run = subprocess.CompletedProcess([], code, out.encode(), b"the build log")
        found = subprocess.CompletedProcess([], 0)
        with mock.patch("grade.run_docker", return_value=run), mock.patch("grade.subprocess.run", return_value=found):
            return grade(task, task / "reference" / "lib.rs")

    def test_each_way_to_end_has_its_status(self):
        # The second value is relative to the number of hidden tests.
        for code, passed, status in [(0, 0, "pass"), (101, -1, "fail"), (0, -1, "fail"), (3, None, "compile_error"),
                                     (4, 0, "wasm_error"), (4, -1, "fail"), (137, None, "error")]:
            with self.subTest(code=code, passed=passed):
                self.assertEqual(self.check(code, passed)["status"], status)

    def test_a_wasm_error_keeps_the_build_log(self):
        self.assertEqual(self.check(4, 0)["log"], "the build log")


class Summary(unittest.TestCase):
    def test_counts_passes_per_condition(self):
        rows = [{"model": "m", "task": "t", "condition": c, "status": s}
                for c, s in [("plain", "pass"), ("plain", "fail"), ("skill", "pass")]]
        self.assertIn("| m | t | 1/2 | 1/1 |", summarise(rows))

    def test_totals_token_usage_per_model_and_preserves_unmeasured_runs(self):
        rows = [
            {"model": "model-old", "task": "t", "condition": "plain", "status": "pass"},
            {"model": "model-a", "task": "t", "condition": "plain", "status": "pass",
             "usage": {"input_tokens": 0, "output_tokens": 0, "total_tokens": 0}},
            {"model": "model-b", "task": "t", "condition": "plain", "status": "pass",
             "usage": {"input_tokens": 5, "output_tokens": 7, "total_tokens": 12}},
            {"model": "model-b", "task": "t", "condition": "skill", "status": "fail"},
        ]
        totals = token_totals(rows)
        self.assertIsNone(totals["model-old"]["total_tokens"])
        self.assertEqual(totals["model-old"]["measured_runs"], 0)
        self.assertEqual(totals["model-a"]["total_tokens"], 0)
        self.assertEqual(totals["model-a"]["measured_runs"], 1)
        self.assertEqual(totals["model-b"]["total_tokens"], 12)
        self.assertEqual(totals["model-b"]["measured_runs"], 1)
        self.assertEqual(totals["model-b"]["total_runs"], 2)

        summary = summarise(rows)
        self.assertIn("## Token usage", summary)
        self.assertIn("| model-old | - | - | - | 0/1 |", summary)
        self.assertIn("| model-a | 0 | 0 | 0 | 1/1 |", summary)
        self.assertIn("| model-b | 5 | 7 | 12 | 1/2 |", summary)


class ProviderUsage(unittest.TestCase):
    def test_extracts_gemini_usage_metadata(self):
        data = {
            "usageMetadata": {
                "promptTokenCount": 100,
                "candidatesTokenCount": 250,
                "totalTokenCount": 350,
            }
        }
        self.assertEqual(
            extract_gemini_usage(data),
            {"input_tokens": 100, "output_tokens": 250, "total_tokens": 350},
        )
        self.assertIsNone(extract_gemini_usage({}))
        
    def test_counts_failure_reasons_per_model_and_condition(self):
        rows = [
            {"model": "m1", "task": "t1", "condition": "plain", "status": "pass"},
            {"model": "m1", "task": "t1", "condition": "plain", "status": "compile_error"},
            {"model": "m1", "task": "t2", "condition": "plain", "status": "compile_error"},
            {"model": "m1", "task": "t2", "condition": "plain", "status": "fail"},
            {"model": "m1", "task": "t1", "condition": "skill", "status": "fail"},
            {"model": "m1", "task": "t2", "condition": "skill", "status": "rejected"},
            {"model": "m2", "task": "t1", "condition": "plain", "status": "rejected"},
        ]
        summary = summarise(rows)
        self.assertIn("## Failure reasons", summary)
        self.assertIn("| m1 | Without skill | 2 | 1 | 0 |", summary)
        self.assertIn("| m1 | With skill | 0 | 1 | 1 |", summary)
        self.assertIn("| m2 | Without skill | 0 | 0 | 1 |", summary)
        self.assertIn("| m2 | With skill | 0 | 0 | 0 |", summary)


if __name__ == "__main__":
    unittest.main()
