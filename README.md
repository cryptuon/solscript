<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.svg">
    <img src=".github/assets/banner-light.svg" alt="SolScript: Solidity-to-Solana compiler that emits Anchor programs" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/cryptuon/solscript/actions/workflows/ci.yml"><img src="https://github.com/cryptuon/solscript/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="ROADMAP.md"><img src="https://img.shields.io/badge/status-alpha-orange.svg" alt="Status: alpha"></a>
  <a href="#status"><img src="https://img.shields.io/badge/token-none-lightgrey.svg" alt="Token: none"></a>
  <a href="https://github.com/cryptuon/solscript/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22"><img src="https://img.shields.io/github/issues/cryptuon/solscript/good%20first%20issue?label=good%20first%20issues" alt="Good first issues"></a>
  <a href="https://github.com/cryptuon/solscript/discussions"><img src="https://img.shields.io/github/discussions/cryptuon/solscript" alt="Discussions"></a>
  <a href="https://solana.com"><img src="https://img.shields.io/badge/target-Solana-9945FF.svg" alt="Target: Solana"></a>
</p>

<p align="center">
  <a href="https://docs.cryptuon.com/solscript/">Docs</a> ·
  <a href="https://solscript.cryptuon.com/">Website</a> ·
  <a href="https://github.com/orgs/cryptuon/projects/1">Roadmap board</a> ·
  <a href="https://github.com/cryptuon/solscript/discussions">Discussions</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://github.com/cryptuon/talent">Talent hub</a>
</p>

**Write Solidity. Deploy to Solana.**

