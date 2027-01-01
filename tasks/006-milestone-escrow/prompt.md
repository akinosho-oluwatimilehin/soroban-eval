# Milestone escrow with disputes

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
A client pays a worker in milestones. An arbiter settles disputes.

- `__constructor(client, worker, arbiter, token)` stores them.
- `create(amounts, deadline, review_period)`: only the client authorises it. It can succeed only
  once (`AlreadyCreated`). `amounts` must not be empty, every amount must be above zero, and their
  sum must not overflow `i128` (`InvalidAmount`). `deadline` must be later than the ledger timestamp
  (`InvalidTime`), and `review_period` above zero (`InvalidTime`). It moves the sum of `amounts`
  from the client into the contract.

Milestones are numbered from 0. Every function below fails with `NotFound` if the milestone does
not exist, and with `WrongState` if the milestone is not in a state that allows the action.
Check authorisation first, then `NotFound`, then `WrongState`, then time.

- `submit(id)`: the worker. Allowed when Pending and the timestamp is before `deadline`
  (`TooLate`). The milestone becomes Submitted and the submission time is stored.
- `approve(id)`: the client. Allowed when Submitted. Pays the worker; the milestone is Closed.
- `dispute(id)`: the client. Allowed when Submitted and the timestamp is before
  submission time + `review_period` (`TooLate`). The milestone becomes Disputed.
- `claim(id)`: the worker. Allowed when Submitted and the timestamp is at or after
  submission time + `review_period` (`TooEarly`). Pays the worker; Closed.
- `resolve(id, worker_amount)`: the arbiter. Allowed when Disputed. `worker_amount` must be
  from 0 to the milestone amount inclusive (`InvalidAmount`). Pays it to the worker and the
  rest to the client; Closed.
- `reclaim(id)`: the client. Allowed when Pending and the timestamp is at or after `deadline`
  (`TooEarly`). Returns the amount to the client; Closed.
