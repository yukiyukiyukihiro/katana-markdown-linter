use crate::rules::markdown::RulePropertyType;
use std::collections::BTreeMap;

pub(super) fn local_rule_map() -> BTreeMap<&'static str, crate::rules::markdown::OfficialRuleMeta> {
    let mut map = crate::rules::markdown::MarkdownLinterOps::user_configurable_rule_meta_map()
        .iter()
        .map(|(&code, meta)| (code, meta.clone()))
        .collect();
    for meta in local_metadata_stubs()
        .into_iter()
        .filter_map(|rule| rule.official_meta())
    {
        merge_metadata(&mut map, meta);
    }
    map
}

fn merge_metadata(
    map: &mut BTreeMap<&'static str, crate::rules::markdown::OfficialRuleMeta>,
    meta: crate::rules::markdown::OfficialRuleMeta,
) {
    if map
        .get(meta.code)
        .is_none_or(|current| meta.properties.len() > current.properties.len())
    {
        map.insert(meta.code, meta);
    }
}

fn local_metadata_stubs() -> Vec<Box<dyn crate::rules::markdown::MarkdownRule>> {
    let mut rules = structure_metadata_stubs();
    rules.extend(content_metadata_stubs());
    rules.extend(link_metadata_stubs());
    rules
}

fn structure_metadata_stubs() -> Vec<Box<dyn crate::rules::markdown::MarkdownRule>> {
    use crate::rules::markdown::stubs::*;
    vec![
        Box::new(RuleMD001),
        Box::new(RuleMD003),
        Box::new(RuleMD004),
        Box::new(RuleMD005),
        Box::new(RuleMD007),
        Box::new(RuleMD022),
        Box::new(RuleMD023),
        Box::new(RuleMD024),
        Box::new(RuleMD025),
        Box::new(RuleMD026),
        Box::new(RuleMD027),
        Box::new(RuleMD028),
        Box::new(RuleMD029),
        Box::new(RuleMD030),
        Box::new(RuleMD031),
        Box::new(RuleMD032),
        Box::new(RuleMD041),
        Box::new(RuleMD043),
    ]
}

fn content_metadata_stubs() -> Vec<Box<dyn crate::rules::markdown::MarkdownRule>> {
    use crate::rules::markdown::stubs::*;
    vec![
        Box::new(RuleMD011),
        Box::new(RuleMD012),
        Box::new(RuleMD013),
        Box::new(RuleMD014),
        Box::new(RuleMD020),
        Box::new(RuleMD021),
        Box::new(RuleMD033),
        Box::new(RuleMD034),
        Box::new(RuleMD035),
        Box::new(RuleMD036),
        Box::new(RuleMD040),
        Box::new(RuleMD044),
        Box::new(RuleMD046),
        Box::new(RuleMD047),
        Box::new(RuleMD048),
        Box::new(RuleMD049),
        Box::new(RuleMD050),
        Box::new(RuleMD055),
        Box::new(RuleMD056),
        Box::new(RuleMD058),
        Box::new(RuleMD060),
    ]
}

fn link_metadata_stubs() -> Vec<Box<dyn crate::rules::markdown::MarkdownRule>> {
    use crate::rules::markdown::stubs::*;
    vec![
        Box::new(RuleMD042),
        Box::new(RuleMD045),
        Box::new(RuleMD051),
        Box::new(RuleMD052),
        Box::new(RuleMD053),
        Box::new(RuleMD054),
        Box::new(RuleMD059),
    ]
}

pub(super) fn property_type_name(prop_type: RulePropertyType) -> &'static str {
    match prop_type {
        RulePropertyType::Boolean => "boolean",
        RulePropertyType::Number => "integer",
        RulePropertyType::NumberOrNumberArray => "integer|integer[]",
        RulePropertyType::String => "string",
        RulePropertyType::StringArray => "array",
        RulePropertyType::Enum(_) => "string",
    }
}

pub(super) fn normalize_default(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .replace(' ', "")
        .replace("\\\"", "\"")
}

pub(super) fn normalize_summary(value: &str) -> String {
    value.trim().trim_end_matches('.').to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_complete_metadata_fills_gaps_without_losing_properties() {
        let full = crate::rules::markdown::MarkdownLinterOps::user_configurable_rule_meta_map()
            ["MD013"]
            .clone();
        let mut partial = full.clone();
        partial.properties = &[];
        let mut map = BTreeMap::new();
        merge_metadata(&mut map, partial.clone());
        assert!(map["MD013"].properties.is_empty());
        merge_metadata(&mut map, full.clone());
        merge_metadata(&mut map, partial);
        assert!(!full.properties.is_empty());
        assert_eq!(map["MD013"].properties.len(), full.properties.len());
    }
}
