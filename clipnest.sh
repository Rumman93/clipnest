#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

SNAP_NAME="clipnest"
MIN_NODE_MAJOR=20

log() { printf '\033[1;32m[ClipNest]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[ClipNest]\033[0m %s\n' "$*" >&2; }
die() { printf '\033[1;31m[ClipNest]\033[0m %s\n' "$*" >&2; exit 1; }

source_cargo() {
  if [[ -f "$HOME/.cargo/env" ]]; then
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env"
  fi
}

node_is_usable() {
  command -v node >/dev/null 2>&1 || return 1
  command -v npm >/dev/null 2>&1 || return 1
  local major
  major="$(node -p 'process.versions.node.split(".")[0]' 2>/dev/null || echo 0)"
  [[ "$major" =~ ^[0-9]+$ ]] && (( major >= MIN_NODE_MAJOR ))
}

install_node() {
  node_is_usable && return
  if command -v snap >/dev/null 2>&1; then
    log "Installing Node.js 22 from the Snap Store..."
    if snap list node >/dev/null 2>&1; then
      sudo snap refresh node --channel=22/stable
    else
      sudo snap install node --classic --channel=22/stable
    fi
    hash -r
  fi
  node_is_usable || die "Node.js 20+ and npm are required. Install Node.js, then rerun ./clipnest.sh dev."
}

install_rust() {
  source_cargo
  if command -v cargo >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1; then
    return
  fi
  command -v curl >/dev/null 2>&1 || die "curl is required to install Rust."
  log "Installing the stable Rust toolchain through rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  source_cargo
  rustup default stable
}

detect_distro_script() {
  [[ -r /etc/os-release ]] || die "Cannot identify this Linux distribution."
  # shellcheck disable=SC1091
  source /etc/os-release
  local ids="${ID:-} ${ID_LIKE:-}"
  case "$ids" in
    *debian*|*ubuntu*) echo "scripts/install-deps-debian.sh" ;;
    *fedora*|*rhel*) echo "scripts/install-deps-fedora.sh" ;;
    *arch*) echo "scripts/install-deps-arch.sh" ;;
    *suse*) echo "scripts/install-deps-opensuse.sh" ;;
    *) die "Automatic dependency setup is not available for ${PRETTY_NAME:-this distribution}. See README.md." ;;
  esac
}

native_deps_present() {
  command -v pkg-config >/dev/null 2>&1 || return 1
  pkg-config --exists webkit2gtk-4.1 2>/dev/null || return 1
  pkg-config --exists openssl 2>/dev/null || return 1
  return 0
}

install_native_deps() {
  local script
  script="$(detect_distro_script)"
  chmod +x "$script"
  "$script"
}

setup_dev() {
  [[ "$(uname -s)" == "Linux" ]] || die "ClipNest currently targets Linux."

  if ! native_deps_present; then
    log "Required native libraries are missing. Running $(detect_distro_script)..."
    install_native_deps
  else
    log "Native Tauri dependencies are already available."
  fi

  install_node
  install_rust
  source_cargo

  log "Installing exact JavaScript dependencies from package-lock.json..."
  npm ci
}

install_snapd() {
  command -v snap >/dev/null 2>&1 && return
  [[ -r /etc/os-release ]] || die "snapd is required and this distribution could not be identified."
  # shellcheck disable=SC1091
  source /etc/os-release
  local ids="${ID:-} ${ID_LIKE:-}"

  log "Installing snapd without refreshing every configured repository..."
  case "$ids" in
    *debian*|*ubuntu*)
      sudo DEBIAN_FRONTEND=noninteractive apt-get install -y snapd || die "Could not install snapd. Fix invalid APT sources, then rerun."
      sudo systemctl enable --now snapd.socket || true
      ;;
    *fedora*|*rhel*)
      sudo dnf install -y snapd
      sudo ln -sfn /var/lib/snapd/snap /snap
      sudo systemctl enable --now snapd.socket
      ;;
    *suse*)
      sudo zypper install -y snapd
      sudo systemctl enable --now snapd
      sudo systemctl enable --now snapd.apparmor || true
      ;;
    *arch*)
      if command -v yay >/dev/null 2>&1; then
        yay -S --needed --noconfirm snapd
      elif command -v paru >/dev/null 2>&1; then
        paru -S --needed --noconfirm snapd
      else
        die "Install snapd from AUR first, enable snapd.socket, then rerun."
      fi
      sudo systemctl enable --now snapd.socket
      sudo systemctl enable --now snapd.apparmor.service || true
      sudo ln -sfn /var/lib/snapd/snap /snap
      ;;
    *) die "Install snapd for ${PRETTY_NAME:-this distribution}, then rerun." ;;
  esac

  hash -r
  command -v snap >/dev/null 2>&1 || die "snapd was installed but 'snap' is not in PATH. Log out or reboot once, then rerun."
}

ensure_snapcraft() {
  install_snapd
  if ! command -v snapcraft >/dev/null 2>&1; then
    log "Installing Snapcraft..."
    sudo snap install snapcraft --classic
  fi
}

ensure_lxd() {
  install_snapd
  if ! snap list lxd >/dev/null 2>&1; then
    log "Installing LXD for isolated Snapcraft builds..."
    sudo snap install lxd
  fi
  sudo usermod -aG lxd "${USER:-$(id -un)}" || true
  if ! sudo /snap/bin/lxc storage list --format csv 2>/dev/null | grep -q .; then
    log "Initializing LXD..."
    sudo /snap/bin/lxd init --auto
  fi
}

