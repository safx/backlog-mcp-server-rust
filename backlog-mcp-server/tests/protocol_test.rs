mod common;

use common::{call, exchange};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn server_info_names_this_server_not_the_sdk() {
    let server = MockServer::start().await;
    let replies = exchange(&server, "", vec![]).await;
    assert_eq!(
        replies[0]["result"]["serverInfo"],
        json!({"name": "mcp-backlog-server", "version": env!("CARGO_PKG_VERSION")})
    );
}

#[tokio::test]
async fn tool_failures_are_results_for_the_model_and_unknown_tools_are_protocol_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/documents/count"))
        .respond_with(
            ResponseTemplate::new(404).set_body_json(
                json!({"errors":[{"message":"No project.","code":6,"moreInfo":""}]}),
            ),
        )
        .expect(1)
        .mount(&server)
        .await;
    let replies = exchange(
        &server,
        "",
        vec![
            call(
                2,
                "document_count_get",
                json!({"project_id_or_key": "NONE"}),
            ),
            call(3, "no_such_tool", json!({})),
        ],
    )
    .await;

    let failed = &replies[1];
    assert!(failed.get("error").is_none(), "{failed}");
    assert_eq!(failed["result"]["isError"], json!(true), "{failed}");
    let text = failed["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("HTTP 404") && text.contains("No project."),
        "{text}"
    );

    assert_eq!(replies[2]["error"]["code"], json!(-32602), "{}", replies[2]);
}

#[tokio::test]
async fn every_tool_declares_whether_it_modifies_backlog() {
    let server = MockServer::start().await;
    let replies = exchange(
        &server,
        "",
        vec![json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})],
    )
    .await;
    let tools = replies[1]["result"]["tools"].as_array().unwrap();
    assert!(!tools.is_empty());
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let annotations = &tool["annotations"];
        if name.ends_with("_get") || name.ends_with("_download") {
            assert_eq!(annotations["readOnlyHint"], json!(true), "{name}");
        } else {
            assert_ne!(annotations["readOnlyHint"], json!(true), "{name}");
            assert!(annotations["destructiveHint"].is_boolean(), "{name}");
        }
    }
    let annotations_of = |name: &str| -> Value {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .map(|tool| tool["annotations"].clone())
            .unwrap_or_default()
    };
    if cfg!(feature = "document_writable") {
        assert_eq!(
            annotations_of("document_delete")["destructiveHint"],
            json!(true)
        );
        assert_eq!(
            annotations_of("document_add")["destructiveHint"],
            json!(false)
        );
    }
}

#[tokio::test]
async fn writable_tools_are_listed_only_when_their_feature_is_enabled() {
    let server = MockServer::start().await;
    let replies = exchange(
        &server,
        "",
        vec![json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})],
    )
    .await;
    let tools = replies[1]["result"]["tools"].as_array().unwrap();
    let listed = |name: &str| tools.iter().any(|tool| tool["name"] == name);
    let writable_tools = [
        (cfg!(feature = "issue_writable"), "issue_add"),
        (cfg!(feature = "issue_writable"), "issue_update"),
        (cfg!(feature = "issue_writable"), "issue_comment_add"),
        (cfg!(feature = "issue_writable"), "issue_comment_update"),
        (cfg!(feature = "issue_writable"), "issue_related_issue_add"),
        (
            cfg!(feature = "issue_writable"),
            "issue_related_issue_remove",
        ),
        (cfg!(feature = "wiki_writable"), "wiki_update"),
        (cfg!(feature = "git_writable"), "git_pr_comment_add"),
        (cfg!(feature = "document_writable"), "document_add"),
    ];
    for (enabled, name) in writable_tools {
        assert_eq!(listed(name), enabled, "{name}");
    }
    assert!(listed("issue_details_get") && listed("wiki_details_get"));
}
