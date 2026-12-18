use backlog_api_core::Error;
use backlog_client::Client;
use backlog_core::{ProjectIdOrKey, RepositoryIdOrName};
use backlog_git::GitApi;
use serde_json::{Value, json};
use wiremock::MockServer;

pub async fn setup_git_api() -> (MockServer, GitApi) {
    let server = MockServer::start().await;
    let client = Client::new(&server.uri()).expect("valid mock server URL");
    (server, GitApi::new(client))
}

pub fn project() -> ProjectIdOrKey {
    "TEST".parse().unwrap()
}

pub fn repository() -> RepositoryIdOrName {
    "test-repo".parse().unwrap()
}

pub fn pull_request() -> Value {
    json!({
        "id": 1, "projectId": 100, "repositoryId": 1, "number": 1,
        "summary": "Test PR", "description": "Test description",
        "base": "main", "branch": "feature/test",
        "status": {"id": 1, "name": "Open"},
        "assignee": null, "issue": null, "baseCommit": null, "branchCommit": null,
        "closeAt": null, "mergeAt": null,
        "createdUser": null, "created": "2023-01-01T00:00:00Z",
        "updatedUser": null, "updated": "2023-01-01T00:00:00Z"
    })
}

pub fn comment(content: &str) -> Value {
    json!({
        "id": 1, "content": content, "changeLog": [],
        "createdUser": {
            "id": 1, "userId": "admin", "name": "admin", "roleType": 1,
            "lang": "ja", "mailAddress": "admin@example.com", "lastLoginTime": null
        },
        "created": "2023-01-01T00:00:00Z", "updated": "2023-01-01T00:00:00Z",
        "stars": [], "notifications": []
    })
}

pub fn assert_api_error(error: &Error, status: u16, code: i64, message: &str) {
    let Error::HttpStatus {
        status: actual,
        errors,
        ..
    } = error
    else {
        panic!("unexpected API error: {error:?}");
    };
    assert_eq!(*actual, status);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, code);
    assert_eq!(errors[0].message, message);
}
