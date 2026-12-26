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
    owner: Address,
    spender: Address,
    to: Address,
}

fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (owner, spender, to) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    StellarAssetClient::new(&env, &token).mint(&owner, &500);
    let id = env.register(Task, (token.clone(),));
    let token = TokenClient::new(&env, &token);
    token.approve(&owner, &id, &500, &(env.ledger().sequence() + 100));
    T { c: TaskClient::new(&env, &id), token, env, owner, spender, to }
}

#[test]
fn spending_reduces_the_limit() {
    let t = setup();
    t.c.approve(&t.owner, &t.spender, &100, &2_000);
    t.c.spend(&t.owner, &t.spender, &t.to, &60);
    assert_eq!(t.env.auths()[0].0, t.spender);
    assert_eq!(t.c.remaining(&t.owner, &t.spender), 40);
    assert_eq!(t.c.try_spend(&t.owner, &t.spender, &t.to, &41), Err(Ok(Error::LimitExceeded)));
    t.c.spend(&t.owner, &t.spender, &t.to, &40);
    assert_eq!(t.token.balance(&t.to), 100);
}

#[test]
fn expires_at_the_deadline() {
    let t = setup();
    t.c.approve(&t.owner, &t.spender, &100, &2_000);
    t.env.ledger().set_timestamp(2_000);
    assert_eq!(t.c.try_spend(&t.owner, &t.spender, &t.to, &1), Err(Ok(Error::Expired)));
    assert_eq!(t.c.remaining(&t.owner, &t.spender), 0);
}

#[test]
fn rejects_bad_input() {
    let t = setup();
    assert_eq!(t.c.try_approve(&t.owner, &t.spender, &0, &2_000), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_approve(&t.owner, &t.spender, &10, &1_000), Err(Ok(Error::Expired)));
    assert_eq!(t.c.try_spend(&t.owner, &t.spender, &t.to, &1), Err(Ok(Error::NoAllowance)));
    assert_eq!(t.c.try_spend(&t.owner, &t.spender, &t.to, &-1), Err(Ok(Error::InvalidAmount)));
}

#[test]
fn revoke_and_replace() {
    let t = setup();
    t.c.approve(&t.owner, &t.spender, &100, &2_000);
    t.c.approve(&t.owner, &t.spender, &30, &2_000);
    assert_eq!(t.c.remaining(&t.owner, &t.spender), 30);
    t.c.revoke(&t.owner, &t.spender);
    assert_eq!(t.c.try_spend(&t.owner, &t.spender, &t.to, &1), Err(Ok(Error::NoAllowance)));
}

#[test]
fn requires_authorisation() {
    let t = setup();
    t.env.set_auths(&[]);
    assert!(t.c.try_approve(&t.owner, &t.spender, &100, &2_000).is_err());
    t.env.mock_all_auths();
    t.c.approve(&t.owner, &t.spender, &100, &2_000);
    t.env.set_auths(&[]);
    assert!(t.c.try_spend(&t.owner, &t.spender, &t.to, &1).is_err());
    assert!(t.c.try_revoke(&t.owner, &t.spender).is_err());
}
