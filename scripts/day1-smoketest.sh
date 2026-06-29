#!/usr/bin/env bash
# Day-1 smoke test (run on your Mac — NOT the aarch64 sandbox).
# Goal: get the reference CircomStellar a*b=c proof verifying `true` on Stellar testnet
# BEFORE writing any solvency-specific code. This de-risks toolchain, curve, byte-encoding,
# and deploy in one shot. Per BUILD-PLAN.md Day 1.
#
# Usage:  bash scripts/day1-smoketest.sh
set -euo pipefail

echo "==> 1/5 toolchain"
command -v brew  >/dev/null || { echo "install Homebrew first: https://brew.sh"; exit 1; }
command -v circom>/dev/null || brew install circom
command -v node  >/dev/null || brew install node
command -v cargo >/dev/null || { echo "install Rust: https://rustup.rs"; exit 1; }
command -v stellar>/dev/null || cargo install --locked stellar-cli
rustup target add wasm32v1-none
circom --version; node --version; stellar --version

echo "==> 2/5 testnet identity (auto-funded via friendbot)"
stellar keys generate --global alice --network testnet --fund || true
echo "address: $(stellar keys address alice)"

echo "==> 3/5 clone reference repo"
WORK="${WORK:-$HOME/ai_source/hackathon/stellar-zk}"
cd "$WORK"
[ -d CircomStellar ] || git clone https://github.com/jamesbachini/CircomStellar.git
cd CircomStellar
npm install

echo "==> 4/5 run the end-to-end demo (compile -> prove -> deploy -> verify on testnet)"
chmod +x demo.sh
./demo.sh

echo "==> 5/5 DONE. If the demo printed an on-chain result of 'true', the path is proven."
echo "Next: swap in ../circuits/solvency.circom and run ../scripts/build.sh (BUILD-PLAN.md Day 2)."
