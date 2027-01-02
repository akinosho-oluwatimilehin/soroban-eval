use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    token: TokenClient<'static>,
    admin: Address,
    who: Address,
}

fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(500);
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (admin, who) = (Address::generate(&env), Address::generate(&env));
    StellarAssetClient::new(&env, &token).mint(&admin, &1_000);
    let id = env.register(Task, (admin.clone(), token.clone()));
    T { c: TaskClient::new(&env, &id), token: TokenClient::new(&env, &token), env, admin, who }
}

/// 1000 tokens, start 1000, cliff 1250, end 2000.
fn created() -> T {
    let t = setup();
    t.c.create(&t.who, &1_000, &1_000, &1_250, &2_000);
    t
}

fn at(t: &T, time: u64) {
    t.env.ledger().set_timestamp(time);
}

#[test]
fn create_takes_the_tokens_once() {
    let t = created();
    assert_eq!(t.token.balance(&t.admin), 0);
    assert_eq!(t.token.balance(&t.c.address), 1_000);
    assert_eq!(t.c.try_create(&t.who, &1, &1_000, &1_250, &2_000), Err(Ok(Error::AlreadyCreated)));
}

#[test]
fn create_rejects_bad_input() {
    let t = setup();
    assert_eq!(t.c.try_create(&t.who, &0, &1_000, &1_250, &2_000), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_create(&t.who, &10, &1_300, &1_250, &2_000), Err(Ok(Error::InvalidTime)));
    assert_eq!(t.c.try_create(&t.who, &10, &1_000, &2_001, &2_000), Err(Ok(Error::InvalidTime)));
    assert_eq!(t.c.try_create(&t.who, &10, &1_000, &1_000, &1_000), Err(Ok(Error::InvalidTime)));
}

#[test]
fn past_times_and_edge_cliffs_are_allowed() {
    let t = setup();
    at(&t, 5_000);
    t.c.create(&t.who, &1_000, &1_000, &2_000, &2_000);
    assert_eq!(t.c.vested(), 1_000);
}

#[test]
fn nothing_without_a_schedule() {
    let t = setup();
    assert_eq!(t.c.vested(), 0);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::NoSchedule)));
    assert_eq!(t.c.try_revoke(), Err(Ok(Error::NoSchedule)));
}

#[test]
fn releases_from_the_cliff_and_rounds_down() {
    let t = created();
    at(&t, 1_249);
    assert_eq!(t.c.vested(), 0);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::NothingToClaim)));
    at(&t, 1_250);
    assert_eq!(t.c.vested(), 250);
    at(&t, 2_000);
    assert_eq!(t.c.vested(), 1_000);

    let t = setup();
    t.c.create(&t.who, &100, &1_000, &1_000, &1_003);
    at(&t, 1_002);
    assert_eq!(t.c.vested(), 66);
}

#[test]
fn claims_only_what_is_new() {
    let t = created();
    at(&t, 1_500);
    assert_eq!(t.c.claim(), 500);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::NothingToClaim)));
    assert_eq!(t.c.vested(), 500);
    at(&t, 3_000);
    assert_eq!(t.c.claim(), 500);
    assert_eq!(t.token.balance(&t.who), 1_000);
}

#[test]
fn revoke_freezes_the_vested_amount() {
    let t = created();
    at(&t, 1_500);
    assert_eq!(t.c.claim(), 500);
    at(&t, 1_600);
    t.c.revoke();
    assert_eq!(t.token.balance(&t.admin), 400);
    at(&t, 3_000);
    assert_eq!(t.c.vested(), 600);
    assert_eq!(t.c.claim(), 100);
    assert_eq!(t.token.balance(&t.who), 600);
    assert_eq!(t.c.try_revoke(), Err(Ok(Error::AlreadyRevoked)));
}

#[test]
fn revoke_before_the_cliff_and_after_the_end() {
    let t = created();
    t.c.revoke();
    assert_eq!(t.token.balance(&t.admin), 1_000);
    at(&t, 3_000);
    assert_eq!(t.c.vested(), 0);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::NothingToClaim)));

    let t = created();
    at(&t, 2_000);
    t.c.revoke();
    assert_eq!(t.token.balance(&t.admin), 0);
    assert_eq!(t.c.claim(), 1_000);
}

#[test]
fn large_amounts_do_not_overflow() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(500);
    let token_id = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (admin, who) = (Address::generate(&env), Address::generate(&env));
    let total: i128 = 1_000_000_000_000_000_000_000_000_000_000_000_007;
    StellarAssetClient::new(&env, &token_id).mint(&admin, &total);
    let id = env.register(Task, (admin.clone(), token_id.clone()));
    let c = TaskClient::new(&env, &id);
    let token = TokenClient::new(&env, &token_id);

    c.create(&who, &total, &1_000, &1_000, &2_000);
    env.ledger().set_timestamp(1_500);
    let half: i128 = 500_000_000_000_000_000_000_000_000_000_000_003;
    assert_eq!(c.vested(), half);
    assert_eq!(c.claim(), half);
    env.ledger().set_timestamp(2_000);
    assert_eq!(c.claim(), total - half);
    assert_eq!(token.balance(&who), total);
}

#[test]
fn requires_authorisation() {
    let t = setup();
    t.env.set_auths(&[]);
    assert!(t.c.try_create(&t.who, &10, &1_000, &1_250, &2_000).is_err());
    t.env.mock_all_auths();
    t.c.create(&t.who, &1_000, &1_000, &1_250, &2_000);
    at(&t, 1_500);
    t.env.set_auths(&[]);
    assert!(t.c.try_claim().is_err());
    assert!(t.c.try_revoke().is_err());
}
