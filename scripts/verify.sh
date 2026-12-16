#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "==> ui build"
if [ -d ui/node_modules ]; then
  (cd ui && bun run build)
else
  echo "ui/node_modules belum ada; jalankan: (cd ui && bun install)"
  exit 1
fi

echo "==> cargo fmt"
cargo fmt --all -- --check

echo "==> cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "==> cargo test"
cargo test --workspace

echo "==> ui typecheck"
(cd ui && bun run typecheck)

echo "==> OK"
