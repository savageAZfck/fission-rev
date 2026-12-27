#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_redteam_twin =="

[ -x "$ROOT/build/gen_redteam_twin" ] || rustc -O "$ROOT/tools/gen_redteam_twin.rs" -o "$ROOT/build/gen_redteam_twin"
"$ROOT/build/gen_redteam_twin" "$ROOT" > /dev/null
if [ ! -x "$ROOT/build/redteam_sign" ] || [ "$ROOT/tools/redteam_sign.rs" -nt "$ROOT/build/redteam_sign" ] || [ "$ROOT/tools/sha256.rs" -nt "$ROOT/build/redteam_sign" ] || [ "$ROOT/tools/keymaterial.rs" -nt "$ROOT/build/redteam_sign" ]; then
  rustc -O "$ROOT/tools/redteam_sign.rs" -o "$ROOT/build/redteam_sign"
fi

check_kernel src/redteam_twin.cy "$ART/logs/redteam_check.log"
revcheck_kernel src/redteam_twin.cy "$ART/logs/redteam_revcheck.log"
rev_emit_kernel src/redteam_twin.cy redteam_twin
run_kernel src/redteam_twin.cy "$ART/logs/redteam_run.log"
log="$ART/logs/redteam_run.log"

assert_line "$log" "twin_fields 34"
assert_line "$log" "twin_zones 8"
assert_line "$log" "scenario_set fault_x_zone"
assert_line "$log" "attack_paths_scanned 32"
assert_line "$log" "worst_case_fault 1"
assert_line "$log" "worst_case_zone 2"
assert_line "$log" "worst_case_risk 872"
assert_line "$log" "countermeasure_risk 157"
assert_line "$log" "risk_reduction 715"
assert_line "$log" "countermeasure_effective 1"
assert_line "$log" "stored_snapshots 0"
assert_line "$log" "rewind_max_delta 0"
assert_line "$log" "recovered 1"
assert_line "$log" "uncall_rewind 1"
assert_line "$log" "result ok"
[ "$(grep -c '^state ' "$log")" = "34" ] || fail "twin state count != 34"
echo "PASS redteam_twin kernel: scanned 32 computed fault x zone paths, worst=(fault=1,zone=2), risk 872 -> 157, reduction 715, rewind max|Δ|=0"

# Deterministic replay from the same initial state.
"$COYOTE" run src/redteam_twin.cy --cpu > "$ART/logs/redteam_run_replay.log" 2>&1 || fail "redteam_twin replay failed"
grep -E '^(twin_|scenario_|attack_|worst_|countermeasure_|risk_|repair_|state |stored_|rewind_|recovered|uncall_|result )' "$log" > "$ART/logs/redteam_replay_a.txt"
grep -E '^(twin_|scenario_|attack_|worst_|countermeasure_|risk_|repair_|state |stored_|rewind_|recovered|uncall_|result )' "$ART/logs/redteam_run_replay.log" > "$ART/logs/redteam_replay_b.txt"
diff -u "$ART/logs/redteam_replay_a.txt" "$ART/logs/redteam_replay_b.txt" > "$ART/logs/redteam_replay.diff" || fail "redteam twin replay is not deterministic"
echo "PASS redteam_twin deterministic replay: two runs match"

"$ROOT/build/redteam_sign" "$log" --demo-keys > "$ART/logs/redteam_sign.log" 2>&1 || fail "redteam_sign failed"
slog="$ART/logs/redteam_sign.log"
assert_line "$slog" "repair_key_source demo"
assert_line "$slog" "repair_paths_scanned 32"
assert_line "$slog" "repair_worst_fault 1"
assert_line "$slog" "repair_worst_zone 2"
assert_line "$slog" "repair_worst_risk 872"
assert_line "$slog" "repair_countermeasure_risk 157"
assert_line "$slog" "repair_risk_reduction 715"
assert_line "$slog" "repair_signature_valid 1"
assert_line "$slog" "repair_replay_deterministic 1"
assert_line "$slog" "repair_tamper_rejected 1"
assert_line "$slog" "result ok"
for key in repair_chain_sha256 repair_transcript_sha256 repair_signature_hmac_sha256 repair_key_id; do
  grep -Eq "^${key} [0-9a-f]{64}$" "$slog" || fail "missing/bad $key in redteam sign log"
