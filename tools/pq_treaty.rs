// fission-rev post-quantum treaty tool (pure Rust, std only).
// Real Lamport one-time signatures with SHA-256 (hash-based, post-quantum),
// one-time key-use enforcement, and an offline dismantlement event hash chain.
// Public outputs contain only hashes, counts, and verdicts; secret preimages
// and the reference template never appear in public output.
mod sha256;
mod keymaterial;
use sha256::{hex, sha256};

const PK_MAGIC: &str = "FISSION-PQ-LAMPORT-SHA256-PK-V1";
const SK_MAGIC: &str = "FISSION-PQ-LAMPORT-SHA256-SK-V1";
const SIG_MAGIC: &str = "FISSION-PQ-LAMPORT-SHA256-SIG-V1";
const CHAIN_MAGIC: &str = "FISSION-PQ-DISMANTLEMENT-CHAIN-V1";
const BITS: usize = 256;

fn domain(parts: &[&[u8]]) -> [u8; 32] {
    let mut v = Vec::new();
    for p in parts {
        v.extend_from_slice(p);
    }
    sha256(&v)
}

fn parse_hex32(s: &str) -> [u8; 32] {
    let b = s.as_bytes();
    assert!(b.len() == 64, "expected 64 hex chars");
    let mut out = [0u8; 32];
    for i in 0..32 {
        let hi = (b[2 * i] as char).to_digit(16).expect("hex") as u8;
        let lo = (b[2 * i + 1] as char).to_digit(16).expect("hex") as u8;
        out[i] = (hi << 4) | lo;
    }
    out
}

fn write_secret(path: &str, text: &str) {
    std::fs::write(path, text).expect("write secret key");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
}

fn generate(seed: &[u8]) -> (Vec<[u8; 32]>, Vec<[u8; 32]>, Vec<[u8; 32]>, Vec<[u8; 32]>) {
    let mut sk0 = Vec::with_capacity(BITS);
    let mut sk1 = Vec::with_capacity(BITS);
    let mut pk0 = Vec::with_capacity(BITS);
    let mut pk1 = Vec::with_capacity(BITS);
    for i in 0..BITS {
        let ib = (i as u32).to_le_bytes();
        let s0 = domain(&[seed, b"|lamport-sk|", &ib, &[0]]);
        let s1 = domain(&[seed, b"|lamport-sk|", &ib, &[1]]);
        let p0 = domain(&[b"lamport-pk|", &s0]);
        let p1 = domain(&[b"lamport-pk|", &s1]);
        sk0.push(s0);
        sk1.push(s1);
        pk0.push(p0);
        pk1.push(p1);
    }
    (sk0, sk1, pk0, pk1)
}

fn pk_digest(pk0: &[[u8; 32]], pk1: &[[u8; 32]]) -> [u8; 32] {
    let mut v = Vec::new();
    v.extend_from_slice(b"fission-rev-lamport-pk-v1");
    for h in pk0 {
        v.extend_from_slice(h);
    }
    for h in pk1 {
        v.extend_from_slice(h);
    }
    sha256(&v)
}

fn message_digest(msg: &[u8]) -> [u8; 32] {
    domain(&[b"fission-rev-pq-message-v1", msg])
}

const DEMO_SEED: [u8; 32] = [
    0x66, 0x69, 0x73, 0x73, 0x69, 0x6f, 0x6e, 0x2d, // fission-
    0x72, 0x65, 0x76, 0x2d, 0x70, 0x71, 0x2d, 0x64, // rev-pq-d
    0x65, 0x6d, 0x6f, 0x2d, 0x6b, 0x65, 0x79, 0x2d, // emo-key-
    0x73, 0x65, 0x65, 0x64, 0x2d, 0x30, 0x31, 0x21, // seed-01!
];

