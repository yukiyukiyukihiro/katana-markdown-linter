use super::read_workspace_file;

pub fn release_surface() -> String {
    let root = read_workspace_file(".github/workflows/release.yml");
    let mut lines = Vec::new();
    for line in root.lines() {
        lines.push(line.to_owned());
        let Some((_, path)) = line.split_once("uses: ./.github/") else {
            continue;
        };
        let suffix = if path.starts_with("actions/") {
            "/action.yml"
        } else {
            ""
        };
        let child = read_workspace_file(&format!(".github/{path}{suffix}"));
        lines.push(child);
    }
    lines.join("\n")
}
