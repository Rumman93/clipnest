#!/usr/bin/env bash
set -Eeuo pipefail
sudo zypper install -y -t pattern devel_basis
sudo zypper install -y \
  webkit2gtk3-devel libopenssl-devel curl file pkg-config \
  libappindicator3-1 librsvg-devel libxdo-devel \
  wl-clipboard xclip xdotool
printf '\nClipNest openSUSE native dependencies are installed.\n'
