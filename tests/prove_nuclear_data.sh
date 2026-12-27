#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_nuclear_data =="

if [ ! -x "$ROOT/build/ingest_nuclear_data" ] || [ "$ROOT/tools/ingest_nuclear_data.rs" -nt "$ROOT/build/ingest_nuclear_data" ] || [ "$ROOT/tools/sha256.rs" -nt "$ROOT/build/ingest_nuclear_data" ]; then
  rustc -O "$ROOT/tools/ingest_nuclear_data.rs" -o "$ROOT/build/ingest_nuclear_data"
fi
TOOL="$ROOT/build/ingest_nuclear_data"
trace="examples/data/beavrs_power_trace.bin"
trace_meta="examples/data/beavrs_power_trace.json"
xs="examples/data/endfb80_gxs709_table.bin"
xs_meta="examples/data/endfb80_gxs709_table.json"
need_file "$trace"
need_file "$trace_meta"
need_file "$xs"
need_file "$xs_meta"

# ---- metadata provenance checks ----
assert_has "$trace_meta" '"kind": "reactor_trace"'
assert_has "$trace_meta" '"format": "NUTR-v1"'
assert_has "$trace_meta" '"source_url": "https://raw.githubusercontent.com/mit-crpg/BEAVRS/1ccae04dc3830a5977f08ed7f5f7e1e51ded0d22/measurements/power_history/power_history.csv"'
assert_has "$trace_meta" '"source_commit": "1ccae04dc3830a5977f08ed7f5f7e1e51ded0d22"'
assert_has "$trace_meta" '"source_sha256": "deaad0dfe3184fba1765b316cfd560eb9540ae0c4240130e196c1a1d34865179"'
assert_has "$trace_meta" '"license": "MIT"'
assert_has "$trace_meta" '"synthetic": false'
assert_has "$trace_meta" '"source_files"'
assert_has "$trace_meta" '"samples": 769'

assert_has "$xs_meta" '"kind": "cross_section_table"'
assert_has "$xs_meta" '"format": "NUXS-v2"'
assert_has "$xs_meta" '"source_url": "https://git.oecd-nea.org/fispact/nuclear_data/-/raw/main/ENDFB80data.tar.bz2"'
assert_has "$xs_meta" '"source_commit": "f8eee1318cbdaaf6ba464f69fb33e70edb50d65d"'
assert_has "$xs_meta" '"source_sha256": "4b70dae1a7bc9df82462b4abc4046e3fcd2d80a35917bcc3028dc94c012a25d4"'
assert_has "$xs_meta" '"license": "CC BY 4.0 (FISPACT-II processed nuclear data, UKAEA/OECD-NEA); ENDF/B-VIII.0 public evaluation (NNDC, US DOE)"'
assert_has "$xs_meta" '"synthetic": false'
assert_has "$xs_meta" '"rows": 14180'
assert_has "$xs_meta" '"series_count": 20'
assert_has "$xs_meta" '"nuclides": 10'
assert_has "$xs_meta" '"groups_per_series": 709'
assert_has "$xs_meta" '"covariance_blocks": 28'
assert_has "$xs_meta" '"covariance_entries": 254968'
assert_has "$xs_meta" '"combined_correlated_rel_uncertainty_ppm": 3403.024'
assert_has "$xs_meta" '"combined_diagonal_only_rel_uncertainty_ppm": 3340.064'
assert_has "$xs_meta" '"zero_diagonal_rows_retained": 3156'
assert_has "$xs_meta" '"unmapped_rows_retained": 1079'
assert_has "$xs_meta" '"unavailable_uncertainty_rows_retained": 4235'
# All ten ENDF-6 source files and the pinned archive MUST carry SHA-256 provenance.
for h in \
  114b9f68b7c948a599dfe99ca7b574036c4756f700c859cd697b0f672f143823 \
  b4eff6a19de6a75d40af75973f2280b6511eb6b6f46365b6811de92dd7f4292d \
  30d61fb63f47c4a83f3337f8f83b08a7cec406a16ad214ceaa8d9a49245539bf \
  f0febdc98d5760652613dd007fd860615337b0b5bad6c89929f4fe0650229de8 \
  01c710eb3d863f7c08b8c22894ad1107aefbb33022b1c527e4bb2838e79b9c56 \
  d01b1a966afdd0899df1f67c7e0a8d389e9dade1aa6d246f8fbfd6413110fc55 \
  8ff7fe4690deeb342806778952885e37e07b38a22d27116cda824dc47a118413 \
  d07e760b76bed1fb573523ae359d1d6ec804efdfae8c62eafb79858c32d3a56c \
  e58eab95825cfea87dc26caaafb0bf39c79e1af2a19332971f7cfe7d8fbb4bdd \
  467c6c588c8ac0ca90a17955a6692df96baeb6ff82fe522b54fb55e046dc3b32 \
  4b70dae1a7bc9df82462b4abc4046e3fcd2d80a35917bcc3028dc94c012a25d4; do
  assert_has "$xs_meta" "\"sha256\": \"$h\""
