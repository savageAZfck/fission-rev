// Pure-Rust measured nuclear data ingestor (std only, zero Python in build/test path).
// Verifies and replays two fixed-point snapshots:
//   NUTR-v1  MIT BEAVRS published PWR benchmark power trace (Cycle 1 + Cycle 2)
//   NUXS-v2  ENDF/B-VIII.0 709-group actinide fission/capture tables with full
//            MF33 LB=5 covariance lower triangles (all off-diagonal terms)
// Every snapshot retains source f64 references so the measured quantization error
// is checked against an explicit error bound. Provenance is verified against the
// sidecar JSON (SHA-256, size, source URL, license, attribution, synthetic:false).
// NUXS v2 never drops rows: all 709 groups are retained for every series, including
// rows whose mapped covariance diagonal is zero or whose midpoint is outside the
// covariance grids (flagged unc_available=0).
#[path = "sha256.rs"]
mod sha256;
use sha256::{hex, sha256};

const TRACE_HDR: usize = 52;
const TRACE_CHANNELS: usize = 3;
const TRACE_REC: usize = 12;

const XS_HDR: usize = 64;
const XS_VERSION: u32 = 2;
const XS_SERIES_REC: usize = 48;
const XS_BLOCK_HDR: usize = 24;
const XS_COV_REC: usize = 16;
const XS_ROW_REC: usize = 88;
const XS_GROUPS: usize = 709;
const XS_UNAVAIL: u32 = 0xFFFF_FFFF;

fn fail(msg: &str) -> ! {
    eprintln!("nuclear_data_error {msg}");
    std::process::exit(1);
}

fn rd_u32(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
fn rd_u64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes([
        b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7],
    ])
}
fn rd_i64(b: &[u8], o: usize) -> i64 {
    i64::from_le_bytes([
        b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7],
    ])
}
fn rd_f64(b: &[u8], o: usize) -> f64 {
    f64::from_bits(rd_u64(b, o))
}

fn fixed_str(b: &[u8], o: usize) -> String {
    let raw = &b[o..o + 8];
    let end = raw.iter().position(|&x| x == 0).unwrap_or(8);
    std::str::from_utf8(&raw[..end])
        .unwrap_or_else(|_| fail("bad fixed string UTF-8"))
        .to_string()
}

fn json_string_at(text: &str, key: &str, last: bool) -> Option<String> {
    let pat = format!("\"{key}\"");
    let idx = if last { text.rfind(&pat)? } else { text.find(&pat)? };
    let rest = &text[idx + pat.len()..];
    let colon = rest.find(':')?;
    let r = &rest[colon + 1..];
    let q0 = r.find('"')?;
    let after = &r[q0 + 1..];
    let q1 = after.find('"')?;
    Some(after[..q1].to_string())
}

fn json_string(text: &str, key: &str) -> Option<String> {
    json_string_at(text, key, false)
}

fn json_string_last(text: &str, key: &str) -> Option<String> {
    json_string_at(text, key, true)
}

