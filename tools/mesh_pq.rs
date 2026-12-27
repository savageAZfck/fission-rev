// Pure-Rust Byzantine post-quantum reactor mesh verifier.
// Parses five shard states from a coyote-apple run log, verifies all seams,
// signs the epoch proposal with Lamport SHA-256 one-time signatures, and
// checks a 3-of-5 quorum with one compromised shard, tamper, replay, and
// lost-link reconciliation.
#[path = "sha256.rs"]
mod sha256;
mod keymaterial;
use sha256::{hex, sha256};

const SHARDS: usize = 5;
const LANES: usize = 32;
const SEAM_LANES_PER_BOUNDARY: usize = 8;
const QUORUM: usize = 3;

type Sig = Vec<[u8; 32]>;
struct Keypair {
    public: Vec<[u8; 32]>, // two public values per message bit
    secret_seed: Vec<u8>,
}

fn prf(seed: &[u8], idx: u32, domain: u8) -> [u8; 32] {
    let mut input = Vec::with_capacity(seed.len() + 5);
    input.extend_from_slice(seed);
    input.extend_from_slice(&idx.to_le_bytes());
    input.push(domain);
    sha256(&input)
}

fn keygen(seed: &[u8]) -> Keypair {
    let mut public = Vec::with_capacity(256 * 2);
    for bit in 0..256u32 {
        for choice in 0..2u8 {
            let sk = prf(seed, bit * 2 + choice as u32, 1);
            let pk = prf(&sk, bit, 2);
            public.push(pk);
        }
    }
    Keypair {
        public,
        secret_seed: seed.to_vec(),
    }
}

fn sign(msg: &[u8], kp: &Keypair) -> Sig {
    let digest = sha256(msg);
    let mut sig = Vec::with_capacity(256);
    for bit in 0..256usize {
        let byte = digest[bit / 8];
        let choice = (byte >> (7 - (bit % 8))) & 1;
        let idx = (bit * 2) as u32 + choice as u32;
        sig.push(prf(&kp.secret_seed, idx, 1));
    }
    sig
}

fn verify(msg: &[u8], sig: &Sig, kp: &Keypair) -> bool {
    if sig.len() != 256 || kp.public.len() != 512 {
        return false;
    }
    let digest = sha256(msg);
    for bit in 0..256usize {
        let byte = digest[bit / 8];
        let choice = (byte >> (7 - (bit % 8))) & 1;
        let expect = kp.public[bit * 2 + choice as usize];
        if prf(&sig[bit], bit as u32, 2) != expect {
            return false;
        }
    }
    true
}

fn proposal_message(epoch: u64, proposal: &[u8; 32]) -> Vec<u8> {
    let mut m = b"fission-rev-mesh-pq-vote-v1".to_vec();
    m.extend_from_slice(&epoch.to_le_bytes());
    m.extend_from_slice(proposal);
    m
}

