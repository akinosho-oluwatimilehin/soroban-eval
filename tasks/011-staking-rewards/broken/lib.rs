#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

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

#[contracttype]
enum Key { Admin, StakeToken, RewardToken, Rate, Pool, Global, User(Address) }

/// Rewards per staked unit, scaled by `SCALE`, and when they were last brought up to date.
#[contracttype]
#[derive(Clone)]
struct Global { acc: i128, last: u64, total: i128 }

/// A staker's stake, the accumulator value their rewards were last settled at, and what they are owed.
#[contracttype]
#[derive(Clone)]
struct Position { stake: i128, index: i128, owed: i128 }

const SCALE: i128 = 1_000_000_000_000;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: Key) -> V {
    env.storage().instance().get(&key).unwrap()
}

fn global(env: &Env) -> Global {
    let mut g: Global = get(env, Key::Global);
    let now = env.ledger().timestamp();
    if g.total > 0 && now > g.last {
        let rate: i128 = get(env, Key::Rate);
        g.acc += rate * (now - g.last) as i128 * SCALE / g.total;
    }
    g.last = now;
    g
}

fn position(env: &Env, g: &Global, user: &Address) -> Position {
    let mut p: Position = env.storage().persistent().get(&Key::User(user.clone()))
        .unwrap_or(Position { stake: 0, index: g.acc, owed: 0 });
    p.owed += p.stake * (g.acc - p.index) / SCALE;
    p.index = g.acc;
    p
}

fn save(env: &Env, g: &Global, user: &Address, p: &Position) {
    env.storage().instance().set(&Key::Global, g);
    env.storage().persistent().set(&Key::User(user.clone()), p);
}

fn send(env: &Env, which: Key, from: &Address, to: &Address, amount: i128) {
    token::Client::new(env, &get(env, which)).transfer(from, to, &amount);
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, admin: Address, stake_token: Address, reward_token: Address, rate: i128) {
        let s = env.storage().instance();
        s.set(&Key::Admin, &admin);
        s.set(&Key::StakeToken, &stake_token);
        s.set(&Key::RewardToken, &reward_token);
        s.set(&Key::Rate, &rate);
        s.set(&Key::Pool, &0i128);
        s.set(&Key::Global, &Global { acc: 0, last: env.ledger().timestamp(), total: 0 });
    }

    pub fn fund(env: Env, amount: i128) -> Result<(), Error> {
        let admin: Address = get(&env, Key::Admin);
        admin.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        send(&env, Key::RewardToken, &admin, &env.current_contract_address(), amount);
        let pool: i128 = get(&env, Key::Pool);
        env.storage().instance().set(&Key::Pool, &(pool + amount));
        Ok(())
    }

    pub fn set_rate(env: Env, rate: i128) -> Result<(), Error> {
        get::<Address>(&env, Key::Admin).require_auth();
        if rate < 0 {
            return Err(Error::InvalidAmount);
        }
        let g = global(&env);
        env.storage().instance().set(&Key::Global, &g);
        env.storage().instance().set(&Key::Rate, &rate);
        Ok(())
    }

    pub fn stake(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut g = global(&env);
        let mut p: Position = env.storage().persistent().get(&Key::User(user.clone()))
            .unwrap_or(Position { stake: 0, index: g.acc, owed: 0 });
        send(&env, Key::StakeToken, &user, &env.current_contract_address(), amount);
        p.stake += amount;
        g.total += amount;
        save(&env, &g, &user, &p);
        Ok(())
    }

    pub fn unstake(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut g = global(&env);
        let mut p = position(&env, &g, &user);
        if amount > p.stake {
            return Err(Error::InsufficientStake);
        }
        p.stake -= amount;
        g.total -= amount;
        save(&env, &g, &user, &p);
        send(&env, Key::StakeToken, &env.current_contract_address(), &user, amount);
        Ok(())
    }

    pub fn claim(env: Env, user: Address) -> Result<i128, Error> {
        user.require_auth();
        let g = global(&env);
        let mut p = position(&env, &g, &user);
        let amount = p.owed;
        if amount == 0 {
            return Err(Error::NothingToClaim);
        }
        let pool: i128 = get(&env, Key::Pool);
        if amount > pool {
            return Err(Error::InsufficientRewards);
        }
        p.owed = 0;
        save(&env, &g, &user, &p);
        env.storage().instance().set(&Key::Pool, &(pool - amount));
        send(&env, Key::RewardToken, &env.current_contract_address(), &user, amount);
        Ok(amount)
    }

    pub fn earned(env: Env, user: Address) -> i128 {
        let g = global(&env);
        position(&env, &g, &user).owed
    }

    pub fn staked(env: Env, user: Address) -> i128 {
        env.storage().persistent().get::<_, Position>(&Key::User(user)).map_or(0, |p| p.stake)
    }
}
