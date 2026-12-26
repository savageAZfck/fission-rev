# fission-rev

Exact-reversible 3D fission reactor kinetics, Xenon-135 transient control, blind warhead treaty verification, and ten additional frontier reactor proofs in pure `coyote-apple` (`.cy`) and Rust.

Zero Python. Zero CoreML. Zero external scientific libraries. `ffmpeg` is used only to encode the demo MP4.

Every gate-lowerable reversible kernel passes `coyote-apple check`, `revcheck` with `max|Δ| 0.000000`, `rev_emit` with `garbage_bits_max 0` and `landauer_floor_joules 0.0`, structural Verilog with one `assign` per gate, and bit-exact three-plane parity (`Verilog sim == Coyote VM == HWX/e5rt ANE`). The one deliberate exception is the nonlinear state×state gate in `src/nonlinear_multiphysics.cy`: it is proven by `check`, `revcheck` and `run` (with a superposition witness), while its linear thermal-hydraulic companion `src/nonlinear_multiphysics_transport.cy` carries the full `rev_emit`/ANE/Verilog three-plane proof.

## Quick start

```sh
make build    # build all generators, Rust proof tools, renderers, ANE and Verilog tools
make gen      # regenerate all .cy modules, fixtures and the 4 MiB constant state
make prove    # run every fail-closed proof harness and render the demo
make demo     # render and decode-check demo/fission_rev_showcase.mp4 (1080p30, 30 s)
make demo_hq  # render and decode-check demo/fission_rev_showcase_4k60.mp4 (3840x2160 60 fps, 40 s, AAC)
```

`COYOTE` overrides the `coyote-apple` binary path. `FFMPEG` overrides the demo encoder path.

## Core modules

| Path | Purpose |
| --- | --- |
| `src/core_kinetics.cy` | Exact integer symplectic splitting integrator for 3D 6-group neutron flux, 6 delayed neutron precursor groups and Doppler fuel temperature feedback. Preserves `energy_step_delta 0` with bit-exact `uncall` rewind. |
| `src/xenon_rewind.cy` | Coupled Iodine-135 / Xenon-135 spatial poisoning transient on a 3D 2x2x2 lattice with autonomous control-rod scram damping and zero-checkpoint LIFO rewind back to the trigger assembly coordinate. Prints `stored_snapshots 0`, `rewind_trigger_match 1`, `rewind_max_delta 0`. |
| `src/core_revtrain.cy` | Constant-memory (4 MiB) revtrain cross-section and burnup fitter: Bateman depletion alignment, detector fast-flux alignment, SALC and Tikhonov/TV regularization, exact `uncall` unlearning with `unlearn_max_delta 0`. |
| `src/treaty_verify.cy` | Yao garbled-circuit (`enc_rev`) blind nuclear warhead and IAEA fuel-cask verification. Compares neutron and gamma transmission spectra against a sealed reference template, with zero wrong-key collisions and fail-closed differential-privacy budget gates (`@dp`). |
| `src/reactor_mesh.cy` | 512-assembly core lattice split across two mutually SHA-256 witnessed shards (256 lanes each), with translation-invariant seam updates and single-bit tamper detection. |

## Ten additional modules