done
for nuc in U233 U234 U235 U236 U238 Pu238 Pu239 Pu240 Pu241 Am241; do
  assert_has "$xs_meta" "ENDFB80data/endfb80-n/gxs-709/${nuc}g.asc"
done
echo "PASS nuclear data metadata: BEAVRS MIT + 10 ENDF/B-VIII.0 actinides / 20 series / 28 covariance blocks provenance and source hashes present"

# ---- verify command (and ingest alias) ----
"$TOOL" verify "$trace" "$trace_meta" > "$ART/logs/nuclear_data_trace_verify.log" 2>&1 || fail "BEAVRS trace verify failed"
tv="$ART/logs/nuclear_data_trace_verify.log"
assert_line "$tv" "nuclear_data_kind reactor_trace"
assert_line "$tv" "nuclear_data_format NUTR-v1"
assert_line "$tv" "data_sha256 f6d9710c1621a14742e0fdecf1d460ddd0c9ce51309fce9c83d20e543486c20d"
assert_line "$tv" "data_size_bytes 27736"
assert_line "$tv" "source_sha256 deaad0dfe3184fba1765b316cfd560eb9540ae0c4240130e196c1a1d34865179"
assert_line "$tv" "synthetic 0"
assert_line "$tv" "provenance_verified 1"
assert_line "$tv" "metadata_source_verified 1"
assert_line "$tv" "result ok"

"$TOOL" ingest "$xs" "$xs_meta" > "$ART/logs/nuclear_data_xs_verify.log" 2>&1 || fail "ENDF xs verify failed"
xv="$ART/logs/nuclear_data_xs_verify.log"
assert_line "$xv" "nuclear_data_kind cross_section_table"
assert_line "$xv" "nuclear_data_format NUXS-v2"
assert_line "$xv" "data_sha256 ad78c2b1454f823aeb6248ae5e493b8c430deb03467b4145e60c51a34409838f"
assert_line "$xv" "data_size_bytes 5346040"
assert_line "$xv" "source_sha256 4b70dae1a7bc9df82462b4abc4046e3fcd2d80a35917bcc3028dc94c012a25d4"
assert_line "$xv" "synthetic 0"
assert_line "$xv" "provenance_verified 1"
assert_line "$xv" "result ok"
echo "PASS nuclear data verify/ingest: SHA-256 + size + source provenance + non-synthetic"

# ---- reactor trace replay ----
"$TOOL" analyze "$trace" "$trace_meta" > "$ART/logs/nuclear_data_trace_replay.log" 2>&1 || fail "BEAVRS trace replay failed"
tr="$ART/logs/nuclear_data_trace_replay.log"
assert_line "$tr" "fixed_point_scale 1048576"
assert_line "$tr" "trace_samples 769"
assert_line "$tr" "trace_channels 3"
assert_line "$tr" "trace_scale_cycle 1"
assert_line "$tr" "trace_scale_day 1048576"
assert_line "$tr" "trace_scale_power 1048576"
assert_line "$tr" "trace_cycle1_samples 527"
assert_line "$tr" "trace_cycle2_samples 242"
assert_line "$tr" "trace_max_day 575.000000"
assert_line "$tr" "trace_max_power_percent 100.000000"
assert_line "$tr" "quant_error_within_bound 1"
assert_line "$tr" "overflow_guard 1"
assert_line "$tr" "overflow_selftest 1"
assert_line "$tr" "i64_wrap_events 0"
assert_line "$tr" "result ok"
terr="$(awk '/^trace_quant_error_max /{print $2}' "$tr")"
tbound="$(awk '/^trace_quant_error_bound /{print $2}' "$tr")"
[ -n "$terr" ] && [ -n "$tbound" ] || fail "missing trace quantization error bounds"
awk -v e="$terr" -v b="$tbound" 'BEGIN{exit !(e >= 0 && b > 0 && e <= b)}' || fail "trace quantization error $terr exceeds bound $tbound"
diff -u <("$TOOL" replay "$trace" "$trace_meta") "$tr" > "$ART/logs/nuclear_data_trace_replay.diff" || fail "analyze/replay alias mismatch"
echo "PASS nuclear data trace replay: BEAVRS 769 samples / Q20 fixed point / measured_err=$terr <= bound=$tbound / wrap_events=0"

