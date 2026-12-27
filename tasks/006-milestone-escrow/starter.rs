#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyCreated = 1,
    InvalidAmount = 2,
    InvalidTime = 3,
    NotFound = 4,
    WrongState = 5,
    TooEarly = 6,
    TooLate = 7,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, client: Address, worker: Address, arbiter: Address, token: Address) {
        todo!()
    }

    pub fn create(env: Env, amounts: Vec<i128>, deadline: u64, review_period: u64) -> Result<(), Error> {
        todo!()
    }

    pub fn submit(env: Env, id: u32) -> Result<(), Error> {
        todo!()
    }

    pub fn approve(env: Env, id: u32) -> Result<(), Error> {
        todo!()
    }

    pub fn dispute(env: Env, id: u32) -> Result<(), Error> {
        todo!()
    }

    pub fn claim(env: Env, id: u32) -> Result<(), Error> {
        todo!()
    }

    pub fn resolve(env: Env, id: u32, worker_amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn reclaim(env: Env, id: u32) -> Result<(), Error> {
        todo!()
    }
}
