# SigmaOS-shiny

Shiny interactive R/Python web app runtime for SigmaOS

## Overview
- **Category**: `platform`
- **Repository**: [AaryanSinghChauhan09/SigmaOS-shiny](https://github.com/AaryanSinghChauhan09/SigmaOS-shiny)
- **License**: GPL-3.0-or-later
- **Release Model**: Rolling release (`0.1.0`, no release tags)

## Architecture & Principles
- `#![forbid(unsafe_code)]` enforced
- Structured error handling via `thiserror`
- Deterministic Arrange-Act-Assert unit tests
- Environment-variable configuration only (no hardcoded credentials)

## Commands

```sh
sigmaos-shiny info                        runtime/binding detection
sigmaos-shiny env                         environment exports
sigmaos-shiny run <script.py> [args...]   run a script with the runtime
sigmaos-shiny check <module>              check a Python module import
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
