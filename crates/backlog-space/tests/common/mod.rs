use backlog_client::test_utils::setup_client;
use backlog_space::api::SpaceApi;
use wiremock::{MockServer, ResponseTemplate};

pub async fn setup_space_api(mock_server: &MockServer) -> SpaceApi {
    SpaceApi::new(setup_client(mock_server).await)
}

pub fn api_error(status: u16, code: i64, message: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(serde_json::json!({
        "errors": [{"message": message, "code": code, "moreInfo": ""}]
    }))
}