run_snapcraft_lxd() {
  ensure_lxd
  if id -nG | tr ' ' '\n' | grep -Fxq lxd; then
    snapcraft --use-lxd
  else
    local command_text
    command_text="cd $(printf '%q' "$ROOT_DIR") && /snap/bin/snapcraft --use-lxd"
    sg lxd -c "$command_text"
  fi
}

build_snap() {
  ensure_snapcraft
  log "Building ${SNAP_NAME}.snap..."
  rm -f "${SNAP_NAME}"_*.snap
  run_snapcraft_lxd
  local snap_file
  snap_file="$(find "$ROOT_DIR" -maxdepth 1 -type f -name "${SNAP_NAME}_*.snap" -print -quit)"
  [[ -n "$snap_file" ]] || die "Snapcraft completed but no ${SNAP_NAME}_*.snap file was produced."
  printf '%s\n' "$snap_file"
}

install_snap_local() {
  local snap_file
  snap_file="$(build_snap | tail -n 1)"
  log "Installing local snap: $snap_file"
  sudo snap remove "$SNAP_NAME" >/dev/null 2>&1 || true
  sudo snap install --dangerous "$snap_file"
  sudo snap connect "$SNAP_NAME:removable-media" >/dev/null 2>&1 || true
  log "Installed. Launch with: clipnest"
  snap run "$SNAP_NAME"
}

publish_snap() {
  local channel="${1:-edge}"
  case "$channel" in edge|beta|candidate|stable) ;; *) die "Channel must be edge, beta, candidate, or stable." ;; esac
  ensure_snapcraft

  if ! snapcraft whoami >/dev/null 2>&1; then
    snapcraft login
  fi

  if ! snapcraft names 2>/dev/null | awk '{print $1}' | grep -Fxq "$SNAP_NAME"; then
    log "Attempting to register Snap Store name: $SNAP_NAME"
    snapcraft register --yes "$SNAP_NAME"
  fi

  local snap_file
  snap_file="$(build_snap | tail -n 1)"
  log "Uploading $snap_file to $channel..."
  snapcraft upload --release="$channel" "$snap_file"
  log "Published. Install with: sudo snap install clipnest${channel:+ --$channel}"
}

doctor() {
  printf 'ClipNest environment check\n\n'
  printf '%-28s %s\n' "Linux:" "$(uname -srmo)"
  printf '%-28s %s\n' "Session:" "${XDG_SESSION_TYPE:-unknown}"
  printf '%-28s %s\n' "Node.js 20+:" "$(node_is_usable && node --version || echo missing)"
  printf '%-28s %s\n' "npm:" "$(command -v npm >/dev/null 2>&1 && npm --version || echo missing)"
  source_cargo
  printf '%-28s %s\n' "Rust:" "$(command -v rustc >/dev/null 2>&1 && rustc --version || echo missing)"
  printf '%-28s %s\n' "Cargo:" "$(command -v cargo >/dev/null 2>&1 && cargo --version || echo missing)"
  printf '%-28s %s\n' "WebKitGTK 4.1:" "$(pkg-config --modversion webkit2gtk-4.1 2>/dev/null || echo missing)"
  printf '%-28s %s\n' "snap:" "$(command -v snap >/dev/null 2>&1 && snap version | head -n1 || echo missing)"
  printf '%-28s %s\n' "snapcraft:" "$(command -v snapcraft >/dev/null 2>&1 && snapcraft --version || echo missing)"
}

show_help() {
  cat <<HELP
ClipNest project helper

Usage:
  ./clipnest.sh                 Run locally (same as dev)
  ./clipnest.sh dev             Install missing prerequisites and run native Tauri development mode
  ./clipnest.sh setup           Install/check local development prerequisites
  ./clipnest.sh doctor          Display environment diagnostics
  ./clipnest.sh build           Build AppImage, DEB and RPM bundles
  ./clipnest.sh snap            Build clipnest_<version>_<arch>.snap
  ./clipnest.sh install         Build, install and launch the local snap
  ./clipnest.sh publish [track] Build and publish (default: edge)
  ./clipnest.sh run             Run the installed snap
  ./clipnest.sh remove          Remove the installed snap
  ./clipnest.sh clean           Remove generated frontend/native build files

After Snap Store publication:
  sudo snap install clipnest
HELP
}

command_name="${1:-dev}"
case "$command_name" in
  setup) setup_dev ;;
  doctor) doctor ;;
  dev|run-local)
    setup_dev
    log "Starting ClipNest..."
    npm run tauri:dev
    ;;
  build)
    setup_dev
    npm run tauri:build
    ;;
  snap) build_snap ;;
  install|install-snap) install_snap_local ;;
  publish) publish_snap "${2:-edge}" ;;
  run) snap run "$SNAP_NAME" ;;
  remove|uninstall) sudo snap remove "$SNAP_NAME" ;;
  clean)
    rm -rf dist node_modules src-tauri/target
    log "Generated files removed."
    ;;
  help|-h|--help) show_help ;;
  *) die "Unknown command: $command_name. Run ./clipnest.sh help" ;;
esac
