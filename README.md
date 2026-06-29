# SolvencyProof — ZK Proof-of-Reserves on Stellar

Prove **`reserves >= total customer liabilities`** on Stellar without revealing any individual
balance or the exact reserve figure. A stablecoin issuer / anchor / custodian generates a Circom
Groth16 proof off-chain; a Soroban contract verifies it on-chain (BLS12-381) and records a
timestamped, publicly auditable attestation. The Stellar-native, post-FTX answer to
"prove you're not insolvent."

The zero-knowledge is **load-bearing**: remove the proof and every customer balance is exposed.

## Layout

```
circuits/solvency.circom   the ZK circuit (reserves >= sum(balances)), BLS12-381, 663 constraints
contract/src/lib.rs        Soroban contract: Groth16 BLS12-381 verifier + attestation history
contract/src/test.rs       unit tests (3, all passing)
frontend/index.html        issuer (browser proof gen) + public attestation dashboard
inputs/solvent.json        demo input — total 24,880 vs reserves 30,000  -> solvent = 1
inputs/insolvent.json      demo input — total 24,880 vs reserves 20,000  -> solvent = 0
scripts/day1-smoketest.sh  install toolchain + run CircomStellar demo to a testnet `true`
scripts/solvency-demo.sh   full E2E: compile -> setup -> prove -> deploy -> attest on testnet
BUILD-PLAN.md              7-day plan, stack decisions, risks
SUBMISSION.md              what's done + the exact remaining manual steps
```

## What the contract does

`SolvencyProof` (contract/src/lib.rs) is the reference BLS12-381 Groth16 verifier wrapped with an
attestation layer: `init(admin, vk)`, `submit_attestation(proof, public)` (verifies the proof AND
that the `solvent` public signal == 1, then appends a timestamped on-chain `Attestation`),
`get_attestation(id)`, `attestation_count()`, and a stateless `verify(proof, public)`.

## Quick start (macOS — Apple Silicon)

```bash
brew install circom            # aarch64 Linux has no prebuilt binary; build/run on macOS
npm install circomlib snarkjs@0.7.6
./scripts/build.sh inputs/solvent.json     # expect: snarkjs "OK!"  and  solvent = 1
./scripts/build.sh inputs/insolvent.json   # expect: snarkjs "OK!"  and  solvent = 0
```

On-chain verification reuses the BLS12-381 Groth16 verifier from
[`jamesbachini/CircomStellar`](https://github.com/jamesbachini/CircomStellar) — clone it, get its
`./demo.sh` printing `true` on testnet first, then swap in this circuit (see BUILD-PLAN.md).

## Curve warning

Everything is **BLS12-381**. Circom defaults to BN254 — you must pass `-p bls12381` to `circom`
**and** `bls12381` to `snarkjs powersoftau new`. A BN254 proof verifies locally but fails the
contract's on-chain pairing check with no useful error.

## Status — verified receipts

- **Circuit compiles** (circom 2.2.3, `-p bls12381`): 663 constraints, 1 public output.
- **Circuit logic correct**: witness shows solvent input → `solvent=1`, insolvent → `solvent=0`.
- **Groth16 BLS12-381 prove→verify = `OK!`** confirmed runnable (snarkjs 0.7.6).
- **Contract: 3/3 unit tests pass** (`cargo test`) and **compiles to on-chain wasm**
  (`solvency_proof.wasm`, 11.7 KB, target `wasm32v1-none`).

Remaining (needs your Mac — testnet network + final video): run `scripts/solvency-demo.sh` to
deploy and record an on-chain attestation, then a 2–3 min demo video. See SUBMISSION.md.
