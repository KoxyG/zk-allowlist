use poseidon_rs::{Fr, Poseidon};
use serde::Serialize;
use std::fs::File;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CircomInput {
    merkle_root: String,
    nullifier_hash: String,
    identity_secret: String,
    identity_nullifier: String,
    path_elements: Vec<String>,
    path_indices: Vec<u8>,
}

fn main() {
    let poseidon = Poseidon::new();

    // 1. Secret inputs (Strings containing valid field numbers)
    let identity_secret_str = "12345678901234567890";
    let identity_nullifier_str = "98765432109876543210";

    let secret_fr = Fr::from_str(identity_secret_str).unwrap();
    let nullifier_fr = Fr::from_str(identity_nullifier_str).unwrap();

    // 2. Compute public Nullifier Hash
    let nullifier_hash_fr = poseidon.hash(vec![nullifier_fr.clone()]).unwrap();

    // 3. Compute User Identity Leaf node
    let leaf_fr = poseidon.hash(vec![secret_fr.clone(), nullifier_fr.clone()]).unwrap();

    // 4. Build a mock 20-level path proof (simulate your tree)
    let mut path_elements = Vec::new();
    let mut path_indices = Vec::new();
    let mut current_hash = leaf_fr.clone();

    for i in 0..20 {
        let sibling_str = format!("5555555555555555{}", i);
        let sibling_fr = Fr::from_str(&sibling_str).unwrap();
        
        let direction = (i % 2) as u8; // Alternates left/right for testing
        
        path_elements.push(sibling_str);
        path_indices.push(direction);

        current_hash = if direction == 0 {
            poseidon.hash(vec![current_hash, sibling_fr]).unwrap()
        } else {
            poseidon.hash(vec![sibling_fr, current_hash]).unwrap()
        };
    }

    // 5. Package and write data out to file
    let input = CircomInput {
        merkle_root: current_hash.to_string(),
        nullifier_hash: nullifier_hash_fr.to_string(),
        identity_secret: identity_secret_str.to_string(),
        identity_nullifier: identity_nullifier_str.to_string(),
        path_elements,
        path_indices,
    };

    let file = File::create("../input.json").unwrap();
    serde_json::to_writer_pretty(file, &input).unwrap();

    println!("Success: Generated input.json in project root!");
}