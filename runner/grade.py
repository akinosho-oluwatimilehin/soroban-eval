#!/usr/bin/env python3
"""Grade one solution: python runner/grade.py TASK_DIR SOLUTION.rs

WARNING: this compiles and runs the solution on your machine.
Only grade code you trust until sandboxing is added.
"""
import json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def grade(task: Path, solution: Path, timeout: int = 600) -> dict:
    expected = (task / "tests" / "hidden.rs").read_text().count("#[test]")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "src").mkdir()
        shutil.copy(task / "Cargo.toml", work)
        if (task / "Cargo.lock").exists():
            shutil.copy(task / "Cargo.lock", work)
        shutil.copytree(task / "tests", work / "tests")
        shutil.copy(solution, work / "src" / "lib.rs")
        env = {**os.environ, "CARGO_TARGET_DIR": str(ROOT / ".target")}

        def cargo(*args):
            return subprocess.run(["cargo", *args], cwd=work, env=env, timeout=timeout,
                                  capture_output=True, text=True)

        try:
            build = cargo("test", "--no-run")
            if build.returncode != 0:
                return {"status": "compile_error", "passed": 0, "total": expected,
                        "log": build.stderr[-3000:]}
            run = cargo("test", "--test", "hidden")
        except subprocess.TimeoutExpired:
            return {"status": "timeout", "passed": 0, "total": expected, "log": ""}

    found = re.search(r"test result: \w+\. (\d+) passed", run.stdout)
    passed = int(found.group(1)) if found else 0
    ok = run.returncode == 0 and passed == expected
    return {"status": "pass" if ok else "fail", "passed": passed, "total": expected,
            "log": "" if ok else run.stdout[-3000:]}


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    result = grade(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
    log = result.pop("log")
    print(json.dumps(result))
    if log:
        print(log, file=sys.stderr)
    sys.exit(0 if result["status"] == "pass" else 1)
