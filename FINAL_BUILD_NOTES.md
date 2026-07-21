# ClipNest 0.1.6.2 final Snap build

This package contains the complete source project and the GitHub Actions workflow.

Key corrections:

- All project version fields are synchronized to `0.1.6.2`.
- The Snap artifact name no longer includes the branch name, so branch names containing `/` cannot break artifact upload.
- Manual workflow runs are enabled through `workflow_dispatch`.
- The GNOME extension provides the WebKitGTK runtime integration, so the duplicate WebKit layout and staged WebKit package entries were removed from `snapcraft.yaml`.
- Snap-specific backend safeguards remain in place for single-instance, autostart, and global-shortcut integrations.
