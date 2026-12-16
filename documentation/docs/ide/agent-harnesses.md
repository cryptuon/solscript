# Coding agents (Claude Code, Codex, Cursor, Gemini)

Install the `solscript` CLI, give your coding agent the SolScript skills, then ask it to write or
port a contract. The agent writes Solidity that SolScript actually compiles, checks it with
`solscript codegen`, runs `cargo check` on the generated Anchor program, and reviews the result
for the compiler's known gaps. You do not have to explain those gaps to it: the skills list them,
each with its issue.

!!! warning "Localnet and devnet only"
    SolScript is pre-1.0 and unaudited, and generated projects pin Anchor 0.32, which cannot
    target SBPFv3 ([#2](https://github.com/cryptuon/solscript/issues/2)). The skills tell the agent
    never to deploy to mainnet, never to run `solscript deploy` or `anchor deploy` without your
    explicit confirmation, never to pass `--yes`, and never to read, write or ask for private keys or
    seed phrases. If you deploy, you pass the path to your own keypair file yourself.

## What you get

| Harness | What you get | Setup |
|---|---|---|
| Claude Code | Two skills, `/solscript:port` and `/solscript:doctor` | [Plugin](#claude-code) |
| OpenAI Codex CLI | The same skills | [Plugin](#codex) |
| Cursor, Gemini CLI, VS Code agent mode, others | Rules for your project's `AGENTS.md` | [Snippet](#a-snippet-for-your-projects-agentsmd) |

There is no SolScript MCP server yet, so the plugin has no `.mcp.json`; agents use the CLI
through their shell tool. A read-only MCP server is proposed in
[#56](https://github.com/cryptuon/solscript/issues/56).

## Install solscript

The plugin runs the `solscript` on your `PATH`; it does not download anything.

```bash
cargo install --git https://github.com/cryptuon/solscript solscript-cli
solscript --version
```

This needs Rust 1.85 or later. `cargo install solscript-cli` installs the last crates.io release
instead, which can lag behind the repository and the skills. Building a `.so` (`solscript
build-bpf`, `anchor build`) also needs the Solana CLI and Anchor; `solscript doctor` tells you
which are missing. Writing and checking contracts does not.

## Claude Code

From your shell:

```bash
claude plugin marketplace add cryptuon/solscript
claude plugin install solscript@solscript
```

or inside a session:

```text
/plugin marketplace add cryptuon/solscript
/plugin install solscript@solscript
```

The marketplace is the solscript repository itself (`.claude-plugin/marketplace.json`). Start a new
session in your project and run `/solscript:doctor` to check the setup. It writes no files.

| Component | Name | Use |
|---|---|---|
| Skill | `solscript-write` | Write, port and debug contracts: the build loop, what compiles, and what compiles but is wrong |
| Skill | `solscript-review` | Review a contract and its generated Anchor program: miscompiles, access control, PDAs, deployment risk |
| Command | `/solscript:port <file.sol>` | Port a Solidity contract and check the generated program |
| Command | `/solscript:doctor` | Check `solscript`, `cargo build-sbf`, `solana` and `anchor`, and run two contracts through `codegen` |

Claude loads the skills when a request matches them, so "port contracts/Vault.sol to Solana with
SolScript" is enough. To try a local checkout without installing it:
`claude --plugin-dir /path/to/solscript`.

## Codex

Codex reads the same marketplace file:

```bash
codex plugin marketplace add cryptuon/solscript
codex plugin add solscript@solscript
```

This installs the `solscript-write` and `solscript-review` skills (listed as
`solscript:solscript-write` and so on). Pick one from `/skills` or by typing `$`, or describe the
task and let Codex choose. To add the skills without the plugin, copy them into your user skills
folder:

```bash
git clone --depth 1 https://github.com/cryptuon/solscript /tmp/solscript-src
mkdir -p ~/.agents/skills && cp -R /tmp/solscript-src/skills/solscript-* ~/.agents/skills/
```

The `AGENTS.md` at the root of the solscript repository is for agents changing the compiler
itself, not for using it.

## A snippet for your project's AGENTS.md

For Cursor (project rules or `AGENTS.md`), Gemini CLI (`GEMINI.md`), VS Code agent mode and other
harnesses without the skills, this is the short form of `solscript-write`:

```markdown
## Solidity contracts compiled with SolScript

- Check every change with `solscript codegen <file.sol>` (no files written; exit 1 on error).
  `solscript check` only parses. After `solscript build <file.sol> -o out`, run `cargo check` in
  `out/programs/solscript_program`.
- Braces on every `if`/`else`/`while`/`for` body. No `pragma`, `import`, tuples, multiple returns,
  ternaries, literal units (`1 days`), `keccak256`, `abi.*`. Use `uint256` for integers that meet
  literals (`uint64` + literal generates Rust that does not compile, #22).
- Never use `x++`/`x--` (negation), `**` (multiplication) or `msg.value` (always 0). Overflow wraps:
  add explicit checks.
- Localnet or devnet only. Do not run `solscript deploy` or `anchor deploy` without asking, never
  pass `--yes`, and never handle private keys or seed phrases.
```

## Troubleshooting

| Symptom | Fix |
|---|---|
| `solscript: command not found` in the agent | Install it (above). GUI apps may not see your shell's `PATH`: start the agent from a shell, or put `~/.cargo/bin` on the app's `PATH`. |
| `expected block` | Add braces to the `if`/`else`/`while`/`for` body ([#57](https://github.com/cryptuon/solscript/issues/57)). Most templates other than `simple` hit this today. |
| `UnsupportedFeature("Multiple return values")` | Return one value or a struct ([#35](https://github.com/cryptuon/solscript/issues/35)). |
| `cargo check` on the generated program: `mismatched types`, "expected `u64`, found `u128`" | Integer literals are emitted as `u128` ([#22](https://github.com/cryptuon/solscript/issues/22)); use `uint256` for that variable. |
| `solscript doctor` reports missing tools | Only needed for `.so` builds; install the Solana CLI and Anchor as it prints. |

## What is next

Structured diagnostics from `solscript check` ([#51](https://github.com/cryptuon/solscript/issues/51)),
a read-only MCP server ([#56](https://github.com/cryptuon/solscript/issues/56)), and a tested
coverage matrix ([#6](https://github.com/cryptuon/solscript/issues/6),
[#50](https://github.com/cryptuon/solscript/issues/50)) are the changes that most improve what an
agent can do with SolScript.
