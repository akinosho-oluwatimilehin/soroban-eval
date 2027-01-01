#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyCreated = 1,
    InvalidAmount = 2,
    InvalidTime = 3,
    NoSchedule = 4,
    NothingToClaim = 5,
    AlreadyRevoked = 6,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key { Admin, Token, Schedule }

#[contracttype]
pub struct Schedule {
    beneficiary: Address,
    total: i128,
    start: u64,
    cliff: u64,
    end: u64,
    claimed: i128,
    revoked: bool,
}

fn admin(env: &Env) -> Address {
    env.storage().instance().get(&Key::Admin).unwrap()
}

fn load(env: &Env) -> Option<Schedule> {
    env.storage().instance().get(&Key::Schedule)
}

fn save(env: &Env, s: &Schedule) {
    env.storage().instance().set(&Key::Schedule, s);
}

fn token_client(env: &Env) -> token::Client<'_> {
    let id: Address = env.storage().instance().get(&Key::Token).unwrap();
    token::Client::new(env, &id)
}

// After revoke, `total` holds the amount that had vested.
fn released(env: &Env, s: &Schedule) -> i128 {
    let now = env.ledger().timestamp();
    if s.revoked {
        s.total
    } else if now < s.cliff {
        0
    } else if now >= s.end {
        s.total
    } else {
        let total = s.total as u128;
        let elapsed = (now - s.start) as u128;
        let duration = (s.end - s.start) as u128;
        let q = total / duration;
        let r = total % duration;
        (q * elapsed + (r * elapsed) / duration) as i128
    }
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, admin: Address, token: Address) {
        env.storage().instance().set(&Key::Admin, &admin);
        env.storage().instance().set(&Key::Token, &token);
    }

    pub fn create(env: Env, beneficiary: Address, total: i128, start: u64, cliff: u64, end: u64) -> Result<(), Error> {
        let admin = admin(&env);
        admin.require_auth();
        if load(&env).is_some() {
            return Err(Error::AlreadyCreated);
        }
        if total <= 0 {
            return Err(Error::InvalidAmount);
        }
        if start > cliff || cliff > end || start >= end {
            return Err(Error::InvalidTime);
        }
        save(&env, &Schedule { beneficiary, total, start, cliff, end, claimed: 0, revoked: false });
        token_client(&env).transfer(&admin, &env.current_contract_address(), &total);
        Ok(())
    }

    pub fn vested(env: Env) -> i128 {
        load(&env).map_or(0, |s| released(&env, &s))
    }

    pub fn claim(env: Env) -> Result<i128, Error> {
        let mut s = load(&env).ok_or(Error::NoSchedule)?;
        s.beneficiary.require_auth();
        let due = released(&env, &s) - s.claimed;
        if due == 0 {
            return Err(Error::NothingToClaim);
        }
        s.claimed += due;
        save(&env, &s);
        token_client(&env).transfer(&env.current_contract_address(), &s.beneficiary, &due);
        Ok(due)
    }

    pub fn revoke(env: Env) -> Result<(), Error> {
        let admin = admin(&env);
        admin.require_auth();
        let mut s = load(&env).ok_or(Error::NoSchedule)?;
        if s.revoked {
            return Err(Error::AlreadyRevoked);
        }
        let kept = released(&env, &s);
        let returned = s.total - kept;
        s.total = kept;
        s.revoked = true;
        save(&env, &s);
        if returned > 0 {
            token_client(&env).transfer(&env.current_contract_address(), &admin, &returned);
        }
        Ok(())
    }
}
