#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_assurance =="

# Build the standalone tool if the caller has not already built it.
if [ ! -x "$ROOT/build/tmr_assurance" ] || [ "$ROOT/tools/tmr_assurance.rs" -nt "$ROOT/build/tmr_assurance" ] || [ "$ROOT/tools/sha256.rs" -nt "$ROOT/build/tmr_assurance" ]; then
  mkdir -p "$ROOT/build"
  rustc -O tools/tmr_assurance.rs -o "$ROOT/build/tmr_assurance"
fi
TOOL="$ROOT/build/tmr_assurance"
WD="$ART/assurance"
rm -rf "$WD"
mkdir -p "$WD"

# Fresh netlist and adiabatic/energy certificate from the existing VM tools.
COYOTE_BIN="${COYOTE:-$HOME/coyote-apple/target/release/coyote-apple}"
[ -x "$COYOTE_BIN" ] || fail "coyote-apple binary not found: $COYOTE_BIN"
need_file src/core_kinetics.cy
"$COYOTE_BIN" rev_emit src/core_kinetics.cy --json > "$WD/core_kinetics.net.json" 2> "$ART/logs/assurance_rev_emit.err" || fail "rev_emit failed for assurance"
need_file "$WD/core_kinetics.net.json"
"$COYOTE_BIN" adiabatic src/core_kinetics.cy --json > "$WD/core_kinetics.adi.json" 2> "$ART/logs/assurance_adi.err" || fail "adiabatic failed for assurance"
need_file "$WD/core_kinetics.adi.json"
"$VT" cert "$WD/core_kinetics.net.json" "$WD/core_kinetics.adi.json" "$WD/core_kinetics_energy_cert.json" step > "$ART/logs/assurance_energy_cert.log" 2>&1 || fail "energy cert failed for assurance"
assert_line "$ART/logs/assurance_energy_cert.log" "verdict pass"
echo "PASS fresh rev_emit netlist and energy certificate generated"

# 1. Flattened three-plane TMR structural Verilog.
"$TOOL" emit-tmr "$WD/core_kinetics.net.json" step "$WD/core_kinetics_tmr.v" > "$ART/logs/assurance_tmr.log" 2>&1 || fail "TMR emit failed"
tlog="$ART/logs/assurance_tmr.log"
assert_line "$tlog" "tmr_mode flattened_structural_verilog"
assert_line "$tlog" "tmr_module rev_kernel_tmr"
assert_line "$tlog" "tmr_planes 3"
assert_line "$tlog" "tmr_behavioral_constructs 0"
assert_line "$tlog" "result ok"
need_file "$WD/core_kinetics_tmr.v"
gates_per_plane="$(awk '/^tmr_gates_per_plane /{print $2}' "$tlog")"
voters="$(awk '/^tmr_voters /{print $2}' "$tlog")"
assigns_total="$(awk '/^tmr_assigns_total /{print $2}' "$tlog")"
[ -n "$gates_per_plane" ] && [ "$gates_per_plane" -gt 0 ] || fail "missing TMR gate count"
[ -n "$voters" ] && [ "$voters" -gt 0 ] || fail "missing TMR voter count"
expected_gate_assigns=$((gates_per_plane * 3))
expected_assigns=$((expected_gate_assigns + voters))
[ "$assigns_total" = "$expected_assigns" ] || fail "TMR assigns_total mismatch"
actual_gate_assigns="$(grep -cE '^[[:space:]]*assign g[0-9]+_p[0-2] =' "$WD/core_kinetics_tmr.v" || true)"
actual_assigns="$(grep -cE '^[[:space:]]*assign ' "$WD/core_kinetics_tmr.v" || true)"
behavioral="$(grep -cE '\b(always|initial|reg)\b' "$WD/core_kinetics_tmr.v" || true)"
[ "$actual_gate_assigns" = "$expected_gate_assigns" ] || fail "TMR plane gate assign count mismatch: $actual_gate_assigns vs $expected_gate_assigns"
[ "$actual_assigns" = "$expected_assigns" ] || fail "TMR total assign count mismatch: $actual_assigns vs $expected_assigns"
[ "$behavioral" = "0" ] || fail "TMR Verilog has behavioral constructs: $behavioral"
grep -q '^module rev_kernel_tmr(' "$WD/core_kinetics_tmr.v" || fail "missing TMR module"
grep -q '^endmodule' "$WD/core_kinetics_tmr.v" || fail "missing endmodule"
for plane in 0 1 2; do
  grep -q "assign g0_p${plane} =" "$WD/core_kinetics_tmr.v" || fail "missing TMR plane $plane"
