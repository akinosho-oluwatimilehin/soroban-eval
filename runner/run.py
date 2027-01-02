#!/usr/bin/env python3
"""Ask a model to solve a task, then grade the answer in the sandbox.

    python runner/run.py tasks/001-timelock-vault
    python runner/run.py tasks/001-timelock-vault --model gemini-3.5-flash-lite
"""
import argparse, json, re, time
from datetime import datetime, timezone
from pathlib import Path

from grade import ROOT, grade
from providers import PROVIDERS

MAX_ERRORS = 10_000  # characters: the first errors matter most


def build_prompt(task: Path) -> str:
    # Only the description and starter code. The model never sees the hidden tests.
    description = (task / "prompt.md").read_text(encoding="utf-8")
    starter = (task / "starter.rs").read_text(encoding="utf-8")
    return (f"{description}\nStarter `lib.rs` (soroban-sdk 30.1.0):\n\n```rust\n{starter}```\n\n"
            "Reply with the complete `lib.rs` in a single rust code block.")


def build_retry_prompt(prompt: str, code: str, errors: str) -> str:
    # `errors` must come from compile_errors(), which never sees the hidden tests.
    return (f"{prompt}\n\nYour previous answer was:\n\n```rust\n{code}\n```\n\n"
            f"It did not compile. The compiler said:\n\n```\n{errors[:MAX_ERRORS]}\n```\n\n"
            "Fix it. Reply with the complete `lib.rs` in a single rust code block.")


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

    start = time.monotonic()
    print(f"[1/2] Asking {args.model} to solve {task.name}...", flush=True)
    reply = PROVIDERS[args.provider](args.model, build_prompt(task))
    print(f"      reply received in {time.monotonic() - start:.0f}s", flush=True)
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    out = ROOT / "results" / args.model / task.name / stamp
    out.mkdir(parents=True)
    (out / "reply.md").write_text(reply, encoding="utf-8")
    (out / "lib.rs").write_text(extract_code(reply), encoding="utf-8")

    start = time.monotonic()
    print("[2/2] Compiling and testing in the sandbox (this can take a few minutes)...", flush=True)
    result = {"task": task.name, "model": args.model, **grade(task, out / "lib.rs")}
    if getattr(reply, "usage", None):
        result["usage"] = reply.usage
    print(f"      finished in {time.monotonic() - start:.0f}s", flush=True)
    (out / "result.json").write_text(json.dumps(result, indent=2), encoding="utf-8")
    print(f"{result['status']}: {result['passed']}/{result['total']} tests  ->  {out}")


if __name__ == "__main__":
    main()
