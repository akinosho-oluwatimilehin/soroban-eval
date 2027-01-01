# Staking rewards

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
Users stake one token and earn a second token over time, shared in proportion to their stake.

- `__constructor(admin, stake_token, reward_token, rate)` stores them. `rate` is the number of
  reward tokens paid out per second, in total, to everyone who has stake.
- `fund(amount)`: only the admin authorises it. `amount` must be above zero (`InvalidAmount`).
  It moves `amount` reward tokens from the admin into the contract.
- `set_rate(rate)`: only the admin authorises it. `rate` must not be negative (`InvalidAmount`).
  Zero is allowed and pauses rewards. Time before the change earns at the old rate.
- `stake(user, amount)`: only `user` authorises it. `amount` must be above zero
  (`InvalidAmount`). It moves `amount` stake tokens from `user` into the contract.
- `unstake(user, amount)`: only `user` authorises it. `amount` must be above zero
  (`InvalidAmount`) and at most the user's stake (`InsufficientStake`). It returns `amount` stake
  tokens to `user`. Rewards earned so far stay with the user.
- `earned(user)` returns the rewards the user has earned and not yet claimed.
- `claim(user)`: only `user` authorises it. It pays `earned(user)` in reward tokens and returns
  the amount paid. It fails with `NothingToClaim` if that is zero, and with
  `InsufficientRewards` if it is more than the funded rewards not yet paid out. A failed claim
  pays nothing and keeps the user's rewards.
- `staked(user)` returns the user's stake.
