#!/usr/bin/env bash
# Benchmark Phase 0 (Tauri prototype vs baseline Electron).
# Default: 1 run, settle 5s, skenario 0/1/5 layanan. Untuk protokol penuh PRD §14:
#   PHASE0_RUNS=10 PHASE0_SETTLE=60 PHASE0_SCENARIOS=0,1,5,10 ./scripts/phase0-bench.sh
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release --manifest-path experiments/phase0-isolation/Cargo.toml --bin tauri_gate
export PHASE0_TAURI_BIN="$PWD/experiments/phase0-isolation/target/release/tauri_gate"
exec python3 experiments/phase0-isolation/bench.py "$@"
