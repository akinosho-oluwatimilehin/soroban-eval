#!/usr/bin/env python3
"""Grade one solution in a Docker sandbox.

    python runner/grade.py TASK_DIR SOLUTION.rs
    python runner/grade.py TASK_DIR SOLUTION.rs --local   # no sandbox: trusted code only
"""
import io, json, os, re, shutil, subprocess, sys, tarfile, tempfile, uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IMAGE = "soroban-eval"
# Exit code 3 means the code did not compile, and 4 that it passed but has no Wasm build.
SCRIPT = ("cargo test --offline --no-run || exit 3; cargo test --offline --test hidden || exit; "
          "stellar contract build --locked >&2 || exit 4")
# Constructs a contract never needs, but that could be used to cheat the grader.
FORBIDDEN = [r"extern\s+crate\s+std", r"\binclude(_str|_bytes)?!", r"cfg\s*\(\s*test", r"\bstd::"]


def task_files(task: Path, solution: Path):
    yield task / "Cargo.toml", "Cargo.toml"
    yield task / "Cargo.lock", "Cargo.lock"
    yield task / "tests" / "hidden.rs", "tests/hidden.rs"
    yield solution, "src/lib.rs"


def run_docker(task, solution, timeout):
    archive = io.BytesIO()
    with tarfile.open(fileobj=archive, mode="w") as tar:
        for path, name in task_files(task, solution):
            tar.add(path, arcname=name)
    name = f"soroban-eval-{uuid.uuid4().hex[:8]}"
    cmd = ["docker", "run", "--rm", "-i", "--name", name, "--network", "none",
           "--memory", "3g", "--cpus", "2", "--pids-limit", "512",
           "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
           IMAGE, "sh", "-c", f"mkdir /tmp/work && cd /tmp/work && tar xm && {{ {SCRIPT}; }}"]
    try:
        return subprocess.run(cmd, input=archive.getvalue(), capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        subprocess.run(["docker", "kill", name], capture_output=True)
        raise


def run_local(task, solution, timeout, target):
    if not shutil.which("stellar"):
        raise SystemExit("--local needs the Stellar CLI and the Wasm target:\n"
                         "  https://developers.stellar.org/docs/tools/cli\n"
                         "  rustup target add wasm32v1-none")
    with tempfile.TemporaryDirectory() as tmp:
        for path, name in task_files(task, solution):
            (Path(tmp) / name).parent.mkdir(exist_ok=True)
            shutil.copy(path, Path(tmp) / name)
        env = {**os.environ, "CARGO_TARGET_DIR": str(target)}

        def call(*args):
            return subprocess.run(args, cwd=tmp, env=env, capture_output=True, timeout=timeout)

        build = call("cargo", "test", "--no-run")
        if build.returncode != 0:
            build.returncode = 3
            return build
        tests = call("cargo", "test", "--test", "hidden")
        if tests.returncode == 0:
            wasm = call("stellar", "contract", "build", "--locked")
            if wasm.returncode != 0:
                tests.returncode = 4
                tests.stderr = wasm.stdout + wasm.stderr
        return tests


def grade(task: Path, solution: Path, local: bool = False, timeout: int = 600,
          target: Path = ROOT / ".target") -> dict:
    # `target` is the build directory for --local. Each sandbox container already has its own.
    expected = (task / "tests" / "hidden.rs").read_text(encoding="utf-8").count("#[test]")

    def result(status, passed=0, log=""):
        return {"status": status, "passed": passed, "total": expected, "log": log}

    code = solution.read_text(encoding="utf-8")
    if "#![no_std]" not in code or any(re.search(p, code) for p in FORBIDDEN):
        return result("rejected", log="Solution must be no_std and must not use std, include! or cfg(test).")
    if not local:
        found = subprocess.run(["docker", "image", "inspect", IMAGE], capture_output=True)
        if found.returncode != 0:
            raise SystemExit("Sandbox not ready. Start Docker, then run:\n"
                             "  docker build -t soroban-eval -f sandbox/Dockerfile .")
    try:
        if local:
            run = run_local(task, solution, timeout, target)
        else:
            run = run_docker(task, solution, timeout)
    except subprocess.TimeoutExpired:
        return result("timeout")

    out = run.stdout.decode("utf-8", "replace")
    err = run.stderr.decode("utf-8", "replace")
    if run.returncode == 3:
        return result("compile_error", log=err)  # full log: the first error is the one that matters
    found = re.search(r"test result: \w+\. (\d+) passed", out)
    if not found:
        # Cargo did not get as far as a test summary (crash, memory limit, Docker error).
        return result("error", log=(out + err)[-3000:])
    passed = int(found.group(1))
    if passed == expected and run.returncode == 0:
        return result("pass", passed)
    if passed == expected and run.returncode == 4:
        return result("wasm_error", passed, err)
    return result("fail", passed, out[-3000:])


def compile_errors(task: Path, solution: Path, local: bool = False):
    """What the compiler says about the contract alone, for showing to the model.

    The log from grade() can quote the hidden tests, because they are compiled there too. So this
    grades against a copy of the task whose test file is empty. Returns "" if the contract compiles
    that way, and None if the compiler could not finish.
    """
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp)
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copy(task / name, copy / name)
        (copy / "tests").mkdir()
        (copy / "tests" / "hidden.rs").write_text("", encoding="utf-8")
        outcome = grade(copy, solution, local=local)
    if outcome["status"] in ("error", "timeout"):
        return None
    return outcome["log"] if outcome["status"] == "compile_error" else ""


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if a != "--local"]
    if len(args) != 2:
        sys.exit(__doc__)
    outcome = grade(Path(args[0]).resolve(), Path(args[1]).resolve(), local="--local" in sys.argv)
    log = outcome.pop("log")
    print(json.dumps(outcome))
    if log:
        print(log, file=sys.stderr)
    sys.exit(0 if outcome["status"] == "pass" else 1)
