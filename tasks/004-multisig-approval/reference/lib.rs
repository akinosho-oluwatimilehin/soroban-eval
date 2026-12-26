#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotSigner = 1,
    InvalidAmount = 2,
    NotFound = 3,
    AlreadyApproved = 4,
    NotEnoughApprovals = 5,
    AlreadyExecuted = 6,
}

#[contract]
pub struct Task;

#[contracttype]
enum Key { Signers, Threshold, Token, Count, Proposal(u32) }

#[contracttype]
pub struct Proposal {
    to: Address,
    amount: i128,
    approvals: Vec<Address>,
    executed: bool,
}

fn check_signer(env: &Env, who: &Address) -> Result<(), Error> {
    who.require_auth();
    let signers: Vec<Address> = env.storage().instance().get(&Key::Signers).unwrap();
    if signers.contains(who) { Ok(()) } else { Err(Error::NotSigner) }
}

fn load(env: &Env, id: u32) -> Result<Proposal, Error> {
    let p: Proposal = env.storage().persistent().get(&Key::Proposal(id)).ok_or(Error::NotFound)?;
    if p.executed { Err(Error::AlreadyExecuted) } else { Ok(p) }
}

#[contractimpl]
impl Task {
    pub fn __constructor(env: Env, signers: Vec<Address>, threshold: u32, token: Address) {
        let s = env.storage().instance();
        s.set(&Key::Signers, &signers);
        s.set(&Key::Threshold, &threshold);
        s.set(&Key::Token, &token);
    }

    pub fn propose(env: Env, proposer: Address, to: Address, amount: i128) -> Result<u32, Error> {
        check_signer(&env, &proposer)?;
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let id: u32 = env.storage().instance().get(&Key::Count).unwrap_or(0);
        let p = Proposal { to, amount, approvals: Vec::new(&env), executed: false };
        env.storage().persistent().set(&Key::Proposal(id), &p);
        env.storage().instance().set(&Key::Count, &(id + 1));
        Ok(id)
    }

    pub fn approve(env: Env, signer: Address, id: u32) -> Result<(), Error> {
        check_signer(&env, &signer)?;
        let mut p = load(&env, id)?;
        if p.approvals.contains(&signer) {
            return Err(Error::AlreadyApproved);
        }
        p.approvals.push_back(signer);
        env.storage().persistent().set(&Key::Proposal(id), &p);
        Ok(())
    }

    pub fn execute(env: Env, id: u32) -> Result<(), Error> {
        let mut p = load(&env, id)?;
        let threshold: u32 = env.storage().instance().get(&Key::Threshold).unwrap();
        if p.approvals.len() < threshold {
            return Err(Error::NotEnoughApprovals);
        }
        p.executed = true;
        env.storage().persistent().set(&Key::Proposal(id), &p);
        let token: Address = env.storage().instance().get(&Key::Token).unwrap();
        token::Client::new(&env, &token).transfer(&env.current_contract_address(), &p.to, &p.amount);
        Ok(())
    }
}
