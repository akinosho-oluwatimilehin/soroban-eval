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
