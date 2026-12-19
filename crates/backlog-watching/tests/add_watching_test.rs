#![cfg(all(feature = "client", feature = "writable"))]

mod common;

use backlog_core::{
    identifier::{IssueId, WatchingId},
    IssueKey,
};
use backlog_watching::AddWatchingParams;
use common::{
    assert_http_error, mock_error, setup_watching_api, watching_response, ERROR_STATUSES,
};
use wiremock::{
    matchers::{body_string, header, method, path},
    Mock, ResponseTemplate,
};

#[tokio::test]
async fn test_add_watching_with_issue_id() {
    let (server, api) = setup_watching_api().await;
    let mut response = watching_response(123, Some("Watching this issue"));
    response["lastContentUpdated"] = serde_json::Value::Null;

    Mock::given(method("POST"))
        .and(path("/api/v2/watchings"))
        .and(header("content-type", "application/x-www-form-urlencoded"))
        .and(body_string("issueIdOrKey=456&note=Watching+this+issue"))
        .respond_with(ResponseTemplate::new(201).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;

    let params = AddWatchingParams::new(IssueId::new(456)).with_note("Watching this issue");
    let watching = api.add(params).await.unwrap();
    assert_eq!(watching.id, WatchingId::new(123));
    assert_eq!(watching.note.as_deref(), Some("Watching this issue"));
    assert_eq!(watching.issue.unwrap().id, IssueId::new(456));
    assert!(watching.last_content_updated.is_none());
}

#[tokio::test]
async fn test_add_watching_with_issue_key() {
    let (server, api) = setup_watching_api().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/watchings"))
        .and(body_string("issueIdOrKey=PROJ-123"))
        .respond_with(ResponseTemplate::new(201).set_body_json(watching_response(456, None)))
        .expect(1)
        .mount(&server)
        .await;

    let params = AddWatchingParams::new("PROJ-123".parse::<IssueKey>().unwrap());
    let watching = api.add(params).await.unwrap();
    assert_eq!(watching.id, WatchingId::new(456));
    assert!(watching.note.is_none());
    assert_eq!(watching.issue.unwrap().issue_key.to_string(), "PROJ-123");
}

#[tokio::test]
async fn test_add_watching_already_exists() {
    let (_server, api) = mock_error("POST", "/api/v2/watchings", 400).await;
    let params = AddWatchingParams::new(IssueId::new(456));
    assert_http_error(api.add(params).await.unwrap_err(), 400);
}

#[tokio::test]
async fn add_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) = mock_error("POST", "/api/v2/watchings", status).await;
        let params = AddWatchingParams::new(IssueId::new(456));
        assert_http_error(api.add(params).await.unwrap_err(), status);
    }
}
