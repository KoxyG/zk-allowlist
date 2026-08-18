pragma circom 2.1.6;

include "./node_modules/circomlib/circuits/poseidon.circom";

template AnonymousAllowlistClaim(nLevels) {
    // --- PUBLIC INPUTS ---
    signal input merkleRoot;
    signal input nullifierHash;

    // --- PRIVATE INPUTS ---
    signal input identitySecret;
    signal input identityNullifier;
    signal input pathElements[nLevels];
    signal input pathIndices[nLevels]; 

    // 1. Calculate the Identity Leaf
    component leafHasher = Poseidon(2);
    leafHasher.inputs[0] <== identitySecret;
    leafHasher.inputs[1] <== identityNullifier;
    signal identityLeaf <== leafHasher.out;

    // 2. Calculate and verify the Nullifier Hash
    component nullifierHasher = Poseidon(1);
    nullifierHasher.inputs[0] <== identityNullifier;
    nullifierHash === nullifierHasher.out;

    // 3. Verify Merkle Tree Membership
    component hashers[nLevels];
    signal currentLevelHash[nLevels + 1];
    currentLevelHash[0] <== identityLeaf;

    for (var i = 0; i < nLevels; i++) {
        hashers[i] = Poseidon(2);

        // Conditional swapping using linear combinations
        hashers[i].inputs[0] <== currentLevelHash[i] + pathIndices[i] * (pathElements[i] - currentLevelHash[i]);
        hashers[i].inputs[1] <== pathElements[i] + pathIndices[i] * (currentLevelHash[i] - pathElements[i]);

        currentLevelHash[i + 1] <== hashers[i].out;
    }

    // 4. Enforce that the calculated root matches the public root
    merkleRoot === currentLevelHash[nLevels];
}

component main {public [merkleRoot, nullifierHash]} = AnonymousAllowlistClaim(20);