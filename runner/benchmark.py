#!/usr/bin/env python3
"""Run every task several times, with and without the Stellar skill, and score the results.

    python runner/benchmark.py --models gemini-3.5-flash-lite
    python runner/benchmark.py --models gemini-3.5-flash-lite --retry-compile-errors
    python runner/benchmark.py --models gemini-3.5-flash-lite gemini-3.8-flash --repeats 5
    python runner/benchmark.py --workers 3

Finished runs are kept, so running the same command again carries on where it stopped.
"""
import argparse, json, queue, subprocess, threading, time
from concurrent.futures import ThreadPoolExecutor
from datetime import date

from grade import ROOT, compile_errors, grade
from providers import PROVIDERS
from run import build_prompt, build_retry_prompt, extract_code

SKILL_REPO = "https://github.com/stellar/stellar-dev-skill"
SKILL_COMMIT = "d6062d6b9c151625dbe1d8adfca863cf76939b64"  # pinned so results can be repeated
SKILL_FILES = ["SKILL.md", "development.md", "security.md"]
CONDITIONS = ["plain", "skill"]
CONDITION_LABELS = {"plain": "Without skill", "skill": "With skill"}


def load_skill() -> str:
    folder = ROOT / ".skill"

    def git(*args):
        subprocess.run(["git", "-C", str(folder), *args], check=True)

    if not (folder / "skills").exists():
        folder.mkdir(exist_ok=True)
        git("init", "-q")
        git("fetch", "-q", "--depth", "1", SKILL_REPO, SKILL_COMMIT)
        git("checkout", "-q", "FETCH_HEAD")
    base = folder / "skills" / "stellar-smart-contracts"
    text = "\n\n".join((base / name).read_text(encoding="utf-8") for name in SKILL_FILES)
    return f"Use this reference on Stellar smart contracts.\n\n<reference>\n{text}\n</reference>\n\n"


def token_totals(results: list) -> dict:
    """Add up the tokens of each model's first answers. None means nothing was measured."""
    totals = {}
    for model in sorted({r["model"] for r in results}):
        mine = [r for r in results if r["model"] == model]
        measured = [r["usage"] for r in mine if isinstance(r.get("usage"), dict)]
        sums = {key: sum(u.get(key, 0) for u in measured) if measured else None
                for key in ("input_tokens", "output_tokens", "total_tokens")}
        totals[model] = {**sums, "measured_runs": len(measured), "total_runs": len(mine)}
    return totals


def token_table(results: list) -> list:
    def fmt(n):
        return "-" if n is None else str(n)

    lines = ["", "## Token usage", "", "First answers only. Retries are not counted.", "",
             "| Model | Input tokens | Output tokens | Total tokens | Measured runs |",
             "|---|---|---|---|---|"]
    for model, t in token_totals(results).items():
        lines.append(f"| {model} | {fmt(t['input_tokens'])} | {fmt(t['output_tokens'])} "
                     f"| {fmt(t['total_tokens'])} | {t['measured_runs']}/{t['total_runs']} |")
    return lines


