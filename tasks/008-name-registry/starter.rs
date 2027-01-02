#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env, Symbol};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NameTaken = 1,
    NotRegistered = 2,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, period: u64) {
        todo!()
    }

    pub fn register(env: Env, owner: Address, name: Symbol) -> Result<(), Error> {
        todo!()
    }

    pub fn renew(env: Env, name: Symbol) -> Result<(), Error> {
        todo!()
    }

    pub fn owner_of(env: Env, name: Symbol) -> Option<Address> {
        todo!()
    }
}
