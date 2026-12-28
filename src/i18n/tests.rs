use super::*;

#[test]
fn locale_parsing_accepts_primary_region_and_charset_values() {
    assert_eq!(Locale::parse("en"), Some(Locale::En));
    assert_eq!(Locale::parse("en-US"), Some(Locale::En));
    assert_eq!(Locale::parse("ja_JP.UTF-8"), Some(Locale::Ja));
    assert_eq!(Locale::parse("zh-CN"), Some(Locale::ZhCn));
    assert_eq!(Locale::parse("zh_TW.UTF-8"), Some(Locale::ZhTw));
    assert_eq!(Locale::parse("ko-KR"), Some(Locale::Ko));
    assert_eq!(Locale::parse("pt-BR"), Some(Locale::Pt));
    assert_eq!(Locale::parse("fr-FR"), Some(Locale::Fr));
    assert_eq!(Locale::parse("de-DE"), Some(Locale::De));
    assert_eq!(Locale::parse("es-ES"), Some(Locale::Es));
    assert_eq!(Locale::parse("it-IT"), Some(Locale::It));
    assert_eq!(Locale::parse("sv"), None);
}

#[test]
fn public_locale_resolvers_accept_ui_language_codes() {
    assert_eq!(LocaleService::resolve_code("en"), Locale::En);
    assert_eq!(LocaleService::resolve_code("EN_us.UTF-8"), Locale::En);
    assert_eq!(LocaleService::resolve_code("ja"), Locale::Ja);
    assert_eq!(LocaleService::resolve_code("zh-Hant"), Locale::ZhTw);
    assert_eq!(LocaleService::resolve_code("pt-PT"), Locale::Pt);
    assert_eq!(LocaleService::resolve_code(""), Locale::En);
    assert_eq!(LocaleService::resolve_code("sv"), Locale::En);
    assert_eq!(LocaleService::resolve_code_or("sv", Locale::Ja), Locale::Ja);
}

#[test]
fn explicit_locale_overrides_os_locale_and_unsupported_os_falls_back_to_english() {
    assert_eq!(
        Locale::resolve_with(Some("en"), |_| Ok(Some("ja_JP.UTF-8".to_string()))),
        Ok(Locale::En)
    );
    assert_eq!(
        Locale::resolve_with(None, |_| Ok(Some("sv_SE.UTF-8".to_string()))),
        Ok(Locale::En)
    );
}

#[test]
fn catalog_keys_match_between_supported_locales() {
    for locale in LocaleService::supported_locales() {
        assert_eq!(
            MessageCatalog::catalog_keys(Locale::En),
            MessageCatalog::catalog_keys(*locale)
        );
    }
}

#[test]
fn missing_translation_key_falls_back_to_english_message() {
    assert_eq!(
        MessageCatalog::render_message(
            Locale::Ja,
            "unknown.message",
            &MessageParams::new(),
            "English fallback"
        ),
        "English fallback"
    );
}

#[test]
fn md001_message_params_extract_expected_and_actual_levels() {
    let params = MessageCatalog::diagnostic_message_params(
        "MD001",
        "heading-increment",
        "Heading levels should only increment by one level at a time [Expected: h2, Actual: h4]",
    );
    assert_eq!(params["expected"], "h2");
    assert_eq!(params["actual"], "h4");
}

#[test]
fn localized_rule_description_uses_catalog_without_diagnostic_params() {
    let english = "Heading style should be consistent";
    for (locale, expected) in [
        ("ja-JP", "見出しのスタイルを統一してください"),
        ("fr", "Conservez un style de titre cohérent"),
        ("sv", english),
    ] {
        assert_eq!(
            I18nRuleDescriptionService::localized_rule_description("MD003", english, locale),
            expected,
            "{locale}"
        );
    }
    assert!(I18nRuleDescriptionService::localized_rule_description(
        "MD999",
        "Custom fallback",
        "ja"
    )
    .contains("Custom fallback"));
}

#[test]
fn config_error_messages_render_with_structured_params() {
    let mut params = MessageParams::new();
    params.insert("rule_id".to_string(), "MD013".to_string());
    params.insert("property".to_string(), "line_length".to_string());
    params.insert("expected".to_string(), "number".to_string());
    params.insert("actual".to_string(), "string".to_string());

    assert_eq!(
        MessageCatalog::render_message(
            Locale::Ja,
            "config.invalid_type",
            &params,
            "invalid rule property value"
        ),
        "MD013.line_length の型が不正です。期待値: number、実際: string"
    );
}

#[test]
fn active_rule_description_translation_status_is_explicit() {
    for locale in LocaleService::supported_locales() {
        assert!(I18nRuleDescriptionService::has_rule_description_translation("MD003", *locale));
    }
    assert!(!I18nRuleDescriptionService::has_rule_description_translation("MD999", Locale::Ja));
}

#[test]
fn japanese_messages_keep_the_diagnostic_parameters() {
    let mut params = MessageCatalog::diagnostic_message_params("MD001", "", "bad");
    let render = |id| MessageCatalog::render_message(Locale::Ja, id, &params, "fallback");
    for (id, fragment) in [
        ("summary.no_files", "見つかりません"),
        ("summary.statistics", "files_with_issues: 0"),
        ("fix.fixed_count", "0 件の問題"),
        ("format.formatted_count", "0 件の整形"),
        ("config.invalid_type", "MD001 の型"),
        ("config.fix_or_ignore_advice", "--ignore-config-errors"),
        ("config.unrecognized", "fallback"),
        ("filesystem.error", "ファイルシステムエラー"),
        ("rule.error", "ルール実行エラー"),
    ] {
        assert!(render(id).contains(fragment), "{id}");
    }
    params.insert("rule_id".into(), "md-broken-link".into());
    assert_eq!(
        MessageCatalog::render_message(Locale::Ja, "rule.generic", &params, "missing.md"),
        "ローカルリンクが壊れています: missing.md"
    );
}

#[test]
fn heading_messages_and_locale_errors_keep_the_actual_input() {
    let params =
        MessageCatalog::diagnostic_message_params("MD001", "", "[Expected: h2, Actual: h4]");
    let message =
        MessageCatalog::render_message(Locale::Ja, "rule.MD001.heading_increment", &params, "");
    assert!(
        message.contains("h2") && message.contains("h4"),
        "{message}"
    );
    let err = Locale::resolve(Some("zz")).unwrap_err().to_string();
    assert!(err.contains("zz") && err.contains("ja"));
}

#[test]
fn japanese_message_for_unknown_rules_includes_the_rule_id() {
    assert_eq!(
        I18nRuleDescriptionService::localized_rule_message("custom", "detail", Locale::Ja),
        "ルール custom: detail"
    );
}
