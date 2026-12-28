use super::*;
use std::path::Path;

#[test]
fn list_and_quote_prefixes_preserve_fence_byte_offsets() {
    for text in [">~~~js", "1. ```js", "> 12)  ~~~js", "+ ~~~js"] {
        let marker = fence_line_marker(text).unwrap();
        assert_eq!(&text[marker.info_start..], "js");
        assert_eq!(marker.length, 3);
    }
    for text in ["~", "1.", "12: ```", "2)~~", "text", "4"] {
        assert!(fence_line_marker(text).is_none());
    }
}

#[test]
fn offsets_follow_utf8_bytes_and_ignore_unavailable_code_blocks() {
    let doc = DocumentContext::new(Path::new("x.md"), "日\nabc");
    assert_eq!(doc.line_offsets(), [0, 4]);
    assert_eq!(doc.line_range(1), Some(SourceRange { start: 4, end: 7 }));
    assert_eq!(doc.line_range(2), None);
    assert_eq!(doc.shared_quote_prefix(0), "");
    let block = BlockRange {
        start_line: 2,
        end_line: 4,
        range: SourceRange { start: 7, end: 8 },
        fence: FenceKind::Tilde,
    };
    assert_eq!(lines::build_code_line_flags(2, &[block]), [false, false]);
}

#[test]
fn invalid_labels_do_not_extend_a_reference_definition() {
    let oversized = "x".repeat(1000);
    let content = format!("[one]: /1\n\n[escaped\\]: /2\n\n[{oversized}]: /3\n");
    let ranges = syntax::definition_ranges(&content, 0);
    assert_eq!(ranges.len(), 1);
    assert_eq!(ranges[0].1, "one");
}

#[test]
fn reference_length_is_measured_before_whitespace_folding_and_in_characters() {
    let valid = "日".repeat(999);
    let invalid = format!("{valid}日");
    let padded = format!("a{}b", " ".repeat(998));
    let text = format!("[{valid}]: /1\n\n[{invalid}]: /2\n\n[{padded}]: /3\n");
    let ranges = syntax::definition_ranges(&text, 0);
    assert_eq!(ranges.len(), 1);
    assert_eq!(ranges[0].1, valid);
    let refs = format!("[ok][{valid}] [too long][{invalid}] [{invalid}][]");
    let doc = DocumentContext::new(Path::new("x.md"), &refs);
    assert_eq!(doc.inline_links().len(), 1);
    assert_eq!(
        doc.inline_links()[0].effective_label(),
        Some(valid.as_str())
    );
}

#[test]
fn long_multiline_definitions_keep_their_normalized_label() {
    let part = "日".repeat(499);
    let key = format!("{part} {part}");
    let source = format!("[caption][{key}]\n\n[{part}\n{part}]: /url\n");
    let ctx = DocumentContext::new(Path::new("doc.md"), &source);
    let reference = ctx.references().get(&key).expect("999 characters");
    assert_eq!(reference.destination, "/url");
    for label in [
        format!("{part}\n\nend"),
        format!("bad]{part}"),
        format!("{part}\n{part}x"),
    ] {
        let broken = format!("[{label}]: /invalid\n");
        assert!(syntax::definition_ranges(&broken, 0).is_empty());
    }
}
