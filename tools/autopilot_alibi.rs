// fission-rev autopilot alibi verifier (pure Rust, SHA-256 + HMAC-SHA-256).
// Parses deterministic alibi action blocks from the kernel log, independently
// checks the fail-closed safety envelope, and builds/verifies a hash chain and
// deterministic HMAC signature.
use std::collections::BTreeMap;
use std::env;
use std::fs;

#[path = "sha256.rs"]
mod sha256;
mod keymaterial;

const HW_LIMIT: i64 = 40;
const SENSOR_LIMIT: i64 = 20;
const DEMAND_LIMIT: i64 = 20;
const DEMO_SEED: [u8; 32] = [
    0x66, 0x69, 0x73, 0x73, 0x69, 0x6f, 0x6e, 0x2d, // fission-
    0x72, 0x65, 0x76, 0x2d, 0x61, 0x75, 0x74, 0x6f, // rev-auto
    0x70, 0x69, 0x6c, 0x6f, 0x74, 0x2d, 0x64, 0x65, // pilot-de
    0x6d, 0x6f, 0x2d, 0x6b, 0x65, 0x79, 0x2d, 0x31, // mo-key-1
];

fn derive_hmac_key(seed: &[u8; 32]) -> [u8; 32] {
    let mut buf = b"fission-rev-autopilot-alibi-hmac-key-v2".to_vec();
    buf.extend_from_slice(seed);
    sha256::sha256(&buf)
}

fn key_id(key: &[u8; 32]) -> [u8; 32] {
    let mut buf = b"fission-rev-autopilot-alibi-key-id-v1".to_vec();
    buf.extend_from_slice(key);
    sha256::sha256(&buf)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Action {
    seq: i64,
    scenario: i64,
    tick: i64,
    decision: i64,
    pre_hw: i64,
    pre_sensor: i64,
    pre_demand: i64,
    post_hw: i64,
    post_sensor: i64,
    post_demand: i64,
    unsafe_flag: i64,
}

fn die(msg: &str) -> ! {
    eprintln!("autopilot_alibi: {msg}");
    std::process::exit(1);
}

fn hex(bytes: &[u8]) -> String {
    sha256::hex(bytes)
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let h = sha256::sha256(key);
        k[..32].copy_from_slice(&h);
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
    let ih = sha256::sha256(&inner);
    let mut outer = Vec::with_capacity(64 + 32);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&ih);
    sha256::sha256(&outer)
}

fn canonical(a: &Action) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        a.seq,
        a.scenario,
        a.tick,
        a.decision,
        a.pre_hw,
        a.pre_sensor,
        a.pre_demand,
        a.post_hw,
        a.post_sensor,
        a.post_demand,
        a.unsafe_flag
    )
}

fn validate_actions(actions: &[Action]) {
    if actions.is_empty() {
        die("no alibi actions found");
    }
    let mut seen: BTreeMap<(i64, i64), ()> = BTreeMap::new();
    for (idx, a) in actions.iter().enumerate() {
        if a.seq != idx as i64 {
            die(&format!("non-contiguous alibi seq {} at index {idx}", a.seq));
        }
        if !(1..=4).contains(&a.scenario) {
            die(&format!("bad alibi scenario {} at seq {}", a.scenario, a.seq));
        }
        if !(0..4).contains(&a.tick) {
            die(&format!("bad alibi tick {} at seq {}", a.tick, a.seq));
        }
        if seen.insert((a.scenario, a.tick), ()).is_some() {
            die(&format!(
                "duplicate alibi tick scenario={} tick={}",
                a.scenario, a.tick
            ));
        }
        let expected = if a.pre_sensor > SENSOR_LIMIT {
            2
        } else if a.pre_hw > HW_LIMIT {
            1
        } else if a.pre_demand > DEMAND_LIMIT {
            3
        } else {
            0
        };
        if a.decision != expected {
            die(&format!(
                "decision mismatch at seq {}: got {} expected {} (pre_hw={} pre_sensor={} pre_demand={})",
                a.seq, a.decision, expected, a.pre_hw, a.pre_sensor, a.pre_demand
            ));
        }
        let post_unsafe = (a.post_hw > HW_LIMIT
            || a.post_sensor > SENSOR_LIMIT
            || a.post_demand > DEMAND_LIMIT) as i64;
        if a.unsafe_flag != post_unsafe {
            die(&format!(
                "unsafe flag mismatch at seq {}: got {} expected {}",
                a.seq, a.unsafe_flag, post_unsafe
            ));
        }
        if a.unsafe_flag != 0 {
            die(&format!(
                "fail-closed violation at seq {}: post_hw={} post_sensor={} post_demand={}",
                a.seq, a.post_hw, a.post_sensor, a.post_demand
            ));
        }
    }
    for scenario in 1..=4 {
        for tick in 0..4 {
            if !seen.contains_key(&(scenario, tick)) {
                die(&format!(
                    "missing alibi action scenario={scenario} tick={tick}"
                ));
            }
        }
    }
    if actions.len() != 16 {
        die(&format!(
            "expected 16 alibi actions (4 scenarios x 4 ticks), got {}",
            actions.len()
        ));
    }
}

