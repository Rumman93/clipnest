# Snap Store screenshot guide

Capture screenshots from the real Linux application, not from a browser-only preview.

Recommended window size: 1280 × 780 or larger.
Recommended image format: PNG.
Do not include private clipboard content, usernames, tokens, email addresses, or unrelated desktop notifications.

## Prepare demonstration data

Use safe sample clips such as:

- https://example.com/docs
- A small JSON object with fictional names
- A short SQL query against an example table
- A harmless shell command such as `git status`
- A reusable customer-support template

## Capture sequence

1. History screen with several content types and one pinned clip
2. Settings/privacy screen showing retention and sensitive-data controls
3. Transformation menu on a JSON clip
4. Templates screen with a fictional reusable template
5. Backup/vault screen with no personal paths visible

## Ubuntu screenshot command

Focus the ClipNest window and run:

```bash
gnome-screenshot -w -f store/screenshots/01-history.png
```

Repeat with the filenames documented in STORE_LISTING.md.
