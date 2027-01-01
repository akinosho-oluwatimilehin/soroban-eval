#!/usr/bin/env python3
"""Run every task several times, with and without the Stellar skill, and score the results.

    python runner/benchmark.py --models gemini-3.5-flash-lite
    python runner/benchmark.py --models gemini-3.5-flash-lite gemini-3.8-flash --repeats 5
    python runner/benchmark.py --retry-compile-errors

Finished runs are kept, so running the same command again carries on where it stopped.
"""
import argparse, json, subprocess, time
from datetime import date

from grade import ROOT, compile_errors, grade
from providers import PROVIDERS
from run import build_prompt, build_retry_prompt, extract_code

SKILL_REPO = "https://github.com/stellar/stellar-dev-skill"
SKILL_COMMIT = "d6062d6b9c151625dbe1d8adfca863cf76939b64"  # pinned so results can be repeated
SKILL_FILES = ["SKILL.md", "development.md", "security.md"]
CONDITIONS = ["plain", "skill"]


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
    return lines


def summarise(results: list) -> str:
    lines = ["# Results", "",
             f"Passed runs / total runs. Updated {date.today()}. Stellar skill commit `{SKILL_COMMIT[:7]}`.",
             "The skill's text is added to the prompt; this is not an agent with the skill installed.", "",
             *table(results)]
    if any("retry" in r for r in results):
        failed = [r for r in results if r["status"] == "compile_error"]
        asked = sum(r.get("retry", {}).get("asked", False) for r in failed)
        lines += ["", "## With one retry after a compile error", "",
                  "The table above counts first answers only. Here, a model whose answer did not compile",
                  "was shown the compiler's errors and could answer once more.",
                  f"Retried {asked} of the {len(failed)} runs that did not compile.", "",
                  *table([{**r, **r.get("retry", {})} for r in results])]
    return "\n".join(lines) + "\n"


def grade_reply(task, folder, local: bool) -> dict:
    """Grade the reply saved in `folder`, and save the code and log next to it."""
    code = extract_code((folder / "reply.md").read_text(encoding="utf-8"))
    (folder / "lib.rs").write_text(code, encoding="utf-8")
    start = time.monotonic()
    outcome = grade(task, folder / "lib.rs", local=local)
    (folder / "log.txt").write_text(outcome.pop("log"), encoding="utf-8")
    print(f"      {outcome['status']} {outcome['passed']}/{outcome['total']}"
          f" in {time.monotonic() - start:.0f}s", flush=True)
    return outcome


def retry_once(task, out, prompt: str, request, local: bool):
    """Show the model its compiler errors and grade the second answer. None means not finished."""
    folder = out / "retry"
    folder.mkdir(exist_ok=True)
    if not (folder / "reply.md").exists():
        errors = compile_errors(task, out / "lib.rs", local=local)
        if errors is None:
            return None
        if not errors:
            # Only the hidden tests failed to compile against it, and those are never shown.
            return {"asked": False}
        code = (out / "lib.rs").read_text(encoding="utf-8")
        if not request(build_retry_prompt(prompt, code, errors), folder / "reply.md"):
            return None
    outcome = grade_reply(task, folder, local)
    return None if outcome["status"] in ("error", "timeout") else {"asked": True, **outcome}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--models", nargs="+", default=["gemini-3.5-flash-lite"])
    parser.add_argument("--provider", default="gemini", choices=PROVIDERS)
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--pause", type=float, default=10, help="seconds between model calls")
    parser.add_argument("--retry-compile-errors", action="store_true",
                        help="show the model its compiler errors once, and report that separately")
    parser.add_argument("--local", action="store_true", help="no sandbox: trusted code only")
    args = parser.parse_args()

    tasks = sorted(p for p in (ROOT / "tasks").iterdir() if p.is_dir())
    skill = load_skill()
    jobs = [(m, c, t, n) for n in range(1, args.repeats + 1)
            for m in args.models for t in tasks for c in CONDITIONS]
    results, stopped = [], None

    def request(prompt: str, file) -> bool:
        """Ask the model and save its reply. Returns False once calls have to stop."""
        nonlocal stopped
        if stopped:
            return False
        try:
            reply = PROVIDERS[args.provider](model, prompt)
        except SystemExit as error:
            stopped = str(error)  # usually the free limit: keep what we have
            return False
        file.write_text(reply, encoding="utf-8")
        time.sleep(args.pause)
        return True

    for i, (model, condition, task, n) in enumerate(jobs, 1):
        out = ROOT / "results" / "benchmark" / model / condition / task.name / f"run-{n}"
        saved = out / "result.json"
        label = f"[{i}/{len(jobs)}] {model} {condition:5} {task.name} run {n}"
        prompt = (skill if condition == "skill" else "") + build_prompt(task)
        if saved.exists():
            result = json.loads(saved.read_text(encoding="utf-8"))
        elif stopped:
            continue
        else:
            out.mkdir(parents=True, exist_ok=True)
            print(label, flush=True)
            # A reply already on disk is graded again rather than requested again.
            if not (out / "reply.md").exists() and not request(prompt, out / "reply.md"):
                continue
            outcome = grade_reply(task, out, args.local)
            # "error" and "timeout" may be our machine's fault, so they are retried next time.
            if outcome["status"] in ("error", "timeout"):
                continue
            result = {"model": model, "condition": condition, "task": task.name, "run": n, **outcome}
            saved.write_text(json.dumps(result, indent=2), encoding="utf-8")
        if (args.retry_compile_errors and not stopped
                and result["status"] == "compile_error" and "retry" not in result):
            print(f"{label}: retry with compiler errors", flush=True)
            retry = retry_once(task, out, prompt, request, args.local)
            if retry:
                result["retry"] = retry  # kept apart, so the first answer's score never changes
                saved.write_text(json.dumps(result, indent=2), encoding="utf-8")
        results.append(result)

    if results:
        (ROOT / "RESULTS.md").write_text(summarise(results), encoding="utf-8")
        print(f"\n{len(results)}/{len(jobs)} runs scored. Table saved to RESULTS.md")
    if stopped:
        print(f"Stopped early: {stopped}\nRun the same command later to continue.")


if __name__ == "__main__":
    main()
