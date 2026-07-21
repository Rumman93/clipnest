# Changelog

## 0.1.7

- Reworked the strict Snap runtime to use X11/XWayland instead of unsupported background Wayland portal calls
- Added a dedicated `xclip` clipboard backend for text, rich text, files, and PNG images in Snap
- Added a Snap launcher that forces the GTK/WebKit X11 backend and removes Wayland display variables
- Disabled portal and session-D-Bus-sensitive Tauri plugins only in the Snap runtime
- Added frontend runtime capability detection so unsupported Snap integrations are never invoked
- Simplified the GitHub Snap workflow and standardized all project versions at 0.1.7


## 0.1.1 - 2026-07-18

- Changed the Snap package and public command to `clipnest`.
- Removed automatic `apt update` from local Ubuntu/Debian setup.
- Added safer one-command local development and local Snap installation.
- Simplified Snapcraft packaging to install the native Tauri binary directly.
- Added environment diagnostics through `./clipnest.sh doctor`.
- Added `RUN_ME_FIRST.txt` and clearer download-folder instructions.

## 0.1.0 - 2026-07-18

- Initial complete Linux implementation
- Text, image, file URI, HTML, and RTF capture paths
- Search, filters, pinning, tags, deduplication, and retention
- Templates and developer transformations
- Secret detection and three sensitive-data policies
- Encrypted local vault and encrypted portable backups
- Tray, global shortcut, autostart, and theming
- AppImage, DEB, RPM, Snap, Flatpak, and Arch packaging foundations
