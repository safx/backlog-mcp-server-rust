#![cfg(all(feature = "client", feature = "writable"))]

mod common;

use backlog_core::{
    ProjectKey,
    id::{ActivityTypeId, ProjectId, WebhookId},
};
use common::{
    ERROR_STATUSES, assert_http_error, mock_error_response, mock_single_webhook_response,
    setup_webhook_api,
};
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{body_string, method, path},
};

#[tokio::test]
async fn test_add_webhook_success() {
    let (server, api) = setup_webhook_api().await;
    Mock::given(method("POST"))
        .and(path("/api/v2/projects/TEST/webhooks"))
        .and(body_string(concat!(
            "name=New+Webhook&hookUrl=https%3A%2F%2Fexample.com%2Fwebhook",
            "&description=New+hook&allEvent=true&activityTypeId%5B%5D=2&activityTypeId%5B%5D=1"
        )))
        .respond_with(ResponseTemplate::new(201).set_body_json(mock_single_webhook_response()))
        .expect(1)
        .mount(&server)
        .await;

    let params = api
        .add_webhook("TEST".parse::<ProjectKey>().unwrap())
        .name("New Webhook")
        .hook_url("https://example.com/webhook")
        .description("New hook")
        .all_event(true)
        .activity_type_ids(vec![ActivityTypeId::new(2), ActivityTypeId::new(1)])
        .build()
        .unwrap();
    let webhook = api.execute_add_webhook(params).await.unwrap();
    assert_eq!(webhook.id, 1);
    assert_eq!(webhook.name, "webhook1");
}

#[tokio::test]
async fn test_update_webhook_success() {
    let (server, api) = setup_webhook_api().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v2/projects/123/webhooks/1"))
        .and(body_string(
            "name=Updated+Webhook&allEvent=false&activityTypeId%5B%5D=1&activityTypeId%5B%5D=4",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_single_webhook_response()))
        .expect(1)
        .mount(&server)
        .await;

    let params = api
        .update_webhook(ProjectId::new(123), 1)
        .name("Updated Webhook")
        .all_event(false)
        .activity_type_ids(vec![ActivityTypeId::new(1), ActivityTypeId::new(4)])
        .build()
        .unwrap();
    let webhook = api.execute_update_webhook(params).await.unwrap();
    assert_eq!(webhook.id, 1);
}

#[tokio::test]
async fn test_delete_webhook_success() {
    let (server, api) = setup_webhook_api().await;
    Mock::given(method("DELETE"))
        .and(path("/api/v2/projects/TEST/webhooks/1"))
        .and(body_string(""))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_single_webhook_response()))
        .expect(1)
        .mount(&server)
        .await;

    let webhook = api
        .delete_webhook("TEST".parse::<ProjectKey>().unwrap(), WebhookId::new(1))
        .await
        .unwrap();
    assert_eq!(webhook.id, 1);
    assert_eq!(webhook.name, "webhook1");
}

#[tokio::test]
async fn add_webhook_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) =
            mock_error_response("POST", "/api/v2/projects/INVALID/webhooks", status).await;
        let params = api
            .add_webhook("INVALID".parse::<ProjectKey>().unwrap())
            .name("New Webhook")
            .hook_url("https://example.com/webhook")
            .build()
            .unwrap();
        let error = api.execute_add_webhook(params).await.unwrap_err();
        assert_http_error(error, status);
    }
}

#[tokio::test]
async fn update_webhook_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) =
            mock_error_response("PATCH", "/api/v2/projects/123/webhooks/999", status).await;
        let params = api
            .update_webhook(ProjectId::new(123), 999)
            .name("Updated Webhook")
            .build()
            .unwrap();
        let error = api.execute_update_webhook(params).await.unwrap_err();
        assert_http_error(error, status);
    }
}

#[tokio::test]
async fn delete_webhook_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) =
            mock_error_response("DELETE", "/api/v2/projects/123/webhooks/999", status).await;
        let error = api
            .delete_webhook(ProjectId::new(123), 999)
            .await
            .unwrap_err();
        assert_http_error(error, status);
    }
}
