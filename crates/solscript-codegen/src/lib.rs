//! SolScript Code Generator
//!
//! This crate generates Anchor-compatible Rust code from the SolScript AST.
//! The generated code can be compiled using `anchor build` to produce Solana BPF bytecode.

mod error;
mod idl_gen;
mod ir;
mod rust_gen;
mod test_gen;
mod ts_gen;

pub use error::CodegenError;
pub use idl_gen::IdlGenerator;
pub use ir::*;
pub use rust_gen::RustGenerator;
pub use test_gen::TestGenerator;
pub use ts_gen::TypeScriptGenerator;

use solscript_ast::Program;

/// Generate Anchor Rust code from a SolScript program
pub fn generate(program: &Program) -> Result<GeneratedProject, CodegenError> {
    // Lower AST to Solana IR
    let ir = lower_to_ir(program)?;

    // Generate Rust code
    let mut generator = RustGenerator::new();
    generator.generate(&ir)
}

/// Generate a standalone Cargo package with an in-process LiteSVM integration test.
pub fn generate_litesvm(program: &Program) -> Result<GeneratedProject, CodegenError> {
    RustGenerator::new().generate_with_runner(&lower_to_ir(program)?, true)
}

/// A generated Anchor project
#[derive(Debug)]
pub struct GeneratedProject {
    /// The main lib.rs content
    pub lib_rs: String,
    /// State account structs (state.rs)
    pub state_rs: String,
    /// Instruction handlers (instructions.rs)
    pub instructions_rs: String,
    /// Error definitions (error.rs)
    pub error_rs: String,
    /// Event definitions (events.rs)
    pub events_rs: String,
    /// Anchor.toml configuration
    pub anchor_toml: String,
    /// Cargo.toml for the program
    pub cargo_toml: String,
    /// TypeScript client (client.ts)
    pub client_ts: String,
    /// TypeScript tests (tests.ts)
    pub tests_ts: String,
    /// Rust integration test for standalone Cargo projects.
    pub litesvm_test: Option<String>,
    /// Anchor IDL (idl.json)
    pub idl_json: String,
    /// package.json for the project
    pub package_json: String,
    /// README.md for the project
    pub readme: String,
    /// .gitignore file
    pub gitignore: String,
    /// Rust unit tests (rust_tests.rs) - from #[test] functions
    pub rust_tests: String,
    /// Whether there are any SolScript tests
    pub has_tests: bool,
}

