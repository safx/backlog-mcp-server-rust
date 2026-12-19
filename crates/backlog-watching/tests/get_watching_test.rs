#![cfg(feature = "client")]

mod common;

use backlog_core::identifier::WatchingId;
use common::{
    assert_http_error, mock_error, setup_watching_api, watching_response, ERROR_STATUSES,
};
use serde_json::json;
use wiremock::{
    matchers::{method, path},
    Mock, ResponseTemplate,
};

#[tokio::test]
async fn test_get_watching_success() {
    let (server, api) = setup_watching_api().await;
    let mut response = watching_response(123, Some("Watching this important issue"));
    response["alreadyRead"] = json!(true);

    Mock::given(method("GET"))
        .and(path("/api/v2/watchings/123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;

    let watching = api.get(WatchingId::new(123)).await.unwrap();
    assert_eq!(watching.id, WatchingId::new(123));
    assert!(!watching.resource_already_read);
    assert!(watching.already_read);
    assert_eq!(
        watching.note.as_deref(),
        Some("Watching this important issue")
    );
    let issue = watching.issue.unwrap();
    assert_eq!(issue.issue_key.to_string(), "PROJ-123");
    assert_eq!(issue.summary, "Critical bug fix");
}

#[tokio::test]
async fn test_get_watching_minimal() {
    let (server, api) = setup_watching_api().await;
    let response = json!({
        "id": 456,
        "type": "issue",
        "created": "2024-01-01T00:00:00Z",
        "updated": "2024-01-15T00:00:00Z"
    });
    Mock::given(method("GET"))
        .and(path("/api/v2/watchings/456"))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;

    let watching = api.get(456).await.unwrap();
    assert_eq!(watching.id, WatchingId::new(456));
    assert!(!watching.resource_already_read);
    assert!(!watching.already_read);
    assert!(watching.note.is_none());
    assert!(watching.issue.is_none());
}

#[tokio::test]
async fn get_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) = mock_error("GET", "/api/v2/watchings/999", status).await;
        assert_http_error(api.get(999).await.unwrap_err(), status);
    }
}
