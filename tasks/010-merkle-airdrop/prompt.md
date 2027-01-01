# Merkle airdrop

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
Many addresses can each claim a fixed amount of a token. The contract stores only the root of a
Merkle tree over all entries, and whoever claims brings the proof for their entry.

- `__constructor(token, root)` stores them. The contract is funded by sending tokens to it.
- `claim(claimant, amount, proof)`: only `claimant` authorises it. It pays `amount` from the contract
  to `claimant`. Checks in order:
  1. `claimant` has not claimed before (`AlreadyClaimed`)
  2. `proof` leads from the leaf of `claimant` and `amount` to the root (`InvalidProof`)
- `is_claimed(claimant)` returns whether `claimant` has claimed.

Each address has at most one entry in the tree, and every amount in it is above zero. A call that
fails changes nothing, so the right claim still works afterwards.

## Hashes

Every hash is SHA-256. `||` joins bytes.

- Leaf: `sha256(0x00 || address || amount)`, where `0x00` is a single byte, `address` is the bytes that
  `claimant.to_xdr(&env)` returns (from the trait `soroban_sdk::xdr::ToXdr`), and `amount` is the
  `i128` as 16 bytes, big-endian.
- Node above two hashes: `sha256(0x01 || smaller || larger)`, where `0x01` is a single byte. The two
  hashes are ordered by comparing their bytes from the first one on.

`proof` lists the other hash of each pair, from the leaf up to the root. Start with the leaf, and
combine it with each hash in the list. The result must equal the root. The list can have any
length: it is empty if the tree has one entry, whose leaf is then the root.

## Example

A tree with two entries:

| Address | Amount | Leaf |
|---|---|---|
| `CAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQC526` | 100 | `be4804a5c65d90dfedb323993db366065eead21ec896e6e2a77ef56e4cb5bc14` |
| `CABAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAFNSZ` | 250 | `f57aea4456dfec2f9fd51479c6522d68b2d8e26adf13352ed8ee66e1f2f1cedc` |

The root is `984f98cea9836837a6a26864967681f091a5fa8bda4d55555a949fa063acf6b3`. The proof of each
address holds one hash: the leaf of the other one.