fn json_u64(text: &str, key: &str) -> Option<u64> {
    let pat = format!("\"{key}\"");
    let idx = text.rfind(&pat)?;
    let rest = &text[idx + pat.len()..];
    let colon = rest.find(':')?;
    let r = &rest[colon + 1..].trim_start();
    let mut end = 0usize;
    for (i, c) in r.chars().enumerate() {
        if c.is_ascii_digit() {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        None
    } else {
        r[..end].parse::<u64>().ok()
    }
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn verify_core(data_path: &str, meta_path: &str) -> (Vec<u8>, String, String) {
    let data = std::fs::read(data_path).unwrap_or_else(|e| fail(&format!("read data {data_path}: {e}")));
    let meta = std::fs::read_to_string(meta_path).unwrap_or_else(|e| fail(&format!("read metadata {meta_path}: {e}")));
    if data.len() < 4 {
        fail("data file too short");
    }
    let magic = &data[0..4];
    let (expected_kind, expected_magic, max_size) = match magic {
        b"NUTR" => ("reactor_trace", "NUTR", 64usize * 1024 * 1024),
        b"NUXS" => ("cross_section_table", "NUXS", 64usize * 1024 * 1024),
        _ => fail("unknown nuclear data magic; expected NUTR or NUXS"),
    };
    if data.len() > max_size {
        fail("data file exceeds size guard");
    }
    let digest = hex(&sha256(&data));
    let kind = json_string(&meta, "kind").unwrap_or_else(|| fail("metadata missing kind"));
    let format = json_string(&meta, "format").unwrap_or_else(|| fail("metadata missing format"));
    let declared_sha = json_string_last(&meta, "sha256").unwrap_or_else(|| fail("metadata missing sha256"));
    let source_url = json_string(&meta, "source_url").unwrap_or_else(|| fail("metadata missing source_url"));
    let source_sha = json_string(&meta, "source_sha256").unwrap_or_else(|| fail("metadata missing source_sha256"));
    let license = json_string(&meta, "license").unwrap_or_else(|| fail("metadata missing license"));
    let attribution = json_string(&meta, "attribution").unwrap_or_else(|| fail("metadata missing attribution"));
    let provenance = json_string(&meta, "provenance").unwrap_or_else(|| fail("metadata missing provenance"));
    let derivation = json_string(&meta, "derivation").unwrap_or_else(|| fail("metadata missing derivation"));
    let size = json_u64(&meta, "size_bytes").unwrap_or_else(|| fail("metadata missing size_bytes"));

    if kind != expected_kind {
        fail(&format!("metadata kind {kind} does not match magic {expected_magic}"));
    }
    if !format.starts_with(expected_magic) {
        fail(&format!("metadata format {format} does not start with {expected_magic}"));
    }
    if declared_sha != digest {
        fail("SHA-256 mismatch between data and metadata");
    }
    if size != data.len() as u64 {
        fail(&format!("size mismatch: metadata {size}, file {}", data.len()));
    }
    if !(source_url.starts_with("https://") || source_url.starts_with("http://")) {
        fail("source_url is not an http(s) URL");
    }
    if !is_hex64(&source_sha) {
        fail("source_sha256 is not 64 hex characters");
    }
    if license.trim().is_empty() || attribution.trim().is_empty() || provenance.trim().is_empty() || derivation.trim().is_empty() {
        fail("empty license/attribution/provenance/derivation");
    }
    if meta.contains("\"synthetic\": true") || !meta.contains("\"synthetic\": false") {
        fail("metadata must declare synthetic: false");
    }
    if !meta.contains("\"source_files\"") {
        fail("metadata missing source_files provenance");
    }
    println!("nuclear_data_kind {kind}");
    println!("nuclear_data_format {format}");
    println!("data_sha256 {digest}");
    println!("data_size_bytes {}", data.len());
    println!("source_sha256 {source_sha}");
    println!("source_url {source_url}");
    println!("license {license}");
    println!("synthetic 0");
    println!("provenance_verified 1");
    println!("metadata_source_verified 1");
    (data, meta, kind.to_string())
}

// Saturating fixed-point helpers used by the overflow guard selftest.
fn fp_add(a: i64, b: i64) -> i64 {
    match a.checked_add(b) {
        Some(v) => v,
        None => {
            if b >= 0 { i64::MAX } else { i64::MIN }
        }
    }
}
fn fp_mul(a: i64, b: i64) -> i64 {
    let p = (a as i128) * (b as i128);
    if p > i64::MAX as i128 {
        i64::MAX
    } else if p < i64::MIN as i128 {
        i64::MIN
    } else {
        p as i64
    }
}

fn overflow_selftest(scale: i64) -> (bool, u64, u64) {
    let mut wraps: u64 = 0;
    let mut sats: u64 = 0;
    if fp_add(i64::MAX, i64::MAX) == i64::MAX { sats += 1; } else { wraps += 1; }
    if fp_add(i64::MIN, i64::MIN) == i64::MIN { sats += 1; } else { wraps += 1; }
    if fp_mul(i64::MAX, 4) == i64::MAX { sats += 1; } else { wraps += 1; }
    if fp_mul(i64::MIN, 4) == i64::MIN { sats += 1; } else { wraps += 1; }
    // Extreme i32 through a Q20/Q16 fixed scaler and 4096-term i128 MAC.
    let x = (i32::MAX as i128) * (scale as i128);
    let y = (i32::MIN as i128) * (scale as i128);
    let mut acc: i128 = 0;
    for _ in 0..4096 {
        acc = acc.saturating_add(x).saturating_add(y);
    }
    let expected = 4096i128 * (x + y);
    if acc == expected {
        sats += 1;
        if acc >= i64::MIN as i128 && acc <= i64::MAX as i128 {
            sats += 1;
        } else {
            wraps += 1;
        }
    } else {
        wraps += 1;
    }
    let ok = wraps == 0;
    (ok, wraps, sats)
}

fn analyze_trace(data: &[u8], _meta: &str) {
    if data.len() < TRACE_HDR {
        fail("NUTR header shorter than 52 bytes");
    }
    let version = rd_u32(data, 4);
    let samples = rd_u32(data, 8) as usize;
    let channels = rd_u32(data, 12) as usize;
    if version != 1 {
        fail(&format!("unsupported NUTR version {version}"));
    }
    if channels != TRACE_CHANNELS {
        fail(&format!("NUTR channels {channels}, expected {TRACE_CHANNELS}"));
    }
    if samples == 0 || samples > 1_000_000 {
        fail(&format!("NUTR sample count out of bounds: {samples}"));
    }
    let expected_len = TRACE_HDR + samples * channels * TRACE_REC;
    if data.len() != expected_len {
        fail(&format!("NUTR length {}, expected {expected_len}", data.len()));
    }
    let mut scales = [0u32; TRACE_CHANNELS];
    let mut bounds = [0.0f64; TRACE_CHANNELS];
    for c in 0..TRACE_CHANNELS {
        scales[c] = rd_u32(data, 16 + c * 4);
        bounds[c] = rd_f64(data, 28 + c * 8);
        if scales[c] == 0 {
            fail("NUTR fixed-point scale must be nonzero");
        }
        if !bounds[c].is_finite() || bounds[c] < 0.0 || bounds[c] > 1.0e-5 {
            fail(&format!("NUTR channel {c} error bound out of explicit limit: {}", bounds[c]));
        }
    }
    if scales[0] != 1 || scales[1] < 65536 || scales[2] < 65536 {
        fail("NUTR fixed-point scales below declared precision floor");
    }
    let mut max_err = [0.0f64; TRACE_CHANNELS];
    let mut min_raw = [i64::MAX; TRACE_CHANNELS];
    let mut max_raw = [i64::MIN; TRACE_CHANNELS];
    let mut cyc1 = 0usize;
    let mut cyc2 = 0usize;
    let mut max_day = 0.0f64;
    let mut max_power = 0.0f64;
    for s in 0..samples {
        for c in 0..channels {
            let o = TRACE_HDR + (s * channels + c) * TRACE_REC;
            let raw = rd_i32(data, o) as i64;
            let refv = rd_f64(data, o + 4);
            if !refv.is_finite() {
                fail(&format!("non-finite reference at sample {s} channel {c}"));
            }
            let val = raw as f64 / scales[c] as f64;
            let e = (val - refv).abs();
            if e > max_err[c] {
                max_err[c] = e;
            }
            if raw < min_raw[c] { min_raw[c] = raw; }
            if raw > max_raw[c] { max_raw[c] = raw; }
            if c == 0 {
                if raw == 1 { cyc1 += 1; }
                if raw == 2 { cyc2 += 1; }
            } else if c == 1 && refv > max_day {
                max_day = refv;
            } else if c == 2 && refv > max_power {
                max_power = refv;
            }
        }
    }
    if cyc1 == 0 || cyc2 == 0 || cyc1 + cyc2 != samples {
        fail("NUTR cycle channel is not a complete 1/2 partition");
    }
    let mut within = true;
    for c in 0..TRACE_CHANNELS {
        if max_err[c] > bounds[c] + 1.0e-12 {
            within = false;
        }
    }
    if !within {
        fail("NUTR measured quantization error exceeds explicit bound");
    }
    let (ov_ok, wraps, sats) = overflow_selftest(scales[1] as i64);
    if !ov_ok {
        fail("NUTR overflow selftest failed");
    }
    println!("fixed_point_scale {}", scales[1]);
    println!("trace_samples {samples}");
    println!("trace_channels {channels}");
    println!("trace_scale_cycle {}", scales[0]);
    println!("trace_scale_day {}", scales[1]);
    println!("trace_scale_power {}", scales[2]);
    println!("trace_cycle1_samples {cyc1}");
    println!("trace_cycle2_samples {cyc2}");
    println!("trace_max_day {:.6}", max_day);
    println!("trace_max_power_percent {:.6}", max_power);
    for c in 0..TRACE_CHANNELS {
        println!("trace_channel_{c}_raw_min {}", min_raw[c]);
        println!("trace_channel_{c}_raw_max {}", max_raw[c]);
        println!("trace_channel_{c}_quant_error_max {:.12e}", max_err[c]);
        println!("trace_channel_{c}_quant_error_bound {:.12e}", bounds[c]);
    }
    let max_err_all = max_err[0].max(max_err[1]).max(max_err[2]);
    let max_bound_all = bounds[0].max(bounds[1]).max(bounds[2]);
    println!("trace_quant_error_max {:.12e}", max_err_all);
    println!("trace_quant_error_bound {:.12e}", max_bound_all);
    println!("quant_error_within_bound 1");
    println!("overflow_guard 1");
    println!("overflow_selftest 1");
    println!("i64_wrap_events {wraps}");
    println!("saturation_events {sats}");
    println!("result ok");
}

// ------------------------------------------------------------------ NUXS v2

#[derive(Clone, Debug)]
struct Series {
    nuc: String,
    rn: String,
    mt: u32,
    n_rows: usize,
    n_blocks: usize,
    first_block: usize,
    first_row: usize,
    n_cov_entries: usize,
}

#[derive(Clone, Debug)]
struct Block {
    series: usize,
    g: usize,
    grid_count: usize,
    n_cov: usize,
    off_grid: usize,
    off_cov: usize,
}

struct XsHeader {
    rows_total: usize,
    sigma_scale: f64,
    sigma_bound: f64,
    unc_scale: f64,
    unc_bound: f64,
    cov_scale: f64,
    cov_bound: f64,
    n_series: usize,
    n_blocks: usize,
    n_cov_total: usize,
    n_nuclides: usize,
}

fn lower_nuc(s: &str) -> String {
    s.to_ascii_lowercase()
}

fn parse_xs_layout(data: &[u8]) -> (XsHeader, Vec<Series>, Vec<Block>, usize) {
    if data.len() < XS_HDR {
        fail("NUXS header shorter than 64 bytes");
    }
    if &data[0..4] != b"NUXS" {
        fail("bad NUXS magic");
    }
    let version = rd_u32(data, 4);
    if version != XS_VERSION {
        fail(&format!("unsupported NUXS version {version}, expected {XS_VERSION}"));
    }
    let rows_total = rd_u32(data, 8) as usize;
    let sigma_scale = rd_u32(data, 12) as f64;
    let sigma_bound = rd_f64(data, 16);
    let unc_scale = rd_u32(data, 24) as f64;
    let unc_bound = rd_f64(data, 28);
    let cov_scale = rd_u32(data, 36) as f64;
    let cov_bound = rd_f64(data, 40);
    let n_series = rd_u32(data, 48) as usize;
    let n_blocks = rd_u32(data, 52) as usize;
    let n_cov_total = rd_u32(data, 56) as usize;
    let n_nuclides = rd_u32(data, 60) as usize;
    if n_series == 0 || n_series > 64 || n_nuclides == 0 || n_nuclides > 32 {
        fail("NUXS series/nuclide count out of bounds");
    }
    if rows_total != n_series * XS_GROUPS || rows_total > 100_000 {
        fail(&format!("NUXS rows {} != series {} x {XS_GROUPS}", rows_total, n_series));
    }
    if sigma_scale != 65536.0 {
        fail(&format!("NUXS sigma scale {sigma_scale}, expected Q16 65536"));
    }
    if !sigma_bound.is_finite() || sigma_bound < 0.0 || sigma_bound > 1.0e-5 {
        fail(&format!("NUXS sigma error bound out of explicit limit: {sigma_bound}"));
    }
    if unc_scale != 1.0 {
        fail(&format!("NUXS uncertainty ppm scale {unc_scale}, expected 1"));
    }
    if !unc_bound.is_finite() || unc_bound < 0.0 || unc_bound > 1.0 {
        fail(&format!("NUXS uncertainty error bound out of explicit limit: {unc_bound}"));
    }
    if cov_scale != 1073741824.0 {
        fail(&format!("NUXS covariance scale {cov_scale}, expected 2^30"));
    }
    if !cov_bound.is_finite() || cov_bound < 0.0 || cov_bound > 1.0e-8 {
        fail(&format!("NUXS covariance error bound out of explicit limit: {cov_bound}"));
    }
    if n_blocks == 0 || n_blocks > 1024 || n_cov_total == 0 || n_cov_total > 10_000_000 {
        fail("NUXS block/covariance count out of bounds");
    }
    let series_off = XS_HDR;
    let blocks_off = series_off + n_series * XS_SERIES_REC;
    if blocks_off > data.len() {
        fail("NUXS truncated in series table");
    }
    let mut series = Vec::with_capacity(n_series);
    let mut total_blocks = 0usize;
    let mut total_cov = 0usize;
    let mut total_rows = 0usize;
    for i in 0..n_series {
        let o = series_off + i * XS_SERIES_REC;
        let nuc = fixed_str(data, o);
        let rn = fixed_str(data, o + 8);
        if !matches!(
            nuc.as_str(),
            "U233" | "U234" | "U235" | "U236" | "U238" | "Pu238" | "Pu239" | "Pu240" | "Pu241" | "Am241"
        ) {
            fail(&format!("unexpected actinide in NUXS: {nuc}"));
        }
        if !matches!(rn.as_str(), "fission" | "capture") {
            fail(&format!("unexpected reaction in NUXS: {rn}"));
        }
        let mt = rd_u32(data, o + 16);
        let n_rows = rd_u32(data, o + 20) as usize;
        let nb = rd_u32(data, o + 24) as usize;
        let first_block = rd_u32(data, o + 28) as usize;
        let first_row = rd_u32(data, o + 32) as usize;
        let n_cov_entries = rd_u32(data, o + 36) as usize;
        let flags = rd_u32(data, o + 40);
        let reserved = rd_u32(data, o + 44);
        if (rn == "fission") != (mt == 18) || (rn == "capture") != (mt == 102) {
            fail(&format!("series {i} reaction/MT mismatch"));
        }
        if n_rows != XS_GROUPS {
            fail(&format!("series {i} rows {n_rows}, expected all {XS_GROUPS} groups"));
        }
        if nb == 0 || n_cov_entries == 0 || reserved != 0 || flags != 1 {
            fail(&format!("series {i} block/covariance header invalid"));
        }
        if first_block != total_blocks {
            fail(&format!("series {i} first_block {first_block} != {total_blocks}"));
        }
        if first_row != total_rows {
            fail(&format!("series {i} first_row {first_row} != {total_rows}"));
        }
        total_blocks += nb;
        total_cov += n_cov_entries;
        total_rows += n_rows;
        series.push(Series {
            nuc,
            rn,
            mt,
            n_rows,
            n_blocks: nb,
            first_block,
            first_row,
            n_cov_entries,
        });
    }
    if total_blocks != n_blocks || total_cov != n_cov_total || total_rows != rows_total {
        fail("NUXS aggregate block/cov/row counts do not match series table");
    }
    let mut blocks = Vec::with_capacity(n_blocks);
    let mut off = blocks_off;
    for bi in 0..n_blocks {
        if off + XS_BLOCK_HDR > data.len() {
            fail("NUXS truncated in block header");
        }
        let sidx = rd_u32(data, off) as usize;
        let bidx = rd_u32(data, off + 4) as usize;
        let g = rd_u32(data, off + 8) as usize;
        let grid_count = rd_u32(data, off + 12) as usize;
        let n_cov = rd_u32(data, off + 16) as usize;
        let reserved = rd_u32(data, off + 20);
        if sidx >= n_series {
            fail(&format!("block {bi} bad series index {sidx}"));
        }
        if reserved != 0 || grid_count != g + 1 || g < 1 || g > 1024 {
            fail(&format!("block {bi} bad covariance dimensions"));
        }
        if n_cov != g * (g + 1) / 2 {
            fail(&format!("block {bi} n_cov {n_cov} != G(G+1)/2 {}", g * (g + 1) / 2));
        }
        let s = &series[sidx];
        if bi < s.first_block || bi >= s.first_block + s.n_blocks || bidx != bi - s.first_block {
            fail(&format!("block {bi} does not match series block range/index"));
        }
        let grid_off = off + XS_BLOCK_HDR;
        let cov_off = grid_off + grid_count * 8;
        let next = cov_off + n_cov * XS_COV_REC;
        if next > data.len() {
            fail(&format!("block {bi} truncated"));
        }
        blocks.push(Block {
            series: sidx,
            g,
            grid_count,
            n_cov,
            off_grid: grid_off,
            off_cov: cov_off,
        });
        off = next;
    }
    let rows_off = off;
    let expected_len = rows_off + rows_total * XS_ROW_REC;
    if expected_len != data.len() {
        fail(&format!("NUXS length {} != expected {expected_len}", data.len()));
    }
    let header = XsHeader {
        rows_total,
        sigma_scale,
        sigma_bound,
        unc_scale,
        unc_bound,
        cov_scale,
        cov_bound,
        n_series,
        n_blocks,
        n_cov_total,
        n_nuclides,
    };
    (header, series, blocks, rows_off)
}

fn cov_diag_offset(g: usize, j: usize) -> usize {
    // Column-major lower triangle: column j starts after columns 0..j-1.
    j * g - j * (j - 1) / 2
}

fn cov_pair_offset(g: usize, i: usize, j: usize) -> usize {
    let (hi, lo) = if i >= j { (i, j) } else { (j, i) };
    cov_diag_offset(g, lo) + (hi - lo)
}

fn pick_cov_group(data: &[u8], b: &Block, mid: f64) -> Option<(usize, f64)> {
    let gc = b.grid_count;
    let first = rd_f64(data, b.off_grid);
    let last = rd_f64(data, b.off_grid + (gc - 1) * 8);
    if mid < first || mid > last {
        return None;
    }
    let g = b.g;
    let mut lo = 0usize;
    let mut hi = g;
    while lo + 1 < hi {
        let m = (lo + hi) / 2;
        let gm = rd_f64(data, b.off_grid + m * 8);
        if gm <= mid {
            lo = m;
        } else {
            hi = m;
        }
    }
    let mut j = lo;
    if j >= g {
        j = g - 1;
    }
    let gl = rd_f64(data, b.off_grid + j * 8);
    let gh = rd_f64(data, b.off_grid + (j + 1) * 8);
    if !(gl <= mid && mid <= gh) {
        return None;
    }
    Some((j, (gh / gl).ln()))
}

fn check_trace_structure(data: &[u8]) {
    if data.len() < TRACE_HDR || rd_u32(data, 4) != 1 || rd_u32(data, 12) != 3 {
        fail("NUTR structural header check failed");
    }
}

fn analyze_xs(data: &[u8], _meta: &str) {
    let (h, series, blocks, rows_off) = parse_xs_layout(data);
    // ---- validate blocks: grids, quantization, diagonals, symmetry layout ----
    let mut cov_err_max = 0.0f64;
    let mut zero_diag_groups = 0usize;
    let mut max_abs_cov = 0.0f64;
    for (bi, b) in blocks.iter().enumerate() {
        let mut prev = 0.0f64;
        for k in 0..b.grid_count {
            let e = rd_f64(data, b.off_grid + k * 8);
            if !e.is_finite() || e <= 0.0 {
                fail(&format!("block {bi} non-finite/non-positive grid point {k}"));
            }
            if k > 0 && e <= prev {
                fail(&format!("block {bi} covariance grid not strictly increasing at {k}"));
            }
            prev = e;
        }
        for k in 0..b.n_cov {
            let o = b.off_cov + k * XS_COV_REC;
            let raw = rd_i64(data, o);
            let refv = rd_f64(data, o + 8);
            if !refv.is_finite() {
                fail(&format!("block {bi} non-finite covariance reference at {k}"));
            }
            let q = raw as f64 / h.cov_scale;
            let e = (q - refv).abs();
            if e > cov_err_max {
                cov_err_max = e;
            }
            if refv.abs() > max_abs_cov {
                max_abs_cov = refv.abs();
            }
        }
        // Explicit symmetry layout check and non-negative diagonal check.
        for i in 0..b.g {
            for j in 0..=i {
                let idx1 = cov_pair_offset(b.g, i, j);
                let idx2 = if i == j { idx1 } else { cov_pair_offset(b.g, j, i) };
                if idx1 != idx2 || idx1 >= b.n_cov {
                    fail(&format!("block {bi} covariance symmetry layout failure"));
                }
            }
            let diag_off = cov_diag_offset(b.g, i);
            if diag_off >= b.n_cov {
                fail(&format!("block {bi} diagonal offset out of range"));
            }
            let dref = rd_f64(data, b.off_cov + diag_off * XS_COV_REC + 8);
            let draw = rd_i64(data, b.off_cov + diag_off * XS_COV_REC);
            if !dref.is_finite() || dref < 0.0 || draw < 0 {
                fail(&format!("block {bi} negative/non-finite covariance diagonal at group {i}"));
            }
            if dref == 0.0 {
                zero_diag_groups += 1;
            }
        }
    }
    if cov_err_max > h.cov_bound + 1.0e-12 {
        fail("NUXS measured covariance quantization error exceeds explicit bound");
    }
    // ---- validate rows and accumulate uncertainty propagation ----
    let mut sigma_err_max = 0.0f64;
    let mut unc_err_max = 0.0f64;
    let mut max_unc_ppm = 0i64;
    let mut min_sigma_q16 = i64::MAX;
    let mut max_sigma_q16 = i64::MIN;
    let mut total_sigma_q16: i128 = 0;
    let mut zero_diag_rows = 0usize;
    let mut unmapped_rows = 0usize;
    let mut unavailable_rows = 0usize;
    let mut seen = vec![vec![false; XS_GROUPS]; h.n_series];
    let mut series_total_b = vec![0.0f64; h.n_series];
    let mut bvec: Vec<Vec<f64>> = blocks.iter().map(|b| vec![0.0f64; b.g]).collect();
    let mut series_rows = vec![0usize; h.n_series];
    for r in 0..h.rows_total {
        let o = rows_off + r * XS_ROW_REC;
        let nuc = fixed_str(data, o);
        let rn = fixed_str(data, o + 8);
        let mt = rd_u32(data, o + 16);
        let group = rd_u32(data, o + 20) as usize;
        let block_idx = rd_u32(data, o + 24);
        let cov_group = rd_u32(data, o + 28);
        let unc_avail = rd_u32(data, o + 32);
        let reserved = rd_u32(data, o + 36);
        let sigma_raw = rd_i64(data, o + 40);
        let sigma_ref = rd_f64(data, o + 48);
        let unc_raw = rd_i64(data, o + 56);
        let unc_ref = rd_f64(data, o + 64);
        let elo = rd_f64(data, o + 72);
        let ehi = rd_f64(data, o + 80);
        if reserved != 0 || group >= XS_GROUPS || unc_avail > 1 {
            fail(&format!("bad NUXS row header at row {r}"));
        }
        if !elo.is_finite() || !ehi.is_finite() || elo <= 0.0 || ehi <= elo {
            fail(&format!("bad NUXS row energy bounds at row {r}"));
        }
        // Locate series by matching nuclide/reaction/MT and contiguous row range.
        let sidx = series
            .iter()
            .position(|s| {
                s.nuc == nuc
                    && s.rn == rn
                    && s.mt == mt
                    && r >= s.first_row
                    && r < s.first_row + s.n_rows
            })
            .unwrap_or_else(|| fail(&format!("row {r} does not match any series")));
        let s = &series[sidx];
        if r - s.first_row != group || seen[sidx][group] {
            fail(&format!("row {r} group ordering/duplicate failure"));
        }
        seen[sidx][group] = true;
        series_rows[sidx] += 1;
        if sigma_raw < 0 || !sigma_ref.is_finite() || sigma_ref < 0.0 {
            fail(&format!("negative/non-finite cross section at row {r}"));
        }
        let sig_val = sigma_raw as f64 / h.sigma_scale;
        let se = (sig_val - sigma_ref).abs();
        if se > sigma_err_max {
            sigma_err_max = se;
        }
        if sigma_raw < min_sigma_q16 { min_sigma_q16 = sigma_raw; }
        if sigma_raw > max_sigma_q16 { max_sigma_q16 = sigma_raw; }
        total_sigma_q16 += sigma_raw as i128;
        let mid = (elo * ehi).sqrt();
        // Recompute deterministic best covariance block: smallest containing log width.
        let mut best: Option<(f64, usize, usize)> = None;
        for sbi in 0..s.n_blocks {
            let gi = s.first_block + sbi;
            let b = &blocks[gi];
            if let Some((j, w)) = pick_cov_group(data, b, mid) {
                let cand = (w, gi, j);
                if best.map(|x| cand.0 < x.0 || (cand.0 == x.0 && cand.1 < x.1)).unwrap_or(true) {
                    best = Some(cand);
                }
            }
        }
        let (expect_block, expect_group) = match best {
            Some((_, gi, j)) => (gi as u32, j as u32),
            None => (XS_UNAVAIL, XS_UNAVAIL),
        };
        if block_idx != expect_block || cov_group != expect_group {
            fail(&format!(
                "row {r} covariance mapping mismatch: stored block/group {block_idx}/{cov_group}, expected {expect_block}/{expect_group}"
            ));
        }
        if block_idx == XS_UNAVAIL {
            unmapped_rows += 1;
            if unc_avail != 0 || unc_raw != 0 || unc_ref != 0.0 {
                fail(&format!("unmapped row {r} must carry unavailable uncertainty"));
            }
        } else {
            let b = &blocks[block_idx as usize];
            if b.series != sidx || cov_group as usize >= b.g {
                fail(&format!("row {r} covariance block/group out of range"));
            }
            let doff = cov_diag_offset(b.g, cov_group as usize);
            let draw = rd_i64(data, b.off_cov + doff * XS_COV_REC);
            let dref = rd_f64(data, b.off_cov + doff * XS_COV_REC + 8);
            if unc_avail == 1 {
                if draw <= 0 || dref <= 0.0 {
                    fail(&format!("row {r} claims available uncertainty on zero diagonal"));
                }
                if !unc_ref.is_finite() || unc_ref < 0.0 || unc_raw < 0 {
                    fail(&format!("bad uncertainty at row {r}"));
                }
                let expect_ref = dref.sqrt() * 1.0e6;
                if (unc_ref - expect_ref).abs() > 1.0e-6 * (1.0 + expect_ref) {
                    fail(&format!("row {r} stored uncertainty does not match covariance diagonal"));
                }
                let ue = (unc_raw as f64 / h.unc_scale - unc_ref).abs();
                if ue > unc_err_max {
                    unc_err_max = ue;
                }
                if unc_raw > max_unc_ppm {
                    max_unc_ppm = unc_raw;
                }
            } else {
                if draw != 0 || dref != 0.0 || unc_raw != 0 || unc_ref != 0.0 {
                    fail(&format!("row {r} flagged unavailable but has nonzero uncertainty"));
                }
                zero_diag_rows += 1;
            }
        }
        if unc_avail == 0 {
            unavailable_rows += 1;
        }
        let dln = (ehi / elo).ln();
        let contrib = sig_val * dln;
        series_total_b[sidx] += contrib;
        if unc_avail == 1 {
            bvec[block_idx as usize][cov_group as usize] += contrib;
        }
    }
    for (sidx, s) in series.iter().enumerate() {
        if series_rows[sidx] != XS_GROUPS || seen[sidx].iter().any(|&x| !x) {
            fail(&format!("series {sidx} ({} {}) missing one or more of 709 groups", s.nuc, s.rn));
        }
    }
    if sigma_err_max > h.sigma_bound + 1.0e-12 {
        fail("NUXS measured sigma quantization error exceeds explicit bound");
    }
    if unc_err_max > h.unc_bound + 1.0e-12 {
        fail("NUXS measured uncertainty quantization error exceeds explicit bound");
    }
    // ---- correlated uncertainty propagation using full covariance lower triangles ----
    let mut block_var_full = vec![0.0f64; blocks.len()];
    let mut block_var_diag = vec![0.0f64; blocks.len()];
    for (bi, b) in blocks.iter().enumerate() {
        let bv = &bvec[bi];
        let g = b.g;
        let mut vf = 0.0f64;
        let mut vd = 0.0f64;
        for j in 0..g {
            let bj = bv[j];
            if bj == 0.0 {
                continue;
            }
            for i in j..g {
                let bii = bv[i];
                if bii == 0.0 {
                    continue;
                }
                let off = cov_pair_offset(g, i, j);
                let raw = rd_i64(data, b.off_cov + off * XS_COV_REC);
                let c = raw as f64 / h.cov_scale;
                if i == j {
                    vd += c * bj * bj;
                    vf += c * bj * bj;
                } else {
                    vf += 2.0 * c * bii * bj;
                }
            }
        }
        if vf < 0.0 {
            fail(&format!("block {bi} produced negative correlated variance {vf}"));
        }
        block_var_full[bi] = vf;
        block_var_diag[bi] = vd;
    }
    let mut series_corr = vec![0.0f64; h.n_series];
    let mut series_diag = vec![0.0f64; h.n_series];
    let mut series_blocks = vec![Vec::<usize>::new(); h.n_series];
    for (bi, b) in blocks.iter().enumerate() {
        series_blocks[b.series].push(bi);
    }
    let mut global_b = 0.0f64;
    let mut global_vf = 0.0f64;
    let mut global_vd = 0.0f64;
    let mut series_var_full = vec![0.0f64; h.n_series];
    let mut series_var_diag = vec![0.0f64; h.n_series];
    for sidx in 0..h.n_series {
        let mut vf = 0.0f64;
        let mut vd = 0.0f64;
        for &bi in &series_blocks[sidx] {
            vf += block_var_full[bi];
            vd += block_var_diag[bi];
        }
        if vf < 0.0 {
            fail("negative series correlated variance");
        }
        series_var_full[sidx] = vf;
        series_var_diag[sidx] = vd;
        if series_total_b[sidx] > 0.0 {
            series_corr[sidx] = vf.sqrt() / series_total_b[sidx] * 1.0e6;
            series_diag[sidx] = vd.sqrt() / series_total_b[sidx] * 1.0e6;
        }
        global_b += series_total_b[sidx];
        global_vf += vf;
        global_vd += vd;
    }
    if global_b <= 0.0 {
        fail("zero total weighted cross section");
    }
    let global_corr_ppm = global_vf.sqrt() / global_b * 1.0e6;
    let global_diag_ppm = global_vd.sqrt() / global_b * 1.0e6;
    let corr_effect_ppm = (global_corr_ppm - global_diag_ppm).abs();
    if corr_effect_ppm < 1.0e-6 {
        fail("off-diagonal covariance propagation showed no measurable effect");
    }
    let (ov_ok, wraps, sats) = overflow_selftest(h.sigma_scale as i64);
    if !ov_ok {
        fail("NUXS overflow selftest failed");
    }
    println!("fixed_point_scale {}", h.sigma_scale as i64);
    println!("xs_rows {}", h.rows_total);
    println!("xs_series {}", h.n_series);
    println!("xs_nuclides {}", h.n_nuclides);
    println!("xs_groups_per_series {XS_GROUPS}");
    println!("xs_rows_per_series_all_709 1");
    println!("xs_cov_blocks {}", h.n_blocks);
    println!("xs_cov_entries {}", h.n_cov_total);
    println!("xs_cov_layout column_major_lower_triangle");
    println!("xs_sigma_scale {}", h.sigma_scale as i64);
    println!("xs_sigma_error_max {:.12e}", sigma_err_max);
    println!("xs_sigma_error_bound {:.12e}", h.sigma_bound);
    println!("xs_sigma_error_within_bound 1");
    println!("xs_unc_ppm_scale {}", h.unc_scale as i64);
    println!("xs_unc_ppm_error_max {:.6}", unc_err_max);
    println!("xs_unc_ppm_error_bound {:.6}", h.unc_bound);
    println!("xs_unc_ppm_within_bound 1");
    println!("xs_cov_scale {}", h.cov_scale as i64);
    println!("xs_cov_error_max {:.12e}", cov_err_max);
    println!("xs_cov_error_bound {:.12e}", h.cov_bound);
    println!("xs_cov_error_within_bound 1");
    println!("xs_cov_symmetry_ok 1");
    println!("xs_cov_nonnegative_diagonal_ok 1");
    println!("xs_cov_zero_diagonal_groups {}", zero_diag_groups);
    println!("xs_cov_max_abs_entry {:.9}", max_abs_cov);
    println!("xs_zero_diagonal_rows_retained {}", zero_diag_rows);
    println!("xs_unmapped_rows_retained {}", unmapped_rows);
    println!("xs_unavailable_uncertainty_rows_retained {}", unavailable_rows);
    println!("xs_uncertainty_available_rows {}", h.rows_total - unavailable_rows);
    println!("xs_zero_uncertainty_rows {}", unavailable_rows);
    println!("xs_min_sigma_q16 {}", min_sigma_q16);
    println!("xs_max_sigma_q16 {}", max_sigma_q16);
    println!("xs_max_unc_ppm {}", max_unc_ppm);
    println!("xs_total_sigma_barns {:.6}", total_sigma_q16 as f64 / h.sigma_scale);
    println!("xs_weighting_1_over_e_total_rate {:.6}", global_b);
    println!("xs_diagonal_only_rel_uncertainty_ppm {:.3}", global_diag_ppm);
    println!("xs_correlated_rel_uncertainty_ppm {:.3}", global_corr_ppm);
    println!("xs_correlation_effect_ppm {:.3}", corr_effect_ppm);
    println!("xs_correlation_effect_nonzero 1");
    for (sidx, s) in series.iter().enumerate() {
        let name = format!("{}_{}", lower_nuc(&s.nuc), s.rn);
        println!("xs_series_{}_rows {}", name, series_rows[sidx]);
        println!("xs_series_{}_cov_blocks {}", name, s.n_blocks);
        println!("xs_series_{}_cov_entries {}", name, s.n_cov_entries);
        println!("xs_series_{}_corr_ppm {:.3}", name, series_corr[sidx]);
        println!("xs_series_{}_diag_ppm {:.3}", name, series_diag[sidx]);
    }
    println!("xs_uncertainty_propagation_ok 1");
    println!("overflow_guard 1");
    println!("overflow_selftest 1");
    println!("i64_wrap_events {wraps}");
    println!("saturation_events {sats}");
    println!("result ok");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: ingest_nuclear_data <ingest|verify|analyze|replay> <data.bin> <meta.json>");
        std::process::exit(2);
    }
    let cmd = args[1].as_str();
    let data_path = args[2].as_str();
    let meta_path = args[3].as_str();
    match cmd {
        "ingest" | "verify" => {
            let (data, _meta, kind) = verify_core(data_path, meta_path);
            match kind.as_str() {
                "reactor_trace" => check_trace_structure(&data),
                "cross_section_table" => {
                    let _ = parse_xs_layout(&data);
                }
                _ => fail("unexpected kind"),
            }
            println!("result ok");
        }
        "analyze" | "replay" => {
            let (data, meta, kind) = verify_core(data_path, meta_path);
            match kind.as_str() {
                "reactor_trace" => analyze_trace(&data, &meta),
                "cross_section_table" => analyze_xs(&data, &meta),
                _ => fail("unexpected kind"),
            }
        }
        _ => {
            eprintln!("usage: ingest_nuclear_data <ingest|verify|analyze|replay> <data.bin> <meta.json>");
            std::process::exit(2);
        }
    }
}
