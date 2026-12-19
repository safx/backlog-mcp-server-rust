use backlog_api_core::Error;
use backlog_client::Client;
use backlog_watching::WatchingApi;
use serde_json::{json, Value};
use wiremock::{
    matchers::{method, path},
    Mock, MockServer, ResponseTemplate,
};

pub async fn setup_watching_api() -> (MockServer, WatchingApi) {
    let server = MockServer::start().await;
    let client = Client::new(&server.uri())
        .expect("valid mock server URL")
        .with_api_key("dummy_api_key");
    (server, WatchingApi::new(client))
}

pub fn watching_response(id: u32, note: Option<&str>) -> Value {
    let developer = json!({
        "id": 2, "userId": "developer", "name": "Developer",
        "roleType": 2, "lang": "ja", "mailAddress": "dev@example.com"
    });
    let mut response = json!({
        "id": id,
        "resourceAlreadyRead": false,
        "type": "issue",
        "issue": {
            "id": 456,
            "projectId": 1,
            "issueKey": "PROJ-123",
            "keyId": 123,
            "issueType": {
                "id": 1, "projectId": 1, "name": "Bug", "color": "#990000", "displayOrder": 0
            },
            "summary": "Critical bug fix",
            "description": "This needs immediate attention",
            "resolution": null,
            "priority": { "id": 3, "name": "High" },
            "status": {
                "id": 1, "projectId": 1, "name": "Open", "color": "#ed8077", "displayOrder": 1000
            },
            "assignee": developer,
            "category": [],
            "versions": [],
            "milestone": [],
            "startDate": null,
            "dueDate": "2024-02-01",
            "estimatedHours": 8.0,
            "actualHours": null,
            "parentIssueId": null,
            "createdUser": {
                "id": 1, "userId": "admin", "name": "Administrator",
                "roleType": 1, "lang": "ja", "mailAddress": "admin@example.com"
            },
            "created": "2024-01-01T09:00:00Z",
            "updatedUser": developer,
            "updated": "2024-01-15T14:30:00Z",
            "customFields": [],
            "attachments": [],
            "sharedFiles": [],
            "stars": []
        },
        "lastContentUpdated": "2024-01-15T14:30:00Z",
        "created": "2024-01-10T10:00:00Z",
        "updated": "2024-01-15T14:30:00Z"
    });
    if let Some(note) = note {
        response["note"] = json!(note);
    }
    response
}

pub const ERROR_STATUSES: [u16; 4] = [401, 403, 404, 500];

fn error_details(status: u16) -> (i64, &'static str) {
    match status {
        400 => (14, "You cannot add same watching twice."),
        401 => (11, "Authentication failure."),
        403 => (11, "Permission denied."),
        404 => (13, "No watching found."),
        500 => (1, "Internal server error"),
        _ => panic!("unexpected status {status}"),
    }
}

pub async fn mock_error(
    verb: &'static str,
    endpoint: &str,
    status: u16,
) -> (MockServer, WatchingApi) {
    let (server, api) = setup_watching_api().await;
    let (code, message) = error_details(status);
    let body = json!({"errors": [{"code": code, "message": message, "moreInfo": ""}]});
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
    let (code, message) = error_details(status);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, code);
    assert_eq!(errors[0].message, message);
}
