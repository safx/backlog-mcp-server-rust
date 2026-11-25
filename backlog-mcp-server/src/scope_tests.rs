//! Tools refuse a project outside `BACKLOG_PROJECTS` before any request reaches it, so the
//! answer cannot tell the caller what exists there.

use crate::access_control::AccessControl;
use crate::error::Error;
use crate::file::{bridge as file_bridge, request::GetSharedFilesListRequest};
#[cfg(feature = "issue_writable")]
use crate::issue::request::AddIssueRequest;
use crate::issue::{
    bridge as issue_bridge,
    request::{GetIssueDetailsRequest, GetRelatedIssuesRequest},
};
use crate::wiki::{bridge as wiki_bridge, request::GetWikiListRequest};
use backlog_api_client::client::BacklogApiClient;
use std::sync::Arc;
use tokio::sync::Mutex;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

fn client(server: &MockServer) -> BacklogApiClient {
    BacklogApiClient::new(&server.uri())
        .unwrap()
        .with_api_key("dummy")
}

fn shared_client(server: &MockServer) -> Arc<Mutex<BacklogApiClient>> {
    Arc::new(Mutex::new(client(server)))
}

fn public_only() -> AccessControl {
    AccessControl::for_test(Some(vec!["PUBLIC".parse().unwrap()]))
}

/// Mounts a GET on `endpoint` that must never be called.
async fn never_called(server: &MockServer, endpoint: &str) {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(0)
        .mount(server)
        .await;
}

#[tokio::test]
async fn shared_file_path_cannot_leave_the_checked_project() {
    let server = MockServer::start().await;
    never_called(&server, "/api/v2/projects/SECRET/files/metadata/").await;

    for traversal in [
        "../../../SECRET/files/metadata/",
        "..\\..\\..\\SECRET\\files\\metadata\\",
    ] {
        let result = file_bridge::get_shared_files_list_tool(
            shared_client(&server),
            GetSharedFilesListRequest {
                project_id_or_key: "PUBLIC".to_string(),
                path: traversal.to_string(),
                order: None,
                offset: None,
                count: None,
            },
            &public_only(),
        )
        .await;

        assert!(result.is_err(), "{traversal} was not refused");
    }
}

#[tokio::test]
async fn wiki_search_is_not_run_in_an_out_of_scope_project() {
    let server = MockServer::start().await;
    never_called(&server, "/api/v2/wikis").await;

    let result = wiki_bridge::get_wiki_list(
        &client(&server),
        GetWikiListRequest {
            project_id_or_key: Some("SECRET".to_string()),
            keyword: Some("codename".to_string()),
        },
        &public_only(),
    )
    .await;

    assert!(matches!(
        result.err(),
        Some(Error::ProjectAccessDenied { .. })
    ));
}

#[tokio::test]
async fn out_of_scope_issue_key_is_refused_before_the_fetch() {
    let server = MockServer::start().await;
    never_called(&server, "/api/v2/issues/SECRET-1").await;
    never_called(&server, "/api/v2/issues/SECRET-2").await;

    let details = issue_bridge::get_issue_details(
        shared_client(&server),
        GetIssueDetailsRequest {
            issue_key: "SECRET-1".to_string(),
        },
        &public_only(),
    )
    .await;
    assert!(matches!(
        details.err(),
        Some(Error::ProjectAccessDenied { .. })
    ));

    let related = issue_bridge::get_related_issues_impl(
        shared_client(&server),
        GetRelatedIssuesRequest {
            issue_id_or_key: "SECRET-2".to_string(),
        },
        &public_only(),
    )
    .await;
    assert!(matches!(
        related.err(),
        Some(Error::ProjectAccessDenied { .. })
    ));
}

#[cfg(feature = "issue_writable")]
#[tokio::test]
async fn out_of_scope_project_key_is_refused_before_the_lookup_in_issue_add() {
    let server = MockServer::start().await;
    never_called(&server, "/api/v2/projects/SECRET").await;

    let result = issue_bridge::add_issue_impl(
        shared_client(&server),
        AddIssueRequest {
            project_id_or_key: "SECRET".to_string(),
            summary: "summary".to_string(),
            issue_type_id: 1,
            priority_id: 2,
            description: None,
            custom_fields: None,
        },
        &public_only(),
    )
    .await;

    assert!(matches!(
        result.err(),
        Some(Error::ProjectAccessDenied { .. })
    ));
}
