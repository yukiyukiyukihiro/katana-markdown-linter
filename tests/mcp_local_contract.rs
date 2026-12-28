#![cfg(feature = "mcp")]

use std::process::Command;

#[test]
fn local_stdio_smoke_uses_built_binary() {
    let binary = std::path::Path::new(env!("CARGO_BIN_EXE_kml-mcp"));
    assert!(binary.is_file(), "kml-mcp binary must be built by cargo");
    let output = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .arg("scripts/ci/mcp-stdio-smoke.py")
        .arg("--bin")
        .arg(binary)
        .output()
        .expect("stdio smoke script should start");
    assert!(
        output.status.success(),
        "stdio smoke failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("MCP stdio smoke passed"));
}

#[test]
fn workspace_root_needs_a_value_and_an_existing_path() {
    let dir = tempfile::tempdir().unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kml-mcp"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap()
    };
    for (args, expected) in [
        (vec!["--workspace-root"], "requires a path"),
        (
            vec!["--workspace-root", "absent"],
            "failed to resolve workspace root",
        ),
    ] {
        let result = invoke(&args);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(expected));
    }
}

#[test]
fn workspace_root_is_resolved_after_unrelated_arguments() {
    let root = tempfile::tempdir().unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_kml-mcp"))
        .args(["--", "--workspace-root", "missing"])
        .current_dir(root.path())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("failed to resolve workspace root"));
}
