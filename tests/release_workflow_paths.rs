use std::path::PathBuf;

#[test]
fn release_workflow_reaches_split_actions_and_binary_workflow() {
    let release = read(".github/workflows/release.yml");
    let binaries = read(".github/workflows/release-binaries.yml");
    for action in [
        "release-tools",
        "release-sign",
        "release-quality",
        "release-assets",
        "release-homebrew",
        "release-registries",
        "release-crate",
        "release-npm",
        "release-pypi",
    ] {
        assert!(release.contains(&format!("./.github/actions/{action}")));
    }
    assert!(release.contains("./.github/workflows/release-binaries.yml"));
    assert!(binaries.contains("target: x86_64-unknown-linux-gnu"));
    assert!(binaries.contains("target: x86_64-pc-windows-msvc"));
    assert!(!binaries.contains("macos-15-intel"));
}

#[test]
fn release_workflow_uses_local_arm_evidence_and_all_binary_assets() {
    let release = read(".github/workflows/release.yml");
    let assets = read(".github/actions/release-assets/action.yml");
    let ci = read(".github/workflows/test-and-build.yml");
    assert!(release.contains("scripts/ci/mac_evidence.py download"));
    assert!(assets.contains("scripts/ci/mac_evidence.py verify-assets"));
    assert!(assets.contains("-ne 18"));
    assert!(ci.contains("Test and Build (macos-latest)"));
    assert!(ci.contains("runs-on: ubuntu-latest"));
    assert!(ci.contains("python3 -B scripts/ci/mac_evidence.py verify"));
}

fn read(path: &str) -> String {
    std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path))
        .expect("workflow file should be readable")
}
