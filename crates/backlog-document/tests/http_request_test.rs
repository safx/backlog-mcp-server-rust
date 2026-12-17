use backlog_api_core::{Error, IntoRequest};
use backlog_core::identifier::ProjectId;
use backlog_document::{
    DocumentOrder, DocumentSortKey, GetDocumentCountParams, GetDocumentTreeParamsBuilder,
    ListDocumentsParamsBuilder,
};
use serde_json::{json, to_value};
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

#[test]
fn list_preserves_repeated_projects_and_only_defaults_missing_offset_on_requests()
-> backlog_api_core::Result<()> {
    let mut params = ListDocumentsParamsBuilder::default()
        .project_ids(vec![
            ProjectId::new(7),
            ProjectId::new(2),
            ProjectId::new(7),
        ])
        .keyword("")
        .sort(DocumentSortKey::Updated)
        .order(DocumentOrder::Desc)
        .count(25)
        .build()
        .expect("valid filters");
    assert_eq!(params.offset, Some(0));
    let http = params.to_http_request(&base_url())?;
    assert_eq!(
        http.uri().query(),
        Some(concat!(
            "projectId%5B%5D=7&projectId%5B%5D=2&projectId%5B%5D=7",
            "&keyword=&sort=updated&order=desc&offset=0&count=25"
        ))
    );

    params.offset = None;
    let mut form = params.to_form();
    assert_eq!(form, Vec::<(String, String)>::from(&params));
    assert_eq!(form, Vec::<(String, String)>::from(params.clone()));
    assert!(!form.iter().any(|(key, _)| key == "offset"));
    form.push(("offset".into(), "0".into()));
    assert_eq!(to_value(params.to_query())?, to_value(form)?);
    let http = params.to_http_request(&base_url())?;
    assert_eq!(
        http.uri().query(),
        Some(concat!(
            "projectId%5B%5D=7&projectId%5B%5D=2&projectId%5B%5D=7",
            "&keyword=&sort=updated&order=desc&count=25&offset=0"
        ))
    );
    Ok(())
}

#[test]
fn tree_and_count_send_the_same_project_parameter() -> backlog_api_core::Result<()> {
    for (project, expected) in [
        (ProjectId::new(7).into(), "7"),
        ("DOCS".parse::<backlog_core::ProjectIdOrKey>()?, "DOCS"),
        ("00123".parse()?, "123"),
    ] {
        let count = GetDocumentCountParams::new(project.clone());
        let tree = GetDocumentTreeParamsBuilder::default()
            .project_id_or_key(project)
            .build()?;
        let pairs = count.to_form();
        assert_eq!(pairs, Vec::<(String, String)>::from(&count));
        assert_eq!(to_value(pairs)?, json!([["projectIdOrKey", expected]]));
        assert_eq!(to_value(count.to_query())?, to_value(tree.to_query())?);
        let query = format!("projectIdOrKey={expected}");
        for (http, path) in [
            (
                count.to_http_request(&base_url())?,
                "/api/v2/documents/count",
            ),
            (tree.to_http_request(&base_url())?, "/api/v2/documents/tree"),
        ] {
            assert_eq!(http.method(), "GET");
            assert_eq!(http.uri().path(), path);
            assert_eq!(http.uri().query(), Some(query.as_str()));
        }
    }
    Ok(())
}

#[cfg(feature = "writable")]
mod writable {
    use super::base_url;
    use backlog_api_core::{Error, IntoRequest};
    use backlog_core::identifier::DocumentId;
    use backlog_document::{
        AddDocumentParams, AddDocumentTagParams, DeleteDocumentParams, RemoveDocumentTagParams,
        UpdateDocumentContentParams, UpdateDocumentParams,
    };
    use serde_json::{json, to_value};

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