done
grep -qE '^[[:space:]]*assign ret_phi_0\[0\] = \([^)]* & [^)]*\) \| \([^)]* & [^)]*\) \| \([^)]* & [^)]*\);' "$WD/core_kinetics_tmr.v" || fail "missing structural majority voter"
echo "PASS TMR structural Verilog: planes=3 gates_per_plane=$gates_per_plane gate_assigns=$actual_gate_assigns voters=$voters total_assigns=$actual_assigns behavioral=0"

# 2. Formal structural TMR proof and byte-exact re-emission verification.
proof="$WD/core_kinetics_tmr_proof.json"
"$TOOL" verify-tmr "$WD/core_kinetics.net.json" step "$WD/core_kinetics_tmr.v" "$proof" > "$ART/logs/assurance_tmr_verify.log" 2>&1 || fail "TMR structural verification failed"
vlog="$ART/logs/assurance_tmr_verify.log"
assert_line "$vlog" "tmr_verify_mode structural_tmr_proof"
assert_line "$vlog" "tmr_verify_planes 3"
assert_line "$vlog" "tmr_verify_gates_per_plane $gates_per_plane"
assert_line "$vlog" "tmr_verify_output_bits $voters"
assert_line "$vlog" "tmr_verify_voters $voters"
assert_line "$vlog" "tmr_verify_assigns_total $expected_assigns"
assert_line "$vlog" "tmr_verify_byte_exact_reemit 1"
assert_line "$vlog" "tmr_verify_assign_counts_exact 1"
assert_line "$vlog" "tmr_verify_planes_isomorphic 1"
assert_line "$vlog" "tmr_verify_plane_independence 1"
assert_line "$vlog" "tmr_verify_voters_majority 1"
assert_line "$vlog" "tmr_verify_ports_preserved 1"
assert_line "$vlog" "tmr_verify_behavioral_constructs 0"
assert_line "$vlog" "tmr_verify_structural_equivalence 1"
assert_line "$vlog" "result ok"
need_file "$proof"
assert_has "$proof" '"mode": "tmr_structural_proof"'
assert_has "$proof" '"format": "fission-rev-tmr-proof-v1"'
assert_has "$proof" '"deterministic_byte_exact_reemit": true'
assert_has "$proof" '"assignment_lines_match_expected": true'
assert_has "$proof" '"assignment_counts_exact": true'
assert_has "$proof" '"all_three_planes_isomorphic": true'
assert_has "$proof" '"plane_independence_no_mixed_assigns": true'
assert_has "$proof" '"every_voter_is_structural_majority": true'
assert_has "$proof" '"ports_preserved": true'
assert_has "$proof" '"no_behavioral_constructs": true'
assert_has "$proof" '"structural_tmr_equivalence_proved": true'
assert_has "$proof" '"result": "ok"'
grep -Eq '"source_netlist_sha256": "[0-9a-f]{64}"' "$proof" || fail "TMR proof missing netlist hash"
grep -Eq '"tmr_verilog_sha256": "[0-9a-f]{64}"' "$proof" || fail "TMR proof missing TMR hash"

# Tampered TMR Verilog must fail byte-exact structural verification.
awk 'BEGIN{done=0} !done && sub(/assign g0_p0 = /, "assign g0_p0 = ~") {done=1} {print}' "$WD/core_kinetics_tmr.v" > "$ART/logs/core_kinetics_tmr_tampered.v"
if cmp -s "$WD/core_kinetics_tmr.v" "$ART/logs/core_kinetics_tmr_tampered.v"; then fail "failed to create tampered TMR Verilog"; fi
set +e
"$TOOL" verify-tmr "$WD/core_kinetics.net.json" step "$ART/logs/core_kinetics_tmr_tampered.v" > "$ART/logs/assurance_tmr_verify_tampered.log" 2>&1
tmr_tamper_rc=$?
set -e
[ "$tmr_tamper_rc" -ne 0 ] || fail "tampered TMR Verilog was accepted"
assert_has "$ART/logs/assurance_tmr_verify_tampered.log" "tmr_verify_byte_exact_reemit 0"
assert_has "$ART/logs/assurance_tmr_verify_tampered.log" "tmr_verify_structural_equivalence 0"
assert_has "$ART/logs/assurance_tmr_verify_tampered.log" "result fail"
grep -q 'byte mismatch with deterministic structural re-emission' "$ART/logs/assurance_tmr_verify_tampered.log" || fail "tampered TMR did not report byte mismatch"
echo "PASS TMR formal proof: 3 identical planes, $voters structural majority voters, byte-exact re-emission; tampered TMR rejected (rc=$tmr_tamper_rc)"

