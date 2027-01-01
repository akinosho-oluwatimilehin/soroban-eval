# Constant-product swap

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
A provider fills a pool with two tokens, and anyone can swap one for the other.

- `__constructor(provider, token_a, token_b)` stores them.
- `add_liquidity(amount_a, amount_b)`: only the provider authorises it. Both amounts must be above
  zero (`InvalidAmount`). It moves them from the provider into the contract and adds them to the
  reserves. Any ratio is allowed, and it can be called again.
- `reserves()` returns the reserves of `token_a` and `token_b`, in that order: 0 and 0 at first.
  Only `add_liquidity` and `swap` change them. Tokens that somebody sends straight to the
  contract do not count.
- `swap(user, token_in, amount_in, min_out)`: only `user` authorises it. It takes `amount_in` of
  `token_in` from the user, pays the user in the other token and returns the amount paid.
  Checks in order:
  1. `amount_in` and `min_out` are above zero (`InvalidAmount`)
  2. `token_in` is one of the two tokens (`UnknownToken`)
  3. the reserves are not zero (`NoLiquidity`)
  4. the amount to pay is at least `min_out` (`InsufficientOutput`)

The fee is 0.3% of `amount_in` and stays in the pool. The amount to pay is

    amount_in * 997 * reserve_out / (reserve_in * 1000 + amount_in * 997)

rounded down, with the reserves from before the swap. Afterwards `reserve_in` is higher by the whole
`amount_in`, and `reserve_out` is lower by the amount paid. For example, with reserves of 1000 and
1000, a swap of 100 pays 90 and leaves 1100 and 910.

A swap must never make the product of the two reserves smaller. A call that fails changes nothing.

You may assume that every product in the formula fits in an `i128`.
