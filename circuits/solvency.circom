pragma circom 2.0.0;

// SolvencyProof — prove `reserves >= sum(liabilities)` WITHOUT revealing
// any individual customer balance or the exact reserve figure.
//
// Private inputs : balances[N] (per-customer liabilities), reserves
// Public output  : solvent (1 if reserves >= total liabilities, else 0)
//
// The ZK is load-bearing: drop the proof and you expose every balance.
// This is the Stellar-native answer to post-FTX "prove you're not insolvent".
//
// Curve: compile with -p bls12381 to match the Soroban BLS12-381 verifier.
//   circom circuits/solvency.circom --r1cs --wasm --sym -p bls12381 -l node_modules -o build

include "circomlib/circuits/comparators.circom";
include "circomlib/circuits/bitify.circom";

// N      = number of customer accounts in this attestation batch
// nBits  = bit-width of each balance / reserves (range bound; 64 => up to ~1.8e19 stroops)
template Solvency(N, nBits) {
    signal input  balances[N];   // private
    signal input  reserves;      // private
    signal output solvent;       // public

    // 1) Range-check every private input so a malicious prover cannot smuggle
    //    a field-overflow "negative" balance that wraps the sum. This is the
    //    soundness-critical step — without it the comparator can be fooled.
    component rcB[N];
    for (var i = 0; i < N; i++) {
        rcB[i] = Num2Bits(nBits);
        rcB[i].in <== balances[i];
    }
    component rcR = Num2Bits(nBits);
    rcR.in <== reserves;

    // 2) Sum the liabilities (linear combination — free in R1CS).
    var acc = 0;
    for (var i = 0; i < N; i++) { acc += balances[i]; }
    signal total;
    total <== acc;

    // 3) reserves >= total ?  Comparator width must cover N * 2^nBits.
    component ge = GreaterEqThan(nBits + 8);
    ge.in[0] <== reserves;
    ge.in[1] <== total;

    // 4) Public verdict. The on-chain contract checks this public signal == 1.
    solvent <== ge.out;
}

// 8 accounts, 64-bit balances. Bump N for larger batches (cost grows linearly).
component main = Solvency(8, 64);
