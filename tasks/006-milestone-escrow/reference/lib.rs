#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyCreated = 1,
    InvalidAmount = 2,
    InvalidTime = 3,
    NotFound = 4,
    WrongState = 5,
    TooEarly = 6,
    TooLate = 7,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key { Client, Worker, Arbiter, Token, Terms, Milestone(u32) }

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum State { Pending, Submitted, Disputed, Closed }

#[contracttype]
pub struct Milestone { amount: i128, state: State, submitted_at: u64 }

fn addr(env: &Env, key: Key) -> Address {
    env.storage().instance().get(&key).unwrap()
}

fn auth(env: &Env, key: Key) {
    addr(env, key).require_auth();
}

fn load(env: &Env, id: u32, wanted: State) -> Result<Milestone, Error> {
    let m: Milestone = env.storage().persistent().get(&Key::Milestone(id)).ok_or(Error::NotFound)?;
    if m.state == wanted { Ok(m) } else { Err(Error::WrongState) }
}

fn save(env: &Env, id: u32, m: &Milestone) {
    env.storage().persistent().set(&Key::Milestone(id), m);
}

fn terms(env: &Env) -> (u64, u64) {
    env.storage().instance().get(&Key::Terms).unwrap()
}

fn pay(env: &Env, to: Key, amount: i128) {
    if amount > 0 {
        token::Client::new(env, &addr(env, Key::Token))
            .transfer(&env.current_contract_address(), &addr(env, to), &amount);
    }
}

fn close(env: &Env, id: u32, mut m: Milestone, worker_amount: i128) {
    let rest = m.amount - worker_amount;
    m.state = State::Closed;
    save(env, id, &m);
    pay(env, Key::Worker, worker_amount);
    pay(env, Key::Client, rest);
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, client: Address, worker: Address, arbiter: Address, token: Address) {
        let s = env.storage().instance();
        s.set(&Key::Client, &client);
        s.set(&Key::Worker, &worker);
        s.set(&Key::Arbiter, &arbiter);
        s.set(&Key::Token, &token);
    }

    pub fn create(env: Env, amounts: Vec<i128>, deadline: u64, review_period: u64) -> Result<(), Error> {
        auth(&env, Key::Client);
        if env.storage().instance().has(&Key::Terms) {
            return Err(Error::AlreadyCreated);
        }
        if amounts.is_empty() {
            return Err(Error::InvalidAmount);
        }
        let mut total = 0i128;
        for amount in amounts.iter() {
            if amount <= 0 {
                return Err(Error::InvalidAmount);
            }
            total = total.checked_add(amount).ok_or(Error::InvalidAmount)?;
        }
        if deadline <= env.ledger().timestamp() || review_period == 0 {
            return Err(Error::InvalidTime);
        }
        for (id, amount) in amounts.iter().enumerate() {
            save(&env, id as u32, &Milestone { amount, state: State::Pending, submitted_at: 0 });
        }
        env.storage().instance().set(&Key::Terms, &(deadline, review_period));
        token::Client::new(&env, &addr(&env, Key::Token))
            .transfer(&addr(&env, Key::Client), &env.current_contract_address(), &total);
        Ok(())
    }

    pub fn submit(env: Env, id: u32) -> Result<(), Error> {
        auth(&env, Key::Worker);
        let mut m = load(&env, id, State::Pending)?;
        if env.ledger().timestamp() >= terms(&env).0 {
            return Err(Error::TooLate);
        }
        m.state = State::Submitted;
        m.submitted_at = env.ledger().timestamp();
        save(&env, id, &m);
        Ok(())
    }

    pub fn approve(env: Env, id: u32) -> Result<(), Error> {
        auth(&env, Key::Client);
        let m = load(&env, id, State::Submitted)?;
        let amount = m.amount;
        close(&env, id, m, amount);
        Ok(())
    }

    pub fn dispute(env: Env, id: u32) -> Result<(), Error> {
        auth(&env, Key::Client);
        let mut m = load(&env, id, State::Submitted)?;
        if env.ledger().timestamp() >= m.submitted_at + terms(&env).1 {
            return Err(Error::TooLate);
        }
        m.state = State::Disputed;
        save(&env, id, &m);
        Ok(())
    }

    pub fn claim(env: Env, id: u32) -> Result<(), Error> {
        auth(&env, Key::Worker);
        let m = load(&env, id, State::Submitted)?;
        if env.ledger().timestamp() < m.submitted_at + terms(&env).1 {
            return Err(Error::TooEarly);
        }
        let amount = m.amount;
        close(&env, id, m, amount);
        Ok(())
    }

    pub fn resolve(env: Env, id: u32, worker_amount: i128) -> Result<(), Error> {
        auth(&env, Key::Arbiter);
        let m = load(&env, id, State::Disputed)?;
        if worker_amount < 0 || worker_amount > m.amount {
            return Err(Error::InvalidAmount);
        }
        close(&env, id, m, worker_amount);
        Ok(())
    }

    pub fn reclaim(env: Env, id: u32) -> Result<(), Error> {
        auth(&env, Key::Client);
        let m = load(&env, id, State::Pending)?;
        if env.ledger().timestamp() < terms(&env).0 {
            return Err(Error::TooEarly);
        }
        close(&env, id, m, 0);
        Ok(())
    }
}
