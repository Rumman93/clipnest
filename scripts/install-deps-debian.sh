#!/usr/bin/env bash
set -Eeuo pipefail

log() { printf '\033[1;32m[ClipNest]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[ClipNest]\033[0m %s\n' "$*" >&2; }
die() { printf '\033[1;31m[ClipNest]\033[0m %s\n' "$*" >&2; exit 1; }

packages=(
  build-essential
  curl
  file
  pkg-config
  libwebkit2gtk-4.1-dev
  libxdo-dev
  libssl-dev
  libayatana-appindicator3-dev
  librsvg2-dev
  wl-clipboard
  xclip
  xdotool
)

log "Installing Ubuntu/Debian native dependencies without running apt update..."
log "This avoids failures caused by unrelated broken PPAs in your system."

if ! sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends "${packages[@]}"; then
  warn "APT could not install one or more required packages from the package indexes already on this computer."
  warn "ClipNest intentionally did not run 'apt update', because a broken third-party PPA must not block the project launcher."
  warn "Your reported broken source was ppa:gezakovacs/ppa. Disable it once with:"
  warn "  sudo add-apt-repository --remove -y ppa:gezakovacs/ppa"
  warn "Then refresh indexes manually:"
  warn "  sudo apt-get update"
  warn "Finally rerun:"
  warn "  ./clipnest.sh dev"
  die "Native dependency installation failed."
fi

log "Ubuntu/Debian native dependencies are installed."
