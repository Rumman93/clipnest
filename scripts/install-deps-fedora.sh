#!/usr/bin/env bash
set -Eeuo pipefail
sudo dnf group install -y "c-development"
sudo dnf install -y \
  webkit2gtk4.1-devel openssl-devel curl file pkgconf-pkg-config \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel \
  wl-clipboard xclip xdotool
printf '\nClipNest Fedora native dependencies are installed.\n'
