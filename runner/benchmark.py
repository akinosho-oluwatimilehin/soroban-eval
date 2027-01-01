#!/usr/bin/env python3
"""Run every task several times, with and without the Stellar skill, and score the results.

    python runner/benchmark.py --models gemini-3.5-flash-lite
    python runner/benchmark.py --models gemini-3.5-flash-lite gemini-3.8-flash --repeats 5

Finished runs are kept, so running the same command again carries on where it stopped.
"""
import argparse, json, subprocess, time
from datetime import date

from grade import ROOT, grade
from providers import PROVIDERS
from run import build_prompt, extract_code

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


def token_totals(results: list) -> dict:
    totals = {}
    for model in sorted({r["model"] for r in results}):
        mine = [r for r in results if r["model"] == model]
        measured = [r["usage"] for r in mine if isinstance(r.get("usage"), dict)]
        if measured:
            inp = sum(u.get("input_tokens", 0) for u in measured)
            out = sum(u.get("output_tokens", 0) for u in measured)
            tot = sum(
                u.get("total_tokens", u.get("input_tokens", 0) + u.get("output_tokens", 0))
                for u in measured
            )
        else:
            inp = out = tot = None
        totals[model] = {
            "input_tokens": inp,
            "output_tokens": out,
            "total_tokens": tot,
            "measured_runs": len(measured),
            "total_runs": len(mine),
        }
    return totals


def summarise(results: list) -> str:
    def rate(rows):
        return f"{sum(r['status'] == 'pass' for r in rows)}/{len(rows)}" if rows else "-"

    def fmt(n):
        return "-" if n is None else str(n)

    lines = ["# Results", "",
             f"Passed runs / total runs. Updated {date.today()}. Stellar skill commit `{SKILL_COMMIT[:7]}`.",
             "The skill's text is added to the prompt; this is not an agent with the skill installed.", "",
             "| Model | Task | Without skill | With skill |", "|---|---|---|---|"]
    for model in sorted({r["model"] for r in results}):
        mine = [r for r in results if r["model"] == model]
        for task in sorted({r["task"] for r in mine}) + ["**All tasks**"]:
            rows = mine if task.startswith("*") else [r for r in mine if r["task"] == task]
            cells = [rate([r for r in rows if r["condition"] == c]) for c in CONDITIONS]
            lines.append(f"| {model} | {task} | {cells[0]} | {cells[1]} |")

    lines.extend(["", "## Token usage", "",
                  "| Model | Input tokens | Output tokens | Total tokens | Measured runs |",
                  "|---|---|---|---|---|"])
    for model, t in token_totals(results).items():
        lines.append(
            f"| {model} | {fmt(t['input_tokens'])} | {fmt(t['output_tokens'])} "
            f"| {fmt(t['total_tokens'])} | {t['measured_runs']}/{t['total_runs']} |"
        )
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--models", nargs="+", default=["gemini-3.5-flash-lite"])
    parser.add_argument("--provider", default="gemini", choices=PROVIDERS)
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--pause", type=float, default=10, help="seconds between model calls")
    parser.add_argument("--local", action="store_true", help="no sandbox: trusted code only")
    args = parser.parse_args()

    tasks = sorted(p for p in (ROOT / "tasks").iterdir() if p.is_dir())
    skill = load_skill()
    jobs = [(m, c, t, n) for n in range(1, args.repeats + 1)
            for m in args.models for t in tasks for c in CONDITIONS]
    results, stopped = [], None

    for i, (model, condition, task, n) in enumerate(jobs, 1):
        out = ROOT / "results" / "benchmark" / model / condition / task.name / f"run-{n}"
        saved = out / "result.json"
        label = f"[{i}/{len(jobs)}] {model} {condition:5} {task.name} run {n}"
        if saved.exists():
            results.append(json.loads(saved.read_text(encoding="utf-8")))
            continue
        if stopped:
            continue
        out.mkdir(parents=True, exist_ok=True)
        print(label, flush=True)
        start = time.monotonic()
        # A reply already on disk is graded again rather than requested again.
        usage_file = out / "usage.json"
        if not (out / "reply.md").exists():
            try:
                extra = skill if condition == "skill" else ""
                reply, usage = PROVIDERS[args.provider](model, extra + build_prompt(task))
            except SystemExit as error:
                stopped = str(error)  # usually the free limit: keep what we have
                continue
            (out / "reply.md").write_text(reply, encoding="utf-8")
            if usage is not None:
                usage_file.write_text(json.dumps(usage, indent=2), encoding="utf-8")
            time.sleep(args.pause)
        code = extract_code((out / "reply.md").read_text(encoding="utf-8"))
        (out / "lib.rs").write_text(code, encoding="utf-8")
        outcome = grade(task, out / "lib.rs", local=args.local)
        (out / "log.txt").write_text(outcome.pop("log"), encoding="utf-8")
        print(f"      {outcome['status']} {outcome['passed']}/{outcome['total']}"
              f" in {time.monotonic() - start:.0f}s", flush=True)
        # "error" and "timeout" may be our machine's fault, so they are retried next time.
        if outcome["status"] not in ("error", "timeout"):
            result = {"model": model, "condition": condition, "task": task.name, "run": n, **outcome}
            if usage_file.exists():
                result["usage"] = json.loads(usage_file.read_text(encoding="utf-8"))
            saved.write_text(json.dumps(result, indent=2), encoding="utf-8")
            results.append(result)

    if results:
        (ROOT / "RESULTS.md").write_text(summarise(results), encoding="utf-8")
        print(f"\n{len(results)}/{len(jobs)} runs scored. Table saved to RESULTS.md")
    if stopped:
        print(f"Stopped early: {stopped}\nRun the same command later to continue.")


if __name__ == "__main__":
    main()
