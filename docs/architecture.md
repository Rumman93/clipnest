# Architecture

## Runtime layout

```text
React / TypeScript WebView
        │ Tauri IPC commands
        ▼
Rust application core
 ├── clipboard monitor thread
 ├── content classification and secret detection
 ├── SQLite repository
 ├── vault encryption service
 ├── text transformation service
 ├── Linux desktop integration
 └── tray / autostart / global-shortcut plugins
```

## Backend modules

- `clipboard.rs`: background polling, deduplication, text/image/rich-content capture, retention cleanup, and UI change events
- `database.rs`: schema, queries, tags, templates, settings, backups, and cleanup
- `detection.rs`: content classification and sensitive-content rules
- `crypto.rs`: Argon2 key derivation and authenticated encryption
- `platform.rs`: display-server detection, source application discovery, and rich clipboard helper integrations
- `transform.rs`: deterministic text and developer transformations
- `commands.rs`: typed Tauri IPC boundary
- `state.rs`: database handle, monitoring flag, image directory, and in-memory vault key

## Database

SQLite is opened per operation. WAL mode permits concurrent reads while the monitor writes. Clipboard content hashes support deduplication without preventing users from disabling deduplication.

Main tables:

- `clipboard_items`
- `tags`
- `clipboard_item_tags`
- `templates`
- `settings`
- `meta`

## Clipboard loop

The monitor runs outside the UI thread because Linux clipboard libraries may block or deadlock when used from the main thread. Every cycle:

1. Load settings and monitoring state
2. Identify the focused application where possible
3. Skip excluded applications
4. Try file/HTML/RTF clipboard formats
5. Try plain text
6. Try image content
7. Classify and inspect for secrets
8. Apply the configured sensitive-data policy
9. Insert or touch the database row
10. Notify the frontend
11. Periodically remove expired/old entries

## Encryption

The user passphrase is never stored. ClipNest stores:

- a random salt
- an encrypted known-value verifier

The passphrase and salt derive a 256-bit key through Argon2. Sensitive payloads use XChaCha20-Poly1305 with a random 192-bit nonce. The key remains only in process memory while the vault is unlocked.
