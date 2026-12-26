#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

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

#[contracttype]
enum Key { Buyer, Seller, Arbiter, Token, Amount }

fn addr(env: &Env, key: Key) -> Address {
    env.storage().instance().get(&key).unwrap()
}

fn pay_out(env: &Env, to: Address) -> Result<(), Error> {
    let amount: i128 = env.storage().instance().get(&Key::Amount).unwrap_or(0);
    if amount == 0 {
        return Err(Error::NotFunded);
    }
    env.storage().instance().set(&Key::Amount, &0i128);
    token::Client::new(env, &addr(env, Key::Token)).transfer(&env.current_contract_address(), &to, &amount);
    Ok(())
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, buyer: Address, seller: Address, arbiter: Address, token: Address) {
        let s = env.storage().instance();
        s.set(&Key::Buyer, &buyer);
        s.set(&Key::Seller, &seller);
        s.set(&Key::Arbiter, &arbiter);
        s.set(&Key::Token, &token);
    }

    pub fn fund(env: Env, amount: i128) -> Result<(), Error> {
        let buyer = addr(&env, Key::Buyer);
        buyer.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if env.storage().instance().has(&Key::Amount) {
            return Err(Error::AlreadyFunded);
        }
        token::Client::new(&env, &addr(&env, Key::Token)).transfer(&buyer, &env.current_contract_address(), &amount);
        env.storage().instance().set(&Key::Amount, &amount);
        Ok(())
    }

    pub fn release(env: Env, caller: Address) -> Result<(), Error> {
        caller.require_auth();
        if caller != addr(&env, Key::Buyer) && caller != addr(&env, Key::Arbiter) {
            return Err(Error::NotAllowed);
        }
        pay_out(&env, addr(&env, Key::Seller))
    }

    pub fn refund(env: Env, caller: Address) -> Result<(), Error> {
        caller.require_auth();
        if caller != addr(&env, Key::Seller) && caller != addr(&env, Key::Buyer) && caller != addr(&env, Key::Arbiter) {
            return Err(Error::NotAllowed);
        }
        pay_out(&env, addr(&env, Key::Buyer))
    }
}
