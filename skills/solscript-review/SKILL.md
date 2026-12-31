---
name: solscript-review
description: Review a SolScript contract and the Anchor program it generates for silent miscompiles, Solana account-model mistakes and deployment risk. Use when asked whether a SolScript contract or its generated Anchor code is correct or safe, before building or deploying one, or before presenting your own SolScript port as done.
---

# Review a SolScript contract and its generated program

SolScript is a pre-1.0, unaudited compiler. A contract that compiles is not yet a contract that does what its Solidity source says. Review the source and the generated Rust together, and say which checks you could not do.

Do not deploy anything as part of a review. If the user asks for a deploy afterwards, it goes to localnet or devnet only, after their explicit confirmation, with a keypair path they supply; never handle private keys or seed phrases yourself.

## 1. Does it build all the way?

- Check any `pragma solidity` warning against the tracked version (0.9.0). Modifiers cannot be `virtual`.

- `solscript codegen <file.sol>` (exit 0)? `solscript check` alone proves only that it parses (issue #51).
- `solscript build <file.sol> -o <dir>`, then `cargo check` in `<dir>/programs/solscript_program`. "mismatched types" around a `u128` literal is issue #22.
- For nested loops, check that `break` exits the innermost loop and `continue` still runs the `for` update or the `do ... while` condition.
- For `++` and `--` statements and loop updates, check that Anchor assigns the result back to the target. Codegen rejects uses that need the expression value.
- Has anything run on a validator? CI does not build or run generated programs (issue #5). If nobody ran `anchor build` and a localnet test, say the program is untested.

## 2. Silent miscompiles (search the source for each)

| Source | What is generated | Issue |
|---|---|---|
| `msg.value` | `0` | #3 |
| arithmetic other than `**` that can overflow | wraps; overflow checks are off | #19 |
| `return` inside `if`/`while` | `Ok(x)` without `return`; execution continues | #24 |
| two or more modifiers, or modifier arguments | body runs once per modifier; arguments unbound | #20 |
| `uint256`/`int256` | `u128`/`i128`; larger values cannot be represented | #49 |
| `build-bpf --llvm` | constants for `msg.sender`, timestamps; `++` dropped | #4 |

Any hit is a finding unless the generated Rust shows it is harmless. Quote the generated line.

For inheritance, verify that `initialize` runs each base constructor once before the derived body. Check inherited state and instructions against the full hierarchy.

## 3. Solana account model (read `instructions.rs` and `lib.rs`)

- Anchor code generation rejects 40-digit hexadecimal EVM addresses (#23). Check that any replacement account parameter is validated against the intended authority.
- Who can call each instruction? Access control appears as `require!(... signer.key() == state.owner ...)`. Check every state-changing instruction has the check the Solidity source intended.
- `initialize` (from the constructor): can anyone call it first and become owner? Is re-initialisation possible?
- Mapping PDAs use `init_if_needed`. Check who pays rent, whether an entry can be re-initialised or closed to an attacker-chosen account (issue #7).
- `declare_id!` is the placeholder `11111111111111111111111111111111` until the user sets a real program id in the generated project.
- Token and SOL movement: is every transfer explicit, from the right account, with the right signer? There is no `msg.value` and no `payable`.

## 4. Toolchain and deployment

- Generated projects pin Anchor 0.32 (`anchor-lang = "0.32.0"`), which cannot target SBPFv3. Once SIMD-0500 is active, programs built this way cannot be deployed or upgraded (issue #2). Mainnet is out of scope for any SolScript output today.
- Nothing is audited. A generated program that will hold value needs a hand review of the Anchor code by someone who knows Anchor, as for any hand-written program.

## Write the review

List findings by severity (wrong behaviour, then access control, then build and deploy), each with the source line, the generated line and the issue number. End with what was not checked (for example: "not built with cargo build-sbf; not run on a validator").
