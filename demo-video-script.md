# SolvencyProof — Demo Video Script (target 2:30)

Goal: show ZK doing load-bearing work — reserves proven to cover liabilities, no balance revealed,
verified on-chain on Stellar. No need to appear on camera; screen recording + voiceover.

## 0:00–0:20 — The problem
> "After FTX, every custodian and stablecoin issuer faces the same question: prove you actually
> hold the reserves to cover what customers are owed. But publishing every balance is a privacy
> and competitive disaster. SolvencyProof solves this with zero-knowledge on Stellar."

## 0:20–1:00 — Generate the proof (browser: frontend/index.html)
- Show the issuer page with 8 customer balances and a reserves figure.
- Click **Generate ZK proof** → green "SOLVENT" banner appears, proof.json renders.
> "The issuer enters their private ledger. snarkjs builds a Groth16 proof in the browser. Only one
> bit leaves this page — `solvent = 1` — plus the proof. The actual balances never go anywhere."
- Briefly change reserves below the total, regenerate → red "NOT SOLVENT" banner.
> "If reserves don't cover liabilities, the circuit outputs 0 — you can't fake solvency."

## 1:00–1:50 — Verify on-chain (terminal or stellar.expert)
- Run `bash scripts/solvency-demo.sh inputs/solvent.json` OR show the existing live contract.
- Open https://stellar.expert/explorer/testnet/contract/CBIJR7HWRYJWKXT3DZLCC3YV6BVIEYK56UYWSNZLWB6RBNJ5Z77YHC72
> "The proof is verified inside a Soroban smart contract using Stellar's native BLS12-381 pairing
> check — and a timestamped attestation is written on-chain. Here it is: attestation zero, solvent,
> at this ledger. Anyone can audit it. No balances anywhere on the ledger."

## 1:50–2:20 — The money shot: rejection
- Show `submit_attestation` with the insolvent proof returning **Error #8 (NotSolvent)**.
> "And submit an insolvent proof? The contract rejects it. The proof is cryptographically valid —
> but its solvent bit is zero, so the contract refuses to record it. The ZK is load-bearing:
> remove it and you've either leaked every balance or recorded a lie."

## 2:20–2:30 — Close
> "SolvencyProof. Real-world ZK, doing real work, on Stellar. Code's open-source, link below."

## On-screen assets to have ready
- Browser tab: frontend (run `cd frontend && python3 -m http.server 8080`, open localhost:8080).
- stellar.expert contract page (live attestation visible).
- Terminal showing the insolvent rejection (`scripts/solvency-demo.sh inputs/insolvent.json`).
