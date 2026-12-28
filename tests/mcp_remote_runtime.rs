#![cfg(feature = "mcp-remote")]

use std::process::Command;
const SERVER: &str = env!("CARGO_BIN_EXE_kml-mcp-remote");

#[test]
fn remote_mcp_speaks_http_and_honors_the_request_deadline() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut cmd = Command::new(python);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("KML_MCP_REMOTE_") {
            cmd.env_remove(name);
        }
    }
    let output = cmd
        .args([
            "scripts/ci/mcp-remote-smoke.py",
            "--check-deadline",
            "--bin",
            SERVER,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
