# Build validation

Release candidate: ClipNest 0.1.4

Validated in the artifact environment:

- `bash -n clipnest.sh`
- `bash -n scripts/*.sh`
- `package.json` and Tauri JSON parsing
- `snapcraft.yaml` and GitHub workflow YAML parsing
- `npm ci`
- `npm run typecheck`
- `npm run build`
- Snap name, command, desktop file and icon consistently use `clipnest`
- No normal Ubuntu/Debian local-launch path invokes `apt update`

Not validated in the artifact environment:

- Native Rust compilation, because Rust and WebKitGTK development packages were
  unavailable in that environment. The reported E0597 failures were corrected by
  shortening the lifetime of `rusqlite::MappedRows` temporaries.
- LXD Snapcraft build and Snap Store review, which require snapd/LXD and a
  publisher account

The GitHub CI workflow performs Rust formatting, Clippy and tests on an Ubuntu
runner with the required native packages.
