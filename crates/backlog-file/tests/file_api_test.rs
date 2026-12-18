#![cfg(feature = "client")]

mod common;

use backlog_api_core::{Error, Result};
use backlog_core::{
    ProjectIdOrKey,
    identifier::{ProjectId, SharedFileId},
};
use backlog_file::{
    FileContent, GetFileParams, GetSharedFilesListParams, GetSharedFilesListParamsBuilder,
};
use common::setup_file_api;
use serde_json::{Value, json};
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path, query_param},
};

fn create_mock_user() -> Value {
    json!({
        "id": 1,
        "userId": "testuser",
        "name": "Test User",
        "roleType": 1,
        "lang": "ja",
        "mailAddress": "testuser@example.com",
        "lastLoginTime": "2023-01-01T00:00:00Z"
    })
}

fn list_params(project: impl Into<ProjectIdOrKey>, directory: &str) -> GetSharedFilesListParams {
    GetSharedFilesListParamsBuilder::default()
        .project_id_or_key(project)
        .path(directory)
        .build()
        .unwrap()
}

fn error_response(status: u16, code: i64, message: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "errors": [{"message": message, "code": code, "moreInfo": ""}]
    }))
}

fn assert_api_error(error: &Error, status: u16, code: i64, message: &str) {
    let Error::HttpStatus {
        status: actual,
        errors,
        ..
    } = error
    else {
        panic!("expected an HTTP status error, got {error:?}");
    };
    assert_eq!(*actual, status);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, code);
    assert_eq!(errors[0].message, message);
}

#[tokio::test]
async fn test_get_shared_files_list_success() -> Result<()> {
    let (server, file_api) = setup_file_api().await;
    let files = json!([{
        "id": 1, "projectId": 123, "dir": "/documents", "name": "test.txt",
        "createdUser": create_mock_user(), "created": "2023-01-01T00:00:00Z",
        "updatedUser": create_mock_user(), "updated": "2023-01-02T00:00:00Z",
        "type": "file", "size": 4_294_967_296_u64
    }]);
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/123/files/metadata/documents"))
        .and(query_param("order", "desc"))
        .and(query_param("offset", "0"))
        .and(query_param("count", "20"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&files))
        .expect(1)
        .mount(&server)
        .await;

    let params = GetSharedFilesListParams {
        order: Some("desc".into()),
        offset: Some(0),
        count: Some(20),
        ..list_params(ProjectId::new(123), "documents")
    };
    let result = file_api.get_shared_files_list(params).await?;
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "test.txt");
    assert_eq!(result[0].project_id, ProjectId::new(123));
    assert_eq!(
        result[0].content,
        FileContent::File {
            size: 4_294_967_296
        }
    );
    assert_eq!(serde_json::to_value(result)?, files);
    Ok(())
}

#[tokio::test]
async fn test_get_shared_files_list_empty() -> Result<()> {
    let (server, file_api) = setup_file_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/TEST_PROJECT/files/metadata/empty"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let params = list_params("TEST_PROJECT".parse::<ProjectIdOrKey>()?, "empty");
    assert_eq!(file_api.get_shared_files_list(params).await?, []);
    Ok(())
}

#[tokio::test]
async fn test_get_shared_files_list_with_custom_params() -> Result<()> {
    let (server, file_api) = setup_file_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/456/files/metadata/uploads"))
        .and(query_param("order", "asc"))
        .and(query_param("offset", "10"))
        .and(query_param("count", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let params = GetSharedFilesListParamsBuilder::default()
        .project_id_or_key(ProjectId::new(456))
        .path("uploads")
        .order("asc")
        .offset(10)
        .count(50)
        .build()
        .unwrap();
    assert_eq!(file_api.get_shared_files_list(params).await?, []);
    Ok(())
}

#[tokio::test]
async fn test_get_shared_files_list_with_directory() -> Result<()> {
    let (server, file_api) = setup_file_api().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/v2/projects/123/files/metadata/test-dir/%E8%B3%87%E6%96%99%20%231",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "id": 1, "projectId": 123, "dir": "/test-dir/資料 #1", "name": "subdir",
            "createdUser": create_mock_user(), "created": "2024-01-01T00:00:00Z",
            "updatedUser": null, "type": "directory"
        }])))
        .expect(1)
        .mount(&server)
        .await;

    let params = list_params(ProjectId::new(123), "test-dir/資料 #1");
    let files = file_api.get_shared_files_list(params).await?;
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].name, "subdir");
    assert_eq!(files[0].content, FileContent::Directory);
    assert_eq!(files[0].updated_user, None);
    assert_eq!(files[0].updated, None);
    let directory = serde_json::to_value(&files[0])?;
    for field in ["updatedUser", "updated", "size"] {
        assert!(directory.get(field).is_none(), "unexpected {field}");
    }
    Ok(())
}

async fn check_list_error(project: u32, directory: &str, status: u16, code: i64, message: &str) {
    let (server, file_api) = setup_file_api().await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/api/v2/projects/{project}/files/metadata/{directory}"
        )))
        .respond_with(error_response(status, code, message))
        .expect(1)
        .mount(&server)
        .await;

    let params = list_params(ProjectId::new(project), directory);
    let error = file_api.get_shared_files_list(params).await.unwrap_err();
    assert_api_error(&error, status, code, message);
}

#[tokio::test]
async fn test_get_shared_files_list_project_not_found() {
    check_list_error(999, "documents", 404, 6, "No such project.").await;
}

#[tokio::test]
async fn test_get_shared_files_list_unauthorized() {
    check_list_error(123, "test-dir", 401, 11, "Authentication required.").await;
}

#[tokio::test]
async fn test_get_shared_files_list_forbidden() {
    check_list_error(
        123,
        "test-dir",
        403,
        11,
        "No access permission for this resource.",
    )
    .await;
}

#[tokio::test]
async fn test_get_file_success() -> Result<()> {
    let (server, file_api) = setup_file_api().await;
    let file_content = b"Hello, World!";
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/123/files/456"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(file_content.as_slice())
                .insert_header("content-type", "text/plain")
                .insert_header("content-disposition", "attachment; filename=\"test.txt\""),
        )
        .expect(1)
        .mount(&server)
        .await;

    let params = GetFileParams::new(ProjectId::new(123), SharedFileId::new(456));
    let downloaded_file = file_api.get_file(params).await?;
    assert_eq!(downloaded_file.filename, "test.txt");
    assert_eq!(downloaded_file.content_type, "text/plain");
    assert_eq!(downloaded_file.bytes.as_ref(), file_content);
    Ok(())
}

#[tokio::test]
async fn test_get_file_not_found() {
    let (server, file_api) = setup_file_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/123/files/999"))
        .respond_with(error_response(404, 11, "No such file."))
        .expect(1)
        .mount(&server)
        .await;

    let params = GetFileParams::new(ProjectId::new(123), SharedFileId::new(999));
    let error = file_api.get_file(params).await.unwrap_err();
    assert_api_error(&error, 404, 11, "No such file.");
}

#[tokio::test]
async fn test_get_file_server_error() {
    let (server, file_api) = setup_file_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/123/files/456"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let params = GetFileParams::new(ProjectId::new(123), SharedFileId::new(456));
    let error = file_api.get_file(params).await.unwrap_err();
    assert!(
        matches!(error, Error::UnparseableErrorResponse { status: 500, body } if body.is_empty())
    );
}
