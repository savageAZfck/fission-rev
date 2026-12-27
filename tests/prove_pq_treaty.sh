#!/usr/bin/env bash
source "$(dirname "$0")/lib.sh"
echo "== prove_pq_treaty =="
check_kernel src/pq_treaty.cy "$ART/logs/pq_treaty_check.log"
revcheck_kernel src/pq_treaty.cy "$ART/logs/pq_treaty_revcheck.log"
rev_emit_kernel src/pq_treaty.cy pq_treaty
run_kernel src/pq_treaty.cy "$ART/logs/pq_treaty_run.log"
log="$ART/logs/pq_treaty_run.log"
assert_line "$log" "pq_treaty_fields 45"
assert_line "$log" "pq_scheme lamport_wots_sha256"
assert_line "$log" "treaty_domains warhead_screening,iaea_casks,dismantlement_chain"
assert_line "$log" "enc_cask_id 17"
assert_line "$log" "enc_seal_ok 1"
assert_line "$log" "enc_reference_epoch 9"
assert_line "$log" "enc_sealed_reference_template 1"
assert_line "$log" "enc_reference_neutron_match 1"
assert_line "$log" "enc_reference_gamma_match 1"
assert_line "$log" "enc_reference_match 1"
assert_line "$log" "enc_wrong_key_neutron_matches 0"
assert_line "$log" "enc_wrong_key_gamma_matches 0"
assert_line "$log" "enc_wrong_key_collisions 0"
assert_line "$log" "enc_challenge_rounds 3"
assert_line "$log" "enc_blind_response_ok 1"
assert_line "$log" "enc_tampered_challenge_rejected 1"
assert_line "$log" "dp_budget_epsilon 2.0"
assert_line "$log" "dp_release_epsilon 0.5"
assert_line "$log" "dp_releases 3"
assert_line "$log" "dp_used_x10 15"
assert_line "$log" "dp_in_budget 1"
assert_line "$log" "dp_over_budget_rejected 1"
assert_line "$log" "one_time_key_fresh 1"
assert_line "$log" "one_time_key_reuse_rejected 1"
assert_line "$log" "pq_verdict 1"
assert_line "$log" "stored_snapshots 0"
assert_line "$log" "rewind_max_delta 0"
assert_line "$log" "recovered 1"
assert_line "$log" "uncall_rewind 1"
ane_parity pq_treaty examples/pq_treaty_data.txt examples/pq_treaty_pq_step_vm.cy 150
verilog_kernel src/pq_treaty.cy pq_step examples/pq_treaty_pq_step.vec examples/pq_treaty_pq_step_vm.cy pq_treaty
diff -u "$ART/logs/pq_treaty_sim_only.out" "$ART/logs/pq_treaty_ane.out" > "$ART/logs/pq_treaty_three_plane.diff" || fail "three-plane parity mismatch for pq_treaty"
echo "PASS three-plane parity pq_treaty: Verilog sim == Coyote VM == HWX/e5rt ANE"
echo "PASS pq_treaty kernel: blind comparison, wrong-key collisions=0, tamper reject, DP gate, rewind max|Δ|=0"

# Real hash-based one-time signature, offline verification, key reuse and chain proofs.
[ -x build/pq_treaty ] || rustc -O --edition 2021 tools/pq_treaty.rs -o build/pq_treaty
PQ="$ROOT/build/pq_treaty"
WD="$ART/pq_treaty"
rm -rf "$WD"
mkdir -p "$WD"
seed_b="ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100"
printf '%s' "$seed_b" > "$WD/seed_b.hex"
sentinel="FISSION_REF_TEMPLATE_7f3a9c"
printf 'ref_template=%s;cask=17;seal=1;neutron=12,-5,7,-3;gamma=4,-2,9,1\n' "$sentinel" > "$WD/message.txt"
printf 'ref_template=%s;cask=17;seal=0;tampered=1\n' "$sentinel" > "$WD/message_tampered.txt"
printf 'second_message_for_reuse_test\n' > "$WD/message_second.txt"

