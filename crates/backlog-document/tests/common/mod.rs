use backlog_client::test_utils::setup_client;
use backlog_document::api::DocumentApi;
use wiremock::MockServer;

/// Common test setup function
pub async fn setup_document_api(mock_server: &MockServer) -> DocumentApi {
    let client = setup_client(mock_server).await;
    DocumentApi::new(client)
}
