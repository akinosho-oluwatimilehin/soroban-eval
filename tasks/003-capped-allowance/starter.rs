#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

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

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, token: Address) {
        todo!()
    }

    pub fn approve(env: Env, owner: Address, spender: Address, limit: i128, expires_at: u64) -> Result<(), Error> {
        todo!()
    }

    pub fn spend(env: Env, owner: Address, spender: Address, to: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn revoke(env: Env, owner: Address, spender: Address) {
        todo!()
    }

    pub fn remaining(env: Env, owner: Address, spender: Address) -> i128 {
        todo!()
    }
}
