#![cfg(feature = "writable")]

use backlog_api_core::{IntoRequest, Result};
use backlog_core::identifier::{CommentId, IssueId, StarId};
use backlog_star::{AddStarParams, DeleteStarParams};
use serde_json::{json, to_value};

fn star_targets() -> [(AddStarParams, &'static str, &'static str); 5] {
    [
        (AddStarParams::issue(123), "issueId", "123"),
        (
            AddStarParams::comment(IssueId::new(123), CommentId::new(456)),
            "commentId",
            "456",
        ),
        (AddStarParams::wiki(789), "wikiId", "789"),
        (AddStarParams::pull_request(0), "pullRequestId", "0"),
        (
            AddStarParams::pull_request_comment(u32::MAX),
            "pullRequestCommentId",
            "4294967295",
        ),
    ]
}

#[test]
fn add_star_sends_exactly_one_target_id() -> Result<()> {
    let base = "https://example.backlog.jp".parse()?;
    for (params, key, value) in star_targets() {
        let owned: Vec<(String, String)> = (&params).into();
        assert_eq!(owned, [(key.to_owned(), value.to_owned())]);
        assert_eq!(to_value(params.to_form())?, json!([[key, value]]));

        let request = params.to_http_request(&base)?;
        assert_eq!(request.method(), "POST");
        assert_eq!(request.uri().path(), "/api/v2/stars");
        assert_eq!(request.uri().query(), None);
        assert_eq!(
            request.headers()["content-type"],
            "application/x-www-form-urlencoded"
        );
        assert_eq!(request.body(), format!("{key}={value}").as_bytes());
    }
    Ok(())
}

#[test]
fn delete_star_sends_the_star_id_only_in_the_path() -> Result<()> {
    let params = DeleteStarParams::new(StarId::new(42));
    assert_eq!(to_value(params.to_form())?, json!([]));

    let request = params.to_http_request(&"https://example.backlog.jp".parse()?)?;
    assert_eq!(request.method(), "DELETE");
    assert_eq!(request.uri().path(), "/api/v2/stars/42");
    assert_eq!(request.uri().query(), None);
    assert_eq!(
        request.headers()["content-type"],
        "application/x-www-form-urlencoded"
    );
    assert!(request.body().is_empty());
    Ok(())
}

#[cfg(feature = "client")]
mod client {
    use super::*;
    use backlog_api_core::Error;
    use backlog_client::Client;
    use backlog_star::StarApi;
    use wiremock::{
        matchers::{body_bytes, header, method, path},
        Mock, MockServer, Request, ResponseTemplate,
    };

    async fn setup() -> Result<(MockServer, StarApi)> {
        let server = MockServer::start().await;
        let api = StarApi::new(Client::new(&server.uri())?);
        Ok((server, api))
    }

    async fn expect_request(
        server: &MockServer,
        params: &impl IntoRequest,
        response: ResponseTemplate,
    ) -> Result<()> {
        let request = params.to_http_request(&server.uri().parse()?)?;
        Mock::given(method(request.method().as_str()))
            .and(path(request.uri().path()))
            .and(|req: &Request| req.url.query().is_none())
            .and(header("content-type", "application/x-www-form-urlencoded"))
            .and(body_bytes(request.into_body()))
            .respond_with(response)
            .expect(1)
            .mount(server)
            .await;
        Ok(())
    }

    #[tokio::test]
    async fn client_sends_the_same_forms_and_accepts_no_content() -> Result<()> {
        let (server, api) = setup().await?;
        for (params, ..) in star_targets() {
            expect_request(&server, &params, ResponseTemplate::new(204)).await?;
            api.add_star(params).await?;
        }

        let delete = DeleteStarParams::new(42);
        expect_request(&server, &delete, ResponseTemplate::new(204)).await?;
        api.delete_star(delete).await
    }

    #[tokio::test]
    async fn client_rejects_success_without_the_expected_204() -> Result<()> {
        let (server, api) = setup().await?;
        let add = AddStarParams::issue(123);
        let delete = DeleteStarParams::new(42);
        let response = ResponseTemplate::new(200).set_body_string("OK");
        expect_request(&server, &add, response.clone()).await?;
        expect_request(&server, &delete, response).await?;

        for err in [
            api.add_star(add).await.unwrap_err(),
            api.delete_star(delete).await.unwrap_err(),
        ] {
            assert!(err.to_string().contains("Unexpected HTTP status 200"));
            assert!(
                matches!(err, Error::UnexpectedStatus { status: 200, ref body } if body == "OK"),
                "unexpected error: {err:?}"
            );
        }
        Ok(())
    }

    #[tokio::test]
    async fn add_star_preserves_backlog_errors() -> Result<()> {
        for (status, code, message) in [
            (401, 11, "Authentication failure."),
            (403, 11, "You do not have permission to add a star."),
            (404, 7, "No issue found."),
            (409, 17, "You have already added a star."),
            (500, 1, "Internal server error"),
        ] {
            let (server, api) = setup().await?;
            let params = AddStarParams::issue(999);
            let body = json!({"errors": [{"message": message, "code": code, "moreInfo": ""}]});
            let response = ResponseTemplate::new(status).set_body_json(body);
            expect_request(&server, &params, response).await?;

            let err = api.add_star(params).await.unwrap_err();
            assert!(err.to_string().contains(message));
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

    #[tokio::test]
    async fn delete_star_preserves_http_errors() -> Result<()> {
        for status in [401, 403, 404, 500] {
            let (server, api) = setup().await?;
            let params = DeleteStarParams::new(42);
            let body = json!({"errors": [{"message": "error", "code": 6, "moreInfo": ""}]});
            let response = ResponseTemplate::new(status).set_body_json(body);
            expect_request(&server, &params, response).await?;

            let err = api.delete_star(params).await.unwrap_err();
            assert!(
                matches!(err, Error::HttpStatus { status: actual, .. } if actual == status),
                "unexpected error for HTTP {status}: {err:?}"
            );
        }
        Ok(())
    }
}
