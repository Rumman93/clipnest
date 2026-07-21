# Release checklist

1. Replace placeholder repository and publisher metadata.
2. Run frontend type checking and production build.
3. Run `cargo fmt`, Clippy, and tests on Ubuntu, Fedora, and Arch CI runners/containers.
4. Test X11 and at least GNOME, KDE, Sway, and Hyprland Wayland sessions.
5. Test copied text, image, file URI, HTML, and RTF content.
6. Verify global shortcut conflicts are reported clearly.
7. Verify app exclusions for common password managers.
8. Test vault lock/unlock, wrong passphrases, expiry, backup, and restore.
9. Verify tray behavior and launch-at-login.
10. Build and smoke-test AppImage, DEB, RPM, Snap, and Flatpak packages.
11. Run dependency and license review.
12. Publish a privacy policy and security contact.
13. Create screenshots and store metadata.
14. Use a beta/candidate channel before stable release.
