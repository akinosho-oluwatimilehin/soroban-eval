#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    DeadlinePassed = 2,
    BeforeDeadline = 3,
    GoalNotMet = 4,
    GoalMet = 5,
    AlreadyClaimed = 6,
    NothingToRefund = 7,
}

#[contract]
pub struct Crowdfund;

#[contractimpl]
impl Crowdfund {
    pub fn __constructor(
        env: Env,
        owner: Address,
        token: Address,
        goal: i128,
        deadline: u64,
    ) {
        todo!()
    }

    pub fn pledge(env: Env, backer: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn claim(env: Env) -> Result<(), Error> {
        todo!()
    }

    pub fn refund(env: Env, backer: Address) -> Result<(), Error> {
        todo!()
    }
}
