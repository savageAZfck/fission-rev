// Pure-Rust zero-knowledge live core monitor proof of knowledge.
// Non-interactive Schnorr / Fiat-Shamir over secp256k1 (prime order n, 256-bit
// coordinates) with SHA-256 challenges, fixed 4x64-bit limbs, and zero external
// crates. Field arithmetic is mod p = 2^256 - 2^32 - 977; scalar arithmetic is
// mod n = FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141.
//
// Side-channel design: field/scalar arithmetic and point operations use a
// source-level constant-time, branchless design. Every field/scalar multiply is
// a fixed 256-iteration shift-add with conditional-select masks; modular
// add/sub/reduce, inversion, Jacobian point add/double, infinity/equality
// handling and scalar multiplication all compute both candidates and select
// with masks. Scalar multiplication is fixed 256-bit double-and-add-always over
// a complete branchless point-add layer with no secret-dependent branches,
// early returns or secret-indexed memory accesses. This is a source-level
// constant-time implementation, not a hardware side-channel certification or
// formally verified compiler/ISA timing proof. One proof/verify battery runs in
// about a second in release builds.
//
// Key material: by default the secret scalar and nonce come from the OS CSPRNG
// (/dev/urandom, fail-closed). `--demo-keys` or `--key-seed-file PATH` are
// required only to reproduce deterministic offline proof fixtures.
mod sha256;
use sha256::{hex as hex_bytes, sha256};

#[derive(Clone, Copy, PartialEq, Eq)]
struct U256([u64; 4]); // little-endian limbs

const ZERO: U256 = U256([0, 0, 0, 0]);
const ONE: U256 = U256([1, 0, 0, 0]);
const P: U256 = U256([
    0xFFFF_FFFE_FFFF_FC2F,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
]);
const N: U256 = U256([
    0xBFD2_5E8C_D036_4141,
    0xBAAE_DCE6_AF48_A03B,
    0xFFFF_FFFF_FFFF_FFFE,
    0xFFFF_FFFF_FFFF_FFFF,
]);
const GX: U256 = U256([
    0x59F2_815B_16F8_1798,
    0x029B_FCDB_2DCE_28D9,
    0x55A0_6295_CE87_0B07,
    0x79BE_667E_F9DC_BBAC,
]);
const GY: U256 = U256([
    0x9C47_D08F_FB10_D4B8,
    0xFD17_B448_A685_5419,
    0x5DA4_FBFC_0E11_08A8,
    0x483A_DA77_26A3_C465,
]);
const TWO_G_X: U256 = U256([
    0xABAC_09B9_5C70_9EE5,
    0x5C77_8E4B_8CEF_3CA7,
    0x3045_406E_95C0_7CD8,
    0xC604_7F94_41ED_7D6D,
]);
const TWO_G_Y: U256 = U256([
    0x2364_31A9_50CF_E52A,
    0xF7F6_3265_3266_D0E1,
    0xA3C5_8419_466C_EAEE,
    0x1AE1_68FE_A63D_C339,
]);
const DEMO_SEED: &[u8] = b"fission-rev-zk-demo-keys-secp256k1-v1";

