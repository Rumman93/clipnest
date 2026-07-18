<div align="center">

# ClipNest

### A fast, private, and developer-friendly clipboard history manager for Linux

![Linux](https://img.shields.io/badge/Platform-Linux-FCC624?logo=linux&logoColor=111111)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=ffffff)
![Rust](https://img.shields.io/badge/Rust-Stable-000000?logo=rust&logoColor=ffffff)
![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=111111)
![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?logo=typescript&logoColor=ffffff)
![License](https://img.shields.io/badge/License-GPL--3.0-blue)

ClipNest keeps copied text, links, code, images, rich content, and file paths searchable on your own computer. It is local-first, keyboard-friendly, and built with privacy controls for sensitive clipboard data.

</div>

---

## Why ClipNest?

Clipboard history is useful, but it can also retain passwords, tokens, personal information, and other sensitive content. ClipNest combines a productive clipboard workflow with configurable privacy protection.

- Search and reuse previously copied content
- Pin important clips and organize them with tags
- Detect likely secrets before storing them
- Apply useful transformations to text, code, JSON, and URLs
- Keep clipboard history local by default
- Protect selected content with an encrypted vault

---

## Features

### Clipboard history

- Plain text, rich text, HTML, RTF, URLs, code, JSON, images, and file paths
- Automatic clipboard monitoring
- Fast full-text search
- Content-type filters
- Duplicate detection using content hashes
- Copy count and recent-use tracking
- Configurable history size and retention period

### Organization and productivity

- Pin frequently used items
- Add and search tags
- Reusable text templates with `{{variables}}`
- Keyboard-first navigation
- System tray controls
- Configurable global shortcut
- Optional start-at-login support
- Plain and encrypted backup and restore

### Privacy and sensitive-data protection

ClipNest can identify common sensitive patterns, including:

- JWT and bearer tokens
- API keys and secret assignments
- Private-key blocks
- Database connection strings
- OTP-style values
- Card-like numbers with validation
- User-defined regular expressions

Available storage policies:

- Never save sensitive content
- Save temporarily and delete automatically
- Save inside the encrypted vault
- Pause clipboard monitoring at any time
- Exclude selected applications where supported

> ClipNest is a clipboard manager, not a password manager. Sensitive-data detection is best-effort and may produce false positives or false negatives.

### Developer tools

Apply transformations without leaving the application:

- Format or minify JSON
- Validate JSON
- Base64 encode and decode
- URL encode and decode
- Uppercase, lowercase, and title case
- Trim or normalize whitespace
- Sort lines
- Remove duplicate lines
- Escape or unescape text
- Detect common code and data formats

### Linux desktop integration

- X11 clipboard support
- Wayland-aware clipboard support
- Image and rich-format handling
- System notifications
- System tray integration
- Global keyboard shortcut support
- Source-application detection where the desktop environment permits it

---

## Quick start

### Requirements

- A desktop Linux distribution
- Internet access during the first setup
- `sudo` permission for installing missing system packages

Supported automatic setup scripts are included for:

- Ubuntu, Debian, Linux Mint, and Pop!_OS
- Fedora and related distributions
- Arch Linux, Manjaro, and EndeavourOS
- openSUSE

### One-command setup and run

From the project root, run:

```bash
chmod +x clipnest.sh scripts/*.sh && ./clipnest.sh dev
```

The command automatically:

1. Detects your Linux distribution
2. Installs missing native Tauri dependencies
3. Checks for Node.js 20 or newer
4. Checks for Rust and Cargo
5. Installs JavaScript dependencies from the public npm registry
6. Starts the native ClipNest desktop application

The first launch may take several minutes because Rust and frontend dependencies must be downloaded and compiled. Later launches reuse installed dependencies.

### Start ClipNest again

```bash
./clipnest.sh
```

or:

```bash
./clipnest.sh dev
```

### Check your environment

```bash
./clipnest.sh doctor
```

This reports the detected Linux session, Node.js, npm registry, Rust, Cargo, WebKitGTK, and other relevant dependencies.

---

## Manual local development

Developers who already have the required dependencies installed can run:

```bash
npm ci
npm run tauri:dev
```

Build production desktop bundles with:

```bash
./clipnest.sh build
```

Generated packages are placed under:

```text
src-tauri/target/release/bundle/
```

### Useful project commands

| Command | Purpose |
|---|---|
| `./clipnest.sh` | Set up missing requirements and start ClipNest |
| `./clipnest.sh dev` | Start the native Tauri development application |
| `./clipnest.sh setup` | Install or verify local prerequisites |
| `./clipnest.sh doctor` | Display environment diagnostics |
| `./clipnest.sh build` | Build production Linux bundles |
| `./clipnest.sh reset-js` | Reinstall frontend dependencies |
| `./clipnest.sh clean` | Remove generated build files |
| `./clipnest.sh help` | Show all available helper commands |

---

## Keyboard workflow

The default quick-access shortcut is:

```text
Ctrl + Shift + V
```

Common actions include:

| Action | Shortcut |
|---|---|
| Open ClipNest | `Ctrl + Shift + V` |
| Move between clips | `Up` / `Down` |
| Copy selected clip | `Enter` |
| Pin or unpin | `Ctrl + P` |
| Delete selected clip | `Delete` |
| Close the quick panel | `Esc` |

Shortcut behavior can vary by desktop environment when another application or compositor reserves the same combination.

---

## Linux compatibility

ClipNest is designed for major desktop Linux distributions, but Linux clipboard behavior is not identical across every desktop environment.

| Environment | Expected support | Notes |
|---|---|---|
| X11 | Strong | Most permissive clipboard and window-metadata access |
| KDE Plasma Wayland | Good | Some shortcut behavior depends on compositor settings |
| Sway / wlroots | Good | Rich support when the data-control protocol is available |
| Hyprland | Good | Source-window metadata may use `hyprctl` |
| GNOME Wayland | Restricted | Passive clipboard observation is intentionally limited |
| XWayland | Variable | Behavior depends on the active compositor |

Optional helper tools improve integration:

- `wl-clipboard` for Wayland clipboard formats
- `xclip` for X11 clipboard formats
- `xdotool` for active X11 application details
- `swaymsg` for Sway window details
- `hyprctl` for Hyprland window details

Missing optional helpers do not prevent ClipNest from starting. Their related enhancements are simply unavailable.

See [`docs/compatibility.md`](docs/compatibility.md) for more information.

---

## Local data and privacy

ClipNest is local-first:

- Clipboard history is stored on the user's computer
- No cloud account is required
- Telemetry is disabled by default
- Retention policies are configurable
- Protected clips use authenticated encryption
- Encrypted backups use a separate passphrase

The encrypted vault protects stored values at rest. It cannot protect content while it is visible in the interface, present in the operating-system clipboard, or being used by another application.

See [`docs/privacy.md`](docs/privacy.md) and [`SECURITY.md`](SECURITY.md) for the full privacy and threat model.

---

## Technology stack

| Layer | Technology |
|---|---|
| Desktop framework | Tauri 2 |
| Native backend | Rust |
| Interface | React and TypeScript |
| Styling | Tailwind CSS |
| Local database | SQLite |
| Encryption | XChaCha20-Poly1305 |
| Key derivation | Argon2 |
| Frontend build | Vite |

---

## Project structure

```text
clipnest/
├── src/                    # React and TypeScript interface
├── src-tauri/              # Rust backend and Tauri configuration
├── scripts/                # Linux dependency setup and verification
├── docs/                   # Architecture, privacy, and compatibility notes
├── packaging/              # Linux desktop packaging resources
├── clipnest.sh             # One-command project helper
├── package.json            # Frontend scripts and dependencies
└── README.md
```

---

## Troubleshooting

### Rust was installed but Cargo is not found

```bash
source "$HOME/.cargo/env"
./clipnest.sh dev
```

### npm cannot reach the registry

```bash
npm config delete proxy
npm config delete https-proxy
npm config set registry https://registry.npmjs.org/
npm ping --registry=https://registry.npmjs.org/
./clipnest.sh reset-js
```

### Clipboard items are missing on Wayland

Confirm that `wl-clipboard` is installed:

```bash
which wl-copy
which wl-paste
```

Then restart ClipNest.

### Global shortcut does not open the application

The shortcut may already be reserved. Change the shortcut in ClipNest settings or your desktop environment's keyboard-shortcut configuration.

### Run full diagnostics

```bash
./clipnest.sh doctor
```

---

## Contributing

Contributions, bug reports, compatibility reports, documentation improvements, and feature proposals are welcome.

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before submitting a pull request.

For security-sensitive issues, follow the private reporting guidance in [`SECURITY.md`](SECURITY.md).

---

## License

ClipNest is released under the **GNU General Public License v3.0 or later**.

See [`LICENSE`](LICENSE) for the complete license text.
