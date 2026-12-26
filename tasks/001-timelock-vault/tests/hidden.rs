use solution::{Error, Vault, VaultClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

fn setup() -> (Env, VaultClient<'static>, TokenClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let user = Address::generate(&env);
    StellarAssetClient::new(&env, &token).mint(&user, &500);
    let id = env.register(Vault, (token.clone(),));
    (env.clone(), VaultClient::new(&env, &id), TokenClient::new(&env, &token), user)
}

#[test]
fn deposit_and_withdraw_at_unlock_time() {
    let (env, vault, token, user) = setup();
    vault.deposit(&user, &200, &2_000);
    assert_eq!(token.balance(&user), 300);
    assert_eq!(token.balance(&vault.address), 200);
    env.ledger().set_timestamp(2_000);
    vault.withdraw(&user);
    assert_eq!(token.balance(&user), 500);
}

#[test]
fn cannot_withdraw_early() {
    let (env, vault, _, user) = setup();
    vault.deposit(&user, &200, &2_000);
    env.ledger().set_timestamp(1_999);
    assert_eq!(vault.try_withdraw(&user), Err(Ok(Error::StillLocked)));
}

#[test]
fn rejects_bad_input() {
    let (_, vault, _, user) = setup();
    assert_eq!(vault.try_deposit(&user, &0, &2_000), Err(Ok(Error::InvalidAmount)));
    assert_eq!(vault.try_deposit(&user, &-5, &2_000), Err(Ok(Error::InvalidAmount)));
    assert_eq!(vault.try_deposit(&user, &10, &1_000), Err(Ok(Error::UnlockInPast)));
}

#[test]
fn one_deposit_per_address_and_no_double_withdraw() {
    let (env, vault, _, user) = setup();
    vault.deposit(&user, &100, &2_000);
    assert_eq!(vault.try_deposit(&user, &100, &3_000), Err(Ok(Error::AlreadyDeposited)));
    env.ledger().set_timestamp(2_000);
    vault.withdraw(&user);
    assert_eq!(vault.try_withdraw(&user), Err(Ok(Error::NoDeposit)));
}

#[test]
fn requires_authorisation() {
    let (env, vault, _, user) = setup();
    env.set_auths(&[]);
    assert!(vault.try_deposit(&user, &100, &2_000).is_err());
    env.mock_all_auths();
    vault.deposit(&user, &100, &2_000);
    env.ledger().set_timestamp(2_000);
    env.set_auths(&[]);
    assert!(vault.try_withdraw(&user).is_err());
}
