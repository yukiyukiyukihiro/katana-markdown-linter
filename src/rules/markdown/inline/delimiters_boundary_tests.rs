use super::*;

#[test]
fn isolated_scope_rejects_invalid_ranges() {
    assert!(!isolated_scope_boundary("*a*", 0, 3, "plain"));
    assert!(!isolated_scope_boundary("*a*", 4, 5, "*a*"));
    assert!(!isolated_scope_boundary("*a*", 0, 4, "*a*"));
    assert!(!isolated_scope_boundary("**a**", 0, 3, "**a**"));
}