fn keygen(seed: &[u8; 32], source: &str, prefix: &str) {
    let seed_sha = sha256(seed);
    let (sk0, sk1, pk0, pk1) = generate(seed);
    let pk_sha = pk_digest(&pk0, &pk1);
    let mut pk = String::new();
    pk.push_str(PK_MAGIC);
    pk.push('\n');
    pk.push_str(&format!("pk_sha256 {}\n", hex(&pk_sha)));
    for i in 0..BITS {
        pk.push_str(&format!("pk0 {i} {}\n", hex(&pk0[i])));
    }
    for i in 0..BITS {
        pk.push_str(&format!("pk1 {i} {}\n", hex(&pk1[i])));
    }
    let pk_path = format!("{prefix}.pk");
    std::fs::write(&pk_path, pk).expect("write pk");

    let mut sk = String::new();
    sk.push_str(SK_MAGIC);
    sk.push('\n');
    sk.push_str(&format!("seed_sha256 {}\n", hex(&seed_sha)));
    sk.push_str("used 0\n");
    for i in 0..BITS {
        sk.push_str(&format!("sk0 {i} {}\n", hex(&sk0[i])));
    }
    for i in 0..BITS {
        sk.push_str(&format!("sk1 {i} {}\n", hex(&sk1[i])));
    }
    let sk_path = format!("{prefix}.sk");
    write_secret(&sk_path, &sk);
    println!("pq_scheme lamport_sha256");
    println!("keygen_ok 1");
    println!("pk_lines {}", 2 + 2 * BITS);
    println!("pk_sha256 {}", hex(&pk_sha));
    println!("key_source {source}");
    println!("seed_sha256 {}", hex(&seed_sha));
    println!("pk_file {pk_path}");
    println!("sk_file {sk_path}");
}

fn load_pk(path: &str) -> Result<(Vec<[u8; 32]>, Vec<[u8; 32]>), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read pk: {e}"))?;
    let lines: Vec<&str> = text.lines().collect();
    if lines.first().copied() != Some(PK_MAGIC) {
        return Err("bad pk magic".into());
    }
    let mut pk0: Vec<Option<[u8; 32]>> = vec![None; BITS];
    let mut pk1: Vec<Option<[u8; 32]>> = vec![None; BITS];
    let mut declared = None;
    for line in lines.iter().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 2 && f[0] == "pk_sha256" {
            declared = Some(parse_hex32(f[1]));
        } else if f.len() == 3 && (f[0] == "pk0" || f[0] == "pk1") {
            let idx: usize = f[1].parse().map_err(|_| "pk index")?;
            if idx >= BITS {
                return Err("pk index out of range".into());
            }
            let h = parse_hex32(f[2]);
            if f[0] == "pk0" {
                pk0[idx] = Some(h);
            } else {
                pk1[idx] = Some(h);
            }
        }
    }
    let pk0: Vec<[u8; 32]> = pk0.into_iter().map(|x| x.ok_or("missing pk0")).collect::<Result<_, _>>()?;
    let pk1: Vec<[u8; 32]> = pk1.into_iter().map(|x| x.ok_or("missing pk1")).collect::<Result<_, _>>()?;
    if let Some(d) = declared {
        if d != pk_digest(&pk0, &pk1) {
            return Err("pk digest mismatch".into());
        }
    } else {
        return Err("missing pk_sha256".into());
    }
    Ok((pk0, pk1))
}

fn load_sk(path: &str) -> Result<(bool, Vec<[u8; 32]>, Vec<[u8; 32]>, Vec<String>), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read sk: {e}"))?;
    let lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
    if lines.first().map(|s| s.as_str()) != Some(SK_MAGIC) {
        return Err("bad sk magic".into());
    }
    let mut used = false;
    let mut sk0: Vec<Option<[u8; 32]>> = vec![None; BITS];
    let mut sk1: Vec<Option<[u8; 32]>> = vec![None; BITS];
    for line in lines.iter().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 2 && f[0] == "used" {
            used = f[1] != "0";
        } else if f.len() == 3 && (f[0] == "sk0" || f[0] == "sk1") {
            let idx: usize = f[1].parse().map_err(|_| "sk index")?;
            if idx >= BITS {
                return Err("sk index out of range".into());
            }
            let h = parse_hex32(f[2]);
            if f[0] == "sk0" {
                sk0[idx] = Some(h);
            } else {
                sk1[idx] = Some(h);
            }
        }
    }
    let sk0: Vec<[u8; 32]> = sk0.into_iter().map(|x| x.ok_or("missing sk0")).collect::<Result<_, _>>()?;
    let sk1: Vec<[u8; 32]> = sk1.into_iter().map(|x| x.ok_or("missing sk1")).collect::<Result<_, _>>()?;
    Ok((used, sk0, sk1, lines))
}

