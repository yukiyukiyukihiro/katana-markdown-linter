use super::*;
use serde_json::json;

#[test]
fn invalid_updates_preserve_open_document_and_report_the_error() {
    let doc = json!({"uri":"file:///test.md"});
    let input = [
        request(1, "initialize", json!({"capabilities":{}})),
        notification(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":doc["uri"],"text":"#Title\r\nText\n\n\n"}}),
        ),
        notification("textDocument/didOpen", json!({"textDocument":doc})),
        notification(
            "textDocument/didChange",
            json!({"textDocument":doc,"contentChanges":[{"text":""},{}]}),
        ),
        request(2, "textDocument/formatting", json!({"textDocument":doc})),
        request(3, "shutdown", Value::Null),
    ]
    .into_iter()
    .map(frame)
    .collect::<String>();
    let output = run_lsp(&input);
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);
    let logged = messages
        .iter()
        .filter(|message| {
            message["method"] == "window/logMessage" && message["params"]["type"] == 1
        })
        .count();
    assert_eq!(logged, 2);
    assert_eq!(
        response(&messages, 2)["result"][0]["newText"],
        "#Title\nText\n"
    );
}

#[test]
fn invalid_or_truncated_headers_are_not_a_clean_shutdown() {
    for frame in [
        "Content-Length: 2\r\n",
        "Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
        "Bad header\r\n\r\n",
    ] {
        assert!(!run_lsp(frame).status.success());
    }
}

fn reopen_frames(uri: &str) -> String {
    let open = |text| {
        frame(notification(
            "textDocument/didOpen",
            json!({"textDocument":{"uri":uri, "languageId":"markdown", "version":1, "text":text}}),
        ))
    };
    [
        frame(request(1, "initialize", json!({"capabilities":{}}))),
        open("#Title\n"),
        frame(notification(
            "textDocument/didClose",
            json!({"textDocument":{"uri":uri}}),
        )),
        open("# Title\n"),
        frame(request(2, "shutdown", Value::Null)),
        frame(notification("exit", Value::Null)),
    ]
    .concat()
}

#[test]
fn closing_a_document_clears_its_diagnostics_and_reopening_uses_new_text() {
    let uri = "file:///example/reopen.md";
    let output = run_lsp(&reopen_frames(uri));
    assert!(output.status.success());
    let messages = decode_messages(&output.stdout);
    let reported: Vec<_> = messages
        .iter()
        .filter(|m| m["method"] == "textDocument/publishDiagnostics" && m["params"]["uri"] == uri)
        .map(|m| m["params"]["diagnostics"].as_array().unwrap())
        .collect();
    assert_eq!(reported.len(), 3);
    assert!(reported[0].iter().any(|item| item["code"] == "MD018"));
    assert!(reported[1].is_empty());
    assert!(reported[2].is_empty());
}
