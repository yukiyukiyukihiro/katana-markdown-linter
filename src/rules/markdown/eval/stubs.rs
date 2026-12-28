use crate::rules::markdown::stubs::*;
use crate::rules::markdown::MarkdownRule;

type RuleFactory = fn() -> Box<dyn MarkdownRule>;

const STUB_RULES: &[RuleFactory] = &[
    || Box::new(RuleMD001),
    || Box::new(RuleMD003),
    || Box::new(RuleMD004),
    || Box::new(RuleMD011),
    || Box::new(RuleMD012),
    || Box::new(RuleMD013),
    || Box::new(RuleMD014),
    || Box::new(RuleMD020),
    || Box::new(RuleMD021),
    || Box::new(RuleMD022),
    || Box::new(RuleMD023),
    || Box::new(RuleMD024),
    || Box::new(RuleMD025),
    || Box::new(RuleMD026),
    || Box::new(RuleMD027),
    || Box::new(RuleMD028),
    || Box::new(RuleMD029),
    || Box::new(RuleMD030),
    || Box::new(RuleMD031),
    || Box::new(RuleMD032),
    || Box::new(RuleMD033),
    || Box::new(RuleMD034),
    || Box::new(RuleMD035),
    || Box::new(RuleMD036),
    || Box::new(RuleMD040),
    || Box::new(RuleMD041),
    || Box::new(RuleMD042),
    || Box::new(RuleMD043),
    || Box::new(RuleMD044),
    || Box::new(RuleMD045),
    || Box::new(RuleMD046),
    || Box::new(RuleMD047),
    || Box::new(RuleMD048),
    || Box::new(RuleMD049),
    || Box::new(RuleMD050),
    || Box::new(RuleMD051),
    || Box::new(RuleMD052),
    || Box::new(RuleMD053),
    || Box::new(RuleMD054),
    || Box::new(RuleMD055),
];

pub(super) fn build_user_configurable_rules() -> Vec<Box<dyn MarkdownRule>> {
    register_fallbacks(super::official::build_official_rules())
}

fn register_fallbacks(rules: Vec<Box<dyn MarkdownRule>>) -> Vec<Box<dyn MarkdownRule>> {
    let mut all = rules
        .into_iter()
        .filter(|rule| rule.official_meta().is_some())
        .collect::<Vec<_>>();
    let stubs = STUB_RULES.iter().map(|build| build());

    let existing_ids: std::collections::HashSet<&str> = all.iter().map(|rule| rule.id()).collect();
    for stub in stubs {
        if !existing_ids.contains(stub.id()) {
            all.push(stub);
        }
    }

    all.sort_by_key(|rule| rule.id());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn missing_checks_keep_their_metadata_but_do_not_report_fake_findings() {
        let rules = register_fallbacks(vec![]);
        assert_eq!(rules.len(), STUB_RULES.len());
        for rule in rules {
            assert_eq!(rule.official_meta().unwrap().code, rule.id());
            assert!(rule.evaluate(Path::new("file.md"), "#Title\n").is_empty());
        }
    }
}
