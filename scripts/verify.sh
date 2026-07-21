#!/usr/bin/env bash
set -euo pipefail
npm ci
npm run typecheck
npm run build
(
  cd src-tauri
  cargo fmt --check
  cargo clippy --all-targets --all-features -- -D warnings
  cargo test --all-features
)
