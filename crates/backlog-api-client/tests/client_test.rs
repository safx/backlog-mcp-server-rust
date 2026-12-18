//! Public API and request forwarding through `BacklogApiClient`.

use backlog_api_client::{ApiError, client::BacklogApiClient};

#[test]
fn accepts_http_and_https_base_urls() -> Result<(), ApiError> {
    for url in ["http://localhost:8080", "https://example.backlog.jp"] {
        BacklogApiClient::new(url)?
            .with_api_key(String::from("test-key"))
            .with_auth_token("token");
    }
    Ok(())
}

#[test]
fn invalid_base_urls_return_url_errors() {
    for url in [
        "",
        "not-a-valid-url",
        "example.backlog.jp",
        "https://[broken",
    ] {
        assert!(
            matches!(BacklogApiClient::new(url), Err(ApiError::Url(_))),
            "expected a URL error for {url:?}"
        );
    }
}

// Each accessor takes a shared reference and returns the publicly re-exported API by value.
#[cfg(feature = "issue")]
const _: fn(&BacklogApiClient) -> backlog_api_client::IssueApi = BacklogApiClient::issue;
#[cfg(feature = "project")]
const _: fn(&BacklogApiClient) -> backlog_api_client::ProjectApi = BacklogApiClient::project;
#[cfg(feature = "space")]
const _: fn(&BacklogApiClient) -> backlog_api_client::SpaceApi = BacklogApiClient::space;
#[cfg(feature = "user")]
const _: fn(&BacklogApiClient) -> backlog_api_client::UserApi = BacklogApiClient::user;
#[cfg(feature = "document")]
const _: fn(&BacklogApiClient) -> backlog_api_client::DocumentApi = BacklogApiClient::document;
#[cfg(feature = "git")]
const _: fn(&BacklogApiClient) -> backlog_api_client::GitApi = BacklogApiClient::git;
#[cfg(feature = "file")]
const _: fn(&BacklogApiClient) -> backlog_api_client::FileApi = BacklogApiClient::file;
#[cfg(feature = "wiki")]
const _: fn(&BacklogApiClient) -> backlog_api_client::WikiApi = BacklogApiClient::wiki;
#[cfg(feature = "activity")]
const _: fn(&BacklogApiClient) -> backlog_api_client::ActivityApi = BacklogApiClient::activity;
#[cfg(feature = "team")]
const _: fn(&BacklogApiClient) -> backlog_api_client::TeamApi = BacklogApiClient::team;
#[cfg(feature = "star")]
const _: fn(&BacklogApiClient) -> backlog_api_client::StarApi = BacklogApiClient::star;
#[cfg(feature = "rate-limit")]
const _: fn(&BacklogApiClient) -> backlog_api_client::RateLimitApi = BacklogApiClient::rate_limit;
#[cfg(feature = "watching")]
const _: fn(&BacklogApiClient) -> backlog_api_client::WatchingApi = BacklogApiClient::watching;
#[cfg(feature = "webhook")]
const _: fn(&BacklogApiClient) -> backlog_api_client::WebhookApi = BacklogApiClient::webhook;

#[cfg(any(feature = "issue", feature = "rate-limit"))]
mod requests {
    use super::*;
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{header, method, path, query_param_is_missing},
    };

    #[cfg(feature = "issue")]
    #[tokio::test]
    async fn issue_clients_keep_the_api_key_set_at_creation() -> Result<(), ApiError> {
        use backlog_api_client::backlog_issue::CountIssueParams;

        let server = MockServer::start().await;
        for (key, count) in [("first", 1), ("second", 2)] {
            Mock::given(method("GET"))
                .and(path("/api/v2/issues/count"))
                .and(header("Backlog-API-Key", key))
                .and(query_param_is_missing("apiKey"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({"count": count})))
                .expect(1)
                .mount(&server)
                .await;
        }

        let client = BacklogApiClient::new(&server.uri())?.with_api_key("first");
        let first = client.issue();
        let second = client.with_api_key(String::from("second")).issue();

        assert_eq!(
            first.count_issue(CountIssueParams::default()).await?.count,
            1
        );
        assert_eq!(
            second.count_issue(CountIssueParams::default()).await?.count,
            2
        );
        Ok(())
    }

    #[cfg(feature = "rate-limit")]
    #[tokio::test]
    async fn rate_limit_forwards_bearer_token_and_decodes_response() -> Result<(), ApiError> {
        let server = MockServer::start().await;
        let body = json!({
            "rateLimit": {
                "read": { "limit": 600, "remaining": 599, "reset": 1_234_567_890 },
                "update": { "limit": 150, "remaining": 150, "reset": 1_234_567_890 },
                "search": { "limit": 150, "remaining": 150, "reset": 1_234_567_890 },
                "icon": { "limit": 60, "remaining": 60, "reset": 1_234_567_890 }
            }
        });

        Mock::given(method("GET"))
            .and(path("/api/v2/rateLimit"))
            .and(header("Authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;

        let client = BacklogApiClient::new(&server.uri())?.with_auth_token("test-token");
        let response = client.rate_limit().get_rate_limit().await?;
        assert_eq!(response.rate_limit.read.limit, 600);
        Ok(())
    }

    #[cfg(feature = "rate-limit")]
    #[tokio::test]
    async fn chained_credentials_reach_the_server_and_preserve_api_errors() -> Result<(), ApiError>
    {
        let server = MockServer::start().await;
        let body = json!({
            "errors": [{"message": "Authentication failure", "code": 1, "moreInfo": ""}]
        });

        Mock::given(method("GET"))
            .and(path("/api/v2/rateLimit"))
            .and(header("Backlog-API-Key", "test-key"))
            .and(header("Authorization", "Bearer test-token"))
            .and(query_param_is_missing("apiKey"))
            .respond_with(ResponseTemplate::new(401).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;

        let client = BacklogApiClient::new(&server.uri())?
            .with_api_key("test-key")
            .with_auth_token("test-token");
        let err = client.rate_limit().get_rate_limit().await.unwrap_err();
        let ApiError::HttpStatus { status, errors, .. } = err else {
            panic!("unexpected error: {err:?}");
        };
        assert_eq!(status, 401);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, 1);
        assert_eq!(errors[0].message, "Authentication failure");
        assert_eq!(errors[0].more_info.as_deref(), Some(""));
        Ok(())
    }
}
