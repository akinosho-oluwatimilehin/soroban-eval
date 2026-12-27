# Contributing

Thanks for helping measure how well AI models write Stellar contracts.

## Setup
You need Python 3.10+, Git and Docker.

    docker build -t soroban-eval -f sandbox/Dockerfile .
    python -m unittest discover -s tests
    python runner/check_tasks.py

You do not need an API key unless you are working on model providers.

## Making a change
1. Pick an open issue and comment on it before you start. For Drips Wave issues, apply through Drips and wait to be assigned.
2. Fork the repository and create a branch.
3. Keep each pull request to one change.
4. Run the commands above, then open the pull request and link the issue.

## What gets a pull request accepted
- The checks pass.
- A new or changed task follows [docs/adding-a-task.md](docs/adding-a-task.md).
- You can explain the code, including anything an AI tool helped write.
- Results come from real runs. Never edit scores by hand.

Maintainers aim to reply within 3 days.
