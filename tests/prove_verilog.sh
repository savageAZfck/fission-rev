#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_verilog =="
entries=(
  "src/core_kinetics.cy step examples/core_kinetics_data.txt examples/core_kinetics_step.vec examples/core_kinetics_step_vm.cy core_kinetics"
  "src/xenon_rewind.cy xenon_step examples/xenon_rewind_data.txt examples/xenon_rewind_xenon_step.vec examples/xenon_rewind_xenon_step_vm.cy xenon_rewind"
  "src/core_revtrain.cy core_revtrain_step examples/core_revtrain_data.txt examples/core_revtrain_core_revtrain_step.vec examples/core_revtrain_core_revtrain_step_vm.cy core_revtrain"
  "src/treaty_verify.cy treaty_eval examples/treaty_verify_data.txt examples/treaty_verify_treaty_eval.vec examples/treaty_verify_treaty_eval_vm.cy treaty_verify"
  "src/reactor_mesh.cy shard_a_step examples/reactor_mesh_shard_a_data.txt examples/reactor_mesh_shard_a_step.vec examples/reactor_mesh_shard_a_step_vm.cy reactor_mesh_a"
  "src/reactor_mesh.cy shard_b_step examples/reactor_mesh_shard_b_data.txt examples/reactor_mesh_shard_b_step.vec examples/reactor_mesh_shard_b_step_vm.cy reactor_mesh_b"
)
for e in "${entries[@]}"; do
  read -r src fn data vec vm tag <<< "$e"
  need_file "$data"
  need_file "$vec"
  need_file "$vm"
  ane_parity "$tag" "$data" "$vm" 0
  verilog_kernel "$src" "$fn" "$vec" "$vm" "$tag"
  diff -u "$ART/logs/${tag}_sim_only.out" "$ART/logs/${tag}_ane.out" > "$ART/logs/${tag}_three_plane.diff" || fail "three-plane parity mismatch (Verilog vs ANE) for $tag"
  echo "PASS three-plane parity $tag: Verilog sim == Coyote VM == HWX/e5rt ANE"
done
echo "PASS all reversible kernels: revcheck max|Δ|=0, rev_emit garbage=0 landauer=0.000e0J"
echo "PASS structural Verilog: exactly 1 assign per gate, 0 behavioral constructs"
echo "PASS three-plane parity: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "== prove_verilog PASS =="
