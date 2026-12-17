use backlog_client::Client;
use backlog_team::api::TeamApi;
use wiremock::MockServer;

pub async fn setup_team_api() -> (MockServer, TeamApi) {
    let server = MockServer::start().await;
    let client = Client::new(&server.uri())
        .expect("valid mock server URL")
        .with_api_key("test-api-key");
    (server, TeamApi::new(client))
}
