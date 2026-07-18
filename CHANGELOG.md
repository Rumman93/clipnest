# Changelog

## 0.1.4 - 2026-07-18

- Use the explicit Snapcraft 9 `pack` command for local builds.
- Add Launchpad remote-build, remote install, and remote publish commands.
- Add LXD DNS/HTTPS diagnostic command.
- Improve failed-build messaging so no missing-snap error hides the actual cause.


## 0.1.3 - 2026-07-18

- Fixed Rust E0597 lifetime errors in SQLite query helpers.
- Materialized `rusqlite::MappedRows` results into local vectors before returning.
- Added explicit row result types for tag queries.
- Kept the Snap package and public command name as `clipnest`.

## 0.1.2 - 2026-07-18

- Replaced environment-specific npm artifact URLs with the public npm registry.
- Added a project-local `.npmrc`.
- JavaScript dependencies are now installed once and reused until `package-lock.json` changes.
- Added clearer npm proxy/registry diagnostics and `./clipnest.sh reset-js`.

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