# 3. EXHAUSTIVE single-fault SEU trials over every gate output in every plane.
need_file examples/core_kinetics_step.vec
"$TOOL" seu "$WD/core_kinetics.net.json" step examples/core_kinetics_step.vec "$WD/core_kinetics_seu.json" > "$ART/logs/assurance_seu.log" 2>&1 || fail "SEU fault injection failed"
slog="$ART/logs/assurance_seu.log"
assert_line "$slog" "seu_mode exhaustive_tmr_fault_injection"
assert_line "$slog" "seu_exhaustive 1"
assert_line "$slog" "seu_planes 3"
assert_line "$slog" "seu_gates_per_plane $gates_per_plane"
assert_line "$slog" "seu_fault_sites_total $expected_gate_assigns"
assert_line "$slog" "seu_single_fault_trials $expected_gate_assigns"
assert_line "$slog" "seu_single_fault_corrected $expected_gate_assigns"
assert_line "$slog" "seu_single_fault_uncorrected 0"
assert_line "$slog" "seu_single_fault_coverage_pct 100.0000"
assert_line "$slog" "seu_double_fault_trials 1"
assert_line "$slog" "seu_double_fault_negative_control_pass 1"
assert_line "$slog" "seu_fail_closed 1"
assert_line "$slog" "result ok"
need_file "$WD/core_kinetics_seu.json"
trials="$(awk '/^seu_single_fault_trials /{print $2}' "$slog")"
corrected="$(awk '/^seu_single_fault_corrected /{print $2}' "$slog")"
uncorrected="$(awk '/^seu_single_fault_uncorrected /{print $2}' "$slog")"
observable="$(awk '/^seu_single_fault_observable /{print $2}' "$slog")"
double_bits="$(awk '/^seu_double_fault_voted_mismatch_bits /{print $2}' "$slog")"
[ "$trials" = "$expected_gate_assigns" ] || fail "SEU trials $trials != 3*gates_per_plane $expected_gate_assigns"
[ "$corrected" = "$trials" ] || fail "SEU correction count $corrected != trials $trials"
[ "$uncorrected" = "0" ] || fail "SEU uncorrected count != 0"
[ -n "$observable" ] && [ "$observable" -gt 0 ] || fail "no observable single-plane fault"
[ -n "$double_bits" ] && [ "$double_bits" -gt 0 ] || fail "double-fault negative control did not produce a mismatch"
assert_has "$WD/core_kinetics_seu.json" '"mode": "exhaustive_tmr_fault_injection"'
assert_has "$WD/core_kinetics_seu.json" '"exhaustive": true'
assert_has "$WD/core_kinetics_seu.json" '"fault_sites_total": '"$expected_gate_assigns"
assert_has "$WD/core_kinetics_seu.json" '"single_fault_trials": '"$expected_gate_assigns"
assert_has "$WD/core_kinetics_seu.json" '"single_fault_uncorrected": 0'
assert_has "$WD/core_kinetics_seu.json" '"single_fault_coverage_pct": 100.0000'
assert_has "$WD/core_kinetics_seu.json" '"double_fault_negative_control_pass": 1'
assert_has "$WD/core_kinetics_seu.json" '"fail_closed": 1'
echo "PASS exhaustive SEU: single_fault_trials=$trials coverage=100.0000% corrected=$corrected uncorrected=$uncorrected observable=$observable double_fault_mismatch_bits=$double_bits fail_closed=1"

