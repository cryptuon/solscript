---
description: Port a Solidity contract to SolScript and check that it generates a compiling Anchor program
argument-hint: <path to a .sol file>
---

Port this Solidity contract to SolScript: $ARGUMENTS

Follow the solscript-write skill: keep Solidity version pragmas and inline imports, run `solscript codegen` and fix errors one at a time, rewrite every construct in its "compiles but is wrong" list, then `solscript build` into a new output directory and run `cargo check` in the generated program. Then review the result with the solscript-review skill and report what you changed, the known issues the contract still depends on, and what was not checked.

Do not deploy. If no file was given, ask for one first.
