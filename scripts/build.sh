#!/usr/bin/env bash
# Off-chain proof generation for the Solvency circuit (BLS12-381, Groth16).
# Run on macOS/x86 where a circom binary exists (Apple Silicon: `brew install circom`
# or the macos-amd64 release via Rosetta). The aarch64 Linux CI sandbox has no circom
# binary, but the snarkjs prove/verify half runs anywhere with Node 18+.
#
# Usage:  ./scripts/build.sh inputs/solvent.json
set -euo pipefail
INPUT="${1:-inputs/solvent.json}"
CURVE="bls12381"            # MUST match the Soroban verifier curve. Do not change to bn128.
PTAU_POWER=14              # 2^14 = 16384 constraints; comfortably covers this circuit.
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
mkdir -p build

# 0) deps
command -v circom >/dev/null || { echo "circom not found — install it (brew install circom)"; exit 1; }
[ -d node_modules/circomlib ] || npm install circomlib snarkjs@0.7.6

# 1) compile circuit (curve-pinned)
circom circuits/solvency.circom --r1cs --wasm --sym -p "$CURVE" -l node_modules -o build

# 2) trusted setup (powers of tau, curve-matched) — cache pot so this runs once
if [ ! -f build/pot_final.ptau ]; then
  npx snarkjs powersoftau new "$CURVE" "$PTAU_POWER" build/pot_0.ptau -v
  npx snarkjs powersoftau contribute build/pot_0.ptau build/pot_1.ptau --name=c1 -v -e="hackathon entropy"
  npx snarkjs powersoftau prepare phase2 build/pot_1.ptau build/pot_final.ptau -v
fi

# 3) circuit-specific groth16 setup
npx snarkjs groth16 setup build/solvency.r1cs build/pot_final.ptau build/solvency_0.zkey
npx snarkjs zkey contribute build/solvency_0.zkey build/solvency_final.zkey --name=c1 -v -e="more entropy"
npx snarkjs zkey export verificationkey build/solvency_final.zkey build/verification_key.json

# 4) witness + proof
node build/solvency_js/generate_witness.js build/solvency_js/solvency.wasm "$INPUT" build/witness.wtns
npx snarkjs groth16 prove build/solvency_final.zkey build/witness.wtns build/proof.json build/public.json

# 5) local verify + show verdict
npx snarkjs groth16 verify build/verification_key.json build/public.json build/proof.json
echo "solvent (public signal) = $(node -e "console.log(require('./build/public.json')[0])")"
echo "Artifacts in build/: proof.json, public.json, verification_key.json"
echo "Next: re-encode to Soroban hex with CircomStellar's circom-to-soroban-hex, deploy + invoke on testnet."
