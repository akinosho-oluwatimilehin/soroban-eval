#!/usr/bin/env python3
"""Ask a model to solve a task, then grade the answer in the sandbox.

    python runner/run.py tasks/001-timelock-vault
    python runner/run.py tasks/001-timelock-vault --model gemini-3.5-flash-lite
"""
import argparse, json, re
from datetime import datetime, timezone
from pathlib import Path

from grade import ROOT, grade
from providers import PROVIDERS


def build_prompt(task: Path) -> str:
    # Only the description and starter code. The model never sees the hidden tests.
    description = (task / "prompt.md").read_text(encoding="utf-8")
    starter = (task / "starter.rs").read_text(encoding="utf-8")
    return (f"{description}\nStarter `lib.rs` (soroban-sdk 30.1.0):\n\n```rust\n{starter}```\n\n"
            "Reply with the complete `lib.rs` in a single rust code block.")


def extract_code(reply: str) -> str:
    blocks = re.findall(r"```(?:rust|rs)?[ \t]*\r?\n(.*?)```", reply, re.DOTALL)
    return max(blocks, key=len) if blocks else reply


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("task", type=Path)
    parser.add_argument("--provider", default="gemini", choices=PROVIDERS)
    parser.add_argument("--model", default="gemini-3.8-flash")
    args = parser.parse_args()
    task = args.task.resolve()

    reply = PROVIDERS[args.provider](args.model, build_prompt(task))
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    out = ROOT / "results" / args.model / task.name / stamp
    out.mkdir(parents=True)
    (out / "reply.md").write_text(reply, encoding="utf-8")
    (out / "lib.rs").write_text(extract_code(reply), encoding="utf-8")

    result = {"task": task.name, "model": args.model, **grade(task, out / "lib.rs")}
    (out / "result.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(f"{result['status']}: {result['passed']}/{result['total']} tests  ->  {out}")


if __name__ == "__main__":
    main()
