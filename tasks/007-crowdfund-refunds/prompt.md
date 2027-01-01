# Crowdfund with refunds

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.

- `__constructor(owner, token, goal, deadline)` stores the campaign owner, token address,
  funding goal and deadline timestamp.
- `pledge(backer, amount)` moves `amount` of `token` from `backer` into the contract and adds
  it to `backer`'s pledge and the total raised. Only `backer` may authorise it. `amount` must
  be above zero (`InvalidAmount`). Pledges are only allowed while the ledger timestamp is
  strictly before `deadline` (`DeadlinePassed`). A backer may pledge more than once.
- `claim()` transfers the entire total raised to `owner`. Only `owner` may authorise it.
  It fails with `BeforeDeadline` if the ledger timestamp is before `deadline`,
  `AlreadyClaimed` if already claimed, and `GoalNotMet` if the total raised is less than
  `goal`. If the total raised is equal to `goal`, the goal is met and `claim` succeeds.
- `refund(backer)` returns `backer`'s full pledged amount to `backer`. Only `backer` may
  authorise it. It fails with `BeforeDeadline` if the ledger timestamp is before `deadline`,
  `GoalMet` if the total raised is greater than or equal to `goal`, and `NothingToRefund` if
  `backer` has no unrefunded pledge. Each backer may refund only once.

Check authorisation first, then the error conditions in the order listed for each function.
