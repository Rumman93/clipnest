#!/usr/bin/env bash
set -Eeuo pipefail
sudo pacman -S --needed --noconfirm \
  base-devel webkit2gtk-4.1 curl file openssl \
  libappindicator-gtk3 librsvg xdotool wl-clipboard xclip
printf '\nClipNest Arch native dependencies are installed.\n'
