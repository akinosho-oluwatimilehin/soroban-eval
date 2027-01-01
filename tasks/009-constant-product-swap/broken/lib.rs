#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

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

#[contracttype]
enum Key { Provider, TokenA, TokenB, Reserves }

fn addr(env: &Env, key: Key) -> Address {
    env.storage().instance().get(&key).unwrap()
}

fn reserves(env: &Env) -> (i128, i128) {
    env.storage().instance().get(&Key::Reserves).unwrap_or((0, 0))
}

fn transfer(env: &Env, token: &Address, from: &Address, to: &Address, amount: i128) {
    token::Client::new(env, token).transfer(from, to, &amount);
}

// Rounded up, so that a small swap still pays something.
fn amount_out(amount_in: i128, reserve_in: i128, reserve_out: i128) -> i128 {
    let after_fee = amount_in * 997;
    let divisor = reserve_in * 1000 + after_fee;
    (after_fee * reserve_out + divisor - 1) / divisor
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, provider: Address, token_a: Address, token_b: Address) {
        let s = env.storage().instance();
        s.set(&Key::Provider, &provider);
        s.set(&Key::TokenA, &token_a);
        s.set(&Key::TokenB, &token_b);
    }

    pub fn add_liquidity(env: Env, amount_a: i128, amount_b: i128) -> Result<(), Error> {
        let provider = addr(&env, Key::Provider);
        provider.require_auth();
        if amount_a <= 0 || amount_b <= 0 {
            return Err(Error::InvalidAmount);
        }
        let (a, b) = reserves(&env);
        env.storage().instance().set(&Key::Reserves, &(a + amount_a, b + amount_b));
        let pool = env.current_contract_address();
        transfer(&env, &addr(&env, Key::TokenA), &provider, &pool, amount_a);
        transfer(&env, &addr(&env, Key::TokenB), &provider, &pool, amount_b);
        Ok(())
    }

    pub fn reserves(env: Env) -> (i128, i128) {
        reserves(&env)
    }

    pub fn swap(env: Env, user: Address, token_in: Address, amount_in: i128, min_out: i128) -> Result<i128, Error> {
        user.require_auth();
        if amount_in <= 0 || min_out <= 0 {
            return Err(Error::InvalidAmount);
        }
        let (token_a, token_b) = (addr(&env, Key::TokenA), addr(&env, Key::TokenB));
        let a_in = token_in == token_a;
        if !a_in && token_in != token_b {
            return Err(Error::UnknownToken);
        }
        let (a, b) = reserves(&env);
        if a == 0 || b == 0 {
            return Err(Error::NoLiquidity);
        }
        let out = if a_in { amount_out(amount_in, a, b) } else { amount_out(amount_in, b, a) };
        if out < min_out {
            return Err(Error::InsufficientOutput);
        }
        let (after, token_out) =
            if a_in { ((a + amount_in, b - out), token_b) } else { ((a - out, b + amount_in), token_a) };
        env.storage().instance().set(&Key::Reserves, &after);
        let pool = env.current_contract_address();
        transfer(&env, &token_in, &user, &pool, amount_in);
        transfer(&env, &token_out, &pool, &user, out);
        Ok(out)
    }
}
