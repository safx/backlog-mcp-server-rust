use backlog_api_core::{Error, IntoDownloadRequest, IntoRequest, Result};
use backlog_core::{
    ProjectIdOrKey,
    identifier::{ProjectId, SharedFileId},
};
use backlog_file::{GetFileParams, GetFileParamsBuilder, GetSharedFilesListParamsBuilder};
use serde_json::json;

#[test]
fn list_encodes_directory_names_and_preserves_slashes() -> Result<()> {
    let base = "https://example.com".parse()?;
    for (directory, encoded) in [
        ("", ""),
        ("/docs//2025/", "/docs//2025/"),
        (
            "日本語/a%2Fb?# +&",
            "%E6%97%A5%E6%9C%AC%E8%AA%9E/a%252Fb%3F%23%20+&",
        ),
        ("a\t\n/\"<>`{}", "a%09%0A/%22%3C%3E%60%7B%7D"),
        ("%2e%2e/docs", "%252e%252e/docs"),
    ] {
        let params = GetSharedFilesListParamsBuilder::default()
            .project_id_or_key(ProjectId::new(123))
            .path(directory)
            .build()
            .unwrap();
        let expected = format!("/api/v2/projects/123/files/metadata/{encoded}");
        assert_eq!(params.path(), expected);
        assert_eq!(serde_json::to_value(params.to_query())?, json!({}));

        let request = params.to_http_request(&base)?;
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri().path(), expected);
        assert_eq!(request.uri().query(), None);
        assert_eq!(request.body(), b"");
    }
    Ok(())
}

#[test]
fn list_keeps_empty_and_zero_query_values() -> Result<()> {
    let params = GetSharedFilesListParamsBuilder::default()
        .project_id_or_key("TEST_PROJECT".parse::<ProjectIdOrKey>()?)
        .path("a?b")
        .order("")
        .offset(0)
        .count(101)
        .build()
        .unwrap();
    assert_eq!(
        serde_json::to_value(params.to_query())?,
        json!({"order": "", "offset": 0, "count": 101})
    );
    let request = params.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(
        request.uri().path(),
        "/api/v2/projects/TEST_PROJECT/files/metadata/a%3Fb"
    );
    assert_eq!(request.uri().query(), Some("order=&offset=0&count=101"));
    Ok(())
}

#[test]
fn list_rejects_dot_segments_before_url_normalization() -> Result<()> {
    let base = "https://example.com".parse()?;
    for directory in ["a/./b", "a/../b"] {
        let params = GetSharedFilesListParamsBuilder::default()
            .project_id_or_key(ProjectId::new(123))
            .path(directory)
            .build()
            .unwrap();
        assert!(matches!(
            params.to_http_request(&base),
            Err(Error::UrlConstruction(_))
        ));
    }
    Ok(())
}

#[test]
fn download_uses_the_project_and_file_ids_without_a_query() -> Result<()> {
    let base = "https://example.com".parse()?;
    let file_id = SharedFileId::new(456);
    let by_id = GetFileParams::new("00123".parse::<ProjectIdOrKey>()?, file_id);
    let by_key = GetFileParamsBuilder::default()
        .project_id_or_key("TEST_PROJECT".parse()?)
        .shared_file_id(file_id)
        .build()
        .unwrap();

    for (params, expected) in [
        (by_id, "/api/v2/projects/123/files/456"),
        (by_key, "/api/v2/projects/TEST_PROJECT/files/456"),
    ] {
        assert_eq!(params.path(), expected);
        let request = params.to_http_request(&base)?;
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri().path(), expected);
        assert_eq!(request.uri().query(), None);
        assert_eq!(request.body(), b"");
    }
    Ok(())
}
