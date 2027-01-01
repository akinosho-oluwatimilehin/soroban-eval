use solution::{Error, Task, TaskClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, Vec,
};

const FUNDS: i128 = 10_000;

struct T {
    env: Env,
    c: TaskClient<'static>,
    token: TokenClient<'static>,
}

fn setup(env: Env, root: &BytesN<32>) -> T {
    env.mock_all_auths();
    let token = env.register_stellar_asset_contract_v2(Address::generate(&env)).address();
    let id = env.register(Task, (token.clone(), root.clone()));
    StellarAssetClient::new(&env, &token).mint(&id, &FUNDS);
    T { c: TaskClient::new(&env, &id), token: TokenClient::new(&env, &token), env }
}

fn sha256(env: &Env, prefix: u8, parts: &[&Bytes]) -> BytesN<32> {
    let mut data = Bytes::from_array(env, &[prefix]);
    for part in parts {
        data.append(part);
    }
    env.crypto().sha256(&data).to_bytes()
}

fn leaf(env: &Env, who: &Address, amount: i128) -> BytesN<32> {
    sha256(env, 0, &[&who.clone().to_xdr(env), &Bytes::from_array(env, &amount.to_be_bytes())])
}

fn node(env: &Env, a: &BytesN<32>, b: &BytesN<32>) -> BytesN<32> {
    let (first, second) = if a.to_array() < b.to_array() { (a, b) } else { (b, a) };
    sha256(env, 1, &[first.as_ref(), second.as_ref()])
}

/// The root over `leaves`, and the proof of the leaf at `index`. A hash without a partner moves up unchanged.
fn tree(env: &Env, leaves: &[BytesN<32>], mut index: usize) -> (BytesN<32>, Vec<BytesN<32>>) {
    let (mut level, mut proof) = (leaves.to_vec(), Vec::new(env));
    while level.len() > 1 {
        if let Some(sibling) = level.get(index ^ 1) {
            proof.push_back(sibling.clone());
        }
        level = level.chunks(2).map(|pair| if pair.len() == 2 { node(env, &pair[0], &pair[1]) } else { pair[0].clone() }).collect();
        index /= 2;
    }
    (level[0].clone(), proof)
}

struct Entry {
    who: Address,
    amount: i128,
    proof: Vec<BytesN<32>>,
}

/// An airdrop for `count` addresses, which get 100, 101, 102 and so on.
fn airdrop(count: usize) -> (T, std::vec::Vec<Entry>) {
    let env = Env::default();
    let who: std::vec::Vec<_> = (0..count).map(|_| Address::generate(&env)).collect();
    let leaves: std::vec::Vec<_> = who.iter().enumerate().map(|(i, who)| leaf(&env, who, 100 + i as i128)).collect();
    let root = tree(&env, &leaves, 0).0;
    let entries = who.into_iter().enumerate().map(|(i, who)| {
        Entry { who, amount: 100 + i as i128, proof: tree(&env, &leaves, i).1 }
    });
    let entries = entries.collect();
    (setup(env, &root), entries)
}

/// The claim is refused, and nothing was paid or recorded.
fn assert_refused(t: &T, who: &Address, amount: i128, proof: &Vec<BytesN<32>>) {
    assert_eq!(t.c.try_claim(who, &amount, proof), Err(Ok(Error::InvalidProof)));
    assert!(!t.c.is_claimed(who));
    assert_eq!(t.token.balance(&t.c.address), FUNDS);
}

fn hash(env: &Env, hex: &str) -> BytesN<32> {
    let bytes: std::vec::Vec<u8> =
        (0..64).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    BytesN::from_array(env, &bytes.try_into().unwrap())
}

