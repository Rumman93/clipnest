# Snap runtime strategy

ClipNest is a background clipboard manager. Native Wayland only sends normal clipboard selection events to the client with keyboard focus. That model does not provide a portable background clipboard-history API, and attempting to use desktop portals from a strict Snap produced `org.freedesktop.portal.Error.NotAllowed`.

For the Snap only, ClipNest therefore uses an X11/XWayland compatibility backend:

1. `snap/local/clipnest-launcher` sets `GDK_BACKEND=x11` and removes Wayland display variables.
2. Clipboard reads and writes use `xclip`.
3. Active-window metadata uses `xdotool`.
4. Tauri plugins that may use D-Bus or portals are not registered in the Snap runtime.
5. The frontend reads runtime capabilities and skips global shortcuts, notifications, and autostart in the Snap.

Native packages keep the original richer integrations.
