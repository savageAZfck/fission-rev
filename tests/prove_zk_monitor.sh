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

rustc -O "$ROOT/tools/zk_monitor.rs" -o "$ROOT/build/zk_monitor"
ZK="$ROOT/build/zk_monitor"
message="live-core-monitor-round-2026"

# Deterministic offline fixture reproduction requires the explicit --demo-keys flag.
"$ZK" --demo-keys "$message" > "$ART/logs/zk_monitor_zk.log" || fail "zk_monitor ZK proof failed"
zklog="$ART/logs/zk_monitor_zk.log"
assert_line "$zklog" "zk_scheme schnorr_fiat_shamir_secp256k1_sha256"
assert_line "$zklog" "zk_group secp256k1"
assert_line "$zklog" "zk_key_mode demo"
assert_line "$zklog" "zk_order_bits 256"
assert_line "$zklog" "zk_security_level_bits 128"
assert_line "$zklog" "zk_curve_a 0"
assert_line "$zklog" "zk_curve_b 7"
assert_line "$zklog" "zk_order fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141"
assert_line "$zklog" "zk_prime fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f"
assert_line "$zklog" "zk_generator 0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8"
assert_line "$zklog" "zk_generator_compressed 0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798"
assert_line "$zklog" "zk_implementation branchless_fixed_iteration_secp256k1"
assert_line "$zklog" "zk_ct_fixed_loop_256 1"
assert_line "$zklog" "zk_ct_branchless_modular_ops 1"
assert_line "$zklog" "zk_ct_branchless_point_ops 1"
assert_line "$zklog" "zk_ct_branchless_scalar_mul_always 1"
assert_line "$zklog" "zk_ct_source_audit_branch_free_arithmetic 1"
assert_line "$zklog" "zk_selftest_generator_on_curve 1"
assert_line "$zklog" "zk_selftest_2g_known_answer 1"
assert_line "$zklog" "zk_selftest_3g_known_answer 1"
assert_line "$zklog" "zk_selftest_nG_infinity 1"
assert_line "$zklog" "zk_selftest_nm1G_negG 1"
assert_line "$zklog" "zk_selftest_add_double_consistent 1"
assert_line "$zklog" "zk_selftest_field_inv 1"
assert_line "$zklog" "zk_selftest_infinity_cases 1"

# Static audit: the modular/field/point primitive section must contain no Rust
# control-flow branches or variable-time loops outside fixed for-loops.
ct_code="$(awk '/^fn mod_add/,/^fn point_uncompressed/' tools/zk_monitor.rs | sed 's://.*::')"
if printf '%s\n' "$ct_code" | grep -Eq '\b(if|match|while)\b'; then
  fail "branching control flow found in secp256k1 arithmetic/point primitive section"
fi
grep -Fq 'source-level constant-time' tools/zk_monitor.rs || fail "missing source-level constant-time design note"
if grep -Fq 'not fast or constant-time' tools/zk_monitor.rs; then
  fail "stale variable-time caveat remains in zk_monitor.rs"
fi
grep -Fq 'for i in 0..256' tools/zk_monitor.rs || fail "missing fixed 256-iteration loop"
grep -Fq 'for i in (0..256).rev()' tools/zk_monitor.rs || fail "missing fixed 256-bit ladder loop"
grep -Eq '^zk_public_y 04[0-9a-f]{128}$' "$zklog" || fail "bad uncompressed public key"
grep -Eq '^zk_public_y_compressed 0[23][0-9a-f]{64}$' "$zklog" || fail "bad compressed public key"
grep -Eq '^zk_commitment 04[0-9a-f]{128}$' "$zklog" || fail "bad uncompressed commitment"
grep -Eq '^zk_commitment_compressed 0[23][0-9a-f]{64}$' "$zklog" || fail "bad compressed commitment"
grep -Eq '^zk_challenge [0-9a-f]{64}$' "$zklog" || fail "bad challenge"
grep -Eq '^zk_response [0-9a-f]{64}$' "$zklog" || fail "bad response"
assert_line "$zklog" "zk_valid_proof 1"
assert_line "$zklog" "zk_wrong_key_reject 1"
assert_line "$zklog" "zk_tampered_challenge_reject 1"
assert_line "$zklog" "zk_tampered_response_reject 1"
assert_line "$zklog" "zk_wrong_message_reject 1"
assert_line "$zklog" "zk_replay_deterministic 1"
assert_line "$zklog" "zk_fresh_nonce_distinct 0"
assert_line "$zklog" "zk_secret_in_transcript 0"
assert_line "$zklog" "result ok"
if grep -Fq -- "fission-rev-zk-demo-keys" "$zklog"; then fail "demo seed leaked into ZK transcript"; fi
if grep -Fq -- "$message" "$zklog"; then fail "raw message leaked into ZK transcript"; fi
grep -q '^zk_transcript_sha256 [0-9a-f]\{64\}$' "$zklog" || fail "missing transcript digest"

"$ZK" --demo-keys "$message" > "$ART/logs/zk_monitor_zk_replay.log" || fail "ZK replay failed"
diff -u "$zklog" "$ART/logs/zk_monitor_zk_replay.log" > "$ART/logs/zk_monitor_zk_replay.diff" || fail "ZK proof is not deterministic"
"$ZK" --demo-keys "different-monitor-round" > "$ART/logs/zk_monitor_zk_other.log" || fail "ZK proof with second message failed"
if diff -q "$zklog" "$ART/logs/zk_monitor_zk_other.log" >/dev/null; then
  fail "ZK transcript did not change for a different message"