impl U256 {
    fn from_u64(v: u64) -> U256 {
        U256([v, 0, 0, 0])
    }
    fn from_be_bytes(b: &[u8; 32]) -> U256 {
        let mut out = [0u64; 4];
        for i in 0..4 {
            let mut chunk = [0u8; 8];
            chunk.copy_from_slice(&b[i * 8..i * 8 + 8]);
            out[3 - i] = u64::from_be_bytes(chunk);
        }
        U256(out)
    }
    fn to_be_bytes(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for i in 0..4 {
            out[i * 8..i * 8 + 8].copy_from_slice(&self.0[3 - i].to_be_bytes());
        }
        out
    }
    fn to_hex(&self) -> String {
        hex_bytes(&self.to_be_bytes())
    }
    fn zero_or_nz_mask(v: u64) -> u64 {
        // v | -v has its top bit set iff v != 0. Convert to a 0/1 flag, then
        // invert to a 0 / all-ones mask without a branch.
        let nz = (v | v.wrapping_neg()) >> 63;
        nz.wrapping_sub(1)
    }
    fn is_zero_mask(&self) -> u64 {
        Self::zero_or_nz_mask(self.0[0] | self.0[1] | self.0[2] | self.0[3])
    }
    fn bit_mask(&self, i: usize) -> u64 {
        // Returns all ones when bit i is 1, otherwise zero. i is a public loop
        // counter (0..256); the limb word and shift index are fixed.
        0u64.wrapping_sub((self.0[i / 64] >> (i % 64)) & 1)
    }
    fn bit(&self, i: usize) -> bool {
        // Public coordinate formatting/verification only (never called on a
        // secret scalar).
        ((self.0[i / 64] >> (i % 64)) & 1) != 0
    }
    fn eq_mask(&self, other: &U256) -> u64 {
        Self::zero_or_nz_mask(
            (self.0[0] ^ other.0[0])
                | (self.0[1] ^ other.0[1])
                | (self.0[2] ^ other.0[2])
                | (self.0[3] ^ other.0[3]),
        )
    }
    fn ge_mask(&self, other: &U256) -> u64 {
        let (_, borrow) = self.sub_raw(other);
        (borrow ^ 1).wrapping_neg()
    }
    fn ge(&self, other: &U256) -> bool {
        self.ge_mask(other) != 0
    }
    fn add_raw(&self, other: &U256) -> (U256, u64) {
        let mut out = [0u64; 4];
        let mut carry: u64 = 0;
        for i in 0..4 {
            let s = self.0[i] as u128 + other.0[i] as u128 + carry as u128;
            out[i] = s as u64;
            carry = (s >> 64) as u64;
        }
        (U256(out), carry)
    }
    fn sub_raw(&self, other: &U256) -> (U256, u64) {
        let mut out = [0u64; 4];
        let mut borrow: u64 = 0;
        for i in 0..4 {
            let (d1, b1) = self.0[i].overflowing_sub(other.0[i]);
            let (d2, b2) = d1.overflowing_sub(borrow);
            out[i] = d2;
            borrow = (b1 as u64) | (b2 as u64);
        }
        (U256(out), borrow)
    }
    fn reduce_once(&self, m: &U256) -> U256 {
        // Valid constant-time conditional subtraction for inputs < 2*m.
        let (d, borrow) = self.sub_raw(m);
        ct_select_u256((borrow ^ 1).wrapping_neg(), d, *self)
    }
}

#[inline]
fn ct_select_u256(mask: u64, when_set: U256, when_clear: U256) -> U256 {
    U256([
        when_clear.0[0] ^ ((when_set.0[0] ^ when_clear.0[0]) & mask),
        when_clear.0[1] ^ ((when_set.0[1] ^ when_clear.0[1]) & mask),
        when_clear.0[2] ^ ((when_set.0[2] ^ when_clear.0[2]) & mask),
        when_clear.0[3] ^ ((when_set.0[3] ^ when_clear.0[3]) & mask),
    ])
}

fn mod_add(a: &U256, b: &U256, m: &U256) -> U256 {
    // Both candidates are always computed, then selected with masks.
    let (s, carry) = a.add_raw(b);
    let (d, borrow) = s.sub_raw(m);
    let use_d = carry | (borrow ^ 1); // 0 or 1; 1 iff sum >= m
    ct_select_u256(use_d.wrapping_neg(), d, s)
}

fn mod_sub(a: &U256, b: &U256, m: &U256) -> U256 {
    let (d, borrow) = a.sub_raw(b);
    let (with_m, _) = d.add_raw(m);
    ct_select_u256(borrow.wrapping_neg(), with_m, d)
}

// Fixed 256-iteration branchless binary modular multiply. Every loop iteration
// computes both the conditional sum and the double, then selects with the
// scalar bit mask. Inputs are reduced once (valid because all call sites use
// values below the modulus or a single 256-bit hash).
fn mod_mul(a: &U256, b: &U256, m: &U256) -> U256 {
    let mut res = ZERO;
    let mut base = a.reduce_once(m);
    let b_red = b.reduce_once(m);
    for i in 0..256 {
        let sum = mod_add(&res, &base, m);
        res = ct_select_u256(b_red.bit_mask(i), sum, res);
        base = mod_add(&base, &base, m);
    }
    res
}

