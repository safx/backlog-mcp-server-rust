use backlog_api_core::Error;
use backlog_client::Client;
use backlog_webhook::WebhookApi;
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

pub async fn setup_webhook_api() -> (MockServer, WebhookApi) {
    let server = MockServer::start().await;
    let client = Client::new(&server.uri())
        .expect("valid mock server URL")
        .with_api_key("test-api-key");
    (server, WebhookApi::new(client))
}

pub fn mock_single_webhook_response() -> Value {
    let user = json!({
        "id": 1,
        "userId": "admin",
        "name": "admin",
        "roleType": 1,
        "lang": "ja",
        "mailAddress": "test@example.com"
    });
    json!({
        "id": 1,
        "name": "webhook1",
        "description": "test webhook 1",
        "hookUrl": "http://example.com/webhook1",
        "allEvent": false,
        "activityTypeIds": [1, 2, 3, 4, 5],
        "createdUser": user,
        "created": "2023-01-01T00:00:00Z",
        "updatedUser": user,
        "updated": "2023-01-02T00:00:00Z"
    })
}

pub const ERROR_STATUSES: [u16; 4] = [401, 403, 404, 500];

pub async fn mock_error_response(
    verb: &'static str,
    endpoint: &str,
    status: u16,
) -> (MockServer, WebhookApi) {
    let (server, api) = setup_webhook_api().await;
    let (code, message) = match status {
        401 => (1, "Authentication required"),
        403 => (3, "Permission denied"),
        404 => (6, "No such resource"),
        500 => (5, "Internal server error"),
        _ => panic!("unexpected status {status}"),
    };
    let body = json!({"errors": [{"message": message, "code": code, "moreInfo": ""}]});
    Mock::given(method(verb))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;
    (server, api)
}

#[track_caller]
pub fn assert_http_error(error: Error, expected_status: u16) {
    let Error::HttpStatus { status, errors, .. } = error else {
        panic!("expected HTTP {expected_status}, got {error:?}");
    };
    assert_eq!(status, expected_status);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].more_info.as_deref(), Some(""));
}
