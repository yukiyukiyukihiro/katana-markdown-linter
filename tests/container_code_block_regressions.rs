use katana_markdown_linter::{LintOptions, MarkdownLinter, RuleCatalogService, RuleConfig};
use std::collections::HashMap;

fn only_rule(rule_id: &str) -> LintOptions {
    let mut options = LintOptions::default();
    for rule in RuleCatalogService::implemented_rules() {
        options.rules.insert(
            rule.id.to_string(),
            RuleConfig {
                enabled: false,
                properties: HashMap::new(),
            },
        );
    }
    options.rules.insert(
        rule_id.to_string(),
        RuleConfig {
            enabled: true,
            properties: HashMap::new(),
        },
    );
    options
}

#[test]
fn md027_ignores_code_lines_inside_blockquote_fences() {
    let content = "\
> ```rust
> fn main() {
>     println!(\"Hello\");
> }
> ```
";
    let options = only_rule("MD027");

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let fixed = MarkdownLinter::fix(content, &options).expect("fix should run");

    assert!(diagnostics.is_empty(), "diagnostics: {diagnostics:?}");
    assert_eq!(fixed.content, content);
}

#[test]
fn md040_recognizes_fences_opened_after_list_markers() {
    let content = "\
- ```rs
  let x = 3.14;
  ```
- Code blocks can be in lists too
";
    let options = only_rule("MD040");

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let fixed = MarkdownLinter::fix(content, &options).expect("fix should run");

    assert!(diagnostics.is_empty(), "diagnostics: {diagnostics:?}");
    assert_eq!(fixed.content, content);
}

#[test]
fn md031_treats_blockquote_marker_lines_as_blank_lines() {
    let content = "\
> Quote with a fenced block
>
> ```rust
> let quoted_code = true;
> ```
";
    let options = only_rule("MD031");

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let fixed = MarkdownLinter::fix(content, &options).expect("fix should run");

    assert!(diagnostics.is_empty(), "diagnostics: {diagnostics:?}");
    assert_eq!(fixed.content, content);
}

#[test]
fn md031_preserves_the_shared_quote_across_lazy_continuations() {
    let options = only_rule("MD031");
    for (before, fence, blank) in [
        ("> intro\ncontinuation\n", "> ", ">"),
        ("> > intro\n> continuation\n", "> > ", "> >"),
        ("> intro\ncontinuation\n", "> > ", ">"),
        ("- > intro\n  continuation\n", "  > ", "  >"),
        ("intro\n", "> ", ""),
        ("> intro\ncontinuation\n", "", ""),
    ] {
        for newline in ["\n", "\r\n"] {
            let block = format!("{fence}```text\n{fence}code\n{fence}```\n");
            let input = format!("{before}{block}").replace('\n', newline);
            let expected = format!("{before}{blank}\n{block}").replace('\n', newline);
            let fixed = MarkdownLinter::fix(&input, &options).unwrap();
            assert_eq!(fixed.content, expected, "{input:?}");
            let again = MarkdownLinter::fix(&fixed.content, &options).unwrap();
            assert_eq!(again.content, expected);
            assert_eq!(again.applied_fixes, 0);
        }
    }
}

#[test]
fn md046_keeps_definition_list_continuation_paragraphs() {
    let content = "\
:   Definition 2

    ```rs
    let x = 3
    ```

    Third paragraph of definition 2.
";
    let options = only_rule("MD046");

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let fixed = MarkdownLinter::fix(content, &options).expect("fix should run");

    assert!(diagnostics.is_empty(), "diagnostics: {diagnostics:?}");
    assert_eq!(fixed.content, content);
}

#[test]
fn md046_ignores_nested_list_continuation_prose() {
    let content = "\
```bash
git status
```

1. Pre-flight check:
   - **Standard Case**:
     The integration branch (e.g., `<change-name>`) MUST have already been successfully merged into `master`.
     - Run `gh pr list --state merged --head <change-name>` to confirm.
";
    let options = only_rule("MD046");

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let fixed = MarkdownLinter::fix(content, &options).expect("fix should run");

    assert!(diagnostics.is_empty(), "diagnostics: {diagnostics:?}");
    assert_eq!(fixed.content, content);
}

#[test]
fn md046_ignores_ordered_list_continuation_prose() {
    let content = "\
```bash
git status
```

1. 承認後、`gh pr merge --merge --delete-branch` で PR をマージする。
   これにより CD ワークフローが発火し、配布物が公開される。

2. `branch-hygiene` スキルを使用する。
   タスクブランチが残っている場合は、未コミット差分と未統合状態を確認した上で削除する。
";
    let options = only_rule("MD046");

    let diagnostics = MarkdownLinter::lint(content, &options).expect("lint should run");
    let fixed = MarkdownLinter::fix(content, &options).expect("fix should run");

    assert!(diagnostics.is_empty(), "diagnostics: {diagnostics:?}");
    assert_eq!(fixed.content, content);
}
