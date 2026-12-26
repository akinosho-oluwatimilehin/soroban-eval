# Multisig payments

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.

- `__constructor(signers, threshold, token)` stores them. Assume the values are valid.
- `propose(proposer, to, amount)`: `proposer` must authorise it and be a signer (`NotSigner`).
  `amount` must be above zero (`InvalidAmount`). Returns the proposal id, starting at 0.
  Proposing does not count as approving.
- `approve(signer, id)`: `signer` must authorise it and be a signer (`NotSigner`). Fails with
  `NotFound`, `AlreadyExecuted`, or `AlreadyApproved` if this signer approved it before.
- `execute(id)`: anyone may call it. Fails with `NotFound`, `AlreadyExecuted`, or
  `NotEnoughApprovals` below the threshold. It sends the tokens from the contract to `to`.
