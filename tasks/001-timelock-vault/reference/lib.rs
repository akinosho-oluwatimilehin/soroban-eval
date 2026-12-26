#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    UnlockInPast = 2,
    AlreadyDeposited = 3,
    NoDeposit = 4,
    StillLocked = 5,
}

#[contract]
pub struct Vault;

#[contracttype]
enum Key {
    Token,
    Deposit(Address),
}

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&Key::Token, &token);
    }

    pub fn deposit(env: Env, from: Address, amount: i128, unlock_time: u64) -> Result<(), Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if unlock_time <= env.ledger().timestamp() {
            return Err(Error::UnlockInPast);
        }
        let key = Key::Deposit(from.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyDeposited);
        }
        let token: Address = env.storage().instance().get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&from, &env.current_contract_address(), &amount);
        env.storage().persistent().set(&key, &(amount, unlock_time));
        Ok(())
    }

    pub fn withdraw(env: Env, from: Address) -> Result<(), Error> {
        from.require_auth();
        let key = Key::Deposit(from.clone());
        let (amount, unlock_time): (i128, u64) =
            env.storage().persistent().get(&key).ok_or(Error::NoDeposit)?;
        if env.ledger().timestamp() < unlock_time {
            return Err(Error::StillLocked);
        }
        env.storage().persistent().remove(&key);
        let token: Address = env.storage().instance().get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &from, &amount);
        Ok(())
    }
}