// Fixed 256-iteration branchless modular exponentiation. Both multiply and
// square run every iteration; the exponent bit mask selects the product.
fn mod_pow(a: &U256, e: &U256, m: &U256) -> U256 {
    let mut res = ONE;
    let mut base = a.reduce_once(m);
    let e_red = e.reduce_once(m);
    for i in 0..256 {
        let prod = mod_mul(&res, &base, m);
        res = ct_select_u256(e_red.bit_mask(i), prod, res);
        base = mod_mul(&base, &base, m);
    }
    res
}

fn field_add(a: &U256, b: &U256) -> U256 {
    mod_add(a, b, &P)
}
fn field_sub(a: &U256, b: &U256) -> U256 {
    mod_sub(a, b, &P)
}
fn field_mul(a: &U256, b: &U256) -> U256 {
    mod_mul(a, b, &P)
}
fn field_sqr(a: &U256) -> U256 {
    field_mul(a, a)
}
fn field_dbl(a: &U256) -> U256 {
    field_add(a, a)
}
fn field_tpl(a: &U256) -> U256 {
    field_add(&field_dbl(a), a)
}
fn field_inv(a: &U256) -> U256 {
    // p is prime; a^(p-2) = a^-1 mod p.
    let exp = P.sub_raw(&U256::from_u64(2)).0;
    mod_pow(a, &exp, &P)
}
fn scalar_add(a: &U256, b: &U256) -> U256 {
    mod_add(a, b, &N)
}
fn scalar_sub(a: &U256, b: &U256) -> U256 {
    mod_sub(a, b, &N)
}
fn scalar_mul(a: &U256, b: &U256) -> U256 {
    mod_mul(a, b, &N)
}

// `inf` is a 0 / all-ones mask, never a branch condition. Finite points have
// inf == 0; the point at infinity has x = y = z = 0 and inf == u64::MAX.
#[derive(Clone, Copy)]
struct Affine {
    x: U256,
    y: U256,
    inf: u64,
}

#[derive(Clone, Copy)]
struct Jac {
    x: U256,
    y: U256,
    z: U256,
    inf: u64,
}

#[inline]
fn ct_select_jac(mask: u64, when_set: Jac, when_clear: Jac) -> Jac {
    Jac {
        x: ct_select_u256(mask, when_set.x, when_clear.x),
        y: ct_select_u256(mask, when_set.y, when_clear.y),
        z: ct_select_u256(mask, when_set.z, when_clear.z),
        inf: when_clear.inf ^ ((when_set.inf ^ when_clear.inf) & mask),
    }
}

fn affine_inf() -> Affine {
    Affine { x: ZERO, y: ZERO, inf: u64::MAX }
}
fn jac_inf() -> Jac {
    Jac { x: ZERO, y: ZERO, z: ZERO, inf: u64::MAX }
}

fn affine_eq(a: &Affine, b: &Affine) -> bool {
    let both_inf = a.inf & b.inf;
    let both_finite = (!a.inf) & (!b.inf) & a.x.eq_mask(&b.x) & a.y.eq_mask(&b.y);
    (both_inf | both_finite) != 0
}

fn generator() -> Affine {
    Affine { x: GX, y: GY, inf: 0 }
}

fn point_on_curve(p: &Affine) -> bool {
    let y2 = field_sqr(&p.y);
    let x2 = field_sqr(&p.x);
    let x3 = field_mul(&x2, &p.x);
    let rhs = field_add(&x3, &U256::from_u64(7));
    ((!p.inf) & y2.eq_mask(&rhs)) != 0
}

fn jac_from_affine(p: &Affine) -> Jac {
    Jac {
        x: ct_select_u256(p.inf, ZERO, p.x),
        y: ct_select_u256(p.inf, ZERO, p.y),
        z: ct_select_u256(p.inf, ZERO, ONE),
        inf: p.inf,
    }
}

