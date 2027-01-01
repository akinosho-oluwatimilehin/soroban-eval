# Token vesting with a cliff

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
An admin locks tokens that are released to a beneficiary over time.

- `__constructor(admin, token)` stores them.
- `create(beneficiary, total, start, cliff, end)`: only the admin authorises it. It can succeed
  only once (`AlreadyCreated`). `total` must be above zero (`InvalidAmount`). Times are ledger
  timestamps and must satisfy `start <= cliff <= end` and `start < end` (`InvalidTime`). Times in
  the past are allowed. It moves `total` from the admin into the contract.
- `vested()` returns the amount released so far, including anything already claimed:
  - 0 if there is no schedule, or the timestamp is before `cliff`
  - `total` at or after `end`
  - otherwise `total * (timestamp - start) / (end - start)`, rounded down
- `claim()`: only the beneficiary authorises it. It pays `vested()` minus what was already
  claimed and returns the amount paid. It fails with `NoSchedule` if there is no schedule, and
  `NothingToClaim` if the amount would be zero.
- `revoke()`: only the admin authorises it. It fails with `NoSchedule` if there is no schedule,
  and `AlreadyRevoked` on a second call. The unvested amount returns to the admin at once.
  The amount vested at that moment stays claimable by the beneficiary, and `vested()` returns
  that amount from then on.

`vested()` must not overflow even when `total * (timestamp - start)` exceeds `i128::MAX`.
