#[path = "workspace/results.rs"]
mod results;
pub(crate) use results::{DirectoryLint, FileError, FileFixApply, FileFixPreview, FileLint};
#[path = "workspace/diff.rs"]
mod diff;
#[path = "workspace/path.rs"]
mod path;
#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;
#[path = "workspace/walk.rs"]
mod walk;

use diff::unified_line_diff;
use katana_markdown_linter::{LintOptions, MarkdownLintConfig, MarkdownLinter};
use path::{clean_relative_path, read_markdown_file, reject_symlink_components};
use std::path::{Path, PathBuf};
use walk::collect_markdown_files;

#[derive(Debug, Clone)]
pub(crate) struct Workspace {
    root: PathBuf,
    pub(crate) checks: katana_markdown_linter::LintSession,
}

impl Workspace {
    pub(crate) fn current() -> Result<Self, String> {
        let root = std::env::current_dir().map_err(crate::shared::error_message)?;
        Self::new(root)
    }

    pub(crate) fn new(root: PathBuf) -> Result<Self, String> {
        let root = root
            .canonicalize()
            .map_err(|error| format!("failed to resolve workspace root: {error}"))?;
        Ok(Self {
            root,
            checks: Default::default(),
        })
    }

    pub(crate) fn resolve_existing(&self, relative_path: &str) -> Result<PathBuf, String> {
        let clean = clean_relative_path(relative_path)?;
        let path = self.root.join(&clean);
        reject_symlink_components(&self.root, &clean)?;
        if !path.try_exists().map_err(crate::shared::error_message)? {
            return Err(format!("workspace path does not exist: {relative_path}"));
        }
        Ok(path)
    }

    pub(crate) fn display_relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string()
    }

    pub(crate) fn lint_file(
        &self,
        relative_path: &str,
        config_path: Option<&str>,
    ) -> Result<FileLint, String> {
        let path = self.resolve_existing(relative_path)?;
        let content = read_markdown_file(&path)?;
        let options = self.load_options(config_path)?;
        let diagnostics = self
            .checks
            .lint(&content, &options)
            .map_err(crate::shared::error_message)?;
        Ok(FileLint { path, diagnostics })
    }

    pub(crate) fn lint_directory(
        &self,
        relative_path: &str,
        config_path: Option<&str>,
        respect_gitignore: bool,
    ) -> Result<DirectoryLint, String> {
        let directory = self.resolve_existing(relative_path)?;
        if !directory.is_dir() {
            return Err(format!("{relative_path} is not a directory"));
        }

        let options = self.load_options(config_path)?;
        let mut files = Vec::new();
        let mut errors = Vec::new();
        for path in collect_markdown_files(&directory, respect_gitignore)? {
            match read_markdown_file(&path).and_then(|content| {
                self.checks
                    .lint(&content, &options)
                    .map_err(crate::shared::error_message)
            }) {
                Ok(diagnostics) => files.push(FileLint { path, diagnostics }),
                Err(message) => errors.push(FileError { path, message }),
            }
        }
        Ok(DirectoryLint { files, errors })
    }

    pub(crate) fn preview_fix(
        &self,
        relative_path: &str,
        config_path: Option<&str>,
    ) -> Result<FileFixPreview, String> {
        let path = self.resolve_existing(relative_path)?;
        let content = read_markdown_file(&path)?;
        let options = self.load_options(config_path)?;
        let fixed =
            MarkdownLinter::fix(&content, &options).map_err(crate::shared::error_message)?;
        let remaining =
            MarkdownLinter::lint(&fixed.content, &options).map_err(crate::shared::error_message)?;
        Ok(FileFixPreview {
            path,
            diff: unified_line_diff(&content, &fixed.content),
            changed: content != fixed.content,
            applied_fixes: fixed.applied_fixes,
            remaining,
            fixed_content: fixed.content,
        })
    }

    pub(crate) fn apply_fix(
        &self,
        relative_path: &str,
        config_path: Option<&str>,
    ) -> Result<FileFixApply, String> {
        Self::write_preview(self.preview_fix(relative_path, config_path)?)
    }

    fn write_preview(preview: FileFixPreview) -> Result<FileFixApply, String> {
        if preview.changed {
            std::fs::write(&preview.path, &preview.fixed_content)
                .map_err(|error| format!("failed to write fixed file: {error}"))?;
        }
        Ok(FileFixApply {
            path: preview.path,
            changed: preview.changed,
            applied_fixes: preview.applied_fixes,
            remaining: preview.remaining,
        })
    }

    fn load_options(&self, config_path: Option<&str>) -> Result<LintOptions, String> {
        let path = match config_path {
            Some(name) => Some(self.resolve_existing(name)?),
            None => self.default_config_path()?,
        };
        let config = match path {
            Some(path) => {
                MarkdownLintConfig::load_required(&path).map_err(crate::shared::error_message)?
            }
            None => MarkdownLintConfig::default(),
        };
        config.validated_lint_options()
    }

    fn default_config_path(&self) -> Result<Option<PathBuf>, String> {
        for name in [".markdownlint.json", ".markdownlint.jsonc"] {
            reject_symlink_components(&self.root, Path::new(name))?;
            let path = self.root.join(name);
            if path.try_exists().map_err(crate::shared::error_message)? {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
}
