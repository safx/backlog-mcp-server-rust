#![cfg(all(feature = "star", feature = "star_writable"))]

mod common;

use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_string, method, path},
};

#[tokio::test]
async fn add_sends_only_the_target_id() {
    let server = MockServer::start().await;
    for (args, form) in [
        (&["issue", "123"][..], "issueId=123"),
        (&["comment", "123", "456"], "commentId=456"),
        (&["wiki", "99"], "wikiId=99"),
        (&["pr", "13"], "pullRequestId=13"),
        (&["pr-comment", "14"], "pullRequestCommentId=14"),
    ] {
        Mock::given(method("POST"))
            .and(path("/api/v2/stars"))
            .and(body_string(form))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        let output = common::run(&server, &[&["star", "add"][..], args].concat()).await;
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"Star added successfully\n");
    }
}

#[tokio::test]
async fn delete_sends_the_star_id_in_the_path() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/v2/stars/42"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    let output = common::run(&server, &["star", "delete", "42"]).await;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"Star deleted successfully\n");
}
