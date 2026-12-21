# SigmaOS-udev

SigmaOS device event processor, rules engine, and persistent device naming CLI (`#![forbid(unsafe_code)]`, `GPL-3.0-or-later`).

## Features

- `parse-uevent [--json] <file|->`: parses and validates kernel `ACTION`/`DEVPATH`/`SUBSYSTEM`/`DEVNAME`/`SEQNUM` uevents, rejecting path traversal.
- `check-rules <rules-file>`: parses and validates udev rule syntax (`==`, `!=`, `=`, `+=`, `ENV{...}`, `%k`, `$env{...}`).
- `eval --rules <rules-file> [--json] <uevent-file|->`: evaluates rules against a uevent to compute persistent device name, symlinks, owner/group/mode, and environment.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
