use katana_markdown_linter::cli::{Cli, CliWorkflow, Command};
use std::fs;

#[test]
fn workflow_covers_batch_glob_and_format_paths() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let dir = dir.path();
    for index in 0..20 {
        fs::write(dir.join(format!("{index}.md")), "#Title\n").expect("markdown");
    }
    let pattern = dir.join("*.md").display().to_string();
    let exit = CliWorkflow::run(Cli {
        command: Command::Check,
        inputs: vec![pattern],
        ..Cli::default()
    })
    .expect("batch check");
    assert_eq!(exit, 1);
    let file = dir.join("format.md");
    fs::write(&file, "# Title\n\n\n").expect("markdown");
    let formatted = CliWorkflow::run(Cli {
        command: Command::Fmt,
        inputs: vec![file.display().to_string()],
        ..Cli::default()
    })
    .expect("format");
    assert_eq!(formatted, 0);
    assert_eq!(
        fs::read_to_string(&file).expect("formatted file"),
        "# Title\n"
    );
    let glob = CliWorkflow::run(Cli {
        command: Command::Check,
        inputs: vec!["[".into()],
        ..Cli::default()
    })
    .expect("glob error report");
    assert_eq!(glob, 2);
}
