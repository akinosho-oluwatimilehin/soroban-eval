#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Symbol};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotFound = 1,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key { Note(Address, Symbol) }

/// Extend when fewer than this many ledgers remain.
const THRESHOLD: u32 = 100;
/// Extend so that this many ledgers remain.
const EXTEND_TO: u32 = 1_000;

fn extend_instance(env: &Env) {
    env.storage().instance().extend_ttl(THRESHOLD, EXTEND_TO);
}

#[contractimpl]
impl Task {
    pub fn put(env: Env, owner: Address, key: Symbol, value: u64) {
        owner.require_auth();
        extend_instance(&env);
        let k = Key::Note(owner, key);
        env.storage().persistent().set(&k, &value);
        env.storage().persistent().extend_ttl(&k, THRESHOLD, EXTEND_TO);
    }

    pub fn get(env: Env, owner: Address, key: Symbol) -> Option<u64> {
        extend_instance(&env);
        let k = Key::Note(owner, key);
        let value = env.storage().persistent().get(&k);
        if value.is_some() {
            env.storage().persistent().extend_ttl(&k, THRESHOLD, EXTEND_TO);
        }
        value
    }

    pub fn remove(env: Env, owner: Address, key: Symbol) -> Result<(), Error> {
        owner.require_auth();
        extend_instance(&env);
        let k = Key::Note(owner, key);
        if !env.storage().persistent().has(&k) {
            return Err(Error::NotFound);
        }
        env.storage().persistent().remove(&k);
        Ok(())
    }
}
