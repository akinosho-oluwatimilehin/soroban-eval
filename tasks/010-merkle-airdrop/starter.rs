#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, BytesN, Env, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyClaimed = 1,
    InvalidProof = 2,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, token: Address, root: BytesN<32>) {
        todo!()
    }

    pub fn claim(env: Env, claimant: Address, amount: i128, proof: Vec<BytesN<32>>) -> Result<(), Error> {
        todo!()
    }

    pub fn is_claimed(env: Env, claimant: Address) -> bool {
        todo!()
    }
}
