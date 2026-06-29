#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Bytes, Env};

// A minimal well-formed VK byte blob is large (G1+3*G2+IC). For unit tests we exercise
// the storage/lifecycle logic and input validation; the BLS pairing path is validated
// end-to-end against snarkjs (off-chain) and on Stellar testnet (on-chain).

fn malformed_vk(env: &Env) -> Bytes {
    // Too short to parse as a verification key -> must be rejected.
    Bytes::from_array(env, &[0u8; 16])
}

#[test]
fn init_rejects_malformed_vk() {
    let env = Env::default();
    let id = env.register(SolvencyProof, ());
    let client = SolvencyProofClient::new(&env, &id);
    let admin = Address::generate(&env);
    let res = client.try_init(&admin, &malformed_vk(&env));
    assert_eq!(res, Err(Ok(Error::MalformedVerifyingKey)));
}

#[test]
fn count_defaults_to_zero_and_missing_attestation_errors() {
    let env = Env::default();
    let id = env.register(SolvencyProof, ());
    let client = SolvencyProofClient::new(&env, &id);
    assert_eq!(client.attestation_count(), 0);
    assert!(client.try_get_attestation(&0u32).is_err());
}

#[test]
fn submit_before_init_fails() {
    let env = Env::default();
    let id = env.register(SolvencyProof, ());
    let client = SolvencyProofClient::new(&env, &id);
    let empty = Bytes::from_array(&env, &[0u8; 0]);
    let res = client.try_submit_attestation(&empty, &empty);
    assert_eq!(res, Err(Ok(Error::VerificationKeyNotSet)));
}
