#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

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

#[contracttype]
enum Key { Admin, PriceAdmin, Collateral, Debt, Price, Position(Address) }

#[contracttype]
#[derive(Clone, Default)]
struct Position { collateral: i128, debt: i128 }

const PRICE_SCALE: i128 = 10_000_000;
const MAX_BORROW_BPS: i128 = 7_500;
const LIQUIDATION_BPS: i128 = 8_000;

fn get<V: soroban_sdk::TryFromVal<Env, soroban_sdk::Val>>(env: &Env, key: Key) -> V {
    env.storage().instance().get(&key).unwrap()
}

fn load(env: &Env, user: &Address) -> Position {
    env.storage().persistent().get(&Key::Position(user.clone())).unwrap_or_default()
}

fn save(env: &Env, user: &Address, p: &Position) {
    env.storage().persistent().set(&Key::Position(user.clone()), p);
}

/// Whether `debt` is at most `bps` of the collateral's value, compared without rounding:
/// debt * 10_000 <= collateral * price / PRICE_SCALE * bps.
fn within(env: &Env, p: &Position, bps: i128) -> bool {
    let price: i128 = get(env, Key::Price);
    p.debt * 10_000 * PRICE_SCALE <= p.collateral * price * bps
}

fn move_tokens(env: &Env, which: Key, from: &Address, to: &Address, amount: i128) {
    token::Client::new(env, &get(env, which)).transfer(from, to, &amount);
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, admin: Address, price_admin: Address, collateral: Address, debt: Address, price: i128) {
        let s = env.storage().instance();
        s.set(&Key::Admin, &admin);
        s.set(&Key::PriceAdmin, &price_admin);
        s.set(&Key::Collateral, &collateral);
        s.set(&Key::Debt, &debt);
        s.set(&Key::Price, &price);
    }

    pub fn supply(env: Env, amount: i128) -> Result<(), Error> {
        let admin: Address = get(&env, Key::Admin);
        admin.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        move_tokens(&env, Key::Debt, &admin, &env.current_contract_address(), amount);
        Ok(())
    }

    pub fn set_price(env: Env, price: i128) -> Result<(), Error> {
        get::<Address>(&env, Key::PriceAdmin).require_auth();
        if price <= 0 {
            return Err(Error::InvalidAmount);
        }
        env.storage().instance().set(&Key::Price, &price);
        Ok(())
    }

    pub fn deposit(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        move_tokens(&env, Key::Collateral, &user, &env.current_contract_address(), amount);
        let mut p = load(&env, &user);
        p.collateral += amount;
        save(&env, &user, &p);
        Ok(())
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut p = load(&env, &user);
        if amount > p.collateral {
            return Err(Error::InsufficientCollateral);
        }
        p.collateral -= amount;
        if !within(&env, &p, MAX_BORROW_BPS) {
            return Err(Error::LimitExceeded);
        }
        save(&env, &user, &p);
        move_tokens(&env, Key::Collateral, &env.current_contract_address(), &user, amount);
        Ok(())
    }

    pub fn borrow(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut p = load(&env, &user);
        p.debt += amount;
        if !within(&env, &p, MAX_BORROW_BPS) {
            return Err(Error::LimitExceeded);
        }
        let debt_token = token::Client::new(&env, &get(&env, Key::Debt));
        if debt_token.balance(&env.current_contract_address()) < amount {
            return Err(Error::NoLiquidity);
        }
        save(&env, &user, &p);
        debt_token.transfer(&env.current_contract_address(), &user, &amount);
        Ok(())
    }

    pub fn repay(env: Env, user: Address, amount: i128) -> Result<(), Error> {
        user.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let mut p = load(&env, &user);
        if amount > p.debt {
            return Err(Error::RepayTooMuch);
        }
        move_tokens(&env, Key::Debt, &user, &env.current_contract_address(), amount);
        p.debt -= amount;
        save(&env, &user, &p);
        Ok(())
    }

    pub fn liquidate(env: Env, liquidator: Address, user: Address) -> Result<(), Error> {
        liquidator.require_auth();
        let p = load(&env, &user);
        let price: i128 = get(&env, Key::Price);
        if p.debt == 0 || p.debt * 10_000 * PRICE_SCALE < p.collateral * price * LIQUIDATION_BPS {
            return Err(Error::Healthy);
        }
        move_tokens(&env, Key::Debt, &liquidator, &env.current_contract_address(), p.debt);
        move_tokens(&env, Key::Collateral, &env.current_contract_address(), &liquidator, p.collateral);
        save(&env, &user, &Position::default());
        Ok(())
    }

    pub fn collateral(env: Env, user: Address) -> i128 {
        load(&env, &user).collateral
    }

    pub fn debt(env: Env, user: Address) -> i128 {
        load(&env, &user).debt
    }
}
