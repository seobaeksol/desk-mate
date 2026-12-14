# Contributing to Desk Mate

Thank you for your interest in contributing to Desk Mate!

## Prerequisites

- Windows 10 or 11 (x86_64)
- Rust stable toolchain (`x86_64-pc-windows-msvc`) with `rustfmt` and `clippy`

## Development Workflow

```powershell
# Format code
cargo fmt --all

# Run all tests
cargo test --workspace

# Build release binary
cargo build --release

# Run built-in self-test
.\target\release\desk-mate.exe --self-test
```

## Architecture & Quality Rules

1. **Isolate `unsafe` code**: Keep all Win32 FFI and `unsafe` blocks strictly inside `desk-mate-platform`, wrapped in RAII types with `catch_unwind` at callback boundaries. All other crates enforce `#![forbid(unsafe_code)]`.
2. **Zero network dependencies**: Do not add HTTP, socket, TLS, DNS, or telemetry crates. CI audits `cargo tree` automatically.
3. **Keep `i18n` exhaustive and user-friendly**: Every new UI string must be added to `TextKey` in `desk-mate-core/src/i18n.rs` with both `Locale::Ko` and `Locale::En` entries. Use plain everyday labels and add 1–2 sentence hover tooltips for editor controls.
4. **Add tests for behavior changes**: Include unit or integration tests in the relevant crate's `tests/` directory.
5. **Respect privacy invariants**: Never store, log, or expose raw virtual key sequences, typed text, active window titles, or process names.

## Pull Requests

- Keep changes focused and well-scoped.
- Ensure `cargo fmt --all -- --check`, `cargo test --workspace`, and `.\target\release\desk-mate.exe --self-test` pass before opening a PR.
- Update `docs/` when user-facing behavior or skin format options change.
