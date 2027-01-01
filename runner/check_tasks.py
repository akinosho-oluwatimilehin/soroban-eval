#!/usr/bin/env python3
"""Check every task: reference passes, broken and starter fail, dependencies match.

    python runner/check_tasks.py            # in the sandbox
    python runner/check_tasks.py --local    # without Docker
"""
import sys

from grade import ROOT, grade

# Every task folder needs these, as docs/adding-a-task.md lists them.
REQUIRED = (
    "prompt.md",
    "starter.rs",
    "tests/hidden.rs",
    "reference/lib.rs",
    "broken/lib.rs",
    "Cargo.toml",
    "Cargo.lock",
)


def text(path):
    # Ignores line endings, which Git may change on Windows.
    return path.read_text(encoding="utf-8").splitlines()


def missing_files(task):
    """The required files that `task` does not have, in the order of REQUIRED."""
    return [name for name in REQUIRED if not (task / name).is_file()]


def main():
    local = "--local" in sys.argv
    tasks = sorted(p for p in (ROOT / "tasks").iterdir() if p.is_dir())
    problems = []
    for task in tasks:
        missing = missing_files(task)
        if missing:
            print(f"BAD {task.name:28} missing {', '.join(missing)}")
            problems.append(f"{task.name}: missing {', '.join(missing)}")
            continue
        # The sandbox image is built from the first task's lock file.
        for name in ("Cargo.toml", "Cargo.lock"):
            if (tasks[0] / name).is_file() and text(task / name) != text(tasks[0] / name):
                problems.append(f"{task.name}: {name} differs from {tasks[0].name}")
        for solution, wanted in (("reference/lib.rs", "pass"), ("broken/lib.rs", "fail"), ("starter.rs", "fail")):
            got = grade(task, task / solution, local=local)
            ok = got["status"] == wanted
            print(f"{'ok ' if ok else 'BAD'} {task.name:28} {solution:18} {got['status']} {got['passed']}/{got['total']}")
            if not ok:
                problems.append(f"{task.name}: {solution} should {wanted}\n{got['log']}")
    if problems:
        sys.exit("\n".join(problems))
    print(f"All {len(tasks)} tasks are healthy.")


if __name__ == "__main__":
    main()
