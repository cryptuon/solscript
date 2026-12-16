# SolScript

[![CI](https://github.com/cryptuon/solscript/actions/workflows/ci.yml/badge.svg)](https://github.com/cryptuon/solscript/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/solscript-cli.svg)](https://crates.io/crates/solscript-cli)
[![Documentation](https://docs.rs/solscript-cli/badge.svg)](https://docs.rs/solscript-cli)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust Version](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](https://www.rust-lang.org)

**[🌐 Site](https://solscript.cryptuon.com/) · [📚 Docs](https://docs.cryptuon.com/solscript/) · [📦 crates.io](https://crates.io/crates/solscript-cli) · [🔬 Cryptuon Research](https://github.com/cryptuon)**

**Write Solidity. Deploy to Solana.**

SolScript is a Solidity-to-Solana compiler: you write contracts in Solidity syntax, SolScript generates an Anchor/Rust program (deriving account structs and PDAs from your `mapping`s), and `cargo build-sbf` turns that into a native Solana program. You do not have to write the Anchor boilerplate by hand, and the generated Rust stays readable if you want to take it over.

> **Status (December 2026):** pre-1.0 (`v0.1.x`). It supports a subset of Solidity, and nothing has been audited. CI checks parsing, type checking and code generation, but it does not yet build or run the generated programs on a validator ([#5](https://github.com/cryptuon/solscript/issues/5)). Generated projects still pin Anchor 0.32, which cannot target SBPFv3. Once SIMD-0500 activates, programs built for older bytecode versions can no longer be deployed or upgraded ([#2](https://github.com/cryptuon/solscript/issues/2)). Use it on localnet and devnet, not mainnet.
>
> **Token:** none. This project has no token, and none is planned. The token and staking examples are for your own contracts.

### Why this exists

Many smart-contract developers, audit patterns and tools are built around Solidity. A team that wants to ship on Solana usually rewrites in Rust/Anchor or runs an EVM on top of Solana. SolScript tries a third option: keep Solidity as the source language and compile it to an ordinary Anchor program, with no interpreter at runtime.

See the [**ROADMAP**](ROADMAP.md) for what is planned and what a production-grade compiler would need.

```solidity
contract Token {
    mapping(address => uint256) public balanceOf;

    function transfer(address to, uint256 amount) public {
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount;
        emit Transfer(msg.sender, to, amount);
    }
}
```

SolScript turns this into an Anchor program: `balanceOf` becomes a PDA per address, and it generates the account structs and constraints.

## Why SolScript?

| Challenge | SolScript Solution |
|-----------|-------------------|
| Rust learning curve | Write in Solidity syntax you already know |
| Anchor boilerplate | Auto-generated account structs and constraints |
| PDA complexity | `mapping` automatically becomes PDAs |
| Account validation | Derived from your contract's type system |
| Ecosystem lock-in | Output is standard Anchor/Rust - eject anytime |

### How SolScript compares

These are the main ways to run Solidity-style logic on Solana, as of December 2026:

| Approach | What it is | Runtime cost on Solana | Language coverage | Eject / audit story |
|----------|------------|------------------------|-------------------|---------------------|
| **SolScript** | Solidity → **native** Anchor/BPF at compile time | Native — no interpreter in the hot path | Growing subset of Solidity (see [Limitations](#current-limitations)) | Emits standard Anchor/Rust you can read, audit, and maintain by hand |
| [Neon EVM](https://neonevm.org/) | A full EVM deployed *as* a Solana program | Interpreter overhead — you run inside an emulated EVM | Near-complete EVM/Solidity compatibility | Winding down: the Neon team says active development ended on 1 October 2026 and asks users to withdraw by 31 December 2026 |
| [Solang](https://github.com/hyperledger-solang/solang) | Solidity front-end compiling via LLVM | Native BPF | Broad Solidity 0.8 coverage, its own Solana account model | Emits BPF/IDL rather than Anchor source. Listed as archived by LF Decentralized Trust; development continues as a lab, and the v0.4.0 release (September 2026) focuses on Soroban/Stellar |
| Rewrite in Rust/Anchor | Hand-port every contract | Native — hand-tuned | 100% (you write it) | Full control, but full cost — new language, new audits, new bugs |

**When SolScript fits:** you have Solidity source (or a Solidity-fluent team), you want native Solana programs as readable Anchor code, and you can live with a subset of Solidity and a pre-1.0 compiler. If you need production readiness today, a hand-written Anchor program is still the safe choice.

### Before: hand-written Anchor (abridged)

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

### After: SolScript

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

## Quick Start

```bash
# Install (needs Rust 1.85+; building programs also needs the Solana CLI and Anchor)
cargo install solscript-cli

# Create a project from a template
solscript new my-token --template token
cd my-token

# Generate the Anchor project and build it with cargo build-sbf
solscript build-bpf src/main.sol

# Deploy to a local validator (solana-test-validator) or devnet
solana program deploy target/deploy/solscript_program.so --url localhost
```

## What You Can Build

The snippets below show the kind of contract SolScript is aimed at. See [Examples](#examples) for full sources and [Current Limitations](#current-limitations) for what does not compile yet.

### Tokens & DeFi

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

### Escrow & Marketplaces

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

### Access Control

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

## Features

"Supported" means the parser, type checker and Anchor code generator handle the construct, and unit tests cover the generated code. On-chain behaviour is not yet tested in CI ([#5](https://github.com/cryptuon/solscript/issues/5)), and a full coverage matrix is tracked in [#6](https://github.com/cryptuon/solscript/issues/6).

| Feature | Status |
|---------|--------|
| State variables (primitives, structs, arrays) | Supported |
| Mappings to PDA transformation | Supported |
| Nested mappings | Supported |
| Events and custom errors | Supported |
| Access control modifiers | Supported |
| View/pure functions | Supported |
| Cross-program invocation (CPI) | Supported |
| SPL Token operations | Supported |
| Direct SOL transfers | Supported |
| `msg.sender`, `block.timestamp` | Supported |
| Structs and enums | Supported |

## Compilation Modes

### Anchor Mode (Default)

Generates Rust/Anchor code, then compiles with `cargo build-sbf`. Full Anchor ecosystem compatibility.

```bash
solscript build-bpf contract.sol
```

### Direct LLVM Mode (experimental, do not deploy)

Compiles straight to BPF bytecode through LLVM, without generating Anchor. This mode is a prototype. `msg.sender`, `block.timestamp` and `block.number` currently compile to constants, `++`/`--` do not write back, and the output targets generic `bpfel` rather than Solana SBPF ([#4](https://github.com/cryptuon/solscript/issues/4)). It is only built when you enable the `llvm` cargo feature.

```bash
cargo install solscript-cli --features solscript-bpf/llvm   # or build from source with --features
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

## CLI Reference

```bash
solscript new <name>            # Create new project
solscript build <file>          # Generate Rust/Anchor code
solscript build-bpf <file>      # Compile to deployable .so
solscript build-bpf --llvm      # Direct LLVM compilation
solscript check <file>          # Type check (fast feedback)
solscript test                  # Run tests
solscript fmt --check <file>    # Check formatting (rewriting is disabled, see #12)
solscript lsp                   # Start language server
```

## IDE Support

**VS Code Extension** with full language server support:
- Syntax highlighting
- Go to definition
- Autocomplete
- Inline error diagnostics
- Hover documentation
- Document formatting is turned off until the formatter can print function bodies ([#12](https://github.com/cryptuon/solscript/issues/12))

```bash
cd vscode-extension && npm install && npm run package
code --install-extension solscript-*.vsix
```

## Coding Agents (Claude Code, Codex)

The repository is also a Claude Code and Codex plugin. Its skills teach an agent the SolScript syntax, what compiles today and what doesn't, and how to review the generated Anchor code. It never deploys, signs or handles keys:

```bash
claude plugin marketplace add cryptuon/solscript && claude plugin install solscript@solscript
codex plugin marketplace add cryptuon/solscript && codex plugin add solscript@solscript
```

You get the `solscript-write` and `solscript-review` skills, plus `/solscript:doctor` (checks your setup without side effects) and `/solscript:port` (port a Solidity contract). Setup for Cursor, Gemini CLI and VS Code is in [Coding agents](documentation/docs/ide/agent-harnesses.md); [`llms.txt`](llms.txt) is the index for agents.

## Examples

| Example | Description |
|---------|-------------|
| [counter](examples/counter/) | Simple state management |
| [token](examples/token/) | ERC20-style fungible token |
| [escrow](examples/escrow/) | Multi-party trustless escrow |
| [voting](examples/voting/) | On-chain governance |
| [nft](examples/nft/) | NFT minting and transfers |
| [staking](examples/staking/) | Token staking with rewards |
| [amm](examples/amm/) | Automated market maker |

## How It Works

```
┌─────────────────┐
│  Solidity-like  │
│   Source Code   │
└────────┬────────┘
         │ parse
┌────────▼────────┐
│       AST       │
└────────┬────────┘
         │ type check
┌────────▼────────┐
│   Typed AST     │
└────────┬────────┘
         │
    ┌────┴────┐
    │         │
┌───▼───┐ ┌───▼───┐
│Anchor │ │ LLVM  │
│Codegen│ │Codegen│
└───┬───┘ └───┬───┘
    │         │
┌───▼───┐ ┌───▼───┐
│ Rust  │ │  BPF  │
│Source │ │Bytecode│
└───┬───┘ └───────┘
    │
┌───▼────────┐
│cargo build-│
│    sbf     │
└───┬────────┘
    │
┌───▼───┐
│  .so  │
│Program│
└───────┘
```

## Documentation

- [Language Guide](documentation/docs/guide/overview.md)
- [Type Reference](documentation/docs/reference/types.md)
- [Built-in Functions](documentation/docs/reference/builtins.md)
- [CLI Reference](documentation/docs/reference/cli.md)
- [Coding agents](documentation/docs/ide/agent-harnesses.md): Claude Code / Codex plugin (`claude plugin marketplace add cryptuon/solscript`, then `claude plugin install solscript@solscript`) and an `AGENTS.md` snippet for other harnesses

**Product roadmap:** [ROADMAP.md](ROADMAP.md) - vision, milestones, and the cheapest path to a production-grade compiler

**Internal dev docs:** [docs/](docs/) - Language spec, implementation roadmap, design decisions

## Current Limitations

| Limitation | Notes |
|------------|-------|
| No `msg.value` for incoming SOL | Use wrapped SOL or an explicit transfer. Today `msg.value` compiles to `0` instead of failing ([#3](https://github.com/cryptuon/solscript/issues/3)) |
| Generated projects pin Anchor 0.32 | Anchor 0.32 cannot build SBPFv3, which SIMD-0500 will require for new deployments and upgrades ([#2](https://github.com/cryptuon/solscript/issues/2)) |
| Not every Solidity construct compiles | Tuples, `new`, and conditional expressions return "unsupported feature" errors |
| No Token 2022 | Planned |
| Modifiers are inlined | Keep modifiers small |
| `--llvm` mode is a prototype | See [Direct LLVM Mode](#direct-llvm-mode-experimental-do-not-deploy) |

## FAQ

### Is SolScript production-ready?

No. It is a pre-1.0 compiler at `v0.1.x`, and nothing has been audited. The pipeline (parse → typecheck → Anchor codegen → `cargo build-sbf`) runs end to end, but CI only checks the first three steps. Language coverage is a subset of Solidity, and generated projects need an Anchor upgrade before they can target SBPFv3 ([#2](https://github.com/cryptuon/solscript/issues/2)). Use it for prototyping and evaluation on localnet or devnet. Track progress in the [ROADMAP](ROADMAP.md).

### How is this different from Neon EVM?

Neon EVM runs a full EVM *inside* a Solana program, so your contract executes in an emulated environment. SolScript compiles your Solidity to a native Solana program at build time. Note that the Neon team has announced that active development ended on 1 October 2026 and asks users to withdraw by 31 December 2026 ([neonevm.org](https://www.neonevm.org/)). See the [comparison table](#how-solscript-compares).

### How is this different from Solang?

Both compile Solidity to native Solana programs. SolScript emits Anchor/Rust source that you can read and take over, and it derives Anchor accounts and PDAs from your contract's types. Solang compiles through LLVM with its own Solana account model and covers much more of Solidity. LF Decentralized Trust now lists Solang as archived; development continues as a lab, and its recent releases focus on Soroban.

### Do I have to rewrite my Solidity contracts?

You write in Solidity syntax, so no rewrite into a new language — but you should expect to adapt. Solana's account model is fundamentally different from the EVM's, and some Solidity patterns (notably incoming `msg.value`, see [Limitations](#current-limitations)) map differently or aren't supported yet. Think "port and adjust," not "copy and paste."

### Can I still drop into raw Anchor when I need to?

Yes. SolScript's default mode emits standard Anchor/Rust source. You can read it, commit it, and maintain it by hand at any point — there is no proprietary runtime you're locked into. That eject path is a deliberate design goal.

### Which chains does SolScript target?

Solana only. Because the input is Solidity syntax, you can keep one codebase for EVM chains (built with `solc`) and Solana (built with SolScript). Expect Solana-specific changes to that source, though, because the account model is different.

## Contributing

Contributions are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md), then pick an issue labelled [`good first issue`](https://github.com/cryptuon/solscript/labels/good%20first%20issue) or [`help wanted`](https://github.com/cryptuon/solscript/labels/help%20wanted). All open work is on the [roadmap board](https://github.com/orgs/cryptuon/projects/1). Questions go in [Discussions](https://github.com/cryptuon/solscript/discussions).

See [docs/](docs/) for internal development documentation.

## Contributors

Thanks to everyone who has contributed. Pick an issue labelled [`good first issue`](https://github.com/cryptuon/solscript/issues?q=is%3Aopen+label%3A%22good+first+issue%22)
or browse the [roadmap board](https://github.com/orgs/cryptuon/projects/1) to join them.

[![Contributors](https://contrib.rocks/image?repo=cryptuon/solscript)](https://github.com/cryptuon/solscript/graphs/contributors)

See the [org-wide contributors wall](https://github.com/cryptuon/.github/blob/main/CONTRIBUTORS.md).

## License

MIT License - see [LICENSE](LICENSE)

---

**SolScript**: Solidity syntax, native Solana programs.

---

## Part of Cryptuon Research

`solscript` is one of [20 open-source blockchain-infrastructure projects](https://www.cryptuon.com/projects) from **[Cryptuon Research](https://www.cryptuon.com)** — blockchain theory, shipped as protocols.

**Related projects:** [StxScript](https://stxscript.cryptuon.com/) · [Zig-EVM](https://zig-evm.cryptuon.com/) · [Tesseract](https://tesseract.cryptuon.com/)

Docs: [docs.cryptuon.com/solscript](https://docs.cryptuon.com/solscript/) · Contact: [contact@cryptuon.com](mailto:contact@cryptuon.com)
