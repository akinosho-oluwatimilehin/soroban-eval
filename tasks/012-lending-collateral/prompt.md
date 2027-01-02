# Lending with collateral

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
Users deposit a collateral token and borrow a debt token against it. There is no interest.

- `__constructor(admin, price_admin, collateral, debt, price)` stores them. `collateral` and
  `debt` are token addresses. `price` is the number of debt tokens that one collateral token is
  worth, with 7 decimals: `20_000_000` means 2 debt tokens.
- The **value** of a position is `collateral amount * price / 10_000_000`. Compare values
  without rounding, for example by multiplying both sides out.
- `supply(amount)`: only the admin authorises it. `amount` must be above zero
  (`InvalidAmount`). It moves `amount` debt tokens from the admin into the contract to lend.
- `set_price(price)`: only the price admin authorises it. `price` must be above zero
  (`InvalidAmount`).
- `deposit(user, amount)`: only `user` authorises it. `amount` must be above zero
  (`InvalidAmount`). It moves `amount` collateral tokens from `user` into the contract.
- `borrow(user, amount)`: only `user` authorises it. `amount` must be above zero
  (`InvalidAmount`). Afterwards the user's debt may be at most 75% of the value
  (`debt * 10_000 <= value * 7_500`), otherwise `LimitExceeded`. The contract must hold at least
  `amount` debt tokens (`NoLiquidity`). It sends `amount` debt tokens to `user`.
- `repay(user, amount)`: only `user` authorises it. `amount` must be above zero
  (`InvalidAmount`) and at most the user's debt (`RepayTooMuch`). It moves `amount` debt tokens
  from `user` into the contract and reduces the debt.
- `withdraw(user, amount)`: only `user` authorises it. `amount` must be above zero
  (`InvalidAmount`) and at most the user's collateral (`InsufficientCollateral`). Afterwards the
  debt must still be at most 75% of the value (`LimitExceeded`). It returns `amount` collateral
  tokens to `user`.
- `liquidate(liquidator, user)`: only `liquidator` authorises it. It is allowed only when the
  user has debt and the debt is **above** 80% of the value (`debt * 10_000 > value * 8_000`);
  otherwise it fails with `Healthy`. Exactly 80% is still healthy. The liquidator pays the
  user's whole debt in debt tokens to the contract and receives all of the user's collateral.
  The user's debt and collateral become zero.
- `collateral(user)` and `debt(user)` return the user's amounts, zero for a new user.

A failed call changes nothing. You may assume every product here fits in an `i128`.
