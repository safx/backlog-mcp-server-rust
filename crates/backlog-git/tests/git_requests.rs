use backlog_api_core::{IntoDownloadRequest, IntoRequest, Result};
use backlog_core::{
    ProjectIdOrKey, RepositoryIdOrName,
    identifier::{IssueId, ProjectId, RepositoryId, StatusId, UserId},
};
use backlog_git::{
    DownloadPullRequestAttachmentParams, GetPullRequestAttachmentListParams,
    GetPullRequestCommentCountParams, GetPullRequestCommentListParams, GetPullRequestCountParams,
    GetPullRequestListParams, GetPullRequestParams, GetRepositoryListParams, GetRepositoryParams,
    PrCommentOrder,
};
use serde_json::{json, to_value};

fn project() -> ProjectId {
    ProjectId::new(12)
}

fn repo() -> RepositoryId {
    RepositoryId::new(34)
}

const NUMBER: u64 = 4_294_967_296;

#[test]
fn repository_paths_use_the_project_and_repository_display_values() -> Result<()> {
    let base = "https://example.com".parse()?;
    let project_id = "0012".parse::<ProjectIdOrKey>()?;
    let repository = "0034".parse::<RepositoryIdOrName>()?;
    let list = GetRepositoryListParams::new(project()).to_http_request(&base)?;
    let detail = GetRepositoryParams::new(project_id, repository).to_http_request(&base)?;
    assert_eq!(list.uri().path(), "/api/v2/projects/12/git/repositories");
    assert_eq!(
        detail.uri().path(),
        "/api/v2/projects/12/git/repositories/34"
    );
    Ok(())
}

#[test]
fn list_and_count_keep_the_same_ordered_filters() -> Result<()> {
    let base = "https://example.com".parse()?;
    let statuses = [StatusId::new(2), StatusId::new(1), StatusId::new(2)];
    let list = GetPullRequestListParams::new(project(), repo())
        .status_ids(statuses.to_vec())
        .assignee_ids(vec![UserId::new(3)])
        .issue_ids(vec![IssueId::new(4)])
        .created_user_ids(vec![UserId::new(5)])
        .offset(0)
        .count(100);
    let count = GetPullRequestCountParams::new(project(), repo())
        .status_ids(statuses.to_vec())
        .assignee_ids(vec![UserId::new(3)])
        .issue_ids(vec![IssueId::new(4)])
        .created_user_ids(vec![UserId::new(5)]);

    let filters = [
        ("statusId[]", "2"),
        ("statusId[]", "1"),
        ("statusId[]", "2"),
        ("assigneeId[]", "3"),
        ("issueId[]", "4"),
        ("createdUserId[]", "5"),
    ];
    let mut paginated = filters.to_vec();
    paginated.extend([("offset", "0"), ("count", "100")]);
    assert_eq!(to_value(count.to_form())?, json!(filters));
    assert_eq!(to_value(list.to_form())?, json!(paginated));
    assert_eq!(Vec::<(String, String)>::from(&count), count.to_form());
    assert_eq!(Vec::<(String, String)>::from(&list), list.to_form());
    assert_eq!(to_value(count.to_query())?, json!(filters));
    assert_eq!(to_value(list.to_query())?, json!(paginated));

    let query = concat!(
        "statusId%5B%5D=2&statusId%5B%5D=1&statusId%5B%5D=2",
        "&assigneeId%5B%5D=3&issueId%5B%5D=4&createdUserId%5B%5D=5"
    );
    let list = list.to_http_request(&base)?;
    let count = count.to_http_request(&base)?;
    assert_eq!(
        list.uri().path(),
        "/api/v2/projects/12/git/repositories/34/pullRequests"
    );
    assert_eq!(
        count.uri().path(),
        "/api/v2/projects/12/git/repositories/34/pullRequests/count"
    );
    assert_eq!(count.uri().query(), Some(query));
    assert_eq!(
        list.uri().query().unwrap(),
        format!("{query}&offset=0&count=100")
    );
    Ok(())
}

#[test]
fn absent_and_empty_filters_omit_the_query() -> Result<()> {
    let base = "https://example.com".parse()?;
    let list = GetPullRequestListParams::new(project(), repo()).status_ids(vec![]);
    let count = GetPullRequestCountParams::new(project(), repo()).assignee_ids(vec![]);
    assert_eq!(list.to_form(), []);
    assert_eq!(count.to_form(), []);
    assert_eq!(list.to_http_request(&base)?.uri().query(), None);
    assert_eq!(count.to_http_request(&base)?.uri().query(), None);
    Ok(())
}

#[test]
fn pull_request_paths_keep_the_full_number() -> Result<()> {
    let base = "https://example.com".parse()?;
    let detail = GetPullRequestParams::new(project(), repo(), NUMBER);
    let comments = GetPullRequestCommentCountParams::new(project(), repo(), NUMBER);
    let attachments = GetPullRequestAttachmentListParams::new(project(), repo(), NUMBER);
    let download = DownloadPullRequestAttachmentParams::new(project(), repo(), NUMBER, 56_u32);
    for (request, suffix) in [
        (detail.to_http_request(&base)?, ""),
        (comments.to_http_request(&base)?, "/comments/count"),
        (attachments.to_http_request(&base)?, "/attachments"),
        (download.to_http_request(&base)?, "/attachments/56"),
    ] {
        assert_eq!(request.method(), "GET");
        assert_eq!(
            request.uri().path(),
            format!("/api/v2/projects/12/git/repositories/34/pullRequests/4294967296{suffix}")
        );
        assert_eq!(request.uri().query(), None);
        assert_eq!(request.body(), b"");
    }
    Ok(())
}

