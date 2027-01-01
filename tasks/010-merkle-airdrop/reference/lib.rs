#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, xdr::ToXdr, Address, Bytes, BytesN, Env, Vec,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    AlreadyClaimed = 1,
    InvalidProof = 2,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key { Token, Root, Claimed(Address) }

fn leaf(env: &Env, claimant: &Address, amount: i128) -> BytesN<32> {
    let mut data = Bytes::from_array(env, &[0]);
    data.append(&claimant.to_xdr(env));
    data.extend_from_array(&amount.to_be_bytes());
    env.crypto().sha256(&data).to_bytes()
}

fn node(env: &Env, current: BytesN<32>, sibling: BytesN<32>) -> BytesN<32> {
    let (first, second) = if current < sibling { (current, sibling) } else { (sibling, current) };
    let mut data = Bytes::from_array(env, &[1]);
    data.extend_from_array(&first.to_array());
    data.extend_from_array(&second.to_array());
    env.crypto().sha256(&data).to_bytes()
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, token: Address, root: BytesN<32>) {
        env.storage().instance().set(&Key::Token, &token);
        env.storage().instance().set(&Key::Root, &root);
    }

    pub fn claim(env: Env, claimant: Address, amount: i128, proof: Vec<BytesN<32>>) -> Result<(), Error> {
        claimant.require_auth();
        let claimed = Key::Claimed(claimant.clone());
        if env.storage().persistent().has(&claimed) {
            return Err(Error::AlreadyClaimed);
        }
        let mut hash = leaf(&env, &claimant, amount);
        for sibling in proof.iter() {
            hash = node(&env, hash, sibling);
        }
        let root: BytesN<32> = env.storage().instance().get(&Key::Root).unwrap();
        if hash != root {
            return Err(Error::InvalidProof);
        }
        env.storage().persistent().set(&claimed, &true);
        let token: Address = env.storage().instance().get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &claimant, &amount);
        Ok(())
    }

    pub fn is_claimed(env: Env, claimant: Address) -> bool {
        env.storage().persistent().has(&Key::Claimed(claimant))
    }
}
