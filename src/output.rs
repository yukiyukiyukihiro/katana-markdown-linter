use serde::Serialize;

pub(crate) struct Output;
impl Output {
    pub(crate) fn error_message(error: impl std::fmt::Display) -> String {
        error.to_string()
    }

    pub(crate) fn pretty_json(value: &impl Serialize) -> Result<String, String> {
        serde_json::to_string_pretty(value).map_err(Self::error_message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialization_failure_reports_invalid_object_keys() {
        let unsupported = std::collections::BTreeMap::from([((1, 2), "value")]);
        let message = Output::pretty_json(&unsupported).unwrap_err();
        assert!(message.contains("key must be a string"));
    }
}
