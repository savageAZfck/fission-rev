#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_archaeology =="
check_kernel src/neutron_archaeology.cy "$ART/logs/arch_check.log"
revcheck_kernel src/neutron_archaeology.cy "$ART/logs/arch_revcheck.log"
rev_emit_kernel src/neutron_archaeology.cy neutron_archaeology
run_kernel src/neutron_archaeology.cy "$ART/logs/arch_run.log"
log="$ART/logs/arch_run.log"
assert_line "$log" "neutron_archaeology_fields 26"
assert_line "$log" "history_bins 8"
assert_line "$log" "isotope_signature_bins 8"
assert_line "$log" "forward_model iso_i=truth_i+truth_{i+1}"
assert_line "$log" "inverse_solver_kind triangular_bidiagonal_exact"
assert_line "$log" "solver_sweeps 1"
assert_line "$log" "blind_start_error 62"
assert_line "$log" "recovered_error 0"
assert_line "$log" "truth_untouched 1"
assert_line "$log" "exact_history_recovered 1"
for pair in "0 12" "1 -7" "2 9" "3 -4" "4 11" "5 -6" "6 8" "7 -5"; do
  set -- $pair
  assert_line "$log" "recovered_history_$1 $2"
done
assert_line "$log" "noisy_case_error 6"
assert_line "$log" "noisy_case_detected 1"
assert_line "$log" "uncertainty_bound 6"
assert_line "$log" "stored_snapshots 0"
assert_line "$log" "rewind_max_delta 0"
assert_line "$log" "recovered 1"
assert_line "$log" "uncall_rewind 1"
assert_line "$log" "result ok"
echo "PASS neutron_archaeology: blind error 62 -> recovered error 0 on 8 history bins; noisy case detected with bound 6; exact rewind"

# Prove the inverse solver matrix does not read the hidden truth lanes: truth
# and isotope blocks are identity, and every est row has zero truth columns.
awk '
BEGIN { in_m = 0; r = 0 }
/^matrix$/ { in_m = 1; next }
/^extra / { in_m = 0; next }
in_m {
  for (c = 0; c < NF; c++) m[r, c] = $(c + 1)
  r++
}
END {
  if (r != 26) exit 1
  for (i = 0; i < 8; i++) {
    for (c = 0; c < 26; c++) {
      want = (i == c) ? 1 : 0
      if (m[i, c] != want) exit 2
      want_iso = ((8 + i) == c) ? 1 : 0
      if (m[8 + i, c] != want_iso) exit 3
    }
  }
  for (row = 16; row < 24; row++) {
    for (c = 0; c < 8; c++) {
      if (m[row, c] != 0) exit 4
    }
  }
}' examples/neutron_archaeology_data.txt || fail "inverse solver matrix depends on hidden truth lanes or bad identity blocks"
echo "PASS neutron_archaeology matrix: solver rows read only isotope/estimate lanes; hidden truth lanes untouched"

ane_parity neutron_archaeology examples/neutron_archaeology_data.txt examples/neutron_archaeology_archaeology_step_vm.cy 150
verilog_kernel src/neutron_archaeology.cy archaeology_step examples/neutron_archaeology_archaeology_step.vec examples/neutron_archaeology_archaeology_step_vm.cy neutron_archaeology
echo "== prove_archaeology PASS =="
