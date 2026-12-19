#![cfg(feature = "team")]

mod common;

use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

#[tokio::test]
async fn default_list_uses_table_output() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/teams"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(1)
        .mount(&server)
        .await;
    let output = common::run(&server, &["team", "list"]).await;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"No teams found.\n");
}

#[tokio::test]
async fn list_alias_forwards_pagination_and_quotes_csv() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/teams"))
        .and(query_param("order", "desc"))
        .and(query_param("offset", "3"))
        .and(query_param("count", "2"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                "id": 7, "name": "QA, \"R&D\"", "members": [],
                "created": "2024-01-01T00:00:00Z", "updated": "2024-01-02T00:00:00Z"
            }])),
        )
        .expect(1)
        .mount(&server)
        .await;
    let output = common::run(
        &server,
        &[
            "team", "ls", "-o", "desc", "-s", "3", "-c", "2", "-f", "csv",
        ],
    )
    .await;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!(
            "id,name,member_count,created,updated\n",
            "7,\"QA, \"\"R&D\"\"\",0,2024-01-01 00:00:00,2024-01-02 00:00:00\n"
        )
    );
}