    #[test]
    fn create_appends_project_id_only_to_the_request() -> backlog_api_core::Result<()> {
        let params = AddDocumentParams::new(42u32)
            .title("")
            .content("# A+B & C")
            .emoji("📄")
            .parent_id(document_id())
            .add_last(false);
        let mut form = params.to_form();
        assert_eq!(form, Vec::<(String, String)>::from(&params));
        assert_eq!(
            to_value(&form)?,
            json!([
                ["title", ""],
                ["content", "# A+B & C"],
                ["emoji", "📄"],
                ["parentId", "0123456789abcdef0123456789abcdef"],
                ["addLast", "false"]
            ])
        );
        form.push(("projectId".into(), "42".into()));
        assert_eq!(to_value(IntoRequest::to_form(&params))?, to_value(form)?);
        let request = params.to_http_request(&base_url())?;
        assert_eq!(request.method(), "POST");
        assert_eq!(request.uri().path(), "/api/v2/documents");
        assert_eq!(
            request.body(),
            concat!(
                "title=&content=%23+A%2BB+%26+C&emoji=%F0%9F%93%84",
                "&parentId=0123456789abcdef0123456789abcdef&addLast=false&projectId=42"
            )
            .as_bytes()
        );

        let minimal = AddDocumentParams::new(42u32);
        assert!(minimal.to_form().is_empty());
        assert_eq!(
            minimal.to_http_request(&base_url())?.body(),
            b"projectId=42"
        );
        Ok(())
    }

    #[test]
    fn document_patches_distinguish_empty_and_omitted_fields() -> backlog_api_core::Result<()> {
        let params = UpdateDocumentParams::new(document_id()).emoji("");
        let form = params.to_form();
        assert_eq!(form, Vec::<(String, String)>::from(&params));
        assert_eq!(to_value(IntoRequest::to_form(&params))?, to_value(form)?);
        let request = params.to_http_request(&base_url())?;
        assert_eq!(request.method(), "PATCH");
        assert_eq!(
            request.uri().path(),
            "/api/v2/documents/0123456789abcdef0123456789abcdef"
        );
        assert_eq!(request.body(), b"emoji=");

        for (markdown, expected) in [("", "content="), ("# A+B & C", "content=%23+A%2BB+%26+C")] {
            let content = UpdateDocumentContentParams::new(document_id(), markdown);
            let form = content.to_form();
            assert_eq!(form, Vec::<(String, String)>::from(&content));
            assert_eq!(to_value(IntoRequest::to_form(&content))?, to_value(form)?);
            let request = content.to_http_request(&base_url())?;
            assert_eq!(request.method(), "PATCH");
            assert_eq!(
                request.uri().path(),
                "/api/v2/documents/0123456789abcdef0123456789abcdef/content"
            );
            assert_eq!(request.body(), expected.as_bytes());
        }
        Ok(())
    }

    #[test]
    fn repeated_tag_names_are_sent_in_order_for_both_methods() -> backlog_api_core::Result<()> {
        let names = vec![" a&b ".to_owned(), "+".to_owned(), "+".to_owned()];
        let add = AddDocumentTagParams::new(document_id(), names.clone());
        let remove = RemoveDocumentTagParams::new(document_id(), names);
        let form = add.to_form();
        assert_eq!(form, remove.to_form());
        assert_eq!(form, Vec::<(String, String)>::from(&add));
        assert_eq!(form, Vec::<(String, String)>::from(&remove));
        assert_eq!(to_value(IntoRequest::to_form(&add))?, to_value(&form)?);
        assert_eq!(to_value(IntoRequest::to_form(&remove))?, to_value(form)?);
        for (params, method) in [
            (add.to_http_request(&base_url())?, "POST"),
            (remove.to_http_request(&base_url())?, "DELETE"),
        ] {
            assert_eq!(params.method(), method);
            assert_eq!(
                params.uri().path(),
                "/api/v2/documents/0123456789abcdef0123456789abcdef/tags"
            );
            assert_eq!(params.uri().query(), None);
            assert_eq!(
                params.body(),
                b"tagNames%5B%5D=+a%26b+&tagNames%5B%5D=%2B&tagNames%5B%5D=%2B"
            );
        }
        let delete = DeleteDocumentParams::new(document_id());
        assert_eq!(to_value(IntoRequest::to_form(&delete))?, json!([]));
        let request = delete.to_http_request(&base_url())?;
        assert_eq!(request.method(), "DELETE");
        assert_eq!(
            request.uri().path(),
            "/api/v2/documents/0123456789abcdef0123456789abcdef"
        );
        assert!(request.body().is_empty());
        Ok(())
    }
}