#[test]
fn comment_pagination_and_order_are_query_fields() -> Result<()> {
    let params = GetPullRequestCommentListParams::new(project(), repo(), NUMBER)
        .min_id(0)
        .max_id(21)
        .count(10)
        .order(PrCommentOrder::Asc);
    assert_eq!(
        to_value(params.to_query())?,
        json!({"minId":0, "maxId":21, "count":10, "order":"asc"})
    );
    let request = params.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(
        request.uri().path(),
        "/api/v2/projects/12/git/repositories/34/pullRequests/4294967296/comments"
    );
    assert_eq!(
        request.uri().query(),
        Some("minId=0&maxId=21&count=10&order=asc")
    );
    Ok(())
}

#[cfg(feature = "writable")]
mod writable {
    use super::*;
    use backlog_core::identifier::AttachmentId;
    use backlog_git::{
        AddPullRequestCommentParams, AddPullRequestParams, DeletePullRequestAttachmentParams,
        UpdatePullRequestCommentParams, UpdatePullRequestParams,
    };

    fn check_form<P: IntoRequest>(
        params: &P,
        pairs: &[(String, String)],
        fields: &[(&str, &str)],
        method: &str,
        suffix: &str,
        body: &str,
    ) -> Result<()>
    where
        for<'a> Vec<(String, String)>: From<&'a P>,
    {
        assert_eq!(to_value(pairs)?, json!(fields));
        assert_eq!(Vec::<(String, String)>::from(params), pairs);
        assert_eq!(to_value(IntoRequest::to_form(params))?, json!(fields));
        let request = params.to_http_request(&"https://example.com".parse()?)?;
        assert_eq!(request.method(), method);
        assert_eq!(
            request.uri().path(),
            format!("/api/v2/projects/12/git/repositories/34/pullRequests{suffix}")
        );
        assert_eq!(request.uri().query(), None);
        assert_eq!(
            request.headers()["content-type"],
            "application/x-www-form-urlencoded"
        );
        assert_eq!(request.body(), body.as_bytes());
        Ok(())
    }

    #[test]
    fn create_preserves_repeated_users_and_attachments() -> Result<()> {
        let params = AddPullRequestParams::new(project(), repo(), "A & B", "", "main", "fix/a+b")
            .issue_id(IssueId::new(5))
            .assignee_id(UserId::new(6))
            .notified_user_ids(vec![UserId::new(8), UserId::new(8)])
            .attachment_ids(vec![AttachmentId::new(10), AttachmentId::new(9)]);
        check_form(
            &params,
            &params.to_form(),
            &[
                ("summary", "A & B"),
                ("description", ""),
                ("base", "main"),
                ("branch", "fix/a+b"),
                ("issueId", "5"),
                ("assigneeId", "6"),
                ("notifiedUserId[]", "8"),
                ("notifiedUserId[]", "8"),
                ("attachmentId[]", "10"),
                ("attachmentId[]", "9"),
            ],
            "POST",
            "",
            concat!(
                "summary=A+%26+B&description=&base=main&branch=fix%2Fa%2Bb&issueId=5&assigneeId=6",
                "&notifiedUserId%5B%5D=8&notifiedUserId%5B%5D=8&attachmentId%5B%5D=10&attachmentId%5B%5D=9"
            ),
        )
    }

    #[test]
    fn update_distinguishes_empty_and_unset_fields() -> Result<()> {
        let params = UpdatePullRequestParams::new(project(), repo(), NUMBER)
            .description("")
            .issue_id(IssueId::new(13))
            .assignee_id(UserId::new(24))
            .notified_user_ids(vec![])
            .comment("a+b");
        check_form(
            &params,
            &params.to_form(),
            &[
                ("description", ""),
                ("issueId", "13"),
                ("assigneeId", "24"),
                ("comment", "a+b"),
            ],
            "PATCH",
            "/4294967296",
            "description=&issueId=13&assigneeId=24&comment=a%2Bb",
        )
    }

    #[test]
    fn comment_writes_keep_ids_in_the_path_and_notifications_in_the_form() -> Result<()> {
        let add = AddPullRequestCommentParams::new(project(), repo(), NUMBER, "A B")
            .notified_user_ids(vec![UserId::new(4), UserId::new(2)]);
        check_form(
            &add,
            &add.to_form(),
            &[
                ("content", "A B"),
                ("notifiedUserId[]", "4"),
                ("notifiedUserId[]", "2"),
            ],
            "POST",
            "/4294967296/comments",
            "content=A+B&notifiedUserId%5B%5D=4&notifiedUserId%5B%5D=2",
        )?;

        let update = UpdatePullRequestCommentParams::new(project(), repo(), NUMBER, 78_u32, "修正");
        assert_eq!(to_value(update.to_form())?, json!({"content":"修正"}));
        let request = update.to_http_request(&"https://example.com".parse()?)?;
        assert_eq!(request.method(), "PATCH");
        assert_eq!(
            request.uri().path(),
            "/api/v2/projects/12/git/repositories/34/pullRequests/4294967296/comments/78"
        );
        assert_eq!(request.body(), b"content=%E4%BF%AE%E6%AD%A3");
        Ok(())
    }

    #[test]
    fn delete_targets_the_same_attachment_as_download() -> Result<()> {
        let base = "https://example.com".parse()?;
        let delete = DeletePullRequestAttachmentParams::new(project(), repo(), NUMBER, 56_u32);
        let download = DownloadPullRequestAttachmentParams::new(project(), repo(), NUMBER, 56_u32);
        let request = delete.to_http_request(&base)?;
        assert_eq!(request.method(), "DELETE");
        assert_eq!(request.uri(), download.to_http_request(&base)?.uri());
        assert_eq!(request.body(), b"");
        Ok(())
    }
}
