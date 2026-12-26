# Soroban Eval

An open benchmark for how well AI models write Stellar (Soroban) smart contracts.

Status: early. It sends a task to a Gemini model and grades the answer against hidden tests.

## Requirements
Python 3.10+ and Docker. A Gemini API key to run models.

## Setup
    docker build -t soroban-eval -f sandbox/Dockerfile .

The first build downloads and compiles the Soroban SDK, so it is slow.

## Grade a solution
    python runner/grade.py tasks/001-timelock-vault tasks/001-timelock-vault/reference/lib.rs   # pass
    python runner/grade.py tasks/001-timelock-vault tasks/001-timelock-vault/broken/lib.rs      # fail

## Check all tasks
    python runner/check_tasks.py

## Run a model
Set `GEMINI_API_KEY`, then:

    python runner/run.py tasks/001-timelock-vault

Replies and results are saved under `results/`.

## Safety
Model-written code runs in a container with no network and limited memory and processes.
`--local` skips the sandbox: use it only on code you trust.

## Task layout
- `prompt.md` and `starter.rs`: what the model sees
- `tests/hidden.rs`: what the model does not see
- `reference/lib.rs`: must pass
- `broken/lib.rs`: must fail
