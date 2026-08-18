# zk-allowlist

A zero-knowledge circuit for anonymous allowlist membership proofs, built with [circom](https://docs.circom.io/) and [snarkjs](https://github.com/iden3/snarkjs) (Groth16).

A prover demonstrates that they know a secret identity belonging to a Merkle tree of allowed identities — without revealing which leaf is theirs — while publishing a `nullifierHash` that lets a verifier detect and reject repeat claims from the same identity.

## How it works

The circuit (`allowlist.circom`) implements `AnonymousAllowlistClaim(nLevels)` with `nLevels = 20`:

**Public inputs**
- `merkleRoot` — root of the allowlist Merkle tree
- `nullifierHash` — `Poseidon(identityNullifier)`, published to prevent double-claiming

**Private inputs**
- `identitySecret`, `identityNullifier` — the prover's secret identity, hashed together as `Poseidon(identitySecret, identityNullifier)` to form the tree leaf
- `pathElements[20]`, `pathIndices[20]` — the Merkle proof (sibling hashes and left/right directions) from the identity leaf up to `merkleRoot`

The circuit constrains:
1. The identity leaf is correctly derived from the two secrets.
2. `nullifierHash` matches `Poseidon(identityNullifier)`.
3. Walking `pathElements`/`pathIndices` up from the identity leaf, using conditional swaps, reproduces `merkleRoot`.

If all three hold, the proof is valid — proving tree membership without revealing which leaf, or the underlying secrets.

## Prerequisites

- **circom** (v2.x) — the circuit compiler. Not distributed via npm; build from source:
  ```bash
  git clone https://github.com/iden3/circom.git
  cd circom
  cargo build --release
  cp target/release/circom ~/.cargo/bin/circom
  circom --version   # should print: circom compiler 2.x.x
  ```
  Requires a working Rust toolchain (`rustc`/`cargo`) whose target matches your machine's architecture. On Apple Silicon, if `cargo build` fails with `the 'cargo' binary ... is not applicable to the ... toolchain`, your default rustup toolchain is likely the Intel (`x86_64-apple-darwin`) build. Fix with:
  ```bash
  rustup toolchain install stable-aarch64-apple-darwin
  rustup default stable-aarch64-apple-darwin
  ```
- **Node.js** (v18+) and **npm**
- **snarkjs** — run via `npx snarkjs ...` (no global install needed, as long as `node_modules` is installed — see below)

## Setup

Install JS dependencies (`circomlib` for circuit includes, `circomlibjs` for the Poseidon JS implementation used to build test inputs):

```bash
npm install
```

## Usage

### 1. Compile the circuit

```bash
circom allowlist.circom --r1cs --wasm --sym
```

Produces:
- `allowlist.r1cs` — the rank-1 constraint system
- `allowlist.sym` — symbol/debug info
- `allowlist_js/` — the WASM witness calculator (`allowlist.wasm`, `generate_witness.js`, `witness_calculator.js`)

### 2. Build a test input

You need an `input.json` whose values actually satisfy the circuit's Poseidon constraints — arbitrary numbers won't work. Two generators are included:

**Option A — Rust (`rust_witness_gen/`)**, builds a realistic 20-level path with alternating left/right directions:
```bash
cd rust_witness_gen
cargo run
cd ..
# writes ../input.json
```

**Option B — Node**, a minimal all-zero-sibling path (quick smoke test):
```js
// save as gen_input.js and run with: node gen_input.js
const circomlibjs = require("circomlibjs");
const fs = require("fs");

async function main() {
  const poseidon = await circomlibjs.buildPoseidon();
  const F = poseidon.F;
  const nLevels = 20;
  const identitySecret = 12345n;
  const identityNullifier = 67890n;

  const identityLeaf = F.toObject(poseidon([identitySecret, identityNullifier]));
  const nullifierHash = F.toObject(poseidon([identityNullifier]));

  let currentHash = identityLeaf;
  for (let i = 0; i < nLevels; i++) currentHash = F.toObject(poseidon([currentHash, 0n]));

  fs.writeFileSync("input.json", JSON.stringify({
    merkleRoot: currentHash.toString(),
    nullifierHash: nullifierHash.toString(),
    identitySecret: identitySecret.toString(),
    identityNullifier: identityNullifier.toString(),
    pathElements: new Array(nLevels).fill("0"),
    pathIndices: new Array(nLevels).fill("0"),
  }, null, 2));
}
main();
```

For a real deployment, `input.json` should be built from your actual allowlist Merkle tree, not a generator.

### 3. Generate the witness

```bash
node allowlist_js/generate_witness.js allowlist_js/allowlist.wasm input.json witness.wtns
```

### 4. Trusted setup (Groth16)

Download a "powers of tau" file sized for the circuit's constraint count. This circuit compiles to ~11,300 constraints, which fits under 2^14 — so the `_14` ceremony file (~19MB) is sufficient (no need for the much larger `_16`, `_18`, etc. files):

```bash
curl -o powersOfTau28_hez_final_14.ptau \
  https://storage.googleapis.com/zkevm/ptau/powersOfTau28_hez_final_14.ptau
```

Phase 2 setup + a local contribution:

```bash
npx snarkjs groth16 setup allowlist.r1cs powersOfTau28_hez_final_14.ptau allowlist_0000.zkey
npx snarkjs zkey contribute allowlist_0000.zkey allowlist_final.zkey --name="1st Contributor" -v -e="some random text"
```

> **Note:** this single-contributor setup is fine for local development, but is **not a secure trusted setup**. Anyone who knows the randomness used (`-e` entropy) can forge proofs. Production use requires a real multi-party ceremony.

### 5. Prove

```bash
npx snarkjs groth16 prove allowlist_final.zkey witness.wtns proof.json public.json
```

Produces `proof.json` (the Groth16 proof) and `public.json` (the public signals: `merkleRoot`, `nullifierHash`).

### 6. Verify

```bash
npx snarkjs zkey export verificationkey allowlist_final.zkey verification_key.json
npx snarkjs groth16 verify verification_key.json public.json proof.json
```

A successful proof prints `snarkJS: OK!`.

> **Gotcha:** if you re-run `zkey contribute` on top of an existing `allowlist_0000.zkey`, it produces a *new* `allowlist_final.zkey` with fresh randomness — any previously exported `verification_key.json` will no longer match, and verification will fail with `Invalid proof`. Re-export the verification key after any new contribution.

## Project structure

```
allowlist.circom       # the circuit
rust_witness_gen/      # Rust tool to generate a realistic test input.json
node_modules/          # circomlib (circuit includes) + circomlibjs (JS Poseidon)
```

Build artifacts (`allowlist_js/`, `*.r1cs`, `*.sym`, `*.wtns`, `*.ptau`, `*.zkey`, and local test `input.json`/`proof.json`/`public.json`/`verification_key.json`) are gitignored — regenerate them with the steps above.
