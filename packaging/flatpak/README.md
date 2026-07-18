# Flatpak packaging

Build the native release binary first:

```bash
npm ci
npm run tauri:build -- --no-bundle
flatpak-builder --force-clean build-dir packaging/flatpak/dev.clipnest.app.yml
```

The manifest uses a local release binary. For Flathub, replace local-file sources with reproducible, checksummed sources and generate offline Node/Rust dependency sources according to Flathub policy. Update the GNOME runtime version when preparing a release.
