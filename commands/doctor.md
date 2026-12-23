---
description: Check that the solscript compiler and the Solana build tools are installed, without writing any files
allowed-tools: Bash(solscript --version), Bash(solscript doctor), Bash(command -v solscript), Bash(solscript codegen:*)
---

Check the SolScript setup and report each step as ok or failed, with the fix for anything that failed. Do not create, build or deploy anything.

1. Run `solscript --version`. If it fails, the fix is `cargo install --git https://github.com/cryptuon/solscript solscript-cli` (Rust 1.91+; `cargo install solscript-cli` installs the last crates.io release, which can lag behind the repository), then a new shell. Stop here if it is missing.
2. Run `solscript doctor`. It only asks `cargo build-sbf`, `solana` and `anchor` for their versions. Report which are missing and that they are needed only to build a `.so` (`solscript build-bpf`, `anchor build`), not for `solscript codegen` or `solscript build`.
3. Run `solscript codegen /dev/stdin` with this contract as a quoted heredoc (`<<'EOF'`). `codegen` prints the generated Rust and writes nothing; on Windows, where there is no `/dev/stdin`, skip steps 3 and 4 and say so. It must succeed; report the `pub mod` name it prints.

   ```solidity
   contract Doctor {
       uint256 public count;
       function increment() public {
           count += 1;
       }
   }
   ```

4. Run `solscript codegen /dev/stdin` the same way with this contract. It must fail with "expected block" (an `if` body needs braces, issue #57). Quote the line and column it reports.

   ```solidity
   contract Doctor {
       uint256 public count;
       function check(uint256 x) public {
           if (x == 0) revert();
       }
   }
   ```

Finish with one line: whether contracts can be generated, and whether `.so` builds are possible on this machine.
