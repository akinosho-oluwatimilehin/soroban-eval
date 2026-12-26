#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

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

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, token: Address) {
        todo!()
    }

    pub fn deposit(env: Env, from: Address, amount: i128, unlock_time: u64) -> Result<(), Error> {
        todo!()
    }

    pub fn withdraw(env: Env, from: Address) -> Result<(), Error> {
        todo!()
    }
}
