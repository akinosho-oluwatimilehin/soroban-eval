#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env, Symbol};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotFound = 1,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn put(env: Env, owner: Address, key: Symbol, value: u64) {
        todo!()
    }

    pub fn get(env: Env, owner: Address, key: Symbol) -> Option<u64> {
        todo!()
    }

    pub fn remove(env: Env, owner: Address, key: Symbol) -> Result<(), Error> {
        todo!()
    }
}
