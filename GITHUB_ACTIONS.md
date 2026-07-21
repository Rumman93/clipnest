# GitHub Actions build

This package includes `.github/workflows/build-snap.yml`.

The workflow can be started in either way:

1. Push the project to any branch. The workflow runs automatically.
2. Open **GitHub → Actions → Build ClipNest Snap → Run workflow**, choose the branch, and run it manually.

After the workflow completes, download the Snap from the **Artifacts** section of the workflow run.

Test the downloaded package locally:

```bash
sudo snap remove clipnest-manager 2>/dev/null || true
sudo snap install ./clipnest-manager_0.1.6_amd64.snap --dangerous
snap run clipnest-manager.clipnest
```

Only upload it to the Snap Store after the normal ClipNest interface works:

```bash
snapcraft upload --release=edge clipnest-manager_0.1.6_amd64.snap
```