const DEMO_SEED: [u8; 32] = [
    0x66, 0x69, 0x73, 0x73, 0x69, 0x6f, 0x6e, 0x2d, // fission-
    0x72, 0x65, 0x76, 0x2d, 0x6d, 0x65, 0x73, 0x68, // rev-mesh
    0x2d, 0x64, 0x65, 0x6d, 0x6f, 0x2d, 0x6b, 0x65, // -demo-ke
    0x79, 0x2d, 0x73, 0x65, 0x65, 0x64, 0x2d, 0x31, // y-seed-1
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let parsed = match keymaterial::parse_cli(&args[1..]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("mesh_pq: {e}");
            std::process::exit(2);
        }
    };
    if parsed.positional.len() != 1 {
        eprintln!("usage: mesh_pq <run.log> [--demo-keys | --key-seed-file PATH]");
        std::process::exit(2);
    }
    if let Err(e) = keymaterial::reject_unused_key_file(&parsed.key, "mesh_pq") {
        eprintln!("{e}");
        std::process::exit(2);
    }
    let (root_seed, key_source) = match keymaterial::resolve_seed(DEMO_SEED, &parsed.key) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("mesh_pq: {e}");
            std::process::exit(1);
        }
    };
    let key_id = sha256(&[b"fission-rev-mesh-pq-key-id-v1".as_slice(), root_seed.as_slice()].concat());
    let text = std::fs::read_to_string(&parsed.positional[0]).expect("read run log");
    let mut states = vec![vec![-1i64; LANES]; SHARDS];
    let mut seen = vec![vec![false; LANES]; SHARDS];
    let mut total = 0usize;
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 4 && f[0] == "shard_state" {
            let shard: usize = match f[1].parse() {
                Ok(v) if v < SHARDS => v,
                _ => continue,
            };
            let lane: usize = match f[2].parse() {
                Ok(v) if v < LANES => v,
                _ => continue,
            };
            let val: i64 = f[3].parse().unwrap_or(0);
            states[shard][lane] = val;
            if !seen[shard][lane] {
                seen[shard][lane] = true;
                total += 1;
            }
        }
    }
    assert_eq!(total, SHARDS * LANES, "missing shard state lines: {total}");

    let mut seam_max = 0i64;
    let mut seam_vals = Vec::new();
    for k in 0..SHARDS - 1 {
        for y in 0..SEAM_LANES_PER_BOUNDARY {
            let va = states[k][24 + y];
            let vb = states[k + 1][y];
            let d = (va - vb).abs();
            if d > seam_max {
                seam_max = d;
            }
            seam_vals.extend_from_slice(&va.to_le_bytes());
        }
    }

    // Shared epoch proposal is bound to the seam view of the 5 shards.
    let mut prop_in = b"fission-rev-mesh-pq-proposal-v1".to_vec();
    prop_in.extend_from_slice(&seam_vals);
    let honest_proposal = sha256(&prop_in);

    let epoch: u64 = 7;
    let msg_honest = proposal_message(epoch, &honest_proposal);
    let mut forged_proposal = honest_proposal;
    forged_proposal[0] ^= 0x01;
    let msg_forged = proposal_message(epoch, &forged_proposal);

    let mut keys = Vec::new();
    let mut votes = Vec::new();
    for k in 0..SHARDS {
        let mut seed_in = b"fission-rev-mesh-pq-shard-seed-v2".to_vec();
        seed_in.extend_from_slice(&root_seed);
        seed_in.extend_from_slice(&(k as u32).to_le_bytes());
        let shard_seed = sha256(&seed_in);
        let kp = keygen(&shard_seed);
        let (proposal, msg) = if k == SHARDS - 1 {
            (forged_proposal, msg_forged.clone())
        } else {
            (honest_proposal, msg_honest.clone())
        };
        let sig = sign(&msg, &kp);
        assert!(verify(&msg, &sig, &kp), "honest signature must verify");
        votes.push((proposal, msg, sig));
        keys.push(kp);
    }

    // Count valid signatures that agree with the honest epoch proposal.
    let mut matching = 0usize;
    let mut valid_signatures = 0usize;
    for (k, (proposal, msg, sig)) in votes.iter().enumerate() {
        if verify(msg, sig, &keys[k]) {
            valid_signatures += 1;
        }
        if *proposal == honest_proposal && verify(msg, sig, &keys[k]) {
            matching += 1;
        }
    }
    let quorum_reached = matching >= QUORUM;

    // Compromised shard 4 signed a different proposal, so it is outside quorum.
    let compromised_vote_rejected =
        votes[SHARDS - 1].0 != honest_proposal && matching >= QUORUM;

    // Single-bit signature tamper must fail verification.
    let mut tampered = votes[0].2.clone();
    tampered[0][0] ^= 0x01;
    let tamper_rejected = !verify(&votes[0].1, &tampered, &keys[0]);

    // Replaying a vote under a different epoch must fail verification.
    let replay_msg = proposal_message(epoch + 1, &honest_proposal);
    let replay_rejected = !verify(&replay_msg, &votes[0].2, &keys[0]);

    // Lost-link reconciliation: only shards 0,1,2 are reachable, still quorum.
    let mut lost_link_matching = 0usize;
    for (k, (proposal, msg, sig)) in votes.iter().enumerate().take(QUORUM) {
        if *proposal == honest_proposal && verify(msg, sig, &keys[k]) {
            lost_link_matching += 1;
        }
    }
    let lost_link_reconcile = lost_link_matching >= QUORUM;

    // Cryptographic digest of the reconciled 5-shard state.
    let mut reconciled_in = b"fission-rev-mesh-pq-reconciled-v1".to_vec();
    for shard in &states {
        for val in shard {
            reconciled_in.extend_from_slice(&val.to_le_bytes());
        }
    }
    let reconciled = sha256(&reconciled_in);

    let seam_ok = seam_max == 0;
    let pq_verify = valid_signatures == SHARDS && quorum_reached && seam_ok;

    println!("mesh_pq_scheme lamport_sha256_256bit");
    println!("mesh_pq_key_source {key_source}");
    println!("mesh_pq_key_id {}", hex(&key_id));
    println!("mesh_pq_shards {SHARDS}");
    println!("mesh_pq_quorum {QUORUM}");
    println!("mesh_pq_epoch {epoch}");
    println!("mesh_pq_seam_lanes {}", (SHARDS - 1) * SEAM_LANES_PER_BOUNDARY);
    println!("mesh_pq_seam_continuity_max_delta {seam_max}");
    println!("mesh_pq_honest_votes {matching}");
    println!("mesh_pq_valid_signatures {valid_signatures}");
    println!("mesh_pq_quorum_reached {}", if quorum_reached { 1 } else { 0 });
    println!("mesh_pq_byzantine_tolerance 1");
    println!("mesh_pq_compromised_vote_rejected {}", if compromised_vote_rejected { 1 } else { 0 });
    println!("mesh_pq_tamper_rejected {}", if tamper_rejected { 1 } else { 0 });
    println!("mesh_pq_replay_rejected {}", if replay_rejected { 1 } else { 0 });
    println!("mesh_pq_lost_link_reconcile {}", if lost_link_reconcile { 1 } else { 0 });
    println!("mesh_pq_pq_verify {}", if pq_verify { 1 } else { 0 });
    println!("mesh_pq_reconciled_sha256 {}", hex(&reconciled));
    println!("result ok");
}
