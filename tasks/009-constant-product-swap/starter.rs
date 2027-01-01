#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    UnknownToken = 2,
    NoLiquidity = 3,
    InsufficientOutput = 4,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, provider: Address, token_a: Address, token_b: Address) {
        todo!()
    }

    pub fn add_liquidity(env: Env, amount_a: i128, amount_b: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn reserves(env: Env) -> (i128, i128) {
        todo!()
    }

    pub fn swap(env: Env, user: Address, token_in: Address, amount_in: i128, min_out: i128) -> Result<i128, Error> {
        todo!()
    }
}
