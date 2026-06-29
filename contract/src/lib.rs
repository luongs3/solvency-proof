#![no_std]
//! SolvencyProof — on-chain ZK proof-of-reserves attestations for Stellar.
//!
//! A stablecoin issuer / anchor / custodian proves `reserves >= sum(liabilities)`
//! off-chain with a Circom Groth16 circuit (BLS12-381). This contract verifies the
//! proof on-chain and, when it checks out, appends an immutable, timestamped
//! attestation to a public history anyone can audit.
//!
//! The Groth16 verifier core is adapted from the Stellar `soroban-examples` /
//! jamesbachini CircomStellar BLS12-381 verifier. The attestation layer is the
//! project-specific part.
//!
//! Public signal contract: the circuit exposes one public output `solvent` ∈ {0,1}.
//! An attestation is only recorded when the proof is valid AND solvent == 1.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    crypto::bls12_381::{Fr, G1Affine, G2Affine, G1_SERIALIZED_SIZE, G2_SERIALIZED_SIZE},
    symbol_short, vec, Address, Bytes, Env, Symbol, Vec, U256,
};

const VK_KEY: Symbol = symbol_short!("VK");
const ADMIN: Symbol = symbol_short!("ADMIN");
const COUNT: Symbol = symbol_short!("COUNT");

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    MalformedVerifyingKey = 1,
    VerificationKeyNotSet = 2,
    MalformedProof = 3,
    MalformedPublicSignals = 4,
    AlreadyInitialized = 5,
    NotInitialized = 6,
    ProofInvalid = 7,
    NotSolvent = 8,
    NotFound = 9,
}

/// One recorded solvency attestation, stored on-chain and publicly readable.
#[contracttype]
#[derive(Clone, Debug)]
pub struct Attestation {
    pub id: u32,
    pub ledger: u32,     // ledger sequence the attestation landed in
    pub timestamp: u64,  // unix seconds (ledger close time)
    pub solvent: bool,   // always true once stored (kept explicit for the audit trail)
}

// ---------------------------------------------------------------------------
// Groth16 verifier core (BLS12-381)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct VerificationKey {
    alpha: G1Affine,
    beta: G2Affine,
    gamma: G2Affine,
    delta: G2Affine,
    ic: Vec<G1Affine>,
}

#[derive(Clone)]
struct ProofData {
    a: G1Affine,
    b: G2Affine,
    c: G1Affine,
}

fn take<const N: usize>(bytes: &Bytes, pos: &mut u32, err: Error) -> Result<[u8; N], Error> {
    let end = pos.checked_add(N as u32).ok_or(err)?;
    if end > bytes.len() {
        return Err(err);
    }
    let mut arr = [0u8; N];
    bytes.slice(*pos..end).copy_into_slice(&mut arr);
    *pos = end;
    Ok(arr)
}

impl VerificationKey {
    fn from_bytes(env: &Env, bytes: &Bytes) -> Result<Self, Error> {
        let mut pos = 0u32;
        let alpha = G1Affine::from_array(
            env,
            &take::<G1_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedVerifyingKey)?,
        );
        let beta = G2Affine::from_array(
            env,
            &take::<G2_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedVerifyingKey)?,
        );
        let gamma = G2Affine::from_array(
            env,
            &take::<G2_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedVerifyingKey)?,
        );
        let delta = G2Affine::from_array(
            env,
            &take::<G2_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedVerifyingKey)?,
        );
        let ic_len = u32::from_be_bytes(take::<4>(bytes, &mut pos, Error::MalformedVerifyingKey)?);
        let mut ic = Vec::new(env);
        for _ in 0..ic_len {
            let g1 = G1Affine::from_array(
                env,
                &take::<G1_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedVerifyingKey)?,
            );
            ic.push_back(g1);
        }
        if pos != bytes.len() || ic_len == 0 {
            return Err(Error::MalformedVerifyingKey);
        }
        Ok(Self { alpha, beta, gamma, delta, ic })
    }
}

impl ProofData {
    fn from_bytes(env: &Env, bytes: &Bytes) -> Result<Self, Error> {
        let mut pos = 0u32;
        let a = G1Affine::from_array(
            env,
            &take::<G1_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedProof)?,
        );
        let b = G2Affine::from_array(
            env,
            &take::<G2_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedProof)?,
        );
        let c = G1Affine::from_array(
            env,
            &take::<G1_SERIALIZED_SIZE>(bytes, &mut pos, Error::MalformedProof)?,
        );
        if pos != bytes.len() {
            return Err(Error::MalformedProof);
        }
        Ok(Self { a, b, c })
    }
}

fn parse_public_signals(env: &Env, bytes: &Bytes) -> Result<Vec<Fr>, Error> {
    let mut pos = 0u32;
    let len = u32::from_be_bytes(take::<4>(bytes, &mut pos, Error::MalformedPublicSignals)?);
    let mut sigs = Vec::new(env);
    for _ in 0..len {
        let arr = take::<32>(bytes, &mut pos, Error::MalformedPublicSignals)?;
        let u256 = U256::from_be_bytes(env, &Bytes::from_array(env, &arr));
        sigs.push_back(Fr::from_u256(u256));
    }
    if pos != bytes.len() {
        return Err(Error::MalformedPublicSignals);
    }
    Ok(sigs)
}

