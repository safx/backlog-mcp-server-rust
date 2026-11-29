use backlog_api_core::{Error, IntoRequest};
use backlog_core::identifier::ProjectId;
use backlog_document::ListDocumentsParamsBuilder;
use url::Url;

fn base_url() -> Url {
    Url::parse("https://example.backlog.jp").unwrap()
}

#[test]
fn list_to_http_request_rejects_empty_project_ids() {
    let params = ListDocumentsParamsBuilder::default()
        .project_ids(Vec::<ProjectId>::new())
        .build()
        .unwrap();

    let result = params.to_http_request(&base_url());

    assert!(
        matches!(result, Err(Error::Validation(_))),
        "got {result:?}"
    );
}

#[test]
fn list_to_http_request_supplies_offset() {
    let mut params = ListDocumentsParamsBuilder::default().build().unwrap();
    params.offset = None;

    let request = params.to_http_request(&base_url()).unwrap();

    assert_eq!(
        request.uri(),
        "https://example.backlog.jp/api/v2/documents?offset=0"
    );
}

#[cfg(feature = "writable")]
mod writable {
    use super::base_url;
    use backlog_api_core::{Error, IntoRequest};
    use backlog_core::identifier::DocumentId;
    use backlog_document::{AddDocumentTagParams, RemoveDocumentTagParams};

    fn document_id() -> DocumentId {
        DocumentId::unsafe_new("0123456789abcdef0123456789abcdef".to_string())
    }

    #[test]
    fn add_tag_to_http_request_rejects_blank_name() {
        let params = AddDocumentTagParams::new(document_id(), vec!["  ".to_string()]);

        let result = params.to_http_request(&base_url());

        assert!(
            matches!(result, Err(Error::Validation(_))),
            "got {result:?}"
        );
    }

    #[test]
    fn remove_tag_to_http_request_rejects_empty_names() {
        let params = RemoveDocumentTagParams::new(document_id(), Vec::new());

        let result = params.to_http_request(&base_url());

        assert!(
            matches!(result, Err(Error::Validation(_))),
            "got {result:?}"
        );
    }
}
