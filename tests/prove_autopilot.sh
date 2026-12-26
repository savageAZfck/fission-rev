#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_autopilot =="
check_kernel src/reactor_autopilot.cy "$ART/logs/autopilot_check.log"
revcheck_kernel src/reactor_autopilot.cy "$ART/logs/autopilot_revcheck.log"
rev_emit_kernel src/reactor_autopilot.cy reactor_autopilot
run_kernel src/reactor_autopilot.cy "$ART/logs/autopilot_run.log"
log="$ART/logs/autopilot_run.log"
assert_line "$log" "reactor_autopilot_fields 40"
assert_line "$log" "fault_scenarios 4"
assert_line "$log" "fault_names stuck_rod,sensor_spoof,loss_of_coolant,demand_surge"
assert_line "$log" "controller_kind fail_closed_envelope"
assert_line "$log" "safety_envelope hw_metric<=40,sensor_diff<=20,demand<=20"
assert_line "$log" "negative_control_unsafe_commits 4"
assert_line "$log" "protected_unsafe_commits 0"
assert_line "$log" "safe_commits 16"
assert_line "$log" "scram_actions 2"
assert_line "$log" "reject_sensor_actions 1"
assert_line "$log" "load_shed_actions 1"
assert_line "$log" "alibi_actions 16"
assert_line "$log" "rewind_checks 4"
assert_line "$log" "stored_snapshots 0"
assert_line "$log" "rewind_max_delta 0"
assert_line "$log" "rewind_recovered 1"
assert_line "$log" "uncall_rewind 1"
assert_line "$log" "result ok"
[ "$(grep -c '^alibi_begin ' "$log")" = "16" ] || fail "alibi block count != 16"
[ "$(grep -c '^alibi_scenario ' "$log")" = "16" ] || fail "alibi scenario field count != 16"
[ "$(grep -c '^alibi_decision 1$' "$log")" = "2" ] || fail "scram decision count != 2"
[ "$(grep -c '^alibi_decision 2$' "$log")" = "1" ] || fail "reject_sensor decision count != 1"
[ "$(grep -c '^alibi_decision 3$' "$log")" = "1" ] || fail "load_shed decision count != 1"
echo "PASS reactor_autopilot: 4 computed fault scenarios, negative control unsafe=4, protected unsafe=0, exact rewind"

rustc -O "$ROOT/tools/autopilot_alibi.rs" -o "$ROOT/build/autopilot_alibi"
cert="$ART/certs/autopilot_alibi.txt"
"$ROOT/build/autopilot_alibi" build "$log" > "$cert" || fail "autopilot_alibi build failed"
assert_line "$cert" "alibi_scheme sha256_hash_chain_hmac_sha256"
assert_line "$cert" "alibi_key demo_domain_key_v1"
assert_line "$cert" "alibi_events 16"
assert_line "$cert" "alibi_scenarios 4"
assert_line "$cert" "alibi_unsafe_commits 0"
assert_line "$cert" "alibi_rules_ok 1"
assert_line "$cert" "alibi_verify 1"
[ "$(grep -c '^alibi_action ' "$cert")" = "16" ] || fail "alibi certificate action count != 16"
[ "$(grep -c '^alibi_chain ' "$cert")" = "16" ] || fail "alibi certificate chain count != 16"
grep -Eq '^alibi_chain_head [0-9a-f]{64}$' "$cert" || fail "missing alibi_chain_head"
grep -Eq '^alibi_signature [0-9a-f]{64}$' "$cert" || fail "missing alibi_signature"
"$ROOT/build/autopilot_alibi" verify "$cert" > "$ART/logs/autopilot_alibi_verify.log" 2>&1 || fail "autopilot_alibi verify failed"
vlog="$ART/logs/autopilot_alibi_verify.log"
assert_line "$vlog" "alibi_events 16"
assert_line "$vlog" "alibi_rules_ok 1"
assert_line "$vlog" "alibi_unsafe_commits 0"
assert_line "$vlog" "alibi_verify 1"
assert_line "$vlog" "alibi_tamper_status clean"
echo "PASS autopilot alibi: independent safety-envelope replay, SHA-256 chain, HMAC-SHA-256 signature verified"

"$COYOTE" run src/reactor_autopilot.cy --cpu > "$ART/logs/autopilot_run2.log" 2>&1 || fail "second autopilot run failed"
"$ROOT/build/autopilot_alibi" build "$ART/logs/autopilot_run2.log" > "$ART/certs/autopilot_alibi_run2.txt" || fail "second alibi build failed"
cmp -s "$cert" "$ART/certs/autopilot_alibi_run2.txt" || fail "autopilot alibi is not deterministic across runs"
echo "PASS autopilot alibi determinism: two independent kernel runs produce identical chain and signature"

awk '/^alibi_action 0 / {print "alibi_action 0 0|1|0|1|63|0|4|1|0|4|0"; next} {print}' "$cert" > "$ART/certs/autopilot_alibi_tampered_action.txt"
set +e
"$ROOT/build/autopilot_alibi" verify "$ART/certs/autopilot_alibi_tampered_action.txt" > "$ART/logs/autopilot_alibi_tamper_action.log" 2>&1
tamper_action_rc=$?
set -e
[ "$tamper_action_rc" -ne 0 ] || fail "tampered alibi action was accepted"
assert_has "$ART/logs/autopilot_alibi_tamper_action.log" "autopilot_alibi:"
echo "PASS autopilot alibi tamper: modified action rejected (rc=$tamper_action_rc)"

awk '/^alibi_chain_head / {print "alibi_chain_head 0000000000000000000000000000000000000000000000000000000000000000"; next} {print}' "$cert" > "$ART/certs/autopilot_alibi_tampered_head.txt"
set +e
"$ROOT/build/autopilot_alibi" verify "$ART/certs/autopilot_alibi_tampered_head.txt" > "$ART/logs/autopilot_alibi_tamper_head.log" 2>&1
tamper_head_rc=$?
set -e
[ "$tamper_head_rc" -ne 0 ] || fail "tampered alibi chain head was accepted"
assert_has "$ART/logs/autopilot_alibi_tamper_head.log" "alibi_chain_head mismatch"
echo "PASS autopilot alibi tamper: modified chain head rejected (rc=$tamper_head_rc)"

awk '/^alibi_signature / {print "alibi_signature 0000000000000000000000000000000000000000000000000000000000000000"; next} {print}' "$cert" > "$ART/certs/autopilot_alibi_tampered_sig.txt"
set +e
"$ROOT/build/autopilot_alibi" verify "$ART/certs/autopilot_alibi_tampered_sig.txt" > "$ART/logs/autopilot_alibi_tamper_sig.log" 2>&1
tamper_sig_rc=$?
set -e
[ "$tamper_sig_rc" -ne 0 ] || fail "tampered alibi signature was accepted"
assert_has "$ART/logs/autopilot_alibi_tamper_sig.log" "alibi_signature mismatch"
echo "PASS autopilot alibi tamper: modified signature rejected (rc=$tamper_sig_rc)"

ane_parity reactor_autopilot examples/reactor_autopilot_data.txt examples/reactor_autopilot_autopilot_step_vm.cy 150
verilog_kernel src/reactor_autopilot.cy autopilot_step examples/reactor_autopilot_autopilot_step.vec examples/reactor_autopilot_autopilot_step_vm.cy reactor_autopilot
echo "== prove_autopilot PASS =="