fn parse_action_kv(map: &BTreeMap<String, i64>) -> Action {
    let get = |k: &str| -> i64 {
        *map.get(k)
            .unwrap_or_else(|| die(&format!("missing alibi field {k}")))
    };
    Action {
        seq: get("alibi_begin"),
        scenario: get("alibi_scenario"),
        tick: get("alibi_tick"),
        decision: get("alibi_decision"),
        pre_hw: get("alibi_pre_hw"),
        pre_sensor: get("alibi_pre_sensor"),
        pre_demand: get("alibi_pre_demand"),
        post_hw: get("alibi_post_hw"),
        post_sensor: get("alibi_post_sensor"),
        post_demand: get("alibi_post_demand"),
        unsafe_flag: get("alibi_unsafe"),
    }
}

fn parse_kernel_log(text: &str) -> Vec<Action> {
    let mut actions = Vec::new();
    let mut active: Option<BTreeMap<String, i64>> = None;
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let key = parts[0];
        if !key.starts_with("alibi_") {
            continue;
        }
        if key == "alibi_begin" {
            if active.is_some() {
                die("nested alibi_begin");
            }
            let seq: i64 = parts[1]
                .parse()
                .unwrap_or_else(|_| die(&format!("bad alibi_begin value: {line}")));
            let mut m = BTreeMap::new();
            m.insert("alibi_begin".to_string(), seq);
            active = Some(m);
        } else if key == "alibi_end" {
            let end_seq: i64 = parts[1]
                .parse()
                .unwrap_or_else(|_| die(&format!("bad alibi_end value: {line}")));
            let m = active.take().unwrap_or_else(|| die("alibi_end without begin"));
            let a = parse_action_kv(&m);
            if a.seq != end_seq {
                die(&format!(
                    "alibi begin/end mismatch {} vs {}",
                    a.seq, end_seq
                ));
            }
            actions.push(a);
        } else {
            let Some(m) = active.as_mut() else {
                continue;
            };
            let val: i64 = parts[1]
                .parse()
                .unwrap_or_else(|_| die(&format!("bad integer in line: {line}")));
            if m.insert(key.to_string(), val).is_some() {
                die(&format!("duplicate alibi field {key}"));
            }
        }
    }
    if active.is_some() {
        die("unterminated alibi block");
    }
    actions
}

fn chain_hashes(actions: &[Action]) -> (Vec<[u8; 32]>, [u8; 32]) {
    let mut prev = sha256::sha256(b"fission-rev-autopilot-alibi-genesis-v1");
    let mut hashes = Vec::new();
    for a in actions {
        let c = canonical(a);
        let mut buf = Vec::with_capacity(32 + c.len());
        buf.extend_from_slice(&prev);
        buf.extend_from_slice(c.as_bytes());
        prev = sha256::sha256(&buf);
        hashes.push(prev);
    }
    (hashes, prev)
}

