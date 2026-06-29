#!/usr/bin/env bash
# End-to-end SolvencyProof demo: compile circuit -> trusted setup -> prove ->
# deploy attestation contract on testnet -> submit attestation on-chain.
# Run on your Mac (needs circom, Rust, stellar-cli, Node). Mirrors CircomStellar/demo.sh
# but for the solvency circuit + SolvencyProof contract.
#
# Prereq: scripts/day1-smoketest.sh succeeded (toolchain installed, CircomStellar cloned
# alongside for its circom-to-soroban-hex encoder).
#
# Usage:  bash scripts/solvency-demo.sh [inputs/solvent.json]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; cd "$ROOT"
INPUT="${1:-inputs/solvent.json}"
NETWORK="${NETWORK:-testnet}"
CS="${CS:-$ROOT/CircomStellar}"            # reference repo (for the hex encoder)
HEX="cargo run --quiet --manifest-path $CS/tools/circom_to_soroban_hex/Cargo.toml --"
mkdir -p build

echo "==> 1 compile circuit (BLS12-381)"
[ -d node_modules/circomlib ] || npm install circomlib snarkjs@0.7.6
circom circuits/solvency.circom --r1cs --wasm --sym -p bls12381 -l node_modules -o build

echo "==> 2 trusted setup (cached after first run)"
if [ ! -f build/pot_final.ptau ]; then
  npx snarkjs powersoftau new bls12381 14 build/pot_0.ptau -v
  npx snarkjs powersoftau contribute build/pot_0.ptau build/pot_1.ptau --name=c1 -v -e="hh entropy"
  npx snarkjs powersoftau prepare phase2 build/pot_1.ptau build/pot_final.ptau -v
fi
npx snarkjs groth16 setup build/solvency.r1cs build/pot_final.ptau build/solvency_0.zkey
npx snarkjs zkey contribute build/solvency_0.zkey build/solvency_final.zkey --name=c1 -v -e="more"
npx snarkjs zkey export verificationkey build/solvency_final.zkey build/verification_key.json

echo "==> 3 witness + proof for $INPUT"
node build/solvency_js/generate_witness.js build/solvency_js/solvency.wasm "$INPUT" build/witness.wtns
npx snarkjs groth16 prove build/solvency_final.zkey build/witness.wtns build/proof.json build/public.json
npx snarkjs groth16 verify build/verification_key.json build/public.json build/proof.json
echo "   solvent public signal = $(node -e "console.log(require('./build/public.json')[0])")"

echo "==> 4 encode artifacts to Soroban hex"
$HEX vk     build/verification_key.json > build/vk.hex
$HEX proof  build/proof.json            > build/proof.hex
$HEX public build/public.json           > build/public.hex

echo "==> 5 build + deploy SolvencyProof contract"
(cd contract && stellar contract build --optimize)
WASM="$ROOT/contract/target/wasm32v1-none/release/solvency_proof.wasm"
[ -f "$WASM" ] || WASM="$ROOT/target/wasm32v1-none/release/solvency_proof.wasm"
CID="$(stellar contract deploy --wasm "$WASM" --network "$NETWORK" | grep -Eo 'C[A-Z0-9]{55}' | tail -1)"
echo "   contract: $CID"

echo "==> 6 init with VK, then submit attestation on-chain"
ADMIN="$(stellar keys address alice)"
stellar contract invoke --id "$CID" --network "$NETWORK" -- init \
  --admin "$ADMIN" --vk_bytes "$(tr -d '\r\n' < build/vk.hex)" >/dev/null
RES="$(stellar contract invoke --id "$CID" --network "$NETWORK" -- submit_attestation \
  --proof_bytes "$(tr -d '\r\n' < build/proof.hex)" \
  --pub_signals_bytes "$(tr -d '\r\n' < build/public.hex)")"
echo "   submit_attestation -> id $RES"
echo "   attestation_count -> $(stellar contract invoke --id "$CID" --network "$NETWORK" -- attestation_count)"
echo ""
echo "DONE. Attestation recorded on-chain. View: https://stellar.expert/explorer/testnet/contract/$CID"
echo "Contract ID saved to build/contract_id.txt"; echo "$CID" > build/contract_id.txt
