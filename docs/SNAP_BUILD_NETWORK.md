# Snap build networking

Snapcraft uses an isolated LXD build environment on Linux. The host can have
internet access while the container cannot reach DNS or HTTPS endpoints.

## Test local LXD networking

```bash
./clipnest.sh lxd-network-test
```

## Build without local LXD

For this open-source project, use Canonical Launchpad remote build:

```bash
./clipnest.sh snap-remote
```

The source is uploaded publicly to Launchpad and the completed `.snap` is
downloaded to the project directory.

## Build, install and launch remotely

```bash
./clipnest.sh install-remote
```

## Publish remotely

```bash
./clipnest.sh publish-remote edge
```

Test the edge release before promoting a revision to stable.
