# ClipNest

> **Build-time dependencies:** Rust/Cargo and Node.js/npm are needed only when building ClipNest from source. Users who install the published Snap need only `sudo snap install clipnest`; they do not need Rust or npm.


ClipNest is a privacy-first Linux clipboard history manager built with Tauri 2,
Rust, React, TypeScript, Tailwind CSS and SQLite.

## Downloaded ZIP: run locally with one command

Make sure the ZIP is actually in your current directory. For a browser download,
it is normally in `~/Downloads`:

```bash
cd ~/Downloads
unzip clipnest.zip
cd clipnest
chmod +x clipnest.sh scripts/*.sh
./clipnest.sh dev
```

`./clipnest.sh dev` does **not** run `apt update`. On Ubuntu and Debian it installs
only the missing native packages using the package indexes already present on
the computer. This prevents an unrelated broken third-party PPA from stopping
ClipNest setup.

Run an environment check at any time:

```bash
./clipnest.sh doctor
```

## Build and install a local snap with one command

```bash
./clipnest.sh install
```

After installation:

```bash
clipnest
```

Local unsigned snaps are installed with `--dangerous`; use this only for a snap
you built from source yourself.

## Publish to the Snap Store

The configured snap name is `clipnest`.

```bash
./clipnest.sh publish edge
./clipnest.sh publish stable
```

After the stable revision passes Snap Store review, the public command is:

```bash
sudo snap install clipnest
```

Snap names are globally unique. Registration will fail if another publisher has
already reserved `clipnest`.

## Manual local development

Requirements:

- Linux
- Node.js 20+
- Rust stable
- WebKitGTK 4.1 development libraries
- GTK/AppIndicator and XDo development libraries

Then:

```bash
npm ci
npm run tauri:dev
```

## Main features

- Text, rich text, URL, JSON, code, file and image clipboard history
- Fast search, filters, pinning and tags
- Deduplication and retention policies
- Sensitive-value detection and temporary/never/encrypted storage policies
- XChaCha20-Poly1305 encrypted vault with Argon2 key derivation
- Templates with variables
- Developer text transformations
- Plain and encrypted backup/restore
- Tray, notifications, autostart and global shortcut support
- X11 and Wayland-aware clipboard integration

## Linux compatibility

The Snap targets Linux distributions that support snapd. Clipboard monitoring
and global shortcuts are subject to each desktop compositor's security model;
GNOME Wayland, KDE, Sway, Hyprland and X11 can behave differently.

See `docs/compatibility.md` and `docs/SNAP_STORE.md`.

## Licence

GPL-3.0-or-later.


## When local Snapcraft LXD has no network

Use Canonical's remote Launchpad builder:

```bash
./clipnest.sh install-remote
```

For Store publication:

```bash
./clipnest.sh publish-remote edge
```

Remote build uploads the open-source project publicly to Launchpad.
