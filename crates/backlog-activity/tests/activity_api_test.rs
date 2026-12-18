use backlog_activity::{GetActivityParams, api::get_activity::GetActivityResponse};
use backlog_api_core::{IntoRequest, Result, parse_response};
use backlog_core::identifier::ActivityId;
use serde_json::{Value, json};

#[test]
fn activity_id_is_only_in_the_request_path() -> Result<()> {
    let base = "https://example.backlog.jp".parse()?;
    for (id, expected) in [
        (0, "/api/v2/activities/0"),
        (12_345, "/api/v2/activities/12345"),
        (u32::MAX, "/api/v2/activities/4294967295"),
    ] {
        let params = GetActivityParams {
            activity_id: ActivityId::new(id),
        };
        assert_eq!(params.path(), expected);
        assert_eq!(serde_json::to_value(params.to_query())?, json!({}));

        let request = params.to_http_request(&base)?;
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri().path(), expected);
        assert_eq!(request.uri().query(), None);
        assert!(request.body().is_empty());
    }
    Ok(())
}

fn activity_json() -> Value {
    json!({
        "id": 12345,
        "project": {"id": 101, "name": "Test Project"},
        "type": 1,
        "content": {"id": 456, "key_id": 789, "summary": "Test issue"},
        "notifications": [{"id": 91, "alreadyRead": false, "reason": 3}],
        "createdUser": {
            "id": 42,
            "userId": "testuser",
            "name": "Test User",
            "roleType": 2,
            "lang": "ja",
            "mailAddress": "test@example.com",
            "lastLoginTime": null
        },
        "created": "2024-01-01T10:00:00Z"
    })
}

#[test]
fn response_preserves_event_fields_and_notifications() -> Result<()> {
    let body = activity_json();
    let activity: GetActivityResponse = parse_response(200, &serde_json::to_vec(&body)?)?;

    assert_eq!(activity.id, ActivityId::new(12_345));
    assert_eq!(activity.project_id(), Some(101));
    assert_eq!(activity.content["key_id"], 789);
    assert_eq!(serde_json::to_value(activity)?, body);
    Ok(())
}

#[cfg(feature = "client")]
mod client {
    use super::*;
    use backlog_activity::ActivityApi;
    use backlog_api_core::Error;
    use backlog_client::Client;
    use wiremock::{
        Mock, MockServer, Request, ResponseTemplate,
        matchers::{method, path},
    };

    #[tokio::test]
    async fn get_activity_matches_the_http_request_and_response() -> Result<()> {
        let server = MockServer::start().await;
        let activity_id = ActivityId::new(12_345);
        let request = GetActivityParams { activity_id }.to_http_request(&server.uri().parse()?)?;
        let body = activity_json();
        Mock::given(method(request.method().as_str()))
            .and(path(request.uri().path()))
            .and(|req: &Request| req.url.query().is_none() && req.body.is_empty())
            .respond_with(ResponseTemplate::new(200).set_body_json(&body))
            .expect(1)
            .mount(&server)
            .await;

        let api = ActivityApi::new(Client::new(&server.uri())?);
        let activity = api.get_activity(activity_id).await?;
        let expected: GetActivityResponse = parse_response(200, &serde_json::to_vec(&body)?)?;
        assert_eq!(activity, expected);
        Ok(())
    }

    #[tokio::test]
    async fn get_activity_preserves_http_status_and_backlog_error_details() -> Result<()> {
        for (status, code, message) in [
            (401, 11, "Unauthorized"),
            (403, 13, "Forbidden"),
            (404, 5, "No activity found"),
            (500, 99, "Internal Server Error"),
        ] {
            let server = MockServer::start().await;
            let body = json!({
                "errors": [{"message": message, "code": code, "moreInfo": ""}]
            });
            Mock::given(method("GET"))
                .and(path("/api/v2/activities/99999"))
                .respond_with(ResponseTemplate::new(status).set_body_json(body))
                .expect(1)
                .mount(&server)
                .await;

            let api = ActivityApi::new(Client::new(&server.uri())?);
            let err = api.get_activity(99_999_u32).await.unwrap_err();
            let Error::HttpStatus {
                status: actual,
                errors,
                ..
            } = err
            else {
                panic!("expected HTTP {status}, got {err:?}");
            };
            assert_eq!(actual, status);
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0].code, code);
            assert_eq!(errors[0].message, message);
            assert_eq!(errors[0].more_info.as_deref(), Some(""));
        }
        Ok(())
    }
}