fi
echo "PASS zk_monitor secp256k1 fixture: known-answer G/2G/order checks, valid/replay/determinism, wrong-key/challenge/response/message rejected, secret absent"

# Explicit external key seed file: deterministic offline reproduction from 32-byte or hex seed.
printf '00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff\n' > "$ART/logs/zk_key_seed.hex"
"$ZK" --key-seed-file "$ART/logs/zk_key_seed.hex" "$message" > "$ART/logs/zk_monitor_zk_ext.log" || fail "ZK key-seed-file proof failed"
assert_line "$ART/logs/zk_monitor_zk_ext.log" "zk_key_mode external"
assert_line "$ART/logs/zk_monitor_zk_ext.log" "zk_valid_proof 1"
assert_line "$ART/logs/zk_monitor_zk_ext.log" "zk_replay_deterministic 1"
assert_line "$ART/logs/zk_monitor_zk_ext.log" "zk_secret_in_transcript 0"
assert_line "$ART/logs/zk_monitor_zk_ext.log" "result ok"
if grep -Fq '00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff' "$ART/logs/zk_monitor_zk_ext.log"; then
  fail "external seed hex leaked into ZK transcript"
fi
"$ZK" --key-seed-file "$ART/logs/zk_key_seed.hex" "$message" > "$ART/logs/zk_monitor_zk_ext_replay.log" || fail "ZK external replay failed"
diff -u "$ART/logs/zk_monitor_zk_ext.log" "$ART/logs/zk_monitor_zk_ext_replay.log" > "$ART/logs/zk_monitor_zk_ext_replay.diff" || fail "external key seed replay is not deterministic"
if diff -q "$zklog" "$ART/logs/zk_monitor_zk_ext.log" >/dev/null; then
  fail "external seed produced the same proof as demo seed"
fi
set +e
"$ZK" --demo-keys --key-seed-file "$ART/logs/zk_key_seed.hex" "$message" > "$ART/logs/zk_monitor_bad_flags.log" 2>&1
bad_flags_rc=$?
set -e
[ "$bad_flags_rc" -ne 0 ] || fail "mutually exclusive key flags were accepted"
echo "PASS zk_monitor explicit key seed file: deterministic external fixture, seed not leaked, conflicting flags rejected"

# Default mode: OS CSPRNG keys/nonces, no fixture flags. Several runs must differ and all verify.
rm -f "$ART/logs"/zk_monitor_zk_random_[0-9]*.log
for i in 1 2 3 4 5; do
  "$ZK" "$message" > "$ART/logs/zk_monitor_zk_random_${i}.log" || fail "ZK random proof $i failed"
done
for f in "$ART/logs"/zk_monitor_zk_random_[0-9]*.log; do
  assert_line "$f" "zk_key_mode random"
  assert_line "$f" "zk_implementation branchless_fixed_iteration_secp256k1"
  assert_line "$f" "zk_ct_branchless_scalar_mul_always 1"
  assert_line "$f" "zk_valid_proof 1"
  assert_line "$f" "zk_wrong_key_reject 1"
  assert_line "$f" "zk_tampered_challenge_reject 1"
  assert_line "$f" "zk_tampered_response_reject 1"
  assert_line "$f" "zk_wrong_message_reject 1"
  assert_line "$f" "zk_replay_deterministic 0"
  assert_line "$f" "zk_fresh_nonce_distinct 1"
  assert_line "$f" "zk_secret_in_transcript 0"
  assert_line "$f" "zk_selftest_nG_infinity 1"
  assert_line "$f" "zk_selftest_infinity_cases 1"
  assert_line "$f" "result ok"
done
rand_runs=$(ls "$ART/logs"/zk_monitor_zk_random_[0-9]*.log | wc -l | tr -d ' ')
[ "$rand_runs" = "5" ] || fail "expected 5 random proof transcripts, got $rand_runs"
if diff -q "$ART/logs/zk_monitor_zk_random_1.log" "$ART/logs/zk_monitor_zk_random_2.log" >/dev/null; then
  fail "two OS-CSPRNG runs produced identical transcripts"
fi
distinct_y=$(awk '/^zk_public_y /{print $2}' "$ART/logs"/zk_monitor_zk_random_[0-9]*.log | sort -u | wc -l | tr -d ' ')
[ "$distinct_y" = "5" ] || fail "OS-CSPRNG default reused a secret key across runs (distinct public keys=$distinct_y)"
distinct_tx=$(awk '/^zk_transcript_sha256 /{print $2}' "$ART/logs"/zk_monitor_zk_random_[0-9]*.log | sort -u | wc -l | tr -d ' ')
[ "$distinct_tx" = "5" ] || fail "OS-CSPRNG random transcript digests were not distinct"
echo "PASS zk_monitor default OS-CSPRNG: 5 random secret/nonce runs, distinct valid proofs and keys, all tamper checks reject, no fixture flag required"
echo "PASS zk_monitor proof: Schnorr/Fiat-Shamir over secp256k1 (256-bit prime order, SHA-256 Fiat-Shamir), branchless fixed-iteration constant-time design, 3G/add/inv/infinity known-answer checks, fixture replay and OS-CSPRNG default verified"
echo "== prove_zk_monitor PASS =="
