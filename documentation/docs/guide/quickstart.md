# Quick Start

Get up and running with SolScript in minutes.

## Create a New Project

```bash
solscript new my-project
cd my-project
```

This creates a new project using the default template (counter):

```
my-project/
├── src/
│   └── main.sol        # Your contract
├── solscript.toml      # Project configuration
├── .gitignore
└── README.md
```

### Using Templates

SolScript includes templates for common patterns:

```bash
# List available templates
solscript new --list

# Create with a specific template
solscript new my-token --template token
solscript new my-nft --template nft
```

**Available templates:**

| Template | Difficulty | Description |
|----------|------------|-------------|
| `simple` | Beginner | Minimal contract for learning |
| `counter` | Beginner | Counter with ownership (default) |
| `token` | Intermediate | ERC20-style fungible token |
| `voting` | Intermediate | Decentralized voting system |
| `escrow` | Advanced | Trustless escrow with disputes |
| `nft` | Advanced | ERC721-style NFT collection |

## Project Structure

### solscript.toml

```toml
[project]
name = "my-project"
version = "0.1.0"

[contract]
main = "src/main.sol"
name = "MyProject"

[build]
output = "output"

[solana]
cluster = "devnet"

[dependencies]
# Add packages here
```

### src/main.sol

The generated `counter` template (`solscript new` default) is real Solidity:

```solidity
contract Counter {
    uint256 public count;
    address public owner;

    event Incremented(address indexed by, uint256 newValue);
    event Decremented(address indexed by, uint256 newValue);
    event Reset(address indexed by);

    error Underflow();
    error Unauthorized();

    modifier onlyOwner() {
        if (msg.sender != owner) revert Unauthorized();
        _;
    }

    constructor() {
        owner = msg.sender;
        count = 0;
    }

    function increment() public {
        count += 1;
        emit Incremented(msg.sender, count);
    }

    function decrement() public {
        if (count == 0) revert Underflow();
        count -= 1;
        emit Decremented(msg.sender, count);
    }

    function reset() public onlyOwner {
        count = 0;
        emit Reset(msg.sender);
    }

    function getCount() public view returns (uint256) {
        return count;
    }
}
```

Other available templates: `simple`, `token`, `voting`, `escrow`, `nft`.

## Build Your Contract

### Type Check Only

```bash
solscript check src/main.sol
```

### Generate Anchor Code

```bash
solscript build src/main.sol
```

This creates an Anchor project in `output/`:

```
output/
├── Anchor.toml
├── Cargo.toml
├── programs/
│   └── solscript_program/
│       └── src/
│           ├── lib.rs
│           ├── state.rs
│           ├── instructions.rs
│           ├── error.rs
│           └── events.rs
└── tests/
```

### Compile to BPF

**Via Anchor (default):**
```bash
solscript build-bpf src/main.sol
```

**Via direct LLVM (experimental prototype, do not deploy; requires LLVM 18 and the `llvm` feature):**
```bash
solscript build-bpf --llvm src/main.sol
```

The Anchor path produces a Solana program (`.so` file) that you can deploy to a local validator or devnet. The LLVM path is a prototype: several builtins such as `msg.sender` compile to constants ([#4](https://github.com/cryptuon/solscript/issues/4)).

## Development Workflow

### Watch Mode

Automatically rebuild on file changes:

```bash
solscript watch src/main.sol
```

### Format Code

```bash
solscript fmt --check src/main.sol
```

Only `--check` works for now. The formatter cannot print function bodies yet, so rewriting files is disabled ([#12](https://github.com/cryptuon/solscript/issues/12)).

### Run Tests

Add test functions to your contract:

```solscript
contract MyProject {
    // ... contract code ...

    #[test]
    fn test_increment() {
        increment();
        assert_eq(self.counter, 1, "Counter should be 1");
    }
}
```

Run tests:

```bash
solscript test src/main.sol
```

## Deploy to Solana

### Local Development

Start a local validator:

```bash
solana-test-validator
```

Deploy:

```bash
solscript deploy src/main.sol --cluster localnet
```

### Devnet

```bash
# Ensure you have devnet SOL
solana airdrop 2 --url devnet

# Deploy
solscript deploy src/main.sol --cluster devnet
```

## Common Commands

| Command | Description |
|---------|-------------|
| `solscript new <name>` | Create new project from template |
| `solscript new --list` | List available templates |
| `solscript check <file>` | Type check only |
| `solscript build <file>` | Generate Anchor code |
| `solscript build-bpf <file>` | Compile to BPF (via Anchor) |
| `solscript build-bpf --llvm <file>` | Compile to BPF via direct LLVM (experimental prototype) |
| `solscript test <file>` | Run tests |
| `solscript deploy <file>` | Deploy to cluster |
| `solscript watch <file>` | Watch and rebuild |
| `solscript fmt --check <file>` | Check formatting (rewriting disabled, #12) |
| `solscript doctor` | Check environment |
| `solscript lsp` | Start Language Server |

## Next Steps

- [Your First Contract](first-contract.md) - Learn contract basics
- [Language Guide](overview.md) - Deep dive into SolScript
- [Examples](../examples/counter.md) - Browse example contracts