| Path | Proof result |
| --- | --- |
| `src/lifetime_rewind.cy` | Full-core lifetime rewind: 16-pin 2×2×4 core with flux, burnup, xenon, temperature and 8 rods; 720 monthly ticks (60 years); exact uncall rewind to independent checkpoint tick 437 (283 uncall steps); `energy_step_delta 0`, `energy_drift 0`, `rewind_max_delta 0`, `stored_snapshots 0`; ANE parity 74 fields; structural Verilog 340,447 gates. |
| `src/nonlinear_multiphysics.cy` | Reversible nonlinear multiphysics with true state×state triangular shears; superposition witness reports 11 (`superposition_fails 1`); exact reverse; enthalpy computed. Nonlinear gate proven by `check`/`revcheck`/`run`; it is not linear-gate lowerable. |
| `src/nonlinear_multiphysics_transport.cy` | Gate-lowerable linear thermal-hydraulic transport companion; energy delta 0, rewind max delta 0; ANE parity 34 fields; Verilog 152,087 gates; three-plane parity. |
| `src/pq_treaty.cy`, `tools/pq_treaty.rs` | Blind post-quantum treaty verification: 45-lane kernel plus real Lamport SHA-256 one-time signatures; one-time reuse rejected; 3-event dismantlement hash chain; tamper and wrong-key rejection; reference template and secret preimages absent from public output; ANE parity 45 fields; Verilog 97,051 gates. |
| `src/reactor_tomography.cy` | Tomography inside a sealed reactor: 8 voxels, 8 sparse detectors and inverse shear; valid reconstruction error 0 / not detected, single-pin diversion error 4 / detected at pin 2; rewind max delta 0; ANE parity 28 fields; Verilog 103,104 gates. |
| `src/reactor_autopilot.cy`, `tools/autopilot_alibi.rs` | Reversible fail-closed reactor autopilot over 4 fault scenarios (stuck rod, sensor spoof, coolant loss, demand surge); negative control 4 unsafe commits, protected 0 unsafe commits, 16 safe commits, 2 scrams, 1 sensor rejection, 1 load shed; zero snapshots and rewind max delta 0; Rust alibi validates decisions, SHA-256 chain, HMAC-SHA256 signature and rejects tampering; ANE parity 40 fields; Verilog 58,300 gates. |
| `src/neutron_archaeology.cy` | Neutron archaeology: 8-bin forward depletion `iso_i = truth_i + truth_{i+1}`; blind error 62 → 0; noisy case bounded at 6; hidden truth lanes untouched by the solver; exact rewind; ANE parity 26 fields; Verilog 26,553 gates. |
| `src/reactor_mesh_pq.cy`, `tools/mesh_pq.rs` | Byzantine post-quantum mesh: 5 translation-invariant shards × 32 lanes = 160 assemblies; seam max delta 0 and rewind 0; Lamport SHA-256, 3-of-5 quorum, 1 compromised shard rejected, tamper/replay rejected, lost-link reconcile; ANE parity on all 5 shards; structural Verilog on all 5 shards (76,368 gates each) with three-plane parity. |
| `src/fuel_passport.cy`, `tools/fuel_passport.rs` | Nuclear material passport: 8 assemblies, immutable fingerprints, 5 lifecycle stages; lifecycle_ok 1, clone rejected 1, invalid transition rejected 1, rewind 0; Rust tool issues SHA-256 assembly certificates and lifecycle chain, verifies offline, rejects clone/tamper and reconciles lost-link state; ANE parity 26 fields; Verilog 50,263 gates. |
| `src/redteam_twin.cy`, `tools/redteam_sign.rs` | Automated red-team digital twin: 34-lane 8-zone twin; scans 32 fault×zone paths; worst fault 1 / zone 2 risk 872 reduced by countermeasure to 157 (reduction 715); exact rewind; deterministic replay; HMAC-SHA256 signed repair chain with tamper rejection; ANE parity 34 fields; Verilog 189,247 gates. |
| `src/zk_monitor.cy`, `tools/zk_monitor.rs` | Zero-knowledge live core monitor: 42-lane reversible masked monitor with valid masked relation, tampered sensor / wrong challenge / wrong secret / tampered response rejected, zero energy drift, 16-tick rewind 0, secret-free public output; Rust Schnorr/Fiat-Shamir proof over a 64-bit safe-prime subgroup using SHA-256 challenges and u128 modular arithmetic; deterministic replay, wrong key/challenge/response/message rejected; ANE parity 42 fields; Verilog 189,759 gates. |

## Tools and verification

| Path | Purpose |
| --- | --- |
| `tools/gen_reactor.rs` | Deterministic pure-Rust generator for the original `.cy` files, ANE matrix/init fixtures, Verilog vector fixtures, VM wrappers and `examples/core_revtrain_constant_state.bin` (4 MiB). |
| `tools/gen_lifetime_nonlinear.rs` | Generates `lifetime_rewind.cy`, `nonlinear_multiphysics.cy` and `nonlinear_multiphysics_transport.cy` plus fixtures. |
| `tools/gen_pq_treaty.rs`, `gen_tomography.rs`, `gen_autopilot.rs`, `gen_archaeology.rs`, `gen_mesh_pq.rs`, `gen_passport.rs`, `gen_redteam_twin.rs`, `gen_zk_monitor.rs` | Deterministic pure-Rust generators for the remaining frontier kernels and their ANE/Verilog fixtures. |
| `tools/pq_treaty.rs`, `autopilot_alibi.rs`, `mesh_pq.rs`, `fuel_passport.rs`, `redteam_sign.rs`, `zk_monitor.rs` | Pure-Rust cryptographic proof tools: Lamport SHA-256 OTS and chain, autopilot alibi HMAC/SHA-256, mesh quorum/reconcile, passport certificates, signed red-team repair transcript, and Schnorr/Fiat-Shamir ZK proof. |
| `tools/ane_reactor/` | Bare `HWX/e5rt` builder, single-tick parity runner, 10,000-tick wired-IOSurface latency benchmark, and 4 MiB constant-state wall checker. |
| `tools/verilog_export/` | Structural Verilog emitter with one `assign` per gate, gate-netlist simulator and Landauer energy certificate generator (`garbage_bits_max 0`, `landauer_floor_joules 0.0`). |
| `tools/reactor_witness.rs` | Pure-Rust SHA-256 mutual witness verifier and single-bit tamper check for the two reactor-mesh shards. |
| `demo/render.rs`, `demo/gfx.rs`, `demo/scenes.rs` | Pure-Rust 1080p30 30-second four-scene renderer producing `demo/fission_rev_showcase.mp4`. |
| `demo/render_hq.rs`, `demo/hq/` | Pure-Rust 4K60 40-second cinematic renderer with real font atlas, antialiased primitives and procedural 48 kHz stereo soundtrack, producing `demo/fission_rev_showcase_4k60.mp4`. |
| `tests/prove_*.sh` | Fail-closed harnesses run by `make prove`. |

