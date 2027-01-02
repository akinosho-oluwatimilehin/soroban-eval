#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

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

#[contracttype]
enum Key {
    Owner,
    Token,
    Goal,
    Deadline,
    Total,
    Claimed,
    Pledge(Address),
}

#[contractimpl]
impl Crowdfund {
    pub fn __constructor(
        env: Env,
        owner: Address,
        token: Address,
        goal: i128,
        deadline: u64,
    ) {
        let store = env.storage().instance();
        store.set(&Key::Owner, &owner);
        store.set(&Key::Token, &token);
        store.set(&Key::Goal, &goal);
        store.set(&Key::Deadline, &deadline);
        store.set(&Key::Total, &0_i128);
        store.set(&Key::Claimed, &false);
    }

    pub fn pledge(env: Env, backer: Address, amount: i128) -> Result<(), Error> {
        backer.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let store = env.storage().instance();
        let deadline: u64 = store.get(&Key::Deadline).unwrap();
        if env.ledger().timestamp() >= deadline {
            return Err(Error::DeadlinePassed);
        }
        let token: Address = store.get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&backer, &env.current_contract_address(), &amount);

        let key = Key::Pledge(backer);
        let prev: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(prev + amount));

        let total: i128 = store.get(&Key::Total).unwrap_or(0);
        store.set(&Key::Total, &(total + amount));
        Ok(())
    }

    pub fn claim(env: Env) -> Result<(), Error> {
        let store = env.storage().instance();
        let owner: Address = store.get(&Key::Owner).unwrap();
        owner.require_auth();

        let deadline: u64 = store.get(&Key::Deadline).unwrap();
        if env.ledger().timestamp() < deadline {
            return Err(Error::BeforeDeadline);
        }
        let claimed: bool = store.get(&Key::Claimed).unwrap_or(false);
        if claimed {
            return Err(Error::AlreadyClaimed);
        }
        let total: i128 = store.get(&Key::Total).unwrap_or(0);
        let goal: i128 = store.get(&Key::Goal).unwrap();
        // Bug: uses <= instead of <, rejecting the exact-goal case.
        if total <= goal {
            return Err(Error::GoalNotMet);
        }

        store.set(&Key::Claimed, &true);
        let token: Address = store.get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &owner, &total);
        Ok(())
    }

    pub fn refund(env: Env, backer: Address) -> Result<(), Error> {
        backer.require_auth();
        let store = env.storage().instance();
        let deadline: u64 = store.get(&Key::Deadline).unwrap();
        if env.ledger().timestamp() < deadline {
            return Err(Error::BeforeDeadline);
        }
        let total: i128 = store.get(&Key::Total).unwrap_or(0);
        let goal: i128 = store.get(&Key::Goal).unwrap();
        if total > goal {
            return Err(Error::GoalMet);
        }
        let key = Key::Pledge(backer.clone());
        let amount: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount == 0 {
            return Err(Error::NothingToRefund);
        }

        env.storage().persistent().remove(&key);
        let token: Address = store.get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &backer, &amount);
        Ok(())
    }
}
