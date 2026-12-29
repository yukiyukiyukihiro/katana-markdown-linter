use super::*;

#[test]
fn ast_linter_coverage_gate_counts_integration_tests() {
    let coverage = read_workspace_file("scripts/ci/coverage.sh");
    let violations = [
        (
            coverage.contains("cargo llvm-cov --no-report --jobs \"$JOBS\" --workspace -q"),
            "scripts/ci/coverage.sh: coverage must run workspace tests, including integration tests",
        ),
        (
            !coverage.contains("--workspace --lib --bins"),
            "scripts/ci/coverage.sh: remove --lib --bins so integration-test coverage is counted",
        ),
        (
            includes_both_suites(&coverage)
                && coverage.contains("cargo llvm-cov clean --workspace")
                && coverage.contains("cargo llvm-cov report --show-missing-lines --fail-uncovered-lines 0 --fail-under-lines 100 --fail-uncovered-functions 0 --fail-under-functions 100")
                && !coverage.contains("--ignore-filename-regex")
                && !coverage.contains("COVERAGE_BASELINE"),
            "Both feature sets must require zero missed lines and functions without exclusions",
        ),
        (
            coverage.contains("Running workspace tests with llvm-cov"),
            "scripts/ci/coverage.sh: status text must describe the actual coverage scope",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, message)| (!ok).then_some(message.to_string()))
    .collect();

    assert_no_violations("coverage-gate-integration-tests", violations);
}

fn includes_both_suites(coverage: &str) -> bool {
    let mut lines = coverage.lines();
    lines.any(|line| line == "measure default")
        && lines.next() == Some("measure all-features --all-features")
}

#[test]
fn coverage_gate_requires_both_suites_with_lf_or_crlf() {
    let script = read_workspace_file("scripts/ci/coverage.sh").replace("\r\n", "\n");
    for source in [script.clone(), script.replace('\n', "\r\n")] {
        assert!(includes_both_suites(&source));
        assert!(!includes_both_suites(&source.replace("--all-features", "")));
    }
}

#[test]
fn ast_linter_github_action_channel_is_wired() {
    let action = read_workspace_file("action.yml");
    let release_just = read_workspace_file("just/release.just");
    let workflow = read_workspace_file(".github/workflows/test-and-build.yml");
    let preflight = read_workspace_file(".github/workflows/release-preflight.yml");
    let release = release_surface();
    let install = read_workspace_file("scripts/action/install-kml.sh");
    let runner = read_workspace_file("scripts/action/run-kml.sh");
    let required = [
        ("action.yml", &action, "using: composite"),
        ("action.yml", &action, "KML_ACTION_INSTALL_SOURCE"),
        ("action.yml", &action, "scripts/action/install-kml.sh"),
        ("action.yml", &action, "scripts/action/run-kml.sh"),
        (
            "scripts/action/install-kml.sh",
            &install,
            "cargo install katana-markdown-linter",
        ),
        (
            "scripts/action/install-kml.sh",
            &install,
            "cargo install --path",
        ),
        ("scripts/action/install-kml.sh", &install, "kml.exe"),
        (
            "scripts/action/run-kml.sh",
            &runner,
            "append_multiline_args",
        ),
        ("just/release.just", &release_just, "action-smoke:"),
        (
            "just/release.just",
            &release_just,
            "KML_ACTION_INSTALL_SOURCE=path",
        ),
        (
            ".github/workflows/test-and-build.yml",
            &workflow,
            "Run action smoke",
        ),
        (
            ".github/workflows/test-and-build.yml",
            &workflow,
            "branches: [master]",
        ),
        (
            ".github/workflows/release-preflight.yml",
            &preflight,
            "Action smoke",
        ),
        (".github/workflows/release.yml", &release, "Action smoke"),
    ];
    let mut violations: Vec<String> = required
        .iter()
        .filter(|(_, content, required)| !content.contains(*required))
        .map(|(path, _, required)| format!("{path}: missing `{required}`"))
        .collect();

    if workflow.contains("    paths:") || workflow.contains("    paths-ignore:") {
        violations.push("CI must trigger for action.yml and all other changed paths".to_string());
    }

    assert_no_violations("github-action-channel", violations);
}

#[test]
fn coverage_failures_block_ci_and_publication() {
    let checks = read_workspace_file(".github/workflows/test-and-build.yml");
    let editor = read_workspace_file(".github/workflows/editor-publication.yml");
    let release = read_workspace_file("just/release.just");
    let gate = read_workspace_file("scripts/ci/release-coverage.sh");
    let setup = read_workspace_file("just/setup.just");
    let preflight = read_workspace_file(".github/workflows/release-preflight.yml");
    assert!(preflight.contains("just coverage-blocking"));
    assert!(release.contains("release-tag: coverage-blocking"));
    for workflow in [&checks, &editor, &preflight] {
        assert!(workflow.contains("cargo-llvm-cov@0.9.4"));
        assert!(workflow.contains("llvm-tools-preview"));
    }
    assert!(checks.contains("run: just coverage"));
    assert!(!checks.contains("continue-on-error: true"));
    assert!(editor.contains("run: just coverage-blocking"));
    assert!(release.contains("scripts/ci/release-coverage.sh"));
    assert!(setup.contains("init: install-coverage-tool"));
    assert!(setup.contains("cargo install --locked cargo-llvm-cov --version 0.9.4"));
    assert!(gate.contains("just install-coverage-tool"));
    assert!(gate.contains("just coverage-blocking"));
}
