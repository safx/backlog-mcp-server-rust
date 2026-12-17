#![cfg(all(feature = "client", feature = "writable"))]

mod common;

use backlog_api_core::{Error, Result};
use common::setup_user_api;
use serde_json::json;
use wiremock::matchers::{body_string, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MARK_ONE: &str = "/api/v2/notifications/123/markAsRead";
const MARK_ALL: &str = "/api/v2/notifications/markAsRead";

fn notification_post(endpoint: &str, response: ResponseTemplate) -> Mock {
    Mock::given(method("POST"))
        .and(path(endpoint))
        .and(body_string(""))
        .respond_with(response)
}

#[tokio::test]
async fn marking_the_same_notification_twice_accepts_no_content() -> Result<()> {
    let server = MockServer::start().await;
    let api = setup_user_api(&server).await;
    notification_post(MARK_ONE, ResponseTemplate::new(204))
        .expect(2)
        .mount(&server)
        .await;

    api.mark_notification_as_read(123u32).await?;
    api.mark_notification_as_read(123u32).await
}

#[tokio::test]
async fn resetting_unread_notifications_returns_each_count() -> Result<()> {
    let server = MockServer::start().await;
    let api = setup_user_api(&server).await;
    for count in [42, 0] {
        let response = ResponseTemplate::new(200).set_body_json(json!({"count": count}));
        notification_post(MARK_ALL, response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }

    assert_eq!(api.reset_unread_notification_count().await?.count, 42);
    assert_eq!(api.reset_unread_notification_count().await?.count, 0);
    Ok(())
}

fn error_response(status: u16, code: i64, message: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "errors": [{"message": message, "code": code, "moreInfo": ""}]
    }))
}

fn assert_api_error(error: Error, expected_status: u16, code: i64, message: &str) {
    let Error::HttpStatus { status, errors, .. } = error else {
        panic!("expected Backlog HTTP error, got {error:?}");
    };
    assert_eq!(status, expected_status);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, code);
    assert_eq!(errors[0].message, message);
}

#[tokio::test]
async fn mark_notification_as_read_preserves_api_errors() {
    for (status, code, message) in [
        (404, 7, "No notification found."),
        (401, 11, "Unauthorized"),
    ] {
        let server = MockServer::start().await;
        let api = setup_user_api(&server).await;
        notification_post(MARK_ONE, error_response(status, code, message))
            .expect(1)
            .mount(&server)
            .await;

        let error = api
            .mark_notification_as_read(123u32)
            .await
            .expect_err("mark should fail");
        assert_api_error(error, status, code, message);
    }
}

#[tokio::test]
async fn reset_unread_notification_count_preserves_api_errors() {
    for (status, code, message) in [(401, 11, "Unauthorized"), (500, 1, "Internal Server Error")] {
        let server = MockServer::start().await;
        let api = setup_user_api(&server).await;
        notification_post(MARK_ALL, error_response(status, code, message))
            .expect(1)
            .mount(&server)
            .await;

        let error = api
            .reset_unread_notification_count()
            .await
            .expect_err("reset should fail");
        assert_api_error(error, status, code, message);
    }
}
