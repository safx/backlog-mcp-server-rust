use backlog_client::Client;
use backlog_document::api::DocumentApi;
use wiremock::MockServer;

pub fn setup_document_api(mock_server: &MockServer) -> DocumentApi {
    let client = Client::new(&mock_server.uri()).expect("valid mock server URL");
    DocumentApi::new(client)
}
