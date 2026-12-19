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
        (cfg!(feature = "document_writable"), "document_delete"),
        (cfg!(feature = "document_writable"), "document_update"),
        (cfg!(feature = "document_writable"), "document_tag_add"),
        (cfg!(feature = "document_writable"), "document_tag_remove"),
        (
            cfg!(feature = "document_writable"),
            "document_attachment_add",
        ),
        (
            cfg!(feature = "document_writable"),
            "document_content_update",
        ),
        (cfg!(feature = "document_writable"), "document_content_edit"),
    ];
    for (enabled, name) in writable_tools {
        assert_eq!(listed(name), enabled, "{name}");
    }
    assert!(listed("issue_details_get") && listed("wiki_details_get"));
}

#[tokio::test]
async fn downloads_reject_unknown_formats_before_contacting_backlog() {
    let server = MockServer::start().await;
    let downloads = [
        (
            "document_attachment_download",
            json!({"document_id": "a".repeat(32), "attachment_id": 1}),
        ),
        (
            "issue_attachment_download",
            json!({"issue_id_or_key":"TEST-1", "attachment_id": 1}),
        ),
        (
            "file_shared_download",
            json!({"project_id_or_key":"TEST", "shared_file_id": 1}),
        ),
        (
            "git_pr_attachment_download",
            json!({"project_id_or_key":"TEST", "repo_id_or_name":"repo", "pr_number":1, "attachment_id": 1}),
        ),
        (
            "wiki_attachment_download",
            json!({"wiki_id":1, "attachment_id": 1}),
        ),
    ];
    let requests = (2..)
        .zip(downloads)
        .map(|(id, (name, mut args))| {
            args["format"] = json!("TEXT");
            call(id, name, args)
        })
        .collect();
    let replies = exchange(&server, "", requests).await;
    for reply in &replies[1..] {
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        assert_eq!(
            reply["result"]["content"][0]["text"],
            "Invalid format 'TEXT'. Valid options: 'image', 'text', 'raw'"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

fn issue_fixture() -> Value {
    serde_json::from_str(include_str!(
        "../../crates/backlog-issue/tests/fixtures/issue.json"
    ))
    .unwrap()
}

#[tokio::test]
async fn comment_list_checks_the_same_issue_and_filters_user_details() {
    use wiremock::matchers::query_param;
    let server = MockServer::start().await;
    let issue = issue_fixture();
    Mock::given(method("GET"))
        .and(path("/api/v2/issues/MFP-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&issue))
        .expect(1)
        .mount(&server)
        .await;
    let comment = json!({
        "id": 1, "content": "hello", "changeLog": [], "createdUser": issue["createdUser"],
        "created": issue["created"], "updated": issue["updated"], "stars": [], "notifications": []
    });
    Mock::given(method("GET"))
        .and(path("/api/v2/issues/MFP-1/comments"))
        .and(query_param("count", "3"))
        .and(query_param("order", "desc"))
        .respond_with(ResponseTemplate::new(200).set_body_json([comment]))
        .expect(1)
        .mount(&server)
        .await;
    let request = call(
        2,
        "issue_comment_list_get",
        json!({"issue_id_or_key":" MFP-1 ", "count":3, "order":"DESC"}),
    );
    let replies = exchange(&server, "", vec![request]).await;
    let comments = common::content(&replies[1]);
    assert_eq!(comments[0]["content"], "hello");
    assert_eq!(comments[0]["createdUser"]["id"], issue["createdUser"]["id"]);
    assert!(comments[0]["createdUser"].get("mailAddress").is_none());
}

#[cfg(feature = "issue_writable")]
#[tokio::test]
async fn issue_update_resolves_options_and_keeps_repeated_values_in_order() {
    use wiremock::matchers::body_string;
    let server = MockServer::start().await;
    let issue = issue_fixture();
    Mock::given(method("GET"))
        .and(path("/api/v2/issues/MFP-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&issue))
        .expect(1)
        .mount(&server)
        .await;
    let fields: Vec<_> = (5..=8).map(|id| json!({
        "id": id, "projectId": 14165, "name": format!("Field{id}"), "typeId": id,
        "description": "", "required": false, "displayOrder": 0,
        "items": [{"id": 1, "name": "A", "displayOrder": 1}, {"id": 2, "name": "B", "displayOrder": 2}]
    })).collect();
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/14165/customFields"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fields))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/issues/MFP-1"))
        .and(body_string(concat!(
            "description=&customField_5=2&customField_5_otherValue=x%2By",
            "&customField_6=2&customField_6=1&customField_6=2&customField_6_otherValue=",
            "&customField_7=1&customField_7=2&customField_8=1"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(&issue))
        .expect(1)
        .mount(&server)
        .await;

    let update = call(
        2,
        "issue_update",
        json!({
            "issue_id_or_key": " MFP-1 ", "description": "",
            "custom_fields": {
                "Field5": {"name": "B", "other": "x+y"},
                "Field6": {"items": ["B", "A", "B"], "other": ""},
                "Field7": ["A", "B"], "Field8": "A"
            }
        }),
    );
    let replies = exchange(&server, "", vec![update]).await;
    assert_eq!(
        common::content(&replies[1]),
        json!({
            "issueKey":"MFP-1", "summary": issue["summary"], "status": issue["status"]["name"],
            "updated": issue["updated"]
        })
    );
}
