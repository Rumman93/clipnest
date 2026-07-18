#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

CHANNEL="${1:-edge}"
MODE="${2:-remote}"

case "$CHANNEL" in edge|beta|candidate|stable) ;; *) echo "Usage: $0 [edge|beta|candidate|stable] [remote|local]" >&2; exit 1 ;; esac
case "$MODE" in remote|local) ;; *) echo "Mode must be remote or local" >&2; exit 1 ;; esac

if [[ "$MODE" == "remote" ]]; then
  ./clipnest.sh publish-remote "$CHANNEL"
else
  ./clipnest.sh publish "$CHANNEL"
fi
