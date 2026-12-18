SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif

.PHONY: all build gen fonts demo demo_hq prove prove_core_kinetics prove_xenon_rewind prove_core_revtrain \
        prove_treaty_verify prove_reactor_mesh prove_ane_latency prove_verilog prove_demo prove_demo_hq clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs
	rustc -O tools/gen_reactor.rs -o build/gen_reactor
	rustc -O tools/reactor_witness.rs -o build/reactor_witness
	rustc -O demo/render.rs -o build/render
	rustc -O --edition 2021 demo/render_hq.rs -o build/render_hq
	cd tools/ane_reactor && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh

gen: build
	./build/gen_reactor "$(ROOT)" > /dev/null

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

prove: prove_core_kinetics prove_xenon_rewind prove_core_revtrain prove_treaty_verify prove_reactor_mesh prove_ane_latency prove_verilog prove_demo_hq demo
	@echo "ALL FISSION-REV HARNESSES PASS"

clean:
	rm -rf build artifacts