# ---- ENDF cross-section + full covariance replay ----
"$TOOL" analyze "$xs" "$xs_meta" > "$ART/logs/nuclear_data_xs_replay.log" 2>&1 || fail "ENDF xs replay failed"
xr="$ART/logs/nuclear_data_xs_replay.log"
assert_line "$xr" "fixed_point_scale 65536"
assert_line "$xr" "xs_rows 14180"
assert_line "$xr" "xs_series 20"
assert_line "$xr" "xs_nuclides 10"
assert_line "$xr" "xs_groups_per_series 709"
assert_line "$xr" "xs_rows_per_series_all_709 1"
assert_line "$xr" "xs_cov_blocks 28"
assert_line "$xr" "xs_cov_entries 254968"
assert_line "$xr" "xs_cov_layout column_major_lower_triangle"
assert_line "$xr" "xs_sigma_scale 65536"
assert_line "$xr" "xs_sigma_error_within_bound 1"
assert_line "$xr" "xs_unc_ppm_scale 1"
assert_line "$xr" "xs_unc_ppm_within_bound 1"
assert_line "$xr" "xs_cov_scale 1073741824"
assert_line "$xr" "xs_cov_error_within_bound 1"
assert_line "$xr" "xs_cov_symmetry_ok 1"
assert_line "$xr" "xs_cov_nonnegative_diagonal_ok 1"
assert_line "$xr" "xs_cov_zero_diagonal_groups 18"
assert_line "$xr" "xs_zero_diagonal_rows_retained 3156"
assert_line "$xr" "xs_unmapped_rows_retained 1079"
assert_line "$xr" "xs_unavailable_uncertainty_rows_retained 4235"
assert_line "$xr" "xs_uncertainty_available_rows 9945"
assert_line "$xr" "xs_zero_uncertainty_rows 4235"
assert_line "$xr" "xs_diagonal_only_rel_uncertainty_ppm 3340.064"
assert_line "$xr" "xs_correlated_rel_uncertainty_ppm 3403.024"
assert_line "$xr" "xs_correlation_effect_ppm 62.960"
assert_line "$xr" "xs_correlation_effect_nonzero 1"
assert_line "$xr" "xs_uncertainty_propagation_ok 1"
assert_line "$xr" "overflow_guard 1"
assert_line "$xr" "overflow_selftest 1"
assert_line "$xr" "i64_wrap_events 0"
assert_line "$xr" "result ok"

# Every one of the 20 series must cover all 709 groups and carry full covariance blocks.
for nuc in u233 u234 u235 u236 u238 pu238 pu239 pu240 pu241 am241; do
  for rn in fission capture; do
    assert_line "$xr" "xs_series_${nuc}_${rn}_rows 709"
  done
done
assert_line "$xr" "xs_series_u235_fission_cov_blocks 2"
assert_line "$xr" "xs_series_u235_fission_cov_entries 114060"
assert_line "$xr" "xs_series_u238_fission_cov_blocks 2"
assert_line "$xr" "xs_series_u238_fission_cov_entries 1518"
assert_line "$xr" "xs_series_pu239_fission_cov_blocks 1"
assert_line "$xr" "xs_series_pu239_fission_cov_entries 4950"
assert_line "$xr" "xs_series_am241_capture_cov_blocks 1"
assert_line "$xr" "xs_series_am241_capture_cov_entries 528"
assert_line "$xr" "xs_series_u238_fission_corr_ppm 12344.294"
assert_line "$xr" "xs_series_u238_fission_diag_ppm 3571.684"
assert_line "$xr" "xs_series_pu239_capture_corr_ppm 16.340"
assert_line "$xr" "xs_series_pu239_capture_diag_ppm 14.875"

