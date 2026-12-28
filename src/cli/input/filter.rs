use super::super::args::Cli;
use glob::Pattern;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum InputExpandError {
    Filesystem(String),
    Glob(String),
}

impl InputExpandError {
    pub(super) fn glob(error: impl std::fmt::Display) -> Self {
        Self::Glob(error.to_string())
    }
}

pub(super) fn filter_paths(
    paths: Vec<PathBuf>,
    cli: &Cli,
    explicit: bool,
) -> Result<Vec<PathBuf>, InputExpandError> {
    if cli.include.is_empty() && cli.exclude.is_empty() {
        return Ok(paths);
    }
    let includes = compile_patterns(&cli.include)?;
    let excludes = compile_patterns(&cli.exclude)?;
    Ok(paths
        .into_iter()
        .filter(|path| {
            let text = path.to_string_lossy();
            let included =
                includes.is_empty() || includes.iter().any(|pattern| pattern.matches(&text));
            let excluded = excludes.iter().any(|pattern| pattern.matches(&text));
            included && (!excluded || (explicit && !cli.force_exclude))
        })
        .collect())
}

fn compile_patterns(patterns: &[String]) -> Result<Vec<Pattern>, InputExpandError> {
    patterns
        .iter()
        .map(|pattern| Pattern::new(pattern).map_err(InputExpandError::glob))
        .collect()
}
