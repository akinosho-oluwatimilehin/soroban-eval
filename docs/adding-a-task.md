# Adding a task

Create `tasks/NNN-short-name/` with:

| File | Purpose |
|---|---|
| `prompt.md` | Every rule the contract must follow |
| `starter.rs` | Signatures and error codes, with `todo!()` bodies |
| `tests/hidden.rs` | Tests for those rules |
| `reference/lib.rs` | A correct solution |
| `broken/lib.rs` | The reference with one realistic mistake |
| `Cargo.toml`, `Cargo.lock` | Copied unchanged from task 001 |

Rules:
- Every test must follow from a sentence in `prompt.md`.
- Test edge values, such as "exactly at the deadline".
- Test authorisation.
- Do not require one particular way of storing data.

Check your task with `python runner/check_tasks.py`. If a file is missing, it names the task and the
file, and checks the other tasks.
