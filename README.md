# SigmaOS-writer

> SigmaOS-writer CLI — front-end over the `SigmaOS_writer` integration library

Word-processor integration for SigmaOS: template management, launch/status
helpers, and version reporting for the writer component.

## Details

- **Kind:** binary + library (`SigmaOS-writer` / `SigmaOS_writer`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-writer <launch|status|version|templates>
sigmaos-writer --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-office](https://github.com/AaryanSinghChauhan09/SigmaOS-office)
- [SigmaOS-impress](https://github.com/AaryanSinghChauhan09/SigmaOS-impress)
