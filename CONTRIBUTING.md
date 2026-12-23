# Contributing

Thanks for your interest in contributing. SolScript is a pre-1.0 compiler from Cryptuon Research. APIs and behaviour may change between releases. Issues and PRs are welcome.

## Pick an issue

- Browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) or the issue labels:
  [`good first issue`](https://github.com/cryptuon/solscript/labels/good%20first%20issue) (small and well defined),
  [`help wanted`](https://github.com/cryptuon/solscript/labels/help%20wanted) (maintainers would welcome a PR), and
  [`agent-ready`](https://github.com/cryptuon/solscript/labels/agent-ready) (scoped with file pointers and acceptance criteria).
- Comment on the issue to claim it before you start, so two people don't do the same work. If you go quiet for two weeks, the issue is open to others again.
- Open one PR per issue and link it with `Fixes #N`.
- The org-wide guide is at https://github.com/cryptuon/.github/blob/main/CONTRIBUTING.md. [AGENTS.md](AGENTS.md) has the exact commands CI runs and the repo layout.

## Development setup

```sh
rustup toolchain install stable          # MSRV is 1.91
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all --locked
```

To build generated programs into `.so` files you also need the Solana CLI (`sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"`) and Anchor. Use `solana-test-validator` or devnet only. Never use a funded keypair in tests or examples.

## Reporting issues

When opening an issue, please include:

- The version (or commit) you're on
- Your platform / language runtime version
- A minimal reproduction
- What you expected vs. what happened

If you have a fix or workaround, mention it — even partial information helps.

## Pull requests

1. **Fork** the repository and create a feature branch from `main`.
2. **Make focused changes**: keep each PR scoped to one logical change.
3. **Add tests** for new behavior or bug fixes when there's a reasonable place to put them.
4. **Run existing tests** locally and ensure they pass.
5. **Write a clear commit message** that explains *why* the change is needed, not just *what* changed.
6. **Open a PR** with a description that covers motivation, approach, and any tradeoffs.

Smaller, well-described PRs are merged faster than large multi-purpose ones.

## Code style

- Match the existing style in the file you're editing.
- Run `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings` before pushing.
- Add type annotations where the language supports them.
- Avoid drive-by reformatting unrelated code in the same PR.

## Tests

- Add tests for new behavior when there's a reasonable place to put them.
- Update tests that the change breaks rather than deleting them; if behavior is genuinely deprecated, document why in the PR.

## Documentation

- Update the README or docs site (`documentation/`) when public behavior changes.
- New features that are reachable from the public API need at least a one-paragraph note.

## Areas that need help

- Moving generated projects to Anchor 1.x and SBPFv3 ([#2](https://github.com/cryptuon/solscript/issues/2))
- End-to-end tests that build and run generated programs ([#5](https://github.com/cryptuon/solscript/issues/5))
- A conformance corpus and coverage matrix ([#6](https://github.com/cryptuon/solscript/issues/6))
- Documentation and examples

## Releasing

Maintainers only. Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading, bump the workspace version in `Cargo.toml`, and merge that to `main`.
Then tag the merge commit `vX.Y.Z` and push the tag (`git tag vX.Y.Z && git push origin vX.Y.Z`).
The release workflow creates the GitHub Release with that `CHANGELOG.md` section as its notes, and fails if the section is missing.
Publishing to crates.io is still a manual `cargo publish`.

## Code of conduct

This project follows the [Cryptuon code of conduct](https://github.com/cryptuon/.github/blob/main/CODE_OF_CONDUCT.md).

## Questions

Ask in [Discussions (Q&A)](https://github.com/cryptuon/solscript/discussions) if you're unsure about:

- Whether a contribution is in scope
- How to set up the development environment
- Architecture or design decisions
- Whether a feature is planned

Reaching the maintainers privately: **contact@cryptuon.com**. Security findings go in public issues with the `security` label by default; see [SECURITY.md](SECURITY.md) for the private option.
