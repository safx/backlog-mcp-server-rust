use backlog_client::Client;
use backlog_file::FileApi;
use wiremock::MockServer;

pub async fn setup_file_api() -> (MockServer, FileApi) {
    let server = MockServer::start().await;
    let client = Client::new(&server.uri()).expect("valid mock server URL");
    (server, FileApi::new(client))
}
