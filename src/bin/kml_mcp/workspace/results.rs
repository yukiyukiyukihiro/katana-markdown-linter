use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct FileLint {
    pub(crate) path: PathBuf,
    pub(crate) diagnostics: Vec<katana_markdown_linter::LintResult>,
}

#[derive(Debug)]
pub(crate) struct DirectoryLint {
    pub(crate) files: Vec<FileLint>,
    pub(crate) errors: Vec<FileError>,
}

#[derive(Debug)]
pub(crate) struct FileError {
    pub(crate) path: PathBuf,
    pub(crate) message: String,
}

#[derive(Debug)]
pub(crate) struct FileFixPreview {
    pub(crate) path: PathBuf,
    pub(crate) changed: bool,
    pub(crate) applied_fixes: usize,
    pub(crate) diff: String,
    pub(crate) remaining: Vec<katana_markdown_linter::LintResult>,
    pub(super) fixed_content: String,
}

#[derive(Debug)]
pub(crate) struct FileFixApply {
    pub(crate) path: PathBuf,
    pub(crate) changed: bool,
    pub(crate) applied_fixes: usize,
    pub(crate) remaining: Vec<katana_markdown_linter::LintResult>,
}
