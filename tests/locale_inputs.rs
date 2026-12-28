use katana_markdown_linter::RuleCatalogService;

#[test]
fn localization_keeps_inactive_entries_out_of_the_active_catalog() {
    let mut catalog = RuleCatalogService::rule_catalog();
    let sample = catalog.active.remove(0);
    catalog.deprecated.push(sample.clone());
    catalog.removed.push(sample.clone());
    let localized = catalog.localized("ja");
    assert_eq!(localized.deprecated, vec![sample.localized("ja")]);
    assert_eq!(localized.removed, localized.deprecated);
    assert!(!localized.active.iter().any(|entry| entry.id == sample.id));
}

#[cfg(unix)]
#[test]
fn non_unicode_environment_identifies_the_locale_key() {
    use std::os::unix::ffi::OsStrExt;
    if std::env::var_os("KML_INVALID_LOCALE_CHILD").is_some() {
        let error = katana_markdown_linter::Locale::resolve(None).unwrap_err();
        assert_eq!(error.locale, "LC_ALL");
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "non_unicode_environment_identifies_the_locale_key",
        ])
        .env("KML_INVALID_LOCALE_CHILD", "1")
        .env("LC_ALL", std::ffi::OsStr::from_bytes(&[0xff]))
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn only_missing_rules_are_listed_as_unimplemented() {
    let mut catalog = RuleCatalogService::rule_catalog();
    assert!(catalog.missing_check_rules().is_empty());
    catalog.active[0].implemented_check = false;
    assert_eq!(catalog.missing_check_rules(), [&catalog.active[0]]);
}
