# AGENTS.md

Notes for coding agents (and humans) working on SolScript. SolScript is a Rust compiler that turns Solidity-syntax contracts into Anchor programs for Solana.

This file is for changing SolScript. If you are an agent *using* SolScript to write or port a contract, read the skills in [`skills/`](skills/) (`solscript-write`, `solscript-review`) and [Coding agents](documentation/docs/ide/agent-harnesses.md) instead.

## Commands

These are the commands `.github/workflows/ci.yml` runs. Clippy uses `-D warnings`, so any warning fails CI.

```sh
cargo fmt --all -- --check                        # format
cargo clippy --all-targets --locked -- -D warnings  # lint
cargo test --all --locked                         # unit tests (Linux, macOS, Windows in CI)
cargo build --release --locked                    # release build
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all --locked
cargo +1.85 check --all --locked                  # MSRV job
cargo test -p solscript-codegen                   # one crate
```

Minimum Rust version: 1.85 (`rust-version` in `Cargo.toml`). Edition 2021.

Optional, not run in CI:

```sh
# Builds a generated Anchor project into a .so (needs the Solana CLI + Anchor)
cargo test -p solscript-codegen anchor_build_integration -- --ignored
# Experimental LLVM backend (needs LLVM 18, LLVM_SYS_180_PREFIX set)
cargo test -p solscript-bpf --features llvm
```

## Layout

- `crates/solscript-ast`: AST types and spans.
- `crates/solscript-parser`: pest grammar (`src/solscript.pest`) and the AST builder (`src/parser.rs`).
- `crates/solscript-typeck`: type checker (`src/checker.rs`) and scopes.
- `crates/solscript-codegen`: lowers the AST to an IR (`src/ir.rs`), then emits Anchor/Rust (`src/rust_gen.rs`), an IDL (`src/idl_gen.rs`), a TypeScript client (`src/ts_gen.rs`) and tests (`src/test_gen.rs`). Most unit tests live in `src/lib.rs`.
- `crates/solscript-bpf`: runs `cargo build-sbf` on the generated project (`src/lib.rs`). `src/codegen.rs` holds the experimental LLVM backend, behind the `llvm` feature.
- `crates/solscript-cli`: the `solscript` binary (`src/main.rs`), project templates (`templates/`) and package management.
- `crates/solscript-lsp`: language server (tower-lsp).
- `examples/`: sample contracts. `vscode-extension/`: VS Code client (npm). `playground/`: web playground (separate Cargo workspace, excluded from the root workspace).
- `.claude-plugin/`, `skills/`, `commands/`: the Claude Code plugin and its marketplace entry, also read by Codex. The skills are for agents *using* SolScript. When you fix a compiler issue that a skill lists as a pitfall (for example #18, #22, #51), update `skills/solscript-write/SKILL.md` and `skills/solscript-review/SKILL.md` in the same PR. Check them with `claude plugin validate .`. There is no `.mcp.json`: SolScript has no MCP server yet.
- `llms.txt`: the short agent-facing index of the docs.
- `documentation/`: the MkDocs site published at https://docs.cryptuon.com/solscript/. `docs/`: internal design notes.

## Conventions

- Errors: each library crate has a `thiserror` error type; the CLI uses `miette`.
- If a construct can't be compiled correctly, return `CodegenError::UnsupportedFeature` (or `BpfError::Unsupported`). Never emit a placeholder constant: a silent wrong value in a value-holding program is worse than a compile error.
- Every codegen change needs a test in `crates/solscript-codegen/src/lib.rs` that asserts on the generated Rust.
- Generated code must stay readable Anchor. Users are told they can take it over and maintain it by hand.
- Keep GitHub Actions pinned by commit SHA, as in `ci.yml`.
- Tests must not need network access, a Solana validator or real keypairs, unless they are `#[ignore]` and documented above.
- Never deploy to mainnet or use a funded keypair. Use `solana-test-validator` or devnet.

## Do not touch

- README and ROADMAP status and limitation statements. Do not upgrade "experimental"/"planned" wording or add performance figures unless a test or benchmark in the repo backs the change.
- `Cargo.lock` beyond what your change needs. It was resolved so that it builds on Rust 1.85 (`CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback`). Do not run a blanket `cargo update`.
- Crate versions and crates.io publishing; releases are done by the maintainer.
- `captain-definition` and `Dockerfile` deploy settings, unless the issue is about them.

## Picking work

- Issues labelled [`agent-ready`](https://github.com/cryptuon/solscript/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready) name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/cryptuon/projects/1
- Comment on the issue to claim it, keep each PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow and https://github.com/cryptuon/.github/blob/main/CONTRIBUTING.md for org-wide guidance.