def retry_compile_errors(jobs: list, results: list, skill: str, provider, pause: float, local: bool):
    """Show each model its compiler errors once, and grade the second answer.

    This runs after the first answers and is stored under "retry", so it never changes their scores.
    """
    scored = {(r["model"], r["condition"], r["task"], r["run"]): r for r in results}
    todo = []
    for model, condition, task, n in jobs:
        out = ROOT / "results" / "benchmark" / model / condition / task.name / f"run-{n}"
        result = scored.get((model, condition, task.name, n))
        if not result and not (out / "reply.md").exists():
            print("Compile errors are retried once every run has a first answer.")
            return
        if result and result["status"] == "compile_error" and "retry" not in result:
            todo.append((model, condition, task, out, result))

    for i, (model, condition, task, out, result) in enumerate(todo, 1):
        print(f"[retry {i}/{len(todo)}] {model} {condition:5} {task.name} run {result['run']}", flush=True)
        folder = out / "retry"
        folder.mkdir(exist_ok=True)
        if not (folder / "reply.md").exists():
            errors = compile_errors(task, out / "lib.rs", local=local)
            if errors is None:
                continue  # may be our machine's fault, so it is tried again next time
            if not errors:
                # Only the hidden tests did not compile against it, and those are never shown.
                result["retry"] = {"asked": False}
                (out / "result.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
                continue
            prompt = (skill if condition == "skill" else "") + build_prompt(task)
            code = (out / "lib.rs").read_text(encoding="utf-8")
            time.sleep(pause)
            try:
                reply = provider(model, build_retry_prompt(prompt, code, errors))
            except SystemExit as error:
                print(f"Retries stopped early: {error}\nRun the same command later to continue.")
                return
            (folder / "reply.md").write_text(reply, encoding="utf-8")
        code = extract_code((folder / "reply.md").read_text(encoding="utf-8"))
        (folder / "lib.rs").write_text(code, encoding="utf-8")
        outcome = grade(task, folder / "lib.rs", local=local)
        (folder / "log.txt").write_text(outcome.pop("log"), encoding="utf-8")
        print(f"      {outcome['status']} {outcome['passed']}/{outcome['total']}", flush=True)
        if outcome["status"] not in ("error", "timeout"):
            result["retry"] = {"asked": True, **outcome}
            (out / "result.json").write_text(json.dumps(result, indent=2), encoding="utf-8")


def table(results: list) -> list:
    def rate(rows):
        return f"{sum(r['status'] == 'pass' for r in rows)}/{len(rows)}" if rows else "-"

    lines = ["| Model | Task | Without skill | With skill |", "|---|---|---|---|"]
    for model in sorted({r["model"] for r in results}):
        mine = [r for r in results if r["model"] == model]
        for task in sorted({r["task"] for r in mine}) + ["**All tasks**"]:
            rows = mine if task.startswith("*") else [r for r in mine if r["task"] == task]
            cells = [rate([r for r in rows if r["condition"] == c]) for c in CONDITIONS]
            lines.append(f"| {model} | {task} | {cells[0]} | {cells[1]} |")

    lines.extend(["", "## Failure reasons", "",
                  "| Model | Condition | Compile errors | Test failures | Rejections |",
                  "|---|---|---|---|---|"])
    for model in sorted({r["model"] for r in results}):
        mine = [r for r in results if r["model"] == model]
        for condition in CONDITIONS:
            rows = [r for r in mine if r["condition"] == condition]
            compile_errors = sum(r["status"] == "compile_error" for r in rows)
            test_failures = sum(r["status"] == "fail" for r in rows)
            rejections = sum(r["status"] == "rejected" for r in rows)
            lines.append(
                f"| {model} | {CONDITION_LABELS[condition]} | {compile_errors} | {test_failures} | {rejections} |"
            )
    return lines


def summarise(results: list) -> str:
    lines = ["# Results", "",
             f"Passed runs / total runs. Updated {date.today()}. Stellar skill commit `{SKILL_COMMIT[:7]}`.",
             "The skill's text is added to the prompt; this is not an agent with the skill installed.", "",
             *table(results),
             *token_table(results)]
    if any("retry" in r for r in results):
        failed = [r for r in results if r["status"] == "compile_error"]
        asked = sum(r.get("retry", {}).get("asked", False) for r in failed)
        lines += ["", "## With one retry after a compile error", "",
                  "The table above counts first answers only. Here, a model whose answer did not compile",
                  "was shown the compiler's errors and could answer once more.",
                  f"Retried {asked} of the {len(failed)} runs that did not compile.", "",
                  *table([{**r, **r.get("retry", {})} for r in results])]
    return "\n".join(lines) + "\n"


class ModelCalls:
    """Shared by all workers, so that more workers never means more requests.

    Calls are made one at a time and `pause` seconds apart. While a provider waits to retry after
    a rate limit, the other workers wait too. After a call fails for good, no more are made.
    """

    def __init__(self, provider, pause: float):
        self.provider, self.pause = provider, pause
        self.lock = threading.Lock()
        self.next_call = 0.0
        self.stopped = None  # why there are no more calls

    def ask(self, model: str, prompt: str):
        with self.lock:
            if not self.stopped:
                time.sleep(max(0.0, self.next_call - time.monotonic()))
            if self.stopped:
                return None
            try:
                return self.provider(model, prompt)
            except SystemExit as error:
                self.stopped = str(error)  # usually the free limit: keep what we have
                return None
            finally:
                self.next_call = time.monotonic() + self.pause


def build_dirs(workers: int) -> queue.Queue:
    """One --local build directory per worker.

    Every solution is the same package to Cargo, so with a shared directory a worker could be given
    the build of another worker's solution, and score the wrong code.
    """
    dirs = queue.Queue()
    for n in range(1, workers + 1):
        dirs.put(ROOT / ".target" if n == 1 else ROOT / ".target" / f"worker-{n}")
    return dirs


def run_job(job, label: str, skill: str, calls: ModelCalls, dirs: queue.Queue, local: bool):
    """Run one job, or load it if it is already finished. Returns None if it has no score yet."""
    model, condition, task, n = job
    out = ROOT / "results" / "benchmark" / model / condition / task.name / f"run-{n}"
    saved = out / "result.json"
    if saved.exists():
        return json.loads(saved.read_text(encoding="utf-8"))
    if calls.stopped:
        return None
    out.mkdir(parents=True, exist_ok=True)
    print(label, flush=True)
    # A reply already on disk is graded again rather than requested again.
    if not (out / "reply.md").exists():
        extra = skill if condition == "skill" else ""
        reply = calls.ask(model, extra + build_prompt(task))
        if reply is None:
            return None
        (out / "reply.md").write_text(reply, encoding="utf-8")
        # Saved beside the reply, so that grading it again later keeps the count.
        usage = getattr(reply, "usage", None)
        if usage:
            (out / "usage.json").write_text(json.dumps(usage, indent=2), encoding="utf-8")
    code = extract_code((out / "reply.md").read_text(encoding="utf-8"))
    (out / "lib.rs").write_text(code, encoding="utf-8")
    start = time.monotonic()
    target = dirs.get()
    try:
        outcome = grade(task, out / "lib.rs", local=local, target=target)
    finally:
        dirs.put(target)
    (out / "log.txt").write_text(outcome.pop("log"), encoding="utf-8")
    print(f"{label}: {outcome['status']} {outcome['passed']}/{outcome['total']}"
          f", graded in {time.monotonic() - start:.0f}s", flush=True)
    # "error" and "timeout" may be our machine's fault, so they are retried next time.
    if outcome["status"] in ("error", "timeout"):
        return None
    result = {"model": model, "condition": condition, "task": task.name, "run": n, **outcome}
    if (out / "usage.json").exists():
        result["usage"] = json.loads((out / "usage.json").read_text(encoding="utf-8"))
    saved.write_text(json.dumps(result, indent=2), encoding="utf-8")
    return result


def run_jobs(jobs: list, skill: str, calls: ModelCalls, workers: int = 1, local: bool = False) -> list:
    dirs = build_dirs(workers)

    def run(numbered):
        i, job = numbered
        model, condition, task, n = job
        label = f"[{i}/{len(jobs)}] {model} {condition:5} {task.name} run {n}"
        try:
            return run_job(job, label, skill, calls, dirs, local)
        except BaseException:
            calls.stopped = "a worker failed"  # for example, Docker is not running
            raise

    numbered = list(enumerate(jobs, 1))
    if workers == 1:
        return [r for r in map(run, numbered) if r]
    pool = ThreadPoolExecutor(workers)
    try:
        return [r for r in pool.map(run, numbered) if r]
    except BaseException:
        calls.stopped = "interrupted"  # also covers Ctrl+C, which only this thread sees
        raise
    finally:
        pool.shutdown(cancel_futures=True)


def positive(text: str) -> int:
    number = int(text)
    if number < 1:
        raise argparse.ArgumentTypeError("must be at least 1")
    return number


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--models", nargs="+", default=["gemini-3.5-flash-lite"])
    parser.add_argument("--retry-compile-errors", action="store_true",
                        help="show the model its compiler errors once, and report that separately")
    parser.add_argument("--provider", default="gemini", choices=PROVIDERS)
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--pause", type=float, default=10, help="seconds between model calls")
    parser.add_argument("--workers", type=positive, default=1, help="runs to grade at the same time")
    parser.add_argument("--local", action="store_true", help="no sandbox: trusted code only")
    args = parser.parse_args()

    tasks = sorted(p for p in (ROOT / "tasks").iterdir() if p.is_dir())
    skill = load_skill()
    jobs = [(m, c, t, n) for n in range(1, args.repeats + 1)
            for m in args.models for t in tasks for c in CONDITIONS]
    calls = ModelCalls(PROVIDERS[args.provider], args.pause)
    results = run_jobs(jobs, skill, calls, args.workers, args.local)

    if results:
        if args.retry_compile_errors:
            retry_compile_errors(jobs, results, skill, PROVIDERS[args.provider], args.pause, args.local)
        (ROOT / "RESULTS.md").write_text(summarise(results), encoding="utf-8")
        print(f"\n{len(results)}/{len(jobs)} runs scored. Table saved to RESULTS.md")
    if calls.stopped:
        print(f"Stopped early: {calls.stopped}\nRun the same command later to continue.")


if __name__ == "__main__":
    main()
