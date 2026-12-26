# Capped allowance

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
An owner lets a spender pay others from the owner's balance, up to a limit and before a deadline.
The owner separately approves this contract on the token, so move funds with the token's
`transfer_from`, using this contract as the spender.

- `__constructor(token)` stores the token.
- `approve(owner, spender, limit, expires_at)`: only `owner` may authorise it. `limit` must be above
  zero (`InvalidAmount`). `expires_at` must be later than the ledger timestamp (`Expired`).
  A new approval replaces the old one for that owner and spender.
- `spend(owner, spender, to, amount)`: only `spender` needs to authorise it. Checks in order:
  `amount` above zero (`InvalidAmount`), an allowance exists (`NoAllowance`), the timestamp is
  before `expires_at` (`Expired`), `amount` is within what is left (`LimitExceeded`).
- `revoke(owner, spender)`: only `owner` may authorise it. It removes the allowance.
- `remaining(owner, spender)` returns what is left, or 0 if there is no live allowance.
