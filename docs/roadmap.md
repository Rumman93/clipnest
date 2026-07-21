# Product roadmap

ClipNest v0.1 is the complete local Linux desktop application in this repository. The following items are separate products or services and are intentionally not represented as finished desktop features:

- managed end-to-end encrypted cloud synchronization
- Android companion application
- organization/team snippet service and administration console
- third-party plugin marketplace and public plugin SDK
- commercial licensing, account, payment, and subscription infrastructure

The desktop application already supports passphrase-encrypted portable backups. A user can place those backup files in a folder synchronized by a service such as Syncthing or Nextcloud without giving ClipNest network access.

## Suggested sequence

1. Stabilize the Linux desktop release across the compatibility matrix.
2. Add signed automatic updates and reproducible release builds.
3. Design a versioned synchronization protocol with conflict handling.
4. Build an optional self-hosted sync service before any managed service.
5. Introduce team libraries only after permissions and audit logging are designed.
6. Publish a plugin API only after the core database and command interfaces are stable.
