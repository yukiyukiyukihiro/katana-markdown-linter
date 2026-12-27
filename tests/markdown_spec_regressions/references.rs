use super::precision::{assert_stable, options};
use katana_markdown_linter::MarkdownLinter;

#[test]
fn md053_duplicate_in_later_paragraph_keeps_body_text() {
    assert_stable(
        "[x1]: /first\n\nNotes\n[x1]: /text\n",
        "[x1]: /first\n\nNotes\n[x1]: /text\n",
        &options(&["MD053"], &[]),
    );
}

#[test]
fn md053_duplicate_title_is_removed_with_its_definition() {
    assert_stable(
        "[x1]: /first\n[x1]: /second\n  \"Second title\"\n\n[x1][]\n",
        "[x1]: /first\n\n[x1][]\n",
        &options(&["MD053"], &[]),
    );
}

#[test]
fn md053_labels_with_different_whitespace_are_duplicates() {
    assert_stable(
        "[a  b]: /first\n[a b]: /second\n",
        "[a  b]: /first\n",
        &options(&["MD053"], &[]),
    );
}

#[test]
fn md053_duplicate_like_text_in_html_and_code_is_preserved() {
    assert_stable(
        "[x1]: /first\n\n<pre>\n[x1]: /literal\n</pre>\n",
        "[x1]: /first\n\n<pre>\n[x1]: /literal\n</pre>\n",
        &options(&["MD053"], &[]),
    );
    assert_stable(
        "[x1]: /first\n\n    [x1]: /literal\n",
        "[x1]: /first\n\n    [x1]: /literal\n",
        &options(&["MD053"], &[]),
    );
}

#[test]
fn md052_rejects_pseudo_definitions_and_reports_missing_labels() {
    for input in [
        "[see][ref]\n\n<pre>\n[ref]: /literal\n</pre>\n",
        "[see][ref]\n\nText\n[ref]: /literal\n",
        "[see][nope]\n",
    ] {
        let diagnostics = MarkdownLinter::lint(input, &options(&["MD052"], &[])).unwrap();
        assert_eq!(diagnostics.len(), 1, "{input:?}");
        assert_eq!(diagnostics[0].rule_id, "MD052");
        assert_stable(input, input, &options(&["MD052"], &[]));
    }
}

#[test]
fn md052_resolves_defined_references() {
    for input in [
        "[see][ref]\n\n> [ref]: /url\n",
        "[see][STRASSE]\n\n[Straße]: /url\n",
        "[see][ref]\n\n[ref]:\n  /url\n",
        "[see][ok]\n\n[ok]: /url\n",
        "[Foo\n  bar]: /url\n\n[Baz][Foo bar]\n",
    ] {
        let diagnostics = MarkdownLinter::lint(input, &options(&["MD052"], &[])).unwrap();
        assert!(diagnostics.is_empty(), "{input:?}: {diagnostics:?}");
        assert_stable(input, input, &options(&["MD052"], &[]));
    }
}

#[test]
fn md053_removes_full_crlf_definitions_without_modifying_the_first() {
    let original = "[Straße]: /first\r\n";
    let input = format!("{original}[STRASSE]:\r\n  /second\r\n  \"long\r\n  title\"\r\n");
    assert_stable(&input, original, &options(&["MD053"], &[]));
}

#[test]
fn commonmark_reference_examples_with_adjacent_labels() {
    for input in [
        "[foo][bar][baz]\n\n[baz]: /url\n",
        "[foo][bar][baz]\n\n[baz]: /url1\n[foo]: /url2\n",
    ] {
        let diagnostics = MarkdownLinter::lint(input, &options(&["MD052"], &[])).unwrap();
        assert!(diagnostics.is_empty(), "{input:?}: {diagnostics:?}");
    }
}

#[test]
fn nested_label_is_plain_text_but_escaped_brackets_can_form_labels() {
    for input in [
        "[foo][ref[bar]]\n\n[ref[bar]]: /uri\n",
        "[foo][ref\\[bar\\]]\n\n[ref\\[bar\\]]: /uri\n",
    ] {
        let result = MarkdownLinter::lint(input, &options(&["MD052"], &[])).unwrap();
        assert!(result.is_empty(), "{input:?}: {result:?}");
    }
}

