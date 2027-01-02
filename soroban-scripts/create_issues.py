"""Create the issues in soroban-eval-issues.md on GitHub. Needs the gh CLI, logged in.

    python create_issues.py --skip 1          # preview
    python create_issues.py --skip 1 --create
"""
import argparse, re, subprocess, time
from pathlib import Path

REPO = "akinosho-oluwatimilehin/soroban-eval"

parser = argparse.ArgumentParser()
parser.add_argument("--create", action="store_true")
parser.add_argument("--skip", type=int, nargs="*", default=[])
args = parser.parse_args()

text = (Path(__file__).parent / "soroban-eval-issues.md").read_text(encoding="utf-8")
issues = re.findall(r"^## (\d+)\. (.+)\nLabel: (\w+)\n\n(.+)$", text, re.MULTILINE)


def gh(*command):
    return subprocess.run(["gh", *command, "--repo", REPO], check=True,
                          capture_output=True, text=True, encoding="utf-8").stdout


if args.create:
    for label in sorted({i[2] for i in issues}):
        gh("label", "create", label, "--force")
    # Running again after a failure must not create duplicates.
    existing = set(gh("issue", "list", "--state", "all", "--limit", "500",
                      "--json", "title", "--jq", ".[].title").splitlines())

for number, title, label, body in issues:
    if int(number) in args.skip:
        continue
    if not args.create:
        print(number, label, title)
    elif title not in existing:
        print(number, gh("issue", "create", "--title", title, "--label", label, "--body", body).strip())
        time.sleep(5)  # GitHub limits how fast issues can be created