serr="$(awk '/^xs_sigma_error_max /{print $2}' "$xr")"
sbound="$(awk '/^xs_sigma_error_bound /{print $2}' "$xr")"
uerr="$(awk '/^xs_unc_ppm_error_max /{print $2}' "$xr")"
ubound="$(awk '/^xs_unc_ppm_error_bound /{print $2}' "$xr")"
cerr="$(awk '/^xs_cov_error_max /{print $2}' "$xr")"
cbound="$(awk '/^xs_cov_error_bound /{print $2}' "$xr")"
[ -n "$serr" ] && [ -n "$sbound" ] && [ -n "$uerr" ] && [ -n "$ubound" ] && [ -n "$cerr" ] && [ -n "$cbound" ] || fail "missing explicit fixed-point bounds"
awk -v e="$serr" -v b="$sbound" 'BEGIN{exit !(e >= 0 && b > 0 && e <= b)}' || fail "sigma quantization error $serr exceeds bound $sbound"
awk -v e="$uerr" -v b="$ubound" 'BEGIN{exit !(e >= 0 && b > 0 && e <= b)}' || fail "uncertainty ppm error $uerr exceeds bound $ubound"
awk -v e="$cerr" -v b="$cbound" 'BEGIN{exit !(e >= 0 && b > 0 && e <= b)}' || fail "covariance quantization error $cerr exceeds bound $cbound"
corr="$(awk '/^xs_correlated_rel_uncertainty_ppm /{print $2}' "$xr")"
diag="$(awk '/^xs_diagonal_only_rel_uncertainty_ppm /{print $2}' "$xr")"
awk -v c="$corr" -v d="$diag" 'BEGIN{exit !(c > 0 && d > 0 && c > d)}' || fail "full covariance did not produce a stronger correlated uncertainty than diagonal-only ($corr vs $diag)"
diff -u <("$TOOL" replay "$xs" "$xs_meta") "$xr" > "$ART/logs/nuclear_data_xs_replay.diff" || fail "analyze/replay alias mismatch for xs"
echo "PASS nuclear data ENDF replay: 14180 rows / 20 series (10 actinides x 709 groups) / 28 full covariance blocks / 254968 cov entries / sigma_err=$serr<=$sbound / cov_err=$cerr<=$cbound / corr=${corr}ppm > diag=${diag}ppm (off-diagonal effect $(awk -v c="$corr" -v d="$diag" 'BEGIN{printf "%.3f", c-d}')ppm) / zero-diag rows retained=3156"
echo "PASS nuclear data uncertainty: all 709/709 groups retained per series, 4235 unavailable-uncertainty rows explicitly flagged (3156 zero-diagonal + 1079 unmapped), full covariance propagation beats diagonal-only"

# ---- tamper tests ----
WD="$ART/nuclear_data_tamper"
rm -rf "$WD"
mkdir -p "$WD"

# 1. One-byte data tamper must fail the SHA-256 gate.
cp "$trace" "$WD/trace_bad.bin"
printf '\xff' | dd of="$WD/trace_bad.bin" bs=1 seek=100 conv=notrunc status=none
if "$TOOL" verify "$WD/trace_bad.bin" "$trace_meta" > "$WD/trace_bad.log" 2>&1; then
  fail "tampered trace data was accepted"
fi
assert_has "$WD/trace_bad.log" "SHA-256 mismatch"

cp "$xs" "$WD/xs_bad.bin"
printf '\x7f' | dd of="$WD/xs_bad.bin" bs=1 seek=200 conv=notrunc status=none
if "$TOOL" verify "$WD/xs_bad.bin" "$xs_meta" > "$WD/xs_bad.log" 2>&1; then
  fail "tampered xs data was accepted"
fi
assert_has "$WD/xs_bad.log" "SHA-256 mismatch"

# 2. Metadata non-synthetic / provenance tamper must fail.
sed 's/"synthetic": false/"synthetic": true/' "$trace_meta" > "$WD/trace_synthetic.json"
if "$TOOL" verify "$trace" "$WD/trace_synthetic.json" > "$WD/synthetic.log" 2>&1; then
  fail "metadata claiming synthetic data was accepted"
fi
assert_has "$WD/synthetic.log" "synthetic: false"

