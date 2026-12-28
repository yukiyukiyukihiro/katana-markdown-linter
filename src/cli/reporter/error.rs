use super::super::input::InputExpandError;
use crate::i18n::{Locale, MessageParams};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct CliError {
    pub(crate) kind: &'static str,
    pub(crate) path: Option<String>,
    pub(crate) message: String,
    pub(crate) message_id: String,
    pub(crate) message_params: MessageParams,
}

impl CliError {
    pub(in crate::cli) fn filesystem(path: &Path, err: impl std::fmt::Display) -> Self {
        let message = err.to_string();
        Self {
            kind: "filesystem",
            path: Some(path.display().to_string()),
            message_params: message_params(&message),
            message,
            message_id: "filesystem.error".to_string(),
        }
    }

    pub(in crate::cli) fn filesystem_message(message: String) -> Self {
        Self {
            kind: "filesystem",
            path: None,
            message_params: message_params(&message),
            message,
            message_id: "filesystem.error".to_string(),
        }
    }

    pub(in crate::cli) fn glob(message: String) -> Self {
        Self {
            kind: "glob",
            path: None,
            message_params: message_params(&message),
            message,
            message_id: "glob.error".to_string(),
        }
    }

    pub(in crate::cli) fn config(path: &Path, message: String) -> Self {
        Self {
            kind: "config",
            path: Some(path.display().to_string()),
            message_params: message_params(&message),
            message,
            message_id: "config.error".to_string(),
        }
    }

    pub(in crate::cli) fn config_validation(path: &Path, error: crate::ConfigError) -> Self {
        Self {
            kind: "config",
            path: Some(path.display().to_string()),
            message_params: error.message_params(),
            message: error.to_string(),
            message_id: error.message_id().to_string(),
        }
    }

    pub(in crate::cli) fn rule(path: &Path, message: String) -> Self {
        Self {
            kind: "rule",
            path: Some(path.display().to_string()),
            message_params: message_params(&message),
            message,
            message_id: "rule.error".to_string(),
        }
    }

    pub(in crate::cli) fn from_input_expand_error(error: InputExpandError) -> Self {
        match error {
            InputExpandError::Filesystem(message) => Self::filesystem_message(message),
            InputExpandError::Glob(message) => Self::glob(message),
        }
    }

    pub(in crate::cli) fn localized_message(&self, locale: Locale) -> String {
        crate::i18n::MessageCatalog::render_message(
            locale,
            self.message_id.as_str(),
            &self.message_params,
            self.message.as_str(),
        )
    }
}

fn message_params(message: &str) -> MessageParams {
    let mut params = MessageParams::new();
    params.insert("message".to_string(), message.to_string());
    params
}

#[cfg(test)]
mod coverage_tests {
    use super::*;

    #[test]
    fn constructors_keep_kind_path_and_localized_message() {
        let path = Path::new("notes.md");
        let cases = [
            CliError::filesystem(path, "disk"),
            CliError::filesystem_message("io".into()),
            CliError::glob("pattern".into()),
            CliError::config(path, "bad config".into()),
            CliError::rule(path, "bad rule".into()),
        ];
        assert_eq!(cases[0].path.as_deref(), Some("notes.md"));
        assert_eq!(cases[1].path, None);
        assert_eq!(cases[2].message_id, "glob.error");
        assert_eq!(cases[3].kind, "config");
        assert!(cases[4].localized_message(Locale::En).contains("bad rule"));
        assert!(cases[0].message_params.contains_key("message"));
    }

    #[test]
    fn input_errors_map_to_matching_cli_error() {
        let fs = CliError::from_input_expand_error(InputExpandError::Filesystem("fs".into()));
        let glob = CliError::from_input_expand_error(InputExpandError::Glob("glob".into()));
        assert_eq!(fs.message_id, "filesystem.error");
        assert_eq!(glob.message_id, "glob.error");
    }
}
