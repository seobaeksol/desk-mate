# Security & Privacy Policy

## Privacy by Construction

Desk Mate is designed so typed text can never be recorded or exfiltrated:

- **Immediate signal classification**: The Windows low-level keyboard hook (`WH_KEYBOARD_LL`) maps every `WM_KEYDOWN` / `WM_SYSKEYDOWN` event inside the hook callback to one of three variants: `Enter`, `Backspace`, or `Other`. Raw virtual key codes never leave the callback.
- **No keystroke history**: Only monotonic timestamps inside a 1.2-second sliding window are kept in memory to calculate characters per second (CPS). Older timestamps are discarded every tick.
- **Zero network dependencies**: No HTTP, socket, TLS, DNS, update, or telemetry crates exist in `Cargo.lock`. CI enforces this automatically with `cargo tree`.
- **Least privilege**: Desk Mate runs with standard user permissions (`asInvoker`).
- **Path traversal protection**: Skin identifiers containing `..`, `/`, `\`, `:`, or control characters are rejected and fall back to the built-in default skin.

## Reporting a Vulnerability

If you discover a security or privacy issue, please open a **GitHub Security Advisory** (private vulnerability report) on the repository instead of posting exploit details in a public issue. Include:

- Affected version and Windows build
- Steps to reproduce
- Expected vs. actual behavior
- Potential impact

Maintainers will acknowledge reports and coordinate a fix as promptly as possible.
