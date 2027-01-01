"""Rewrite the open issues on GitHub with fuller descriptions and a difficulty label.

    python update_issues.py            # preview one example and the list
    python update_issues.py --apply    # update GitHub (needs the gh CLI, logged in)

Issues are matched by title, so nothing new is created. Existing bodies are replaced.
"""
import argparse, json, subprocess, time

REPO = "akinosho-oluwatimilehin/soroban-eval"

# (title, difficulty, why, what to do)
TASKS = [
("Add task: English auction", "medium", "No task tests refunds to people who lose.",
 ["A bid must be higher than the current highest bid", "An outbid bidder gets their money back", "No bids at or after the deadline", "Settlement happens once, after the deadline", "Define what happens with no bids"]),
("Add task: crowdfund with refunds", "medium", "Tests two outcomes that depend on a goal and a deadline.",
 ["Pledges only before the deadline", "Owner claims only if the goal is met, once", "Backers refund only if the goal is missed, once", "Define the exactly-on-goal case"]),
("Add task: staking rewards", "hard", "Time-based accounting with several users is a common source of errors.",
 ["Rewards depend on amount and time staked", "A later staker earns nothing for earlier time", "Claiming twice pays nothing extra", "State how rounding works"]),
("Add task: admin transfer in two steps", "easy", "Tests who holds authority during a handover.",
 ["Only the admin proposes", "Only the proposed address accepts", "The old admin keeps control until then", "A new proposal replaces the old one"]),
("Add task: name registry with expiry", "medium", "Tests ownership that ends at a set time.",
 ["A live name cannot be taken", "Only the owner renews", "An expired name can be claimed", "Define the exact expiry second"]),
("Add task: constant-product swap", "hard", "Tests integer maths where rounding can drain a pool.",
 ["State the price formula and fee", "Enforce a minimum output", "The reserve product must not decrease", "Reject zero and negative amounts"]),
("Add task: lending with collateral", "hard", "Many rules interact: collateral, debt, price and liquidation.",
 ["Borrow only up to a stated ratio", "Liquidate only below a stated threshold", "Test exactly on the threshold", "Only the price admin changes the price"]),
("Add task: payment splitter", "easy", "Checks that rounding never creates or loses tokens.",
 ["Shares are set once", "State who receives the remainder", "Balances add up after every split"]),
("Add task: subscription billing", "medium", "Tests repeated charges over time.",
 ["One charge per period", "Cancelling stops future charges", "Define whether missed periods can be charged", "Only the subscriber subscribes or cancels"]),
("Add task: NFT ownership and transfer", "medium", "No task covers non-fungible ownership.",
 ["Only the admin mints, ids are unique", "Owner or approved address may transfer", "A transfer clears the approval"]),
("Add task: timelocked admin actions", "medium", "Tests queued actions and their timing.",
 ["Only the admin queues and cancels", "No run before the ready time", "An action runs once", "A cancelled action cannot run"]),
("Add task: pausable vault", "easy", "Tests an emergency stop that must not trap funds.",
 ["Only the admin pauses and unpauses", "Deposits fail while paused", "Withdrawals still work while paused"]),
("Add task: storage expiry (TTL)", "hard", "Storage lifetime is specific to Stellar and easy to get wrong.",
 ["State the threshold and extension in ledgers", "Writing and reading extend the entry", "Tests advance the ledger sequence and check the lifetime"]),
("Add task: oracle price with staleness check", "medium", "Using an old price is a real risk.",
 ["Only the oracle updates", "Reads fail when the price is too old", "Test exactly at the age limit", "Reject zero and negative prices"]),
("Add task: merkle airdrop claim", "hard", "Tests proof checking and one-time claims.",
 ["State the hash and leaf encoding exactly", "A valid proof claims once", "Wrong amount or address fails"]),
]

