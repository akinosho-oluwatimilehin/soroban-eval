#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyCreated = 1,
    InvalidAmount = 2,
    InvalidTime = 3,
    NoSchedule = 4,
    NothingToClaim = 5,
    AlreadyRevoked = 6,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        todo!()
    }

    pub fn create(env: Env, beneficiary: Address, total: i128, start: u64, cliff: u64, end: u64) -> Result<(), Error> {
        todo!()
    }

    pub fn vested(env: Env) -> i128 {
        todo!()
    }

    pub fn claim(env: Env) -> Result<i128, Error> {
        todo!()
    }

    pub fn revoke(env: Env) -> Result<(), Error> {
        todo!()
    }
}
