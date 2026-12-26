#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_zk_monitor =="

check_kernel src/zk_monitor.cy "$ART/logs/zk_monitor_check.log"
revcheck_kernel src/zk_monitor.cy "$ART/logs/zk_monitor_revcheck.log"
rev_emit_kernel src/zk_monitor.cy zk_monitor
run_kernel src/zk_monitor.cy "$ART/logs/zk_monitor_run.log"
log="$ART/logs/zk_monitor_run.log"
assert_line "$log" "zk_monitor_fields 42"
assert_line "$log" "spatial_dimensions 3"
assert_line "$log" "live_core_lanes 8"
assert_line "$log" "sensor_lanes 8"
assert_line "$log" "secret_pad_lanes 8"
assert_line "$log" "challenge_lanes 8"
assert_line "$log" "response_lanes 8"
assert_line "$log" "symmetric_transform_t_lanes 40"
assert_line "$log" "monitor_ticks 16"
assert_line "$log" "rewound_ticks 0"
assert_line "$log" "sensor_match 1"
assert_line "$log" "valid_proof 1"
assert_line "$log" "tampered_proof_rejected 1"
assert_line "$log" "wrong_challenge_rejected 1"
assert_line "$log" "wrong_secret_rejected 1"
assert_line "$log" "tampered_response_rejected 1"
assert_line "$log" "energy_drift 0"
assert_line "$log" "stored_snapshots 0"
assert_line "$log" "rewind_max_delta 0"
assert_line "$log" "recovered 1"
assert_line "$log" "uncall_rewind 1"
assert_line "$log" "result ok"

# The public runtime receipt must not print raw secret-pad fields or values.
if grep -Eq '^state ' "$log"; then
  fail "zk_monitor run log printed raw state lines"
fi
for secret in 211 223 227 229 233 239 241 251; do
  if grep -Eq -- "(^|[^0-9])-${secret}([^0-9]|$)" "$log"; then
    fail "zk_monitor public run log leaked secret value -$secret"
  fi
done
for value in 101 102 103 104 105 106 107 108; do
  if grep -Eq -- "(^|[^0-9])${value}([^0-9]|$)" "$log"; then
    fail "unexpected field value $value in zk_monitor public receipt"
  fi
done
echo "PASS zk_monitor kernel: reversible live monitor, valid proof, computed tamper/challenge/secret rejection, secret redacted, rewind max|Δ|=0"

ane_parity zk_monitor examples/zk_monitor_data.txt examples/zk_monitor_monitor_step_vm.cy 150
verilog_kernel src/zk_monitor.cy monitor_step examples/zk_monitor_monitor_step.vec examples/zk_monitor_monitor_step_vm.cy zk_monitor
diff -u "$ART/logs/zk_monitor_sim_only.out" "$ART/logs/zk_monitor_ane.out" > "$ART/logs/zk_monitor_three_plane.diff" || fail "three-plane parity mismatch (Verilog vs ANE) for zk_monitor"
echo "PASS three-plane parity zk_monitor: Verilog sim == Coyote VM == HWX/e5rt ANE"

rustc -O tools/zk_monitor.rs -o build/zk_monitor
seed="zk-live-core-monitor-secret-seed-v1"
message="live-core-monitor-round-2026"
"$ROOT/build/zk_monitor" "$seed" "$message" > "$ART/logs/zk_monitor_zk.log" || fail "zk_monitor ZK proof failed"
zklog="$ART/logs/zk_monitor_zk.log"
assert_line "$zklog" "zk_scheme schnorr_fiat_shamir_sha256"
assert_line "$zklog" "zk_group safe_prime_64"
assert_line "$zklog" "zk_generator 4"
assert_line "$zklog" "zk_prime 18446744073709550147"
assert_line "$zklog" "zk_valid_proof 1"
assert_line "$zklog" "zk_wrong_key_reject 1"
assert_line "$zklog" "zk_tampered_challenge_reject 1"
assert_line "$zklog" "zk_tampered_response_reject 1"
assert_line "$zklog" "zk_wrong_message_reject 1"
assert_line "$zklog" "zk_replay_deterministic 1"
assert_line "$zklog" "zk_secret_in_transcript 0"
assert_line "$zklog" "result ok"
if grep -Fq -- "$seed" "$zklog"; then fail "seed leaked into ZK transcript"; fi
grep -q '^zk_transcript_sha256 [0-9a-f]\{64\}$' "$zklog" || fail "missing transcript digest"

"$ROOT/build/zk_monitor" "$seed" "$message" > "$ART/logs/zk_monitor_zk_replay.log" || fail "ZK replay failed"
diff -u "$zklog" "$ART/logs/zk_monitor_zk_replay.log" > "$ART/logs/zk_monitor_zk_replay.diff" || fail "ZK proof is not deterministic"
"$ROOT/build/zk_monitor" "$seed" "different-monitor-round" > "$ART/logs/zk_monitor_zk_other.log" || fail "ZK proof with second message failed"
if diff -q "$zklog" "$ART/logs/zk_monitor_zk_other.log" >/dev/null; then
  fail "ZK transcript did not change for a different message"
fi
echo "PASS zk_monitor proof: Schnorr/Fiat-Shamir over 64-bit safe-prime subgroup, valid/replay/determinism, wrong-key/challenge/response/message rejected, secret absent from transcript"
echo "== prove_zk_monitor PASS =="
