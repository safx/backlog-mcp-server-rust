mod common;

use backlog_api_core::{parse_response, ApiRateLimit, Error, IntoRequest, Result};
use backlog_rate_limit::{GetRateLimitParams, GetRateLimitResponse, RateLimitInfo};
use common::rate_limit_json;
use serde_json::{json, Value};

#[test]
fn get_has_no_query_body_or_credentials() -> Result<()> {
    let params = GetRateLimitParams::new();
    assert_eq!(serde_json::to_value(&params)?, Value::Null);
    assert_eq!(serde_json::to_value(params.to_query())?, Value::Null);

    let base = "https://example.com/".parse()?;
    let request = params.to_http_request(&base)?;
    assert_eq!(request.method(), "GET");
    assert_eq!(request.uri(), "https://example.com/api/v2/rateLimit");
    assert_eq!(request.headers()["accept"], "application/json");
    assert!(!request.headers().contains_key("backlog-api-key"));
    assert!(!request.headers().contains_key("authorization"));
    assert!(!request.headers().contains_key("content-type"));
    assert_eq!(request.body().as_slice(), b"");
    Ok(())
}

#[test]
fn response_preserves_each_operation_and_the_rate_limit_envelope() -> Result<()> {
    let body = rate_limit_json();
    let response: GetRateLimitResponse = parse_response(200, &serde_json::to_vec(&body)?)?;
    let limit = |limit, remaining, reset| ApiRateLimit {
        limit,
        remaining,
        reset,
    };
    assert_eq!(
        response.rate_limit,
        RateLimitInfo {
            read: limit(600, 598, 1_603_881_873),
            update: limit(150, 149, 1_603_881_874),
            search: limit(150, 150, 1_603_881_875),
            icon: limit(60, 59, 1_603_881_876),
        }
    );
    assert_eq!(serde_json::to_value(response)?, body);
    Ok(())
}

#[test]
fn missing_and_null_categories_are_rejected() {
    let mut body = rate_limit_json();
    body["rateLimit"].as_object_mut().unwrap().remove("search");
    let mut null_search = body.clone();
    null_search["rateLimit"]["search"] = Value::Null;

    for invalid in [json!({}), json!({"rateLimit": null}), body, null_search] {
        let bytes = serde_json::to_vec(&invalid).unwrap();
        assert!(matches!(
            parse_response::<GetRateLimitResponse>(200, &bytes),
            Err(Error::Json(_))
        ));
    }
}
