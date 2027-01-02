# Issues to create on GitHub

## 1. Add task: token vesting with a cliff
Label: task

Release tokens linearly after a cliff date. Test just before the cliff, at it, midway and after the end, including integer rounding. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 2. Add task: English auction
Label: task

Bids, outbid refunds and settlement after a deadline. Test low bids and double settlement. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 3. Add task: crowdfund with refunds
Label: task

Pledges, a goal and a deadline; refunds only if the goal is missed. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 4. Add task: staking rewards
Label: task

Rewards in proportion to amount and time staked. Test rounding and several stakers. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 5. Add task: admin transfer in two steps
Label: task

Propose then accept a new admin. Test that the old admin keeps control until acceptance. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 6. Add task: name registry with expiry
Label: task

Register, renew and reclaim names. Test ownership and the exact expiry time. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 7. Add an Ollama provider
Label: enhancement

Add `ollama` to runner/providers.py using the local HTTP API. Done when: run.py works with --provider ollama, the README explains it, and a test covers reply parsing without a live server.

## 8. Add an OpenAI provider
Label: enhancement

Add `openai` to runner/providers.py, reading OPENAI_API_KEY, with retries on 429 and 5xx. Done when: a mocked test covers success and errors.

## 9. Record provider, date and SDK version in results
Label: enhancement

benchmark.py saves only model, condition, task and run. Add the provider, UTC time and soroban-sdk version to result.json. Old results must still load. Done when: tests cover both formats.

## 10. Retry network errors instead of stopping the benchmark
Label: bug

In providers.py a URLError or timeout raises SystemExit at once, which stops the whole benchmark. Retry it like 429 and 503. Done when: a mocked test shows the retry.

## 11. Treat an empty or blocked model reply clearly
Label: bug

When Gemini returns no candidates, providers.py raises SystemExit and the benchmark stops. Record that run as `no_reply` and continue. Done when: a test covers it.

## 12. Ignore comments when rejecting solutions
Label: bug

grade.py searches the raw text, so a comment containing `std::` gets a solution rejected. Strip comments before checking, without letting real uses through. Done when: tests cover both cases.

## 13. Add a --tasks filter to benchmark.py
Label: enhancement

Allow running selected tasks, for example `--tasks 001 003`. RESULTS.md must still include other saved runs or say they are excluded. Done when: tests cover the selection.

## 14. Export results as JSON
Label: enhancement

Write results.json next to RESULTS.md with per-model, per-task and per-condition counts. Done when: a test checks the structure.

## 15. Report failure reasons in RESULTS.md
Label: enhancement

Add a table counting compile errors, test failures and rejections per model and condition. Done when: a test checks the counts.

## 16. Verify the Windows instructions
Label: documentation

Follow the README on Windows with PowerShell and Docker Desktop. Add the exact commands for setting the API key and a short troubleshooting section.

## 17. Add task: constant-product swap
Label: task

Swap two tokens with a minimum output. Test rounding and slippage. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 18. Add task: lending with collateral
Label: task

Deposit, borrow and liquidate with a fixed price. Test the exact liquidation boundary. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 19. Add task: payment splitter
Label: task

Split payments by shares. Test that rounding never loses or creates tokens. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 20. Add task: subscription billing
Label: task

Charge once per period and allow cancelling. Test early and repeated charges. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 21. Add task: NFT ownership and transfer
Label: task

Mint, approve and transfer. Test that approval clears after a transfer. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 22. Add task: timelocked admin actions
Label: task

Queue, wait, then run or cancel an action. Test the exact ready time. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 23. Add task: pausable vault
Label: task

An admin can pause deposits while withdrawals stay open. Test authorisation. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 24. Add task: storage expiry (TTL)
Label: task

A contract must extend the lifetime of its storage. Tests advance the ledger sequence. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 25. Test for overflow in token tasks
Label: task

Find tasks where large amounts could overflow, state the rule in the prompt and add tests. Done when: check_tasks.py passes and affected results are marked for rerun.

## 26. Add a second broken solution per task
Label: enhancement

One mistake per task does not show that each rule is tested. Support several files in broken/, each of which must fail. Done when: check_tasks.py runs all of them and docs are updated.

## 27. Validate task folders before grading
Label: enhancement

