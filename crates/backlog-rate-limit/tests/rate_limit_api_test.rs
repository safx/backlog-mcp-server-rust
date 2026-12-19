#![cfg(feature = "client")]

mod common;

use backlog_api_core::{Error, Result};
use backlog_client::Client;
use backlog_rate_limit::RateLimitApi;
use common::rate_limit_json;
use serde_json::json;
use std::io;
use wiremock::{
    matchers::{header, method, path},
    Mock, MockServer, Request, ResponseTemplate,
};

async fn setup_api() -> (MockServer, RateLimitApi) {
    let server = MockServer::start().await;
    let client = Client::new(&server.uri())
        .expect("valid mock server URL")
        .with_api_key("test_api_key");
    (server, RateLimitApi::new(client))
}

#[tokio::test]
async fn test_get_rate_limit_success() -> Result<()> {
    let (server, api) = setup_api().await;
    let body = rate_limit_json();
    Mock::given(method("GET"))
        .and(path("/api/v2/rateLimit"))
        .and(header("Backlog-API-Key", "test_api_key"))
        .and(|req: &Request| req.url.query().is_none() && req.body.is_empty())
        .respond_with(ResponseTemplate::new(200).set_body_json(&body))
        .expect(1)
        .mount(&server)
        .await;

    let response = api.get_rate_limit().await?;
    assert_eq!(serde_json::to_value(response)?, body);
    Ok(())
}

#[tokio::test]
async fn test_get_rate_limit_api_error() {
    for (status, code, message) in [
        (401, 1, "No api key."),
        (403, 11, "Access denied."),
        (429, 13, "Too many requests."),
        (500, 0, "Internal server error"),
    ] {
        let (server, api) = setup_api().await;
        let body = json!({"errors": [{"code": code, "message": message, "moreInfo": ""}]});
        Mock::given(method("GET"))
            .and(path("/api/v2/rateLimit"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;

        let error = api.get_rate_limit().await.unwrap_err();
        let Error::HttpStatus {
            status: actual,
            errors,
            ..
        } = error
        else {
            panic!("expected HTTP {status}, got {error:?}");
        };
        assert_eq!(actual, status);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, code);
        assert_eq!(errors[0].message, message);
        assert_eq!(errors[0].more_info.as_deref(), Some(""));
    }
}

#[tokio::test]
async fn test_get_rate_limit_network_error() {
    let (server, api) = setup_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/rateLimit"))
        .respond_with_err(|_: &Request| io::Error::from(io::ErrorKind::ConnectionReset))
        .expect(1)
        .mount(&server)
        .await;

    assert!(matches!(api.get_rate_limit().await, Err(Error::Http(_))));
}
