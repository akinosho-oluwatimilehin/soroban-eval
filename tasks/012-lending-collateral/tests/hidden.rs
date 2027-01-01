use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env, IntoVal,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    coll: TokenClient<'static>,
    debt: TokenClient<'static>,
    admin: Address,
    price_admin: Address,
    user: Address,
    liquidator: Address,
}

/// One collateral token is worth 2 debt tokens. Nothing supplied yet.
fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    let coll = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let debt = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let [admin, price_admin, user, liquidator] = [0; 4].map(|_| Address::generate(&env));
    StellarAssetClient::new(&env, &coll).mint(&user, &1_000);
    StellarAssetClient::new(&env, &debt).mint(&admin, &10_000);
    StellarAssetClient::new(&env, &debt).mint(&liquidator, &10_000);
    let id = env.register(
        Task,
        (admin.clone(), price_admin.clone(), coll.clone(), debt.clone(), 20_000_000_i128),
    );
    T {
        c: TaskClient::new(&env, &id),
        coll: TokenClient::new(&env, &coll),
        debt: TokenClient::new(&env, &debt),
        env,
        admin,
        price_admin,
        user,
        liquidator,
    }
}

/// 1000 debt tokens supplied, and the user has deposited 100 collateral (value 200).
fn deposited() -> T {
    let t = setup();
    t.c.supply(&1_000);
    t.c.deposit(&t.user, &100);
    t
}

#[test]
fn deposit_moves_collateral_in() {
    let t = deposited();
    assert_eq!(t.c.collateral(&t.user), 100);
    assert_eq!(t.coll.balance(&t.user), 900);
    assert_eq!(t.coll.balance(&t.c.address), 100);
    assert_eq!(t.c.debt(&t.user), 0);
    assert_eq!(t.c.try_deposit(&t.user, &0), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.collateral(&t.liquidator), 0);
}

#[test]
fn borrows_up_to_the_ratio_and_not_beyond() {
    let t = deposited();
    assert_eq!(t.c.try_borrow(&t.user, &151), Err(Ok(Error::LimitExceeded)));
    assert_eq!(t.c.debt(&t.user), 0);
    t.c.borrow(&t.user, &150);
    assert_eq!(t.c.debt(&t.user), 150);
    assert_eq!(t.debt.balance(&t.user), 150);
    assert_eq!(t.c.try_borrow(&t.user, &1), Err(Ok(Error::LimitExceeded)));
    assert_eq!(t.c.try_borrow(&t.user, &0), Err(Ok(Error::InvalidAmount)));
}

#[test]
fn borrowing_needs_supplied_tokens() {
    let t = setup();
    t.c.deposit(&t.user, &100);
    assert_eq!(t.c.try_borrow(&t.user, &10), Err(Ok(Error::NoLiquidity)));
    assert_eq!(t.c.try_supply(&0), Err(Ok(Error::InvalidAmount)));
    t.c.supply(&10);
    assert_eq!(t.debt.balance(&t.admin), 9_990);
    t.c.borrow(&t.user, &10);
    assert_eq!(t.c.try_borrow(&t.user, &1), Err(Ok(Error::NoLiquidity)));
    assert_eq!(t.c.debt(&t.user), 10);
}

#[test]
fn liquidates_only_above_the_threshold() {
    let t = deposited();
    t.c.borrow(&t.user, &150);
    assert_eq!(t.c.try_liquidate(&t.liquidator, &t.user), Err(Ok(Error::Healthy)));
    // Value 187.5: the debt of 150 is exactly 80% of it.
    t.c.set_price(&18_750_000);
    assert_eq!(t.c.try_liquidate(&t.liquidator, &t.user), Err(Ok(Error::Healthy)));
    assert_eq!(t.c.debt(&t.user), 150);
    // A price one unit lower puts the debt just above 80%.
    t.c.set_price(&18_749_999);
    t.c.liquidate(&t.liquidator, &t.user);
    assert_eq!(t.debt.balance(&t.liquidator), 10_000 - 150);
    assert_eq!(t.coll.balance(&t.liquidator), 100);
    assert_eq!(t.coll.balance(&t.c.address), 0);
    assert_eq!(t.c.debt(&t.user), 0);
    assert_eq!(t.c.collateral(&t.user), 0);
}

#[test]
fn a_position_without_debt_is_never_liquidated() {
    let t = deposited();
    t.c.set_price(&1);
    assert_eq!(t.c.try_liquidate(&t.liquidator, &t.user), Err(Ok(Error::Healthy)));
    assert_eq!(t.c.collateral(&t.user), 100);
}