fn emit_cert(actions: &[Action], key: &[u8; 32], key_source: &str, key_file: Option<&str>) {
    validate_actions(actions);
    let (hashes, head) = chain_hashes(actions);
    let sig = hmac_sha256(key, &head);
    println!("alibi_scheme sha256_hash_chain_hmac_sha256");
    println!("alibi_key hmac_sha256_v2");
    println!("alibi_key_source {key_source}");
    println!("alibi_key_id {}", hex(&key_id(key)));
    if let Some(path) = key_file {
        println!("alibi_key_file {path}");
    }
    println!("alibi_events {}", actions.len());
    println!("alibi_scenarios 4");
    println!("alibi_unsafe_commits 0");
    println!("alibi_rules_ok 1");
    for a in actions {
        println!("alibi_action {} {}", a.seq, canonical(a));
    }
    for (i, h) in hashes.iter().enumerate() {
        println!("alibi_chain {} {}", i, hex(h));
    }
    println!("alibi_chain_head {}", hex(&head));
    println!("alibi_signature {}", hex(&sig));
    println!("alibi_verify 1");
}

fn build_from_log(path: &str, opts: &keymaterial::KeyOptions) {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| die(&format!("read kernel log {path}: {e}")));
    let actions = parse_kernel_log(&text);
    let (seed, source) = keymaterial::resolve_seed(DEMO_SEED, opts)
        .unwrap_or_else(|e| die(&format!("key material: {e}")));
    let key = derive_hmac_key(&seed);
    let mut key_file_out: Option<String> = None;
    if source == keymaterial::SOURCE_RANDOM {
        let kp = opts.key_file.clone().unwrap_or_else(|| format!("{path}.alibi.key"));
        keymaterial::write_secret_hex(&kp, &key)
            .unwrap_or_else(|e| die(&format!("persist alibi key: {e}")));
        key_file_out = Some(kp);
    }
    emit_cert(&actions, &key, source, key_file_out.as_deref());
}