# (title, label, difficulty, why, steps, done when)
OTHER = [
("Add an Ollama provider", "enhancement", "medium", "Only Gemini is supported, so the benchmark needs an API key.",
 ["Add `ollama` to runner/providers.py using the local HTTP API", "Document setup in the README"], "`run.py --provider ollama` works and a test uses a fake server reply."),
("Add an OpenAI provider", "enhancement", "medium", "Comparing vendors needs a second hosted provider.",
 ["Add `openai` to runner/providers.py, reading OPENAI_API_KEY", "Retry 429 and 5xx"], "Mocked tests cover success and errors."),
("Record provider, date and SDK version in results", "enhancement", "easy", "Scores cannot be compared without knowing when and how they were made.",
 ["Add provider, UTC time and soroban-sdk version to result.json in runner/benchmark.py"], "Old results still load and tests cover both formats."),
("Retry network errors instead of stopping the benchmark", "bug", "easy", "In runner/providers.py a URLError or timeout exits at once, which ends the whole benchmark.",
 ["Retry it the same way as 429 and 503", "Stop only after the last attempt"], "A mocked test shows the retry."),
("Treat an empty or blocked model reply clearly", "bug", "medium", "A reply with no candidates ends the whole benchmark.",
 ["Record that run as `no_reply`", "Continue with the next job"], "A test covers it and RESULTS.md counts it as not passed."),
("Ignore comments when rejecting solutions", "bug", "medium", "runner/grade.py searches raw text, so `std::` in a comment rejects a valid solution.",
 ["Remove comments before checking", "Keep real uses rejected, including ones near comment markers in strings"], "Tests cover both cases."),
("Add a --tasks filter to benchmark.py", "enhancement", "easy", "Testing one new task currently means running all of them.",
 ["Accept values such as `--tasks 001 003`", "Do not silently drop other saved results from RESULTS.md"], "Tests cover the selection."),
("Export results as JSON", "enhancement", "easy", "Other tools cannot easily read a Markdown table.",
 ["Write results.json beside RESULTS.md with counts per model, task and condition"], "A test checks the structure."),
("Report failure reasons in RESULTS.md", "enhancement", "easy", "A pass rate does not say what went wrong.",
 ["Count compile errors, test failures and rejections per model and condition"], "A test checks the counts."),
("Verify the Windows instructions", "documentation", "easy", "Setup differs on Windows.",
 ["Follow the README with PowerShell and Docker Desktop", "Add the API key command and troubleshooting notes"], "The steps work from a fresh clone."),
("Test for overflow in token tasks", "task", "medium", "Large amounts are not tested.",
 ["Find arithmetic that can overflow", "State the expected behaviour in prompt.md", "Add tests"], "check_tasks.py passes and affected results are rerun."),
("Add a second broken solution per task", "enhancement", "medium", "One mistake per task does not show that each rule is tested.",
 ["Allow several files in broken/", "Run all of them in runner/check_tasks.py", "Update docs/adding-a-task.md"], "Every broken file must fail."),
("Validate task folders before grading", "enhancement", "easy", "A missing file gives a Python traceback.",
 ["Check required files first", "Name the task and missing file"], "A test covers it."),
("Make sandbox limits configurable", "enhancement", "easy", "Memory, CPU and timeout are fixed in runner/grade.py.",
 ["Add options that keep the current defaults"], "Tests check the docker command."),
("Pin the Rust version in the sandbox", "bug", "easy", "sandbox/Dockerfile uses rust:1-slim, so a compiler update can change results.",
 ["Pin an exact version", "Record it in the docs"], "CI passes."),
("Build the Wasm target as a check", "enhancement", "hard", "Tests compile natively, so a solution can pass yet fail to build for deployment.",
 ["Add a Wasm build with the Stellar CLI in the sandbox", "Keep grading offline"], "A build failure has its own status and every reference builds."),
("Run benchmark jobs in parallel", "enhancement", "hard", "Many runs take a long time.",
 ["Add --workers, default 1", "Respect rate limits", "Give workers separate build directories when needed"], "Resuming still works and tests cover it."),
("Count tokens and estimate cost", "enhancement", "medium", "Users cannot tell what a run costs.",
 ["Save provider token usage", "Total it per model"], "Old results still load."),
("Give the model one retry with compiler errors", "enhancement", "hard", "Real agents read compiler errors and try again.",
 ["Add an opt-in mode that sends errors back once", "Never send hidden test output", "Report it separately"], "Tests use a fake provider."),
("Add a results chart", "enhancement", "easy", "A chart makes differences easier to see.",
 ["Plot pass rates with and without the skill from saved results", "Show the number of runs"], "The command is documented."),
]


def build():
    out = []
    for title, level, why, rules in TASKS:
        body = (f"## Why\n{why}\n\n## Scope\nA new folder under tasks/ with prompt.md, starter.rs, tests/hidden.rs, "
                "reference/lib.rs, broken/lib.rs and the Cargo files. See docs/adding-a-task.md.\n\n## Rules to cover\n"
                + "".join(f"- {r}\n" for r in rules) + "- Authorisation for every restricted action\n\n## Done when\n"
                "- [ ] Every test follows from a rule in prompt.md\n- [ ] The broken solution fails for a realistic reason\n"
                "- [ ] `python runner/check_tasks.py` passes\n\n## Out of scope\nChanges to the grader.")
        out.append((title, "task", level, body))
    for title, label, level, why, steps, done in OTHER:
        body = (f"## Why\n{why}\n\n## What to do\n" + "".join(f"- {s}\n" for s in steps)
                + f"\n## Done when\n- [ ] {done}\n- [ ] `python -m unittest discover -s tests` passes\n\n"
                "## Out of scope\nUnrelated changes. Keep the pull request to this issue.")
        out.append((title, label, level, body))
    return out


def gh(*command):
    return subprocess.run(["gh", *command, "--repo", REPO], check=True,
                          capture_output=True, text=True, encoding="utf-8").stdout


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    issues = build()
    if not args.apply:
        for title, label, level, _ in issues:
            print(f"{level:6} {label:13} {title}")
        print(f"\n{len(issues)} issues. Example body:\n\n{issues[0][3]}")
        return
    for level in ("easy", "medium", "hard"):
        gh("label", "create", level, "--force")
    found = json.loads(gh("issue", "list", "--state", "open", "--limit", "500", "--json", "number,title"))
    numbers = {i["title"]: str(i["number"]) for i in found}
    for title, _, level, body in issues:
        if title not in numbers:
            print(f"not found, skipped: {title}")
            continue
        gh("issue", "edit", numbers[title], "--body", body, "--add-label", level)
        print(f"updated #{numbers[title]} {title}")
        time.sleep(2)


if __name__ == "__main__":
    main()
