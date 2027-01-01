# Name registry with expiry

Complete the Soroban contract in `lib.rs`. Do not change the names, signatures or error codes.
An address registers a name and owns it until the registration expires.

- `__constructor(period)` stores how many seconds a registration lasts. It is above zero.
- `register(owner, name)`: only `owner` authorises it. The name expires `period` seconds after the
  current ledger timestamp. It fails with `NameTaken` if the name is live, even when `owner`
  already owns it. Anyone, including the previous owner, can register an expired name.
- `renew(name)`: only the name's current owner authorises it. It moves the expiry `period` seconds
  later, counted from the current expiry and not from the time of the call. A name can be renewed
  more than once. It fails with `NotRegistered` if the name was never registered or has expired.
- `owner_of(name)` returns the owner of a live name, and `None` if the name was never registered or
  has expired. Anyone can call it.

A name is live while the ledger timestamp is before its expiry. At exactly the expiry second it has
expired: it has no owner, it cannot be renewed, and it can be registered again.

Each name is independent of the others, and an address may own several. You may assume that no
expiry overflows a `u64`.
