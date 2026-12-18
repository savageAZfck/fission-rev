# fission-rev

Exact-reversible 3D fission reactor kinetics, Xenon-135 transient control, and blind warhead treaty verification in pure `coyote-apple` (`.cy`) and Rust.

Zero Python. Zero CoreML. Zero external scientific libraries. `ffmpeg` is used only to encode the demo MP4.

Every reversible kernel passes `coyote-apple check`, `revcheck` with `max|Δ| 0.000000`, `rev_emit` with `garbage_bits_max 0` and `landauer_floor_joules 0.0`, structural Verilog with one `assign` per gate, and bit-exact three-plane parity (`Verilog sim == Coyote VM == HWX/e5rt ANE`).

## Quick start

```sh
make build    # build generator, witness checker, renderer, ANE and Verilog tools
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

## Tools and verification

| Path | Purpose |
| --- | --- |
| `tools/gen_reactor.rs` | Deterministic pure-Rust generator for every `.cy` file, ANE matrix/init fixture, Verilog vector fixture, VM wrapper and `examples/core_revtrain_constant_state.bin` (4 MiB). |
| `tools/ane_reactor/` | Bare `HWX/e5rt` builder, single-tick parity runner, 10,000-tick wired-IOSurface latency benchmark, and 4 MiB constant-state wall checker. |
| `tools/verilog_export/` | Structural Verilog emitter with one `assign` per gate, gate-netlist simulator and Landauer energy certificate generator (`garbage_bits_max 0`, `landauer_floor_joules 0.0`). |
| `tools/reactor_witness.rs` | Pure-Rust SHA-256 mutual witness verifier and single-bit tamper check for the two reactor-mesh shards. |
| `demo/render.rs`, `demo/gfx.rs`, `demo/scenes.rs` | Pure-Rust 1080p30 30-second four-scene renderer producing `demo/fission_rev_showcase.mp4`. |
| `demo/render_hq.rs`, `demo/hq/` | Pure-Rust 4K60 40-second cinematic renderer with real font atlas, antialiased primitives and procedural 48 kHz stereo soundtrack, producing `demo/fission_rev_showcase_4k60.mp4`. |
| `tests/prove_*.sh` | Fail-closed harnesses run by `make prove`. |

## Proof targets

```sh
make prove_core_kinetics  # check, revcheck, rev_emit, energy delta=0, rewind delta=0, ANE parity
make prove_xenon_rewind   # poisoning, scram damping, trigger coordinate rewind, ANE parity
make prove_core_revtrain  # revtrain gate, 4 MiB constant state, exact unlearn, ANE parity
make prove_treaty_verify  # enc_rev zero collisions, DP in-budget + over-budget fail-closed, ANE parity
make prove_reactor_mesh   # SHA-256 mutual witness, seam delta=0, single-bit tamper, both shard ANE parity
make prove_ane_latency    # single-tick <150 us and 10,000-tick p99 <150 us wired-IOSurface ANE bench
make prove_verilog        # structural Verilog 1 assign/gate, Landauer 0, Verilog==VM parity
make demo                 # render + decode-check demo/fission_rev_showcase.mp4
make demo_hq              # render + decode-check demo/fission_rev_showcase_4k60.mp4
make prove_demo_hq        # decode-check the 4K60 film
make prove                # all of the above
```

## Demo films

`demo/fission_rev_showcase_4k60.mp4` is the full-quality proof film: 3840x2160, H.264 High, 60 fps, 40 seconds, AAC 48 kHz stereo, with intro, four proof scenes and outro. It uses a real font atlas, antialiased primitives and a procedural soundtrack.

`demo/fission_rev_showcase.mp4` is the compact 1920x1080, H.264, 30 fps, 30-second four-scene cut.

Both cover the same four scenes:

1. **3D Core & 6-Group Neutron Kinetics** — 3D core lattice, 6 flux groups, delayed precursors, Doppler feedback, energy delta 0.
2. **Blind Treaty Warhead Screening** — IAEA cask scan, neutron/gamma spectra against sealed reference template, zero wrong-key collisions, DP budget gate.
3. **Autonomous Control-Rod Scram** — I-135/Xe-135 poisoning, rod bank insertion, trigger assembly `(1, 0, 0)` recovery.
4. **Zero-Checkpoint Fission Rewind** — forward/reverse trace with trigger tick 13, zero stored snapshots and `MAX|DELTA| = 0.000000`.

## Honest scope

The `.cy` kernels are linear exact-integer reversible maps with the stated invariants and receipts. The generator, ANE builder, Verilog exporter, witness checker and renderer are pure Rust (plus the existing `mil_infer` ANE runtime crate). No Python and no CoreML are used anywhere in the build or test path.
