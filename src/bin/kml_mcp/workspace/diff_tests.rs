use super::unified_line_diff;

#[test]
fn renders_unchanged_inserted_deleted_and_changed_lines() {
    assert!(unified_line_diff("same\n", "same\n").is_empty());
    let inserted = unified_line_diff("one\n", "one\ntwo\n");
    assert!(inserted.contains("+two"));
    let deleted = unified_line_diff("one\ntwo\n", "one\n");
    assert!(deleted.contains("-two"));
    let changed = unified_line_diff("old\n", "new\n");
    assert!(changed.contains("-old") && changed.contains("+new"));
}

#[test]
fn absent_lines_do_not_add_an_empty_hunk() {
    let mut result = String::new();
    super::push_line_delta(&mut result, None, None);
    assert!(result.is_empty());
}
