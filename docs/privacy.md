# Privacy and threat model

## Principles

- Local-first storage
- No telemetry by default
- No cloud account
- Explicit retention controls
- Best-effort source application exclusion
- Secret-aware storage policies
- Authenticated encryption for protected clips and backup files

## Sensitive-content rules

Built-in detectors cover common patterns such as JWTs, bearer tokens, private-key blocks, AWS-style access keys, authenticated database URLs, secret assignments, OTP phrases, and Luhn-valid card-like values. Users may add custom regular expressions.

False positives and false negatives are possible. The safest policy is “Never save,” combined with application exclusions.

## Vault limitations

The encrypted vault protects database values at rest. It does not protect content while:

- displayed in the UI after unlock
- present in the operating-system clipboard
- used by another application
- exposed to a compromised desktop session

Locking the vault removes the key from ClipNest's managed application state. Operating systems may still page process memory, and this implementation is not positioned as a hardened secret manager.

## Backup formats

Plain backups are readable JSON. Encrypted backups wrap the JSON payload with a random salt and XChaCha20-Poly1305 ciphertext derived from a separate backup passphrase.
