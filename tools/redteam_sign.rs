// Pure-Rust repair signer and verifier for the red-team digital twin.
// Parses `repair_claim` lines from a coyote-apple run log, checks the claimed
// scan arithmetic, signs the canonical repair transcript with HMAC-SHA256,
// and proves tampering or inconsistent claims are rejected.
mod sha256;
mod keymaterial;
use sha256::{hex, sha256};
use std::collections::BTreeMap;

const DEMO_SEED: [u8; 32] = [
    0x66, 0x69, 0x73, 0x73, 0x69, 0x6f, 0x6e, 0x2d,
    0x72, 0x65, 0x76, 0x2d, 0x72, 0x65, 0x64, 0x74,
    0x65, 0x61, 0x6d, 0x2d, 0x64, 0x65, 0x6d, 0x6f,
    0x2d, 0x6b, 0x65, 0x79, 0x2d, 0x73, 0x64, 0x31,
];

fn derive_hmac_key(seed: &[u8; 32]) -> [u8; 32] {
    let mut buf = b"fission-rev-redteam-repair-hmac-key-v2".to_vec();
    buf.extend_from_slice(seed);
    sha256(&buf)
}

fn key_id(key: &[u8; 32]) -> [u8; 32] {
    let mut buf = b"fission-rev-redteam-repair-key-id-v1".to_vec();
    buf.extend_from_slice(key);
    sha256(&buf)
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&sha256(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let inner_hash = sha256(&inner);
    let mut outer = Vec::with_capacity(64 + 32);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

fn parse_claims(text: &str) -> Result<BTreeMap<String, i64>, String> {
    let mut claims = BTreeMap::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 3 && f[0] == "repair_claim" {
            let v: i64 = f[2]
                .parse()
                .map_err(|_| format!("bad repair_claim value in line: {line}"))?;
            claims.insert(f[1].to_string(), v);
        }
    }
    Ok(claims)
}

fn calc_chain(c: &BTreeMap<String, i64>) -> [u8; 32] {
    let keys = [
        "attack_paths_scanned",
        "worst_case_fault",
        "worst_case_zone",
        "worst_case_risk",
        "countermeasure_risk",
        "risk_reduction",
        "countermeasure_effective",
    ];
    let mut chain = sha256(b"fission-rev-redteam-repair-chain-v1");
    for k in keys {
        let mut buf = chain.to_vec();
        buf.extend_from_slice(format!("{k}={}\n", c.get(k).copied().unwrap_or(-1)).as_bytes());
        chain = sha256(&buf);
    }
    chain
}

fn canonical_transcript(c: &BTreeMap<String, i64>) -> Result<String, String> {
    let need = |k: &str| -> Result<i64, String> {
        c.get(k)
            .copied()
            .ok_or_else(|| format!("missing repair_claim {k}"))
    };
    let paths = need("attack_paths_scanned")?;
    let fault = need("worst_case_fault")?;
    let zone = need("worst_case_zone")?;
    let worst = need("worst_case_risk")?;
    let after = need("countermeasure_risk")?;
    let reduction = need("risk_reduction")?;
    let effective = need("countermeasure_effective")?;
    if paths < 16 {
        return Err(format!("attack scan too small: {paths}"));
    }
    if !(0..4).contains(&fault) || !(0..8).contains(&zone) {
        return Err(format!("worst path out of range: fault={fault} zone={zone}"));
    }
    if worst <= 0 || after < 0 {
        return Err(format!("invalid risk values: worst={worst} after={after}"));
    }
    if reduction != worst - after || reduction <= 0 {
        return Err(format!(
            "risk reduction does not match claim: worst={worst} after={after} reduction={reduction}"
        ));
    }
    if effective != 1 {
        return Err(format!("countermeasure not effective: {effective}"));
    }
    let chain = calc_chain(c);
    Ok(format!(
        "fission-rev-redteam-repair-v1|paths={paths}|fault={fault}|zone={zone}|worst={worst}|after={after}|reduction={reduction}|effective={effective}|chain={}\n",
        hex(&chain)
    ))
}

fn verify_tag(transcript: &str, tag: &[u8; 32], key: &[u8]) -> bool {
    hmac_sha256(key, transcript.as_bytes()) == *tag
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let parsed = keymaterial::parse_cli(&args[1..]).unwrap_or_else(|e| {
        eprintln!("redteam_sign: {e}");
        std::process::exit(2);
    });
    if parsed.positional.len() != 1 {
        eprintln!("usage: redteam_sign <run.log> [--demo-keys | --key-seed-file PATH]");
        std::process::exit(2);
    }
    if let Err(e) = keymaterial::reject_unused_key_file(&parsed.key, "redteam_sign") {
        eprintln!("{e}");
        std::process::exit(2);
    }
    let (seed, key_source) = keymaterial::resolve_seed(DEMO_SEED, &parsed.key).unwrap_or_else(|e| {
        eprintln!("redteam_sign: {e}");
        std::process::exit(1);
    });
    let key = derive_hmac_key(&seed);
    let text = std::fs::read_to_string(&parsed.positional[0]).expect("read run log");
    let claims = parse_claims(&text).unwrap_or_else(|e| {
        eprintln!("redteam_sign: {e}");
        std::process::exit(1);
    });
    let transcript = canonical_transcript(&claims).unwrap_or_else(|e| {
        eprintln!("redteam_sign: invalid repair: {e}");
        std::process::exit(1);
    });
    let tag = hmac_sha256(&key, transcript.as_bytes());
    let digest = sha256(transcript.as_bytes());
    let valid = verify_tag(&transcript, &tag, &key);

    // Tamper a single byte of the signed transcript and prove the tag fails.
    let mut tampered = transcript.clone().into_bytes();
    let idx = tampered.len() / 2;
    tampered[idx] ^= 1;
    let tampered_str = String::from_utf8_lossy(&tampered).into_owned();
    let tampered_rejected = !verify_tag(&tampered_str, &tag, &key);

    // Same-input replay: hash and sign twice with the same key in this run.
    let t2 = canonical_transcript(&claims).expect("recompute transcript");
    let tag2 = hmac_sha256(&key, t2.as_bytes());
    let replay_deterministic = transcript == t2 && tag == tag2;

    // Also prove an inconsistent claim set is rejected by validation and a
    // changed claim breaks the SHA-256 hash chain.
    let mut bad = claims.clone();
    if let Some(v) = bad.get_mut("risk_reduction") {
        *v -= 1;
    }
    let bad_rejected = canonical_transcript(&bad).is_err();
    let chain = calc_chain(&claims);
    let tampered_chain = calc_chain(&bad);
    let chain_ok = chain != tampered_chain;

    let get = |k: &str| claims.get(k).copied().unwrap_or(-1);
    println!("repair_paths_scanned {}", get("attack_paths_scanned"));
    println!("repair_worst_fault {}", get("worst_case_fault"));
    println!("repair_worst_zone {}", get("worst_case_zone"));
    println!("repair_worst_risk {}", get("worst_case_risk"));
    println!("repair_countermeasure_risk {}", get("countermeasure_risk"));
    println!("repair_risk_reduction {}", get("risk_reduction"));
    println!("repair_chain_sha256 {}", hex(&chain));
    println!("repair_key_source {key_source}");
    println!("repair_key_id {}", hex(&key_id(&key)));
    println!("repair_transcript_sha256 {}", hex(&digest));
    println!("repair_signature_hmac_sha256 {}", hex(&tag));
    println!(
        "repair_signature_valid {}",
        if valid { 1 } else { 0 }
    );
    println!(
        "repair_replay_deterministic {}",
        if replay_deterministic { 1 } else { 0 }
    );
    println!(
        "repair_tamper_rejected {}",
        if tampered_rejected && bad_rejected && chain_ok { 1 } else { 0 }
    );
    if !valid || !replay_deterministic || !tampered_rejected || !bad_rejected || !chain_ok {
        std::process::exit(1);
    }
    println!("result ok");
}
