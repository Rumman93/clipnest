# Build the ClipNest Snap on GitHub

Push this project to any branch. The `Build ClipNest Snap` workflow runs automatically and can also be started manually from the Actions tab.

The downloaded artifact contains:

```text
clipnest-manager_0.1.7_amd64.snap
```

Install and test it locally:

```bash
sudo snap remove clipnest-manager --purge 2>/dev/null || true
sudo snap install ./clipnest-manager_0.1.7_amd64.snap --dangerous
snap list clipnest-manager
snap run clipnest-manager.clipnest
```

The Snap intentionally uses the X11/XWayland compatibility backend so background clipboard monitoring works without calling unsupported Wayland portal operations.
