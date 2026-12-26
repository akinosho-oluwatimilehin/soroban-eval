# Escrow with an arbiter

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.

- `__constructor(buyer, seller, arbiter, token)` stores the parties and the token.
- `fund(amount)` moves `amount` from the buyer into the contract. Only the buyer may authorise it.
  `amount` must be above zero (`InvalidAmount`). An escrow can be funded only once, even after
  it has been released or refunded (`AlreadyFunded`).
- `release(caller)` pays the whole amount to the seller. `caller` must authorise it and must be
  the buyer or the arbiter (`NotAllowed`).
- `refund(caller)` returns the whole amount to the buyer. `caller` must authorise it and must be
  the seller or the arbiter (`NotAllowed`).
- `release` and `refund` fail with `NotFunded` if the contract holds no escrow.
