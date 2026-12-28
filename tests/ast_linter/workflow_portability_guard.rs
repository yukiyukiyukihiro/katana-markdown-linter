#[path = "workflow_portability_guard/delivery.rs"]
mod delivery;

#[test]
fn ci_workflows_keep_windows_and_cache_strategy_explicit() {
    let guard = WorkflowPortabilityGuard::new();

    super::assert_no_violations("workflow-portability", guard.violations());
}

struct WorkflowPortabilityGuard {
    ci: String,
    attributes: String,
    dependabot: String,
    preflight: String,
    release: String,
    release_binaries: String,
    homebrew_formula: String,
    homebrew_tap_updater: String,
    release_verifier: String,
}

impl WorkflowPortabilityGuard {
    fn new() -> Self {
        Self {
            ci: read_workspace_file(".github/workflows/test-and-build.yml"),
            attributes: read_workspace_file(".gitattributes"),
            dependabot: read_workspace_file(".github/dependabot.yml"),
            preflight: read_workspace_file(".github/workflows/release-preflight.yml"),
            release: super::release_surface(),
            release_binaries: read_workspace_file(".github/workflows/release-binaries.yml"),
            homebrew_formula: read_workspace_file("scripts/release/homebrew_formula.py"),
            homebrew_tap_updater: read_workspace_file("scripts/release/update_homebrew_tap.py"),
            release_verifier: read_release_verifier_surface(),
        }
    }

    fn violations(&self) -> Vec<String> {
        let mut violations = Vec::new();
        self.require_ci_windows_matrix(&mut violations);
        self.require_cross_platform_commands(&mut violations);
        self.require_windows_line_ending_guard(&mut violations);
        self.require_unified_rust_cache(&mut violations);
        self.require_homebrew_tap_update(&mut violations);
        self.require_dependency_update_bot(&mut violations);
        self.require_pinned_artifact_actions(&mut violations);
        violations
    }

    fn require_ci_windows_matrix(&self, violations: &mut Vec<String>) {
        for platform in ["windows-latest", "ubuntu-latest"] {
            require_contains(
                violations,
                ".github/workflows/test-and-build.yml",
                &self.ci,
                platform,
            );
        }
        require_absent(
            violations,
            ".github/workflows/test-and-build.yml",
            &self.ci,
            "matrix.os == 'macos-latest'",
        );
        for required in [
            "Test and Build (macos-latest)",
            "runs-on: ubuntu-latest",
            "python3 -B scripts/ci/mac_evidence.py verify",
        ] {
            require_contains(
                violations,
                ".github/workflows/test-and-build.yml",
                &self.ci,
                required,
            );
        }
        for required in [
            "target: x86_64-unknown-linux-gnu",
            "target: x86_64-pc-windows-msvc",
        ] {
            require_contains(
                violations,
                ".github/workflows/release-binaries.yml",
                &self.release_binaries,
                required,
            );
        }
        require_absent(
            violations,
            ".github/workflows/release-binaries.yml",
            &self.release_binaries,
            "macos-15-intel",
        );
        require_contains(
            violations,
            ".github/workflows/test-and-build.yml",
            &self.ci,
            "Run Windows workspace test",
        );
    }

    fn require_cross_platform_commands(&self, violations: &mut Vec<String>) {
        for required in [
            "cargo check --workspace --locked",
            "cargo test --workspace --locked",
            "cargo fmt --all -- --check",
            "if: steps.scope.outputs.kind != 'docs' && (matrix.os == 'windows-latest')",
            "if: steps.scope.outputs.kind != 'docs' && (matrix.os != 'windows-latest')",
        ] {
            require_contains(
                violations,
                ".github/workflows/test-and-build.yml",
                &self.ci,
                required,
            );
        }
    }

    fn require_windows_line_ending_guard(&self, violations: &mut Vec<String>) {
        require_contains(
            violations,
            ".gitattributes",
            &self.attributes,
            "*.rs text eol=lf",
        );
    }

    fn require_unified_rust_cache(&self, violations: &mut Vec<String>) {
        require_absent(
            violations,
            ".github/workflows/test-and-build.yml",
            &self.ci,
            "actions/cache",
        );
        for (path, content, shared_key) in [
            (
                ".github/workflows/test-and-build.yml",
                &self.ci,
                "ci-${{ matrix.os }}-stable-default",
            ),
            (
                ".github/workflows/release-preflight.yml",
                &self.preflight,
                "release-preflight-ubuntu-stable-all-features",
            ),
            (
                ".github/workflows/release.yml",
                &self.release,
                "release-ubuntu-stable-publish",
            ),
        ] {
            require_contains(
                violations,
                path,
                content,
                "uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3",
            );
            require_contains(violations, path, content, "shared-key:");
            require_contains(violations, path, content, shared_key);
        }
    }
}

fn require_contains(violations: &mut Vec<String>, path: &str, content: &str, required: &str) {
    if !content.contains(required) {
        violations.push(format!("{path}: missing `{required}`"));
    }
}

fn require_absent(violations: &mut Vec<String>, path: &str, content: &str, forbidden: &str) {
    if content.contains(forbidden) {
        violations.push(format!("{path}: remove `{forbidden}`"));
    }
}

fn read_workspace_file(path: &str) -> String {
    std::fs::read_to_string(super::workspace_root().join(path))
        .expect("workspace file should be readable")
}

fn read_release_verifier_surface() -> String {
    [
        read_workspace_file("scripts/release/verify-release-published.sh"),
        read_workspace_file("scripts/release/verify-release-common.sh"),
        read_workspace_file("scripts/release/verify-release-assets.sh"),
        read_workspace_file("scripts/release/verify-release-registries.sh"),
        read_workspace_file("scripts/release/verify-release-homebrew.sh"),
    ]
    .join("\n")
}