SolScript is a Solidity-to-Solana compiler written in Rust. You write contracts in Solidity syntax; SolScript generates an Anchor/Rust program (deriving account structs and PDAs from your `mapping`s), and `cargo build-sbf` turns that into a native Solana program, with no interpreter at runtime. It is for Solidity-fluent developers who want to try Solana without writing Anchor boilerplate by hand, and the generated Rust stays readable if you want to take it over. With Neon EVM winding down in 2026 ([neonevm.org](https://www.neonevm.org/)) and Solang focused on Soroban, there are few maintained routes from Solidity source to native Solana programs.

<p align="center"><img src=".github/assets/terminal.svg" alt="Terminal session: compiling the counter example into an Anchor project with solscript build and printing the generated decrement instruction" width="860"></p>

## Status

Pre-1.0 (`v0.1.x`), reviewed December 2026. It supports a **subset** of Solidity and nothing has been audited. Use it on localnet and devnet, not mainnet.

| | |
|---|---|
| **Works** | Parse → type-check → IR → Anchor/Rust codegen (plus IDL, TypeScript client and test scaffolding) → `cargo build-sbf`. CI checks parsing, type checking and code generation on Linux, macOS and Windows. The `simple`, `counter` and `hello-world` examples and the `simple` and `counter` templates compile through codegen. |
| **In progress** | Many constructs are only partly handled (see [Solidity feature coverage](#solidity-feature-coverage)). Most other examples and templates do not compile yet ([#45](https://github.com/cryptuon/solscript/issues/45)). CI does not build or run the generated programs on a validator ([#5](https://github.com/cryptuon/solscript/issues/5)). Generated projects pin Anchor 0.32, which cannot target SBPFv3; once SIMD-0500 activates, programs built for older bytecode versions can no longer be deployed or upgraded ([#2](https://github.com/cryptuon/solscript/issues/2)). The VS Code extension cannot start the language server yet ([#40](https://github.com/cryptuon/solscript/issues/40)). |
| **Experimental** | The direct LLVM backend (`--llvm`) is a prototype; do not deploy its output ([#4](https://github.com/cryptuon/solscript/issues/4)). |
| **Planned** | A tested feature-coverage matrix and conformance corpus ([#6](https://github.com/cryptuon/solscript/issues/6)), Anchor 1.x / SBPFv3, Token-2022, imports. See [ROADMAP.md](ROADMAP.md). |

> **Token:** none. This project has no token, and none is planned. The token and staking examples are for your own contracts.

## How it works

The `solscript` CLI drives a pipeline of workspace crates. The Anchor path is the default; the LLVM path is experimental and only built with the `llvm` cargo feature.

```mermaid
flowchart LR
    src["Contract.sol"] --> parser["solscript-parser: pest grammar"]
    parser --> ast["solscript-ast: AST"]
    ast --> typeck["solscript-typeck: type checker"]
    typeck --> ir["solscript-codegen: IR (ir.rs)"]
    ir --> rustgen["Anchor/Rust (rust_gen.rs)"]
    ir --> extras["IDL, TS client, tests (idl_gen, ts_gen, test_gen)"]
    rustgen --> bpf["solscript-bpf: cargo build-sbf"]
    bpf --> so["solscript_program.so"]
    typeck -.-> llvm["solscript-bpf codegen.rs: LLVM backend (experimental)"]
    llvm -.-> so
    cli["solscript-cli: solscript binary"] --- parser
    lsp["solscript-lsp: language server"] --> typeck
    vscode["vscode-extension"] -.-> lsp
```

Dashed lines are experimental or not yet working: the LLVM backend ([#4](https://github.com/cryptuon/solscript/issues/4)) and the extension's connection to the language server ([#40](https://github.com/cryptuon/solscript/issues/40)).

```solidity
contract Token {
    mapping(address => uint256) public balanceOf;
    event Transfer(address indexed from, address indexed to, uint256 value);
    error InsufficientBalance();

    function transfer(address to, uint256 amount) public {
        if (balanceOf[msg.sender] < amount) revert InsufficientBalance();
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        emit Transfer(msg.sender, to, amount);
    }
}
```

SolScript turns this into an Anchor program: `balanceOf` becomes a PDA per address, and it generates the account structs and constraints. The equivalent hand-written Anchor is in [Before and after](#before-and-after).

## Features

| Feature | Status | Link |
|---|---|---|
| Solidity → Anchor/Rust code generation | ✅ works (subset) | [Language guide](documentation/docs/guide/overview.md) |
| `mapping` → PDA derivation, nested mappings | ✅ works | [State](documentation/docs/guide/state.md) |
| IDL, TypeScript client and test scaffolding | ✅ works | [`crates/solscript-codegen`](crates/solscript-codegen) |
| `build-bpf` via `cargo build-sbf` | ✅ works, not tested in CI | [#5](https://github.com/cryptuon/solscript/issues/5) |
| Project templates (`solscript new`) | 🚧 `simple`, `counter` build; others fail | [#45](https://github.com/cryptuon/solscript/issues/45) |
| Language server (`solscript-lsp`: completion, hover, go to definition, diagnostics) | 🚧 diagnostics reported at 0:0 | [#41](https://github.com/cryptuon/solscript/issues/41) |
| VS Code extension | 🚧 build from source; server does not start yet | [#40](https://github.com/cryptuon/solscript/issues/40) |
| Formatter (`solscript fmt`) | 🚧 `--check` only | [#12](https://github.com/cryptuon/solscript/issues/12) |
| SBPFv3 / Anchor 1.x output | 📋 planned | [#2](https://github.com/cryptuon/solscript/issues/2) |
| Direct LLVM backend (`--llvm`) | 🚧 experimental, do not deploy | [#4](https://github.com/cryptuon/solscript/issues/4) |
| Claude Code / Codex plugin (skills, `/solscript:doctor`, `/solscript:port`) | ✅ works | [Coding agents](documentation/docs/ide/agent-harnesses.md) |

### Solidity feature coverage

SolScript tracks **Solidity 0.9.0** for the subset it accepts ([#99](https://github.com/cryptuon/solscript/pull/99), [grammar reference](documentation/docs/reference/grammar.md#solidity-compatibility)). "Works" means the parser, type checker and Anchor code generator handle the construct and unit tests assert on the generated Rust. On-chain behaviour is not yet tested in CI ([#5](https://github.com/cryptuon/solscript/issues/5)); the full, tested matrix is tracked in [#6](https://github.com/cryptuon/solscript/issues/6) and [#50](https://github.com/cryptuon/solscript/issues/50).

| Solidity construct | Status | Link |
|---|---|---|
| State variables (primitives, structs, arrays) | ✅ works | |
| Mappings and nested mappings (as PDAs) | ✅ works | |
| Structs and enums | ✅ works | struct construction syntax: [#39](https://github.com/cryptuon/solscript/issues/39) |
| Events and custom errors | ✅ works | messages and error arguments are discarded: [#26](https://github.com/cryptuon/solscript/issues/26) |
| `require` / `revert` | ✅ works | messages discarded: [#26](https://github.com/cryptuon/solscript/issues/26) |
| View / pure functions | ✅ works | |
| `if`/`else`, `while`, `for` | ✅ works | early `return`: [#24](https://github.com/cryptuon/solscript/issues/24) |
| `msg.sender`, `block.timestamp` | ✅ works | |
| Cross-program invocation, SPL Token operations, SOL transfers | ✅ works | |
| Modifiers | 🚧 stacked modifiers and modifier arguments are wrong | [#20](https://github.com/cryptuon/solscript/issues/20) |
| Inheritance | 🚧 base constructors and grandparents ignored | [#25](https://github.com/cryptuon/solscript/issues/25) |
| `x++` / `--x` | 🚧 miscompiled | [#18](https://github.com/cryptuon/solscript/issues/18) |
| `**` operator | ✅ works | checked exponentiation; overflow reverts: [#84](https://github.com/cryptuon/solscript/pull/84) (fixed [#17](https://github.com/cryptuon/solscript/issues/17)). The `--llvm` backend rejects it |
| Integer literal types and units (`1 days`) | 🚧 | [#22](https://github.com/cryptuon/solscript/issues/22), [#21](https://github.com/cryptuon/solscript/issues/21) |
| EVM address literals (`0x` + 40 hex digits) | 🚧 rejected with an "unsupported feature" error; there is no Solana-key literal syntax yet. Pass addresses as parameters | [#86](https://github.com/cryptuon/solscript/pull/86) (fixed [#23](https://github.com/cryptuon/solscript/issues/23)) |
| `msg.value` | 🚧 compiles to `0`; use wrapped SOL or an explicit transfer | [#3](https://github.com/cryptuon/solscript/issues/3) |
| Multiple return values, tuples | 🚧 "unsupported feature" error | [#35](https://github.com/cryptuon/solscript/issues/35) |
| `constant` / `immutable` | 🚧 | [#32](https://github.com/cryptuon/solscript/issues/32) |
| `break`, `continue`, `do ... while` | 🚧 | [#30](https://github.com/cryptuon/solscript/issues/30) |
| `unchecked` blocks | 🚧 | [#33](https://github.com/cryptuon/solscript/issues/33) |
| `virtual` / `override` | 🚧 on functions, parsed as unknown modifiers; `virtual` on modifiers is a type error, as in Solidity 0.9 | [#31](https://github.com/cryptuon/solscript/issues/31), [#99](https://github.com/cryptuon/solscript/pull/99) |
| `pragma solidity` | 🚧 version ranges accepted and checked against Solidity 0.9.0 (warning if a range excludes it); other pragmas such as `pragma abicoder` are still parse errors | [#99](https://github.com/cryptuon/solscript/pull/99), [#27](https://github.com/cryptuon/solscript/issues/27) |
| `keccak256` / `sha256` | 📋 planned | [#36](https://github.com/cryptuon/solscript/issues/36) |
| `abi.encode` / `abi.encodePacked` | 📋 planned | [#37](https://github.com/cryptuon/solscript/issues/37) |
| `receive`, `fallback`, `payable` | 📋 planned | [#34](https://github.com/cryptuon/solscript/issues/34) |
| `type(T).max` / `type(T).min` | 📋 planned | [#38](https://github.com/cryptuon/solscript/issues/38) |
| Imports, multi-file projects | 📋 planned | [#28](https://github.com/cryptuon/solscript/issues/28) |
| `new`, conditional expressions | 📋 planned | "unsupported feature" error today |
| Token-2022 | 📋 planned | [ROADMAP](ROADMAP.md) |

## Quick start

Prerequisites: Rust 1.91+ (MSRV, checked in CI). Building a deployable program also needs the Solana CLI (`cargo build-sbf`). The generated project depends on the Anchor crates, which Cargo downloads during the build; the steps below don't need the Anchor CLI.

Build from source. The crates.io release, [`solscript-cli` 0.1.1](https://crates.io/crates/solscript-cli) (January 2026), predates many fixes on `main`; in particular its `solscript fmt` rewrites files and deletes function bodies ([#12](https://github.com/cryptuon/solscript/issues/12)), so do not run `fmt` without `--check` on 0.1.1. A tagged release process is tracked in [#11](https://github.com/cryptuon/solscript/issues/11).

```bash
git clone https://github.com/cryptuon/solscript && cd solscript
cargo install --path crates/solscript-cli --locked

# Leave the clone first: inside it, Cargo treats the generated crate as part of
# this workspace and build-bpf fails
cd ..

# Create a project from the default (counter) template
solscript new my-counter
cd my-counter

# Generate the Anchor project in ./output
solscript build src/main.sol

# Build a deployable .so with cargo build-sbf (needs the Solana CLI, not the
# Anchor CLI; Cargo downloads the Anchor crates the generated project uses)
solscript build-bpf src/main.sol
```

To deploy it locally you need a keypair and a running validator. Create the keypair first (skip that line if you already have a test one), because a new local validator funds it at startup:

```bash
solana-keygen new --no-bip39-passphrase
solana-test-validator
```

Leave the validator running and, in a second terminal, deploy from `my-counter`:

```bash
# Deploy to a local validator (solana-test-validator) or devnet, never mainnet
solana program deploy target/deploy/solscript_program.so --url localhost
```

`solscript new --list` shows all templates; only `simple` and `counter` compile today ([#45](https://github.com/cryptuon/solscript/issues/45)).

Developer checks (what [CI](.github/workflows/ci.yml) runs; see [AGENTS.md](AGENTS.md)):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all --locked
cargo build --release --locked
```

## Project layout

```text
crates/
  solscript-ast/       AST types and spans
  solscript-parser/    pest grammar (src/solscript.pest) and AST builder
  solscript-typeck/    type checker and scopes
  solscript-codegen/   IR, Anchor/Rust, IDL, TypeScript client and test generation
  solscript-bpf/       runs cargo build-sbf; experimental LLVM backend (llvm feature)
  solscript-cli/       the solscript binary and project templates
  solscript-lsp/       language server (tower-lsp)
examples/              sample contracts
vscode-extension/      VS Code client
playground/            web playground (separate Cargo workspace)
skills/, commands/, .claude-plugin/   Claude Code / Codex plugin
documentation/         MkDocs site published at docs.cryptuon.com/solscript
docs/                  internal design notes and specs
```

## Contributing

SolScript is a compiler with a long, well-scoped backlog: many issues are single Solidity constructs with the files involved and "Done when" criteria spelled out.

- Start with a [good first issue](https://github.com/cryptuon/solscript/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) or an [`agent-ready`](https://github.com/cryptuon/solscript/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready) issue.
- All open work is on the [roadmap board](https://github.com/orgs/cryptuon/projects/1); questions and ideas go in [Discussions](https://github.com/cryptuon/solscript/discussions).
- Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) (commands, layout, conventions). Every codegen change needs a test that asserts on the generated Rust.
- Looking for people to work with, or want to be found? See the [Cryptuon talent hub](https://github.com/cryptuon/talent).
- Internal development documentation is in [docs/](docs/).

Cryptuon Research is community-driven, with no company behind it; any mainnet deployment or token happens only by community consensus (see the [charter](https://github.com/cryptuon/.github/blob/main/CHARTER.md)).

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/solscript/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/solscript)](https://github.com/cryptuon/solscript/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

---

## Reference

### Why SolScript?

Many smart-contract developers, audit patterns and tools are built around Solidity. A team that wants to ship on Solana usually rewrites in Rust/Anchor or runs an EVM on top of Solana. SolScript tries a third option: keep Solidity as the source language and compile it to an ordinary Anchor program, with no interpreter at runtime.

| Challenge | SolScript approach |
|-----------|-------------------|
| Rust learning curve | Write in Solidity syntax you already know |
| Anchor boilerplate | Generated account structs and constraints |
| PDA complexity | `mapping` becomes PDAs |
| Account validation | Derived from your contract's type system |
| Ecosystem lock-in | Output is standard Anchor/Rust; eject any time |

### How SolScript compares

These are the main ways to run Solidity-style logic on Solana, as of December 2026:

| Approach | What it is | Runtime cost on Solana | Language coverage | Eject / audit story |
|----------|------------|------------------------|-------------------|---------------------|
| **SolScript** | Solidity → **native** Anchor/BPF at compile time | Native, no interpreter in the hot path | Growing subset of Solidity (see [coverage](#solidity-feature-coverage)) | Emits standard Anchor/Rust you can read, audit, and maintain by hand |
| [Neon EVM](https://neonevm.org/) | A full EVM deployed *as* a Solana program | Interpreter overhead: you run inside an emulated EVM | Near-complete EVM/Solidity compatibility | Winding down: the Neon team says active development ended on 1 October 2026 and asks users to withdraw by 31 December 2026 |
| [Solang](https://github.com/hyperledger-solang/solang) | Solidity front-end compiling via LLVM | Native BPF | Broad Solidity 0.8 coverage, its own Solana account model | Emits BPF/IDL rather than Anchor source. Listed as archived by LF Decentralized Trust; development continues as a lab, and the v0.4.0 release (September 2026) focuses on Soroban/Stellar |
| Rewrite in Rust/Anchor | Hand-port every contract | Native, hand-tuned | 100% (you write it) | Full control, but full cost: new language, new audits, new bugs |

**When SolScript fits:** you have Solidity source (or a Solidity-fluent team), you want native Solana programs as readable Anchor code, and you can live with a subset of Solidity and a pre-1.0 compiler. If you need production readiness today, a hand-written Anchor program is still the safe choice.

### Before and after

Hand-written Anchor (abridged):

```rust
use anchor_lang::prelude::*;

#[program]
pub mod token {
    pub fn transfer(ctx: Context<Transfer>, amount: u64) -> Result<()> {
        let from = &mut ctx.accounts.from_balance;
        let to = &mut ctx.accounts.to_balance;
        require!(from.amount >= amount, TokenError::InsufficientBalance);
        from.amount -= amount;
        to.amount += amount;
        emit!(TransferEvent { from: ctx.accounts.from.key(), to: ctx.accounts.to.key(), amount });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut)]
    pub from: Signer<'info>,
    #[account(mut, seeds = [b"balance", from.key().as_ref()], bump)]
    pub from_balance: Account<'info, Balance>,
    #[account(mut, seeds = [b"balance", to.key().as_ref()], bump)]
    pub to_balance: Account<'info, Balance>,
    /// CHECK: recipient
    pub to: AccountInfo<'info>,
    pub system_program: Program<'info, System>,
}
// ... plus error definitions, events, account structs
```

SolScript: the `Token` contract in [How it works](#how-it-works).

### What you can build

The snippets below show the kind of contract SolScript is aimed at. Several use constructs that do not compile yet (see [coverage](#solidity-feature-coverage)); see [Examples](#examples) for full sources.

#### Tokens and DeFi

```solidity
contract AMM {
    mapping(address => uint256) public reserves;

    function swap(address tokenIn, address tokenOut, uint256 amountIn) public {
        uint256 amountOut = getAmountOut(amountIn, reserves[tokenIn], reserves[tokenOut]);
        Token(tokenIn).transferFrom(msg.sender, address(this), amountIn);
        Token(tokenOut).transfer(msg.sender, amountOut);
        reserves[tokenIn] += amountIn;
        reserves[tokenOut] -= amountOut;
    }
}
```

#### Escrow and marketplaces

```solidity
contract Escrow {
    enum State { Funded, Released, Refunded, Disputed }

    struct Deal {
        address buyer;
        address seller;
        uint256 amount;
        State state;
    }

    mapping(uint256 => Deal) public deals;

    function release(uint256 dealId) public {
        Deal storage deal = deals[dealId];
        require(msg.sender == deal.buyer);
        require(deal.state == State.Funded);
        deal.state = State.Released;
        transfer(deal.seller, deal.amount);
    }
}
```

#### Access control

```solidity
contract Governed {
    address public owner;
    bool public paused;

    modifier onlyOwner() {
        require(msg.sender == owner);
        _;
    }

    modifier whenNotPaused() {
        require(!paused);
        _;
    }

    function pause() public onlyOwner {
        paused = true;
    }
}
```

### Examples

Only `simple`, `counter` and `hello-world` compile through codegen today; making the rest compile is tracked in [#45](https://github.com/cryptuon/solscript/issues/45).

| Example | Description |
|---------|-------------|
| [counter](examples/counter/) | Simple state management |
| [token](examples/token/) | ERC20-style fungible token |
| [escrow](examples/escrow/) | Multi-party escrow |
| [voting](examples/voting/) | On-chain governance |
| [nft](examples/nft/) | NFT minting and transfers |
| [staking](examples/staking/) | Token staking with rewards |
| [amm](examples/amm/) | Automated market maker |

### Compilation modes

**Anchor mode (default).** Generates Rust/Anchor code, then compiles with `cargo build-sbf`. Full Anchor ecosystem compatibility.

```bash
solscript build-bpf contract.sol
```

<a id="direct-llvm-mode-experimental-do-not-deploy"></a>
**Direct LLVM mode (experimental, do not deploy).** Compiles straight to BPF bytecode through LLVM, without generating Anchor. This mode is a prototype. `msg.sender`, `block.timestamp` and `block.number` currently compile to constants, `++`/`--` do not write back, and the output targets generic `bpfel` rather than Solana SBPF ([#4](https://github.com/cryptuon/solscript/issues/4)). It is only built when you enable the `llvm` cargo feature.

```bash
cargo install --path crates/solscript-cli --features solscript-bpf/llvm
solscript build-bpf --llvm contract.sol
```

Requires LLVM 18:

```bash
# Ubuntu/Debian
sudo apt install llvm-18-dev
export LLVM_SYS_180_PREFIX=/usr/lib/llvm-18

# macOS
brew install llvm@18
export LLVM_SYS_180_PREFIX=$(brew --prefix llvm@18)
```

### CLI reference

```bash
solscript new <name>            # Create new project (--template <t>, --list)
solscript check <file>          # Parse only for now; type checking is #51
solscript build <file>          # Generate the Rust/Anchor project
solscript codegen <file>        # Print generated Rust without writing to disk
solscript build-bpf <file>      # Compile to deployable .so
solscript build-bpf --llvm      # Direct LLVM compilation (experimental)
solscript watch <file>          # Rebuild on change
solscript test <file>           # Run #[test] functions
solscript fmt --check <file>    # Check formatting (rewriting is disabled, see #12)
solscript-lsp                   # Language server (separate binary; `solscript lsp` does not exist yet, see #40)
```

Full reference: [CLI reference](documentation/docs/reference/cli.md).

### IDE support

The `solscript-lsp` language server provides completion, go to definition, hover and diagnostics. The VS Code extension adds syntax highlighting and snippets, but it launches `solscript lsp`, which does not exist yet, so the language server does not start from the extension ([#40](https://github.com/cryptuon/solscript/issues/40)). Diagnostics are reported at line 0 ([#41](https://github.com/cryptuon/solscript/issues/41)), and document formatting is turned off until the formatter can print function bodies ([#12](https://github.com/cryptuon/solscript/issues/12)). The extension is not on a marketplace yet ([#63](https://github.com/cryptuon/solscript/issues/63)).

```bash
cd vscode-extension && npm install && npm run package
code --install-extension solscript-*.vsix
```

### Coding agents (Claude Code, Codex)

The repository is also a Claude Code and Codex plugin. Its skills teach an agent the SolScript syntax, what compiles today and what doesn't, and how to review the generated Anchor code. It never deploys, signs or handles keys:

```bash
claude plugin marketplace add cryptuon/solscript && claude plugin install solscript@solscript
codex plugin marketplace add cryptuon/solscript && codex plugin add solscript@solscript
```

You get the `solscript-write` and `solscript-review` skills, plus `/solscript:doctor` (checks your setup without side effects) and `/solscript:port` (port a Solidity contract). Setup for Cursor, Gemini CLI and VS Code is in [Coding agents](documentation/docs/ide/agent-harnesses.md); [`llms.txt`](llms.txt) is the index for agents.

### Documentation

- [Language Guide](documentation/docs/guide/overview.md)
- [Type Reference](documentation/docs/reference/types.md)
- [Built-in Functions](documentation/docs/reference/builtins.md)
- [CLI Reference](documentation/docs/reference/cli.md)
- [Coding agents](documentation/docs/ide/agent-harnesses.md)
- **Product roadmap:** [ROADMAP.md](ROADMAP.md): vision, milestones, and the cheapest path to a production-grade compiler
- **Internal dev docs:** [docs/](docs/): language spec, implementation roadmap, design decisions

<a id="current-limitations"></a>
### Current limitations

| Limitation | Notes |
|------------|-------|
| No `msg.value` for incoming SOL | Use wrapped SOL or an explicit transfer. Today `msg.value` compiles to `0` instead of failing ([#3](https://github.com/cryptuon/solscript/issues/3)) |
| Generated projects pin Anchor 0.32 | Anchor 0.32 cannot build SBPFv3, which SIMD-0500 will require for new deployments and upgrades. SBPFv3 needs platform-tools v1.56, `cargo-build-sbf` v4.2.0, Anchor 1.x and `solana-define-syscall` v3.0.0, or later versions of each. The migration is not done and no generated project has been verified as SBPFv3 ([#2](https://github.com/cryptuon/solscript/issues/2), [toolchain](documentation/docs/guide/installation.md#sbpfv3-toolchain)) |
| Not every Solidity construct compiles | See [Solidity feature coverage](#solidity-feature-coverage) |
| No Token 2022 | Planned |
| Modifiers are inlined | Keep modifiers small; stacked modifiers and modifier arguments are wrong today ([#20](https://github.com/cryptuon/solscript/issues/20)) |
| `--llvm` mode is a prototype | See [Direct LLVM mode](#direct-llvm-mode-experimental-do-not-deploy) |
| A successful deploy is not a behaviour test | It shows that the program builds and loads, not that its instructions work. CI does not run generated programs yet ([#5](https://github.com/cryptuon/solscript/issues/5)) |

### FAQ

**Is SolScript production-ready?**
No. It is a pre-1.0 compiler at `v0.1.x`, and nothing has been audited. The pipeline (parse → type-check → Anchor codegen → `cargo build-sbf`) runs end to end, but CI only checks the first three steps. Language coverage is a subset of Solidity, and generated projects need an Anchor upgrade before they can target SBPFv3 ([#2](https://github.com/cryptuon/solscript/issues/2)). Use it for prototyping and evaluation on localnet or devnet. Track progress in the [ROADMAP](ROADMAP.md).

**How is this different from Neon EVM?**
Neon EVM runs a full EVM *inside* a Solana program, so your contract executes in an emulated environment. SolScript compiles your Solidity to a native Solana program at build time. The Neon team has announced that active development ended on 1 October 2026 and asks users to withdraw by 31 December 2026 ([neonevm.org](https://www.neonevm.org/)). See the [comparison table](#how-solscript-compares).

**How is this different from Solang?**
Both compile Solidity to native Solana programs. SolScript emits Anchor/Rust source that you can read and take over, and it derives Anchor accounts and PDAs from your contract's types. Solang compiles through LLVM with its own Solana account model and covers much more of Solidity. LF Decentralized Trust now lists Solang as archived; development continues as a lab, and its recent releases focus on Soroban.

**Do I have to rewrite my Solidity contracts?**
You write in Solidity syntax, so no rewrite into a new language, but expect to adapt. Solana's account model is fundamentally different from the EVM's, and some Solidity patterns (notably incoming `msg.value`) map differently or aren't supported yet. Think "port and adjust", not "copy and paste".

**Can I still drop into raw Anchor when I need to?**
Yes. SolScript's default mode emits standard Anchor/Rust source. You can read it, commit it, and maintain it by hand at any point; there is no proprietary runtime you're locked into. That eject path is a deliberate design goal.

**Which chains does SolScript target?**
Solana only. Because the input is Solidity syntax, you can keep one codebase for EVM chains (built with `solc`) and Solana (built with SolScript). Expect Solana-specific changes to that source, though, because the account model is different.

## License

MIT License, see [LICENSE](LICENSE).

---

## Part of Cryptuon Research

`solscript` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)**: blockchain theory, shipped as protocols.

**Related projects:** [StxScript](https://stxscript.cryptuon.com/) · [Zig-EVM](https://zig-evm.cryptuon.com/) · [Tesseract](https://tesseract.cryptuon.com/)

Docs: [docs.cryptuon.com/solscript](https://docs.cryptuon.com/solscript/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com) · MIT licensed
