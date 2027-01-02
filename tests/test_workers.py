import io
import sys
import tempfile
import threading
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "runner"))

import benchmark
from benchmark import ModelCalls, run_jobs
from grade import ROOT


class Workers(unittest.TestCase):
    """Runs the benchmark loop with a fake model and a fake grader."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.asked, self.targets = [], []
        self.lock = threading.Lock()
        tasks = sorted((ROOT / "tasks").iterdir())[:3]
        self.jobs = [("m", c, t, n) for n in (1, 2) for t in tasks for c in ("plain", "skill")]
        for patch in (mock.patch.object(benchmark, "ROOT", self.root),
                      mock.patch.object(benchmark, "grade", self.grade)):
            patch.start()
            self.addCleanup(patch.stop)

    def provider(self, model, prompt):
        self.asked.append(prompt)
        return "```rust\ncode\n```"

    def grade(self, task, solution, local, target):
        with self.lock:
            self.targets.append(target)
        return {"status": "pass", "passed": 1, "total": 1, "log": ""}

    def run_jobs(self, workers, provider=None):
        calls = ModelCalls(provider or self.provider, pause=0)
        with redirect_stdout(io.StringIO()):
            return run_jobs(self.jobs, "SKILL ", calls, workers), calls

    def test_scores_every_job_with_any_number_of_workers(self):
        for workers in (1, 4):
            with self.subTest(workers), mock.patch.object(benchmark, "ROOT", self.root / str(workers)):
                results, calls = self.run_jobs(workers)
                done = [(r["model"], r["condition"], r["task"], r["run"]) for r in results]
                self.assertEqual(done, [(m, c, t.name, n) for m, c, t, n in self.jobs])
                self.assertIsNone(calls.stopped)

    def test_resumes_after_a_rate_limit(self):
        for workers in (1, 4):
            with self.subTest(workers), mock.patch.object(benchmark, "ROOT", self.root / str(workers)):
                self.asked = []

                def limited(model, prompt):
                    if len(self.asked) == 5:
                        raise SystemExit("rate limit")
                    return self.provider(model, prompt)

                results, calls = self.run_jobs(workers, limited)
                self.assertEqual(len(results), 5)
                self.assertEqual(calls.stopped, "rate limit")
                results, calls = self.run_jobs(workers)
                self.assertEqual(len(results), len(self.jobs))
                self.assertEqual(len(self.asked), len(self.jobs))  # nothing was asked twice
                self.assertIsNone(calls.stopped)

    def test_a_saved_reply_is_graded_again_without_asking(self):
        bad = {"status": "timeout", "passed": 0, "total": 1, "log": ""}
        with mock.patch.object(benchmark, "grade", lambda *a, **k: dict(bad)):
            self.assertEqual(self.run_jobs(4)[0], [])
        self.assertEqual(len(self.run_jobs(4)[0]), len(self.jobs))
        self.assertEqual(len(self.asked), len(self.jobs))

    def test_grades_in_parallel_in_separate_build_directories(self):
        # Each grader waits for another one, so this only passes if two run at the same time.
        together = threading.Barrier(2, timeout=30)
        in_use, clashes = set(), []

        def grade(task, solution, local, target):
            with self.lock:
                clashes.extend({target} & in_use)
                in_use.add(target)
            together.wait()
            with self.lock:
                in_use.remove(target)
            return self.grade(task, solution, local, target)

        with mock.patch.object(benchmark, "grade", grade):
            results, _ = self.run_jobs(2)
        self.assertEqual(len(results), len(self.jobs))
        self.assertEqual(clashes, [])
        self.assertEqual(len(set(self.targets)), 2)

    def test_one_worker_keeps_the_usual_build_directory(self):
        self.run_jobs(1)
        self.assertEqual(set(self.targets), {self.root / ".target"})

    def test_model_calls_never_overlap(self):
        busy, overlaps = threading.Lock(), []

        def provider(model, prompt):
            if not busy.acquire(blocking=False):
                overlaps.append(prompt)
                return ""
            threading.Event().wait(0.005)
            busy.release()
            return self.provider(model, prompt)

        self.run_jobs(4, provider)
        self.assertEqual(overlaps, [])

    def test_model_calls_keep_the_pause(self):
        clock = mock.Mock(now=100.0)
        clock.monotonic.side_effect = lambda: clock.now
        clock.sleep.side_effect = lambda s: setattr(clock, "now", clock.now + s)
        started = []

        def provider(model, prompt):
            started.append(clock.now)
            clock.now += 3  # the call itself takes 3 seconds
            return "reply"

        with mock.patch.object(benchmark, "time", clock):
            calls = ModelCalls(provider, pause=10)
            for _ in range(3):
                calls.ask("m", "p")
        self.assertEqual(started, [100, 113, 126])

    def test_a_broken_sandbox_stops_every_worker(self):
        def grade(*args, **kwargs):
            raise SystemExit("Sandbox not ready")

        with mock.patch.object(benchmark, "grade", grade):
            with self.assertRaisesRegex(SystemExit, "Sandbox not ready"):
                self.run_jobs(2)
        self.assertLessEqual(len(self.asked), 2)  # at most one each


if __name__ == "__main__":
    unittest.main()
