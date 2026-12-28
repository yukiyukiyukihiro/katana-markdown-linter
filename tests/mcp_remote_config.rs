#![cfg(feature = "mcp-remote")]

use std::net::TcpListener;
use std::process::Command;

fn run(vars: &[(&str, &str)]) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kml-mcp-remote"));
    for name in [
        "KML_MCP_REMOTE_ADDR",
        "KML_MCP_REMOTE_ENDPOINT",
        "KML_MCP_REMOTE_TOKEN",
        "KML_MCP_REMOTE_ALLOW_ANONYMOUS_READ",
        "KML_MCP_REMOTE_MAX_BODY_BYTES",
        "KML_MCP_REMOTE_TIMEOUT_MS",
        "KML_MCP_REMOTE_MAX_CONCURRENCY",
        "KML_MCP_REMOTE_ALLOWED_HOSTS",
    ] {
        command.env_remove(name);
    }
    command.env_remove("RUST_LOG");
    for (name, value) in vars {
        command.env(name, value);
    }
    command.output().expect("remote binary should finish")
}

fn error(name: &str, value: &str, expected: &str) {
    let output = if name == "KML_MCP_REMOTE_TOKEN" || name == "KML_MCP_REMOTE_ALLOW_ANONYMOUS_READ"
    {
        run(&[(name, value)])
    } else {
        run(&[("KML_MCP_REMOTE_TOKEN", "test-token-only"), (name, value)])
    };
    assert!(!output.status.success(), "invalid configuration must fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(expected),
        "{stderr} does not contain {expected}"
    );
}

#[test]
fn rejects_invalid_address_endpoint_auth_and_limits() {
    error(
        "KML_MCP_REMOTE_ADDR",
        "not-an-address",
        "invalid KML_MCP_REMOTE_ADDR",
    );
    error("KML_MCP_REMOTE_ENDPOINT", "mcp", "must start with");
    error("KML_MCP_REMOTE_TOKEN", "", "must not be empty");
    error("KML_MCP_REMOTE_MAX_BODY_BYTES", "0", "greater than zero");
    error("KML_MCP_REMOTE_TIMEOUT_MS", "0", "greater than zero");
    error("KML_MCP_REMOTE_MAX_CONCURRENCY", "0", "greater than zero");
    error("KML_MCP_REMOTE_ALLOWED_HOSTS", " , ", "at least one host");
}

#[test]
fn rejects_invalid_booleans_and_missing_auth() {
    let output = run(&[]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("TOKEN is required"));
    error(
        "KML_MCP_REMOTE_ALLOW_ANONYMOUS_READ",
        "maybe",
        "must be true or false",
    );
    let false_read = run(&[("KML_MCP_REMOTE_ALLOW_ANONYMOUS_READ", "false")]);
    assert!(String::from_utf8_lossy(&false_read.stderr).contains("TOKEN is required"));
    error(
        "KML_MCP_REMOTE_MAX_BODY_BYTES",
        "oops",
        "invalid KML_MCP_REMOTE_MAX_BODY_BYTES",
    );
    error(
        "KML_MCP_REMOTE_TIMEOUT_MS",
        "oops",
        "invalid KML_MCP_REMOTE_TIMEOUT_MS",
    );
}

#[test]
fn accepts_all_supported_settings_until_bind() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("reserve port");
    let port = listener.local_addr().expect("port").port().to_string();
    let output = run(&[
        ("KML_MCP_REMOTE_ADDR", &format!("127.0.0.1:{port}")),
        ("KML_MCP_REMOTE_ENDPOINT", "/api/mcp"),
        ("KML_MCP_REMOTE_TOKEN", "test-token-only"),
        ("KML_MCP_REMOTE_MAX_BODY_BYTES", "2048"),
        ("KML_MCP_REMOTE_TIMEOUT_MS", "100"),
        ("KML_MCP_REMOTE_MAX_CONCURRENCY", "2"),
        ("KML_MCP_REMOTE_ALLOWED_HOSTS", "localhost, 127.0.0.1"),
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("AddrInUse"));
}

#[test]
fn accepts_anonymous_read_boolean_until_bind() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("reserve port");
    let port = listener.local_addr().expect("port").port().to_string();
    let output = run(&[
        ("KML_MCP_REMOTE_ADDR", &format!("127.0.0.1:{port}")),
        ("KML_MCP_REMOTE_ALLOW_ANONYMOUS_READ", "YES"),
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("AddrInUse"));
}

#[cfg(unix)]
#[test]
fn rejects_non_utf8_environment_values() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let mut command = Command::new(env!("CARGO_BIN_EXE_kml-mcp-remote"));
    for name in [
        "KML_MCP_REMOTE_ADDR",
        "KML_MCP_REMOTE_ENDPOINT",
        "KML_MCP_REMOTE_TOKEN",
        "KML_MCP_REMOTE_ALLOW_ANONYMOUS_READ",
        "KML_MCP_REMOTE_MAX_BODY_BYTES",
        "KML_MCP_REMOTE_TIMEOUT_MS",
        "KML_MCP_REMOTE_MAX_CONCURRENCY",
        "KML_MCP_REMOTE_ALLOWED_HOSTS",
    ] {
        command.env_remove(name);
    }
    command.arg("unused");
    command.env("KML_MCP_REMOTE_TOKEN", "token");
    command.env("KML_MCP_REMOTE_ENDPOINT", "/mcp");
    command.env("KML_MCP_REMOTE_ADDR", "127.0.0.1:0");
    command.env("KML_MCP_REMOTE_ALLOWED_HOSTS", "localhost");
    command.env(
        "KML_MCP_REMOTE_MAX_BODY_BYTES",
        OsString::from_vec(vec![0xff]),
    );
    let output = command.output().expect("remote binary should finish");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("must be UTF-8"));
}
