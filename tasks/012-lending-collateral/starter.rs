#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAmount = 1,
    InsufficientCollateral = 2,
    LimitExceeded = 3,
    NoLiquidity = 4,
    RepayTooMuch = 5,
    Healthy = 6,
}

#[contract]
pub struct Task;

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, admin: Address, price_admin: Address, collateral: Address, debt: Address, price: i128) {
        todo!()
    }

    pub fn supply(env: Env, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn set_price(env: Env, price: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn deposit(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn borrow(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn repay(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        todo!()
    }

    pub fn liquidate(env: Env, liquidator: Address, user: Address) -> Result<(), Error> {
        todo!()
    }

    pub fn collateral(env: Env, user: Address) -> i128 {
        todo!()
    }

    pub fn debt(env: Env, user: Address) -> i128 {
        todo!()
    }
}
