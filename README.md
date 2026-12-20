# Modern Rust Lab Living Reference

**Version 1.0.0 — Jean-Marc Watson**

A source-available educational reference containing 400 executable Rust labs, designed for developers learning Rust, including experienced C++ programmers. Examples combine focused code, assertions and explanatory commentary. The companion book is planned, not yet published.

## Workspace

| Edition | Examples |
| --- | ---: |
| 2015 | 81 |
| 2018 | 7 |
| 2021 | 7 |
| 2024 | 305 |

The workspace has no external crate dependencies. The edition of a crate is not its minimum compiler version. Use Rust 1.100.1 (the reported validation toolchain) or a compatible newer stable release. Older compilers are not supported or verified by this release.

## Getting started

Install Rust through [rustup](https://rustup.rs/). On Windows with the MSVC toolchain, install the required Visual C++ build tools and Windows SDK. Open the directory containing Cargo.toml in RustRover, VS Code or a terminal.

```powershell
rustup component add rustfmt clippy
rustc --version
cargo run -p rust2015 --example ownership
cargo test --workspace --all-targets
```

Find examples by permanent ID in [FEATURE_MATRIX.csv](FEATURE_MATRIX.csv). The matrix records provisional feature introduction information, not per-example minimum supported Rust versions. See [historical metadata](docs/HISTORICAL_METADATA.md).

## Validation

From the workspace root on Windows PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/validate.ps1
```

The script runs formatting, build, strict Clippy, tests, doctests and all 400 examples individually. It writes `validation-summary.csv` and per-check logs under `validation-logs/`. Output appears after each check; compilation can take several minutes. The archived [RC4 report](docs/validation-v1.0.0-rc4.csv) records 405 successful checks. This publication package preserves the validated executable files and manifests byte-for-byte; the packaging itself has not been rerun on Windows.

## Documentation and licence

- [Release notes](CHANGELOG.md)
- [Historical metadata and limitations](docs/HISTORICAL_METADATA.md)
- [Book chapter mapping](docs/LAB_CHAPTERS.csv) (provisional)
- [Educational-use terms](LICENSE) — source-available, not open source.
- [Third-party notices](THIRD_PARTY_NOTICES.md)

Examples are educational, not production-ready. Historical compiler compatibility, exhaustive API coverage and independent legal review are not claimed.
