# Time-lock vault

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.

- `__constructor(token)` stores the token the vault holds.
- `deposit(from, amount, unlock_time)` moves `amount` of the token from `from` into the vault.
  Only `from` may authorise it. `amount` must be above zero (`InvalidAmount`).
  `unlock_time` must be later than the current ledger timestamp (`UnlockInPast`).
  Each address may hold one deposit at a time (`AlreadyDeposited`).
- `withdraw(from)` returns the whole deposit to `from`. Only `from` may authorise it.
  It fails with `NoDeposit` if there is none, and `StillLocked` before `unlock_time`.
  Withdrawing exactly at `unlock_time` is allowed.
