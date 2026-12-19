#![cfg(feature = "client")]

mod common;

use backlog_core::{
    ProjectKey,
    id::{ProjectId, UserId, WebhookId},
};
use backlog_webhook::Webhook;
use common::{
    ERROR_STATUSES, assert_http_error, mock_error_response, mock_single_webhook_response,
    setup_webhook_api,
};
use serde_json::{Value, json};
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path},
};

fn mock_webhook_list_response() -> Value {
    let user = json!({
        "id": 2,
        "userId": "user1",
        "name": "User 1",
        "roleType": 2,
        "lang": "en",
        "mailAddress": "user1@example.com"
    });
    json!([
        mock_single_webhook_response(),
        {
            "id": 2,
            "name": "webhook2",
            "description": "test webhook 2",
            "hookUrl": "http://example.com/webhook2",
            "allEvent": true,
            "activityTypeIds": [],
            "createdUser": user,
            "created": "2023-01-02T00:00:00Z",
            "updatedUser": user,
            "updated": "2023-01-02T00:00:00Z"
        }
    ])
}

#[tokio::test]
async fn test_get_webhook_list_success() {
    let (server, api) = setup_webhook_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/TEST/webhooks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_webhook_list_response()))
        .expect(1)
        .mount(&server)
        .await;

    let webhooks = api
        .get_webhook_list("TEST".parse::<ProjectKey>().unwrap())
        .await
        .unwrap();
    assert_eq!(webhooks.len(), 2);
    assert_eq!(
        webhooks[0],
        serde_json::from_value::<Webhook>(mock_single_webhook_response()).unwrap()
    );
    let second = &webhooks[1];
    assert_eq!(second.id, 2);
    assert_eq!(second.name, "webhook2");
    assert_eq!(second.description, "test webhook 2");
    assert_eq!(second.hook_url, "http://example.com/webhook2");
    assert!(second.all_event);
    assert!(second.activity_type_ids.is_empty());
}

#[tokio::test]
async fn test_get_webhook_list_empty() {
    let (server, api) = setup_webhook_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/123/webhooks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    let webhooks = api.get_webhook_list(ProjectId::new(123)).await.unwrap();
    assert!(webhooks.is_empty());
}

#[tokio::test]
async fn test_get_webhook_success() {
    let (server, api) = setup_webhook_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/TEST/webhooks/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_single_webhook_response()))
        .expect(1)
        .mount(&server)
        .await;

    let webhook = api
        .get_webhook("TEST".parse::<ProjectKey>().unwrap(), WebhookId::new(1))
        .await
        .unwrap();
    assert_eq!(webhook.id, 1);
    assert_eq!(webhook.name, "webhook1");
    assert_eq!(webhook.description, "test webhook 1");
    assert_eq!(webhook.hook_url, "http://example.com/webhook1");
    assert!(!webhook.all_event);
    assert_eq!(webhook.activity_type_ids, [1, 2, 3, 4, 5]);
    assert_eq!(webhook.created_user.id, UserId::new(1));
    assert_eq!(webhook.updated_user.id, UserId::new(1));
    let encoded = serde_json::to_value(&webhook).unwrap();
    assert_eq!(encoded["hookUrl"], webhook.hook_url);
    assert_eq!(encoded["allEvent"], false);
    assert_eq!(encoded["activityTypeIds"], json!([1, 2, 3, 4, 5]));
    assert_eq!(encoded["created"], "2023-01-01T00:00:00Z");
    assert_eq!(encoded["updated"], "2023-01-02T00:00:00Z");
}

#[tokio::test]
async fn test_get_webhook_list_error() {
    for status in ERROR_STATUSES {
        let (_server, api) =
            mock_error_response("GET", "/api/v2/projects/INVALID/webhooks", status).await;
        let error = api
            .get_webhook_list("INVALID".parse::<ProjectKey>().unwrap())
            .await
            .unwrap_err();
        assert_http_error(error, status);
    }
}

#[tokio::test]
async fn get_webhook_propagates_http_errors() {
    for status in ERROR_STATUSES {
        let (_server, api) =
            mock_error_response("GET", "/api/v2/projects/123/webhooks/456", status).await;
        let error = api.get_webhook(ProjectId::new(123), 456).await.unwrap_err();
        assert_http_error(error, status);
    }
}
