# ClipNest 0.1.7 Snap build

This release changes the Snap runtime strategy instead of adding more portal permissions.

## Runtime design

- The strict Snap runs the GTK/WebKit window through XWayland (`GDK_BACKEND=x11`).
- `WAYLAND_DISPLAY` is removed by the Snap launcher.
- Clipboard monitoring, copying, image capture, and active-window detection use `xclip` and `xdotool` inside the Snap.
- Native DEB/RPM/AppImage builds keep the Tauri clipboard, notification, autostart, global-shortcut, opener, and single-instance integrations.
- The Snap does not register those portal/D-Bus-sensitive plugins and the frontend does not call them.

## Versions

- Snap: `0.1.7`
- Cargo: `0.1.7`
- npm: `0.1.7`
- Tauri: `0.1.7`

## Expected artifact

`clipnest-manager_0.1.7_amd64.snap`
