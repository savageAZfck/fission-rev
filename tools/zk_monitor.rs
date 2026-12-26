// Pure-Rust zero-knowledge live core monitor proof of knowledge.
// Non-interactive Schnorr / Fiat-Shamir over a 64-bit safe-prime subgroup,
// with SHA-256 challenge hashing and u128 modular arithmetic.
mod sha256;
use sha256::{hex as hex_bytes, sha256};

const P: u64 = 18_446_744_073_709_550_147; // safe prime
const Q: u64 = 9_223_372_036_854_775_073; // (P - 1) / 2, prime subgroup order
const G: u64 = 4; // generator of the order-Q subgroup (2^2 mod P)

fn mul_mod(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

fn pow_mod(a: u64, mut e: u64) -> u64 {
    let mut r: u128 = 1;
    let mut b = a as u128;
    let p = P as u128;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r as u64
}

fn hash_name(domain: &[u8], data: &[u8]) -> u64 {
    let mut buf = Vec::with_capacity(domain.len() + data.len());
    buf.extend_from_slice(domain);
    buf.extend_from_slice(data);
    let h = sha256(&buf);
    let mut v = [0u8; 16];
    v.copy_from_slice(&h[..16]);
    (u128::from_le_bytes(v) % Q as u128) as u64
}

fn scalar(domain: &[u8], data: &[u8]) -> u64 {
    1 + hash_name(domain, data) % (Q - 1)
}

fn derive_secret(seed: &str) -> u64 {
    scalar(b"fission-rev-zk-secret-v1", seed.as_bytes())
}

fn derive_nonce(secret: u64, message: &str) -> u64 {
    let mut buf = Vec::new();
    buf.extend_from_slice(&secret.to_le_bytes());
    buf.extend_from_slice(message.as_bytes());
    scalar(b"fission-rev-zk-nonce-v1", &buf)
}

fn challenge(y: u64, r: u64, message: &str) -> u64 {
    let mut buf = Vec::new();
    buf.extend_from_slice(&y.to_le_bytes());
    buf.extend_from_slice(&r.to_le_bytes());
    buf.extend_from_slice(message.as_bytes());
    hash_name(b"fission-rev-zk-challenge-v1", &buf)
}

struct Proof {
    y: u64,
    r: u64,
    s: u64,
    c: u64,
}

fn prove(secret: u64, message: &str) -> Proof {
    let y = pow_mod(G, secret);
    let k = derive_nonce(secret, message);
    let r = pow_mod(G, k);
    let c = challenge(y, r, message);
    // s = (k + c * x) mod Q, using u128 for the product.
    let s = ((k as u128 + (c as u128 * secret as u128)) % Q as u128) as u64;
    Proof { y, r, s, c }
}

fn verify(y: u64, message: &str, r: u64, s: u64) -> bool {
    if y == 0 || y >= P || r == 0 || r >= P || s >= Q {
        return false;
    }
    let c = challenge(y, r, message);
    let lhs = pow_mod(G, s);
    let rhs = mul_mod(r, pow_mod(y, c));
    lhs == rhs
}

fn verify_with_challenge(y: u64, r: u64, s: u64, c: u64) -> bool {
    if y == 0 || y >= P || r == 0 || r >= P || s >= Q {
        return false;
    }
    let lhs = pow_mod(G, s);
    let rhs = mul_mod(r, pow_mod(y, c));
    lhs == rhs
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: zk_monitor <secret-seed> <message>");
        std::process::exit(2);
    }
    let seed = &args[1];
    let message = &args[2];
    let secret = derive_secret(seed);
    let proof = prove(secret, message);
    let proof2 = prove(secret, message);

    let valid = verify(proof.y, message, proof.r, proof.s);
    let wrong_key = pow_mod(G, secret.wrapping_add(1) % (Q - 1) + 1);
    let wrong_key_rejected = !verify(wrong_key, message, proof.r, proof.s);
    let tampered_challenge = proof.c ^ 1;
    let tampered_challenge_rejected = !verify_with_challenge(proof.y, proof.r, proof.s, tampered_challenge);
    let tampered_response = (proof.s + 1) % Q;
    let tampered_response_rejected = !verify(proof.y, message, proof.r, tampered_response);
    let wrong_message_rejected = !verify(proof.y, "wrong-monitor-round", proof.r, proof.s);
    let deterministic = proof.y == proof2.y
        && proof.r == proof2.r
        && proof.c == proof2.c
        && proof.s == proof2.s;

    // Public transcript contains only public group elements, challenge, response,
    // and verdicts. The secret seed and scalar must never appear.
    let mut transcript = String::new();
    transcript.push_str("zk_scheme schnorr_fiat_shamir_sha256\n");
    transcript.push_str("zk_group safe_prime_64\n");
    transcript.push_str(&format!("zk_order_bits {}\n", 64 - Q.leading_zeros()));
    transcript.push_str(&format!("zk_generator {G}\n"));
    transcript.push_str(&format!("zk_prime {P}\n"));
    transcript.push_str(&format!("zk_public_y {}\n", proof.y));
    transcript.push_str(&format!("zk_commitment {}\n", proof.r));
    transcript.push_str(&format!("zk_challenge {}\n", proof.c));
    transcript.push_str(&format!("zk_response {}\n", proof.s));
    let transcript_digest = hex_bytes(&sha256(transcript.as_bytes()));
    transcript.push_str(&format!("zk_transcript_sha256 {transcript_digest}\n"));
    transcript.push_str(&format!("zk_valid_proof {}\n", if valid { 1 } else { 0 }));
    transcript.push_str(&format!(
        "zk_wrong_key_reject {}\n",
        if wrong_key_rejected { 1 } else { 0 }
    ));
    transcript.push_str(&format!(
        "zk_tampered_challenge_reject {}\n",
        if tampered_challenge_rejected { 1 } else { 0 }
    ));
    transcript.push_str(&format!(
        "zk_tampered_response_reject {}\n",
        if tampered_response_rejected { 1 } else { 0 }
    ));
    transcript.push_str(&format!(
        "zk_wrong_message_reject {}\n",
        if wrong_message_rejected { 1 } else { 0 }
    ));
    transcript.push_str(&format!(
        "zk_replay_deterministic {}\n",
        if deterministic { 1 } else { 0 }
    ));

    let secret_leaked = transcript.contains(seed)
        || transcript.contains(&secret.to_string())
        || transcript.contains(&hex_bytes(&secret.to_le_bytes()));
    transcript.push_str(&format!(
        "zk_secret_in_transcript {}\n",
        if secret_leaked { 1 } else { 0 }
    ));
    let ok = valid
        && wrong_key_rejected
        && tampered_challenge_rejected
        && tampered_response_rejected
        && wrong_message_rejected
        && deterministic
        && !secret_leaked;
    transcript.push_str(&format!("result {}\n", if ok { "ok" } else { "fail" }));
    print!("{transcript}");
    if !ok {
        std::process::exit(1);
    }
}
