use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    a: TokenClient<'static>,
    b: TokenClient<'static>,
    provider: Address,
    user: Address,
}

fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    let (provider, user) = (Address::generate(&env), Address::generate(&env));
    let token = || {
        let id = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
        for who in [&provider, &user] {
            StellarAssetClient::new(&env, &id).mint(who, &1_000_000);
        }
        TokenClient::new(&env, &id)
    };
    let (a, b) = (token(), token());
    let id = env.register(Task, (provider.clone(), a.address.clone(), b.address.clone()));
    T { c: TaskClient::new(&env, &id), a, b, env, provider, user }
}

fn pool(amount_a: i128, amount_b: i128) -> T {
    let t = setup();
    t.c.add_liquidity(&amount_a, &amount_b);
    t
}

/// The contract holds exactly its reserves, and these are the expected ones.
fn assert_reserves(t: &T, a: i128, b: i128) {
    assert_eq!(t.c.reserves(), (a, b));
    assert_eq!((t.a.balance(&t.c.address), t.b.balance(&t.c.address)), (a, b));
}

#[test]
fn liquidity_comes_from_the_provider_and_adds_up() {
    let t = setup();
    assert_eq!(t.c.reserves(), (0, 0));
    t.c.add_liquidity(&1_000, &2_000);
    t.c.add_liquidity(&5, &1);
    assert_reserves(&t, 1_005, 2_001);
    assert_eq!(t.a.balance(&t.provider), 1_000_000 - 1_005);
    assert_eq!(t.b.balance(&t.provider), 1_000_000 - 2_001);
}

#[test]
fn liquidity_rejects_bad_amounts() {
    let t = setup();
    for (a, b) in [(0, 10), (10, 0), (-1, 10), (10, -1)] {
        assert_eq!(t.c.try_add_liquidity(&a, &b), Err(Ok(Error::InvalidAmount)));
    }
    assert_reserves(&t, 0, 0);
}

#[test]
fn swaps_a_for_b() {
    let t = pool(1_000, 1_000);
    assert_eq!(t.c.swap(&t.user, &t.a.address, &100, &1), 90);
    assert_reserves(&t, 1_100, 910);
    assert_eq!(t.a.balance(&t.user), 1_000_000 - 100);
    assert_eq!(t.b.balance(&t.user), 1_000_000 + 90);
}

#[test]
fn swaps_b_for_a_with_the_right_reserves() {
    // 1000 * 997 * 10000 / (50000 * 1000 + 1000 * 997) = 195.5
    let t = pool(10_000, 50_000);
    assert_eq!(t.c.swap(&t.user, &t.b.address, &1_000, &1), 195);
    assert_reserves(&t, 9_805, 51_000);
    assert_eq!(t.a.balance(&t.user), 1_000_000 + 195);
    assert_eq!(t.b.balance(&t.user), 1_000_000 - 1_000);
}

#[test]
fn minimum_output_boundary() {
    let t = pool(1_000, 1_000);
    assert_eq!(t.c.try_swap(&t.user, &t.a.address, &100, &91), Err(Ok(Error::InsufficientOutput)));
    assert_reserves(&t, 1_000, 1_000);
    assert_eq!(t.a.balance(&t.user), 1_000_000);
    assert_eq!(t.c.swap(&t.user, &t.a.address, &100, &90), 90);
}

#[test]
fn a_swap_too_small_to_pay_anything_fails() {
    let t = pool(1_000, 1_000);
    assert_eq!(t.c.try_swap(&t.user, &t.a.address, &1, &1), Err(Ok(Error::InsufficientOutput)));
    assert_reserves(&t, 1_000, 1_000);
}

#[test]
fn many_small_swaps_never_shrink_the_product() {
    let t = pool(1_000, 3_000);
    let mut product = 3_000_000;
    for n in 0..60 {
        let token = if n % 3 == 0 { &t.b.address } else { &t.a.address };
        let _ = t.c.try_swap(&t.user, token, &(1 + n % 7), &1);
        let (a, b) = t.c.reserves();
        assert!(a * b >= product, "swap {n} took {product} to {}", a * b);
        product = a * b;
        assert_reserves(&t, a, b);
    }
}

#[test]
fn rejects_bad_swaps_in_order() {
    let t = setup();
    let other = Address::generate(&t.env);
    for (amount_in, min_out) in [(0, 1), (-5, 1), (5, 0), (5, -1)] {
        assert_eq!(t.c.try_swap(&t.user, &other, &amount_in, &min_out), Err(Ok(Error::InvalidAmount)));
    }
    assert_eq!(t.c.try_swap(&t.user, &other, &5, &1), Err(Ok(Error::UnknownToken)));
    assert_eq!(t.c.try_swap(&t.user, &t.a.address, &5, &1), Err(Ok(Error::NoLiquidity)));
}

#[test]
fn tokens_sent_to_the_contract_do_not_count() {
    let t = pool(1_000, 1_000);
    t.b.transfer(&t.user, &t.c.address, &500);
    assert_eq!(t.c.reserves(), (1_000, 1_000));
    assert_eq!(t.c.swap(&t.user, &t.a.address, &100, &1), 90);
}

#[test]
fn requires_authorisation() {
    let t = pool(1_000, 1_000);
    t.env.set_auths(&[]);
    assert!(t.c.try_add_liquidity(&10, &10).is_err());
    assert!(t.c.try_swap(&t.user, &t.a.address, &100, &1).is_err());
}

#[test]
fn asks_the_right_account() {
    let t = setup();
    let signers = || t.env.auths().into_iter().map(|(who, _)| who).collect::<std::vec::Vec<_>>();
    t.c.add_liquidity(&1_000, &1_000);
    assert_eq!(signers(), [t.provider.clone()]);
    t.c.swap(&t.user, &t.a.address, &100, &1);
    assert_eq!(signers(), [t.user.clone()]);
}
