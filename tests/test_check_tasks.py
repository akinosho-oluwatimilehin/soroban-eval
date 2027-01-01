import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "runner"))

from check_tasks import REQUIRED, check, missing_files

WANTED = {"reference/lib.rs": "pass", "broken/lib.rs": "fail", "starter.rs": "fail"}


def make_task(tasks_dir, name, leave_out=()):
    """A task folder with every required file except those in `leave_out`."""
    task = tasks_dir / name
    for file in REQUIRED:
        if file not in leave_out:
            (task / file).parent.mkdir(parents=True, exist_ok=True)
            (task / file).write_text("same\n", encoding="utf-8")
    task.mkdir(exist_ok=True)
    return task


def as_expected(task, solution, local=False):
    """Stands in for the grader: every solution gets the status check_tasks wants."""
    return {"status": WANTED[solution.relative_to(task).as_posix()], "passed": 0, "total": 0, "log": ""}


def must_not_grade(task, solution, local=False):
    raise AssertionError(f"graded {task.name} although files are missing")


def quietly(function, *args, **kwargs):
    with contextlib.redirect_stdout(io.StringIO()):
        return function(*args, **kwargs)


class MissingFiles(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.tasks = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_complete_task_misses_nothing(self):
        self.assertEqual(missing_files(make_task(self.tasks, "001-a")), [])

    def test_names_the_missing_file(self):
        make_task(self.tasks, "001-a", leave_out=["broken/lib.rs"])
        _, problems = quietly(check, self.tasks, grader=must_not_grade)
        self.assertEqual(problems, ["001-a: missing broken/lib.rs"])

    def test_lists_every_missing_file_in_order(self):
        task = make_task(self.tasks, "001-a", leave_out=["Cargo.lock", "prompt.md", "tests/hidden.rs"])
        self.assertEqual(missing_files(task), ["prompt.md", "tests/hidden.rs", "Cargo.lock"])

    def test_an_empty_folder_misses_everything(self):
        (self.tasks / "001-a").mkdir()
        self.assertEqual(missing_files(self.tasks / "001-a"), list(REQUIRED))

    def test_other_tasks_are_still_checked(self):
        make_task(self.tasks, "001-a")
        make_task(self.tasks, "002-b", leave_out=["starter.rs"])
        make_task(self.tasks, "003-c")
        graded = []

        def grader(task, solution, local=False):
            graded.append(task.name)
            return as_expected(task, solution)

        _, problems = quietly(check, self.tasks, grader=grader)
        self.assertEqual(problems, ["002-b: missing starter.rs"])
        self.assertEqual(sorted(set(graded)), ["001-a", "003-c"])

    def test_the_message_is_printed(self):
        make_task(self.tasks, "001-a", leave_out=["reference/lib.rs"])
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            check(self.tasks, grader=must_not_grade)
        self.assertIn("001-a", out.getvalue())
        self.assertIn("missing reference/lib.rs", out.getvalue())

    def test_complete_tasks_have_no_problems(self):
        make_task(self.tasks, "001-a")
        make_task(self.tasks, "002-b")
        tasks, problems = quietly(check, self.tasks, grader=as_expected)
        self.assertEqual(problems, [])
        self.assertEqual([t.name for t in tasks], ["001-a", "002-b"])

    def test_files_next_to_the_task_folders_are_ignored(self):
        make_task(self.tasks, "001-a")
        (self.tasks / "README.md").write_text("notes\n", encoding="utf-8")
        _, problems = quietly(check, self.tasks, grader=as_expected)
        self.assertEqual(problems, [])


if __name__ == "__main__":
    unittest.main()
