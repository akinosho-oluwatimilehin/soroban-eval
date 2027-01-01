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
