---
name: solscript-write
description: Write, port and debug SolScript contracts - Solidity-syntax .sol files that the solscript compiler turns into Anchor programs for Solana. Use when creating or editing a contract for SolScript, porting a Solidity contract to Solana with SolScript, or when `solscript build` or `solscript codegen` reports a parse, type or "unsupported feature" error.
---

# Write and debug a SolScript contract

SolScript accepts a subset of Solidity and emits a readable Anchor/Rust project. It is pre-1.0 and unaudited. Write for what the compiler does today, not for what Solidity allows, and verify every change with the compiler rather than from memory.

## Safety first

- Target localnet (`solana-test-validator`) or devnet only. Never deploy to mainnet-beta: generated projects pin Anchor 0.32, which cannot target SBPFv3, and nothing has been audited (issue #2).
- Never run `solscript deploy` (it spends SOL for fees on any cluster but localnet) or `anchor deploy` without the user's explicit go-ahead in this conversation, and never pass `-y`/`--yes` to skip its confirmation prompt.
- Never ask for, print, read or write private keys or seed phrases, and never put one in a prompt, a file or a command line. If a deploy needs a keypair, the user passes the path to their own file (`--keypair <path>`) themselves.

## The build loop

`solscript check` only parses; it does not type-check (issue #51). A file that passes `check` can still fail. Use these instead:

1. `solscript codegen <file.sol>`: parse, type-check and generate, printing the Rust to stdout and writing nothing to disk. Exit code 1 on any error. This is the fast loop.
2. `solscript build <file.sol> -o <dir>`: the same, then writes an Anchor project (`Anchor.toml`, `programs/solscript_program/src/{lib,state,instructions,error,events}.rs`, `target/idl/program.json`, `app/client.ts`, `tests/program.test.ts`).
3. `cargo check` in `<dir>/programs/solscript_program`: needs only Rust and network access for crates. A contract that passes codegen can still generate Rust that does not compile (see the literal pitfall below); this is the cheapest way to find out.
4. `solscript build-bpf <file.sol>` or `anchor build` in `<dir>`: builds the `.so`. Needs the Solana CLI and Anchor; `solscript doctor` reports which are missing.

Fix one error at a time. Type errors print with a code (`solscript::typeck::...`), a line and column, and a help line.

## Shape that compiles today

```solidity
contract Counter {
    address public owner;
    uint256 public count;
    mapping(address => uint256) public balances;

    event Incremented(address indexed by, uint256 value);
    error Unauthorized();

    modifier onlyOwner() {
        require(msg.sender == owner, "not owner");
        _;
    }

    constructor() {
        owner = msg.sender;
    }

    function increment(uint256 by) public onlyOwner {
        if (by == 0) {
            revert Unauthorized();
        }
        count += by;
        balances[msg.sender] += by;
        emit Incremented(msg.sender, count);
    }

    function get() public view returns (uint256) {
        return count;
    }
}
```

- State variables live in one state account; each `mapping` becomes a PDA per key (`init_if_needed`). `constructor` becomes the `initialize` instruction.
- `uint256` and `uint` map to `u128`, `int256` to `i128`, `address` to `Pubkey`. Values above 2^128 - 1 do not fit (issue #49).
- Anchor uses checked exponentiation for `a ** b`. The instruction fails if the exponent does not fit in `u32` or the result overflows the base type. The LLVM backend rejects `**`.
- Distinct `require` and `revert` messages get separate Anchor error codes. Custom error arguments appear in public transaction logs, so avoid sensitive values.
- `msg.sender` is the transaction signer; `block.timestamp` comes from the Clock sysvar.
- Start from a template: `solscript new <name> --list` shows them. Only `simple` and `counter` get through `solscript build` unchanged today; the others use constructs below that do not compile yet (issue #45).

## Pitfalls: errors you will hit

- In Anchor, use `++` and `--` as standalone statements or `for` updates. Using their result as a value causes a codegen error.
- No multiple return values, tuples or destructuring (issue #35): return one value, or a struct.
- No `new`, multi-dimensional arrays, or `bytesN` above 32 ("unsupported feature").
- No conditional expressions: `a ? b : c` fails with a confusing "Type mismatch: expected `bool`, found `()`". Use `if`/`else`.
- Keep optional `pragma solidity` lines. Ranges excluding 0.9.0 warn. Remove `virtual` from modifiers. Inline imports because SolScript lacks import resolution (issue #28).
- No literal units (`1 days`, `1 ether`; issue #21), no `keccak256`/`sha256` (issue #36), no `abi.*` (issue #37), no `type(T).max` (issue #38), no named struct construction `S({a: 1})` (issue #39), no `unchecked` (issue #33), no `receive`/`fallback`/`payable` (issue #34), no `break`/`continue` (issue #30), no `constant`/`immutable` or state initialisers (issue #32).
- The docs list some of these as available (issue #44). The compiler is the authority: if `codegen` rejects it, it is not supported.

## Pitfalls: code that compiles but is wrong

These generate Rust without an error, so check for them yourself. Do not write them.

- `msg.value` compiles to `0` (issue #3). SolScript cannot receive SOL with a call; use an explicit transfer or wrapped SOL.
- Integer literals are always emitted as `u128` (issue #22). Comparing or assigning a literal to a `uint64` (or any non-128-bit integer) generates Rust that fails `cargo check` with "mismatched types". Until that is fixed, use `uint256`/`uint128` for integers that meet literals.
- Arithmetic other than `**` wraps instead of reverting: overflow checks are off in the generated `Cargo.toml` (issue #19). Add explicit `require` checks where overflow or underflow matters.
- Early `return` inside `if`/`while` generates `Ok(x)` without `return` (issue #24).
- Stacked modifiers run the body once per modifier, and modifier arguments are not bound (issue #20). Use at most one modifier with no arguments per function.
- Use parameterless base constructors. Only the most-derived constructor can take arguments. Give overloaded functions distinct names.
- Anchor code generation rejects 40-digit hexadecimal EVM addresses (issue #23). Pass Solana public keys as `address` parameters.
- `--llvm` (direct BPF) is a prototype: `msg.sender` and timestamps become constants (issue #4). Do not use it for anything you deploy.

## Porting a Solidity contract

1. Inline imported definitions and remove the `import` lines.
2. Run `solscript codegen` and fix errors in order, using the lists above.
3. Rewrite anything in "compiles but is wrong" before going further.
4. Re-think value flows: there is no `msg.value`, no `payable`, no `receive`. Token movement is explicit (SPL Token via CPI or direct SOL transfer).
5. `solscript build`, then `cargo check` in the generated program, then read the generated `lib.rs` and `instructions.rs`: the account constraints are the security model. Then review with the `solscript-review` skill.

Report which constructs you changed and why, and which known issues the contract still depends on.
