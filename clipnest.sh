#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

SNAP_NAME="clipnest"
MIN_NODE_MAJOR=20
NPM_REGISTRY="${NPM_CONFIG_REGISTRY:-https://registry.npmjs.org/}"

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

install_js_dependencies() {
  local lock_hash marker installed_hash
  lock_hash="$(sha256sum package-lock.json | awk '{print $1}')"
  marker="node_modules/.clipnest-lock-hash"
  installed_hash=""
  [[ -f "$marker" ]] && installed_hash="$(cat "$marker" 2>/dev/null || true)"

  if [[ -d node_modules && "$installed_hash" == "$lock_hash" ]]; then
    log "JavaScript dependencies are already installed."
    return
  fi

  log "Installing JavaScript build dependencies from the public npm registry..."
  if ! npm ci       --registry="$NPM_REGISTRY"       --no-audit       --no-fund; then
    cat >&2 <<ERROR

[ClipNest] npm could not download the frontend build dependencies.

Current registry: $(npm config get registry 2>/dev/null || echo unknown)
Required registry: $NPM_REGISTRY

Try these commands, then rerun ./clipnest.sh dev:
  npm config delete proxy
  npm config delete https-proxy
  npm config set registry https://registry.npmjs.org/
  rm -rf node_modules

You can test connectivity with:
  npm ping --registry=https://registry.npmjs.org/
ERROR
    exit 1
  fi

  printf '%s\n' "$lock_hash" > "$marker"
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
  install_js_dependencies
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
    /snap/bin/snapcraft pack --use-lxd
  else
    local command_text
    command_text="cd $(printf '%q' "$ROOT_DIR") && /snap/bin/snapcraft pack --use-lxd"
    sg lxd -c "$command_text"
  fi
}

find_built_snap() {
  find "$ROOT_DIR" -maxdepth 1 -type f -name "${SNAP_NAME}_*.snap" -print -quit
}

build_snap() {
  ensure_snapcraft
  log "Building ${SNAP_NAME}.snap in an isolated LXD environment..."
  rm -f "${SNAP_NAME}"_*.snap

  if ! run_snapcraft_lxd; then
    cat >&2 <<'ERROR'

[ClipNest] The local LXD Snapcraft build failed.

The build container needs outbound HTTPS access to Ubuntu archives, the Snap
Store, registry.npmjs.org and crates.io. Your host can have internet while the
LXD build container has no DNS/NAT access.

Recommended open-source fallback:
  ./clipnest.sh install-remote

That uses Canonical Launchpad to build the snap and downloads the finished
.snap file to this directory. The source is uploaded publicly for the build.

To diagnose local LXD networking:
  ./clipnest.sh lxd-network-test
ERROR
    return 1
  fi

  local snap_file
  snap_file="$(find_built_snap)"
  [[ -n "$snap_file" ]] || die "Snapcraft returned successfully but no ${SNAP_NAME}_*.snap file was produced."
  printf '%s\n' "$snap_file"
}

build_snap_remote() {
  ensure_snapcraft
  log "Building ${SNAP_NAME}.snap remotely on Canonical Launchpad..."
  warn "Remote build uploads this open-source project publicly to Launchpad."
  rm -f "${SNAP_NAME}"_*.snap

  snapcraft remote-build \
    --build-for=amd64 \
    --launchpad-accept-public-upload

  local snap_file
  snap_file="$(find_built_snap)"
  [[ -n "$snap_file" ]] || die "Remote build finished but no ${SNAP_NAME}_*.snap file was downloaded."
  printf '%s\n' "$snap_file"
}

lxd_network_test() {
  ensure_lxd
  local test_name="clipnest-network-test-$$"
  local lxc_cmd="/snap/bin/lxc"

  log "Launching a temporary Ubuntu 24.04 LXD container..."
  "$lxc_cmd" launch ubuntu:24.04 "$test_name"
  trap '"$lxc_cmd" delete -f "$test_name" >/dev/null 2>&1 || true' RETURN

  log "Testing DNS and outbound HTTPS inside LXD..."
  "$lxc_cmd" exec "$test_name" -- bash -lc     'getent hosts archive.ubuntu.com && getent hosts registry.npmjs.org && curl -fsSI --max-time 15 https://registry.npmjs.org/ >/dev/null'

  log "LXD networking is working."
  "$lxc_cmd" delete -f "$test_name" >/dev/null 2>&1 || true
  trap - RETURN
}

install_built_snap() {
  local snap_file="$1"
  log "Installing local snap: $snap_file"
  sudo snap remove "$SNAP_NAME" >/dev/null 2>&1 || true
  sudo snap install --dangerous "$snap_file"
  sudo snap connect "$SNAP_NAME:removable-media" >/dev/null 2>&1 || true
  log "Installed. Launch with: clipnest"
  snap run "$SNAP_NAME"
}

install_snap_local() {
  local snap_file
  snap_file="$(build_snap | tail -n 1)"
  install_built_snap "$snap_file"
}

install_snap_remote() {
  local snap_file
  snap_file="$(build_snap_remote | tail -n 1)"
  install_built_snap "$snap_file"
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

publish_snap_remote() {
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
  snap_file="$(build_snap_remote | tail -n 1)"
  log "Uploading $snap_file to $channel..."
  snapcraft upload --release="$channel" "$snap_file"
  log "Published. Install with: sudo snap install clipnest --$channel"
}

doctor() {
  printf 'ClipNest environment check\n\n'
  printf '%-28s %s\n' "Linux:" "$(uname -srmo)"
  printf '%-28s %s\n' "Session:" "${XDG_SESSION_TYPE:-unknown}"
  printf '%-28s %s\n' "Node.js 20+:" "$(node_is_usable && node --version || echo missing)"
  printf '%-28s %s\n' "npm:" "$(command -v npm >/dev/null 2>&1 && npm --version || echo missing)"
  printf '%-28s %s\n' "npm registry:" "$(command -v npm >/dev/null 2>&1 && npm config get registry || echo unavailable)"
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
  ./clipnest.sh snap            Build locally in LXD
  ./clipnest.sh snap-remote     Build remotely on Canonical Launchpad
  ./clipnest.sh install         Build in LXD, install and launch the local snap
  ./clipnest.sh install-remote  Remote-build, install and launch the local snap
  ./clipnest.sh publish [track] Build locally and publish (default: edge)
  ./clipnest.sh publish-remote [track] Remote-build and publish
  ./clipnest.sh lxd-network-test Test DNS/HTTPS inside a temporary LXD container
  ./clipnest.sh run             Run the installed snap
  ./clipnest.sh remove          Remove the installed snap
  ./clipnest.sh reset-js        Remove and reinstall frontend build dependencies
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
  snap-remote|remote-build) build_snap_remote ;;
  install|install-snap) install_snap_local ;;
  install-remote|remote-install) install_snap_remote ;;
  publish) publish_snap "${2:-edge}" ;;
  publish-remote) publish_snap_remote "${2:-edge}" ;;
  lxd-network-test) lxd_network_test ;;
  run) snap run "$SNAP_NAME" ;;
  remove|uninstall) sudo snap remove "$SNAP_NAME" ;;
  reset-js)
    rm -rf node_modules
    install_node
    install_js_dependencies
    ;;
  clean)
    rm -rf dist node_modules src-tauri/target
    log "Generated files removed."
    ;;
  help|-h|--help) show_help ;;
  *) die "Unknown command: $command_name. Run ./clipnest.sh help" ;;
esac
