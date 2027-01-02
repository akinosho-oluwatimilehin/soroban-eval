# Storage lifetime (TTL)

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
Owners store small numbered notes. Notes must not expire while they are in use.

- `put(owner, key, value)`: only `owner` authorises it. It stores `value` under `owner` and
  `key`, replacing any earlier value. Notes are kept in **persistent** storage, and nothing else is.
- `get(owner, key)` returns the value, or `None` if there is none. It needs no authorisation,
  and reading a missing note stores nothing.
- `remove(owner, key)`: only `owner` authorises it. It deletes the note, or fails with
  `NotFound` if there is none.
- Notes of different owners, and different keys, are separate.

Lifetime. Every entry has a last ledger in which it is live. Lifetimes are counted in ledgers,
using the ledger sequence number.

- The threshold is **100** ledgers and the extension is **1000** ledgers.
- When `put` writes a note, or `get` finds one, and the note's last live ledger is 100 ledgers
  or fewer after the current ledger, extend it so that its last live ledger becomes the current
  ledger + 1000. If more than 100 ledgers remain, leave its lifetime unchanged.
- A new note is extended the same way, so it lives until the current ledger + 1000.
- Every function also extends the contract instance by the same rule.
