# SigmaOS-memtester

memtester(8)-compatible memory test

**Status:** Implemented · stability `stable` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `memtester`, `sigmaos-memtester`
- **Depends on:** none declared
- **Test evidence:** `4 integration tests; 8/8 pattern tests pass on live buffer`
- **Next milestone:** mlock/hugepages, byte-level (non-u64) patterns, upstream test parity

## Overview

memtester(8)-compatible memory test

- **Category:** System Utilities
- **Engine:** memtester
- **Tier:** 2
- **Language:** Rust
- **Provides:** `memtester`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Build & Test

```sh
cargo build
cargo test
```

## Contract

This component declares its interface in `COMPONENT.toml`:

- `provides` — capabilities other components may depend on
- `depends_on` — component names this component requires

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).

## What's next

- Declared next milestone: mlock/hugepages, byte-level (non-u64) patterns, upstream test parity
- Verify declared maturity against `cargo test` evidence in STATUS.md; close any gap before claiming a higher tier.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-memtester)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