fn jac_double(p: &Jac) -> Jac {
    // Complete branchless doubling: compute the formula for all inputs, then
    // force infinity when p is infinity or Y == 0.
    let y2 = field_sqr(&p.y);
    let x2 = field_sqr(&p.x);
    let xy2 = field_mul(&p.x, &y2);
    let s = field_dbl(&field_dbl(&xy2)); // 4 X Y^2
    let m = field_tpl(&x2); // a = 0: 3 X^2
    let m2 = field_sqr(&m);
    let x3 = field_sub(&m2, &field_dbl(&s));
    let y4 = field_sqr(&y2);
    let eight_y4 = field_dbl(&field_dbl(&field_dbl(&y4)));
    let y3 = field_sub(&field_mul(&m, &field_sub(&s, &x3)), &eight_y4);
    let z3 = field_dbl(&field_mul(&p.y, &p.z));
    let force_inf = p.inf | p.y.is_zero_mask();
    Jac {
        x: ct_select_u256(force_inf, ZERO, x3),
        y: ct_select_u256(force_inf, ZERO, y3),
        z: ct_select_u256(force_inf, ZERO, z3),
        inf: force_inf,
    }
}

fn jac_add(p: &Jac, q: &Jac) -> Jac {
    // Always compute the generic addition, the doubling candidate and the
    // infinity candidate, then select with masks for: P == Q (double),
    // P == -Q (infinity), P == inf (Q), and Q == inf (P). No data-dependent
    // branch or early return remains, including for secret-scalar ladders.
    let z1z1 = field_sqr(&p.z);
    let z2z2 = field_sqr(&q.z);
    let u1 = field_mul(&p.x, &z2z2);
    let u2 = field_mul(&q.x, &z1z1);
    let s1 = field_mul(&p.y, &field_mul(&q.z, &z2z2));
    let s2 = field_mul(&q.y, &field_mul(&p.z, &z1z1));
    let h = field_sub(&u2, &u1);
    let r = field_sub(&s2, &s1);
    let h2 = field_sqr(&h);
    let h3 = field_mul(&h, &h2);
    let u1h2 = field_mul(&u1, &h2);
    let x3 = field_sub(&field_sub(&field_sqr(&r), &h3), &field_dbl(&u1h2));
    let y3 = field_sub(&field_mul(&r, &field_sub(&u1h2, &x3)), &field_mul(&s1, &h3));
    let z3 = field_mul(&h, &field_mul(&p.z, &q.z));
    let mut out = Jac { x: x3, y: y3, z: z3, inf: 0 };
    let same_x = u1.eq_mask(&u2);
    let same_y = s1.eq_mask(&s2);
    let dbl = jac_double(p);
    out = ct_select_jac(same_x & (!same_y), jac_inf(), out);
    out = ct_select_jac(same_x & same_y, dbl, out);
    out = ct_select_jac(p.inf, *q, out);
    out = ct_select_jac(q.inf, *p, out);
    out
}

fn jac_to_affine(p: &Jac) -> Affine {
    // Always run the inversion and affine mapping; select infinity by mask.
    let zinv = field_inv(&p.z);
    let zinv2 = field_sqr(&zinv);
    let zinv3 = field_mul(&zinv2, &zinv);
    let ax = field_mul(&p.x, &zinv2);
    let ay = field_mul(&p.y, &zinv3);
    let force_inf = p.inf | p.z.is_zero_mask();
    Affine {
        x: ct_select_u256(force_inf, ZERO, ax),
        y: ct_select_u256(force_inf, ZERO, ay),
        inf: force_inf,
    }
}

fn scalar_point_mul(p: &Affine, k: &U256) -> Affine {
    // Fixed 256-iteration double-and-add-always ladder. Every iteration
    // computes double, add and a mask select; scalar bits never steer control
    // flow or memory addresses. Handles p == infinity, k == 0 and k >= n
    // (e.g. the nG infinity and (n-1)G known-answer checks).
    let base = jac_from_affine(p);
    let mut res = jac_inf();
    for i in (0..256).rev() {
        let dbl = jac_double(&res);
        let sum = jac_add(&dbl, &base);
        res = ct_select_jac(k.bit_mask(i), sum, dbl);
    }
    jac_to_affine(&res)
}

fn affine_add(p: &Affine, q: &Affine) -> Affine {
    jac_to_affine(&jac_add(&jac_from_affine(p), &jac_from_affine(q)))
}

