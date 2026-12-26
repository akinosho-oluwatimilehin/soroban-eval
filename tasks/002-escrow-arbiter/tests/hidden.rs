use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    token: TokenClient<'static>,
    buyer: Address,
    seller: Address,
    arbiter: Address,
}

fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let (buyer, seller, arbiter) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    StellarAssetClient::new(&env, &token).mint(&buyer, &500);
    let id = env.register(Task, (buyer.clone(), seller.clone(), arbiter.clone(), token.clone()));
    T { c: TaskClient::new(&env, &id), token: TokenClient::new(&env, &token), env, buyer, seller, arbiter }
}

#[test]
fn buyer_or_arbiter_can_release() {
    for by_arbiter in [false, true] {
        let t = setup();
        t.c.fund(&200);
        let caller = if by_arbiter { &t.arbiter } else { &t.buyer };
        t.c.release(caller);
        assert_eq!(t.env.auths()[0].0, *caller);
        assert_eq!(t.token.balance(&t.seller), 200);
    }
}

#[test]
fn seller_or_arbiter_can_refund() {
    for by_arbiter in [false, true] {
        let t = setup();
        t.c.fund(&200);
        t.c.refund(if by_arbiter { &t.arbiter } else { &t.seller });
        assert_eq!(t.token.balance(&t.buyer), 500);
    }
}

#[test]
fn wrong_party_is_refused() {
    let t = setup();
    t.c.fund(&200);
    let stranger = Address::generate(&t.env);
    assert_eq!(t.c.try_release(&t.seller), Err(Ok(Error::NotAllowed)));
    assert_eq!(t.c.try_refund(&t.buyer), Err(Ok(Error::NotAllowed)));
    assert_eq!(t.c.try_release(&stranger), Err(Ok(Error::NotAllowed)));
    assert_eq!(t.c.try_refund(&stranger), Err(Ok(Error::NotAllowed)));
}

#[test]
fn funding_rules() {
    let t = setup();
    assert_eq!(t.c.try_release(&t.buyer), Err(Ok(Error::NotFunded)));
    assert_eq!(t.c.try_fund(&0), Err(Ok(Error::InvalidAmount)));
    t.c.fund(&100);
    assert_eq!(t.c.try_fund(&100), Err(Ok(Error::AlreadyFunded)));
    t.c.release(&t.buyer);
    assert_eq!(t.c.try_refund(&t.seller), Err(Ok(Error::NotFunded)));
    assert_eq!(t.c.try_fund(&100), Err(Ok(Error::AlreadyFunded)));
}

#[test]
fn requires_authorisation() {
    let t = setup();
    t.env.set_auths(&[]);
    assert!(t.c.try_fund(&100).is_err());
    t.env.mock_all_auths();
    t.c.fund(&100);
    t.env.set_auths(&[]);
    assert!(t.c.try_release(&t.buyer).is_err());
    assert!(t.c.try_refund(&t.seller).is_err());
}
