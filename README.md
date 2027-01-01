# Soroban Eval

![CI](https://github.com/akinosho-oluwatimilehin/soroban-eval/actions/workflows/ci.yml/badge.svg)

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

## Run the benchmark
    python runner/benchmark.py --models gemini-3.5-flash-lite

Runs every task 3 times, with and without the [Stellar skill](https://github.com/stellar/stellar-dev-skill),
and writes the scores to `RESULTS.md`. Run it again to continue after a rate limit. Needs Git.

Add `--workers 3` to grade three runs at the same time. Model calls are still made one at a time and
`--pause` seconds apart, so more workers do not use up a rate limit faster. Each worker may use
2 CPUs and 3 GB of memory. With `--local`, each worker has its own build directory.

Delete `results/benchmark/` to start afresh, for example after changing a task.

### Retry compile errors
Add `--retry-compile-errors` to give a model one more try when its answer does not compile. It is
shown the compiler's errors, never anything from the hidden tests. The scores after the retry get
their own table, and the first-answer scores stay as they are. It also works on runs you already have.

### Draw a chart
To draw the saved results as a chart:

    python runner/chart.py

It writes `results.svg`: a bar for each task with and without the skill, labelled with passed runs / total runs.


## Safety
Model-written code runs in a container with no network and limited memory and processes.
`--local` skips the sandbox: use it only on code you trust.

## Task layout
- `prompt.md` and `starter.rs`: what the model sees
- `tests/hidden.rs`: what the model does not see
- `reference/lib.rs`: must pass
- `broken/lib.rs`: must fail

## Documentation
- [Results](RESULTS.md)
- [How grading works, and its limits](docs/how-grading-works.md)
- [Adding a task](docs/adding-a-task.md)
- [Contributing](CONTRIBUTING.md)
- [Roadmap](ROADMAP.md)

MIT licence.
