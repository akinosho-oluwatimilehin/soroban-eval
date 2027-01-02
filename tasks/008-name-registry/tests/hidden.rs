use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger, MockAuth, MockAuthInvoke},
    Address, Env, IntoVal, Symbol, Val, Vec,
};

const NAME: Symbol = symbol_short!("alice");

struct T {
    env: Env,
    c: TaskClient<'static>,
    a: Address,
    b: Address,
}

/// Registrations last 100 seconds and the time is 1000.
fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let id = env.register(Task, (100u64,));
    let (a, b) = (Address::generate(&env), Address::generate(&env));
    T { c: TaskClient::new(&env, &id), env, a, b }
}

/// `a` holds the name until 1100.
fn registered() -> T {
    let t = setup();
    t.c.register(&t.a, &NAME);
    t
}

fn at(t: &T, time: u64) {
    t.env.ledger().set_timestamp(time);
}

/// From now on, only `who` has signed, and only for this one call.
fn signed_by(t: &T, who: &Address, fn_name: &str, args: Vec<Val>) {
    t.env.mock_auths(&[MockAuth {
        address: who,
        invoke: &MockAuthInvoke { contract: &t.c.address, fn_name, args, sub_invokes: &[] },
    }]);
}

#[test]
fn a_name_has_an_owner_until_the_expiry_second() {
    let t = setup();
    assert_eq!(t.c.owner_of(&NAME), None);
    t.c.register(&t.a, &NAME);
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
    at(&t, 1_099);
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
    at(&t, 1_100);
    assert_eq!(t.c.owner_of(&NAME), None);
}

#[test]
fn a_live_name_cannot_be_taken() {
    let t = registered();
    assert_eq!(t.c.try_register(&t.b, &NAME), Err(Ok(Error::NameTaken)));
    assert_eq!(t.c.try_register(&t.a, &NAME), Err(Ok(Error::NameTaken)));
    at(&t, 1_099);
    assert_eq!(t.c.try_register(&t.b, &NAME), Err(Ok(Error::NameTaken)));
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
}

#[test]
fn an_expired_name_can_be_claimed_for_a_full_period() {
    let t = registered();
    at(&t, 1_100);
    t.c.register(&t.b, &NAME);
    assert_eq!(t.c.try_register(&t.a, &NAME), Err(Ok(Error::NameTaken)));
    at(&t, 1_199);
    assert_eq!(t.c.owner_of(&NAME), Some(t.b.clone()));
    at(&t, 1_200);
    assert_eq!(t.c.owner_of(&NAME), None);
}

#[test]
fn the_previous_owner_can_register_again() {
    let t = registered();
    at(&t, 1_500);
    t.c.register(&t.a, &NAME);
    at(&t, 1_599);
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
    at(&t, 1_600);
    assert_eq!(t.c.owner_of(&NAME), None);
}

#[test]
fn renewing_adds_to_the_current_expiry() {
    let t = registered();
    at(&t, 1_050);
    t.c.renew(&NAME);
    at(&t, 1_199);
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
    assert_eq!(t.c.try_register(&t.b, &NAME), Err(Ok(Error::NameTaken)));
    // 1199 is the last live second. Two renewals move the expiry from 1200 to 1400.
    t.c.renew(&NAME);
    t.c.renew(&NAME);
    at(&t, 1_399);
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
    at(&t, 1_400);
    assert_eq!(t.c.owner_of(&NAME), None);
}

#[test]
fn only_a_live_name_can_be_renewed() {
    let t = setup();
    assert_eq!(t.c.try_renew(&NAME), Err(Ok(Error::NotRegistered)));
    t.c.register(&t.a, &NAME);
    at(&t, 1_100);
    assert_eq!(t.c.try_renew(&NAME), Err(Ok(Error::NotRegistered)));
    assert_eq!(t.c.owner_of(&NAME), None);
}

#[test]
fn names_are_independent() {
    let t = registered();
    let other = symbol_short!("bob");
    at(&t, 1_050);
    t.c.register(&t.a, &other);
    t.c.renew(&other);
    at(&t, 1_100);
    assert_eq!(t.c.owner_of(&NAME), None);
    assert_eq!(t.c.owner_of(&other), Some(t.a.clone()));
}

#[test]
fn only_the_owner_can_authorise_registering() {
    let t = setup();
    t.env.set_auths(&[]);
    assert!(t.c.try_register(&t.a, &NAME).is_err());
    let args = (t.a.clone(), NAME).into_val(&t.env);
    signed_by(&t, &t.b, "register", args);
    assert!(t.c.try_register(&t.a, &NAME).is_err());
    assert_eq!(t.c.owner_of(&NAME), None);
    let args = (t.a.clone(), NAME).into_val(&t.env);
    signed_by(&t, &t.a, "register", args);
    t.c.register(&t.a, &NAME);
    assert_eq!(t.c.owner_of(&NAME), Some(t.a.clone()));
}

#[test]
fn only_the_current_owner_can_authorise_renewing() {
    let t = registered();
    t.env.set_auths(&[]);
    assert!(t.c.try_renew(&NAME).is_err());
    signed_by(&t, &t.b, "renew", (NAME,).into_val(&t.env));
    assert!(t.c.try_renew(&NAME).is_err());

    // `b` claims the expired name, so `a` is no longer the owner.
    at(&t, 1_100);
    t.env.mock_all_auths();
    t.c.register(&t.b, &NAME);
    signed_by(&t, &t.a, "renew", (NAME,).into_val(&t.env));
    assert!(t.c.try_renew(&NAME).is_err());
    signed_by(&t, &t.b, "renew", (NAME,).into_val(&t.env));
    t.c.renew(&NAME);
    at(&t, 1_299);
    assert_eq!(t.c.owner_of(&NAME), Some(t.b.clone()));
}