fn verify_proof(env: &Env, vk: VerificationKey, proof: ProofData, pub_signals: Vec<Fr>) -> Result<bool, Error> {
    if pub_signals.len() + 1 != vk.ic.len() {
        return Err(Error::MalformedVerifyingKey);
    }
    let bls = env.crypto().bls12_381();
    let mut vk_x = vk.ic.get(0).unwrap();
    for (s, v) in pub_signals.iter().zip(vk.ic.iter().skip(1)) {
        let prod = bls.g1_mul(&v, &s);
        vk_x = bls.g1_add(&vk_x, &prod);
    }
    let neg_a = -proof.a;
    let vp1 = vec![env, neg_a, vk.alpha, vk_x, proof.c];
    let vp2 = vec![env, proof.b, vk.beta, vk.gamma, vk.delta];
    Ok(bls.pairing_check(vp1, vp2))
}

// Is the first public signal exactly 1 (the circuit's `solvent` output)?
fn first_signal_is_one(env: &Env, pub_signals_bytes: &Bytes) -> Result<bool, Error> {
    let mut pos = 0u32;
    let len = u32::from_be_bytes(take::<4>(pub_signals_bytes, &mut pos, Error::MalformedPublicSignals)?);
    if len == 0 {
        return Ok(false);
    }
    let arr = take::<32>(pub_signals_bytes, &mut pos, Error::MalformedPublicSignals)?;
    let one = {
        let mut o = [0u8; 32];
        o[31] = 1;
        o
    };
    let _ = env; // env unused here but kept for signature symmetry
    Ok(arr == one)
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct SolvencyProof;

#[contractimpl]
impl SolvencyProof {
    /// One-time init: set the circuit's verification key and the admin who may rotate it.
    pub fn init(env: Env, admin: Address, vk_bytes: Bytes) -> Result<(), Error> {
        if env.storage().instance().has(&ADMIN) {
            return Err(Error::AlreadyInitialized);
        }
        // Parse once so a malformed VK can never be stored.
        let _ = VerificationKey::from_bytes(&env, &vk_bytes)?;
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&VK_KEY, &vk_bytes);
        env.storage().instance().set(&COUNT, &0u32);
        Ok(())
    }

    /// Rotate the verification key (admin only).
    pub fn set_vk(env: Env, vk_bytes: Bytes) -> Result<(), Error> {
        let admin: Address = env.storage().instance().get(&ADMIN).ok_or(Error::NotInitialized)?;
        admin.require_auth();
        let _ = VerificationKey::from_bytes(&env, &vk_bytes)?;
        env.storage().instance().set(&VK_KEY, &vk_bytes);
        Ok(())
    }

    /// Verify a solvency proof and, if valid AND solvent, record an attestation.
    /// Returns the new attestation id. Anyone may call (the issuer publishing a proof).
    pub fn submit_attestation(
        env: Env,
        proof_bytes: Bytes,
        pub_signals_bytes: Bytes,
    ) -> Result<u32, Error> {
        let vk_bytes: Bytes = env.storage().instance().get(&VK_KEY).ok_or(Error::VerificationKeyNotSet)?;
        let vk = VerificationKey::from_bytes(&env, &vk_bytes)?;
        let proof = ProofData::from_bytes(&env, &proof_bytes)?;
        let sigs = parse_public_signals(&env, &pub_signals_bytes)?;

        if !verify_proof(&env, vk, proof, sigs)? {
            return Err(Error::ProofInvalid);
        }
        if !first_signal_is_one(&env, &pub_signals_bytes)? {
            return Err(Error::NotSolvent);
        }

        let id: u32 = env.storage().instance().get(&COUNT).unwrap_or(0);
        let att = Attestation {
            id,
            ledger: env.ledger().sequence(),
            timestamp: env.ledger().timestamp(),
            solvent: true,
        };
        env.storage().persistent().set(&id, &att);
        env.storage().instance().set(&COUNT, &(id + 1));
        env.events().publish((symbol_short!("attest"), id), att.timestamp);
        Ok(id)
    }

    /// Read a stored attestation by id.
    pub fn get_attestation(env: Env, id: u32) -> Result<Attestation, Error> {
        env.storage().persistent().get(&id).ok_or(Error::NotFound)
    }

    /// Total number of recorded attestations.
    pub fn attestation_count(env: Env) -> u32 {
        env.storage().instance().get(&COUNT).unwrap_or(0)
    }

    /// Stateless check (no storage write): is this proof valid and solvent?
    pub fn verify(env: Env, proof_bytes: Bytes, pub_signals_bytes: Bytes) -> Result<bool, Error> {
        let vk_bytes: Bytes = env.storage().instance().get(&VK_KEY).ok_or(Error::VerificationKeyNotSet)?;
        let vk = VerificationKey::from_bytes(&env, &vk_bytes)?;
        let proof = ProofData::from_bytes(&env, &proof_bytes)?;
        let sigs = parse_public_signals(&env, &pub_signals_bytes)?;
        let ok = verify_proof(&env, vk, proof, sigs)?;
        Ok(ok && first_signal_is_one(&env, &pub_signals_bytes)?)
    }
}

#[cfg(test)]
mod test;
