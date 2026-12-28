use super::*;

fn request(server: &mut LspServer, method: &str, params: Value) -> Value {
    let msg = json!({"id":4, "method":method, "params":params});
    let mut reply = server.handle_message(msg).unwrap();
    assert_eq!(reply.len(), 1);
    assert_eq!(reply[0]["id"], 4);
    reply.remove(0)
}

#[test]
fn formatting_and_actions_recover_after_correcting_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".markdownlint.json");
    let uri = Url::from_file_path(dir.path().join("note.md")).unwrap();
    let file = json!({"textDocument":{"uri":uri.as_str(),"text":"#Title\r\nText\n\n\n"}});
    let mut server = LspServer::default();
    let init = request(&mut server, "initialize", json!({}));
    assert_eq!(init["result"]["capabilities"]["positionEncoding"], "utf-16");
    notify(&mut server, "didOpen", file.clone());
    std::fs::write(&path, "{").unwrap();
    for method in ["formatting", "rangeFormatting", "codeAction"] {
        let reply = request(&mut server, &format!("textDocument/{method}"), file.clone());
        assert_eq!(reply["error"]["code"], -32603);
    }
    std::fs::write(&path, "{}").unwrap();
    let config = Url::from_file_path(path).unwrap();
    let changes = json!({"changes":[{"uri":config.as_str()}]});
    let events = server
        .handle_notification("workspace/didChangeWatchedFiles", changes)
        .unwrap();
    assert_eq!(events[0]["method"], "textDocument/publishDiagnostics");
    assert_edits(&mut server, file);
    assert_eq!(
        request(&mut server, "shutdown", Value::Null)["result"],
        Value::Null
    );
    assert!(server.shutdown_requested);
}

fn assert_edits(server: &mut LspServer, mut file: Value) {
    let full = request(server, "textDocument/formatting", file.clone());
    assert_eq!(full["result"][0]["newText"], "#Title\nText\n");
    file["range"] = json!({"start":{"line":1,"character":0},"end":{"line":4,"character":0}});
    let range = request(server, "textDocument/rangeFormatting", file.clone());
    assert_eq!(range["result"][0]["newText"], "Text\n");
    let actions = request(server, "textDocument/codeAction", file);
    assert!(!actions["result"].as_array().unwrap().is_empty());
}

#[test]
fn valid_frame_exactly_fills_available_space() {
    let expected = b"Content-Length: 2\r\n\r\n{}";
    let mut bytes = vec![0; expected.len()];
    LspProtocol::write_message(&mut &mut bytes[..], &json!({})).unwrap();
    assert_eq!(bytes, expected);
}

#[test]
fn range_formatting_of_an_already_clean_line_has_no_edits() {
    let mut server = LspServer::default();
    let uri = "untitled:clean";
    server
        .documents
        .insert(uri.to_owned(), "First\nSecond\n".to_owned());
    let data = json!({"textDocument":{"uri":uri},
        "range":{"start":{"line":0,"character":0},"end":{"line":1,"character":0}}});
    assert_eq!(
        request(&mut server, "textDocument/rangeFormatting", data)["result"],
        json!([])
    );
}
