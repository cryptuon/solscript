# Installation

This guide covers installing SolScript and its dependencies.

## Prerequisites

Before installing SolScript, ensure you have:

- **Rust** (1.91 or later) - [Install Rust](https://rustup.rs/)
- **Solana CLI** - [Install Solana](https://docs.solana.com/cli/install-solana-cli-tools)
- **Anchor** (optional, for Anchor mode) - [Install Anchor](https://www.anchor-lang.com/docs/installation)
- **LLVM 18** (optional, for direct LLVM mode) - See below

## Install SolScript

### From Cargo (Recommended)

```bash
cargo install --git https://github.com/cryptuon/solscript solscript-cli
```

Or from crates.io:

```bash
cargo install solscript-cli
```

### From Source

```bash
git clone https://github.com/cryptuon/solscript
cd solscript
cargo install --path crates/solscript-cli
```

### With LLVM Support (Direct BPF Compilation)

```bash
# Install LLVM 18 first (see below), then:
cargo install --path crates/solscript-cli --features llvm
```

### Verify Installation

```bash
solscript --version
```

You should see output like:

```
solscript 0.1.0
```

## Check Your Environment

Run the doctor command to verify all tools are installed:

```bash
solscript doctor
```

Expected output:

```
SolScript Build Environment

✓ cargo build-sbf: solana-cargo-build-sbf 1.18.0
✓ solana: solana-cli 1.18.0
✓ anchor: anchor-cli 0.29.0

✓ Ready to build SolScript programs
```

## Installing Dependencies

### Solana CLI

```bash
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"
```

Add to your PATH:

```bash
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

### Anchor Framework

```bash
# Install AVM (Anchor Version Manager)
cargo install --git https://github.com/coral-xyz/anchor avm --locked

# Install latest Anchor
avm install latest
avm use latest
```

### SBPFv3 toolchain

SBPFv3 is the newer bytecode version for Solana programs. Once SIMD-0500 is active, the network will reject new deployments and upgrades of programs built for older versions.

!!! warning "SolScript does not produce SBPFv3 programs yet"

    Generated projects pin Anchor 0.32, which cannot build SBPFv3. `solscript build` does not pass `--arch v3` either. The migration is tracked in [#2](https://github.com/cryptuon/solscript/issues/2). The versions below are the requirements for that work.

| Tool or crate | Minimum version | Why |
|---|---|---|
| platform-tools | v1.56 | Compiler and linker for SBPFv3 |
| `cargo-build-sbf` | v4.2.0 | Reports unresolved symbols at build time |
| Anchor | 1.x | Anchor 0.32 cannot build SBPFv3 |
| `solana-define-syscall` | v3.0.0 | First version with static syscalls that work with SBPFv3. An older version can break the program |

Check the installed tools:

```bash
cargo build-sbf --version
anchor --version
```

In a generated project, check the version of the syscall crate:

```bash
cargo tree -i solana-define-syscall
```

`solscript doctor` prints the versions it finds, but does not compare them with these minimums.

The build command for SBPFv3 is:

```bash
cargo build-sbf --arch v3
```

To confirm the result, read the flags of the `.so` file. They should show `0x3`:

```bash
readelf -h target/deploy/<program>.so | grep Flags:
```

See Anza's [SBPFv3 migration guide](https://www.anza.xyz/blog/migrating-solana-programs-to-sbpfv3) for the background and other changes to check.

### LLVM 18 (For Direct BPF Compilation)

Direct LLVM compilation bypasses Anchor/Rust for faster builds. Requires LLVM 18.

**Ubuntu/Debian:**
```bash
wget https://apt.llvm.org/llvm.sh
chmod +x llvm.sh
sudo ./llvm.sh 18
sudo apt install llvm-18-dev libpolly-18-dev
export LLVM_SYS_180_PREFIX=/usr/lib/llvm-18
```

**macOS:**
```bash
brew install llvm@18
export LLVM_SYS_180_PREFIX=$(brew --prefix llvm@18)
```

**Build with LLVM feature:**
```bash
cargo build -p solscript-bpf --features llvm
```

**Verify LLVM:**
```bash
llvm-config-18 --version  # Should show 18.x
```

## IDE Setup

### VS Code

Install the SolScript extension from the VS Code marketplace, or manually:

1. Download the `.vsix` file from the releases page
2. In VS Code: Extensions → ... → Install from VSIX

The extension provides:

- Syntax highlighting
- Error diagnostics
- Go to definition
- Hover information
- Auto-completion

### Other Editors

SolScript provides a Language Server Protocol (LSP) implementation that works with any LSP-compatible editor:

```bash
# Start the language server
solscript-lsp
```

Configure your editor to use `solscript-lsp` as the language server for `.sol` files.

## Troubleshooting

### "cargo build-sbf not found"

Ensure Solana CLI is installed and in your PATH:

```bash
which solana
solana --version
```

If not found, reinstall Solana CLI and add it to your PATH.

### "anchor not found"

Install Anchor using AVM:

```bash
cargo install --git https://github.com/coral-xyz/anchor avm --locked
avm install latest
avm use latest
```

### Build Errors

If you encounter build errors, try:

1. Update Rust: `rustup update`
2. Update Solana: `solana-install update`
3. Clear cargo cache: `cargo clean`

## Next Steps

- [Quick Start](quickstart.md) - Create your first project
- [Your First Contract](first-contract.md) - Write your first smart contract