## Proof targets

```sh
make prove_core_kinetics        # check, revcheck, rev_emit, energy delta=0, rewind delta=0, ANE parity
make prove_xenon_rewind         # poisoning, scram damping, trigger coordinate rewind, ANE parity
make prove_core_revtrain        # revtrain gate, 4 MiB constant state, exact unlearn, ANE parity
make prove_treaty_verify        # enc_rev zero collisions, DP in-budget + over-budget fail-closed, ANE parity
make prove_reactor_mesh         # SHA-256 mutual witness, seam delta=0, single-bit tamper, both shard ANE parity
make prove_lifetime_rewind      # 60-year lifetime rewind, energy delta=0, ANE + Verilog three-plane parity
make prove_nonlinear_multiphysics # nonlinear gate exact reverse + linear transport ANE/Verilog parity
make prove_pq_treaty            # blind comparison, Lamport SHA-256 OTS, reuse/tamper/wrong-key rejection, chain, ANE + Verilog
make prove_tomography           # sealed-core tomography, diversion detection at pin 2, ANE + Verilog
make prove_autopilot            # four fault scenarios, protected safety envelope, signed alibi, tamper rejection, ANE + Verilog
make prove_archaeology          # blind depletion recovery, noisy bound, hidden truth isolation, ANE + Verilog
make prove_mesh_pq              # 5 shards, seam=0, Lamport quorum, tamper/replay/lost-link, ANE + Verilog all 5 shards
make prove_passport             # lifecycle/fingerprint checks, certificates, clone/tamper/offline verification, ANE + Verilog
make prove_redteam_twin         # 32 fault×zone paths, countermeasure reduction, signed replay, tamper rejection, ANE + Verilog
make prove_zk_monitor           # masked monitor + Schnorr/Fiat-Shamir proof, wrong-key/challenge/response/message rejection, ANE + Verilog
make prove_ane_latency          # single-tick <150 us and 10,000-tick p99 <150 us wired-IOSurface ANE bench
make prove_verilog              # structural Verilog 1 assign/gate, Landauer 0, Verilog==VM parity
make demo                       # render + decode-check demo/fission_rev_showcase.mp4
make demo_hq                    # render + decode-check demo/fission_rev_showcase_4k60.mp4
make prove_demo_hq              # decode-check the 4K60 film
make prove                      # all of the above
```

## Demo films

`demo/fission_rev_showcase_4k60.mp4` is the full-quality proof film: 3840x2160, H.264 High, 60 fps, 40 seconds, AAC 48 kHz stereo, with intro, four proof scenes and outro. It uses a real font atlas, antialiased primitives and a procedural soundtrack.

`demo/fission_rev_showcase.mp4` is the compact 1920x1080, H.264, 30 fps, 30-second four-scene cut.

Both cover the same four scenes from the original eight-module proof set:

1. **3D Core & 6-Group Neutron Kinetics** — 3D core lattice, 6 flux groups, delayed precursors, Doppler feedback, energy delta 0.
2. **Blind Treaty Warhead Screening** — IAEA cask scan, neutron/gamma spectra against sealed reference template, zero wrong-key collisions, DP budget gate.
3. **Autonomous Control-Rod Scram** — I-135/Xe-135 poisoning, rod bank insertion, trigger assembly `(1, 0, 0)` recovery.
4. **Zero-Checkpoint Fission Rewind** — forward/reverse trace with trigger tick 13, zero stored snapshots and `MAX|DELTA| = 0.000000`.

## Honest scope

- The original kernels and the linear companion transport kernel are exact-integer reversible maps lowered to linear reversible gates. Their `rev_emit`, structural Verilog, Landauer and ANE receipts are bit-exact.
- `src/nonlinear_multiphysics.cy` deliberately contains a state×state nonlinear gate. It is not representable by the current linear-gate `rev_emit`/Verilog lowering or linear-matrix ANE fixture path, so its proof boundary is `check` + `revcheck` + `run` (including an explicit superposition witness), with `src/nonlinear_multiphysics_transport.cy` proving the gate-lowerable linear transport companion end to end.
- The post-quantum treaty and mesh modules use real hash-based Lamport SHA-256 one-time signatures. They are not lattice-based post-quantum cryptography.
- The zero-knowledge monitor uses a 64-bit safe-prime subgroup with SHA-256 Fiat-Shamir challenges and `u128` modular arithmetic. It is a real interactive-to-noninteractive proof protocol for this codebase, but its group size is toy-grade and not production cryptographic strength.
- The Rust helpers use deterministic seeds and HMAC keys only for reproducible offline proof receipts; there is no hardware security module or production key management.
- The reactor models are exact-integer scaled models for verifiable computation and safety-envelope proofs, not validated reactor-physics simulations.
- No Python and no CoreML are used anywhere in the build or test path. The generator, ANE builder, Verilog exporter, witness and cryptographic tools and renderers are pure Rust (plus the existing `mil_infer` ANE runtime crate).
