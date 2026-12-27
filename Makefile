SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif

.PHONY: all build gen fonts demo demo_hq demo_frontier_hq prove prove_core_kinetics prove_xenon_rewind prove_core_revtrain \
        prove_treaty_verify prove_reactor_mesh prove_ane_latency prove_verilog prove_demo prove_demo_hq \
        prove_lifetime_rewind prove_nonlinear_multiphysics prove_pq_treaty prove_tomography \
        prove_autopilot prove_archaeology prove_mesh_pq prove_passport prove_redteam_twin prove_zk_monitor \
        prove_nuclear_data prove_assurance clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs
	rustc -O tools/gen_reactor.rs -o build/gen_reactor
	rustc -O tools/gen_lifetime_nonlinear.rs -o build/gen_lifetime_nonlinear
	rustc -O tools/gen_pq_treaty.rs -o build/gen_pq_treaty
	rustc -O tools/gen_tomography.rs -o build/gen_tomography
	rustc -O tools/gen_autopilot.rs -o build/gen_autopilot
	rustc -O tools/gen_archaeology.rs -o build/gen_archaeology
	rustc -O tools/gen_mesh_pq.rs -o build/gen_mesh_pq
	rustc -O tools/gen_passport.rs -o build/gen_passport
	rustc -O tools/gen_redteam_twin.rs -o build/gen_redteam_twin
	rustc -O tools/gen_zk_monitor.rs -o build/gen_zk_monitor
	rustc -O tools/reactor_witness.rs -o build/reactor_witness
	rustc -O --edition 2021 tools/pq_treaty.rs -o build/pq_treaty
	rustc -O tools/autopilot_alibi.rs -o build/autopilot_alibi
	rustc -O tools/mesh_pq.rs -o build/mesh_pq
	rustc -O tools/fuel_passport.rs -o build/fuel_passport
	rustc -O tools/redteam_sign.rs -o build/redteam_sign
	rustc -O tools/zk_monitor.rs -o build/zk_monitor
	rustc -O tools/ingest_nuclear_data.rs -o build/ingest_nuclear_data
	rustc -O tools/tmr_assurance.rs -o build/tmr_assurance
	rustc -O demo/render.rs -o build/render
	rustc -O --edition 2021 demo/render_hq.rs -o build/render_hq
	rustc -O --edition 2021 demo/render_frontier_hq.rs -o build/render_frontier_hq
	cd tools/ane_reactor && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh

gen: build
	./build/gen_reactor "$(ROOT)" > /dev/null
	./build/gen_lifetime_nonlinear "$(ROOT)" > /dev/null
	./build/gen_pq_treaty "$(ROOT)" > /dev/null
	./build/gen_tomography "$(ROOT)" > /dev/null
	./build/gen_autopilot "$(ROOT)" > /dev/null
	./build/gen_archaeology "$(ROOT)" > /dev/null
	./build/gen_mesh_pq "$(ROOT)" > /dev/null
	./build/gen_passport "$(ROOT)" > /dev/null
	./build/gen_redteam_twin "$(ROOT)" > /dev/null
	./build/gen_zk_monitor "$(ROOT)" > /dev/null

fonts:
	@if [ ! -f demo/fonts/display.bin ] || [ ! -f demo/fonts/medium.bin ] || [ ! -f demo/fonts/mono.bin ]; then \
		swift demo/gen_font_atlas.swift demo/fonts; \
	fi

demo: build
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render demo/fission_rev_showcase.mp4
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

demo_hq: build fonts
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render_hq demo/fission_rev_showcase_4k60.mp4
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo_hq.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

demo_frontier_hq: build fonts
	mkdir -p demo
	FRONTIER_WAV_OUT=demo/fission_rev_frontier_4k60_soundtrack.wav FFMPEG="$(FFMPEG)" ./build/render_frontier_hq demo/fission_rev_frontier_4k60.mp4

prove_core_kinetics: build
	COYOTE="$(COYOTE)" bash tests/prove_core_kinetics.sh

prove_xenon_rewind: build
	COYOTE="$(COYOTE)" bash tests/prove_xenon_rewind.sh

prove_core_revtrain: build
	COYOTE="$(COYOTE)" bash tests/prove_core_revtrain.sh

prove_treaty_verify: build
	COYOTE="$(COYOTE)" bash tests/prove_treaty_verify.sh

prove_reactor_mesh: build
	COYOTE="$(COYOTE)" bash tests/prove_reactor_mesh.sh

prove_ane_latency: build
	COYOTE="$(COYOTE)" bash tests/prove_ane_latency.sh

prove_verilog: build
	COYOTE="$(COYOTE)" bash tests/prove_verilog.sh

prove_demo: build
	COYOTE="$(COYOTE)" bash tests/prove_demo.sh

prove_demo_hq: build
	COYOTE="$(COYOTE)" bash tests/prove_demo_hq.sh

prove_lifetime_rewind: build
	COYOTE="$(COYOTE)" bash tests/prove_lifetime_rewind.sh

prove_nonlinear_multiphysics: build
	COYOTE="$(COYOTE)" bash tests/prove_nonlinear_multiphysics.sh

prove_pq_treaty: build
	COYOTE="$(COYOTE)" bash tests/prove_pq_treaty.sh

prove_tomography: build
	COYOTE="$(COYOTE)" bash tests/prove_tomography.sh

prove_autopilot: build
	COYOTE="$(COYOTE)" bash tests/prove_autopilot.sh

prove_archaeology: build
	COYOTE="$(COYOTE)" bash tests/prove_archaeology.sh

prove_mesh_pq: build
	COYOTE="$(COYOTE)" bash tests/prove_mesh_pq.sh

prove_passport: build
	COYOTE="$(COYOTE)" bash tests/prove_passport.sh

prove_redteam_twin: build
	COYOTE="$(COYOTE)" bash tests/prove_redteam_twin.sh

prove_zk_monitor: build
	COYOTE="$(COYOTE)" bash tests/prove_zk_monitor.sh

prove_nuclear_data: build
	COYOTE="$(COYOTE)" bash tests/prove_nuclear_data.sh

prove_assurance: build
	COYOTE="$(COYOTE)" bash tests/prove_assurance.sh

prove: prove_core_kinetics prove_xenon_rewind prove_core_revtrain prove_treaty_verify prove_reactor_mesh \
       prove_lifetime_rewind prove_nonlinear_multiphysics prove_pq_treaty prove_tomography \
       prove_autopilot prove_archaeology prove_mesh_pq prove_passport prove_redteam_twin prove_zk_monitor \
       prove_nuclear_data prove_assurance \
       prove_ane_latency prove_verilog prove_demo_hq demo
	@echo "ALL FISSION-REV HARNESSES PASS"

clean:
	rm -rf build artifacts
