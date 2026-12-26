#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotSigner = 1,
    InvalidAmount = 2,
    NotFound = 3,
    AlreadyApproved = 4,
    NotEnoughApprovals = 5,
    AlreadyExecuted = 6,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, signers: Vec<Address>, threshold: u32, token: Address) {
        todo!()
    }

    pub fn propose(env: Env, proposer: Address, to: Address, amount: i128) -> Result<u32, Error> {
        todo!()
    }

    pub fn approve(env: Env, signer: Address, id: u32) -> Result<(), Error> {
        todo!()
    }

    pub fn execute(env: Env, id: u32) -> Result<(), Error> {
        todo!()
    }
}
