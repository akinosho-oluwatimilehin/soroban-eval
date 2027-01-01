use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    vec, Address, Env,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    token: TokenClient<'static>,
    client: Address,
    worker: Address,
}

fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (client, worker, arbiter) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    StellarAssetClient::new(&env, &token).mint(&client, &1_000);
    let id = env.register(Task, (client.clone(), worker.clone(), arbiter, token.clone()));
    T { c: TaskClient::new(&env, &id), token: TokenClient::new(&env, &token), env, client, worker }
}

/// Two milestones, deadline 5000, review period 100.
fn created() -> T {
    let t = setup();
    t.c.create(&vec![&t.env, 100, 200], &5_000, &100);
    t
}

fn at(t: &T, time: u64) {
    t.env.ledger().set_timestamp(time);
}

#[test]
fn create_takes_the_total_once() {
    let t = created();
    assert_eq!(t.token.balance(&t.client), 700);
    assert_eq!(t.token.balance(&t.c.address), 300);
    assert_eq!(t.c.try_create(&vec![&t.env, 1], &5_000, &100), Err(Ok(Error::AlreadyCreated)));
}

#[test]
fn create_rejects_bad_input() {
    let t = setup();
    assert_eq!(t.c.try_create(&vec![&t.env], &5_000, &100), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_create(&vec![&t.env, 10, 0], &5_000, &100), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_create(&vec![&t.env, 10], &1_000, &100), Err(Ok(Error::InvalidTime)));
    assert_eq!(t.c.try_create(&vec![&t.env, 10], &5_000, &0), Err(Ok(Error::InvalidTime)));
}

#[test]
fn approve_pays_once() {
    let t = created();
    assert_eq!(t.c.try_approve(&0), Err(Ok(Error::WrongState)));
    t.c.submit(&0);
    t.c.approve(&0);
    assert_eq!(t.token.balance(&t.worker), 100);
    assert_eq!(t.c.try_approve(&0), Err(Ok(Error::WrongState)));
    assert_eq!(t.c.try_submit(&0), Err(Ok(Error::WrongState)));
    assert_eq!(t.c.try_submit(&2), Err(Ok(Error::NotFound)));
}

#[test]
fn review_period_boundary() {
    let t = created();
    t.c.submit(&0);
    at(&t, 1_099);
    assert_eq!(t.c.try_claim(&0), Err(Ok(Error::TooEarly)));
    at(&t, 1_100);
    assert_eq!(t.c.try_dispute(&0), Err(Ok(Error::TooLate)));
    t.c.claim(&0);
    assert_eq!(t.token.balance(&t.worker), 100);
}

#[test]
fn dispute_and_split() {
    let t = created();
    t.c.submit(&1);
    at(&t, 1_099);
    t.c.dispute(&1);
    at(&t, 2_000);
    assert_eq!(t.c.try_claim(&1), Err(Ok(Error::WrongState)));
    assert_eq!(t.c.try_resolve(&1, &201), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_resolve(&1, &-1), Err(Ok(Error::InvalidAmount)));
    t.c.resolve(&1, &50);
    assert_eq!(t.token.balance(&t.worker), 50);
    assert_eq!(t.token.balance(&t.client), 850);
}

#[test]
fn resolve_can_give_all_to_either_side() {
    let t = created();
    t.c.submit(&0);
    t.c.submit(&1);
    t.c.dispute(&0);
    t.c.dispute(&1);
    t.c.resolve(&0, &0);
    t.c.resolve(&1, &200);
    assert_eq!(t.token.balance(&t.worker), 200);
    assert_eq!(t.token.balance(&t.client), 800);
}

#[test]
fn deadline_boundary() {
    let t = created();
    at(&t, 4_999);
    assert_eq!(t.c.try_reclaim(&0), Err(Ok(Error::TooEarly)));
    t.c.submit(&0);
    at(&t, 5_000);
    assert_eq!(t.c.try_submit(&1), Err(Ok(Error::TooLate)));
    assert_eq!(t.c.try_reclaim(&0), Err(Ok(Error::WrongState)));
    t.c.reclaim(&1);
    assert_eq!(t.token.balance(&t.client), 900);
}

#[test]
fn create_rejects_overflowing_total() {
    let t = setup();
    assert_eq!(
        t.c.try_create(&vec![&t.env, i128::MAX, 1], &5_000, &100),
        Err(Ok(Error::InvalidAmount))
    );
    assert_eq!(
        t.c.try_create(&vec![&t.env, i128::MAX / 2 + 1, i128::MAX / 2 + 1], &5_000, &100),
        Err(Ok(Error::InvalidAmount))
    );
}

#[test]
fn requires_authorisation() {
    let t = setup();
    t.env.set_auths(&[]);
    assert!(t.c.try_create(&vec![&t.env, 10], &5_000, &100).is_err());
    t.env.mock_all_auths();
    t.c.create(&vec![&t.env, 10, 10, 10], &5_000, &100);
    t.c.submit(&0);
    t.c.submit(&1);
    t.c.dispute(&1);
    t.env.set_auths(&[]);
    assert!(t.c.try_submit(&2).is_err());
    assert!(t.c.try_approve(&0).is_err());
    assert!(t.c.try_dispute(&0).is_err());
    assert!(t.c.try_resolve(&1, &5).is_err());
    at(&t, 6_000);
    assert!(t.c.try_claim(&0).is_err());
    assert!(t.c.try_reclaim(&2).is_err());
}
