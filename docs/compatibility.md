# Linux compatibility

## Supported distribution strategy

ClipNest ships several distribution formats rather than claiming one package works everywhere:

| Distribution family | Preferred package |
|---|---|
| Ubuntu, Debian, Linux Mint, Pop!_OS | DEB or Snap |
| Fedora, RHEL-compatible, openSUSE | RPM, Flatpak, or AppImage |
| Arch, Manjaro, EndeavourOS | PKGBUILD or AppImage |
| Other glibc-based desktop Linux | AppImage or Flatpak |
| NixOS | build from source or create a Nix derivation |
| Alpine/musl | build from source with the required WebKitGTK packages |

## Display-server matrix

| Session | Text/images | HTML/RTF/files | Source app | Global shortcut | Notes |
|---|---:|---:|---:|---:|---|
| X11 | Strong | Strong with `xclip` | Strong with `xdotool` | Usually strong | Most permissive environment |
| KDE Plasma Wayland | Good | Good with `wl-clipboard` | Limited | Compositor-dependent | Verify portal/global-shortcut behavior |
| Sway/wlroots | Good with data-control | Good with `wl-clipboard` | Good with `swaymsg` | Compositor-dependent | Data-control normally available |
| Hyprland | Good with data-control | Good with `wl-clipboard` | Good with `hyprctl` | Compositor-dependent | Test each Hyprland release |
| GNOME Wayland | Restricted/variable | Restricted/variable | Limited | Portal-dependent | GNOME intentionally restricts passive clipboard observation |
| XWayland application under Wayland | Variable | Variable | Variable | Variable | Depends on compositor bridge behavior |

## Optional helper tools

- `wl-clipboard`: `wl-paste` and `wl-copy` for Wayland rich formats and file URI lists
- `xclip`: X11 rich formats and file URI lists
- `xdotool`: active X11 application/window metadata
- `swaymsg`: source-window metadata under Sway
- `hyprctl`: source-window metadata under Hyprland

Missing helpers do not prevent the application from starting. Their related enhancements simply become unavailable.

## What “works on Linux” means

The application code is distribution-neutral and Tauri supports major Linux package formats. However, Linux desktop integration is not uniform. Store claims should say “supports major Linux distributions and X11/Wayland with documented compositor limitations,” not “guaranteed on every Linux operating system.”
