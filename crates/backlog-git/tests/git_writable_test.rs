#![cfg(all(feature = "client", feature = "writable"))]

mod common;

mod writable_tests {
    use super::common::{
        assert_api_error, comment, project, pull_request, repository, setup_git_api,
    };
    use backlog_core::identifier::{
        Identifier, IssueId, PullRequestAttachmentId, PullRequestCommentId, PullRequestNumber,
        UserId,
    };
    use backlog_git::api::{
        AddPullRequestCommentParams, AddPullRequestParams, DeletePullRequestAttachmentParams,
        UpdatePullRequestCommentParams, UpdatePullRequestParams,
    };
    use serde_json::json;
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, ResponseTemplate};

    #[tokio::test]
    async fn test_add_pull_request_success() {
        let (mock_server, api) = setup_git_api().await;

        Mock::given(method("POST"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests",
            ))
            .and(body_string_contains("summary=Test+PR"))
            .and(body_string_contains("description=Test+description"))
            .and(body_string_contains("base=main"))
            .and(body_string_contains("branch=feature%2Ftest"))
            .respond_with(ResponseTemplate::new(201).set_body_json(pull_request()))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params = AddPullRequestParams::new(
            project(),
            repository(),
            "Test PR",
            "Test description",
            "main",
            "feature/test",
        );

        let result = api.add_pull_request(params).await;
        let pull_request = result.expect("add_pull_request should succeed");
        assert_eq!(pull_request.summary, "Test PR");
        assert_eq!(pull_request.number.value(), 1);
    }

    #[tokio::test]
    async fn test_add_pull_request_with_optional_params() {
        let (mock_server, api) = setup_git_api().await;
        let mut feature = pull_request();
        feature["summary"] = json!("Feature PR");
        feature["description"] = json!("New feature");
        feature["branch"] = json!("feature/new");
        feature["assignee"] = json!({
            "id": 456, "userId": "user456", "name": "User 456", "roleType": 2,
            "lang": "ja", "mailAddress": "user456@example.com", "lastLoginTime": null
        });
        feature["issue"] = json!({"id": 123});

        Mock::given(method("POST"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests",
            ))
            .and(body_string_contains("issueId=123"))
            .and(body_string_contains("assigneeId=456"))
            .and(body_string_contains("notifiedUserId%5B%5D=789"))
            .respond_with(ResponseTemplate::new(201).set_body_json(feature))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params = AddPullRequestParams::new(
            project(),
            repository(),
            "Feature PR",
            "New feature",
            "main",
            "feature/new",
        )
        .issue_id(IssueId::new(123))
        .assignee_id(UserId::new(456))
        .notified_user_ids(vec![UserId::new(789)]);

        let result = api.add_pull_request(params).await;
        let pull_request = result.expect("add_pull_request with optional params should succeed");
        assert_eq!(pull_request.summary, "Feature PR");
        assert_eq!(pull_request.related_issue.unwrap().id, IssueId::new(123));
        assert_eq!(pull_request.assignee.unwrap().id, UserId::new(456));
    }

    #[tokio::test]
    async fn test_add_pull_request_comment_success() {
        let (mock_server, api) = setup_git_api().await;

        Mock::given(method("POST"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests/1/comments",
            ))
            .and(body_string_contains("content=Test+comment"))
            .respond_with(ResponseTemplate::new(201).set_body_json(comment("Test comment")))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params = AddPullRequestCommentParams::new(
            project(),
            repository(),
            PullRequestNumber::new(1),
            "Test comment",
        );

        let result = api.add_pull_request_comment(params).await;
        let comment = result.expect("add_pull_request_comment should succeed");
        assert_eq!(comment.content, "Test comment");
    }

    #[tokio::test]
    async fn test_update_pull_request_success() {
        let (mock_server, api) = setup_git_api().await;
        let mut updated = pull_request();
        updated["summary"] = json!("Updated PR");
        updated["description"] = json!("Updated description");

        Mock::given(method("PATCH"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests/1",
            ))
            .and(body_string_contains("summary=Updated+PR"))
            .respond_with(ResponseTemplate::new(200).set_body_json(updated))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params =
            UpdatePullRequestParams::new(project(), repository(), PullRequestNumber::new(1))
                .summary("Updated PR")
                .description("Updated description");

        let result = api.update_pull_request(params).await;
        let pull_request = result.expect("update_pull_request should succeed");
        assert_eq!(pull_request.summary, "Updated PR");
    }

    #[tokio::test]
    async fn test_update_pull_request_comment_success() {
        let (mock_server, api) = setup_git_api().await;

        Mock::given(method("PATCH"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests/1/comments/1",
            ))
            .and(body_string_contains("content=Updated+comment"))
            .respond_with(ResponseTemplate::new(200).set_body_json(comment("Updated comment")))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params = UpdatePullRequestCommentParams::new(
            project(),
            repository(),
            PullRequestNumber::new(1),
            PullRequestCommentId::new(1),
            "Updated comment",
        );

        let result = api.update_pull_request_comment(params).await;
        let comment = result.expect("update_pull_request_comment should succeed");
        assert_eq!(comment.content, "Updated comment");
    }

    #[tokio::test]
    async fn test_delete_pull_request_attachment_success() {
        let (mock_server, api) = setup_git_api().await;

        Mock::given(method("DELETE"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests/1/attachments/1",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{
                    "id": 1,
                    "name": "test.txt",
                    "size": 1024
                }"#,
            ))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params = DeletePullRequestAttachmentParams::new(
            project(),
            repository(),
            PullRequestNumber::new(1),
            PullRequestAttachmentId::new(1),
        );

        let result = api.delete_pull_request_attachment(params).await;
        let attachment = result.expect("delete_pull_request_attachment should succeed");
        assert_eq!(attachment.name, "test.txt");
    }

    #[tokio::test]
    async fn test_add_pull_request_validation_error() {
        let (mock_server, api) = setup_git_api().await;

        Mock::given(method("POST"))
            .and(path(
                "/api/v2/projects/TEST/git/repositories/test-repo/pullRequests",
            ))
            .respond_with(ResponseTemplate::new(400).set_body_string(
                r#"{"errors": [{"code": 7, "message": "Branch does not exist"}]}"#,
            ))
            .expect(1)
            .mount(&mock_server)
            .await;

        let params = AddPullRequestParams::new(
            project(),
            repository(),
            "Test PR",
            "Test description",
            "main",
            "nonexistent-branch",
        );

        let result = api.add_pull_request(params).await;
        assert_api_error(&result.unwrap_err(), 400, 7, "Branch does not exist");
    }
}
