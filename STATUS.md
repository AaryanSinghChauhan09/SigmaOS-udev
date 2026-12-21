# SigmaOS-udev — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS device event processor, udev rules engine, and persistent device naming CLI
- **Category / Domain:** `system` (Kernel, Bootloader & Hardware Abstraction)
- **Primary Language:** `Rust` · **Source Files:** 2 (558 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `udev`, `sigmaos-udev`
- **Depends On:** None declared

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-udev-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Arch/Linux LTS & hardened kernels, FreeBSD/OpenBSD kernel isolation, Redox/seL4 capability microkernel & Tock capsule patterns, systemd-boot/GRUB/Limine.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Netlink uevent socket listener and hwdb modalias matching
- **Test evidence:** cargo test (3 unit + 2 CLI integration tests), clippy -D warnings, fmt --check pass
- Declared next milestone: Netlink uevent socket listener and hwdb modalias matching
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
