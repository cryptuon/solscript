# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Claude Code / Codex plugin for agents that write SolScript (#58).
- `AGENTS.md`, an issue-picking guide and private vulnerability reporting.

### Changed

- README, ROADMAP and docs describe what the compiler does today; LLVM mode is
  marked experimental and `solscript fmt` as check-only.
- MSRV set to Rust 1.85; `Cargo.lock` is committed.
- Solana CLI install hints point at the Anza installer.
- The CLI docs example depends on `spl-token` 8 from crates.io, the version
  `anchor-spl` 0.32 uses, instead of the archived solana-program-library git
  repository (#10).





### Fixed

- The parser accepts a single statement as the body of `if`/`else`/`while`/`for` (#59).
- `solscript fmt` and LSP formatting no longer delete function bodies.
- `block.number` is lowered to the Clock slot, not the Unix timestamp.
- The README Quick start creates the project outside the clone, so `build-bpf`
  no longer fails with a Cargo workspace error (#119).

## [0.1.1] - 2026-01-20

Published to crates.io as `solscript-cli` 0.1.1. There is no git tag for this version.

### Added

- Solidity-to-Anchor compiler: parser, type checker and Rust/Anchor code
  generation, with `mapping` lowered to PDAs and account structs generated.
- `solscript` CLI (`new`, `check`, `build`, `test`, `deploy`, `fmt`), language server and VS Code extension.
- Token transfer support and examples.

[Unreleased]: https://github.com/cryptuon/solscript/commits/main