"$PQ" keygen "$WD/key_a" --demo-keys > "$WD/keygen_a.log" 2>&1 || fail "pq keygen failed"
assert_line "$WD/keygen_a.log" "pq_scheme lamport_sha256"
assert_line "$WD/keygen_a.log" "keygen_ok 1"
assert_line "$WD/keygen_a.log" "key_source demo"
assert_line "$WD/keygen_a.log" "pk_lines 514"
assert_has "$WD/keygen_a.log" "pk_sha256 "
need_file "$WD/key_a.pk"
need_file "$WD/key_a.sk"
if [ "$(stat -f '%Lp' "$WD/key_a.sk" 2>/dev/null || stat -c '%a' "$WD/key_a.sk")" != "600" ]; then
  fail "secret key file is not mode 0600"
fi
echo "PASS pq keygen: Lamport SHA-256 keypair, pk_lines=514, secret file mode 0600"

"$PQ" sign "$WD/key_a.sk" "$WD/message.txt" "$WD/sig.txt" > "$WD/sign.log" 2>&1 || fail "pq sign failed"
assert_line "$WD/sign.log" "sign_ok 1"
assert_has "$WD/sign.log" "message_sha256 "
assert_has "$WD/sign.log" "sig_sha256 "
grep -Fq "$sentinel" "$WD/sign.log" && fail "reference template leaked in sign output"
"$PQ" verify "$WD/key_a.pk" "$WD/message.txt" "$WD/sig.txt" > "$WD/verify.log" 2>&1 || fail "pq verify failed"
assert_line "$WD/verify.log" "verify 1"
assert_line "$WD/verify.log" "offline_verify 1"
grep -Fq "$sentinel" "$WD/verify.log" && fail "reference template leaked in verify output"
echo "PASS pq sign + offline verify: hash-based one-time signature accepted, no template leak"

set +e
"$PQ" verify "$WD/key_a.pk" "$WD/message_tampered.txt" "$WD/sig.txt" > "$WD/tamper_message.log" 2>&1
tamper_msg_rc=$?
set -e
[ "$tamper_msg_rc" -ne 0 ] || fail "tampered message verified"
assert_line "$WD/tamper_message.log" "verify 0"

cp "$WD/sig.txt" "$WD/sig_tampered.txt"
sed 's/^sig 0 .*/sig 0 0000000000000000000000000000000000000000000000000000000000000000/' "$WD/sig.txt" > "$WD/sig_tampered.txt"
set +e
"$PQ" verify "$WD/key_a.pk" "$WD/message.txt" "$WD/sig_tampered.txt" > "$WD/tamper_sig.log" 2>&1
tamper_sig_rc=$?
set -e
[ "$tamper_sig_rc" -ne 0 ] || fail "tampered signature verified"
assert_line "$WD/tamper_sig.log" "verify 0"

"$PQ" keygen "$WD/key_b" --key-seed-file "$WD/seed_b.hex" > "$WD/keygen_b.log" 2>&1 || fail "second pq keygen failed"
assert_line "$WD/keygen_b.log" "key_source external"
set +e
"$PQ" verify "$WD/key_b.pk" "$WD/message.txt" "$WD/sig.txt" > "$WD/wrong_key.log" 2>&1
wrong_key_rc=$?
set -e
[ "$wrong_key_rc" -ne 0 ] || fail "wrong public key verified"
assert_line "$WD/wrong_key.log" "verify 0"

set +e
"$PQ" sign "$WD/key_a.sk" "$WD/message_second.txt" "$WD/sig_reuse.txt" > "$WD/reuse.log" 2>&1
reuse_rc=$?
set -e
[ "$reuse_rc" -ne 0 ] || fail "one-time key reuse was accepted"
assert_has "$WD/reuse.log" "one-time key reuse rejected"
[ ! -s "$WD/sig_reuse.txt" ] || fail "signature written on rejected key reuse"
echo "PASS pq rejection tests: tampered message rc=$tamper_msg_rc, tampered sig rc=$tamper_sig_rc, wrong key rc=$wrong_key_rc, reuse rc=$reuse_rc"