fn sign(sk_path: &str, message_path: &str, sig_path: &str) {
    let msg = std::fs::read(message_path).expect("read message");
    let digest = message_digest(&msg);
    let (used, sk0, sk1, mut lines) = load_sk(sk_path).unwrap_or_else(|e| {
        eprintln!("sign failed: {e}");
        std::process::exit(1);
    });
    if used {
        eprintln!("one-time key reuse rejected");
        std::process::exit(1);
    }
    let mut sig = String::new();
    sig.push_str(SIG_MAGIC);
    sig.push('\n');
    sig.push_str(&format!("msg_sha256 {}\n", hex(&digest)));
    for i in 0..BITS {
        let byte = digest[i / 8];
        let bit = (byte >> (7 - (i % 8))) & 1;
        let preimage = if bit == 0 { sk0[i] } else { sk1[i] };
        sig.push_str(&format!("sig {i} {}\n", hex(&preimage)));
    }
    std::fs::write(sig_path, &sig).expect("write signature");
    // Mark the one-time secret as used in place.
    for line in lines.iter_mut() {
        if line.starts_with("used ") {
            *line = "used 1".to_string();
        }
    }
    let mut updated = lines.join("\n");
    updated.push('\n');
    write_secret(sk_path, &updated);
    let sig_hash = sha256(sig.as_bytes());
    println!("sign_ok 1");
    println!("message_sha256 {}", hex(&digest));
    println!("sig_sha256 {}", hex(&sig_hash));
    println!("sig_bytes {}", sig.len());
}

fn verify(pk_path: &str, message_path: &str, sig_path: &str) -> bool {
    let msg = std::fs::read(message_path).expect("read message");
    let digest = message_digest(&msg);
    let pk = match load_pk(pk_path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("verify rejected: {e}");
            println!("verify 0");
            return false;
        }
    };
    let (pk0, pk1) = pk;
    let text = match std::fs::read_to_string(sig_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("verify rejected: read sig: {e}");
            println!("verify 0");
            return false;
        }
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.first().copied() != Some(SIG_MAGIC) {
        eprintln!("verify rejected: bad signature magic");
        println!("verify 0");
        return false;
    }
    let mut declared_msg: Option<[u8; 32]> = None;
    let mut sigs: Vec<Option<[u8; 32]>> = vec![None; BITS];
    for line in lines.iter().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 2 && f[0] == "msg_sha256" {
            declared_msg = Some(parse_hex32(f[1]));
        } else if f.len() == 3 && f[0] == "sig" {
            let idx: usize = f[1].parse().unwrap_or(usize::MAX);
            if idx < BITS {
                sigs[idx] = Some(parse_hex32(f[2]));
            }
        }
    }
    if declared_msg != Some(digest) {
        eprintln!("verify rejected: message digest mismatch");
        println!("verify 0");
        return false;
    }
    for (i, s) in sigs.iter().enumerate() {
        let Some(sig) = s else {
            eprintln!("verify rejected: missing signature bit {i}");
            println!("verify 0");
            return false;
        };
        let candidate = domain(&[b"lamport-pk|", sig]);
        let bit = (digest[i / 8] >> (7 - (i % 8))) & 1;
        let expected = if bit == 0 { pk0[i] } else { pk1[i] };
        if candidate != expected {
            eprintln!("verify rejected: signature bit {i} mismatch");
            println!("verify 0");
            return false;
        }
    }
    let ok = declared_msg == Some(digest);
    println!("verify {}", if ok { 1 } else { 0 });
    println!("message_sha256 {}", hex(&digest));
    println!("pq_scheme lamport_sha256");
    println!("offline_verify {}", if ok { 1 } else { 0 });
    ok
}

fn chain_hash(prev: &[u8; 32], event: &str) -> [u8; 32] {
    let mut v = Vec::new();
    v.extend_from_slice(prev);
    v.extend_from_slice(b"|event|");
    v.extend_from_slice(event.as_bytes());
    sha256(&v)
}

fn chain_build(out_path: &str) {
    let events = [
        "event 0 seq=0;time=2026-01-01T00:00:00Z;cask=17;seal=1;neutron_sha=81a4;gamma_sha=5b2c;dp_epsilon=0.5",
        "event 1 seq=1;time=2026-01-01T00:10:00Z;cask=17;seal=1;neutron_sha=81a4;gamma_sha=5b2c;dp_epsilon=0.5",
        "event 2 seq=2;time=2026-01-01T00:20:00Z;cask=17;seal=1;neutron_sha=81a4;gamma_sha=5b2c;dp_epsilon=0.5",
    ];
    let mut prev = [0u8; 32];
    let mut text = String::new();
    text.push_str(CHAIN_MAGIC);
    text.push('\n');
    for ev in events {
        text.push_str(ev);
        text.push('\n');
        let h = chain_hash(&prev, ev);
        text.push_str(&format!("hash {}\n", hex(&h)));
        prev = h;
    }
    text.push_str(&format!("head {}\n", hex(&prev)));
    std::fs::write(out_path, text).expect("write chain");
    println!("chain_events 3");
    println!("chain_head {}", hex(&prev));
    println!("chain_build_ok 1");
}

