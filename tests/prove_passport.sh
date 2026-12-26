#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_passport =="
check_kernel src/fuel_passport.cy "$ART/logs/passport_check.log"
revcheck_kernel src/fuel_passport.cy "$ART/logs/passport_revcheck.log"
rev_emit_kernel src/fuel_passport.cy fuel_passport
run_kernel src/fuel_passport.cy "$ART/logs/passport_run.log"
log="$ART/logs/passport_run.log"
assert_line "$log" "passport_assemblies 8"
assert_line "$log" "passport_lifecycle_stages 5"
assert_line "$log" "passport_lifecycle_ok 1"
assert_line "$log" "passport_clone_rejected 1"
assert_line "$log" "passport_invalid_transition_rejected 1"
assert_line "$log" "passport_fingerprint_immutable 1"
assert_line "$log" "passport_stored_snapshots 0"
assert_line "$log" "passport_rewind_max_delta 0"
assert_line "$log" "passport_recovered 1"
assert_line "$log" "passport_uncall_rewind 1"
for kind in fp stage seal; do
  [ "$(grep -c "^passport_${kind} " "$log")" = "8" ] || fail "passport_${kind} count != 8"
done
echo "PASS fuel_passport kernel: 8 assemblies, 5 lifecycle stages, immutable fingerprints, clone/invalid transition rejected, rewind max|Δ|=0"

if [ ! -x "$ROOT/build/fuel_passport" ] || [ "$ROOT/tools/fuel_passport.rs" -nt "$ROOT/build/fuel_passport" ] || [ "$ROOT/tools/sha256.rs" -nt "$ROOT/build/fuel_passport" ]; then
  rustc -O "$ROOT/tools/fuel_passport.rs" -o "$ROOT/build/fuel_passport"
fi
"$ROOT/build/fuel_passport" "$log" > "$ART/logs/passport_tool.log" 2>&1 || fail "fuel_passport tool failed"
tlog="$ART/logs/passport_tool.log"
assert_line "$tlog" "passport_assemblies 8"
assert_line "$tlog" "passport_lifecycle_stages 5"
assert_line "$tlog" "passport_lifecycle_ok 1"
assert_line "$tlog" "passport_unique_fingerprints 1"
assert_line "$tlog" "passport_clone_rejected 1"
assert_line "$tlog" "passport_tamper_rejected 1"
assert_line "$tlog" "passport_lost_link_reconcile 1"
assert_line "$tlog" "passport_offline_verify 1"
assert_line "$tlog" "result ok"
grep -Eq '^passport_chain_root [0-9a-f]{64}$' "$tlog" || fail "bad passport chain root"
echo "PASS fuel_passport tool: SHA-256 assembly certs + 5-event lifecycle chain, tamper/clone rejected, offline lost-link reconcile"

ane_parity fuel_passport examples/fuel_passport_data.txt examples/fuel_passport_step_vm.cy 0
verilog_kernel src/fuel_passport.cy passport_step examples/fuel_passport_step.vec examples/fuel_passport_step_vm.cy fuel_passport
diff -u "$ART/logs/fuel_passport_sim_only.out" "$ART/logs/fuel_passport_ane.out" > "$ART/logs/fuel_passport_three_plane.diff" || fail "three-plane parity mismatch for fuel_passport"
echo "PASS three-plane parity fuel_passport: Verilog == VM == ANE"
echo "== prove_passport PASS =="