A missing file currently gives a Python traceback. Name the missing file and task instead. Done when: a test covers it.

## 28. Make sandbox limits configurable
Label: enhancement

Memory, CPU and timeout are fixed in grade.py. Add options with the same defaults. Done when: tests check the docker command.

## 29. Pin the Rust version in the sandbox
Label: bug

The Dockerfile uses rust:1-slim, so a new compiler can change results. Pin an exact version and record it in the docs. Done when: CI passes.

## 30. Build the Wasm target as a check
Label: enhancement

Tests compile natively, so a solution may pass yet fail to build for deployment. Add a Wasm build step using the Stellar CLI, without network access during grading. Done when: a build failure has its own status.

## 31. Run benchmark jobs in parallel
Label: enhancement

Add --workers, keeping the default at 1 and respecting rate limits. Done when: resuming still works and tests cover it.

## 32. Count tokens and estimate cost
Label: enhancement

Save the token usage each provider returns and total it per model. Done when: old results still load.

## 33. Give the model one retry with compiler errors
Label: enhancement

Add an opt-in mode that sends compile errors back once. Report it separately from first-try scores. Done when: tests use a fake provider.

## 34. Add a results chart
Label: enhancement

Generate an image comparing pass rates with and without the skill, from saved results. Done when: the script is documented.

## 35. Add task: oracle price with staleness check
Label: task

Reject prices older than a limit. Test the exact age boundary and unauthorised updates. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 36. Add task: merkle airdrop claim
Label: task

Claim once with a valid proof. Test repeat claims and wrong proofs. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 37. Add task: signature verification with replay protection
Label: task

Accept a signed message once. Test a reused nonce and a wrong signer. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 38. Add task: contract factory
Label: task

Deploy child contracts from a stored hash. Test salts and authorisation. Explain how the child Wasm is provided. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 39. Add task: upgradeable contract
Label: task

Only an admin can upgrade, and stored data must survive. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 40. Add task: token-weighted voting
Label: task

Vote once per proposal before a deadline. Test moving tokens to vote twice. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 41. Add task: flash loan
Label: task

Lend and require repayment with a fee in one call. Test short repayment. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 42. Add task: paginated registry
Label: task

Store a growing list without keeping it in one entry. Test page boundaries. Done when: it follows docs/adding-a-task.md and check_tasks.py passes.

## 43. Add difficulty levels to tasks
Label: enhancement

Store easy, medium or hard per task and show it in RESULTS.md. Done when: check_tasks.py rejects a missing level.

## 44. Add categories to tasks
Label: enhancement

Tag tasks by topic, such as auth, tokens or time, and total results by topic. Done when: a test checks the totals.

## 45. Keep a history of benchmark results
Label: enhancement

A new run overwrites RESULTS.md. Save dated snapshots so changes can be compared. Done when: documented and tested.

## 46. Add a command to regrade saved replies
Label: enhancement

After a test or grader fix, regrade reply.md files without calling a model. Done when: a test covers it.

## 47. Add a dry-run option to benchmark.py
Label: enhancement

List the planned and already finished runs without calling a model. Done when: a test confirms no provider call.

## 48. Show confidence intervals for pass rates
Label: enhancement

Add an interval beside each total so small samples are not over-read. Done when: the method is documented and tested.

## 49. Accept the skill version as an option
Label: enhancement

The skill commit is fixed in benchmark.py. Allow another commit and keep results for each separate. Done when: resuming cannot mix versions.

## 50. Test which skill files matter
Label: enhancement

Allow choosing the skill files added to the prompt and record the choice. Done when: results for different choices stay separate.

## 51. Add code formatting and lint checks
Label: enhancement

Check Python with Ruff and reference solutions with rustfmt in CI. Done when: CI passes.

## 52. Cache the sandbox build in CI
Label: enhancement

CI rebuilds all dependencies on each run. Cache the Docker layers. Done when: an unchanged rebuild is faster, with timings in the pull request.

## 53. Add a security policy
Label: documentation

Add SECURITY.md explaining how to report a sandbox escape privately. Done when: linked from the README.

## 54. Explain how to read the results
Label: documentation

Add a worked example showing one failed run, from reply to failing test. Done when: linked from the README.

