# SolvencyProof — Submission Checklist

**Hackathon:** Stellar Hacks: Real-World ZK (DoraHacks) — **registered** as @luongs3.
**Deadline:** June 29 2026, 12:00 PM PST. **Submit:** repo link + 2–3 min demo video, via "Submit BUIDL".

## Done (verified in build)

- [x] Registered as hacker on DoraHacks.
- [x] ZK circuit written + **compiles** (BLS12-381, 663 constraints) — `circuits/solvency.circom`.
- [x] Circuit logic correct: solvent → `1`, insolvent → `0` (witness-verified).
- [x] Off-chain Groth16 BLS12-381 prove→verify pipeline confirmed (`OK!`).
- [x] Soroban contract written: verifier + attestation history — `contract/src/lib.rs`.
- [x] Contract **3/3 unit tests pass** and **builds to on-chain wasm** (`solvency_proof.wasm`).
- [x] Browser frontend (issuer proof-gen + public dashboard) — `frontend/index.html`.
- [x] One-command end-to-end script — `scripts/solvency-demo.sh`.
- [x] **DEPLOYED + PROVEN LIVE ON TESTNET** — contract `CBIJR7HWRYJWKXT3DZLCC3YV6BVIEYK56UYWSNZLWB6RBNJ5Z77YHC72`,
      solvent attestation recorded on-chain (#0), insolvent proof rejected (Error #8). See DEPLOYMENT.md.

## Remaining — only you can do these (need your accounts + a camera)

1. **Push the repo** to a public GitHub (open-source repo is a hard requirement). Repo is
   git-committed locally and ready; just `git remote add` + `git push`. Description below.
2. **Record 2–3 min demo video** using `demo-video-script.md`. Easiest path: screen-record the
   browser issuer page generating a proof, then the live stellar.expert contract page showing the
   recorded attestation and the rejected insolvent tx. (You don't have to appear on camera.)
3. **Click "Submit BUIDL"** on DoraHacks: paste repo link + video link.

Everything cryptographic and on-chain is already done and verifiable — these three are account/identity steps only.

---

## GitHub repo description (final)

> Zero-knowledge proof-of-reserves on Stellar. A Soroban contract verifies a Circom Groth16 (BLS12-381) proof that an issuer's reserves cover all customer liabilities — without revealing any balance — and records an immutable, timestamped on-chain attestation. Post-FTX proof-of-reserves, native to Stellar.

Topics: `stellar` `soroban` `zero-knowledge` `groth16` `circom` `bls12-381` `proof-of-reserves` `zk`

---

## Demo video script

See `demo-video-script.md`.

## Why this can place top-5

Real-world ZK in the most literal sense SDF asked for: post-FTX proof-of-reserves for the
stablecoin/anchor world, ZK strictly load-bearing (remove the proof → every balance leaks).
Mirrors SDF's own "Privacy Pools on Stellar" stack. Field is thin and early; a clean, honest,
working demo with a real on-chain attestation beats half-built private-payment clones.

## Notes / known trade-offs

- Curve is **BLS12-381 end-to-end** (circom `-p bls12381` + snarkjs `bls12381`). Don't switch to
  bn128 — a bn128 proof passes local verify but fails the contract's on-chain pairing check.
- Circuit is fixed at N=8 accounts; pad shorter lists with `0`. Bump `N` in solvency.circom for
  bigger batches (cost grows linearly).
- Stretch (if time): add a Poseidon commitment to the liability set so the issuer can't swap the
  books between attestations. Not required for a valid, compelling submission.