impl GeneratedProject {
    /// Write the project to a directory
    pub fn write_to_dir(&self, dir: &std::path::Path) -> std::io::Result<()> {
        use std::fs;

        // Create directory structure
        let programs_dir = if self.litesvm_test.is_some() {
            dir.to_path_buf()
        } else {
            dir.join("programs").join("solscript_program")
        };
        let src_dir = programs_dir.join("src");
        let app_dir = dir.join("app");
        let tests_dir = dir.join("tests");
        fs::create_dir_all(&src_dir)?;
        fs::create_dir_all(&tests_dir)?;

        // Write Rust program files
        fs::write(src_dir.join("lib.rs"), &self.lib_rs)?;
        fs::write(src_dir.join("state.rs"), &self.state_rs)?;
        fs::write(src_dir.join("instructions.rs"), &self.instructions_rs)?;
        fs::write(src_dir.join("error.rs"), &self.error_rs)?;
        fs::write(src_dir.join("events.rs"), &self.events_rs)?;
        fs::write(programs_dir.join("Cargo.toml"), &self.cargo_toml)?;
        // Write Rust tests if any
        if self.has_tests && !self.rust_tests.is_empty() {
            fs::write(src_dir.join("tests.rs"), &self.rust_tests)?;
        }

        // Write README and .gitignore
        fs::write(dir.join("README.md"), &self.readme)?;
        fs::write(dir.join(".gitignore"), &self.gitignore)?;

        if let Some(test) = &self.litesvm_test {
            return fs::write(tests_dir.join("litesvm.rs"), test);
        }

        fs::create_dir_all(&app_dir)?;
        fs::write(dir.join("Anchor.toml"), &self.anchor_toml)?;

        // Write TypeScript client
        fs::write(app_dir.join("client.ts"), &self.client_ts)?;

        // Write tests
        fs::write(tests_dir.join("program.test.ts"), &self.tests_ts)?;

        // Write IDL
        let target_dir = dir.join("target").join("idl");
        fs::create_dir_all(&target_dir)?;
        fs::write(target_dir.join("program.json"), &self.idl_json)?;

        // Write package.json
        fs::write(dir.join("package.json"), &self.package_json)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_and_generate(source: &str) -> Result<GeneratedProject, String> {
        let program =
            solscript_parser::parse(source).map_err(|e| format!("Parse error: {:?}", e))?;
        generate(&program).map_err(|e| format!("Codegen error: {:?}", e))
    }

    #[test]
    fn test_evm_address_literal() {
        let address = "0x00000000000000000000000000000000000000aa";
        for source in [
            format!("contract A {{ function f() public view returns (bool) {{ return msg.sender == {address}; }} }}"),
            format!("contract A {{ mapping(address => uint256) balances; function f() public view returns (uint256) {{ return balances[{address}]; }} }}"),
            format!("contract A {{ address owner = {address}; }}"),
        ] {
            let program = solscript_parser::parse(&source).unwrap();
            let Err(CodegenError::UnsupportedFeature(message)) = generate(&program) else {
                panic!("expected unsupported EVM address in {source}");
            };
            let start = source.find(address).unwrap();
            let end = start + address.len();
            assert_eq!(
                message,
                format!(
                    "EVM address literals have no Solana equivalent; pass the account as a \
                     parameter or use a base58 pubkey at bytes {start}..{end}"
                )
            );
        }
    }

    #[test]
    fn litesvm_counter() {
        let program = solscript_parser::parse(include_str!(
            "../../solscript-cli/templates/counter/main.sol"
        ))
        .unwrap();
        let anchor = generate(&program).unwrap();
        assert!(!anchor.cargo_toml.contains("litesvm"));
        assert!(anchor.package_json.contains("anchor test"));

        let project = generate_litesvm(&program).unwrap();
        assert!(project.cargo_toml.contains("litesvm = \"=0.18.5\""));
        assert!(!project.lib_rs.contains("declare_id!(\"111111"));
        let test = project.litesvm_test.unwrap();
        assert!(test.contains("target/deploy/counter.so"));
        assert!(test.contains("CounterState::try_deserialize"));
        assert!(test.contains("amount: Default::default()"));
        let mut rest = test.as_str();
        for step in [
            "instruction::Initialize",
            "instruction::Increment {",
            "assert_eq!(counter.count, 1)",
            "instruction::Decrement",
            "instruction::IncrementBy",
            "instruction::Reset",
            "instruction::GetCount",
        ] {
            rest = rest
                .split_once(step)
                .unwrap_or_else(|| panic!("missing {step}"))
                .1;
        }
    }

    #[test]
    fn test_address_parameter_comparison() {
        let project = parse_and_generate(
            "contract A { function f(address admin) public view returns (bool) { return msg.sender == admin; } }",
        ).unwrap();
        assert!(project
            .lib_rs
            .contains("ctx.accounts.signer.key() == admin"));
    }

    #[test]
    fn litesvm_without_constructor() {
        let program = solscript_parser::parse(
            r#"
            contract Store {
                uint64 public value;
                function setValue(uint64 next) public { value = next; }
                function helper() internal {}
            }
        "#,
        )
        .unwrap();
        let test = generate_litesvm(&program).unwrap().litesvm_test.unwrap();
        assert!(test.contains("StoreState::DISCRIMINATOR"));
        assert!(test.contains("svm.set_account("));
        assert!(test.contains("instruction::SetValue { next: Default::default() }"));
        assert!(!test.contains("instruction::Helper"));
        assert!(!test.contains("instruction::Initialize"));
    }

    #[test]
    fn test_simple_contract() {
        let source = r#"
            contract Counter {
                uint256 public count;

                constructor() {
                    count = 0;
                }

                function increment() public {
                    count += 1;
                }

                function get() public view returns (uint256) {
                    return count;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Check lib.rs contains the program module
        assert!(result.lib_rs.contains("#[program]"));
        assert!(result.lib_rs.contains("pub mod counter"));
        assert!(result.lib_rs.contains("pub fn initialize"));
        assert!(result.lib_rs.contains("pub fn increment"));
        assert!(result.lib_rs.contains("pub fn get"));

        // Check state.rs contains the state struct
        assert!(result.state_rs.contains("#[account]"));
        assert!(result.state_rs.contains("pub struct CounterState"));
        assert!(result.state_rs.contains("pub count: u128"));
    }

    #[test]
    fn test_state_variable_access() {
        let source = r#"
            contract Token {
                uint256 public totalSupply;
                address public owner;

                constructor(uint256 supply) {
                    totalSupply = supply;
                    owner = msg.sender;
                }

                function addSupply(uint256 amount) public {
                    totalSupply += amount;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // State variables should be accessed via ctx.accounts.state
        assert!(result.lib_rs.contains("ctx.accounts.state.total_supply"));
        assert!(result.lib_rs.contains("ctx.accounts.state.owner"));

        // msg.sender should become ctx.accounts.signer.key()
        assert!(result.lib_rs.contains("ctx.accounts.signer.key()"));
    }

    #[test]
    fn test_event_emit() {
        let source = r#"
            event Transfer(address indexed from, address indexed to, uint256 value);

            contract Token {
                mapping(address => uint256) public balances;

                function transfer(address to, uint256 amount) public {
                    balances[msg.sender] -= amount;
                    balances[to] += amount;
                    emit Transfer(msg.sender, to, amount);
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Events.rs should contain the event struct
        assert!(result.events_rs.contains("#[event]"));
        assert!(result.events_rs.contains("pub struct Transfer"));
        // Note: #[index] is not supported in Anchor, so we don't generate it
        assert!(result.events_rs.contains("pub from: Pubkey"));
        assert!(result.events_rs.contains("pub to: Pubkey"));
        assert!(result.events_rs.contains("pub value: u128"));

        // lib.rs should emit with qualified event name
        assert!(result.lib_rs.contains("emit!(events::Transfer { from:"));
    }

    #[test]
    fn test_custom_errors() {
        let source = r#"
            error InsufficientBalance(uint256 available, uint256 required);
            error Unauthorized(address caller);

            contract Vault {
                uint256 public balance;

                function withdraw(uint256 amount) public {
                    require(balance >= amount, "Insufficient balance");
                    balance -= amount;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Error.rs should contain custom errors
        assert!(result.error_rs.contains("#[error_code]"));
        assert!(result.error_rs.contains("InsufficientBalance"));
        assert!(result.error_rs.contains("Unauthorized"));
    }

    #[test]
    fn test_require_and_revert_messages() {
        let result = parse_and_generate(
            r#"
            contract Errs {
                error Require0();
                function f(uint64 x) public pure {
                    require(x != 0, "zero");
                    require(x < 10, "too \"high\"");
                    if (x == 2) revert("zero");
                    revert("other");
                }
            }
        "#,
        )
        .unwrap();

        let idl: serde_json::Value = serde_json::from_str(&result.idl_json).unwrap();
        assert_eq!(idl["errors"][1]["name"], "InvalidRecipient");
        assert_eq!(idl["errors"][2]["name"], "Require0");
        assert_eq!(idl["errors"].as_array().unwrap().len(), 6);
        for (index, message) in ["zero", "too \"high\"", "other"].iter().enumerate() {
            let name = format!("Require{}", index + 1);
            assert!(result
                .error_rs
                .contains(&format!("#[msg({:?})]\n    {},", message, name)));
            assert!(result.client_ts.contains(&format!("{name} = '{name}'")));
            let error = &idl["errors"][index + 3];
            assert_eq!(error["name"], name);
            assert_eq!(error["msg"], *message);
            assert_eq!(error["code"], 6003 + index);
        }
        assert_eq!(result.lib_rs.matches("CustomError::Require1)").count(), 2);
        assert!(result.lib_rs.contains("CustomError::Require2)"));
        assert!(result
            .lib_rs
            .contains("require!(false, CustomError::Require3)"));
    }

    #[test]
    fn test_base_constructor_require_message() {
        let result = parse_and_generate(
            r#"
            contract Base {
                uint64 public limit;
                constructor() { require(limit == 0, "base already set"); limit = 5; }
            }
            contract Child is Base {
                constructor() { require(limit == 5, "base ran first"); }
            }
        "#,
        )
        .unwrap();
        assert!(result.error_rs.contains("#[msg(\"base already set\")]"));
        assert!(result.error_rs.contains("#[msg(\"base ran first\")]"));
        let base = result.lib_rs.find("ctx.accounts.state.limit == 0").unwrap();
        let child = result.lib_rs.find("ctx.accounts.state.limit == 5").unwrap();
        assert!(base < child);
    }

    #[test]
    fn test_custom_error_arguments() {
        let result = parse_and_generate(
            r#"
            contract Errs {
                error TooLow(uint64 have, uint64 want);
                function f(uint64 x) public pure {
                    if (x < 10) revert TooLow(x, 10);
                }
            }
        "#,
        )
        .unwrap();

        let (before, _) = result
            .lib_rs
            .split_once("return Err(error!(CustomError::TooLow));")
            .unwrap();
        assert!(before.contains(r#"msg!("TooLow: have={}, want={}", x, 10);"#));
    }

    #[test]
    fn test_custom_error_composite_arguments() {
        let source = r#"
            struct Point { uint64 x; uint64 y; }
            contract Geometry {
                error InvalidPoint(Point point, bytes data);
                function fail(Point p, bytes raw) public pure {
                    revert InvalidPoint(p, raw);
                }
            }
        "#;
        let result = parse_and_generate(source).unwrap();
        assert!(result
            .lib_rs
            .contains(r#"msg!("InvalidPoint: point={:?}, data={:?}", p, raw);"#));

        let named = source.replace("InvalidPoint(p, raw)", "InvalidPoint(data: raw, point: p)");
        assert!(parse_and_generate(&named)
            .unwrap_err()
            .contains("Named custom error arguments"));
    }

    #[test]
    fn test_modifiers() {
        let source = r#"
            contract Owned {
                address public owner;

                constructor() {
                    owner = msg.sender;
                }

                modifier onlyOwner() {
                    require(msg.sender == owner, "Not owner");
                    _;
                }

                function setOwner(address newOwner) public onlyOwner {
                    owner = newOwner;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // lib.rs should have the inlined modifier check
        assert!(result.lib_rs.contains("require!"));
        assert!(result.lib_rs.contains("pub fn set_owner"));
        // The modifier should be inlined (owner check before the body)
        assert!(result.lib_rs.contains("ctx.accounts.signer.key()"));
    }

    #[test]
    fn test_view_functions() {
        let source = r#"
            contract Storage {
                uint256 public value;

                function getValue() public view returns (uint256) {
                    return value;
                }

                function setValue(uint256 newValue) public {
                    value = newValue;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // View functions should have read-only state account
        // Non-view functions should have mutable state account
        assert!(result.instructions_rs.contains("pub struct GetValue"));
        assert!(result.instructions_rs.contains("pub struct SetValue"));
    }

    #[test]
    fn test_require_statement() {
        let source = r#"
            contract Guard {
                function checkPositive(uint256 value) public pure {
                    require(value > 0);
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // require should become require! macro
        assert!(result.lib_rs.contains("require!"));
        assert!(result.lib_rs.contains("CustomError::RequireFailed"));
    }

    #[test]
    fn test_binary_expressions() {
        let source = r#"
            contract Math {
                function test(uint256 a, uint256 b) public pure returns (uint256) {
                    return a + b * 2;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Binary expressions should be properly parenthesized
        assert!(result.lib_rs.contains("+"));
        assert!(result.lib_rs.contains("*"));
    }

    #[test]
    fn test_if_statement() {
        let source = r#"
            contract Conditional {
                uint256 public value;

                function checkAndSet(uint256 newValue) public {
                    if (newValue > 100) {
                        value = 100;
                    } else {
                        value = newValue;
                    }
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // If statement should be properly generated
        assert!(result.lib_rs.contains("if"));
        assert!(result.lib_rs.contains("else"));
    }

    #[test]
    fn test_anchor_project_structure() {
        let source = r#"
            contract SimpleContract {
                uint256 public value;
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Check Anchor.toml
        assert!(result.anchor_toml.contains("[programs.localnet]"));
        assert!(result.anchor_toml.contains("[provider]"));

        // Check Cargo.toml
        assert!(result.cargo_toml.contains("[package]"));
        assert!(result.cargo_toml.contains("anchor-lang"));
        assert!(result.cargo_toml.contains("[lib]"));
    }

    // ========== Integration Tests ==========

    #[test]
    fn test_full_token_contract() {
        let source = r#"
            event Transfer(address indexed from, address indexed to, uint256 amount);
            event Approval(address indexed owner, address indexed spender, uint256 amount);

            error InsufficientBalance(uint256 available, uint256 required);

            contract Token {
                string public name;
                string public symbol;
                uint256 public totalSupply;
                address public owner;
                mapping(address => uint256) public balances;
                mapping(address => mapping(address => uint256)) public allowances;

                constructor(string memory _name, string memory _symbol, uint256 initialSupply) {
                    name = _name;
                    symbol = _symbol;
                    totalSupply = initialSupply;
                    owner = msg.sender;
                    balances[msg.sender] = initialSupply;
                }

                function transfer(address to, uint256 amount) public {
                    require(balances[msg.sender] >= amount, "Insufficient balance");
                    balances[msg.sender] -= amount;
                    balances[to] += amount;
                    emit Transfer(msg.sender, to, amount);
                }

                function balanceOf(address account) public view returns (uint256) {
                    return balances[account];
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Verify complete token contract generates properly
        assert!(result.lib_rs.contains("pub mod token"));
        assert!(result.lib_rs.contains("pub fn initialize"));
        assert!(result.lib_rs.contains("pub fn transfer"));
        assert!(result.lib_rs.contains("pub fn balance_of"));

        // State struct
        assert!(result.state_rs.contains("pub name: String"));
        assert!(result.state_rs.contains("pub symbol: String"));
        assert!(result.state_rs.contains("pub total_supply: u128"));
        assert!(result.state_rs.contains("pub owner: Pubkey"));

        // Events
        assert!(result.events_rs.contains("pub struct Transfer"));
        assert!(result.events_rs.contains("pub struct Approval"));

        // Errors
        assert!(result.error_rs.contains("InsufficientBalance"));
    }

    #[test]
    fn test_while_loop_codegen() {
        let source = r#"
            contract LoopTest {
                uint256 public sum;

                function sumUpTo(uint256 n) public {
                    uint256 i = 0;
                    sum = 0;
                    while (i < n) {
                        sum += i;
                        i += 1;
                    }
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("while"));
        assert!(result.lib_rs.contains("ctx.accounts.state.sum"));
    }

    #[test]
    fn test_loop_control_codegen() {
        let source = r#"
            contract Loops {
                uint64 public hits;
                function f() public {
                    for (uint64 i = 0; i < 10; i += 1) {
                        if (i == 2) { continue; }
                        if (i == 5) { break; }
                        hits += 1;
                    }
                    uint64 j = 0;
                    do { j += 1; } while (j < 3);
                }
            }
        "#;
        let program = solscript_parser::parse(source).unwrap();
        solscript_typeck::typecheck(&program, source).unwrap();
        let rust = generate(&program).unwrap().lib_rs;
        let code = rust.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            code.contains(concat!(
                "let mut i: u64 = 0; 'l0: while (i < 10) { 'b0: { ",
                "if (i == 2) { break 'b0; } if (i == 5) { break 'l0; } ",
                "ctx.accounts.state.hits = (ctx.accounts.state.hits + 1); ",
                "} i = (i + 1); }"
            )),
            "{rust}"
        );
        assert!(code.contains(
            "let mut j: u64 = 0; 'l0: loop { 'b0: { j = (j + 1); } if !((j < 3)) { break 'l0; } }"
        ), "{rust}");
    }

    #[test]
    fn test_require_message_inside_do_while() {
        let result = parse_and_generate(
            r#"
            contract Loops {
                uint64 public n;
                function f() public {
                    do { require(n < 10, "too many"); n += 1; } while (n < 3);
                }
            }
        "#,
        )
        .unwrap();
        assert!(result.error_rs.contains("#[msg(\"too many\")]"));
        assert!(result.lib_rs.contains("CustomError::Require0"));
    }

    #[test]
    fn test_selfdestruct_inside_do_while() {
        let program = solscript_parser::parse(
            "contract K { function f(address to) public { do { selfdestruct(to); } while (false); } }",
        )
        .unwrap();
        let ir = lower_to_ir(&program).unwrap();
        assert!(ir[0].instructions.iter().any(|i| i.closes_state), "{ir:?}");
    }

    #[test]
    fn test_nested_loop_control() {
        let rust = parse_and_generate(
            "contract C { function f() public {
            uint64 i = 0;
            for (;; i += 1) {
                do { if (true) continue; break; } while (false);
                while (true) { continue; break; }
                continue;
            }
        } }",
        )
        .unwrap()
        .lib_rs;
        let code = rust.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            code.contains(concat!(
                "'l0: loop { 'b0: { 'l1: loop { 'b1: { if true { ",
                "break 'b1; } break 'l1; } if !(false) { break 'l1; } } ",
                "while true { continue; break; } break 'b0; } i = (i + 1);"
            )),
            "{rust}"
        );
    }

    #[test]
    fn test_for_loop_codegen() {
        let source = r#"
            contract ForLoopTest {
                uint256 public result;

                function computeFactorial(uint256 n) public {
                    result = 1;
                    for (uint256 i = 1; i <= n; i += 1) {
                        result *= i;
                    }
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // For loops become while loops in Rust
        assert!(result.lib_rs.contains("while"));
        assert!(result.lib_rs.contains("ctx.accounts.state.result"));
    }

    #[test]
    fn test_nested_if_codegen() {
        let source = r#"
            contract NestedIf {
                uint256 public level;

                function classify(uint256 value) public {
                    if (value < 10) {
                        level = 1;
                    } else {
                        if (value < 100) {
                            level = 2;
                        } else {
                            level = 3;
                        }
                    }
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("if"));
        assert!(result.lib_rs.contains("else"));
        assert!(result.lib_rs.contains("ctx.accounts.state.level"));
    }

    #[test]
    fn test_multiple_functions_codegen() {
        let source = r#"
            contract MultiFn {
                uint256 public a;
                uint256 public b;

                function setA(uint256 value) public {
                    a = value;
                }

                function setB(uint256 value) public {
                    b = value;
                }

                function getSum() public view returns (uint256) {
                    return a + b;
                }

                function swap() public {
                    uint256 temp = a;
                    a = b;
                    b = temp;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("pub fn set_a"));
        assert!(result.lib_rs.contains("pub fn set_b"));
        assert!(result.lib_rs.contains("pub fn get_sum"));
        assert!(result.lib_rs.contains("pub fn swap"));

        // Context structs for each function
        assert!(result.instructions_rs.contains("pub struct SetA"));
        assert!(result.instructions_rs.contains("pub struct SetB"));
        assert!(result.instructions_rs.contains("pub struct GetSum"));
        assert!(result.instructions_rs.contains("pub struct Swap"));
    }

    #[test]
    fn test_comparison_operators() {
        let source = r#"
            contract Comparisons {
                function testComparisons(uint256 a, uint256 b) public pure returns (bool) {
                    if (a == b) { return true; }
                    if (a != b) { return true; }
                    if (a < b) { return true; }
                    if (a <= b) { return true; }
                    if (a > b) { return true; }
                    if (a >= b) { return true; }
                    return false;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("=="));
        assert!(result.lib_rs.contains("!="));
        assert!(result.lib_rs.contains("< "));
        assert!(result.lib_rs.contains("<="));
        assert!(result.lib_rs.contains("> "));
        assert!(result.lib_rs.contains(">="));
    }

    #[test]
    fn test_logical_operators() {
        let source = r#"
            contract Logic {
                function testLogic(bool a, bool b) public pure returns (bool) {
                    return (a && b) || (!a);
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("&&"));
        assert!(result.lib_rs.contains("||"));
        assert!(result.lib_rs.contains("!"));
    }

    #[test]
    fn test_arithmetic_operators() {
        let source = r#"
            contract Arithmetic {
                function compute(uint256 a, uint256 b) public pure returns (uint256) {
                    uint256 sum = a + b;
                    uint256 diff = a - b;
                    uint256 prod = a * b;
                    uint256 quot = a / b;
                    uint256 rem = a % b;
                    return sum + diff + prod + quot + rem;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("+"));
        assert!(result.lib_rs.contains("-"));
        assert!(result.lib_rs.contains("*"));
        assert!(result.lib_rs.contains("/"));
        assert!(result.lib_rs.contains("%"));
    }

    #[test]
    fn test_checked_exponentiation() {
        let source = r#"
            contract Pow {
                uint256 public scale;
                function set() public { scale = 10 ** 18; }
                function power(uint64 base, uint256 exponent) public pure returns (uint64) {
                    return base ** exponent;
                }
            }
        "#;

        let rust = parse_and_generate(source).unwrap().lib_rs;
        assert!(!rust.contains("(10u128 * 18u128)"));
        assert!(rust.contains("(10u128).checked_pow(u32::try_from(18u128)"));
        assert!(rust.contains(
            "(base).checked_pow(u32::try_from(exponent).map_err(|_| error!(CustomError::RequireFailed))?).ok_or(error!(CustomError::RequireFailed))?"
        ));
    }

    #[test]
    fn test_increment_decrement_statements() {
        for (expr, op) in [("n++", "+"), ("++n", "+"), ("n--", "-"), ("--n", "-")] {
            let source =
                format!("contract Inc {{ uint64 public n; function bump() public {{ {expr}; }} }}");
            let rust = parse_and_generate(&source).unwrap().lib_rs;
            let n = "ctx.accounts.state.n";
            assert!(rust.contains(&format!("{n} = ({n} {op} 1);")), "{expr}");
        }
    }

    #[test]
    fn test_increment_local() {
        let rust = parse_and_generate(
            "contract Inc { function run(int64 start) public { int64 x = start; --x; } }",
        )
        .unwrap()
        .lib_rs;
        assert!(rust.contains("let mut x: i64 = start;"));
        assert!(rust.contains("x = (x - 1);"));
    }

    #[test]
    fn test_increment_for_update() {
        let rust = parse_and_generate(
            "contract Inc { function run() public { for (uint256 i = 0; i < 3; i++) {} } }",
        )
        .unwrap()
        .lib_rs;
        assert!(rust.contains("i = (i + 1);"));
        assert!(rust.contains("let mut i:"));
    }

    #[test]
    fn test_increment_decrement_as_value() {
        for expr in ["y++", "++y", "y--", "--y"] {
            let source =
                format!("contract Inc {{ uint y; function bump() public {{ uint x = {expr}; }} }}");
            let program = solscript_parser::parse(&source).unwrap();
            assert!(
                matches!(generate(&program), Err(CodegenError::UnsupportedFeature(msg)) if msg.contains("++") && msg.contains("--")),
                "{expr}"
            );
        }
    }

    #[test]
    fn test_compound_assignment() {
        let source = r#"
            contract CompoundAssign {
                uint256 public value;

                function testCompound(uint256 x) public {
                    value = 100;
                    value += x;
                    value -= 10;
                    value *= 2;
                    value /= 5;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Compound assignments should expand to binary operations
        assert!(result.lib_rs.contains("ctx.accounts.state.value"));
        assert!(result.lib_rs.contains("+"));
        assert!(result.lib_rs.contains("-"));
        assert!(result.lib_rs.contains("*"));
        assert!(result.lib_rs.contains("/"));
    }

    #[test]
    fn test_ternary_expression_codegen() {
        let source = r#"
            contract Ternary {
                function max(uint256 a, uint256 b) public pure returns (uint256) {
                    return a > b ? a : b;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Ternary becomes if-else expression in Rust
        assert!(result.lib_rs.contains("if"));
        assert!(result.lib_rs.contains("else"));
    }

    #[test]
    fn test_multiple_events_and_errors() {
        let source = r#"
            event Deposit(address indexed user, uint256 amount);
            event Withdraw(address indexed user, uint256 amount);
            event OwnerChanged(address indexed oldOwner, address indexed newOwner);

            error NotOwner(address caller);
            error InsufficientFunds(uint256 requested, uint256 available);
            error ZeroAmount(string reason);

            contract Vault {
                address public owner;
                mapping(address => uint256) public deposits;

                constructor() {
                    owner = msg.sender;
                }

                function deposit(uint256 amount) public {
                    require(amount > 0, "Amount must be positive");
                    deposits[msg.sender] += amount;
                    emit Deposit(msg.sender, amount);
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // All events present
        assert!(result.events_rs.contains("pub struct Deposit"));
        assert!(result.events_rs.contains("pub struct Withdraw"));
        assert!(result.events_rs.contains("pub struct OwnerChanged"));

        // All errors present
        assert!(result.error_rs.contains("NotOwner"));
        assert!(result.error_rs.contains("InsufficientFunds"));
        assert!(result.error_rs.contains("ZeroAmount"));
    }

    #[test]
    fn test_local_variables() {
        let source = r#"
            contract LocalVars {
                uint256 public result;

                function compute(uint256 x, uint256 y) public {
                    uint256 temp1 = x * 2;
                    uint256 temp2 = y * 3;
                    uint256 sum = temp1 + temp2;
                    result = sum;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("let mut temp1"));
        assert!(result.lib_rs.contains("let mut temp2"));
        assert!(result.lib_rs.contains("let mut sum"));
    }

    #[test]
    fn test_function_with_multiple_params() {
        let source = r#"
            contract MultiParams {
                function process(uint256 a, uint256 b, uint256 c, address target) public pure returns (uint256) {
                    return a + b + c;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(result.lib_rs.contains("a: u128"));
        assert!(result.lib_rs.contains("b: u128"));
        assert!(result.lib_rs.contains("c: u128"));
        assert!(result.lib_rs.contains("target: Pubkey"));
    }

    #[test]
    fn test_mapping_pda_codegen() {
        let source = r#"
            contract Balances {
                mapping(address => uint256) public balances;

                constructor() {
                    balances[msg.sender] = 1000;
                }

                function deposit(uint256 amount) public {
                    balances[msg.sender] += amount;
                }

                function transfer(address to, uint256 amount) public {
                    balances[msg.sender] -= amount;
                    balances[to] += amount;
                }

                function balanceOf(address account) public view returns (uint256) {
                    return balances[account];
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Mapping entry struct should be generated
        assert!(result.state_rs.contains("pub struct BalancesEntry"));
        assert!(result.state_rs.contains("pub key: Pubkey"));
        assert!(result.state_rs.contains("pub value: u128"));

        // Mapping should NOT be in main state struct
        assert!(!result.state_rs.contains("pub balances:"));

        // PDA accounts should be in instruction contexts
        assert!(result.instructions_rs.contains("balances_entry_0"));

        // Seeds should use proper account references
        assert!(result.instructions_rs.contains(r#"seeds = [b"balances""#));
        assert!(result.instructions_rs.contains("signer.key().as_ref()"));
        assert!(result.instructions_rs.contains("to.as_ref()"));
        assert!(result.instructions_rs.contains("account.as_ref()"));

        // init_if_needed should be used for PDA accounts
        assert!(result.instructions_rs.contains("init_if_needed"));

        // Mapping accesses should use .value field
        assert!(result.lib_rs.contains(".value"));
    }

    #[test]
    fn test_multiple_mappings_codegen() {
        let source = r#"
            contract MultiMap {
                mapping(address => uint256) public balances;
                mapping(address => bool) public approved;

                function setBalance(address user, uint256 amount) public {
                    balances[user] = amount;
                }

                function setApproved(address user, bool status) public {
                    approved[user] = status;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        // Both mapping entry structs should be generated
        assert!(result.state_rs.contains("pub struct BalancesEntry"));
        assert!(result.state_rs.contains("pub struct ApprovedEntry"));

        // Both should have correct value types
        assert!(result.state_rs.contains("pub value: u128")); // BalancesEntry
        assert!(result.state_rs.contains("pub value: bool")); // ApprovedEntry
    }

    #[test]
    fn test_inheritance_constructor_order() {
        let rust = parse_and_generate(
            r#"
            contract Ownable { address public owner; constructor() { owner = msg.sender; } }
            contract Vault is Ownable { uint64 public total; constructor() { total = 0; } }
        "#,
        )
        .unwrap()
        .lib_rs;
        let init = rust.split_once("pub fn initialize").unwrap().1;
        assert!(
            init.find("state.owner = ctx.accounts.signer.key()")
                .unwrap()
                < init.find("state.total = 0").unwrap()
        );
    }

    #[test]
    fn test_inheritance_constructor_scope() {
        let rust = parse_and_generate(
            r#"
            contract A { uint64 public x; constructor() { uint64 n = 1; x = n; } }
            contract B is A { uint64 public y; constructor(uint64 n) { y = n; } }
        "#,
        )
        .unwrap()
        .lib_rs;
        let (_, after_base) = rust.split_once("state.x = n;").unwrap();
        assert!(after_base
            .trim_start()
            .strip_prefix('}')
            .unwrap()
            .trim_start()
            .starts_with("ctx.accounts.state.y = n;"));
    }

    #[test]
    fn test_inheritance_grandparent() {
        let source = r#"
            contract A {
                uint64 public value;
                constructor() { value = 7; }
                modifier guarded() { require(value > 0, "empty"); _; }
                function reset() public { value = 1; }
            }
            contract B is A {}
            contract C is B {
                function bump() public guarded { value += 1; }
            }
        "#;
        let result = parse_and_generate(source).unwrap();
        assert!(result.state_rs.contains("pub value: u64"));
        assert!(result.lib_rs.contains("pub fn reset"));
        assert!(result.lib_rs.contains("state.value = 7"));
        solscript_typeck::typecheck(&solscript_parser::parse(source).unwrap(), source).unwrap();
    }

    #[test]
    fn test_inheritance_overloads() {
        for source in [
            "contract A { function f(uint64 x) public {} function f(address y) public {} }",
            "contract A { function f(uint64 x) public {} } contract B is A { function f(address y) public {} }",
        ] {
            let program = solscript_parser::parse(source).unwrap();
            let errors = solscript_typeck::typecheck(&program, source).unwrap_err();
            for error in [errors[0].to_string(), generate(&program).unwrap_err().to_string()] {
                assert!(error.contains("f(uint64)") && error.contains("f(address)"), "{error}");
            }
        }
    }

    #[test]
    fn test_inheritance_diamond() {
        let rust = parse_and_generate(r#"
            contract A { uint64 public x; constructor() { x = 1; } function f(uint64 a) public { x = a; } }
            contract B is A { constructor() { x = 2; } }
            contract C is A { constructor() { x = 3; } }
            contract D is B, C { function f(uint64 b) public { x = b; } }
        "#).unwrap().lib_rs;
        assert_eq!(rust.matches("state.x = 1").count(), 1);
        assert!(rust.find("state.x = 1").unwrap() < rust.find("state.x = 2").unwrap());
        assert!(rust.find("state.x = 2").unwrap() < rust.find("state.x = 3").unwrap());
        assert_eq!(rust.matches("pub fn f(").count(), 1);
        assert!(rust.contains("state.x = b"));
    }

    #[test]
    fn test_inheritance_invalid_bases() {
        for (source, message) in [
            ("contract A is B {} contract B is A {}", "cycle"),
            (
                "contract A {} contract B is A {} contract C is B, A {}",
                "linearize",
            ),
            (
                "contract A { constructor(uint64 x) {} } contract B is A {}",
                "constructor",
            ),
            (
                "contract A {} contract B is A { constructor() A(1) {} }",
                "constructor",
            ),
        ] {
            let error = parse_and_generate(source).unwrap_err();
            assert!(error.contains(message), "{error}");
        }
    }

    #[test]
    fn test_inheritance() {
        let source = r#"
            contract Ownable {
                address public owner;

                modifier onlyOwner() {
                    require(msg.sender == owner, "Not owner");
                    _;
                }

                function transferOwnership(address newOwner) public onlyOwner {
                    owner = newOwner;
                }
            }

            contract Token is Ownable {
                uint256 public totalSupply;

                constructor(uint256 supply) {
                    owner = msg.sender;
                    totalSupply = supply;
                }

                function mint(uint256 amount) public onlyOwner {
                    totalSupply += amount;
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // The Token contract should have both inherited and own state variables
        assert!(result.state_rs.contains("pub owner: Pubkey")); // inherited
        assert!(result.state_rs.contains("pub total_supply: u128")); // own

        // Should have inherited function
        assert!(result.lib_rs.contains("pub fn transfer_ownership"));

        // Should have own function
        assert!(result.lib_rs.contains("pub fn mint"));

        // The modifier should be inlined in both functions
        assert!(result.lib_rs.contains("require!"));
    }

    #[test]
    fn test_nested_mapping() {
        let source = r#"
            contract ERC20 {
                mapping(address => mapping(address => uint256)) public allowances;

                function approve(address spender, uint256 amount) public {
                    allowances[msg.sender][spender] = amount;
                }

                function allowance(address owner, address spender) public view returns (uint256) {
                    return allowances[owner][spender];
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // The state should contain the allowances field
        assert!(result.state_rs.contains("allowances"));

        // The approve function should be generated
        assert!(result.lib_rs.contains("pub fn approve"));

        // The allowance function should be generated
        assert!(result.lib_rs.contains("pub fn allowance"));

        // The PDA seeds should reference multiple keys (owner and spender)
        // For nested mappings, both keys contribute to the PDA seeds in instructions.rs
        assert!(
            result.instructions_rs.contains("seeds = [b\"allowances\""),
            "Should have PDA seeds"
        );

        // Check that nested mapping seeds contain both keys
        // In approve: msg.sender and spender
        assert!(
            result
                .instructions_rs
                .contains("signer.key().as_ref(), spender.as_ref()"),
            "Approve should use signer and spender as seeds"
        );

        // In allowance: owner and spender
        assert!(
            result
                .instructions_rs
                .contains("owner.as_ref(), spender.as_ref()"),
            "Allowance should use owner and spender as seeds"
        );
    }

    /// Integration test that verifies generated code compiles with Anchor.
    /// Run with: cargo test --package solscript-codegen anchor_build_integration -- --ignored
    #[test]
    #[ignore] // Requires Anchor installed, slower test
    fn anchor_build_integration() {
        use std::fs;
        use std::process::Command;

        let source = r#"
            contract Token {
                uint256 public totalSupply;
                mapping(address => uint256) public balances;
                address public owner;

                event Transfer(address from, address to, uint256 amount);
                error InsufficientBalance(uint256 available, uint256 required);

                modifier onlyOwner() {
                    require(msg.sender == owner, "Not owner");
                    _;
                }

                constructor(uint256 supply) {
                    owner = msg.sender;
                    totalSupply = supply;
                    balances[msg.sender] = supply;
                }

                function transfer(address to, uint256 amount) public {
                    require(balances[msg.sender] >= amount, "Insufficient balance");
                    balances[msg.sender] -= amount;
                    balances[to] += amount;
                }

                function balanceOf(address account) public view returns (uint256) {
                    return balances[account];
                }

                function mint(uint256 amount) public onlyOwner {
                    totalSupply += amount;
                    balances[owner] += amount;
                }
            }
        "#;

        // Parse and generate
        let program = solscript_parser::parse(source).expect("Parse failed");
        let mut checker = solscript_typeck::TypeChecker::new(source.to_string());
        let _ = checker.check_program(&program); // Type check (errors are non-fatal for codegen)
        let project = generate(&program).expect("Codegen failed");

        // Create temp directory
        let temp_dir = std::env::temp_dir().join(format!("solscript_test_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).expect("Failed to create temp dir");

        // Write project
        project
            .write_to_dir(&temp_dir)
            .expect("Failed to write project");

        // Run cargo check on the generated program
        let program_dir = temp_dir.join("programs").join("solscript_program");
        let output = Command::new("cargo")
            .args(["check", "--lib"])
            .current_dir(&program_dir)
            .output()
            .expect("Failed to run cargo check");

        // Clean up temp directory
        let _ = fs::remove_dir_all(&temp_dir);

        // Check result
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            panic!(
                "Anchor build failed!\n\nSTDOUT:\n{}\n\nSTDERR:\n{}",
                stdout, stderr
            );
        }
    }

    #[test]
    fn test_struct_codegen() {
        let source = r#"
            struct Point {
                uint256 x;
                uint256 y;
            }

            contract Geometry {
                Point public origin;

                function setOrigin(uint256 newX, uint256 newY) public {
                    origin.x = newX;
                    origin.y = newY;
                }

                function getX() public view returns (uint256) {
                    return origin.x;
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // Check struct is generated with correct derives
        assert!(
            result
                .state_rs
                .contains("#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug, Default)]"),
            "Struct should have Anchor derives"
        );
        assert!(
            result.state_rs.contains("pub struct Point"),
            "Struct Point should be generated"
        );
        assert!(
            result.state_rs.contains("pub x: u128"),
            "Struct should have x field"
        );
        assert!(
            result.state_rs.contains("pub y: u128"),
            "Struct should have y field"
        );

        // Check state uses the struct
        assert!(
            result.state_rs.contains("pub origin: Point"),
            "State should use Point struct"
        );
    }

    #[test]
    fn test_enum_codegen() {
        let source = r#"
            enum Status {
                Pending,
                Active,
                Completed
            }

            contract Task {
                Status public status;

                function getStatus() public view returns (uint8) {
                    return 0;
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // Check enum is generated with correct derives
        assert!(
            result.state_rs.contains("#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]"),
            "Enum should have Anchor derives"
        );
        assert!(
            result.state_rs.contains("pub enum Status"),
            "Enum Status should be generated"
        );
        assert!(
            result.state_rs.contains("#[default]"),
            "First variant should have #[default]"
        );
        assert!(
            result.state_rs.contains("Pending"),
            "Enum should have Pending variant"
        );
        assert!(
            result.state_rs.contains("Active"),
            "Enum should have Active variant"
        );
        assert!(
            result.state_rs.contains("Completed"),
            "Enum should have Completed variant"
        );

        // Check state uses the enum
        assert!(
            result.state_rs.contains("pub status: Status"),
            "State should use Status enum"
        );
    }

    #[test]
    fn test_dynamic_array_codegen() {
        let source = r#"
            contract Storage {
                uint256[] public numbers;

                function push(uint256 value) public {
                    numbers.push(value);
                }

                function getLength() public view returns (uint256) {
                    return numbers.length;
                }

                function get(uint256 index) public view returns (uint256) {
                    return numbers[index];
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // Check dynamic array is generated as Vec
        assert!(
            result.state_rs.contains("pub numbers: Vec<u128>"),
            "Dynamic array should be Vec<u128>"
        );

        // Check push method works
        assert!(
            result.lib_rs.contains(".push(value)"),
            "Push should be generated"
        );

        // Check length is converted to len() with cast
        assert!(
            result.lib_rs.contains(".len() as u128"),
            "Length should be converted to len() with u128 cast"
        );

        // Check array indexing uses usize cast
        assert!(
            result.lib_rs.contains("[index as usize]"),
            "Index should be cast to usize"
        );
    }

    #[test]
    fn test_payable_function_codegen() {
        let source = r#"
            contract Donation {
                uint256 public totalDonations;

                function donate() public payable {
                    totalDonations += 1;
                }

                function getBalance() public view returns (uint256) {
                    return totalDonations;
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // Payable function should have system_program in its context
        assert!(
            result.instructions_rs.contains("pub struct Donate"),
            "Donate context should be generated"
        );

        // Donate (payable) should have system_program
        assert!(
            result
                .instructions_rs
                .contains("pub system_program: Program<'info, System>"),
            "Payable function should have system_program"
        );

        // View function should NOT have system_program (no writes)
        // Check that GetBalance doesn't have system_program
        let get_balance_section = result
            .instructions_rs
            .split("pub struct GetBalance")
            .nth(1)
            .and_then(|s| s.split("pub struct").next())
            .unwrap_or("");
        assert!(
            !get_balance_section.contains("system_program"),
            "View-only function should not have system_program"
        );
    }

    #[test]
    fn test_spl_token_operations() {
        let source = r#"
            contract TokenVault {
                uint256 public totalTransfers;

                function transferTokens(address from, address to, address auth, uint256 amt) public {
                    token.transfer(from, to, auth, amt);
                    totalTransfers += 1;
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // Token program should be included in context
        assert!(
            result
                .instructions_rs
                .contains("pub token_program: Program<'info, Token>"),
            "Token operations should include token_program account"
        );

        // anchor_spl import should be present
        assert!(
            result
                .instructions_rs
                .contains("use anchor_spl::token::Token"),
            "Should import Token from anchor_spl"
        );

        // CPI call should be generated
        assert!(
            result.lib_rs.contains("anchor_spl::token::Transfer"),
            "Should generate Transfer CPI struct"
        );
        assert!(
            result.lib_rs.contains("anchor_spl::token::transfer"),
            "Should generate transfer CPI call"
        );

        // Cargo.toml should include anchor-spl
        assert!(
            result.cargo_toml.contains("anchor-spl"),
            "Should include anchor-spl dependency"
        );
    }

    #[test]
    fn test_multiple_signers() {
        let source = r#"
            contract MultiSig {
                address public admin;

                function transferWithApproval(signer approver, uint256 amount) public {
                    require(approver == admin, "Not admin");
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // Additional signer should be in context
        assert!(
            result
                .instructions_rs
                .contains("pub approver: Signer<'info>"),
            "Signer param should be in context as Signer<'info>"
        );

        // Signer param should NOT be in function params
        assert!(
            !result.lib_rs.contains("approver: Pubkey"),
            "Signer param should not be in function params"
        );

        // Access to signer should use ctx.accounts
        assert!(
            result.lib_rs.contains("ctx.accounts.approver.key()"),
            "Signer variable should access ctx.accounts"
        );
    }

    #[test]
    fn test_interface_cpi_codegen() {
        let source = r#"
            interface IERC20 {
                function transfer(address to, uint256 amount) external returns (bool);
                function balanceOf(address account) external view returns (uint256);
            }

            contract TokenUser {
                address public tokenProgram;

                function doTransfer(address to, uint256 amount) public {
                    IERC20(tokenProgram).transfer(to, amount);
                }
            }
        "#;

        let result = parse_and_generate(source);
        assert!(result.is_ok(), "Failed to generate: {:?}", result.err());
        let result = result.unwrap();

        // CPI call should be generated with invoke
        assert!(
            result.lib_rs.contains("// CPI to IERC20.transfer"),
            "CPI comment should be generated"
        );

        assert!(
            result
                .lib_rs
                .contains("anchor_lang::solana_program::program::invoke"),
            "CPI invoke should be generated"
        );
    }

    #[test]
    fn test_block_number_maps_to_slot() {
        // `block.number` is documented as the current Solana slot, so it must
        // not be lowered to the unix timestamp.
        let source = r#"
            contract SlotReader {
                uint64 public lastSlot;
                uint64 public lastTime;

                function record() public {
                    lastSlot = block.number;
                    lastTime = block.timestamp;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();

        assert!(
            result.lib_rs.contains("Clock::get()?.slot"),
            "block.number should read the Clock sysvar slot"
        );
        assert!(
            result.lib_rs.contains("Clock::get()?.unix_timestamp"),
            "block.timestamp should still read the unix timestamp"
        );
    }

    #[test]
    fn test_braceless_bodies_generate_the_same_rust_as_braced() {
        let contract = |guard: &str, branch: &str, lp: &str| {
            format!(
                r#"
                contract Guarded {{
                    uint64 public count;
                    address public owner;

                    error Unauthorized();

                    constructor() {{
                        owner = msg.sender;
                    }}

                    function bump(bool big) public {{
                        {guard}
                        {branch}
                        {lp}
                    }}
                }}
            "#
            )
        };

        let braced = parse_and_generate(&contract(
            "if (msg.sender != owner) { revert Unauthorized(); }",
            "if (big) { count += 10; } else { count += 1; }",
            "while (count < 100) { count += 1; }",
        ))
        .unwrap();
        let braceless = parse_and_generate(&contract(
            "if (msg.sender != owner) revert Unauthorized();",
            "if (big) count += 10; else count += 1;",
            "while (count < 100) count += 1;",
        ))
        .unwrap();

        assert_eq!(braced.lib_rs, braceless.lib_rs);
        assert_eq!(braced.state_rs, braceless.state_rs);
        assert_eq!(braced.instructions_rs, braceless.instructions_rs);
        assert_eq!(braced.error_rs, braceless.error_rs);
        let all = format!("{}{}", braceless.lib_rs, braceless.instructions_rs);
        assert!(
            all.contains("return Err(error!(CustomError::Unauthorized));"),
            "the braceless guard should still revert"
        );
    }

    #[test]
    fn test_unsuffixed_integer_literals_for_u64_and_u128() {
        let source = r#"
            contract Literals {
                function check_u64() public pure returns (uint64) {
                    uint64 x = 5;
                    return x;
                }

                function check_u128() public pure returns (uint128) {
                    uint128 y = 5;
                    return y;
                }
            }
        "#;

        let result = parse_and_generate(source).unwrap();
        let all = format!("{}\n{}", result.lib_rs, result.instructions_rs);
        assert!(
            all.contains("let mut x: u64 = 5;"),
            "expected unsuffixed u64 literal, got:\n{}",
            all
        );
        assert!(
            all.contains("let mut y: u128 = 5;"),
            "expected unsuffixed u128 literal, got:\n{}",
            all
        );
    }
}
