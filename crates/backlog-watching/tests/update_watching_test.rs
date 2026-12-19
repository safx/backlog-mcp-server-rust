#![cfg(all(feature = "client", feature = "writable"))]

mod common;

use backlog_core::identifier::WatchingId;
use backlog_watching::UpdateWatchingParams;
use common::{
    assert_http_error, mock_error, setup_watching_api, watching_response, ERROR_STATUSES,
};
use wiremock::{
    matchers::{body_string, header, method, path},
    Mock, ResponseTemplate,
};

#[tokio::test]
async fn test_update_watching_with_note() {
    let (server, api) = setup_watching_api().await;
    let note = "Updated watching note";
    Mock::given(method("PATCH"))
        .and(path("/api/v2/watchings/123"))
        .and(header("content-type", "application/x-www-form-urlencoded"))
        .and(body_string("note=Updated+watching+note"))
        .respond_with(ResponseTemplate::new(200).set_body_json(watching_response(123, Some(note))))
        .expect(1)
        .mount(&server)
        .await;

    let params = UpdateWatchingParams::new(WatchingId::new(123)).with_note(note);
    let watching = api.update(params).await.unwrap();
    assert_eq!(watching.id, WatchingId::new(123));
    assert_eq!(watching.note.as_deref(), Some(note));
}

#[tokio::test]
async fn test_update_watching_remove_note() {
    let (server, api) = setup_watching_api().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/watchings/456"))
        .and(body_string("note="))
        .respond_with(ResponseTemplate::new(200).set_body_json(watching_response(456, Some(""))))
        .expect(1)
        .mount(&server)
        .await;

    let params = UpdateWatchingParams::new(456).with_note("");
    let watching = api.update(params).await.unwrap();
    assert_eq!(watching.id, WatchingId::new(456));
    assert_eq!(watching.note.as_deref(), Some(""));
}

#[tokio::test]
async fn update_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) = mock_error("PATCH", "/api/v2/watchings/999", status).await;
        let params = UpdateWatchingParams::new(999).with_note("Updated note");
        assert_http_error(api.update(params).await.unwrap_err(), status);
    }
}
