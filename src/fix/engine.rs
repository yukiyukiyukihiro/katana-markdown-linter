use super::{policy::FixStage, FixApplicator};
use crate::{Error, FixDetail, FixResult, LintResult};
use std::collections::HashSet;

pub(crate) const DEFAULT_MAX_FIX_PASSES: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FixEngineResult {
    pub(crate) content: String,
    pub(crate) diagnostics: Vec<LintResult>,
    pub(crate) applied_fixes: usize,
    pub(crate) details: Vec<FixDetail>,
}

impl FixEngineResult {
    fn record(&mut self, fixed: FixResult) {
        self.applied_fixes += fixed.applied_fixes;
        self.details.extend(fixed.details);
        self.content = fixed.content;
    }
}

/// Shared convergence loop for library, CLI, and formatter fix entrypoints.
pub(crate) struct FixEngine;

impl FixEngine {
    pub(crate) fn run(
        original: &str,
        initial_diagnostics: Vec<LintResult>,
        max_passes: usize,
        include_unsafe: bool,
        mut check: impl FnMut(&str) -> Result<Vec<LintResult>, Error>,
    ) -> Result<FixEngineResult, Error> {
        let max_passes = max_passes.max(1);
        let mut result = FixEngineResult {
            content: original.to_string(),
            diagnostics: initial_diagnostics,
            applied_fixes: 0,
            details: Vec::new(),
        };
        let mut seen = HashSet::from([result.content.clone()]);

        for _ in 0..max_passes {
            let Some(fixed) = Self::next_pass(&result.diagnostics, &result.content, include_unsafe)
            else {
                return Ok(result);
            };

            if !seen.insert(fixed.content.clone()) {
                return Err(Error::new("fix engine detected a repeated content cycle"));
            }
            result.record(fixed);
            result.diagnostics = check(&result.content)?;
        }

        Self::check_budget(&result, include_unsafe, max_passes)?;
        Ok(result)
    }

    fn next_pass(
        diagnostics: &[LintResult],
        content: &str,
        include_unsafe: bool,
    ) -> Option<FixResult> {
        FixStage::ALL.into_iter().find_map(|stage| {
            let candidates = Self::candidates(stage, diagnostics);
            if candidates.is_empty() {
                return None;
            }
            let fixed = FixApplicator::apply(&candidates, content, include_unsafe);
            (fixed.content != content).then_some(fixed)
        })
    }

    fn check_budget(
        result: &FixEngineResult,
        include_unsafe: bool,
        max_passes: usize,
    ) -> Result<(), Error> {
        if FixStage::ALL.into_iter().any(|stage| {
            FixApplicator::has_effective(
                &Self::candidates(stage, &result.diagnostics),
                &result.content,
                include_unsafe,
            )
        }) {
            return Err(Error::new(format!(
                "fix engine did not converge after {max_passes} passes; applicable fixes remain"
            )));
        }
        Ok(())
    }

    fn candidates(stage: FixStage, diagnostics: &[LintResult]) -> Vec<LintResult> {
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.fix.is_some() && stage.contains(&diagnostic.rule_id))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Fix, FixSafety, Severity};

    fn diagnostic(rule_id: &str, content: &str, replacement: &str) -> LintResult {
        let index = content.find(replacement).unwrap_or(0);
        let prefix = &content[..index];
        let line = prefix.matches('\n').count() + 1;
        let line_prefix = prefix.rsplit_once('\n').map_or(prefix, |(_, tail)| tail);
        let column = line_prefix.chars().count() + 1;
        LintResult {
            rule_id: rule_id.to_string(),
            rule_name: String::new(),
            message: String::new(),
            message_id: "rule.generic".to_string(),
            message_params: Default::default(),
            severity: Severity::Warning,
            line,
            column,
            end_line: line,
            end_column: column + 1,
            fix: Some(Fix {
                range: crate::Range {
                    start_line: line,
                    start_column: column,
                    end_line: line,
                    end_column: column + 1,
                },
                replacement: replacement.to_string(),
                safety: FixSafety::Safe,
            }),
        }
    }

    #[test]
    fn budget_distinguishes_stable_content_from_a_cycle_and_pending_edits() {
        for (next, budget, failure) in [
            (None, 1, None),
            (None, 2, None),
            (Some("a"), 8, Some("cycle")),
            (Some("c"), 1, Some("did not converge")),
        ] {
            let initial = vec![diagnostic("MD018", "a", "b")];
            let mut checks = 0;
            let result = FixEngine::run("a", initial, budget, false, |content| {
                checks += 1;
                assert_eq!(content, "b");
                Ok(next
                    .into_iter()
                    .map(|to| diagnostic("MD018", content, to))
                    .collect())
            });
            assert_eq!(checks, 1);
            if let Some(message) = failure {
                assert!(result.unwrap_err().to_string().contains(message));
            } else {
                let fixed = result.unwrap();
                assert_eq!(fixed.content, "b");
                assert_eq!(fixed.applied_fixes, 1);
            }
        }
    }

    #[test]
    fn recheck_failure_cannot_return_a_partial_fix() {
        let initial = vec![diagnostic("MD018", "a", "b")];
        let error = FixEngine::run("a", initial, 2, false, |text| {
            assert_eq!(text, "b");
            Err(crate::Error::new("cannot recheck"))
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "cannot recheck");
    }
}
