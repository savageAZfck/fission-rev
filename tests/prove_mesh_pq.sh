#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_mesh_pq =="
check_kernel src/reactor_mesh_pq.cy "$ART/logs/mesh_pq_check.log"
revcheck_kernel src/reactor_mesh_pq.cy "$ART/logs/mesh_pq_revcheck.log"
rev_emit_kernel src/reactor_mesh_pq.cy reactor_mesh_pq
run_kernel src/reactor_mesh_pq.cy "$ART/logs/mesh_pq_run.log"
log="$ART/logs/mesh_pq_run.log"
assert_line "$log" "mesh_pq_assemblies 160"
assert_line "$log" "mesh_pq_shards 5"
assert_line "$log" "mesh_pq_shard_assemblies 32"
assert_line "$log" "mesh_pq_byzantine_tolerance 1"
assert_line "$log" "mesh_pq_seam_lanes 32"
assert_line "$log" "mesh_pq_seam_state_max_delta 0"
assert_line "$log" "mesh_pq_boundary_continuity true"
assert_line "$log" "mesh_pq_translation_invariant_seam 1"
assert_line "$log" "mesh_pq_stored_snapshots 0"
assert_line "$log" "mesh_pq_rewind_max_delta 0"
assert_line "$log" "mesh_pq_recovered 1"
assert_line "$log" "mesh_pq_uncall_rewind 1"
for k in 0 1 2 3 4; do
  [ "$(grep -c "^shard_state $k " "$log")" = "32" ] || fail "shard $k state count != 32"
done
echo "PASS reactor_mesh_pq kernel: 5 shards, 160 cells, seam max|Δ|=0, rewind max|Δ|=0"

if [ ! -x "$ROOT/build/mesh_pq" ] || [ "$ROOT/tools/mesh_pq.rs" -nt "$ROOT/build/mesh_pq" ] || [ "$ROOT/tools/sha256.rs" -nt "$ROOT/build/mesh_pq" ] || [ "$ROOT/tools/keymaterial.rs" -nt "$ROOT/build/mesh_pq" ]; then
  rustc -O "$ROOT/tools/mesh_pq.rs" -o "$ROOT/build/mesh_pq"
fi
"$ROOT/build/mesh_pq" "$log" --demo-keys > "$ART/logs/mesh_pq_tool.log" 2>&1 || fail "mesh_pq tool failed"
tlog="$ART/logs/mesh_pq_tool.log"
assert_line "$tlog" "mesh_pq_scheme lamport_sha256_256bit"
assert_line "$tlog" "mesh_pq_key_source demo"
grep -Eq '^mesh_pq_key_id [0-9a-f]{64}$' "$tlog" || fail "bad mesh_pq_key_id"
assert_line "$tlog" "mesh_pq_shards 5"
assert_line "$tlog" "mesh_pq_quorum 3"
assert_line "$tlog" "mesh_pq_epoch 7"
assert_line "$tlog" "mesh_pq_seam_lanes 32"
assert_line "$tlog" "mesh_pq_seam_continuity_max_delta 0"
assert_line "$tlog" "mesh_pq_valid_signatures 5"
assert_line "$tlog" "mesh_pq_quorum_reached 1"
assert_line "$tlog" "mesh_pq_byzantine_tolerance 1"
assert_line "$tlog" "mesh_pq_compromised_vote_rejected 1"
assert_line "$tlog" "mesh_pq_tamper_rejected 1"
assert_line "$tlog" "mesh_pq_replay_rejected 1"
assert_line "$tlog" "mesh_pq_lost_link_reconcile 1"
assert_line "$tlog" "mesh_pq_pq_verify 1"
assert_line "$tlog" "result ok"
assert_line "$tlog" "mesh_pq_honest_votes 4"
grep -Eq '^mesh_pq_reconciled_sha256 [0-9a-f]{64}$' "$tlog" || fail "bad reconciled digest"
echo "PASS mesh_pq tool: Lamport SHA-256 votes, 3-of-5 quorum, 1 compromised shard, tamper+replay rejected, lost-link reconcile"

# Default key source must be fresh OS-CSPRNG; external seed file must be deterministic.
"$ROOT/build/mesh_pq" "$log" > "$ART/logs/mesh_pq_tool_rand1.log" 2>&1 || fail "random mesh_pq 1 failed"
"$ROOT/build/mesh_pq" "$log" > "$ART/logs/mesh_pq_tool_rand2.log" 2>&1 || fail "random mesh_pq 2 failed"
assert_line "$ART/logs/mesh_pq_tool_rand1.log" "mesh_pq_key_source random"
assert_line "$ART/logs/mesh_pq_tool_rand1.log" "mesh_pq_pq_verify 1"
assert_line "$ART/logs/mesh_pq_tool_rand2.log" "mesh_pq_key_source random"
rk1="$(awk '/^mesh_pq_key_id /{print $2}' "$ART/logs/mesh_pq_tool_rand1.log")"
rk2="$(awk '/^mesh_pq_key_id /{print $2}' "$ART/logs/mesh_pq_tool_rand2.log")"
[ -n "$rk1" ] && [ -n "$rk2" ] && [ "$rk1" != "$rk2" ] || fail "default mesh_pq keys repeated"
printf '0123456789abcdef0123456789abcdef' > "$ART/logs/mesh_seed.raw"
"$ROOT/build/mesh_pq" "$log" --key-seed-file "$ART/logs/mesh_seed.raw" > "$ART/logs/mesh_pq_tool_ext1.log" 2>&1 || fail "external mesh_pq 1 failed"
"$ROOT/build/mesh_pq" "$log" --key-seed-file "$ART/logs/mesh_seed.raw" > "$ART/logs/mesh_pq_tool_ext2.log" 2>&1 || fail "external mesh_pq 2 failed"
assert_line "$ART/logs/mesh_pq_tool_ext1.log" "mesh_pq_key_source external"
cmp -s "$ART/logs/mesh_pq_tool_ext1.log" "$ART/logs/mesh_pq_tool_ext2.log" || fail "external mesh_pq seed is not deterministic"
echo "PASS mesh_pq key sources: random OS-CSPRNG default and deterministic external seed"

for k in 0 1 2 3 4; do
  ane_parity "reactor_mesh_pq_shard_${k}" "examples/reactor_mesh_pq_shard_${k}_data.txt" "examples/reactor_mesh_pq_shard_${k}_step_vm.cy" 0
done
for k in 0 4; do
  tag="reactor_mesh_pq_shard_${k}"
  verilog_kernel src/reactor_mesh_pq.cy "shard_pq_${k}_step" "examples/reactor_mesh_pq_shard_${k}_step.vec" "examples/reactor_mesh_pq_shard_${k}_step_vm.cy" "$tag"
  diff -u "$ART/logs/${tag}_sim_only.out" "$ART/logs/${tag}_ane.out" > "$ART/logs/${tag}_three_plane.diff" || fail "three-plane parity mismatch for $tag"
  echo "PASS three-plane parity $tag: Verilog == VM == ANE"
done
echo "== prove_mesh_pq PASS =="
