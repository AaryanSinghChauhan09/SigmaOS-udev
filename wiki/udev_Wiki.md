# SigmaOS-udev Component Wiki

SigmaOS device event processor, udev rules engine, and persistent device naming CLI

## Overview

SigmaOS-udev is a SigmaOS component. **Kind:** system · **Category:** system

**Provides:** `udev` `sigmaos-udev`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test (3 unit + 2 CLI integration tests), clippy -D warnings, fmt --check pass

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Netlink uevent socket listener and hwdb modalias matching

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
