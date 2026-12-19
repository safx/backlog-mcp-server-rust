#![cfg(feature = "team")]

mod common;

use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn icon_requires_a_destination_and_writes_the_downloaded_bytes() {
    let server = MockServer::start().await;
    let invalid = common::run(&server, &["team", "icon", "123"]).await;
    assert_eq!(invalid.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("--output"));
    assert!(server.received_requests().await.unwrap().is_empty());

    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("team.png");
    let icon = b"\x89PNG\r\n\x1a\n";
    Mock::given(method("GET"))
        .and(path("/api/v2/teams/123/icon"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(icon.as_slice(), "image/png"))
        .expect(2)
        .mount(&server)
        .await;
    for flag in ["--output", "-o"] {
        let output = common::run(
            &server,
            &["team", "icon", "123", flag, file.to_str().unwrap()],
        )
        .await;
        assert!(output.status.success(), "{output:?}");
        assert_eq!(std::fs::read(&file).unwrap(), icon);
    }
}
