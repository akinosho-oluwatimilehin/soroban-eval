use solution::{Crowdfund, CrowdfundClient, Error};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

struct T {
    env: Env,
    c: CrowdfundClient<'static>,
    token: TokenClient<'static>,
    owner: Address,
    alice: Address,
    bob: Address,
}

fn setup(goal: i128, deadline: u64) -> T {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let owner = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let asset = StellarAssetClient::new(&env, &token);
    asset.mint(&alice, &1_000);
    asset.mint(&bob, &1_000);
    let id = env.register(Crowdfund, (owner.clone(), token.clone(), goal, deadline));
    T {
        c: CrowdfundClient::new(&env, &id),
        token: TokenClient::new(&env, &token),
        env,
        owner,
        alice,
        bob,
    }
}

#[test]
fn pledge_before_deadline_and_reject_at_or_after() {
    let t = setup(500, 2_000);
    assert_eq!(t.c.try_pledge(&t.alice, &0), Err(Ok(Error::InvalidAmount)));
    assert_eq!(t.c.try_pledge(&t.alice, &-10), Err(Ok(Error::InvalidAmount)));

    t.env.ledger().set_timestamp(1_999);
    t.c.pledge(&t.alice, &200);
    assert_eq!(t.token.balance(&t.alice), 800);
    assert_eq!(t.token.balance(&t.c.address), 200);

    t.env.ledger().set_timestamp(2_000);
    assert_eq!(t.c.try_pledge(&t.bob, &100), Err(Ok(Error::DeadlinePassed)));
    t.env.ledger().set_timestamp(2_500);
    assert_eq!(t.c.try_pledge(&t.bob, &100), Err(Ok(Error::DeadlinePassed)));
}

#[test]
fn owner_claims_once_when_goal_exceeded() {
    let t = setup(500, 2_000);
    t.c.pledge(&t.alice, &300);
    t.c.pledge(&t.bob, &350);

    t.env.ledger().set_timestamp(1_999);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::BeforeDeadline)));
    assert_eq!(t.c.try_refund(&t.alice), Err(Ok(Error::BeforeDeadline)));

    t.env.ledger().set_timestamp(2_000);
    assert_eq!(t.c.try_refund(&t.alice), Err(Ok(Error::GoalMet)));

    t.c.claim();
    assert_eq!(t.token.balance(&t.owner), 650);
    assert_eq!(t.token.balance(&t.c.address), 0);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::AlreadyClaimed)));
}

#[test]
fn exactly_on_goal_allows_claim_and_blocks_refund() {
    let t = setup(500, 2_000);
    t.c.pledge(&t.alice, &200);
    t.c.pledge(&t.bob, &300);

    t.env.ledger().set_timestamp(2_000);
    assert_eq!(t.c.try_refund(&t.alice), Err(Ok(Error::GoalMet)));
    t.c.claim();
    assert_eq!(t.token.balance(&t.owner), 500);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::AlreadyClaimed)));
}

#[test]
fn backers_refund_once_when_goal_missed() {
    let t = setup(500, 2_000);
    t.c.pledge(&t.alice, &100);
    t.c.pledge(&t.alice, &150);
    t.c.pledge(&t.bob, &249);

    t.env.ledger().set_timestamp(1_999);
    assert_eq!(t.c.try_refund(&t.alice), Err(Ok(Error::BeforeDeadline)));

    t.env.ledger().set_timestamp(2_000);
    assert_eq!(t.c.try_claim(), Err(Ok(Error::GoalNotMet)));

    t.c.refund(&t.alice);
    assert_eq!(t.token.balance(&t.alice), 1_000);
    assert_eq!(t.c.try_refund(&t.alice), Err(Ok(Error::NothingToRefund)));

    t.c.refund(&t.bob);
    assert_eq!(t.token.balance(&t.bob), 1_000);
    assert_eq!(t.token.balance(&t.c.address), 0);

    let stranger = Address::generate(&t.env);
    assert_eq!(t.c.try_refund(&stranger), Err(Ok(Error::NothingToRefund)));
}

#[test]
fn requires_authorisation() {
    let t = setup(500, 2_000);
    t.env.set_auths(&[]);
    assert!(t.c.try_pledge(&t.alice, &500).is_err());

    t.env.mock_all_auths();
    t.c.pledge(&t.alice, &500);
    t.env.ledger().set_timestamp(2_000);
    t.env.set_auths(&[]);
    assert!(t.c.try_claim().is_err());

    let t2 = setup(500, 2_000);
    t2.c.pledge(&t2.alice, &100);
    t2.env.ledger().set_timestamp(2_000);
    t2.env.set_auths(&[]);
    assert!(t2.c.try_refund(&t2.alice).is_err());
}