fn chain_verify(path: &str) -> bool {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("chain verify rejected: {e}");
            println!("chain_verify 0");
            return false;
        }
    };
    let lines: Vec<&str> = text.lines().collect();
    if lines.first().copied() != Some(CHAIN_MAGIC) {
        eprintln!("chain verify rejected: bad magic");
        println!("chain_verify 0");
        return false;
    }
    let mut prev = [0u8; 32];
    let mut events = 0usize;
    let mut pending_event: Option<String> = None;
    let mut head: Option<String> = None;
    for line in lines.iter().skip(1) {
        if line.starts_with("event ") {
            pending_event = Some((*line).to_string());
            events += 1;
        } else if let Some(rest) = line.strip_prefix("hash ") {
            let Some(ev) = pending_event.take() else {
                eprintln!("chain verify rejected: hash without event");
                println!("chain_verify 0");
                return false;
            };
            let h = chain_hash(&prev, &ev);
            if rest.trim() != hex(&h) {
                eprintln!("chain verify rejected: hash mismatch");
                println!("chain_verify 0");
                return false;
            }
            prev = h;
        } else if let Some(rest) = line.strip_prefix("head ") {
            head = Some(rest.trim().to_string());
        }
    }
    let ok = events == 3 && pending_event.is_none() && head.as_deref() == Some(hex(&prev).as_str());
    if !ok {
        eprintln!("chain verify rejected: head/events mismatch");
    }
    println!("chain_events {events}");
    println!("chain_head {}", hex(&prev));
    println!("chain_verify {}", if ok { 1 } else { 0 });
    println!("offline_verify {}", if ok { 1 } else { 0 });
    ok
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let parsed = match keymaterial::parse_cli(&args[1..]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pq_treaty: {e}");
            std::process::exit(2);
        }
    };
    let pos = &parsed.positional;
    if pos.is_empty() {
        eprintln!("usage: pq_treaty <keygen|sign|verify|chain> ...");
        std::process::exit(2);
    }
    let no_key_flags = |cmd: &str| -> bool {
        if parsed.key.demo_keys || parsed.key.seed_file.is_some() || parsed.key.key_file.is_some() {
            eprintln!("pq_treaty {cmd}: key flags only apply to keygen");
            return false;
        }
        true
    };
    match pos[0].as_str() {
        "keygen" => {
            if pos.len() != 2 {
                eprintln!("usage: pq_treaty keygen <out_prefix> [--demo-keys | --key-seed-file PATH]");
                std::process::exit(2);
            }
            if let Err(e) = keymaterial::reject_unused_key_file(&parsed.key, "pq_treaty keygen") {
                eprintln!("{e}");
                std::process::exit(2);
            }
            let (seed, source) = match keymaterial::resolve_seed(DEMO_SEED, &parsed.key) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("pq_treaty keygen: {e}");
                    std::process::exit(1);
                }
            };
            keygen(&seed, source, &pos[1]);
        }
        "sign" => {
            if pos.len() != 4 || !no_key_flags("sign") {
                eprintln!("usage: pq_treaty sign <sk_file> <message_file> <sig_file>");
                std::process::exit(2);
            }
            sign(&pos[1], &pos[2], &pos[3]);
        }
        "verify" => {
            if pos.len() != 4 || !no_key_flags("verify") {
                eprintln!("usage: pq_treaty verify <pk_file> <message_file> <sig_file>");
                std::process::exit(2);
            }
            if !verify(&pos[1], &pos[2], &pos[3]) {
                std::process::exit(1);
            }
        }
        "chain" => {
            if !no_key_flags("chain") {
                std::process::exit(2);
            }
            if pos.len() == 3 && pos[1] == "build" {
                chain_build(&pos[2]);
            } else if pos.len() == 3 && pos[1] == "verify" {
                if !chain_verify(&pos[2]) {
                    std::process::exit(1);
                }
            } else {
                eprintln!("usage: pq_treaty chain build <file> | chain verify <file>");
                std::process::exit(2);
            }
        }
        _ => {
            eprintln!("unknown command");
            std::process::exit(2);
        }
    }
}
