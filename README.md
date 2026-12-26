# Soroban Eval

An open benchmark for how well AI models write Stellar (Soroban) smart contracts.

Status: early. It grades a solution file against hidden tests. It does not call models yet.

## Requirements
Python 3.10+ and a recent Rust toolchain.

## Usage
    python runner/grade.py tasks/001-timelock-vault tasks/001-timelock-vault/reference/lib.rs   # pass
    python runner/grade.py tasks/001-timelock-vault tasks/001-timelock-vault/broken/lib.rs      # fail

The first run downloads and compiles the Soroban SDK, so it is slow.

**Warning:** grading runs the solution's code on your machine. Do not grade untrusted or
model-written code until sandboxing is added.

## Task layout
- `prompt.md` and `starter.rs`: what the model sees
- `tests/hidden.rs`: what the model does not see
- `reference/lib.rs`: must pass
- `broken/lib.rs`: must fail
