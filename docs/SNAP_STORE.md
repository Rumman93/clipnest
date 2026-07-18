# Publish ClipNest to the Snap Store

The snap package name configured by this project is:

```text
clipnest
```

Snap names are globally unique. Confirm that your publisher account can register
`clipnest` before relying on this exact public install command.

## One-command local snap installation

From the project root:

```bash
./clipnest.sh install
```

This builds an isolated snap through LXD, installs it with `--dangerous` for
local testing, and launches it.

Run the installed package later with:

```bash
clipnest
```

## First Store release

Create an Ubuntu One/Snapcraft developer account, then run:

```bash
./clipnest.sh publish edge
```

After testing the edge release:

```bash
./clipnest.sh publish stable
```

Once the stable revision passes Store review, users install it with:

```bash
sudo snap install clipnest
```

## Manual commands

```bash
snapcraft login
snapcraft register --yes clipnest
snapcraft --use-lxd
snapcraft upload --release=edge clipnest_0.1.0_amd64.snap
```

## Store listing assets

Ready-to-copy listing text, privacy policy, release notes, screenshot guidance,
and a manual publishing script are available in the `store/` directory.
