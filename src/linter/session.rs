use super::{Error, MarkdownLinter};
use crate::{LintOptions, LintResult};
use std::collections::{hash_map::RandomState, VecDeque};
use std::hash::BuildHasher;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const MAX_ENTRIES: usize = 128;
const MAX_BYTES: usize = 8 * 1024 * 1024;

struct Entry {
    hash: u64,
    scope: PathBuf,
    text: String,
    options: LintOptions,
    results: Vec<LintResult>,
    weight: usize,
}

#[derive(Default)]
struct State {
    entries: VecDeque<Arc<Entry>>,
    bytes: usize,
}

/// Reuses successful checks in memory. Clones share the same bounded session.
/// No document data is persisted. A new session starts with an empty cache.
#[derive(Default, Clone)]
pub struct LintSession {
    hasher: RandomState,
    state: Arc<Mutex<State>>,
}

impl std::fmt::Debug for LintSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LintSession").finish_non_exhaustive()
    }
}

impl LintSession {
    pub fn lint(&self, text: &str, options: &LintOptions) -> Result<Vec<LintResult>, Error> {
        self.check(Path::new("<memory>"), text, options)
    }

    pub(crate) fn check(
        &self,
        path: &Path,
        text: &str,
        options: &LintOptions,
    ) -> Result<Vec<LintResult>, Error> {
        self.check_scoped(path, path, text, options)
    }

    pub(crate) fn check_scoped(
        &self,
        scope: &Path,
        path: &Path,
        text: &str,
        options: &LintOptions,
    ) -> Result<Vec<LintResult>, Error> {
        if text.len() > MAX_BYTES {
            return MarkdownLinter::lint_for_path(path, text, options);
        }
        let hash = self.hasher.hash_one(text);
        if let Some(hit) = self.lookup(hash, scope, text, options) {
            return Ok(hit.results.clone());
        }
        let results = MarkdownLinter::lint_for_path(path, text, options)?;
        let weight = entry_weight(scope, text, options, &results);
        if weight <= MAX_BYTES {
            self.remember(Entry {
                hash,
                scope: scope.to_owned(),
                text: text.to_owned(),
                options: options.clone(),
                results: results.clone(),
                weight,
            });
        }
        Ok(results)
    }

    fn lookup(
        &self,
        hash: u64,
        path: &Path,
        text: &str,
        options: &LintOptions,
    ) -> Option<Arc<Entry>> {
        let mut state = self.state.lock().expect("lint session lock poisoned");
        /* WHY: 本文ハッシュの衝突や設定変更で以前の修正候補を返さない。 */
        let i = state.entries.iter().position(|e| {
            e.hash == hash && e.scope == path && e.text == text && e.options == *options
        })?;
        let entry = state.entries.remove(i)?;
        state.entries.push_front(entry.clone());
        Some(entry)
    }

    fn remember(&self, entry: Entry) {
        let mut state = self.state.lock().expect("lint session lock poisoned");
        /* WHY: 並列で同じ本文を検査したときも、保存する結果は一件に抑える。 */
        if state.entries.iter().any(|e| {
            e.hash == entry.hash
                && e.scope == entry.scope
                && e.text == entry.text
                && e.options == entry.options
        }) {
            return;
        }
        while state.entries.len() >= MAX_ENTRIES || state.bytes + entry.weight > MAX_BYTES {
            let last = state
                .entries
                .pop_back()
                .expect("entry fits in empty session");
            state.bytes -= last.weight;
        }
        state.bytes += entry.weight;
        state.entries.push_front(Arc::new(entry));
    }

    pub(crate) fn forget(&self, path: &Path) {
        let mut state = self.state.lock().expect("lint session lock poisoned");
        state.entries.retain(|entry| entry.scope != path);
        state.bytes = state.entries.iter().map(|entry| entry.weight).sum();
    }
}

fn entry_weight(path: &Path, text: &str, options: &LintOptions, results: &[LintResult]) -> usize {
    let mut bytes = text.len() + path.as_os_str().len() + std::mem::size_of_val(results);
    for (id, rule) in &options.rules {
        bytes += id.len() + std::mem::size_of_val(rule);
        for (key, value) in &rule.properties {
            bytes += key.len() + value.len() + std::mem::size_of::<(String, String)>();
        }
    }
    for d in results {
        bytes += d.rule_id.len() + d.rule_name.len() + d.message.len() + d.message_id.len();
        for (key, value) in &d.message_params {
            bytes += key.len() + value.len() + std::mem::size_of::<(String, String)>();
        }
        if let Some(fix) = &d.fix {
            bytes += fix.replacement.len();
        }
    }
    bytes
}

#[cfg(test)]
mod tests;
