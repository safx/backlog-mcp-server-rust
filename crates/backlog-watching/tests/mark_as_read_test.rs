#![cfg(all(feature = "client", feature = "writable"))]

mod common;

use backlog_api_core::Error;
use backlog_core::identifier::WatchingId;
use common::{
    assert_http_error, mock_error, setup_watching_api, watching_response, ERROR_STATUSES,
};
use wiremock::{
    matchers::{body_string, method, path},
    Mock, ResponseTemplate,
};

#[tokio::test]
async fn marking_the_same_watching_as_read_twice_accepts_both_204_responses() {
    let (server, api) = setup_watching_api().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/watchings/123/markAsRead"))
        .and(body_string(""))
        .respond_with(ResponseTemplate::new(204))
        .expect(2)
        .mount(&server)
        .await;

    api.mark_as_read(WatchingId::new(123)).await.unwrap();
    api.mark_as_read(123).await.unwrap();
}

#[tokio::test]
async fn mark_as_read_rejects_a_200_response() {
    let (server, api) = setup_watching_api().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/watchings/123/markAsRead"))
        .respond_with(ResponseTemplate::new(200).set_body_json(watching_response(123, None)))
        .expect(1)
        .mount(&server)
        .await;

    let error = api.mark_as_read(123).await.unwrap_err();
    assert!(matches!(error, Error::UnexpectedStatus { status: 200, .. }));
}

#[tokio::test]
async fn mark_as_read_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) = mock_error("POST", "/api/v2/watchings/999/markAsRead", status).await;
        assert_http_error(api.mark_as_read(999).await.unwrap_err(), status);
    }
}