#[test]
fn accepts_the_example_from_the_task() {
    let env = Env::default();
    let first = Address::from_str(&env, "CAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQC526");
    let second = Address::from_str(&env, "CABAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAFNSZ");
    let first_leaf = hash(&env, "be4804a5c65d90dfedb323993db366065eead21ec896e6e2a77ef56e4cb5bc14");
    let second_leaf = hash(&env, "f57aea4456dfec2f9fd51479c6522d68b2d8e26adf13352ed8ee66e1f2f1cedc");
    let root = hash(&env, "984f98cea9836837a6a26864967681f091a5fa8bda4d55555a949fa063acf6b3");
    let t = setup(env, &root);
    t.c.claim(&first, &100, &Vec::from_array(&t.env, [second_leaf]));
    t.c.claim(&second, &250, &Vec::from_array(&t.env, [first_leaf]));
    assert_eq!((t.token.balance(&first), t.token.balance(&second)), (100, 250));
}

#[test]
fn everyone_claims_their_amount() {
    // With five entries, the last proof is shorter than the others.
    for count in [2, 5, 8] {
        let (t, entries) = airdrop(count);
        for e in &entries {
            assert!(!t.c.is_claimed(&e.who));
            t.c.claim(&e.who, &e.amount, &e.proof);
            assert!(t.c.is_claimed(&e.who));
            assert_eq!(t.token.balance(&e.who), e.amount);
        }
        let paid: i128 = entries.iter().map(|e| e.amount).sum();
        assert_eq!(t.token.balance(&t.c.address), FUNDS - paid);
    }
}

#[test]
fn a_single_entry_needs_no_proof() {
    let (t, entries) = airdrop(1);
    assert!(entries[0].proof.is_empty());
    let stranger = Address::generate(&t.env);
    assert_refused(&t, &stranger, 100, &entries[0].proof);
    t.c.claim(&entries[0].who, &100, &entries[0].proof);
    assert_eq!(t.token.balance(&entries[0].who), 100);
}

#[test]
fn claims_only_once() {
    let (t, entries) = airdrop(4);
    let e = &entries[1];
    t.c.claim(&e.who, &e.amount, &e.proof);
    assert_eq!(t.c.try_claim(&e.who, &e.amount, &e.proof), Err(Ok(Error::AlreadyClaimed)));
    // This check comes before the proof.
    assert_eq!(t.c.try_claim(&e.who, &1, &Vec::new(&t.env)), Err(Ok(Error::AlreadyClaimed)));
    assert_eq!(t.token.balance(&e.who), e.amount);
}

#[test]
fn rejects_a_wrong_amount_or_address() {
    let (t, entries) = airdrop(4);
    let e = &entries[2];
    for amount in [e.amount + 1, e.amount - 1, 0, -e.amount] {
        assert_refused(&t, &e.who, amount, &e.proof);
    }
    assert_refused(&t, &Address::generate(&t.env), e.amount, &e.proof);
    assert_refused(&t, &entries[3].who, e.amount, &e.proof);
    // A refused claim does not use up the right one.
    t.c.claim(&e.who, &e.amount, &e.proof);
    assert_eq!(t.token.balance(&e.who), e.amount);
}

#[test]
fn rejects_a_damaged_proof() {
    let (t, entries) = airdrop(8);
    let e = &entries[5];
    let other = BytesN::from_array(&t.env, &[7; 32]);
    let mut changed = e.proof.clone();
    changed.set(1, other.clone());
    let mut longer = e.proof.clone();
    longer.push_back(other);
    let mut shorter = e.proof.clone();
    shorter.pop_back();
    let mut reversed = Vec::new(&t.env);
    e.proof.iter().for_each(|hash| reversed.push_front(hash));
    for proof in [changed, longer, shorter, reversed, Vec::new(&t.env)] {
        assert_refused(&t, &e.who, e.amount, &proof);
    }
}

#[test]
fn requires_authorisation() {
    let (t, entries) = airdrop(2);
    let e = &entries[0];
    t.env.set_auths(&[]);
    assert!(t.c.try_claim(&e.who, &e.amount, &e.proof).is_err());
    t.env.mock_all_auths();
    t.c.claim(&e.who, &e.amount, &e.proof);
    let signers: std::vec::Vec<_> = t.env.auths().into_iter().map(|(who, _)| who).collect();
    assert_eq!(signers, [e.who.clone()]);
}
