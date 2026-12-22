set shell := ["bash", "-euo", "pipefail", "-c"]

default: verify

setup:
    cd ui && bun install

ui-build:
    cd ui && bun run build

check: ui-build
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cd ui && bun run typecheck

test:
    cargo test --workspace
    cd ui && bun run typecheck

verify: check test

build:
    cd ui && bun run build
    cargo build -p ferdium-app

dev-ui:
    cd ui && bun run dev

dev-app:
    cargo run -p ferdium-app

test-storage:
    cargo test -p ferdium-storage

test-recipes:
    cargo test -p ferdium-recipes

phase0:
    ./scripts/phase0.sh

phase0-bench:
    ./scripts/phase0-bench.sh
