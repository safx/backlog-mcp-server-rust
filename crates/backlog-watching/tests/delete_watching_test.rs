#![cfg(all(feature = "client", feature = "writable"))]

mod common;

use backlog_core::identifier::WatchingId;
use common::{
    assert_http_error, mock_error, setup_watching_api, watching_response, ERROR_STATUSES,
};
use wiremock::{
    matchers::{body_string, method, path},
    Mock, ResponseTemplate,
};

#[tokio::test]
async fn test_delete_watching_success() {
    let (server, api) = setup_watching_api().await;
    let note = "This was being watched";
    let mut response = watching_response(123, Some(note));
    response["resourceAlreadyRead"] = serde_json::json!(true);
    Mock::given(method("DELETE"))
        .and(path("/api/v2/watchings/123"))
        .and(body_string(""))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;

    let deleted = api.delete(WatchingId::new(123)).await.unwrap();
    assert_eq!(deleted.id, WatchingId::new(123));
    assert_eq!(deleted.note.as_deref(), Some(note));
    assert!(deleted.issue.is_some());
    assert!(deleted.resource_already_read);
    assert!(!deleted.already_read);
}

#[tokio::test]
async fn delete_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) = mock_error("DELETE", "/api/v2/watchings/999", status).await;
        assert_http_error(api.delete(999).await.unwrap_err(), status);
    }
}
