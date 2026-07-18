# Contributing

Thank you for contributing to ClipNest.

## Workflow

1. Open or claim an issue.
2. Create a focused branch.
3. Add tests for backend behavior.
4. Run frontend type checking and Rust quality checks.
5. Document compositor-specific behavior instead of hiding it.
6. Never add telemetry, remote calls, or sensitive-data collection without explicit user consent and project discussion.

## Code quality

```bash
npm run typecheck
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```
