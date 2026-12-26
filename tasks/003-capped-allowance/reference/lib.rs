#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    NoAllowance = 2,
    Expired = 3,
    LimitExceeded = 4,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key { Token, Allowance(Address, Address) }

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&Key::Token, &token);
    }

    pub fn approve(env: Env, owner: Address, spender: Address, limit: i128, expires_at: u64) -> Result<(), Error> {
        owner.require_auth();
        if limit <= 0 {
            return Err(Error::InvalidAmount);
        }
        if expires_at <= env.ledger().timestamp() {
            return Err(Error::Expired);
        }
        env.storage().persistent().set(&Key::Allowance(owner, spender), &(limit, expires_at));
        Ok(())
    }

    pub fn spend(env: Env, owner: Address, spender: Address, to: Address, amount: i128) -> Result<(), Error> {
        spender.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let key = Key::Allowance(owner.clone(), spender);
        let (left, expires_at): (i128, u64) =
            env.storage().persistent().get(&key).ok_or(Error::NoAllowance)?;
        if env.ledger().timestamp() >= expires_at {
            return Err(Error::Expired);
        }
        if amount > left {
            return Err(Error::LimitExceeded);
        }
        env.storage().persistent().set(&key, &(left - amount, expires_at));
        let token: Address = env.storage().instance().get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer_from(&env.current_contract_address(), &owner, &to, &amount);
        Ok(())
    }

    pub fn revoke(env: Env, owner: Address, spender: Address) {
        owner.require_auth();
        env.storage().persistent().remove(&Key::Allowance(owner, spender));
    }

    pub fn remaining(env: Env, owner: Address, spender: Address) -> i128 {
        match env.storage().persistent().get::<_, (i128, u64)>(&Key::Allowance(owner, spender)) {
            Some((left, expires_at)) if env.ledger().timestamp() < expires_at => left,
            _ => 0,
        }
    }
}
