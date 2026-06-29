# SolvencyProof — Stellar Hacks: Real-World ZK — 7-Day Build Plan

**Hackathon:** Stellar Hacks: Real-World ZK (DoraHacks) · $10k pool · top-5 pay ($5k/$2k/$1.25k/$1k/$750 XLM)
**Deadline:** June 29 2026, 12:00 PM PST · **Format:** async, submission-judged (no live pitch)
**Submit:** open-source repo + clear README + 2–3 min demo video. ZK must be load-bearing + touch Stellar.

## The project

A Soroban contract that lets a stablecoin issuer / anchor / custodian publicly prove
**`reserves >= total customer liabilities`** on Stellar — without revealing any individual
balance or the exact reserve number. Issuer generates a Circom Groth16 proof off-chain; the
Soroban contract verifies it on-chain (BLS12-381) and appends a timestamped attestation to an
immutable on-chain history anyone can audit. The Stellar-native, post-FTX proof-of-reserves.

**Why this and not a private-payment app:** a payment app needs deposits, a commitment Merkle
tree, nullifier double-spend tracking, and real value movement — SDF's own privacy-pools
prototype lists half of that as unfinished. Solvency is a single stateless predicate
(`sum <= reserves`): same on-chain verifier, a fraction of the surface area, arguably a *more*
institutional Stellar story. The ZK is unambiguously load-bearing — remove it and every balance
leaks.

**Why judges (SDF) like it:** Stellar = stablecoins, anchors, cross-border, RWA. Proof-of-reserves
is the #1 compliance ask in that world. It mirrors SDF's own "Prototyping Privacy Pools on
Stellar" stack (Circom + Groth16 + BLS12-381 + soroban-examples verifier).

## Stack (decided — do not re-litigate)

- **Circuit:** Circom 2.2.3 + circomlib comparators. ~50 lines, no Merkle tree for v1.
- **Proving:** snarkjs 0.7.6, Groth16, **BLS12-381** (NOT bn128 — must match the contract).
- **On-chain:** fork `jamesbachini/CircomStellar` BLS12-381 Groth16 verifier (Soroban). Works since
  Protocol 22; no need for the newer BN254 path. Fits testnet budget without `--limits unlimited`.
- **CLI:** `stellar` v27 · Rust 1.89 · wasm target `wasm32v1-none`.
- **Frontend:** minimal React (CircomStellar ships one) — issuer makes a proof, public dashboard
  verifies live on testnet via stellar.expert.

## The one rule that saves a day

**Keep the curve consistent end-to-end: BLS12-381 in `circom -p bls12381` AND
`snarkjs powersoftau new bls12381`.** A BN254 proof against the BLS12-381 contract passes
`snarkjs verify` locally but fails on-chain `pairing_check` with no useful error.

## Day-by-day

- **Day 1 — Smoke test the path.** Clone `CircomStellar`, run `./demo.sh`, get its trivial
  `a*b=c` proof verifying **`true` on testnet**. Do not write any of your own code until this
  prints true. This de-risks the whole build (toolchain, curve, byte-encoding, deploy).
- **Day 2 — Swap in the solvency circuit.** Use `circuits/solvency.circom` (already written).
  Redo the ptau→zkey chain on bls12381 (`scripts/build.sh`). Prove the **solvent** input → `1`
  and the **insolvent** input → `0`. Confirm `snarkjs verify` = OK locally.
- **Day 3 — On-chain verify the real circuit.** Re-encode VK/proof/public with CircomStellar's
  `circom-to-soroban-hex`, `set_vk`, `verify` on testnet → returns true, public signal = solvent.
- **Day 4 — Attestation contract.** Wrap the verifier: `submit_attestation(proof, public)` →
  on success append `{timestamp, id, solvent}` to storage + emit event. Add a `get_history` read.
- **Day 5 — Frontend.** Issuer page (enter balances → generate proof in-browser) + public
  dashboard (list of on-chain attestations, each linking to stellar.expert). Reuse CircomStellar's React.
- **Day 6 — Harden + stretch.** Test the insolvent case fails the on-chain check. Stretch: add a
  Poseidon commitment to the liability set so the issuer can't swap the books between attestations.
- **Day 7 — README + demo video.** 2–3 min screen recording: generate proof → verify live on
  testnet → show attestation on stellar.expert → show insolvent attempt produces `0`. Submit.

## Risks / time-sinks

1. **snarkjs-JSON → Soroban byte layout** is the biggest sink (G2 Fp2 ordering, endianness).
   *Mitigation:* reuse CircomStellar's `circom-to-soroban-hex` — do NOT hand-roll it.
2. **Stale `build/` artifacts** after regenerating the zkey → on-chain "not true". Regenerate
   VK/proof/public together.
3. **circomlib comparator bit-width** — `Num2Bits(nBits)` must bound balances or large values wrap
   and soundness breaks. Test a deliberately-insolvent set and confirm `solvent = 0`.
4. **Trusted setup is per-circuit** — committing `solvency_final.zkey` makes the demo reproducible.
5. The demo **video is graded** — reserve all of Day 7; show a proof verifying live on testnet.

## Receipts already collected (this session)

- snarkjs Groth16 **BLS12-381 prove → verify = `OK!`** in a Linux sandbox (Node 22), public
  signal `33` on the reference `a*b=c` circuit. The off-chain proving pipeline is confirmed runnable.
- circom has no linux-arm64 prebuilt binary — **compile the circuit on your Mac**
  (`brew install circom`), not in a headless aarch64 box. snarkjs runs anywhere.

## References

- Hackathon: https://dorahacks.io/hackathon/stellar-hacks-zk/detail
- Reference repo (fork this): https://github.com/jamesbachini/CircomStellar
- Tutorial: https://jamesbachini.com/circom-on-stellar/
- SDF privacy pools (the blueprint): https://stellar.org/blog/ecosystem/prototyping-privacy-pools-on-stellar
- soroban-examples groth16_verifier (BN254 alt path): https://github.com/stellar/soroban-examples/tree/main/groth16_verifier
