#![cfg(feature = "watching")]

mod common;

use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path},
};

fn watching() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(serde_json::json!({
        "id": 12345, "type": "issue", "note": "Important issue", "alreadyRead": true,
        "created": "2025-03-01T09:00:00Z", "updated": "2025-03-03T10:00:00Z"
    }))
}

#[tokio::test]
async fn get_uses_the_configured_client_and_shows_the_note() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/watchings/12345"))
        .and(header("backlog-api-key", "dummy"))
        .respond_with(watching())
        .expect(1)
        .mount(&server)
        .await;
    let output = common::run(&server, &["watching", "get", "12345"]).await;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!(
            "Watching ID: 12345\nType: Issue\nAlready Read: true\nResource Already Read: false\n",
            "Note: Important issue\nCreated: 2025-03-01 09:00:00\nUpdated: 2025-03-03 10:00:00\n"
        )
    );
}

#[cfg(feature = "watching_writable")]
#[tokio::test]
async fn add_preserves_the_issue_key_and_note() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/watchings"))
        .and(wiremock::matchers::body_string(
            "issueIdOrKey=PROJECT-123&note=Important+issue",
        ))
        .respond_with(watching())
        .expect(1)
        .mount(&server)
        .await;
    let output = common::run(
        &server,
        &[
            "watching",
            "add",
            "PROJECT-123",
            "--note",
            "Important issue",
        ],
    )
    .await;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        output.stdout,
        b"Successfully added watching with ID: 12345\n"
    );
}
