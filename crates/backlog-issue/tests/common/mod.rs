use backlog_client::test_utils::setup_client;
use backlog_issue::api::IssueApi;
use wiremock::MockServer;

/// Common test setup function
pub async fn setup_issue_api(mock_server: &MockServer) -> IssueApi {
    let client = setup_client(mock_server).await;
    IssueApi::new(client)
}
