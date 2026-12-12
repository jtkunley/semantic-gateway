#!/usr/bin/env bash
# Shared helpers for project scripts. Source from scripts in this directory.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# Homebrew rustup is keg-only; prefer cargo/bin if present.
export PATH="${HOME}/.cargo/bin:/opt/homebrew/opt/rustup/bin:${PATH}"

require_cargo() {
  if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found. Run ./scripts/install first." >&2
    exit 1
  fi
}
