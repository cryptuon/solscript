# Security Policy

## Reporting a vulnerability

SolScript is pre-launch. Security findings are tracked in **public issues** on purpose, so that fixes and discussion stay visible.

1. **Default:** open an issue with the `security` label: https://github.com/cryptuon/solscript/issues/new
2. **If a finding must stay private** (for example, it affects a program someone has already deployed), use **[Report a vulnerability](https://github.com/cryptuon/solscript/security/advisories/new)** instead, or email **contact@cryptuon.com** with "SECURITY: solscript" in the subject.

We aim to acknowledge reports within 3 working days.

Please include:

- A description of the issue and its impact
- A minimal Solidity input and the generated Rust/Anchor output, or other steps to reproduce
- The SolScript version or commit, and your Solana/Anchor toolchain versions
- Any mitigation you have identified

## What is in scope

SolScript is a compiler, so the most serious bugs are ones where **valid-looking source compiles into a program that behaves differently from what the source says**. Examples: missing signer or owner checks, wrong PDA seeds or constraints, arithmetic that silently wraps, and builtins that compile to constants. Please report these with the `security` label even if they look like "just" codegen bugs.

Also in scope: the CLI, the language server, the VS Code extension and the playground backend in this repository.

Out of scope:

- Vulnerabilities in third-party dependencies (Anchor, Solana crates, LLVM); report those upstream first
- Problems that need physical access to a machine or a misconfigured deployment

## Status

SolScript is pre-1.0 and has not been audited. Do not use generated programs to hold real value on mainnet. Fixes go to `main` and the next release; older versions are not patched.

## Coordinated disclosure

We will work with you on a fix and a disclosure date, and credit you in the advisory unless you prefer otherwise. If you reported privately, please give us reasonable time to ship a fix before publishing, and test only against local validators or devnet, never against other people's programs or funds. There is no bug bounty.