"$PQ" chain build "$WD/chain.txt" > "$WD/chain_build.log" 2>&1 || fail "chain build failed"
assert_line "$WD/chain_build.log" "chain_events 3"
assert_line "$WD/chain_build.log" "chain_build_ok 1"
head1="$(awk '/^chain_head /{print $2}' "$WD/chain_build.log")"
[ -n "$head1" ] || fail "missing chain head"
"$PQ" chain verify "$WD/chain.txt" > "$WD/chain_verify.log" 2>&1 || fail "chain verify failed"
assert_line "$WD/chain_verify.log" "chain_events 3"
assert_line "$WD/chain_verify.log" "chain_verify 1"
assert_line "$WD/chain_verify.log" "offline_verify 1"
head2="$(awk '/^chain_head /{print $2}' "$WD/chain_verify.log")"
[ "$head1" = "$head2" ] || fail "chain head changed between build and verify"

sed 's/seal=1/seal=0/' "$WD/chain.txt" > "$WD/chain_tampered.txt"
set +e
"$PQ" chain verify "$WD/chain_tampered.txt" > "$WD/chain_tampered.log" 2>&1
chain_tamper_rc=$?
set -e
[ "$chain_tamper_rc" -ne 0 ] || fail "tampered dismantlement chain verified"
assert_line "$WD/chain_tampered.log" "chain_verify 0"
echo "PASS dismantlement chain: 3 linked events head=$head1; tamper rejected rc=$chain_tamper_rc"

# Default keygen must use fresh OS-CSPRNG seeds, not a fixed fixture seed.
"$PQ" keygen "$WD/key_rand1" > "$WD/keygen_rand1.log" 2>&1 || fail "random pq keygen 1 failed"
"$PQ" keygen "$WD/key_rand2" > "$WD/keygen_rand2.log" 2>&1 || fail "random pq keygen 2 failed"
assert_line "$WD/keygen_rand1.log" "key_source random"
assert_line "$WD/keygen_rand2.log" "key_source random"
pk_r1="$(awk '/^pk_sha256 /{print $2}' "$WD/keygen_rand1.log")"
pk_r2="$(awk '/^pk_sha256 /{print $2}' "$WD/keygen_rand2.log")"
[ -n "$pk_r1" ] && [ -n "$pk_r2" ] || fail "missing random pk_sha256"
[ "$pk_r1" != "$pk_r2" ] || fail "default keygen reused a deterministic seed"
if [ "$(stat -f '%Lp' "$WD/key_rand1.sk" 2>/dev/null || stat -c '%a' "$WD/key_rand1.sk")" != "600" ]; then
  fail "random secret key file is not mode 0600"
fi
"$PQ" sign "$WD/key_rand1.sk" "$WD/message.txt" "$WD/sig_rand.txt" > "$WD/sign_rand.log" 2>&1 || fail "random key sign failed"
"$PQ" verify "$WD/key_rand1.pk" "$WD/message.txt" "$WD/sig_rand.txt" > "$WD/verify_rand.log" 2>&1 || fail "random key verify failed"
assert_line "$WD/verify_rand.log" "verify 1"
assert_line "$WD/verify_rand.log" "offline_verify 1"
echo "PASS pq keygen CSPRNG: random default produces distinct pk_sha256, external seed file deterministic, sign/verify ok"

# Public transcript must contain only hashes/counts/verdicts, never the reference template.
cat "$WD/keygen_a.log" "$WD/sign.log" "$WD/verify.log" "$WD/chain_build.log" "$WD/chain_verify.log" "$WD/keygen_rand1.log" "$WD/keygen_rand2.log" > "$WD/public.log"
if grep -Fq "$sentinel" "$WD/public.log" || grep -Eq '^(sk0|sk1) ' "$WD/public.log"; then
  fail "secret/reference material leaked in public output"
fi
cp "$WD/public.log" "$ART/logs/pq_treaty_public.log"
echo "PASS pq public transcript: reference template and secret preimages absent"
echo "== prove_pq_treaty PASS =="
