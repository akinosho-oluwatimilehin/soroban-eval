#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env, Symbol};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NameTaken = 1,
    NotRegistered = 2,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key {
    Period,
    Name(Symbol),
}

#[contracttype]
pub struct Record {
    owner: Address,
    expiry: u64,
}

fn period(env: &Env) -> u64 {
    env.storage().instance().get(&Key::Period).unwrap()
}

// The stored record, even if it has expired.
fn stored(env: &Env, name: &Symbol) -> Option<Record> {
    env.storage().persistent().get(&Key::Name(name.clone()))
}

// The record only while the name is live: at the expiry second it is already gone.
fn live(env: &Env, name: &Symbol) -> Option<Record> {
    stored(env, name).filter(|r| env.ledger().timestamp() < r.expiry)
}

fn save(env: &Env, name: Symbol, record: &Record) {
    env.storage().persistent().set(&Key::Name(name), record);
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, period: u64) {
        env.storage().instance().set(&Key::Period, &period);
    }

    pub fn register(env: Env, owner: Address, name: Symbol) -> Result<(), Error> {
        owner.require_auth();
        if live(&env, &name).is_some() {
            return Err(Error::NameTaken);
        }
        let expiry = env.ledger().timestamp() + period(&env);
        save(&env, name, &Record { owner, expiry });
        Ok(())
    }

    pub fn renew(env: Env, name: Symbol) -> Result<(), Error> {
        let mut record = stored(&env, &name).ok_or(Error::NotRegistered)?;
        record.owner.require_auth();
        record.expiry += period(&env);
        save(&env, name, &record);
        Ok(())
    }

    pub fn owner_of(env: Env, name: Symbol) -> Option<Address> {
        live(&env, &name).map(|r| r.owner)
    }
}
