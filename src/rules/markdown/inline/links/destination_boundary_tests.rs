use super::*;

#[test]
fn inline_destination_and_closing_parenthesis_cover_boundaries() {
    assert!(parse_inline_destination("(<url>title)", 0).is_none());
    let parsed = parse_inline_destination("(<url>)", 0).unwrap();
    assert_eq!((parsed.destination_start, parsed.destination_end), (2, 5));
    assert_eq!(closing_paren(r#"(x\) y)"#, 1), Some(6));
    assert_eq!(closing_paren("(x(y))", 1), Some(5));
    assert_eq!(closing_paren("(x", 1), None);
    assert_eq!(closing_paren("(x 'a)b')", 1), Some(8));
}
