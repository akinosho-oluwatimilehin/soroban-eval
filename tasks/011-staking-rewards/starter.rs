#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    InsufficientStake = 2,
    NothingToClaim = 3,
    InsufficientRewards = 4,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, admin: Address, stake_token: Address, reward_token: Address, rate: i128) {
        todo!()
    }

    pub fn fund(env: Env, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn set_rate(env: Env, rate: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn stake(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn unstake(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn claim(env: Env, user: Address) -> Result<i128, Error> {
        todo!()
    }

    pub fn earned(env: Env, user: Address) -> i128 {
        todo!()
    }

    pub fn staked(env: Env, user: Address) -> i128 {
        todo!()
    }
}
