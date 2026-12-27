// Shared pure-Rust key material handling for fission-rev proof tools.
// Default: fresh OS-CSPRNG seed from /dev/urandom (fail closed).
// Deterministic fixtures require explicit --demo-keys or --key-seed-file PATH.
#![allow(dead_code)]

use std::fs::File;
use std::io::Read;

pub const SOURCE_RANDOM: &str = "random";
pub const SOURCE_EXTERNAL: &str = "external";
pub const SOURCE_DEMO: &str = "demo";

#[derive(Clone, Debug, Default)]
pub struct KeyOptions {
    pub seed_file: Option<String>,
    pub demo_keys: bool,
    pub key_file: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ParsedCli {
    pub positional: Vec<String>,
    pub key: KeyOptions,
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn encode_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Accept a 32-byte raw seed or a 64-character hex seed (trailing whitespace ok).
pub fn parse_seed_bytes(bytes: &[u8]) -> Result<[u8; 32], String> {
    let mut start = 0usize;
    while start < bytes.len() && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    let mut end = bytes.len();
    while end > start && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let t = &bytes[start..end];
    if t.len() == 64 {
        let mut out = [0u8; 32];
        for i in 0..32 {
            let hi = hex_val(t[2 * i]).ok_or_else(|| "key seed hex has a non-hex byte".to_string())?;
            let lo = hex_val(t[2 * i + 1]).ok_or_else(|| "key seed hex has a non-hex byte".to_string())?;
            out[i] = (hi << 4) | lo;
        }
        return Ok(out);
    }
    if t.len() == 32 {
        let mut out = [0u8; 32];
        out.copy_from_slice(t);
        return Ok(out);
    }
    Err(format!(
        "key seed must be 32 raw bytes or 64 hex characters, got {} bytes",
        t.len()
    ))
}

pub fn read_seed_file(path: &str) -> Result<[u8; 32], String> {
    let bytes = std::fs::read(path).map_err(|e| format!("read key seed file {path}: {e}"))?;
    parse_seed_bytes(&bytes).map_err(|e| format!("key seed file {path}: {e}"))
}

pub fn read_key_file(path: &str) -> Result<[u8; 32], String> {
    read_seed_file(path)
}

/// Read 32 bytes from the OS CSPRNG. Fail closed on open/read/short-read.
pub fn random_key32() -> Result<[u8; 32], String> {
    let mut f = File::open("/dev/urandom").map_err(|e| format!("open OS CSPRNG /dev/urandom: {e}"))?;
    let mut out = [0u8; 32];
    f.read_exact(&mut out)
        .map_err(|e| format!("read OS CSPRNG /dev/urandom: {e}"))?;
    if out.iter().all(|&b| b == 0) {
        return Err("OS CSPRNG returned an all-zero key".to_string());
    }
    Ok(out)
}

pub fn parse_cli(args: &[String]) -> Result<ParsedCli, String> {
    let mut positional = Vec::new();
    let mut opts = KeyOptions::default();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--key-seed-file" => {
                i += 1;
                let path = args
                    .get(i)
                    .ok_or_else(|| "--key-seed-file needs a path".to_string())?;
                if opts.seed_file.is_some() {
                    return Err("--key-seed-file given more than once".to_string());
                }
                opts.seed_file = Some(path.clone());
            }
            "--demo-keys" => {
                if opts.demo_keys {
                    return Err("--demo-keys given more than once".to_string());
                }
                opts.demo_keys = true;
            }
            "--key-file" => {
                i += 1;
                let path = args
                    .get(i)
                    .ok_or_else(|| "--key-file needs a path".to_string())?;
                if opts.key_file.is_some() {
                    return Err("--key-file given more than once".to_string());
                }
                opts.key_file = Some(path.clone());
            }
            "--" => {
                positional.extend(args[i + 1..].iter().cloned());
                break;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option: {other}"));
            }
            other => positional.push(other.to_string()),
        }
        i += 1;
    }
    if opts.demo_keys && opts.seed_file.is_some() {
        return Err("use either --demo-keys or --key-seed-file, not both".to_string());
    }
    if opts.key_file.is_some() && (opts.demo_keys || opts.seed_file.is_some()) {
        return Err("use --key-file or --demo-keys/--key-seed-file, not both".to_string());
    }
    Ok(ParsedCli { positional, key: opts })
}

/// Resolve a seed: external file, explicit demo seed, or default OS CSPRNG.
pub fn resolve_seed(demo_seed: [u8; 32], opts: &KeyOptions) -> Result<([u8; 32], &'static str), String> {
    if let Some(path) = &opts.seed_file {
        return Ok((read_seed_file(path)?, SOURCE_EXTERNAL));
    }
    if opts.demo_keys {
        return Ok((demo_seed, SOURCE_DEMO));
    }
    Ok((random_key32()?, SOURCE_RANDOM))
}

/// Write a secret key/seed as 64 hex characters with mode 0600.
pub fn write_secret_hex(path: &str, key: &[u8; 32]) -> Result<(), String> {
    let text = format!("{}\n", encode_hex(key));
    std::fs::write(path, text).map_err(|e| format!("write secret file {path}: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("chmod 0600 {path}: {e}"))?;
    }
    Ok(())
}

pub fn reject_unused_key_file(opts: &KeyOptions, tool: &str) -> Result<(), String> {
    if opts.key_file.is_some() {
        return Err(format!("{tool}: --key-file is not supported for this command"));
    }
    Ok(())
}
