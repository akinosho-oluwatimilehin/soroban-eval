import io
import json
import subprocess
import sys
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "runner"))

import benchmark
from grade import ROOT, compile_errors


class CompileErrors(unittest.TestCase):
    task = ROOT / "tasks" / "001-timelock-vault"

    def run_with(self, code, out=b"", **kwargs):
        done = subprocess.CompletedProcess([], code, out, b"error[E0425]")
        # grade() first asks Docker whether the image exists.
        kwargs.setdefault("side_effect", [subprocess.CompletedProcess([], 0), done])
        with mock.patch("subprocess.run", **kwargs) as self.run:
            return compile_errors(self.task, self.task / "starter.rs")

    def test_hidden_tests_are_empty_in_the_build(self):
        self.assertEqual(self.run_with(3), "error[E0425]")
        sent = self.run.call_args.kwargs["input"]
        with tarfile.open(fileobj=io.BytesIO(sent)) as tar:
            self.assertEqual(tar.extractfile("tests/hidden.rs").read(), b"")
            self.assertIn(b"no_std", tar.extractfile("src/lib.rs").read())

    def test_tells_success_from_a_sandbox_problem(self):
        self.assertEqual(self.run_with(0, b"test result: ok. 0 passed"), "")
        self.assertIsNone(self.run_with(125))
        ready, late = subprocess.CompletedProcess([], 0), subprocess.TimeoutExpired("docker", 1)
        self.assertIsNone(self.run_with(0, side_effect=[ready, late, ready]))  # the last is `docker kill`


class RetryCompileErrors(unittest.TestCase):
    """Runs the whole benchmark on one small task with a fake provider and a fake grader."""
    BAD, GOOD = "```rust\nbad\n```", "```rust\ngood\n```"

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        task = self.root / "tasks" / "t"
        task.mkdir(parents=True)
        (task / "prompt.md").write_text("PROMPT", encoding="utf-8")
        (task / "starter.rs").write_text("STARTER", encoding="utf-8")
        self.prompts, self.errors = [], "error: lib.rs is wrong"

    def grade(self, task, solution, local, **kwargs):
        good = "good" in solution.read_text(encoding="utf-8")
        return {"status": "pass" if good else "compile_error", "passed": int(good), "total": 1,
                "log": "" if good else "error in HIDDEN TEST"}

    def benchmark(self, *replies, flags=("--retry-compile-errors",), repeats="1"):
        """Each reply is a text, or an exception to raise."""
        replies = iter(replies)

        def provider(model, prompt):
            self.prompts.append(prompt)
            reply = next(replies)
            if isinstance(reply, BaseException):
                raise reply
            return reply

        argv = ["benchmark.py", "--provider", "fake", "--models", "m", "--repeats", repeats, "--pause", "0", *flags]
        with mock.patch.dict(benchmark.PROVIDERS, {"fake": provider}), \
                mock.patch.multiple(benchmark, ROOT=self.root, CONDITIONS=["plain"], grade=self.grade,
                                    load_skill=lambda: "", compile_errors=lambda *a, **k: self.errors), \
                mock.patch.object(sys, "argv", argv), redirect_stdout(io.StringIO()), \
                mock.patch.object(benchmark, "table", self.table):
            benchmark.main()
        self.report = (self.root / "RESULTS.md").read_text(encoding="utf-8")
        saved = self.root / "results" / "benchmark" / "m" / "plain" / "t" / "run-1" / "result.json"
        return json.loads(saved.read_text(encoding="utf-8"))

    @staticmethod
    def table(results):
        return [f"{sum(r['status'] == 'pass' for r in results)} of {len(results)} passed"]

    def test_is_off_by_default(self):
        result = self.benchmark(self.BAD, flags=())
        self.assertNotIn("retry", result)
        self.assertEqual(len(self.prompts), 1)
        self.assertNotIn("retry", self.report)

    def test_sends_the_errors_once_and_reports_separately(self):
        result = self.benchmark(self.BAD, self.GOOD)
        self.assertEqual(result["status"], "compile_error")
        self.assertEqual(result["retry"]["status"], "pass")
        first, after = self.report.split("## With one retry")
        self.assertIn("0 of 1 passed", first)
        self.assertIn("1 of 1 passed", after)
        self.assertIn("Retried 1 of the 1 runs", after)

    def test_never_sends_the_log_with_hidden_tests(self):
        self.benchmark(self.BAD, self.GOOD)
        self.assertEqual(len(self.prompts), 2)
        for part in ("PROMPT", "STARTER", "bad", self.errors):
            self.assertIn(part, self.prompts[1])
        self.assertNotIn("HIDDEN TEST", "".join(self.prompts))

    def test_does_not_ask_a_third_time(self):
        for _ in range(2):  # the second run finds everything finished
            result = self.benchmark(self.BAD, self.BAD)
            self.assertEqual(result["retry"]["status"], "compile_error")
            self.assertEqual(len(self.prompts), 2)

    def test_does_not_retry_code_that_compiles(self):
        self.assertNotIn("retry", self.benchmark(self.GOOD))
        self.assertEqual(len(self.prompts), 1)

    def test_no_retry_when_only_the_hidden_tests_do_not_compile(self):
        self.errors = ""
        result = self.benchmark(self.BAD)
        self.assertEqual(result["retry"], {"asked": False})
        self.assertEqual(len(self.prompts), 1)
        self.assertIn("Retried 0 of the 1 runs", self.report)

    def test_resumes_an_unfinished_retry(self):
        self.assertNotIn("retry", self.benchmark(self.BAD, SystemExit("rate limit")))
        self.assertEqual(self.benchmark(self.GOOD)["retry"]["status"], "pass")
        self.assertEqual(len(self.prompts), 3)

    def test_waits_until_every_run_has_a_first_answer(self):
        limit = SystemExit("rate limit")
        self.assertNotIn("retry", self.benchmark(self.BAD, limit, repeats="2"))
        self.assertEqual(len(self.prompts), 2)  # no retry after the limit was reached
        self.assertEqual(self.benchmark(self.GOOD, self.GOOD, repeats="2")["retry"]["status"], "pass")

    def test_works_on_runs_made_without_it(self):
        self.benchmark(self.BAD, flags=())
        self.assertEqual(self.benchmark(self.GOOD)["retry"]["status"], "pass")
        self.assertEqual(len(self.prompts), 2)


if __name__ == "__main__":
    unittest.main()
