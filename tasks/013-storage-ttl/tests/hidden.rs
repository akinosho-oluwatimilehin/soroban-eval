use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Ledger},
    xdr::{ContractDataDurability, LedgerKey, ScAddress, ScVal},
    Address, Env, Symbol,
};

struct T {
    env: Env,
    c: TaskClient<'static>,
    owner: Address,
}

const K: Symbol = symbol_short!("note");

/// The contract is registered at ledger 0. From ledger 100 on, a new persistent entry lives for
/// the network minimum of 10 ledgers unless the contract extends it.
fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(Task, ());
    env.ledger().with_mut(|l| {
        l.min_persistent_entry_ttl = 10;
        l.sequence_number = 100;
    });
    T { c: TaskClient::new(&env, &id), owner: Address::generate(&env), env }
}

fn to(t: &T, ledger: u32) {
    t.env.ledger().set_sequence_number(ledger);
}

/// The last live ledger of every persistent entry the contract stores, apart from its instance,
/// in increasing order. It does not depend on how the contract names its keys.
fn lifetimes(t: &T) -> std::vec::Vec<u32> {
    let contract: ScAddress = (&t.c.address).try_into().unwrap();
    let mut found: std::vec::Vec<u32> = t
        .env
        .to_snapshot()
        .ledger
        .ledger_entries
        .iter()
        .filter_map(|(key, (_, live_until))| match key.as_ref() {
            LedgerKey::ContractData(d)
                if d.contract == contract
                    && d.durability == ContractDataDurability::Persistent
                    && d.key != ScVal::LedgerKeyContractInstance =>
            {
                *live_until
            }
            _ => None,
        })
        .collect();
    found.sort();
    found
}

/// The last live ledger of the contract instance.
fn instance_lifetime(t: &T) -> u32 {
    let contract: ScAddress = (&t.c.address).try_into().unwrap();
    t.env
        .to_snapshot()
        .ledger
        .ledger_entries
        .iter()
        .find_map(|(key, (_, live_until))| match key.as_ref() {
            LedgerKey::ContractData(d) if d.contract == contract && d.key == ScVal::LedgerKeyContractInstance => {
                *live_until
            }
            _ => None,
        })
        .unwrap()
}

#[test]
fn stores_and_reads_values() {
    let t = setup();
    assert_eq!(t.c.get(&t.owner, &K), None);
    t.c.put(&t.owner, &K, &7);
    assert_eq!(t.c.get(&t.owner, &K), Some(7));
    t.c.put(&t.owner, &K, &8);
    assert_eq!(t.c.get(&t.owner, &K), Some(8));
}

#[test]
fn keys_and_owners_are_separate() {
    let t = setup();
    let other = Address::generate(&t.env);
    t.c.put(&t.owner, &K, &1);
    t.c.put(&t.owner, &symbol_short!("other"), &2);
    t.c.put(&other, &K, &3);
    assert_eq!(t.c.get(&t.owner, &K), Some(1));
    assert_eq!(t.c.get(&t.owner, &symbol_short!("other")), Some(2));
    assert_eq!(t.c.get(&other, &K), Some(3));
    assert_eq!(lifetimes(&t), [1_100, 1_100, 1_100]);
}

#[test]
fn a_new_entry_lives_for_the_extension() {
    let t = setup();
    t.c.put(&t.owner, &K, &7);
    assert_eq!(lifetimes(&t), [1_100]);
}

#[test]
fn reading_extends_an_entry_at_the_threshold() {
    let t = setup();
    t.c.put(&t.owner, &K, &7);
    // Exactly 100 ledgers remain.
    to(&t, 1_000);
    assert_eq!(t.c.get(&t.owner, &K), Some(7));
    assert_eq!(lifetimes(&t), [2_000]);
    to(&t, 1_950);
    t.c.get(&t.owner, &K);
    assert_eq!(lifetimes(&t), [2_950]);
}

#[test]
fn an_entry_with_more_than_the_threshold_left_is_not_extended() {
    let t = setup();
    t.c.put(&t.owner, &K, &7);
    // 101 ledgers remain.
    to(&t, 999);
    assert_eq!(t.c.get(&t.owner, &K), Some(7));
    assert_eq!(lifetimes(&t), [1_100]);
    to(&t, 500);
    t.c.put(&t.owner, &K, &8);
    assert_eq!(lifetimes(&t), [1_100]);
}

#[test]
fn writing_extends_an_entry_below_the_threshold() {
    let t = setup();
    t.c.put(&t.owner, &K, &7);
    to(&t, 1_050);
    t.c.put(&t.owner, &K, &8);
    assert_eq!(lifetimes(&t), [2_050]);
    assert_eq!(t.c.get(&t.owner, &K), Some(8));
}

#[test]
fn reading_a_missing_value_stores_nothing() {
    let t = setup();
    assert_eq!(t.c.get(&t.owner, &K), None);
    assert!(lifetimes(&t).is_empty());
}

#[test]
fn calls_extend_the_contract_instance() {
    let t = setup();
    let first = instance_lifetime(&t);
    // 99 ledgers remain for the instance.
    to(&t, first - 99);
    t.c.get(&t.owner, &K);
    assert_eq!(instance_lifetime(&t), first - 99 + 1_000);
    // 101 ledgers remain: not extended.
    to(&t, first - 99 + 899);
    t.c.put(&t.owner, &K, &1);
    assert_eq!(instance_lifetime(&t), first - 99 + 1_000);
    // 100 remain: extended.
    to(&t, first - 99 + 900);
    t.c.put(&t.owner, &K, &1);
    assert_eq!(instance_lifetime(&t), first - 99 + 1_900);
}

#[test]
fn removes_values() {
    let t = setup();
    assert_eq!(t.c.try_remove(&t.owner, &K), Err(Ok(Error::NotFound)));
    t.c.put(&t.owner, &K, &7);
    t.c.remove(&t.owner, &K);
    assert_eq!(t.c.get(&t.owner, &K), None);
    assert!(lifetimes(&t).is_empty());
    assert_eq!(t.c.try_remove(&t.owner, &K), Err(Ok(Error::NotFound)));
}

#[test]
fn requires_authorisation() {
    let t = setup();
    t.env.set_auths(&[]);
    assert!(t.c.try_put(&t.owner, &K, &7).is_err());
    t.env.mock_all_auths();
    t.c.put(&t.owner, &K, &7);
    t.env.set_auths(&[]);
    assert!(t.c.try_remove(&t.owner, &K).is_err());
    assert_eq!(t.c.get(&t.owner, &K), Some(7));
}