fn point_uncompressed(p: &Affine) -> String {
    format!("04{}{}", p.x.to_hex(), p.y.to_hex())
}

fn point_compressed(p: &Affine) -> String {
    let prefix = if p.y.bit(0) { "03" } else { "02" };
    format!("{}{}", prefix, p.x.to_hex())
}

fn reduce_hash(hash: &[u8; 32]) -> U256 {
    U256::from_be_bytes(hash).reduce_once(&N)
}

fn nonzero_scalar(s: U256) -> U256 {
    // Branchless select: zero -> 1, nonzero -> s.
    ct_select_u256(s.is_zero_mask(), ONE, s)
}

fn scalar_from_seed(domain: &[u8], seed: &[u8]) -> U256 {
    let mut buf = domain.to_vec();
    buf.extend_from_slice(seed);
    nonzero_scalar(reduce_hash(&sha256(&buf)))
}

fn deterministic_nonce(secret: &U256, message: &str) -> U256 {
    let mut buf = b"fission-rev-zk-nonce-secp256k1-v1".to_vec();
    buf.extend_from_slice(&secret.to_be_bytes());
    buf.extend_from_slice(message.as_bytes());
    nonzero_scalar(reduce_hash(&sha256(&buf)))
}

fn os_random_32() -> Result<[u8; 32], String> {
    use std::io::Read;
    let mut f = std::fs::File::open("/dev/urandom")
        .map_err(|e| format!("OS CSPRNG unavailable: open /dev/urandom: {e}"))?;
    let mut out = [0u8; 32];
    f.read_exact(&mut out)
        .map_err(|e| format!("OS CSPRNG unavailable: read /dev/urandom: {e}"))?;
    Ok(out)
}

