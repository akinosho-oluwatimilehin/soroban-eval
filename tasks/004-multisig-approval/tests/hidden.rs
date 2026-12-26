use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    vec, Address, Env,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    token: TokenClient<'static>,
    a: Address,
    b: Address,
    to: Address,
}

fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (a, b, d, to) = (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    let id = env.register(Task, (vec![&env, a.clone(), b.clone(), d], 2u32, token.clone()));
    StellarAssetClient::new(&env, &token).mint(&id, &500);
    T { c: TaskClient::new(&env, &id), token: TokenClient::new(&env, &token), env, a, b, to }
}

#[test]
fn executes_at_threshold() {
    let t = setup();
    let id = t.c.propose(&t.a, &t.to, &100);
    assert_eq!(id, 0);
    t.c.approve(&t.a, &id);
    assert_eq!(t.c.try_execute(&id), Err(Ok(Error::NotEnoughApprovals)));
    t.c.approve(&t.b, &id);
    t.c.execute(&id);
    assert_eq!(t.token.balance(&t.to), 100);
    assert_eq!(t.c.propose(&t.a, &t.to, &1), 1);
}

#[test]
fn one_approval_per_signer() {
    let t = setup();
    let id = t.c.propose(&t.a, &t.to, &100);
    t.c.approve(&t.a, &id);
    assert_eq!(t.c.try_approve(&t.a, &id), Err(Ok(Error::AlreadyApproved)));
    assert_eq!(t.c.try_execute(&id), Err(Ok(Error::NotEnoughApprovals)));
}

#[test]
fn cannot_execute_twice() {
    let t = setup();
    let id = t.c.propose(&t.a, &t.to, &100);
    t.c.approve(&t.a, &id);
    t.c.approve(&t.b, &id);
    t.c.execute(&id);
    assert_eq!(t.c.try_execute(&id), Err(Ok(Error::AlreadyExecuted)));
    assert_eq!(t.c.try_approve(&t.b, &id), Err(Ok(Error::AlreadyExecuted)));
}

#[test]
fn rejects_outsiders_and_bad_input() {
    let t = setup();
    let stranger = Address::generate(&t.env);
    assert_eq!(t.c.try_propose(&stranger, &t.to, &1), Err(Ok(Error::NotSigner)));
    assert_eq!(t.c.try_propose(&t.a, &t.to, &0), Err(Ok(Error::InvalidAmount)));
    let id = t.c.propose(&t.a, &t.to, &1);
    assert_eq!(t.c.try_approve(&stranger, &id), Err(Ok(Error::NotSigner)));
    assert_eq!(t.c.try_approve(&t.a, &9), Err(Ok(Error::NotFound)));
    assert_eq!(t.c.try_execute(&9), Err(Ok(Error::NotFound)));
}

#[test]
fn requires_authorisation() {
    let t = setup();
    let id = t.c.propose(&t.a, &t.to, &1);
    t.env.set_auths(&[]);
    assert!(t.c.try_propose(&t.a, &t.to, &1).is_err());
    assert!(t.c.try_approve(&t.a, &id).is_err());
}
