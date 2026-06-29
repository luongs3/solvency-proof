# Live Deployment — Stellar Testnet

The full SolvencyProof system was built and exercised end-to-end on Stellar testnet on
2026-06-23. These are real, verifiable on-chain receipts.

## Contract

- **Contract ID:** `CBIJR7HWRYJWKXT3DZLCC3YV6BVIEYK56UYWSNZLWB6RBNJ5Z77YHC72`
- **Explorer:** https://stellar.expert/explorer/testnet/contract/CBIJR7HWRYJWKXT3DZLCC3YV6BVIEYK56UYWSNZLWB6RBNJ5Z77YHC72
- **WASM:** `solvency_proof.wasm` (11.7 KB, target `wasm32v1-none`)
- **Curve:** BLS12-381, Groth16. Verified on-chain via Soroban's native `pairing_check`.

## What happened on-chain (in order)

1. **Deploy** — tx `fb6e9e07f7aaf2d781e01fe853f3189a71cb38cdfea03d6fe708f65aef1db8f2`
2. **init(admin, vk)** — verification key stored — tx `630c2d9a89867f8cdf6723a06fdb2da220a1396f41258b6b3a92c2518c903943`
3. **submit_attestation(solvent proof)** — proof verified on-chain, attestation #0 recorded —
   tx `947489bb4564491a9d4d47b9fe8cfc8fb080fda86ff42bc7911b2945ea9ad178`
   - emitted event `[attest, 0] = <timestamp>`
4. **attestation_count()** → `1`
5. **get_attestation(0)** → `{ id:0, ledger:3239476, solvent:true, timestamp:1782211178 }`
6. **submit_attestation(insolvent proof)** → **rejected, Error #8 (NotSolvent)** — the proof was
   cryptographically valid, but its `solvent` public signal was 0, so the contract refused to
   record it. This is the load-bearing-ZK money shot.

## Off-chain proof artifacts (in `proving/`)

Generated with circom 2.2.3 + snarkjs 0.7.6 on BLS12-381:

- `solvency_final.zkey` — proving key (after trusted setup)
- `vk.json` / `vk.hex` — verification key (JSON + Soroban byte encoding)
- `proof_s.json`,`pub_s.json` (+ `.hex`) — SOLVENT proof, public signal `1`
- `proof_i.json`,`pub_i.json` (+ `.hex`) — INSOLVENT proof, public signal `0`
- both verify locally with `snarkjs groth16 verify` → `OK!`

## Reproduce

`bash scripts/solvency-demo.sh inputs/solvent.json` deploys a fresh contract and runs all of the
above. Re-running against `inputs/insolvent.json` reproduces the rejection.

> Note: the deploying key is a throwaway testnet identity funded via friendbot. No mainnet, no
> real funds. Re-deploy under your own key before submitting if you want the contract owned by you.