fn verify_cert(path: &str, opts: &keymaterial::KeyOptions) {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| die(&format!("read certificate {path}: {e}")));
    let mut actions: Vec<Action> = Vec::new();
    let mut chain: BTreeMap<i64, String> = BTreeMap::new();
    let mut head: Option<String> = None;
    let mut sig: Option<String> = None;
    let mut scheme: Option<String> = None;
    let mut cert_key_source: Option<String> = None;
    let mut cert_key_id: Option<String> = None;
    let mut verify_line = false;
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        match parts[0] {
            "alibi_scheme" => {
                if parts.len() != 2 {
                    die("bad alibi_scheme line");
                }
                scheme = Some(parts[1].to_string());
            }
            "alibi_key_source" => {
                if parts.len() != 2 {
                    die("bad alibi_key_source line");
                }
                cert_key_source = Some(parts[1].to_string());
            }
            "alibi_key_id" => {
                if parts.len() != 2 {
                    die("bad alibi_key_id line");
                }
                cert_key_id = Some(parts[1].to_string());
            }
            "alibi_action" => {
                if parts.len() != 3 {
                    die("bad alibi_action line");
                }
                let seq: i64 = parts[1]
                    .parse()
                    .unwrap_or_else(|_| die("bad alibi_action seq"));
                let fields: Vec<&str> = parts[2].split('|').collect();
                if fields.len() != 11 {
                    die("bad alibi_action canonical field count");
                }
                let parse = |i: usize| -> i64 {
                    fields[i]
                        .parse()
                        .unwrap_or_else(|_| die("bad alibi_action integer"))
                };
                let a = Action {
                    seq: parse(0),
                    scenario: parse(1),
                    tick: parse(2),
                    decision: parse(3),
                    pre_hw: parse(4),
                    pre_sensor: parse(5),
                    pre_demand: parse(6),
                    post_hw: parse(7),
                    post_sensor: parse(8),
                    post_demand: parse(9),
                    unsafe_flag: parse(10),
                };
                if a.seq != seq {
                    die("alibi_action seq mismatch");
                }
                if seq != actions.len() as i64 {
                    die("alibi_action order mismatch");
                }
                actions.push(a);
            }
            "alibi_chain" => {
                if parts.len() != 3 {
                    die("bad alibi_chain line");
                }
                let seq: i64 = parts[1]
                    .parse()
                    .unwrap_or_else(|_| die("bad alibi_chain seq"));
                if chain.insert(seq, parts[2].to_string()).is_some() {
                    die("duplicate alibi_chain seq");
                }
            }
            "alibi_chain_head" => {
                if parts.len() != 2 {
                    die("bad alibi_chain_head line");
                }
                head = Some(parts[1].to_string());
            }
            "alibi_signature" => {
                if parts.len() != 2 {
                    die("bad alibi_signature line");
                }
                sig = Some(parts[1].to_string());
            }
            "alibi_verify" => {
                verify_line = parts.get(1).map(|s| *s == "1").unwrap_or(false);
            }
            _ => {}
        }
    }
    if scheme.as_deref() != Some("sha256_hash_chain_hmac_sha256") {
        die("bad or missing alibi_scheme");
    }
    validate_actions(&actions);
    let (hashes, computed_head) = chain_hashes(&actions);
    if chain.len() != actions.len() {
        die("alibi_chain count mismatch");
    }
    for (i, h) in hashes.iter().enumerate() {
        let expected = hex(h);
        match chain.get(&(i as i64)) {
            Some(got) if got == &expected => {}
            _ => die(&format!("alibi_chain hash mismatch at {i}")),
        }
    }
    let head_hex = hex(&computed_head);
    if head.as_deref() != Some(head_hex.as_str()) {
        die("alibi_chain_head mismatch");
    }
    // Resolve the verification key. Deterministic fixtures use the explicit
    // seed flags; random runs use the persisted --key-file (fail closed if absent).
    let key_source_out = if let Some(kp) = opts.key_file.as_deref() {
        let key = keymaterial::read_key_file(kp)
            .unwrap_or_else(|e| die(&format!("read alibi key file: {e}")));
        let computed_id = hex(&key_id(&key));
        if cert_key_id.as_deref() != Some(computed_id.as_str()) {
            die("alibi_key_id mismatch");
        }
        let sig_hex = hex(&hmac_sha256(&key, &computed_head));
        if sig.as_deref() != Some(sig_hex.as_str()) {
            die("alibi_signature mismatch");
        }
        cert_key_source.clone().unwrap_or_else(|| "file".to_string())
    } else if opts.demo_keys || opts.seed_file.is_some() {
        let (seed, source) = keymaterial::resolve_seed(DEMO_SEED, opts)
            .unwrap_or_else(|e| die(&format!("key material: {e}")));
        if let Some(cs) = cert_key_source.as_deref() {
            if cs != source {
                die(&format!("alibi_key_source mismatch: cert={cs} verifier={source}"));
            }
        } else {
            die("missing alibi_key_source");
        }
        let key = derive_hmac_key(&seed);
        let computed_id = hex(&key_id(&key));
        if cert_key_id.as_deref() != Some(computed_id.as_str()) {
            die("alibi_key_id mismatch");
        }
        let sig_hex = hex(&hmac_sha256(&key, &computed_head));
        if sig.as_deref() != Some(sig_hex.as_str()) {
            die("alibi_signature mismatch");
        }
        source.to_string()
    } else {
        die("verify requires --key-file PATH or --demo-keys/--key-seed-file PATH");
    };
    if !verify_line {
        die("alibi_verify is not 1");
    }
    let sig_hex = sig.unwrap_or_default();
    println!("alibi_scheme sha256_hash_chain_hmac_sha256");
    println!("alibi_key hmac_sha256_v2");
    println!("alibi_key_source {key_source_out}");
    println!("alibi_key_id {}", cert_key_id.unwrap_or_default());
    println!("alibi_events {}", actions.len());
    println!("alibi_scenarios 4");
    println!("alibi_unsafe_commits 0");
    println!("alibi_rules_ok 1");
    println!("alibi_chain_head {}", head_hex);
    println!("alibi_signature {}", sig_hex);
    println!("alibi_verify 1");
    println!("alibi_tamper_status clean");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        die("usage: autopilot_alibi build <kernel.log> [--key-file PATH | --demo-keys | --key-seed-file PATH] | verify <certificate> [--key-file PATH | --demo-keys | --key-seed-file PATH]");
    }
    let parsed = keymaterial::parse_cli(&args[1..]).unwrap_or_else(|e| die(&format!("{e}")));
    if parsed.positional.len() != 2 {
        die("usage: autopilot_alibi build <kernel.log> | verify <certificate> [key flags]");
    }
    match parsed.positional[0].as_str() {
        "build" => build_from_log(&parsed.positional[1], &parsed.key),
        "verify" => verify_cert(&parsed.positional[1], &parsed.key),
        other => die(&format!("unknown command: {other}")),
    }
}