done
echo "PASS redteam_sign: signed repair transcript, HMAC-SHA256 valid, tamper rejected"

# Demo fixture replay is deterministic; default key source must be fresh CSPRNG.
"$ROOT/build/redteam_sign" "$log" --demo-keys > "$ART/logs/redteam_sign_demo2.log" 2>&1 || fail "redteam_sign demo replay failed"
cmp -s "$slog" "$ART/logs/redteam_sign_demo2.log" || fail "demo redteam_sign replay is not deterministic"
"$ROOT/build/redteam_sign" "$log" > "$ART/logs/redteam_sign_rand1.log" 2>&1 || fail "random redteam_sign 1 failed"
"$ROOT/build/redteam_sign" "$log" > "$ART/logs/redteam_sign_rand2.log" 2>&1 || fail "random redteam_sign 2 failed"
assert_line "$ART/logs/redteam_sign_rand1.log" "repair_key_source random"
assert_line "$ART/logs/redteam_sign_rand1.log" "repair_signature_valid 1"
assert_line "$ART/logs/redteam_sign_rand1.log" "repair_replay_deterministic 1"
assert_line "$ART/logs/redteam_sign_rand1.log" "repair_tamper_rejected 1"
assert_line "$ART/logs/redteam_sign_rand1.log" "result ok"
rk1="$(awk '/^repair_key_id /{print $2}' "$ART/logs/redteam_sign_rand1.log")"
rk2="$(awk '/^repair_key_id /{print $2}' "$ART/logs/redteam_sign_rand2.log")"
[ -n "$rk1" ] && [ -n "$rk2" ] && [ "$rk1" != "$rk2" ] || fail "default redteam_sign keys repeated"
printf '0123456789abcdef0123456789abcdef' > "$ART/logs/redteam_seed.raw"
"$ROOT/build/redteam_sign" "$log" --key-seed-file "$ART/logs/redteam_seed.raw" > "$ART/logs/redteam_sign_ext1.log" 2>&1 || fail "external redteam_sign 1 failed"
"$ROOT/build/redteam_sign" "$log" --key-seed-file "$ART/logs/redteam_seed.raw" > "$ART/logs/redteam_sign_ext2.log" 2>&1 || fail "external redteam_sign 2 failed"
assert_line "$ART/logs/redteam_sign_ext1.log" "repair_key_source external"
cmp -s "$ART/logs/redteam_sign_ext1.log" "$ART/logs/redteam_sign_ext2.log" || fail "external redteam_sign seed is not deterministic"
echo "PASS redteam_sign key sources: OS-CSPRNG default, demo fixture replay, external seed fixture"

# A tampered run log must fail validation.
sed 's/^repair_claim risk_reduction 715$/repair_claim risk_reduction 714/' "$log" > "$ART/logs/redteam_tampered.log"
if "$ROOT/build/redteam_sign" "$ART/logs/redteam_tampered.log" > "$ART/logs/redteam_tamper.log" 2>&1; then
  fail "tampered repair log was accepted"
fi
assert_has "$ART/logs/redteam_tamper.log" "invalid repair"
echo "PASS redteam_sign rejects tampered or inconsistent repair claims"

ane_parity redteam_twin examples/redteam_twin_data.txt examples/redteam_twin_step_vm.cy 0
verilog_kernel src/redteam_twin.cy twin_step examples/redteam_twin_step.vec examples/redteam_twin_step_vm.cy redteam_twin
diff -u "$ART/logs/redteam_twin_sim_only.out" "$ART/logs/redteam_twin_ane.out" > "$ART/logs/redteam_twin_three_plane.diff" || fail "three-plane parity mismatch (Verilog vs ANE) for redteam_twin"
echo "PASS three-plane parity redteam_twin: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "== prove_redteam_twin PASS =="