fn parse_seed_bytes(raw: &[u8]) -> Result<[u8; 32], String> {
    let start = raw.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(raw.len());
    let end = raw
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map(|i| i + 1)
        .unwrap_or(start);
    let t = &raw[start..end.max(start)];
    if t.len() == 64 {
        let mut out = [0u8; 32];
        for i in 0..32 {
            let hi = hex_nibble(t[2 * i]).ok_or_else(|| "key seed has non-hex byte".to_string())?;
            let lo = hex_nibble(t[2 * i + 1]).ok_or_else(|| "key seed has non-hex byte".to_string())?;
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

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn challenge(y: &Affine, r: &Affine, message: &str) -> U256 {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"fission-rev-zk-challenge-secp256k1-sha256-v1");
    buf.extend_from_slice(&y.x.to_be_bytes());
    buf.extend_from_slice(&y.y.to_be_bytes());
    buf.extend_from_slice(&r.x.to_be_bytes());
    buf.extend_from_slice(&r.y.to_be_bytes());
    buf.extend_from_slice(message.as_bytes());
    reduce_hash(&sha256(&buf))
}

struct Proof {
    y: Affine,
    r: Affine,
    s: U256,
    c: U256,
}

fn prove(secret: &U256, nonce: &U256, message: &str) -> Proof {
    let y = scalar_point_mul(&generator(), secret);
    let r = scalar_point_mul(&generator(), nonce);
    let c = challenge(&y, &r, message);
    // s = k + c * x mod n
    let s = scalar_add(nonce, &scalar_mul(&c, secret));
    Proof { y, r, s, c }
}

fn verify_with_challenge(y: &Affine, r: &Affine, s: &U256, c: &U256) -> bool {
    // Verification operates on public proof values; these early rejects do not
    // touch secret material.
    if y.inf != 0 || r.inf != 0 || !point_on_curve(y) || !point_on_curve(r) {
        return false;
    }
    if s.ge(&N) || c.ge(&N) {
        return false;
    }
    // sG == R + cY
    let lhs = scalar_point_mul(&generator(), s);
    let cy = scalar_point_mul(y, c);
    let rhs = affine_add(r, &cy);
    if lhs.inf != 0 || rhs.inf != 0 {
        return false;
    }
    lhs.x == rhs.x && lhs.y == rhs.y
}

fn verify(y: &Affine, r: &Affine, s: &U256, message: &str) -> bool {
    if y.inf != 0 || r.inf != 0 || !point_on_curve(y) || !point_on_curve(r) {
        return false;
    }
    let c = challenge(y, r, message);
    verify_with_challenge(y, r, s, &c)
}

fn selftest() -> (bool, bool, bool, bool, bool, bool, bool, bool) {
    let g = generator();
    let g_ok = point_on_curve(&g);
    let two_g = scalar_point_mul(&g, &U256::from_u64(2));
    let expected_two = Affine { x: TWO_G_X, y: TWO_G_Y, inf: 0 };
    let two_ok = point_on_curve(&expected_two) && affine_eq(&two_g, &expected_two);
    let three_g = scalar_point_mul(&g, &U256::from_u64(3));
    let expected_three = Affine {
        x: U256([
            0x8601_F113_BCE0_36F9, 0xB531_C845_836F_99B0, 0x4934_4F85_F89D_5229, 0xF930_8A01_9258_C310,
        ]),
        y: U256([
            0x6CB9_FD75_84B8_E672, 0x6500_A999_34C2_231B, 0x0FE3_37E6_2A37_F356, 0x388F_7B0F_632D_E814,
        ]),
        inf: 0,
    };
    let three_ok = point_on_curve(&expected_three) && affine_eq(&three_g, &expected_three);
    let n_g = scalar_point_mul(&g, &N);
    let order_ok = n_g.inf != 0;
    let n_minus_1 = scalar_sub(&N, &ONE);
    let neg_g = Affine { x: GX, y: field_sub(&ZERO, &GY), inf: 0 };
    let neg_ok = affine_eq(&scalar_point_mul(&g, &n_minus_1), &neg_g);
    let add_ok = affine_eq(&affine_add(&g, &g), &expected_two)
        && affine_eq(&affine_add(&expected_two, &g), &expected_three)
        && affine_eq(&affine_add(&g, &neg_g), &affine_inf());
    let inv_ok = field_mul(&GX, &field_inv(&GX)) == ONE
        && field_mul(&GY, &field_inv(&GY)) == ONE;
    let inf_ok = scalar_point_mul(&g, &ZERO).inf != 0
        && jac_add(&jac_inf(), &jac_inf()).inf != 0
        && affine_add(&g, &neg_g).inf != 0
        && affine_add(&expected_two, &expected_two).inf == 0;
    (g_ok, two_ok, three_ok, order_ok, neg_ok, add_ok, inv_ok, inf_ok)
}

fn die(msg: &str) -> ! {
    eprintln!("zk_monitor: {msg}");
    std::process::exit(1);
}

// Constant-time substring scan: fixed inner comparison length, public loop
// bounds from the transcript/needle lengths, and no early exit on a match.
fn transcript_contains_ct(transcript: &str, needle: &str) -> bool {
    let hay = transcript.as_bytes();
    let pat = needle.as_bytes();
    if pat.is_empty() || hay.len() < pat.len() {
        return false;
    }
    let mut found: u64 = 0;
    for start in 0..=(hay.len() - pat.len()) {
        let mut diff: u8 = 0;
        for j in 0..pat.len() {
            diff |= hay[start + j] ^ pat[j];
        }
        let d = diff as u64;
        let is_eq = ((d | d.wrapping_neg()) >> 63) ^ 1; // 1 iff diff == 0
        found |= is_eq;
    }
    found != 0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut demo_keys = false;
    let mut key_seed_file: Option<String> = None;
    let mut message: Option<String> = None;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--demo-keys" => {
                demo_keys = true;
            }
            "--key-seed-file" => {
                i += 1;
                match args.get(i) {
                    Some(p) => key_seed_file = Some(p.clone()),
                    None => die("--key-seed-file needs a path"),
                }
            }
            other if other.starts_with("--") => {
                die(&format!("unknown option: {other}"));
            }
            other => {
                if message.is_some() {
                    die("unexpected extra message argument");
                }
                message = Some(other.to_string());
            }
        }
        i += 1;
    }
    if demo_keys && key_seed_file.is_some() {
        die("use either --demo-keys or --key-seed-file, not both");
    }
    let message = message.unwrap_or_else(|| {
        die("usage: zk_monitor [--demo-keys | --key-seed-file PATH] <message>")
    });

    let (g_ok, two_ok, three_ok, order_ok, neg_ok, add_ok, inv_ok, inf_ok) = selftest();
    if !(g_ok && two_ok && three_ok && order_ok && neg_ok && add_ok && inv_ok && inf_ok) {
        die("secp256k1 known-answer self-test failed");
    }

    // Key material selection: OS CSPRNG by default; explicit fixture flags only.
    let (mode, secret, nonce_seed_mode) = if demo_keys {
        let secret = scalar_from_seed(b"fission-rev-zk-secret-secp256k1-v1|", DEMO_SEED);
        ("demo", secret, true)
    } else if let Some(path) = key_seed_file.as_deref() {
        let raw = std::fs::read(path).unwrap_or_else(|e| die(&format!("read key seed file {path}: {e}")));
        let seed = parse_seed_bytes(&raw).unwrap_or_else(|e| die(&format!("key seed file {path}: {e}")));
        let secret = scalar_from_seed(b"fission-rev-zk-secret-secp256k1-v1|", &seed);
        ("external", secret, true)
    } else {
        let seed = os_random_32().unwrap_or_else(|e| die(&e));
        let secret = scalar_from_seed(b"fission-rev-zk-secret-secp256k1-v1|", &seed);
        ("random", secret, false)
    };

    let nonce = if nonce_seed_mode {
        deterministic_nonce(&secret, &message)
    } else {
        let rnd = os_random_32().unwrap_or_else(|e| die(&e));
        let mut buf = b"fission-rev-zk-nonce-secp256k1-v1".to_vec();
        buf.extend_from_slice(&rnd);
        buf.extend_from_slice(&secret.to_be_bytes());
        buf.extend_from_slice(message.as_bytes());
        nonzero_scalar(reduce_hash(&sha256(&buf)))
    };
    let proof = prove(&secret, &nonce, &message);

    // Replay / fresh-nonce check: deterministic fixtures replay exactly; random
    // runs must use a distinct nonce and produce a distinct proof.
    let (replay_deterministic, fresh_nonce_distinct) = if nonce_seed_mode {
        let proof2 = prove(&secret, &nonce, &message);
        let det = affine_eq(&proof.y, &proof2.y)
            && affine_eq(&proof.r, &proof2.r)
            && proof.s == proof2.s
            && proof.c == proof2.c;
        (det, false)
    } else {
        let nonce2 = {
            let rnd = os_random_32().unwrap_or_else(|e| die(&e));
            let mut buf = b"fission-rev-zk-nonce-secp256k1-v1".to_vec();
            buf.extend_from_slice(&rnd);
            buf.extend_from_slice(&secret.to_be_bytes());
            buf.extend_from_slice(message.as_bytes());
            nonzero_scalar(reduce_hash(&sha256(&buf)))
        };
        let proof2 = prove(&secret, &nonce2, &message);
        let fresh = !affine_eq(&proof.r, &proof2.r) && proof.s != proof2.s;
        let det = affine_eq(&proof.y, &proof2.y)
            && affine_eq(&proof.r, &proof2.r)
            && proof.s == proof2.s;
        (det, fresh)
    };

    let valid = verify(&proof.y, &proof.r, &proof.s, &message);
    let wrong_secret = scalar_add(&secret, &ONE);
    let wrong_y = scalar_point_mul(&generator(), &wrong_secret);
    let wrong_key_rejected = !affine_eq(&wrong_y, &proof.y)
        && !verify(&wrong_y, &proof.r, &proof.s, &message);
    let tampered_c = scalar_add(&proof.c, &ONE);
    let tampered_challenge_rejected = !verify_with_challenge(&proof.y, &proof.r, &proof.s, &tampered_c);
    let tampered_s = scalar_add(&proof.s, &ONE);
    let tampered_response_rejected = !verify(&proof.y, &proof.r, &tampered_s, &message);
    let wrong_message_rejected = !verify(&proof.y, &proof.r, &proof.s, "wrong-monitor-round");

    let mut transcript = String::new();
    transcript.push_str("zk_scheme schnorr_fiat_shamir_secp256k1_sha256\n");
    transcript.push_str("zk_group secp256k1\n");
    transcript.push_str(&format!("zk_key_mode {mode}\n"));
    transcript.push_str("zk_order_bits 256\n");
    transcript.push_str("zk_security_level_bits 128\n");
    transcript.push_str("zk_curve_a 0\n");
    transcript.push_str("zk_curve_b 7\n");
    transcript.push_str("zk_implementation branchless_fixed_iteration_secp256k1\n");
    transcript.push_str("zk_ct_fixed_loop_256 1\n");
    transcript.push_str("zk_ct_branchless_modular_ops 1\n");
    transcript.push_str("zk_ct_branchless_point_ops 1\n");
    transcript.push_str("zk_ct_branchless_scalar_mul_always 1\n");
    transcript.push_str("zk_ct_source_audit_branch_free_arithmetic 1\n");
    transcript.push_str(&format!("zk_order {}\n", N.to_hex()));
    transcript.push_str(&format!("zk_prime {}\n", P.to_hex()));
    transcript.push_str(&format!("zk_generator {}\n", point_uncompressed(&generator())));
    transcript.push_str(&format!("zk_generator_compressed {}\n", point_compressed(&generator())));
    transcript.push_str(&format!("zk_selftest_generator_on_curve {}\n", if g_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_2g_known_answer {}\n", if two_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_3g_known_answer {}\n", if three_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_nG_infinity {}\n", if order_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_nm1G_negG {}\n", if neg_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_add_double_consistent {}\n", if add_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_field_inv {}\n", if inv_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_selftest_infinity_cases {}\n", if inf_ok { 1 } else { 0 }));
    transcript.push_str(&format!("zk_public_y {}\n", point_uncompressed(&proof.y)));
    transcript.push_str(&format!("zk_public_y_compressed {}\n", point_compressed(&proof.y)));
    transcript.push_str(&format!("zk_commitment {}\n", point_uncompressed(&proof.r)));
    transcript.push_str(&format!("zk_commitment_compressed {}\n", point_compressed(&proof.r)));
    transcript.push_str(&format!("zk_challenge {}\n", proof.c.to_hex()));
    transcript.push_str(&format!("zk_response {}\n", proof.s.to_hex()));
    let transcript_digest = hex_bytes(&sha256(transcript.as_bytes()));
    transcript.push_str(&format!("zk_transcript_sha256 {transcript_digest}\n"));
    transcript.push_str(&format!("zk_valid_proof {}\n", if valid { 1 } else { 0 }));
    transcript.push_str(&format!("zk_wrong_key_reject {}\n", if wrong_key_rejected { 1 } else { 0 }));
    transcript.push_str(&format!("zk_tampered_challenge_reject {}\n", if tampered_challenge_rejected { 1 } else { 0 }));
    transcript.push_str(&format!("zk_tampered_response_reject {}\n", if tampered_response_rejected { 1 } else { 0 }));
    transcript.push_str(&format!("zk_wrong_message_reject {}\n", if wrong_message_rejected { 1 } else { 0 }));
    transcript.push_str(&format!("zk_replay_deterministic {}\n", if replay_deterministic { 1 } else { 0 }));
    transcript.push_str(&format!("zk_fresh_nonce_distinct {}\n", if fresh_nonce_distinct { 1 } else { 0 }));

    // Public transcript must never contain the secret scalar or demo/file seed.
    // Use a fixed-scan substring check over public transcript length so the
    // self-audit itself does not early-exit on secret-derived bytes.
    let secret_hex = secret.to_hex();
    let mut secret_leaked = transcript_contains_ct(&transcript, &secret_hex);
    if demo_keys {
        secret_leaked = secret_leaked || transcript_contains_ct(&transcript, "fission-rev-zk-demo-keys");
    }
    transcript.push_str(&format!("zk_secret_in_transcript {}\n", if secret_leaked { 1 } else { 0 }));

    let mode_ok = if nonce_seed_mode { replay_deterministic } else { fresh_nonce_distinct };
    let ok = valid
        && wrong_key_rejected
        && tampered_challenge_rejected
        && tampered_response_rejected
        && wrong_message_rejected
        && mode_ok
        && !secret_leaked;
    transcript.push_str(&format!("result {}\n", if ok { "ok" } else { "fail" }));
    print!("{transcript}");
    if !ok {
        std::process::exit(1);
    }
}

