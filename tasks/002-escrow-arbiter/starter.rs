#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    AlreadyFunded = 2,
    NotFunded = 3,
    NotAllowed = 4,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, buyer: Address, seller: Address, arbiter: Address, token: Address) {
        todo!()
    }

    pub fn fund(env: Env, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn release(env: Env, caller: Address) -> Result<(), Error> {
        todo!()
    }

    pub fn refund(env: Env, caller: Address) -> Result<(), Error> {
        todo!()
    }
}
