use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    stake: TokenClient<'static>,
    reward: TokenClient<'static>,
    admin: Address,
    a: Address,
    b: Address,
}

/// Rate 10 reward tokens per second. Nothing funded yet. Each user holds 1000 stake tokens.
fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let stake = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let reward = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (admin, a, b) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    StellarAssetClient::new(&env, &reward).mint(&admin, &1_000_000);
    for user in [&a, &b] {
        StellarAssetClient::new(&env, &stake).mint(user, &1_000);
    }
    let id = env.register(Task, (admin.clone(), stake.clone(), reward.clone(), 10_i128));
    T {
        c: TaskClient::new(&env, &id),
        stake: TokenClient::new(&env, &stake),
        reward: TokenClient::new(&env, &reward),
        env,
        admin,
        a,
        b,
    }
}

/// As `setup`, with 100 000 reward tokens funded.
fn funded() -> T {
    let t = setup();
    t.c.fund(&100_000);
    t
}

fn at(t: &T, time: u64) {
    t.env.ledger().set_timestamp(time);
}

#[test]
fn shares_by_amount_staked() {
    let t = funded();
    t.c.stake(&t.a, &100);
    t.c.stake(&t.b, &300);
    at(&t, 1_100);
    assert_eq!(t.c.earned(&t.a), 250);
    assert_eq!(t.c.earned(&t.b), 750);
}

#[test]
fn a_later_staker_earns_nothing_for_earlier_time() {
    let t = funded();
    t.c.stake(&t.a, &100);
    at(&t, 1_100);
    t.c.stake(&t.b, &100);
    at(&t, 1_200);
    assert_eq!(t.c.earned(&t.a), 1_500);
    assert_eq!(t.c.earned(&t.b), 500);
}

#[test]
fn added_stake_earns_from_when_it_is_added() {
    let t = funded();
    t.c.stake(&t.a, &100);
    t.c.stake(&t.b, &100);
    at(&t, 1_100);
    t.c.stake(&t.a, &200);
    assert_eq!(t.c.staked(&t.a), 300);
    at(&t, 1_200);
    assert_eq!(t.c.earned(&t.a), 1_250);
    assert_eq!(t.c.earned(&t.b), 750);
}

#[test]
fn claiming_twice_pays_nothing_extra() {
    let t = funded();
    t.c.stake(&t.a, &100);
    at(&t, 1_100);
    assert_eq!(t.c.claim(&t.a), 1_000);
    assert_eq!(t.c.try_claim(&t.a), Err(Ok(Error::NothingToClaim)));
    assert_eq!(t.c.earned(&t.a), 0);
    assert_eq!(t.reward.balance(&t.a), 1_000);
    at(&t, 1_150);
    assert_eq!(t.c.claim(&t.a), 500);
    assert_eq!(t.reward.balance(&t.a), 1_500);
}

#[test]
fn rewards_are_rounded_down() {
    let t = funded();
    t.c.stake(&t.a, &1);
    t.c.stake(&t.b, &2);
    at(&t, 1_001);
    assert_eq!(t.c.earned(&t.a), 3);
    assert_eq!(t.c.earned(&t.b), 6);
    assert_eq!(t.c.claim(&t.b), 6);
}

#[test]
fn time_with_nothing_staked_pays_nobody() {
    let t = funded();
    at(&t, 1_100);
    t.c.stake(&t.a, &100);
    at(&t, 1_200);
    assert_eq!(t.c.earned(&t.a), 1_000);
    t.c.unstake(&t.a, &100);
    at(&t, 1_300);
    assert_eq!(t.c.earned(&t.a), 1_000);
    t.c.stake(&t.b, &50);
    at(&t, 1_310);
    assert_eq!(t.c.earned(&t.b), 100);
}

#[test]
fn unstaking_returns_tokens_and_keeps_rewards() {
    let t = funded();
    t.c.stake(&t.a, &100);
    assert_eq!(t.stake.balance(&t.a), 900);
    assert_eq!(t.stake.balance(&t.c.address), 100);
    at(&t, 1_100);
    t.c.unstake(&t.a, &50);
    assert_eq!(t.stake.balance(&t.a), 950);
    assert_eq!(t.c.staked(&t.a), 50);
    assert_eq!(t.c.earned(&t.a), 1_000);
    at(&t, 1_200);
    assert_eq!(t.c.earned(&t.a), 2_000);
    assert_eq!(t.c.try_unstake(&t.a, &51), Err(Ok(Error::InsufficientStake)));
    t.c.unstake(&t.a, &50);
    assert_eq!(t.c.staked(&t.a), 0);
    assert_eq!(t.c.claim(&t.a), 2_000);
}

#[test]
fn rejects_amounts_that_are_not_positive() {
    let t = funded();
    assert_eq!(t.c.try_stake(&t.a, &0), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_stake(&t.a, &-5), Err(Ok(Error::InvalidAmount)));
    t.c.stake(&t.a, &10);
    assert_eq!(t.c.try_unstake(&t.a, &0), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_fund(&0), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_set_rate(&-1), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.staked(&t.b), 0);
    assert_eq!(t.c.earned(&t.b), 0);
    assert_eq!(t.c.try_claim(&t.b), Err(Ok(Error::NothingToClaim)));
}

#[test]
fn a_new_rate_applies_from_the_change() {
    let t = funded();
    t.c.stake(&t.a, &100);
    at(&t, 1_100);
    t.c.set_rate(&20);
    at(&t, 1_200);
    assert_eq!(t.c.earned(&t.a), 3_000);
    t.c.set_rate(&0);
    at(&t, 1_300);
    assert_eq!(t.c.earned(&t.a), 3_000);
}

#[test]
fn claims_are_limited_to_funded_rewards() {
    let t = setup();
    t.c.stake(&t.a, &100);
    at(&t, 1_100);
    t.c.fund(&999);
    assert_eq!(t.reward.balance(&t.admin), 1_000_000 - 999);
    assert_eq!(t.reward.balance(&t.c.address), 999);
    assert_eq!(t.c.try_claim(&t.a), Err(Ok(Error::InsufficientRewards)));
    assert_eq!(t.c.earned(&t.a), 1_000);
    assert_eq!(t.reward.balance(&t.a), 0);
    t.c.fund(&1);
    assert_eq!(t.c.claim(&t.a), 1_000);
    assert_eq!(t.reward.balance(&t.c.address), 0);
}

#[test]
fn requires_authorisation() {
    let t = funded();
    t.c.stake(&t.a, &100);
    at(&t, 1_100);
    t.env.set_auths(&[]);
    assert!(t.c.try_fund(&10).is_err());
    assert!(t.c.try_set_rate(&5).is_err());
    assert!(t.c.try_stake(&t.b, &10).is_err());
    assert!(t.c.try_unstake(&t.a, &10).is_err());
    assert!(t.c.try_claim(&t.a).is_err());
    assert_eq!(t.c.staked(&t.a), 100);
}
