use backlog_api_core::{IntoDownloadRequest, IntoRequest, Result};
use backlog_core::identifier::{ActivityId, ActivityTypeId};
use backlog_space::{
    GetLicenceParams, GetSpaceDiskUsageParams, GetSpaceLogoParams, GetSpaceNotificationParams,
    GetSpaceParams, GetSpaceRecentUpdatesParams,
};

#[test]
fn unfiltered_reads_omit_the_query_and_body() -> Result<()> {
    let base = "https://example.com".parse()?;
    let requests = [
        (
            GetSpaceParams::new().to_http_request(&base)?,
            "/api/v2/space",
        ),
        (
            GetLicenceParams::new().to_http_request(&base)?,
            "/api/v2/space/licence",
        ),
        (
            GetSpaceDiskUsageParams::new().to_http_request(&base)?,
            "/api/v2/space/diskUsage",
        ),
        (
            GetSpaceNotificationParams::new().to_http_request(&base)?,
            "/api/v2/space/notification",
        ),
        (
            GetSpaceLogoParams::new().to_http_request(&base)?,
            "/api/v2/space/image",
        ),
        (
            GetSpaceRecentUpdatesParams::default().to_http_request(&base)?,
            "/api/v2/space/activities",
        ),
    ];
    for (request, path) in requests {
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri().path(), path);
        assert_eq!(request.uri().query(), None);
        assert!(request.body().is_empty());
    }
    Ok(())
}

#[test]
fn activity_filters_preserve_repeated_keys_and_order() -> Result<()> {
    let params = GetSpaceRecentUpdatesParams {
        activity_type_ids: Some(vec![ActivityTypeId::new(7), ActivityTypeId::new(2)]),
        min_id: Some(ActivityId::new(11)),
        max_id: Some(ActivityId::new(99)),
        count: Some(20),
        order: Some("asc".into()),
    };
    let pairs = Vec::<(String, String)>::from(&params);
    assert_eq!(params.to_form(), pairs);
    assert_eq!(
        serde_json::to_value(params.to_query())?,
        serde_json::to_value(pairs)?
    );

    let request = params.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(
        request.uri().query(),
        Some("activityTypeId%5B%5D=7&activityTypeId%5B%5D=2&minId=11&maxId=99&count=20&order=asc")
    );
    Ok(())
}

#[cfg(feature = "writable")]
#[test]
fn notification_updates_encode_content_once_and_keep_empty_values() -> Result<()> {
    use backlog_space::UpdateSpaceNotificationParams;

    let base = "https://example.com".parse()?;
    for (content, encoded) in [
        ("", "content="),
        ("通知 & +", "content=%E9%80%9A%E7%9F%A5+%26+%2B"),
    ] {
        let params = UpdateSpaceNotificationParams::new(content);
        let pairs = Vec::<(String, String)>::from(&params);
        assert_eq!(pairs, [("content".to_owned(), content.to_owned())]);
        assert_eq!(params.to_form(), pairs);
        assert_eq!(
            serde_json::to_value(IntoRequest::to_form(&params))?,
            serde_json::to_value(pairs)?
        );

        let request = params.to_http_request(&base)?;
        assert_eq!(request.method(), "PUT");
        assert_eq!(request.uri().path(), "/api/v2/space/notification");
        assert_eq!(request.uri().query(), None);
        assert_eq!(request.body(), encoded.as_bytes());
    }
    Ok(())
}

#[cfg(feature = "writable")]
#[test]
fn upload_parameters_describe_a_single_file_without_reading_it() {
    use backlog_api_core::IntoUploadRequest;
    use backlog_space::UploadAttachmentParams;
    use std::path::Path;

    let file = Path::new("attachments/notes.txt");
    let params = UploadAttachmentParams::new(file.to_owned());
    assert_eq!(params.path(), "/api/v2/space/attachment");
    assert_eq!(params.file_path(), file);
    assert_eq!(params.file_field_name(), "file");
    assert!(params.additional_fields().is_empty());
}
