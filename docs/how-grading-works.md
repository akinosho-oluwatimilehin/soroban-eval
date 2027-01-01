# How grading works

1. The model receives `prompt.md` and `starter.rs`. It is not sent the hidden tests.
2. The longest Rust code block in its reply becomes `lib.rs`.
3. Code that is not `no_std`, or uses `std`, `include!` or `cfg(test)`, is **rejected**.
4. The code is compiled with the task's hidden tests in a container with no network,
   limited memory, CPU and processes.
5. If every test passes, `stellar contract build` builds it for Wasm, as for a deployment. The tests
   run natively, so they do not show whether this works.

| Status | Meaning |
|---|---|
| `pass` | Every hidden test passed, and it built for Wasm |
| `fail` | It compiled, but at least one test failed |
| `compile_error` | It did not compile |
| `wasm_error` | Every hidden test passed, but it did not build for Wasm |
| `rejected` | It used something that is not allowed |
| `timeout`, `error` | Not scored; retried on the next benchmark run |

## The optional retry
With `benchmark.py --retry-compile-errors`, a model whose answer is a `compile_error` gets one more
try. The contract is compiled again with an empty test file, and only those errors are sent back.
If it compiles on its own, for example because a function was renamed, there is nothing that can be
shown, so there is no retry. The first answer and the retry are scored in separate tables.

## Limits of the results
- Tests check behaviour. They are not a security audit.
- The tests are public in this repository, so a model could have seen them in training.
- A few runs per task is a small sample. Read differences of one or two passes with caution.
- "With skill" puts three files of the Stellar skill into the prompt. It does not reproduce
  an agent that chooses which files to read.
- Rejection is a text check, not a full defence against code that tries to cheat.
