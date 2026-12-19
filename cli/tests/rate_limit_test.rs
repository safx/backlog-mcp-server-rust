#![cfg(feature = "rate-limit")]

mod common;

use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path},
};

#[tokio::test]
async fn rate_limits_use_the_configured_space_and_preserve_operation_order() {
    let server = MockServer::start().await;
    let limit = |n: u32| json!({"limit": n, "remaining": n - 1, "reset": 1705276800});
    Mock::given(method("GET"))
        .and(path("/api/v2/rateLimit"))
        .and(header("backlog-api-key", "dummy"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "rateLimit": {"read": limit(600), "update":limit(150), "search":limit(100), "icon":limit(60)}
        })))
        .expect(1).mount(&server).await;
    let output = common::run(&server, &["rate-limit", "get"]).await;
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    let mut sections = text.split("\n\n");
    assert_eq!(
        sections.next(),
        Some("Rate Limit Information:\n======================")
    );
    for (name, amount) in [
        ("Read", 600),
        ("Update", 150),
        ("Search", 100),
        ("Icon", 60),
    ] {
        let section = sections.next().unwrap();
        assert!(
            section.starts_with(&format!(
                "{name} Operations:\n  Limit:     {amount}\n  Remaining: {}\n  Reset:     2024-01-",
                amount - 1
            )),
            "{section}"
        );
    }
    assert!(sections.next().is_none());
}
