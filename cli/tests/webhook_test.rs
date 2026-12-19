#![cfg(feature = "webhook")]

mod common;

use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

fn webhook() -> Value {
    let user = json!({
        "id": 1, "userId": "admin", "name": "Admin, QA", "roleType": 1,
        "lang": "ja", "mailAddress": "admin@example.com"
    });
    json!({
        "id": 42, "name": "Hook", "description": "A \"test\"",
        "hookUrl": "https://example.com/hook", "allEvent": false, "activityTypeIds": [2, 1],
        "createdUser": user, "created": "2024-01-01T00:00:00Z",
        "updatedUser": user, "updated": "2024-01-02T00:00:00Z"
    })
}

#[tokio::test]
async fn list_and_get_use_the_same_csv_columns() {
    let server = MockServer::start().await;
    for (args, endpoint, data) in [
        (
            &["webhook", "ls", "-p", "TEST", "-f", "csv"][..],
            "/api/v2/projects/TEST/webhooks",
            json!([webhook()]),
        ),
        (
            &["webhook", "get", "-p", "TEST", "-w", "42", "-f", "csv"],
            "/api/v2/projects/TEST/webhooks/42",
            webhook(),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(data))
            .expect(1)
            .mount(&server)
            .await;
        let output = common::run(&server, args).await;
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            concat!(
                "id,name,description,hook_url,all_event,activity_type_ids,created_user,created,updated_user,updated\n",
                "42,Hook,\"A \"\"test\"\"\",https://example.com/hook,false,2;1,",
                "\"Admin, QA\",2024-01-01 00:00:00,\"Admin, QA\",2024-01-02 00:00:00\n"
            )
        );
    }
}

#[cfg(feature = "webhook_writable")]
#[tokio::test]
async fn webhook_writes_forward_only_supplied_fields() {
    let server = MockServer::start().await;
    for (args, verb, endpoint, form) in [
        (
            &[
                "webhook",
                "add",
                "-p",
                "TEST",
                "-n",
                "Hook",
                "-u",
                "https://example.com/hook",
            ][..],
            "POST",
            "/api/v2/projects/TEST/webhooks",
            "name=Hook&hookUrl=https%3A%2F%2Fexample.com%2Fhook",
        ),
        (
            &[
                "webhook", "update", "-p", "TEST", "-w", "42", "--name", "New name",
            ],
            "PATCH",
            "/api/v2/projects/TEST/webhooks/42",
            "name=New+name",
        ),
        (
            &[
                "webhook",
                "update",
                "-p",
                "TEST",
                "-w",
                "42",
                "--all-event",
                "false",
                "--activity-type-ids",
                "2,1",
            ],
            "PATCH",
            "/api/v2/projects/TEST/webhooks/42",
            "allEvent=false&activityTypeId%5B%5D=2&activityTypeId%5B%5D=1",
        ),
        (
            &["webhook", "rm", "-p", "TEST", "-w", "42"],
            "DELETE",
            "/api/v2/projects/TEST/webhooks/42",
            "",
        ),
    ] {
        Mock::given(method(verb))
            .and(path(endpoint))
            .and(wiremock::matchers::body_string(form))
            .respond_with(ResponseTemplate::new(200).set_body_json(webhook()))
            .expect(1)
            .mount(&server)
            .await;
        let output = common::run(&server, args).await;
        assert!(output.status.success(), "{output:?}");
    }
}
