use super::KmlMcpRemoteServer;
use crate::model::{
    CheckTextRequest, ConfigValidateRequest, FixTextRequest, RuleDocRequest, RuleGetRequest,
    RuleListRequest,
};
use rmcp::{handler::server::wrapper::Parameters, Json, ServerHandler};
use serde_json::json;

#[tokio::test]
async fn remote_rule_tools_return_localized_content() {
    let server = KmlMcpRemoteServer::new();
    let Json(rule) = server
        .rule_get(Parameters(RuleGetRequest {
            rule_id: "MD003".to_string(),
            locale: Some("es".to_string()),
        }))
        .await
        .expect("MD003 should exist");
    assert_eq!(rule.locale, "es");
    assert_ne!(rule.description, rule.english_description);

    let Json(document) = server
        .rule_doc_get(Parameters(RuleDocRequest {
            rule_id: "MD003".to_string(),
            locale: Some("es".to_string()),
        }))
        .await
        .expect("MD003 documentation should exist");
    assert_eq!(document.locale, "es");
    assert!(document
        .content
        .contains("Mantén un estilo de encabezado coherente"));
}

#[tokio::test]
async fn remote_rule_list_returns_localized_content() {
    let server = KmlMcpRemoteServer::new();
    let Json(list) = server
        .rule_list(Parameters(RuleListRequest {
            locale: Some("es-ES".to_string()),
        }))
        .await;
    assert_eq!(list.locale, "es");
    assert!(list.rules.iter().any(|rule| {
        rule.id == "MD003" && rule.description == "Mantén un estilo de encabezado coherente"
    }));
}

#[tokio::test]
async fn remote_text_tools_return_structured_results() {
    let server = KmlMcpRemoteServer::default();
    let Json(check) = server
        .check_text(Parameters(CheckTextRequest {
            content: "#Title\n".into(),
            locale: Some("fr".into()),
        }))
        .await
        .expect("check should succeed");
    assert!(check.issue_count > 0);
    assert_eq!(check.diagnostics[0].severity, "warning");

    let Json(fix) = server
        .fix_text(Parameters(FixTextRequest {
            content: "#Title\n".into(),
            locale: Some("en".into()),
        }))
        .await
        .expect("fix should succeed");
    assert_eq!(fix.content, "# Title\n");
    assert_eq!(fix.remaining_issue_count, 0);
}

#[tokio::test]
async fn remote_config_tool_returns_structured_results() {
    let server = KmlMcpRemoteServer::default();
    let valid = server
        .config_validate(Parameters(ConfigValidateRequest {
            config: json!({"default": false}),
            locale: Some("ja".into()),
        }))
        .await;
    assert!(valid.0.valid);
    let invalid = server
        .config_validate(Parameters(ConfigValidateRequest {
            config: json!({"MD999": true}),
            locale: Some("ja".into()),
        }))
        .await;
    assert!(!invalid.0.valid);
    assert_eq!(invalid.0.error_count, invalid.0.errors.len());
}

#[tokio::test]
async fn remote_rule_and_server_info_cover_error_paths() {
    let server = KmlMcpRemoteServer::new();
    let unknown = server
        .rule_get(Parameters(RuleGetRequest {
            rule_id: "NOPE".into(),
            locale: None,
        }))
        .await;
    assert!(unknown.is_err());
    let unknown_doc = server
        .rule_doc_get(Parameters(RuleDocRequest {
            rule_id: "NOPE".into(),
            locale: None,
        }))
        .await;
    assert!(unknown_doc.is_err());
    let info = server.get_info();
    assert_eq!(info.server_info.name, "kml-mcp-remote");
}
