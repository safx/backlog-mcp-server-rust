//! Request encoding is also available without the HTTP client.

use backlog_api_core::{IntoDownloadRequest, IntoRequest, Result};
use backlog_core::{ProjectKey, identifier::ProjectId};
use backlog_wiki::{
    DownloadWikiAttachmentParams, GetRecentlyViewedWikisParamsBuilder, GetWikiAttachmentListParams,
    GetWikiCountParams, GetWikiDetailParams, GetWikiHistoryParams, GetWikiListParams,
    GetWikiSharedFileListParams, GetWikiStarsParams, GetWikiTagListParams, HistoryOrder,
};
use serde_json::{json, to_value};

const BASE: &str = "https://example.backlog.jp";

#[test]
fn page_and_file_ids_are_only_in_the_path() -> Result<()> {
    let base = BASE.parse()?;
    let stars = GetWikiStarsParams::new(123);
    assert_eq!(to_value(stars.to_query())?, json!({}));
    for (request, path) in [
        (
            GetWikiDetailParams::new(123).to_http_request(&base)?,
            "/api/v2/wikis/123",
        ),
        (
            GetWikiAttachmentListParams::new(123).to_http_request(&base)?,
            "/api/v2/wikis/123/attachments",
        ),
        (
            DownloadWikiAttachmentParams::new(123, 42).to_http_request(&base)?,
            "/api/v2/wikis/123/attachments/42",
        ),
        (
            GetWikiSharedFileListParams::new(123).to_http_request(&base)?,
            "/api/v2/wikis/123/sharedFiles",
        ),
        (stars.to_http_request(&base)?, "/api/v2/wikis/123/stars"),
    ] {
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri().path(), path);
        assert_eq!(request.uri().query(), None);
        assert!(request.body().is_empty());
    }
    Ok(())
}

#[test]
fn project_filters_keep_ids_keys_and_empty_keywords() -> Result<()> {
    let base = BASE.parse()?;
    let list = GetWikiListParams::new()
        .project_id_or_key(ProjectId::new(7))
        .keyword("");
    assert_eq!(
        to_value(list.to_query())?,
        json!({"projectIdOrKey": 7, "keyword": ""})
    );
    let list = list.to_http_request(&base)?;
    assert_eq!(list.uri().path(), "/api/v2/wikis");
    assert_eq!(list.uri().query(), Some("projectIdOrKey=7&keyword="));

    let key = "PROJ".parse::<ProjectKey>()?;
    let count = GetWikiCountParams::new()
        .project_id_or_key(key.clone())
        .to_http_request(&base)?;
    assert_eq!(count.uri().path(), "/api/v2/wikis/count");
    assert_eq!(count.uri().query(), Some("projectIdOrKey=PROJ"));
    let tags = GetWikiTagListParams::new(key);
    assert_eq!(
        to_value(tags.to_query())?,
        json!([["projectIdOrKey", "PROJ"]])
    );
    let tags = tags.to_http_request(&base)?;
    assert_eq!(tags.uri().path(), "/api/v2/wikis/tags");
    assert_eq!(tags.uri().query(), Some("projectIdOrKey=PROJ"));
    Ok(())
}

#[test]
fn history_omits_unset_fields_and_preserves_explicit_order() -> Result<()> {
    let base = BASE.parse()?;
    let history = GetWikiHistoryParams::new(12);
    assert_eq!(to_value(history.to_query())?, json!({}));
    assert_eq!(history.to_http_request(&base)?.uri().query(), None);
    for (order, name) in [(HistoryOrder::Asc, "asc"), (HistoryOrder::Desc, "desc")] {
        let params = GetWikiHistoryParams::new(12)
            .min_id(0)
            .max_id(9)
            .count(2)
            .order(order);
        assert_eq!(
            to_value(params.to_query())?,
            json!({"minId": 0, "maxId": 9, "count": 2, "order": name})
        );
        let request = params.to_http_request(&base)?;
        assert_eq!(request.uri().path(), "/api/v2/wikis/12/history");
        assert_eq!(
            request.uri().query().unwrap(),
            format!("minId=0&maxId=9&count=2&order={name}")
        );
    }
    Ok(())
}

#[test]
fn recently_viewed_query_uses_ordered_string_pairs() -> Result<()> {
    let params = GetRecentlyViewedWikisParamsBuilder::default()
        .order("desc")
        .offset(0u32)
        .count(20u32)
        .build()?;
    let pairs: Vec<(String, String)> = (&params).into();
    assert_eq!(params.to_form(), pairs);
    assert_eq!(
        to_value(&pairs)?,
        json!([["order", "desc"], ["offset", "0"], ["count", "20"]])
    );
    assert_eq!(to_value(params.to_query())?, to_value(pairs)?);
    let request = params.to_http_request(&BASE.parse()?)?;
    assert_eq!(
        request.uri().path(),
        "/api/v2/users/myself/recentlyViewedWikis"
    );
    assert_eq!(request.uri().query(), Some("order=desc&offset=0&count=20"));
    Ok(())
}

#[cfg(feature = "writable")]
mod writable {
    use super::*;
    use backlog_core::identifier::{AttachmentId, SharedFileId, WikiId};
    use backlog_wiki::{
        AddRecentlyViewedWikiParams, AddWikiParams, AttachFilesToWikiParams,
        DeleteWikiAttachmentParams, DeleteWikiParams, LinkSharedFilesToWikiParamsBuilder,
        UnlinkSharedFileFromWikiParams, UpdateWikiParams,
    };

