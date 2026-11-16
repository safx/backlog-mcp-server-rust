mod common;

use common::{call, content, exchange};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

const ID: &str = "01939983409c79d5a06a49859789e38f";

#[tokio::test]
async fn tool_registration_schema_and_feature_flags() {
    let server = MockServer::start().await;
    for prefix in ["test_", ""] {
        let response = exchange(
            &server,
            prefix,
            vec![json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})],
        )
        .await;
        let tools = response[1]["result"]["tools"].as_array().unwrap();
        let lookup = |name: &str| {
            tools
                .iter()
                .find(|tool| tool["name"] == format!("{prefix}{name}"))
        };
        for name in ["document_list_get", "document_count_get"] {
            assert!(lookup(name).is_some());
        }
        for name in [
            "document_tag_add",
            "document_tag_remove",
            "document_add",
            "document_delete",
        ] {
            assert_eq!(
                lookup(name).is_some(),
                cfg!(feature = "document_writable"),
                "{name}"
            );
        }
        let list_schema = &lookup("document_list_get").unwrap()["inputSchema"];
        assert_eq!(list_schema["properties"]["count"]["minimum"], json!(1));
        assert_eq!(list_schema["properties"]["count"]["maximum"], json!(100));
        assert_eq!(
            list_schema["properties"]["project_ids"]["minItems"],
            json!(1)
        );
        let schema_text = serde_json::to_string(list_schema).unwrap();
        for value in ["created", "updated", "asc", "desc"] {
            assert!(schema_text.contains(&format!("\"{value}\"")));
        }
        assert_eq!(
            lookup("document_count_get").unwrap()["inputSchema"]["required"],
            json!(["project_id_or_key"])
        );
        #[cfg(feature = "document_writable")]
        {
            let schema = &lookup("document_tag_add").unwrap()["inputSchema"];
            assert_eq!(schema["properties"]["tag_names"]["minItems"], json!(1));
            let required = schema["required"].as_array().unwrap();
            assert!(
                required.contains(&json!("document_id")) && required.contains(&json!("tag_names"))
            );
        }
    }
}

#[tokio::test]
async fn read_tools_call_the_api_and_return_json() {
    let server = MockServer::start().await;
    let document: Value = serde_json::from_str(include_str!(
        "../../crates/backlog-document/tests/fixtures/document.json"
    ))
    .unwrap();
    Mock::given(method("GET"))
        .and(path("/api/v2/documents"))
        .and(query_param("offset", "0"))
        .and(query_param("keyword", "設計"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([document])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/documents/count"))
        .and(query_param("projectIdOrKey", "123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"count":11})))
        .expect(1)
        .mount(&server)
        .await;
    let responses = exchange(
        &server,
        "test_",
        vec![
            call(2, "test_document_list_get", json!({"keyword":"設計"})),
            call(
                3,
                "test_document_count_get",
                json!({"project_id_or_key":"123"}),
            ),
            call(4, "test_document_list_get", json!({"count":0})),
        ],
    )
    .await;
    assert_eq!(content(&responses[1])[0]["id"], json!(ID));
    let listed = &content(&responses[1])[0];
    assert!(listed.get("json").is_none() && listed.get("plain").is_none());
    assert_eq!(listed["matches"], json!(""));
    assert_eq!(
        listed["createdUser"],
        json!({"id": 1, "userId": "test", "name": "Test"})
    );
    assert_eq!(content(&responses[2]), json!({"count":11}));
    assert_eq!(
        responses[3]["result"]["isError"],
        json!(true),
        "{}",
        responses[3]
    );
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn tag_tools_handle_tag_arrays_and_empty_204() {
    let server = MockServer::start().await;
    let document: Value = serde_json::from_str(include_str!(
        "../../crates/backlog-document/tests/fixtures/document.json"
    ))
    .unwrap();
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/documents/{ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(document))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/api/v2/documents/{ID}/tags")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id":11,"name":"設計"}])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/api/v2/documents/{ID}/tags")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    let args = json!({"document_id":ID,"tag_names":["設計","要確認"]});
    let replies = exchange(
        &server,
        "test_",
        vec![
            call(2, "test_document_tag_add", args.clone()),
            call(3, "test_document_tag_remove", args),
        ],
    )
    .await;
    assert_eq!(content(&replies[1]), json!([{"id":11,"name":"設計"}]));
    assert_eq!(content(&replies[2]), json!({"success":true}));
    let requests = server.received_requests().await.unwrap();
    for req in requests
        .iter()
        .filter(|req| req.url.path().ends_with("/tags"))
    {
        assert_eq!(
            String::from_utf8_lossy(&req.body)
                .matches("tagNames%5B%5D=")
                .count(),
            2
        );
    }
}

#[cfg(not(feature = "document_writable"))]
#[tokio::test]
async fn disabled_tag_tools_cannot_be_called() {
    let server = MockServer::start().await;
    let replies = exchange(
        &server,
        "test_",
        vec![
            call(
                2,
                "test_document_tag_add",
                json!({"document_id":ID,"tag_names":["tag"]}),
            ),
            call(
                3,
                "test_document_tag_remove",
                json!({"document_id":ID,"tag_names":["tag"]}),
            ),
        ],
    )
    .await;
    for reply in &replies[1..] {
        assert!(reply.get("error").is_some(), "{reply}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