# 4. Offline air-gapped requirement-level assurance evidence package.
"$TOOL" manifest "$WD" "$WD/assurance_manifest.json" --standard-map > "$ART/logs/assurance_manifest.log" 2>&1 || fail "assurance manifest emit failed"
mlog="$ART/logs/assurance_manifest.log"
assert_line "$mlog" "manifest_mode air_gapped_verification_manifest"
assert_line "$mlog" "manifest_format fission-rev-assurance-v2"
assert_line "$mlog" "manifest_requirements_mapped 16"
assert_line "$mlog" "manifest_standards_mapped 3"
assert_line "$mlog" "manifest_network_used 0"
assert_line "$mlog" "manifest_certification not_issued_by_independent_authority"
assert_line "$mlog" "manifest_certification_claimed 0"
assert_line "$mlog" "manifest_tmr_structural_equivalence 1"
assert_line "$mlog" "manifest_seu_exhaustive 1"
assert_line "$mlog" "manifest_seu_trials $expected_gate_assigns"
assert_line "$mlog" "manifest_seu_coverage_pct 100.0000"
assert_line "$mlog" "offline_verify 1"
assert_line "$mlog" "result ok"
manifest="$WD/assurance_manifest.json"
need_file "$manifest"
assert_has "$manifest" '"format": "fission-rev-assurance-v2"'
assert_has "$manifest" '"package_class": "technical_assurance_evidence_package"'
assert_has "$manifest" '"certification": "not_issued_by_independent_authority"'
assert_has "$manifest" '"certification_claimed": false'
assert_has "$manifest" '"intended_review": "independent licensee/regulator V&V review"'
assert_has "$manifest" '"network_used": false'
assert_has "$manifest" '"requirements_mapped": 16'
assert_has "$manifest" '"technical_summary"'
assert_has "$manifest" '"seu_exhaustive": true'
assert_has "$manifest" '"seu_single_fault_trials": '"$expected_gate_assigns"
assert_has "$manifest" '"seu_single_fault_uncorrected": 0'
assert_has "$manifest" '"tmr_structural_equivalence_proved": true'
assert_has "$manifest" '"standard": "IEEE Std 603"'
assert_has "$manifest" '"standard": "IEC 61513"'
assert_has "$manifest" '"standard": "NQA-1"'
assert_has "$manifest" '"requirement_id": "IEEE603-5.1-SINGLE-FAILURE"'
assert_has "$manifest" '"requirement_id": "IEEE603-5.6-INDEPENDENCE"'
assert_has "$manifest" '"requirement_id": "IEC61513-6.2.6-VALIDATION"'
assert_has "$manifest" '"requirement_id": "NQA1-REQ11-TEST-CONTROL"'
assert_has "$manifest" '"requirement_id": "NQA1-SUBPART2.7-SOFTWARE-QA"'
assert_has "$manifest" '"status": "pass"'
assert_has "$manifest" '"status": "evidence-present"'
assert_has "$manifest" '"tmr_structural_verilog"'
assert_has "$manifest" '"tmr_structural_proof"'
assert_has "$manifest" '"rev_emit_netlist"'
assert_has "$manifest" '"seu_report"'
assert_has "$manifest" '"energy_certificate"'
grep -q 'Requirement-level technical assurance evidence package for independent licensee/regulator review; no regulatory certification' "$manifest" || fail "manifest lacks explicit independent-review scope"
"$TOOL" verify-manifest "$manifest" > "$ART/logs/assurance_verify.log" 2>&1 || fail "assurance manifest verification failed"
vlog2="$ART/logs/assurance_verify.log"
assert_line "$vlog2" "manifest_format fission-rev-assurance-v2"
assert_line "$vlog2" "manifest_verified 1"
assert_line "$vlog2" "manifest_requirements_mapped 16"
assert_line "$vlog2" "manifest_standards_mapped 3"
assert_line "$vlog2" "manifest_airgap_offline 1"
assert_line "$vlog2" "manifest_certification not_issued_by_independent_authority"
assert_line "$vlog2" "manifest_certification_claimed 0"
assert_line "$vlog2" "manifest_tmr_structural_equivalence 1"
assert_line "$vlog2" "manifest_seu_exhaustive 1"
assert_line "$vlog2" "manifest_seu_trials $expected_gate_assigns"
assert_line "$vlog2" "manifest_seu_coverage_pct 100.0000"
assert_line "$vlog2" "result ok"
echo "PASS air-gapped evidence package verify: all artifact hashes match; 16 requirements mapped to IEEE 603 / IEC 61513 / NQA-1; exhaustive SEU and TMR proof validated; certification not self-claimed"

# Tampered manifest hash must be rejected.
sed 's/"sha256": "[0-9a-f]/"sha256": "0/' "$manifest" > "$WD/assurance_manifest_tampered.json"
set +e
"$TOOL" verify-manifest "$WD/assurance_manifest_tampered.json" > "$ART/logs/assurance_verify_tampered.log" 2>&1
tamper_rc=$?
set -e
[ "$tamper_rc" -ne 0 ] || fail "tampered assurance manifest was accepted"
assert_has "$ART/logs/assurance_verify_tampered.log" "result fail"
grep -q 'SHA-256 mismatch' "$ART/logs/assurance_verify_tampered.log" || fail "tampered manifest did not report SHA-256 mismatch"
echo "PASS tampered manifest rejected (rc=$tamper_rc)"

# Manifest cannot claim self-certification.
sed 's/not_issued_by_independent_authority/self_certified/' "$manifest" > "$WD/assurance_manifest_selfcert.json"
set +e
"$TOOL" verify-manifest "$WD/assurance_manifest_selfcert.json" > "$ART/logs/assurance_verify_selfcert.log" 2>&1
selfcert_rc=$?
set -e
[ "$selfcert_rc" -ne 0 ] || fail "manifest self-certification claim was accepted"
assert_has "$ART/logs/assurance_verify_selfcert.log" "result fail"
grep -q 'certification scope must be not_issued_by_independent_authority' "$ART/logs/assurance_verify_selfcert.log" || fail "self-certified manifest did not report certification scope error"
echo "PASS self-certification claim rejected (rc=$selfcert_rc)"

echo "== prove_assurance PASS =="
