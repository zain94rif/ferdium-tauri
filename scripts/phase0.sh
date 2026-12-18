#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

BIN="experiments/phase0-isolation/target/debug/phase0-isolation"
cargo build --manifest-path experiments/phase0-isolation/Cargo.toml

run_webview() {
  xvfb-run -a --server-args="-screen 0 1280x800x24" \
    env WEBKIT_DISABLE_COMPOSITING_MODE=1 PHASE0_SCHEME=file "$@" "$BIN"
}

log="$(mktemp)"
trap 'rm -f "$log"' EXIT

echo "==> uji dua webview"
run_webview 2>&1 | tee "$log"

dir="$(sed -n 's/^-- direktori data: //p' "$log" | tail -1)"
if [ -z "$dir" ]; then
  echo "gagal membaca direktori data uji" >&2
  exit 1
fi

echo "==> uji buka ulang direktori B"
inspect_log="$(mktemp)"
trap 'rm -f "$log" "$inspect_log"' EXIT
run_webview PHASE0_INSPECT="$dir/account-b" 2>&1 | tee "$inspect_log"

if grep -q '"B"' "$inspect_log"; then
  echo "==> PHASE 0 LULUS (Linux/WebKitGTK, fixture)"
else
  echo "==> PHASE 0 GAGAL: localStorage B tidak bertahan" >&2
  exit 1
fi
