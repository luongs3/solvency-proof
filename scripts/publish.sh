#!/usr/bin/env bash
# One-shot: clean sandbox cruft, commit, and push to a new public GitHub repo.
# Run on your Mac. Requires `gh` (GitHub CLI) logged in, OR set REMOTE to an existing repo URL.
set -euo pipefail
cd "$(dirname "$0")/.."

# 1) clear sandbox-created cruft that can't be deleted from the sandbox
rm -rf .git ref-CircomStellar CircomStellar node_modules target build/*.ptau 2>/dev/null || true

# 2) commit
git init -q
git add -A
git commit -q -m "SolvencyProof: ZK proof-of-reserves on Stellar (Circom Groth16 BLS12-381 + Soroban)"
git branch -M main

# 3) publish
if command -v gh >/dev/null 2>&1; then
  gh repo create solvency-proof --public --source=. --remote=origin --push \
    --description "Zero-knowledge proof-of-reserves on Stellar: a Soroban contract verifies a Circom Groth16 (BLS12-381) proof that reserves cover all liabilities — without revealing balances — and records an on-chain attestation."
else
  echo "gh not found. Create an empty repo on github.com, then:"
  echo "  git remote add origin git@github.com:<you>/solvency-proof.git && git push -u origin main"
fi