cp "$xs_meta" "$WD/xs_nolicense.json"
sed 's/"source_url": "https:\/\/git.oecd-nea.org/"source_url": "local-file:\/\/git.oecd-nea.org/' "$xs_meta" > "$WD/xs_nolicense.json"
if "$TOOL" verify "$xs" "$WD/xs_nolicense.json" > "$WD/source_url.log" 2>&1; then
  fail "metadata with non-http source URL was accepted"
fi
assert_has "$WD/source_url.log" "source_url is not an http(s) URL"

# 3. Loosened fixed-point error bound in a re-hashed binary must fail the explicit limit gate.
cp "$trace" "$WD/trace_bound.bin"
printf '\x33\x33\x33\x33\x33\x33\xd3\x3f' | dd of="$WD/trace_bound.bin" bs=1 seek=36 conv=notrunc status=none
newsha="$(shasum -a 256 "$WD/trace_bound.bin" | awk '{print $1}')"
oldsize="$(wc -c < "$WD/trace_bound.bin" | tr -d ' ')"
sed "s/f6d9710c1621a14742e0fdecf1d460ddd0c9ce51309fce9c83d20e543486c20d/$newsha/g; s/\"size_bytes\": 27736/\"size_bytes\": $oldsize/g" "$trace_meta" > "$WD/trace_bound.json"
if "$TOOL" analyze "$WD/trace_bound.bin" "$WD/trace_bound.json" > "$WD/bound.log" 2>&1; then
  fail "loosened trace error bound was accepted"
fi
assert_has "$WD/bound.log" "error bound out of explicit limit"

# 4. Re-hashed XS sigma bound loosened above the explicit limit must fail.
cp "$xs" "$WD/xs_sigma_bound.bin"
# header offset 16 is the f64 sigma_bound; write 1.0e-4 (little endian 3f1a36e2eb1c432d)
printf '\x2d\x43\x1c\xeb\xe2\x36\x1a\x3f' | dd of="$WD/xs_sigma_bound.bin" bs=1 seek=16 conv=notrunc status=none
newsha="$(shasum -a 256 "$WD/xs_sigma_bound.bin" | awk '{print $1}')"
oldsize="$(wc -c < "$WD/xs_sigma_bound.bin" | tr -d ' ')"
sed "s/ad78c2b1454f823aeb6248ae5e493b8c430deb03467b4145e60c51a34409838f/$newsha/g; s/\"size_bytes\": 5346040/\"size_bytes\": $oldsize/g" "$xs_meta" > "$WD/xs_sigma_bound.json"
if "$TOOL" analyze "$WD/xs_sigma_bound.bin" "$WD/xs_sigma_bound.json" > "$WD/xs_sigma_bound.log" 2>&1; then
  fail "loosened XS sigma error bound was accepted"
fi
assert_has "$WD/xs_sigma_bound.log" "sigma error bound out of explicit limit"

# 5. Re-hashed covariance quantization tamper (first lower-triangle raw entry) must fail.
cp "$xs" "$WD/xs_cov_bad.bin"
# header 64 + 20*48 series + 24 block header + 54*8 grid = 1480; overwrite first i64 raw with 1e9
printf '\x00\xca\x9a\x3b\x00\x00\x00\x00' | dd of="$WD/xs_cov_bad.bin" bs=1 seek=1480 conv=notrunc status=none
newsha="$(shasum -a 256 "$WD/xs_cov_bad.bin" | awk '{print $1}')"
oldsize="$(wc -c < "$WD/xs_cov_bad.bin" | tr -d ' ')"
sed "s/ad78c2b1454f823aeb6248ae5e493b8c430deb03467b4145e60c51a34409838f/$newsha/g; s/\"size_bytes\": 5346040/\"size_bytes\": $oldsize/g" "$xs_meta" > "$WD/xs_cov_bad.json"
if "$TOOL" analyze "$WD/xs_cov_bad.bin" "$WD/xs_cov_bad.json" > "$WD/xs_cov_bad.log" 2>&1; then
  fail "tampered covariance entry was accepted"
fi
assert_has "$WD/xs_cov_bad.log" "covariance quantization error exceeds explicit bound"
echo "PASS nuclear data fail-closed: data tamper, synthetic metadata, non-http source, loosened sigma bound, and covariance quantization tamper rejected"

echo "== prove_nuclear_data PASS =="
