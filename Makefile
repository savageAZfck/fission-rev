SHELL := /bin/bash
ROOT := $(CURDIR)
COYOTE ?= $(HOME)/coyote-apple/target/release/coyote-apple
FFMPEG ?= $(shell command -v ffmpeg 2>/dev/null)
ifeq ($(strip $(FFMPEG)),)
FFMPEG := $(firstword $(wildcard $(HOME)/Library/*/*/lib/*/site-packages/imageio_ffmpeg/binaries/ffmpeg-*))
endif

.PHONY: all build gen demo prove prove_core_kinetics prove_xenon_rewind prove_core_revtrain \
        prove_treaty_verify prove_reactor_mesh prove_ane_latency prove_verilog prove_demo clean

all: prove

build:
	mkdir -p build artifacts/ane artifacts/verilog artifacts/logs artifacts/certs
	rustc -O tools/gen_reactor.rs -o build/gen_reactor
	rustc -O tools/reactor_witness.rs -o build/reactor_witness
	rustc -O demo/render.rs -o build/render
	cd tools/ane_reactor && cargo build --release --offline
	cd tools/verilog_export && cargo build --release --offline
	chmod +x tests/*.sh

gen: build
	./build/gen_reactor "$(ROOT)" > /dev/null

demo: build
	mkdir -p demo
	FFMPEG="$(FFMPEG)" ./build/render demo/fission_rev_showcase.mp4
	@if [ -n "$(FFMPEG)" ]; then FFMPEG="$(FFMPEG)" bash tests/prove_demo.sh; else echo "ffmpeg not found; set FFMPEG"; exit 1; fi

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

prove: prove_core_kinetics prove_xenon_rewind prove_core_revtrain prove_treaty_verify prove_reactor_mesh prove_ane_latency prove_verilog demo
	@echo "ALL FISSION-REV HARNESSES PASS"

clean:
	rm -rf build artifacts