#[test]
fn md053_preserves_containers_and_original_meaning() {
    for input in [
        "[a]: /one\n\n> [a]: /two\n",
        "[a]: /one\n\n- [a]: /two\n",
        "[a]: /one\n[a]: /two \"title\"\n\"prose\"\n\n[a][]\n",
    ] {
        assert_stable(input, input, &options(&["MD053"], &[]));
    }
}

#[test]
fn md053_handles_several_duplicates_without_touching_other_labels() {
    let input = "[a]: /one\n[b]: /two\n[A]: /dupe\n[B]: /dupe\n[a]: /dupe";
    assert_stable(input, "[a]: /one\n[b]: /two\n", &options(&["MD053"], &[]));
}

#[test]
fn multiline_definition_ranges_preserve_quoted_destinations_and_titles() {
    let input =
        "[text][foo bar]\r\n\r\n> [foo\r\n> bar]:\r\n> <https://a.org>\r\n> \"[missing][]\"\r\n";
    let ctx = super::context(input);
    assert_eq!(ctx.reference_definitions().len(), 1);
    let def = &ctx.reference_definitions()[0];
    assert_eq!(def.destination, "https://a.org");
    assert_eq!(
        &input[def.destination_range.start..def.destination_range.end],
        def.destination
    );
    let opts = options(&["MD034", "MD052"], &[("shortcut_syntax", "true")]);
    let result = MarkdownLinter::lint(input, &opts).unwrap();
    assert!(result.is_empty(), "{result:?}");
}

#[test]
fn normalizing_unicode_does_not_merge_distinct_labels() {
    let input = "[i]: /first\n[ı]: /second\n\n[ı][]\n";
    let opts = options(&["MD052", "MD053"], &[]);
    assert_stable(input, input, &opts);
    assert!(MarkdownLinter::lint(input, &opts).unwrap().is_empty());
}

#[test]
fn md053_source_offsets_ignore_literal_markers_and_escaped_brackets() {
    let keep = "[日@本\\]]: /first\r\n\r\n<pre>\r\n[q]: /literal\r\n</pre>\r\n\r\n";
    let input = format!("{keep}[日@本\\]]: /duplicate \"x]: y\"\r\nAfter\r\n");
    let expected = format!("{keep}After\r\n");
    assert_stable(&input, &expected, &options(&["MD053"], &[]));
}

#[test]
fn md054_uses_the_same_binding_and_keeps_multiline_destinations() {
    let opts = options(&["MD054"], &[("collapsed", "false")]);
    let input = "![STRASSE][]\n\n[Straße]: /image \"caption\"\n";
    assert_stable(input, &input.replace("[]", "(/image \"caption\")"), &opts);
    for input in [
        "[a][]\n\n[a]:\n  /first\n",
        "[a][]\n\ntext\n[a]: /body\n",
        "[a][]\n\n<pre>\n[a]: /example\n</pre>\n",
    ] {
        assert_stable(input, input, &opts);
    }
}

#[test]
fn md034_and_md052_do_not_rewrite_multiline_reference_contents() {
    let source = "[foo]:\n  https://example.org\n  \"[see][missing]\"\n";
    let opts = options(&["MD034", "MD052"], &[]);
    assert!(MarkdownLinter::lint(source, &opts).unwrap().is_empty());
    assert_stable(source, source, &opts);
}

#[test]
fn md053_respects_ignored_comment_definitions() {
    let comments = "[//]: # (one)\n[//]: # (two)\n";
    assert_stable(comments, comments, &options(&["MD053"], &[]));
    let opts = options(&["MD053"], &[("ignored_definitions", r#"["note"]"#)]);
    let notes = "[NOTE]: /one\n[note]: /two\n";
    assert!(MarkdownLinter::lint(notes, &opts).unwrap().is_empty());
    assert_stable(comments, "[//]: # (one)\n", &opts);
}

#[test]
fn md053_recognizes_maximum_length_labels_and_rejects_empty_ones() {
    let opts = options(&["MD053"], &[]);
    let source = "[@0]: /kept\n[a b]: /first\n[a\n b]: /second\n";
    assert_stable(source, "[@0]: /kept\n[a b]: /first\n", &opts);
    let label = "a".repeat(999);
    let first = format!("[{label}]: /a\n");
    assert_stable(&format!("{first}[{label}]: /b\n"), &first, &opts);
    let input = "[a]: /first\n\n[]: /literal\n[a]: /text\n";
    assert!(MarkdownLinter::lint(input, &opts).unwrap().is_empty());
}
