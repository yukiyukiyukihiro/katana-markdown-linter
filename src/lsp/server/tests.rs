use super::*;
use crate::lsp::LspUri;
use url::Url;

#[test]
fn frames_distinguish_clean_eof_from_malformed_input() {
    assert_eq!(LspProtocol::read_message(&mut &b""[..]).unwrap(), None);
    for (mut wire, expected) in [
        (&b"\xff\n"[..], "failed to read LSP header"),
        (
            b"Content-Type: text/plain\r\n\r\n",
            "missing Content-Length",
        ),
        (b"Content-Length: -1\n\n", "invalid Content-Length"),
        (b"Content-Length: 2\n\n{", "failed to read LSP payload"),
        (b"Content-Length: 1\n\n{", "failed to parse LSP payload"),
        (b"Size: 100\n", "incomplete LSP headers"),
        (
            b"Content-Length: 1\nContent-Length: 2\n\n",
            "duplicate Content-Length",
        ),
    ] {
        let error = LspProtocol::read_message(&mut wire).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
    let mut short = [0; 3];
    assert!(LspProtocol::write_message(&mut &mut short[..], &json!({})).is_err());
}

#[test]
fn only_requests_get_method_errors() {
    let mut server = LspServer::default();
    for msg in [
        json!({"method":"initialized"}),
        json!({"method":"custom"}),
        json!({"id":1, "result":null}),
        json!({"id":1, "error":{}}),
    ] {
        assert!(server.handle_message(msg).unwrap().is_empty());
    }
    for (msg, code) in [
        (json!({"id":3}), -32600),
        (json!({"id":3,"method":"custom"}), -32601),
    ] {
        let reply = server.handle_message(msg).unwrap();
        assert_eq!(reply[0]["error"]["code"], code);
        assert_eq!(reply[0]["id"], 3);
    }
    assert!(server
        .handle_notification("exit", Value::Null)
        .unwrap()
        .is_empty());
    assert!(server.exit_requested);
}

#[test]
fn closed_files_have_no_edits_or_diagnostics() {
    let mut server = LspServer::default();
    let params = json!({"textDocument":{"uri":"untitled:missing"}});
    for method in ["formatting", "rangeFormatting", "codeAction"] {
        let message = json!({"id":2,"method":format!("textDocument/{method}"),"params":params});
        assert_eq!(
            server.handle_message(message).unwrap()[0]["result"],
            json!([])
        );
    }
    assert!(server
        .handle_notification("textDocument/didSave", params)
        .unwrap()
        .is_empty());
    assert!(!config::is_config_file(""));
    assert_eq!(
        LspUri::path("untitled:my%20doc.md"),
        std::path::PathBuf::from("untitled:my doc.md")
    );
}

fn notify(server: &mut LspServer, method: &str, params: Value) -> Vec<Value> {
    server
        .handle_notification(&format!("textDocument/{method}"), params)
        .unwrap()
}

#[test]
fn partial_changes_leave_the_last_full_snapshot_intact() {
    let root = tempfile::tempdir().unwrap();
    let uri = Url::from_file_path(root.path().join("title.md"))
        .unwrap()
        .to_string();
    let mut server = LspServer::default();
    let doc = json!({"uri":uri, "text":"# Title\n"});
    notify(&mut server, "didOpen", json!({"textDocument":doc}));
    for changes in [
        json!([]),
        json!([{"text":"partial"},{"range":{},"text":"fragment"}]),
    ] {
        let errors = notify(
            &mut server,
            "didChange",
            json!({"textDocument":doc,"contentChanges":changes}),
        );
        assert_eq!(errors[0]["method"], "window/logMessage");
        assert_eq!(server.documents[&uri], "# Title\n");
    }
    check_full_sync(&mut server, &uri, &doc);
}

fn check_full_sync(server: &mut LspServer, uri: &str, doc: &Value) {
    let missing = notify(server, "didSave", json!({}));
    assert!(missing[0]["params"]["message"]
        .as_str()
        .unwrap()
        .contains("missing document URI"));
    let changes = json!([{"text":"old"},{"text":"#Title\n"}]);
    let result = notify(
        server,
        "didChange",
        json!({"textDocument":doc, "contentChanges":changes}),
    );
    assert_eq!(server.documents[uri], "#Title\n");
    assert!(result[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["code"] == "MD018"));
}

#[test]
fn saved_settings_refresh_the_same_document_and_deduplicate_config_errors() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(".markdownlint.json");
    let uri = Url::from_file_path(root.path().join("title.md"))
        .unwrap()
        .to_string();
    let config = Url::from_file_path(&path).unwrap().to_string();
    let file = json!({"textDocument":{"uri":uri,"text":"#Title\n"}});
    let settings = json!({"textDocument":{"uri":config}});
    let mut server = LspServer::default();
    let open = notify(&mut server, "didOpen", file.clone());
    assert_ne!(open[0]["params"]["diagnostics"], json!([]));
    std::fs::write(&path, "{").unwrap();
    let first = notify(&mut server, "didSave", settings.clone());
    assert_eq!(first[1]["method"], "window/showMessage");
    let second = notify(&mut server, "didSave", file);
    assert_eq!(second.len(), 1);
    assert_eq!(
        second[0]["params"]["diagnostics"][0]["code"],
        "config-error"
    );
    std::fs::write(&path, r#"{"default":false}"#).unwrap();
    let fixed = notify(&mut server, "didSave", settings);
    assert_eq!(fixed[0]["params"]["diagnostics"], json!([]));
}

#[test]
fn unrelated_watched_files_trigger_no_diagnostics() {
    let mut server = LspServer::default();
    let uri = "untitled:example";
    let events = server
        .handle_notification(
            "workspace/didChangeWatchedFiles",
            json!({"changes":[{"uri":uri}]}),
        )
        .unwrap();
    assert!(events.is_empty());
}

#[test]
fn frame_failures_after_header_and_at_flush_are_reported() {
    let mut header = [0; b"Content-Length: 2\r\n\r\n".len()];
    assert!(LspProtocol::write_message(&mut &mut header[..], &json!({})).is_err());
    assert_eq!(&header, b"Content-Length: 2\r\n\r\n");
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut buffered = std::io::BufWriter::new(std::fs::File::open(file.path()).unwrap());
    assert!(LspProtocol::write_message(&mut buffered, &json!({})).is_err());
}

#[test]
fn incomplete_notifications_are_logged_without_replacing_open_files() {
    let mut server = LspServer::default();
    for (method, params) in [
        ("didChange", json!({"textDocument":{"uri":"file:///a"}})),
        ("didOpen", json!({})),
        ("didClose", json!({})),
        ("didChange", json!({})),
    ] {
        let result = server
            .handle_notification(&format!("textDocument/{method}"), params)
            .unwrap();
        assert_eq!(result[0]["method"], "window/logMessage");
        assert!(server.documents.is_empty());
    }
}

#[path = "request_tests.rs"]
mod requests;
