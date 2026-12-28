use super::jsonc::parse_config_text;
use super::types::MarkdownLintConfig;
use crate::Error;
use serde_json::{Map, Value};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

impl MarkdownLintConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(path: &Path) -> Result<Self, Error> {
        match fs::read_to_string(path) {
            Ok(raw) => Self::from_text(&raw),
            Err(err) if err.kind() == ErrorKind::NotFound && absent(path)? => Ok(Self::default()),
            Err(err) => Err(read_error(path, err)),
        }
    }

    /// Read an explicit or previously discovered file, including any I/O error.
    pub fn load_required(path: &Path) -> Result<Self, Error> {
        let raw = fs::read_to_string(path).map_err(|err| read_error(path, err))?;
        Self::from_text(&raw)
    }

    fn from_text(raw: &str) -> Result<Self, Error> {
        Ok(Self {
            raw: parse_config_text(raw)?,
        })
    }

    pub fn create_default_file(path: &Path) -> Result<Self, Error> {
        let file = match fs::File::create_new(path) {
            Ok(file) => file,
            Err(err) if err.kind() == ErrorKind::AlreadyExists => return Self::load_required(path),
            Err(err) => return Err(Error::new(format!("failed to create config: {err}"))),
        };
        let config = Self::default();
        config.write_to(std::io::BufWriter::new(file))?;
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<(), Error> {
        let file = fs::File::create(path)
            .map_err(|err| Error::new(format!("failed to write config: {err}")))?;
        self.write_to(std::io::BufWriter::new(file))
    }

    fn write_to(&self, mut writer: impl Write) -> Result<(), Error> {
        serde_json::to_writer_pretty(&mut writer, &self.raw)
            .map_err(|err| Error::new(format!("failed to write config: {err}")))?;
        writer
            .flush()
            .map_err(|err| Error::new(format!("failed to flush config: {err}")))
    }

    pub fn create_default() -> Self {
        Self::default()
    }

    pub fn set_rule_enabled(&mut self, rule_id: &str, enabled: bool) {
        if let Some(obj) = self.raw.as_object_mut() {
            obj.insert(rule_id.to_string(), Value::Bool(enabled));
        }
    }

    pub fn set_rule_property(&mut self, rule_id: &str, prop_key: &str, value: Value) {
        if let Some(obj) = self.raw.as_object_mut() {
            let entry = obj
                .entry(rule_id)
                .or_insert_with(|| Value::Object(Map::new()));
            if !entry.is_object() {
                *entry = Value::Object(Map::new());
            }
            entry[prop_key] = value;
        }
    }

    pub fn get_rule_property(&self, rule_id: &str, prop_key: &str) -> Option<&Value> {
        self.raw
            .get(rule_id)
            .and_then(|value| value.as_object())
            .and_then(|obj| obj.get(prop_key))
    }
}

fn read_error(path: &Path, error: std::io::Error) -> Error {
    Error::new(format!(
        "failed to read config: {}: {error}",
        path.display()
    ))
}

fn absent(path: &Path) -> Result<bool, Error> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(true),
        Err(err) => Err(read_error(path, err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_outputs_report_write_and_flush_errors() {
        let input = tempfile::NamedTempFile::new().unwrap();
        let readonly = || fs::File::open(input.path()).unwrap();
        let config = MarkdownLintConfig::default();
        let write = config
            .write_to(std::io::BufWriter::with_capacity(1, readonly()))
            .unwrap_err();
        assert!(write.to_string().contains("failed to write config"));
        let flush = config
            .write_to(std::io::BufWriter::new(readonly()))
            .unwrap_err();
        assert!(flush.to_string().contains("failed to flush config"));
    }

    #[test]
    fn invalid_paths_cannot_be_treated_as_missing_configs() {
        let path = Path::new("bad\0name");
        assert!(absent(path).is_err());
        assert!(crate::ConfigLoader::load_effective_config(path, Some(path))
            .err()
            .unwrap()
            .contains("cannot inspect config"));
    }
}
