use std::{fs, process::Command};

#[test]
fn new_and_build_litesvm_counter() {
    let dir = std::env::temp_dir().join(format!("solscript-runner-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_solscript"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    };
    run(&[
        "new",
        "demo",
        "--template",
        "counter",
        "--test-runner",
        "litesvm",
    ]);
    run(&["build", "demo/src/main.sol", "--test-runner", "litesvm"]);
    for project in ["demo", "output"] {
        let root = dir.join(project);
        for file in ["Cargo.toml", "src/lib.rs", "tests/litesvm.rs"] {
            assert!(root.join(file).is_file(), "missing {project}/{file}");
        }
        let readme = fs::read_to_string(root.join("README.md")).unwrap();
        assert!(readme.contains("cargo build-sbf && cargo test"));
        assert!(readme.contains("anchor test"));
    }
    run(&["build", "demo/src/main.sol", "-o", "default"]);
    assert!(dir.join("default/tests/program.test.ts").is_file());
    assert!(!dir.join("default/tests/litesvm.rs").exists());
    fs::remove_dir_all(dir).unwrap();
}
