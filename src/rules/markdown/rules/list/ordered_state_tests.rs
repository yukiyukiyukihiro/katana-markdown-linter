use super::*;

#[test]
fn supports_each_configured_ordering_style() {
    let config = |style: &str| RuleConfig {
        enabled: true,
        properties: [("style".to_string(), style.to_string())].into(),
    };
    assert!(matches!(
        OrderedListStyle::from_config(Some(&config("one"))),
        OrderedListStyle::One
    ));
    assert!(matches!(
        OrderedListStyle::from_config(Some(&config("ordered"))),
        OrderedListStyle::Ordered
    ));
    assert!(matches!(
        OrderedListStyle::from_config(Some(&config("zero"))),
        OrderedListStyle::Zero
    ));
    assert!(matches!(
        OrderedListStyle::from_config(None),
        OrderedListStyle::OneOrOrdered
    ));
}

#[test]
fn checks_constant_and_ordered_number_expectations() {
    let mut state = OrderedListState::default();
    assert_eq!(
        OrderedListState::default().expected_number(1, OrderedListStyle::OneOrOrdered),
        None
    );
    assert_eq!(state.expected_number(1, OrderedListStyle::One), None);
    assert_eq!(state.expected_number(3, OrderedListStyle::Ordered), Some(2));
    assert_eq!(state.expected_number(0, OrderedListStyle::Zero), None);
}

#[test]
fn mixed_markers_do_not_end_an_ordered_list_as_a_thematic_break() {
    assert!(is_thematic_break("- - -"));
    assert!(!is_thematic_break("- * -"));
}
