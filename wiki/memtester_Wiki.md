# SigmaOS-memtester Component Wiki

memtester(8)-compatible memory test

## Overview

SigmaOS-memtester is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** stable

**Provides:** `memtester`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Working

**Test evidence:** 4 integration tests; 8/8 pattern tests pass on live buffer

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

**Next milestone:** mlock/hugepages, byte-level (non-u64) patterns, upstream test parity

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