    fn assert_form(params: &impl IntoRequest, method: &str, path: &str, body: &str) -> Result<()> {
        let request = params.to_http_request(&BASE.parse()?)?;
        assert_eq!(request.method(), method);
        assert_eq!(request.uri().path(), path);
        assert_eq!(request.uri().query(), None);
        assert_eq!(
            request.headers()["content-type"],
            "application/x-www-form-urlencoded"
        );
        assert_eq!(request.body(), body.as_bytes());
        Ok(())
    }

    #[test]
    fn create_appends_project_id_only_to_the_request_form() -> Result<()> {
        let page = AddWikiParams::new(ProjectId::new(7), "A + B", "文&=").mail_notify(false);
        let pairs: Vec<(String, String)> = (&page).into();
        assert_eq!(page.to_form(), pairs);
        assert_eq!(
            to_value(pairs)?,
            json!([
                ["name", "A + B"],
                ["content", "文&="],
                ["mailNotify", "false"]
            ])
        );
        assert_eq!(
            to_value(IntoRequest::to_form(&page))?,
            json!([
                ["name", "A + B"],
                ["content", "文&="],
                ["mailNotify", "false"],
                ["projectId", "7"]
            ])
        );
        assert_form(
            &page,
            "POST",
            "/api/v2/wikis",
            "name=A+%2B+B&content=%E6%96%87%26%3D&mailNotify=false&projectId=7",
        )?;

        let empty = AddWikiParams::new(ProjectId::new(1), "", "");
        assert_eq!(
            to_value(empty.to_form())?,
            json!([["name", ""], ["content", ""]])
        );
        assert_form(
            &empty,
            "POST",
            "/api/v2/wikis",
            "name=&content=&projectId=1",
        )
    }

    #[test]
    fn update_and_delete_distinguish_empty_fields_from_omitted_fields() -> Result<()> {
        let update = UpdateWikiParams::new(12);
        assert_form(&update, "PATCH", "/api/v2/wikis/12", "")?;
        let update = update.content("").mail_notify(false);
        assert_eq!(
            to_value(update.to_form())?,
            json!({"content": "", "mailNotify": false})
        );
        assert_form(
            &update,
            "PATCH",
            "/api/v2/wikis/12",
            "content=&mailNotify=false",
        )?;
        let delete = DeleteWikiParams::new(WikiId::new(12));
        assert_form(&delete, "DELETE", "/api/v2/wikis/12", "")?;
        assert_form(
            &delete.mail_notify(false),
            "DELETE",
            "/api/v2/wikis/12",
            "mailNotify=false",
        )
    }

    #[test]
    fn file_forms_preserve_repeated_ids_and_input_order() -> Result<()> {
        let attachments = AttachFilesToWikiParams::new(
            WikiId::new(12),
            vec![
                AttachmentId::new(3),
                AttachmentId::new(1),
                AttachmentId::new(3),
            ],
        );
        let pairs: Vec<(String, String)> = (&attachments).into();
        assert_eq!(attachments.to_form(), pairs);
        assert_eq!(
            to_value(IntoRequest::to_form(&attachments))?,
            to_value(pairs)?
        );
        assert_form(
            &attachments,
            "POST",
            "/api/v2/wikis/12/attachments",
            "attachmentId%5B%5D=3&attachmentId%5B%5D=1&attachmentId%5B%5D=3",
        )?;

        let files = LinkSharedFilesToWikiParamsBuilder::default()
            .wiki_id(12u32)
            .shared_file_ids(vec![
                SharedFileId::new(9),
                SharedFileId::new(2),
                SharedFileId::new(9),
            ])
            .build()?;
        let pairs: Vec<(String, String)> = (&files).into();
        assert_eq!(files.to_form(), pairs);
        assert_eq!(to_value(IntoRequest::to_form(&files))?, to_value(pairs)?);
        assert_form(
            &files,
            "POST",
            "/api/v2/wikis/12/sharedFiles",
            "fileId%5B%5D=9&fileId%5B%5D=2&fileId%5B%5D=9",
        )
    }

    #[test]
    fn removing_files_sends_the_id_only_in_the_path() -> Result<()> {
        let attachment = DeleteWikiAttachmentParams::new(WikiId::new(12), 34.into());
        assert_form(&attachment, "DELETE", "/api/v2/wikis/12/attachments/34", "")?;
        let file = UnlinkSharedFileFromWikiParams::new(12, 34);
        assert_form(&file, "DELETE", "/api/v2/wikis/12/sharedFiles/34", "")
    }

    #[test]
    fn marking_a_page_as_viewed_sends_just_its_id() -> Result<()> {
        let params = AddRecentlyViewedWikiParams {
            wiki_id: WikiId::new(12),
        };
        let pairs: Vec<(String, String)> = (&params).into();
        assert_eq!(to_value(&pairs)?, json!([["wikiId", "12"]]));
        assert_eq!(to_value(params.to_form())?, to_value(pairs)?);
        assert_form(
            &params,
            "POST",
            "/api/v2/users/myself/recentlyViewedWikis",
            "wikiId=12",
        )
    }
}
