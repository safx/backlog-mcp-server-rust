#![cfg(feature = "issue")]

use std::process::Output;
mod common;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

async fn issue(server: &MockServer, args: &[&str]) -> Output {
    common::run(server, &[&["issue"][..], args].concat()).await
}

#[tokio::test]
async fn list_preserves_repeated_filters_and_calendar_dates() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/issues"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(1)
        .mount(&server)
        .await;
    let output = issue(
        &server,
        &[
            "list",
            "--project-id",
            "7",
            "--project-id",
            "3",
            "--project-id",
            "7",
            "--assignee-id",
            "9",
            "--status-id",
            "1",
            "--start-date-since",
            "2024-02-29",
            "--due-date-until",
            "2024-03-01",
        ],
    )
    .await;
    assert!(output.status.success(), "{output:?}");
    let requests = server.received_requests().await.unwrap();
    let query: Vec<_> = requests[0]
        .url
        .query_pairs()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    assert_eq!(
        query,
        [
            "projectId[]=7",
            "projectId[]=3",
            "projectId[]=7",
            "statusId[]=1",
            "assigneeId[]=9",
            "count=20",
            "startDateSince=2024-02-29",
            "dueDateUntil=2024-03-01",
        ]
    );
}

#[cfg(feature = "issue_writable")]
mod writable {
    use super::*;

    const CREATE: &[&str] = &[
        "create",
        "--project-id",
        "42",
        "--summary",
        "A + B",
        "--issue-type-id",
        "5",
        "--priority-id",
        "3",
    ];

    async fn submit(verb: &str, endpoint: &str, args: &[&str]) -> String {
        let server = MockServer::start().await;
        Mock::given(method(verb))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                include_str!("../../crates/backlog-issue/tests/fixtures/issue.json"),
                "application/json",
            ))
            .expect(1)
            .mount(&server)
            .await;
        let output = issue(&server, args).await;
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("Issue Key: MFP-1"));
        let requests = server.received_requests().await.unwrap();
        String::from_utf8(requests[0].body.clone()).unwrap()
    }

    #[tokio::test]
    async fn create_keeps_repeated_ids_and_custom_fields_in_order() {
        let mut args = CREATE.to_vec();
        args.extend([
            "--category-ids",
            "8, 2,8",
            "--milestone-ids",
            "6, 4",
            "--custom-field",
            "9:text:old",
            "--custom-field",
            "9:text:new",
            "--custom-field",
            "5:multiple_list:4,1,4:a+b",
        ]);
        let body = submit("POST", "/api/v2/issues", &args).await;
        assert_eq!(
            body,
            concat!(
                "projectId=42&summary=A+%2B+B&issueTypeId=5",
                "&categoryId%5B%5D=8&categoryId%5B%5D=2&categoryId%5B%5D=8",
                "&milestoneId%5B%5D=6&milestoneId%5B%5D=4&priorityId=3",
                "&customField_5=4&customField_5=1&customField_5=4&customField_5_otherValue=a%2Bb&customField_9=new"
            )
        );
    }

    #[tokio::test]
    async fn update_reads_custom_fields_from_json_and_preserves_empty_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fields.json");
        std::fs::write(&path, r#"{"4":{"type":"radio","id":7,"other_value":""}}"#).unwrap();
        let body = submit(
            "PATCH",
            "/api/v2/issues/MFP-1",
            &[
                "update",
                "MFP-1",
                "--description",
                "",
                "--custom-fields-json",
                path.to_str().unwrap(),
            ],
        )
        .await;
        assert_eq!(
            body,
            "description=&customField_4=7&customField_4_otherValue="
        );
    }

    #[tokio::test]
    async fn create_sends_due_date() {
        let mut args = CREATE.to_vec();
        args.extend(["--due-date", "2024-02-29"]);
        let body = submit("POST", "/api/v2/issues", &args).await;
        assert_eq!(
            body,
            "projectId=42&summary=A+%2B+B&dueDate=2024-02-29&issueTypeId=5&priorityId=3"
        );
    }

    #[tokio::test]
    async fn update_sends_due_date() {
        let body = submit(
            "PATCH",
            "/api/v2/issues/MFP-1",
            &["update", "MFP-1", "--due-date", "2024-02-29"],
        )
        .await;
        assert_eq!(body, "dueDate=2024-02-29");
    }

    #[tokio::test]
    async fn invalid_write_options_fail_before_sending_a_partial_issue() {
        let server = MockServer::start().await;
        for (flag, value) in [
            ("--category-ids", "1,no"),
            ("--milestone-ids", "2,"),
            ("--due-date", "2025-02-29"),
        ] {
            let mut args = CREATE.to_vec();
            args.extend([flag, value]);
            let output = issue(&server, &args).await;
            assert!(!output.status.success());
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(flag),
                "{output:?}"
            );
        }
        assert!(server.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn comment_and_attachment_writes_accept_numeric_issue_ids() {
        let server = MockServer::start().await;
        let issue: serde_json::Value = serde_json::from_str(include_str!(
            "../../crates/backlog-issue/tests/fixtures/issue.json"
        ))
        .unwrap();
        let comment = serde_json::json!({
            "id": 2, "content": "new", "changeLog": [], "createdUser": issue["createdUser"],
            "created": issue["created"], "updated": issue["updated"], "stars": [], "notifications": []
        });
        for (verb, resource, response) in [
            ("PATCH", "comments/2", &comment),
            ("DELETE", "comments/2", &comment),
            ("DELETE", "attachments/6317", &issue["attachments"][0]),
        ] {
            Mock::given(method(verb))
                .and(path(format!("/api/v2/issues/913/{resource}")))
                .respond_with(ResponseTemplate::new(200).set_body_json(response))
                .expect(1)
                .mount(&server)
                .await;
        }
        for args in [
            &[
                "update-comment",
                "--issue-id",
                "913",
                "--comment-id",
                "2",
                "--content",
                "new",
            ][..],
            &["delete-comment", "--issue-id", "913", "--comment-id", "2"],
            &[
                "delete-attachment",
                "--issue-id",
                "913",
                "--attachment-id",
                "6317",
            ],
        ] {
            let output = super::issue(&server, args).await;
            assert!(output.status.success(), "{output:?}");
        }
    }
}
