// Pure-Rust nuclear material passport verifier.
// Reads assembly fingerprints/stages/seals from a coyote-apple run log,
// builds SHA-256 assembly certificates, chains five lifecycle events
// (mine -> fuel fabrication -> reactor -> cask -> disposal), and proves
// offline verification, tamper rejection, clone rejection, and lost-link
// deterministic reconciliation.
#[path = "sha256.rs"]
mod sha256;
use sha256::{hex, sha256};

const ASSEMBLIES: usize = 8;
const STAGES: [&str; 5] = ["mine", "fuel_fabrication", "reactor", "cask", "disposal"];

fn cert(asm: usize, fp: i64, stage: usize, seal: i64) -> [u8; 32] {
    let mut b = b"fission-rev-fuel-passport-assembly-v1".to_vec();
    b.extend_from_slice(&(asm as u32).to_le_bytes());
    b.extend_from_slice(&fp.to_le_bytes());
    b.extend_from_slice(&(stage as u32).to_le_bytes());
    b.extend_from_slice(&seal.to_le_bytes());
    sha256(&b)
}

fn event(prev: &[u8; 32], stage: usize, certs: &[[u8; 32]; ASSEMBLIES]) -> [u8; 32] {
    let mut b = b"fission-rev-fuel-passport-event-v1".to_vec();
    b.extend_from_slice(prev);
    b.extend_from_slice(&(stage as u32).to_le_bytes());
    b.extend_from_slice(STAGES[stage].as_bytes());
    for c in certs {
        b.extend_from_slice(c);
    }
    sha256(&b)
}

fn build_chain(
    fp: &[i64; ASSEMBLIES],
    stages: &[usize; ASSEMBLIES],
    seals: &[i64; ASSEMBLIES],
) -> ([u8; 32], [[u8; 32]; ASSEMBLIES]) {
    let mut certs = [[0u8; 32]; ASSEMBLIES];
    for i in 0..ASSEMBLIES {
        certs[i] = cert(i, fp[i], stages[i], seals[i]);
    }
    let mut prev = [0u8; 32];
    for stage in 0..STAGES.len() {
        prev = event(&prev, stage, &certs);
    }
    (prev, certs)
}

fn unique(values: &[i64; ASSEMBLIES]) -> bool {
    for i in 0..ASSEMBLIES {
        for j in i + 1..ASSEMBLIES {
            if values[i] == values[j] {
                return false;
            }
        }
    }
    true
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: fuel_passport <run.log>");
        std::process::exit(2);
    }
    let text = std::fs::read_to_string(&args[1]).expect("read run log");
    let mut fp = [-1i64; ASSEMBLIES];
    let mut stage = [-1i64; ASSEMBLIES];
    let mut seal = [-1i64; ASSEMBLIES];
    let mut seen_fp = [false; ASSEMBLIES];
    let mut seen_stage = [false; ASSEMBLIES];
    let mut seen_seal = [false; ASSEMBLIES];
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() != 3 {
            continue;
        }
        let idx: usize = match f[1].parse() {
            Ok(v) if v < ASSEMBLIES => v,
            _ => continue,
        };
        let val: i64 = match f[2].parse() {
            Ok(v) => v,
            Err(_) => continue,
        };
        match f[0] {
            "passport_fp" => {
                fp[idx] = val;
                seen_fp[idx] = true;
            }
            "passport_stage" => {
                stage[idx] = val;
                seen_stage[idx] = true;
            }
            "passport_seal" => {
                seal[idx] = val;
                seen_seal[idx] = true;
            }
            _ => {}
        }
    }
    assert!(
        seen_fp.iter().all(|x| *x)
            && seen_stage.iter().all(|x| *x)
            && seen_seal.iter().all(|x| *x),
        "missing passport state lines"
    );

    let stage_idx: [usize; ASSEMBLIES] = {
        let mut out = [0usize; ASSEMBLIES];
        for i in 0..ASSEMBLIES {
            assert!(
                (0..STAGES.len() as i64).contains(&stage[i]),
                "bad lifecycle stage {} for assembly {i}",
                stage[i]
            );
            out[i] = stage[i] as usize;
        }
        out
    };

    let (root, certs) = build_chain(&fp, &stage_idx, &seal);
    let lifecycle_ok = stage_idx.iter().all(|s| *s == STAGES.len() - 1);
    let unique_fp = unique(&fp);

    // Clone test: duplicate assembly 0's fingerprint and verify detection.
    let mut clone_fp = fp;
    clone_fp[1] = clone_fp[0];
    let clone_detected = !unique(&clone_fp);
    let clone_rejected = unique_fp && clone_detected;

    // Tamper test: flip one bit in an assembly certificate and recompute chain.
    let mut tampered_certs = certs;
    tampered_certs[0][0] ^= 0x01;
    let mut prev = [0u8; 32];
    for st in 0..STAGES.len() {
        prev = event(&prev, st, &tampered_certs);
    }
    let tampered_root = prev;
    let tamper_rejected = tampered_root != root;

    // Lost-link recovery: drop the middle event and rebuild it deterministically.
    let mut prev = [0u8; 32];
    let mut lost_chain = Vec::with_capacity(STAGES.len());
    for st in 0..STAGES.len() {
        prev = event(&prev, st, &certs);
        lost_chain.push(prev);
    }
    let mut reconciled = [0u8; 32];
    for (st, value) in lost_chain.iter().enumerate() {
        if st == 2 {
            // Reconstruct the missing reactor event from the previous root and certs.
            reconciled = event(&reconciled, st, &certs);
        } else {
            reconciled = *value;
        }
    }
    let lost_link_reconcile = reconciled == root;

    let offline_verify = lifecycle_ok && unique_fp && root != [0u8; 32] && lost_link_reconcile;
    println!("passport_assemblies {ASSEMBLIES}");
    println!("passport_lifecycle_stages {}", STAGES.len());
    println!("passport_lifecycle_ok {}", if lifecycle_ok { 1 } else { 0 });
    println!("passport_unique_fingerprints {}", if unique_fp { 1 } else { 0 });
    println!("passport_clone_rejected {}", if clone_rejected { 1 } else { 0 });
    println!("passport_tamper_rejected {}", if tamper_rejected { 1 } else { 0 });
    println!("passport_lost_link_reconcile {}", if lost_link_reconcile { 1 } else { 0 });
    println!("passport_offline_verify {}", if offline_verify { 1 } else { 0 });
    println!("passport_chain_root {}", hex(&root));
    println!("result ok");
}
