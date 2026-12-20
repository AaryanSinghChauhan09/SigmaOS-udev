# AGENTS.md — SigmaOS-udev

## Status

Placeholder repository — implementation pending. Do not treat any file here
as a working implementation.

## Rules

- Single `main` branch.
- GPL-3.0-or-later. SigmaOS identity only.
- No hardcoded secrets — env vars or secret manager only.
- Component manifest: `COMPONENT.toml`.

## Repository Skill

- Read `.agents/skills/sigmaos-udev-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
