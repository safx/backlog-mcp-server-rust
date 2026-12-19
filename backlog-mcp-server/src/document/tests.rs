use super::{bridge, request::*};
use crate::access_control::AccessControl;
use backlog_api_client::client::BacklogApiClient;
use backlog_core::identifier::Identifier;
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::sync::Mutex;
#[cfg(feature = "document_writable")]
use wiremock::matchers::body_string;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

const ID: &str = "01939983409c79d5a06a49859789e38f";

fn client(server: &MockServer) -> Mutex<BacklogApiClient> {
    Mutex::new(
        BacklogApiClient::new(&server.uri())
            .unwrap()
            .with_api_key("dummy"),
    )
}

fn access(keys: Option<Vec<&str>>) -> AccessControl {
    AccessControl::for_test(
        keys.map(|keys| keys.into_iter().map(|key| key.parse().unwrap()).collect()),
    )
}

fn document(project: u32) -> Value {
    let mut value: Value = serde_json::from_str(include_str!(
        "../../../crates/backlog-document/tests/fixtures/document.json"
    ))
    .unwrap();
    value["projectId"] = json!(project);
    value
}

fn project(id: u32, key: &str) -> Value {
    json!({"id":id,"projectKey":key,"name":key,"chartEnabled":false,"subtaskingEnabled":false,
        "projectLeaderCanEditProjectLeader":false,"useWiki":false,"useFileSharing":false,
        "useWikiTreeView":false,"useOriginalImageSizeAtWiki":false,"textFormattingRule":"markdown",
        "archived":false,"displayOrder":0,"useDevAttributes":false})
}

async fn project_response(server: &MockServer, lookup: &str, id: u32, key: &str) {
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/projects/{lookup}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(project(id, key)))
        .expect(1)
        .mount(server)
        .await;
}

/// Mounts GET document (project 1, given body) and the project lookup used by access control.
async fn content_server(plain: &str, project_key: &str) -> MockServer {
    let server = MockServer::start().await;
    let mut doc = document(1);
    doc["plain"] = json!(plain);
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/documents/{ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(doc))
        .expect(1)
        .mount(&server)
        .await;
    project_response(&server, "1", 1, project_key).await;
    server
}

fn content_request(
    start_line: Option<u32>,
    limit: Option<u32>,
    search: Option<&str>,
) -> GetDocumentContentRequest {
    GetDocumentContentRequest {
        document_id: ID.into(),
        start_line,
        limit,
        search: search.map(Into::into),
    }
}

#[tokio::test]
async fn content_get_pages_lines() {
    let server = content_server("# Title\nline two\n## Section\nline four\n", "TEST").await;
    let page = bridge::get_document_content_bridge(
        &client(&server),
        content_request(Some(2), Some(2), None),
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
    assert_eq!(page.document_id, ID);
    assert_eq!(page.text, "2\tline two\n3\t## Section\n");
    assert_eq!(
        (
            page.total_lines,
            page.returned_lines,
            page.next_line,
            page.truncated_line
        ),
        (4, 2, Some(4), None)
    );
}

#[tokio::test]
async fn content_get_searches_and_normalizes_crlf() {
    let server = content_server("# Title\r\nline two\r\n## Section\r\n", "TEST").await;
    let page = bridge::get_document_content_bridge(
        &client(&server),
        content_request(None, None, Some("^#{1,6} ")),
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
    assert_eq!(page.text, "1\t# Title\n3\t## Section\n");
    assert_eq!(
        (page.total_lines, page.returned_lines, page.next_line),
        (3, 2, None)
    );
}

#[tokio::test]
async fn content_get_clamps_bounds() {
    for (start, limit, expected_lines, next) in
        [(Some(0), Some(0), 1, Some(2)), (None, Some(5000), 3, None)]
    {
        let server = content_server("a\nb\nc\n", "TEST").await;
        let page = bridge::get_document_content_bridge(
            &client(&server),
            content_request(start, limit, None),
            &access(Some(vec!["TEST"])),
        )
        .await
        .unwrap();
        assert_eq!(
            (page.returned_lines, page.next_line),
            (expected_lines, next)
        );
        assert!(page.text.starts_with("1\ta\n"));
    }
}

#[tokio::test]
async fn content_get_rejects_bad_input_before_fetching() {
    let server = MockServer::start().await;
    for req in [
        content_request(None, None, Some("(unclosed")),
        GetDocumentContentRequest {
            document_id: "nope".into(),
            ..content_request(None, None, None)
        },
    ] {
        let result =
            bridge::get_document_content_bridge(&client(&server), req, &access(None)).await;
        assert!(matches!(result, Err(crate::error::Error::Parameter(_))));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn content_get_checks_project_access() {
    let server = content_server("a\n", "OTHER").await;
    let result = bridge::get_document_content_bridge(
        &client(&server),
        content_request(None, None, None),
        &access(Some(vec!["TEST"])),
    )
    .await;
    assert!(matches!(
        result,
        Err(crate::error::Error::ProjectAccessDenied { .. })
    ));
}

#[cfg(feature = "document_writable")]
fn edit_request(old: &str, new: &str, replace_all: Option<bool>) -> EditDocumentContentRequest {
    EditDocumentContentRequest {
        document_id: ID.into(),
        old_string: old.into(),
        new_string: new.into(),
        replace_all,
    }
}

#[cfg(feature = "document_writable")]
fn write_response(code: Option<&str>) -> Value {
    json!({"id": ID, "projectId": 1, "title": "Doc", "statusId": 1,
        "created": "2024-01-01T00:00:00Z", "updated": "2024-01-02T00:00:00Z", "code": code})
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn content_edit_patches_full_body_with_replacement() {
    // CRLF in the fetched body is normalized before the anchor is matched and the body sent.
    let server = content_server("a\r\nb\r\n", "TEST").await;
    Mock::given(method("PATCH"))
        .and(path(format!("/api/v2/documents/{ID}/content")))
        .and(body_string("content=a%0Ac%0A"))
        .respond_with(ResponseTemplate::new(200).set_body_json(write_response(None)))
        .expect(1)
        .mount(&server)
        .await;
    let edited = bridge::edit_document_content_bridge(
        &client(&server),
        edit_request("b", "c", None),
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
    assert_eq!(edited.replacements, 1);
    assert_eq!(edited.result.document_id, ID);
    assert_eq!(edited.result.code, None);
    assert_eq!(edited.result.updated, "2024-01-02T00:00:00+00:00");
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn content_edit_replace_all_and_no_change_passthrough() {
    let server = content_server("x\nx\n", "TEST").await;
    Mock::given(method("PATCH"))
        .and(path(format!("/api/v2/documents/{ID}/content")))
        .and(body_string("content=y%0Ay%0A"))
        .respond_with(ResponseTemplate::new(200).set_body_json(write_response(Some("NO_CHANGE"))))
        .expect(1)
        .mount(&server)
        .await;
    let edited = bridge::edit_document_content_bridge(
        &client(&server),
        edit_request("x", "y", Some(true)),
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
    assert_eq!(edited.replacements, 2);
    assert_eq!(edited.result.code.as_deref(), Some("NO_CHANGE"));
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn content_edit_rejects_ambiguous_missing_or_identical_anchor_without_writing() {
    for (old, new) in [("a", "z"), ("missing", "z"), ("b", "b"), ("", "z")] {
        let server = content_server("a\nb\na\n", "TEST").await;
        Mock::given(method("PATCH"))
            .and(path(format!("/api/v2/documents/{ID}/content")))
            .respond_with(ResponseTemplate::new(200).set_body_json(write_response(None)))
            .expect(0)
            .mount(&server)
            .await;
        let result = bridge::edit_document_content_bridge(
            &client(&server),
            edit_request(old, new, None),
            &access(Some(vec!["TEST"])),
        )
        .await;
        assert!(
            matches!(result, Err(crate::error::Error::Parameter(_))),
            "{old:?} -> {new:?}"
        );
    }
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn content_edit_propagates_conflict() {
    let server = content_server("a\nb\n", "TEST").await;
    Mock::given(method("PATCH"))
        .and(path(format!("/api/v2/documents/{ID}/content")))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({"errors":[
            {"message":"Document changed","code":7,"moreInfo":"DOCUMENT_CHANGED"}]})))
        .expect(1)
        .mount(&server)
        .await;
    let result = bridge::edit_document_content_bridge(
        &client(&server),
        edit_request("b", "c", None),
        &access(Some(vec!["TEST"])),
    )
    .await;
    assert!(matches!(
        result,
        Err(crate::error::Error::Api(
            backlog_api_client::ApiError::HttpStatus { status: 409, .. }
        ))
    ));
}

#[tokio::test]
async fn list_without_restrictions_preserves_requested_scope() {
    for input in [json!({}), json!({"project_ids":[1,2]})] {
        let server = MockServer::start().await;
        Mock::given(path("/api/v2/documents"))
            .and(query_param("offset", "0"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!([document(1), document(2)])),
            )
            .expect(1)
            .mount(&server)
            .await;
        bridge::list_documents_bridge(
            &client(&server),
            serde_json::from_value(input.clone()).unwrap(),
            &access(None),
        )
        .await
        .unwrap();
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            requests.len(),
            1,
            "Unrestricted lists must not fetch projects"
        );
        let ids: Vec<_> = requests[0]
            .url
            .query_pairs()
            .filter(|(key, _)| key == "projectId[]")
            .map(|(_, value)| value.parse::<u32>().unwrap())
            .collect();
        assert_eq!(
            ids,
            if input.get("project_ids").is_some() {
                vec![1, 2]
            } else {
                vec![]
            }
        );
    }
}

#[tokio::test]
async fn list_omitted_projects_are_scoped_to_allowed_keys() {
    let server = MockServer::start().await;
    project_response(&server, "TEST", 1, "TEST").await;
    project_response(&server, "SECOND", 2, "SECOND").await;
    Mock::given(path("/api/v2/documents"))
        .and(query_param("projectId[]", "1"))
        .and(query_param("projectId[]", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            document(1),
            document(1),
            document(2),
            document(2)
        ])))
        .expect(2)
        .mount(&server)
        .await;
    let access = access(Some(vec!["TEST", "TEST", "SECOND", "TEST"]));
    for _ in 0..2 {
        let result = bridge::list_documents_bridge(
            &client(&server),
            serde_json::from_value(json!({})).unwrap(),
            &access,
        )
        .await
        .unwrap();
        assert_eq!(
            result
                .iter()
                .map(|doc| doc.project_id.value())
                .collect::<Vec<_>>(),
            vec![1, 1, 2, 2]
        );
    }
    let requests = server.received_requests().await.unwrap();
    for request in requests
        .iter()
        .filter(|req| req.url.path() == "/api/v2/documents")
    {
        let ids: Vec<_> = request
            .url
            .query_pairs()
            .filter(|(key, _)| key == "projectId[]")
            .map(|(_, value)| value.into_owned())
            .collect();
        assert_eq!(ids, ["1", "2"]);
    }
}

#[tokio::test]
async fn project_scope_resolves_unique_keys_concurrently_with_a_limit() {
    use std::{collections::HashSet, time::Duration};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
        sync::{Semaphore, mpsc},
        task::JoinSet,
        time::timeout,
    };

    // Hold every response until eight distinct lookups arrive. This rejects both
    // serial resolution and unbounded fan-out without a wall-clock speed assertion.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = BacklogApiClient::new(&format!("http://{}", listener.local_addr().unwrap()))
        .unwrap()
        .with_api_key("dummy");
    let gate = Arc::new(Semaphore::new(0));
    let server_gate = gate.clone();
    let (sent, mut received) = mpsc::unbounded_channel();
    let mut server_tasks = JoinSet::new();
    server_tasks.spawn(async move {
        let mut connections = JoinSet::new();
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let gate = server_gate.clone();
            let sent = sent.clone();
            connections.spawn(async move {
                let mut request = Vec::new();
                let mut buf = [0; 1024];
                while !request.windows(4).any(|end| end == b"\r\n\r\n") {
                    let size = socket.read(&mut buf).await.unwrap();
                    assert!(size > 0);
                    request.extend_from_slice(&buf[..size]);
                }
                let text = std::str::from_utf8(&request).unwrap();
                let path = text.split_whitespace().nth(1).unwrap().split('?').next().unwrap();
                let key = path.strip_prefix("/api/v2/projects/").unwrap();
                let id = key.strip_prefix("TEST_").unwrap().parse::<u32>().unwrap();
                sent.send(id).unwrap();
                let _permit = gate.acquire().await.unwrap();
                let body = project(id, key).to_string();
                let response = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                socket.write_all(response.as_bytes()).await.unwrap();
            });
        }
    });
    let keys: Vec<_> = (1..=17)
        .flat_map(|id| [format!("TEST_{id}"), format!("TEST_{id}")])
        .collect();
    let access = access(Some(keys.iter().map(String::as_str).collect()));
    let (result, first_batch) = timeout(Duration::from_secs(10), async {
        tokio::join!(access.scope_document_projects(None, &client), async {
            let mut ids = HashSet::new();
            for _ in 0..8 {
                assert!(
                    ids.insert(received.recv().await.unwrap()),
                    "Duplicate lookup"
                );
            }
            assert!(
                timeout(Duration::from_millis(100), received.recv())
                    .await
                    .is_err(),
                "More than eight lookups in flight"
            );
            gate.add_permits(17);
            ids
        })
    })
    .await
    .expect("Lookups did not run concurrently or failed to complete");
    assert_eq!(
        result
            .unwrap()
            .unwrap()
            .iter()
            .map(|id| id.value())
            .collect::<Vec<_>>(),
        (1..=17).collect::<Vec<_>>()
    );
    let mut all_ids = first_batch;
    while let Ok(id) = received.try_recv() {
        assert!(all_ids.insert(id), "Duplicate lookup");
    }
    assert_eq!(all_ids.len(), 17);
    server_tasks.abort_all();
    while server_tasks.join_next().await.is_some() {}
}

#[tokio::test]
async fn list_explicit_allowed_project_is_checked_before_query() {
    let server = MockServer::start().await;
    project_response(&server, "1", 1, "TEST").await;
    Mock::given(path("/api/v2/documents"))
        .and(query_param("projectId[]", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([document(1)])))
        .expect(1)
        .mount(&server)
        .await;
    bridge::list_documents_bridge(
        &client(&server),
        serde_json::from_value(json!({"project_ids":[1]})).unwrap(),
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn list_rejects_mixed_projects_without_querying_documents() {
    let server = MockServer::start().await;
    project_response(&server, "1", 1, "TEST").await;
    project_response(&server, "2", 2, "OTHER").await;
    Mock::given(path("/api/v2/documents"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    let result = bridge::list_documents_bridge(
        &client(&server),
        serde_json::from_value(json!({"project_ids":[1,2]})).unwrap(),
        &access(Some(vec!["TEST"])),
    )
    .await;
    assert!(result.is_err());
}

#[tokio::test]
async fn list_never_falls_back_to_unrestricted_search() {
    for keys in [vec!["MISSING"], vec!["TEST", "MISSING"], vec![]] {
        let server = MockServer::start().await;
        if keys.contains(&"TEST") {
            project_response(&server, "TEST", 1, "TEST").await;
        }
        Mock::given(path("/api/v2/documents"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;
        let result = bridge::list_documents_bridge(
            &client(&server),
            serde_json::from_value(json!({})).unwrap(),
            &access(Some(keys)),
        )
        .await;
        assert!(result.is_err());
    }
}

#[tokio::test]
async fn list_rejects_unexpected_forbidden_documents_after_one_query() {
    let server = MockServer::start().await;
    project_response(&server, "TEST", 1, "TEST").await;
    project_response(&server, "2", 2, "OTHER").await;
    Mock::given(path("/api/v2/documents"))
        .and(query_param("projectId[]", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            document(1),
            document(1),
            document(2)
        ])))
        .expect(1)
        .mount(&server)
        .await;
    assert!(
        bridge::list_documents_bridge(
            &client(&server),
            serde_json::from_value(json!({})).unwrap(),
            &access(Some(vec!["TEST"]))
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn invalid_list_and_count_inputs_are_invalid_params_without_http() {
    let server = MockServer::start().await;
    for input in [
        json!({"project_ids":[]}),
        json!({"count":0}),
        json!({"count":101}),
    ] {
        let err = bridge::list_documents_bridge(
            &client(&server),
            serde_json::from_value(input).unwrap(),
            &access(Some(vec!["TEST"])),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, crate::error::Error::Parameter(_)));
    }
    let err = bridge::get_document_count_bridge(
        &client(&server),
        GetDocumentCountRequest {
            project_id_or_key: " ".into(),
        },
        &access(None),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, crate::error::Error::Parameter(_)));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn count_checks_key_and_numeric_id_before_calling_api() {
    for (input, allowed) in [("TEST", true), ("OTHER", false), ("1", true), ("2", false)] {
        let server = MockServer::start().await;
        if let Ok(id) = input.parse::<u32>() {
            project_response(&server, input, id, if allowed { "TEST" } else { "OTHER" }).await;
        }
        Mock::given(path("/api/v2/documents/count"))
            .and(query_param("projectIdOrKey", input))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"count":11})))
            .expect(if allowed { 1 } else { 0 })
            .mount(&server)
            .await;
        let result = bridge::get_document_count_bridge(
            &client(&server),
            GetDocumentCountRequest {
                project_id_or_key: input.into(),
            },
            &access(Some(vec!["TEST"])),
        )
        .await;
        assert_eq!(result.is_ok(), allowed);
    }
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn tags_skip_document_fetch_when_access_control_is_disabled() {
    for remove in [false, true] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/api/v2/documents/{ID}")))
            .respond_with(ResponseTemplate::new(404))
            .expect(0)
            .mount(&server)
            .await;
        Mock::given(method(if remove { "DELETE" } else { "POST" }))
            .and(path(format!("/api/v2/documents/{ID}/tags")))
            .respond_with(if remove {
                ResponseTemplate::new(204)
            } else {
                ResponseTemplate::new(200).set_body_json(json!([{"id":11,"name":"tag"}]))
            })
            .expect(1)
            .mount(&server)
            .await;
        let req = DocumentTagsRequest {
            document_id: ID.into(),
            tag_names: vec!["tag".into()],
        };
        if remove {
            bridge::remove_document_tag_bridge(&client(&server), req, &access(None))
                .await
                .unwrap();
        } else {
            bridge::add_document_tag_bridge(&client(&server), req, &access(None))
                .await
                .unwrap();
        }
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn tags_validate_input_before_getting_document() {
    let server = MockServer::start().await;
    for (id, names) in [("invalid", vec!["tag"]), (ID, vec![]), (ID, vec![" "])] {
        for remove in [false, true] {
            let req = DocumentTagsRequest {
                document_id: id.into(),
                tag_names: names.iter().map(|v| (*v).into()).collect(),
            };
            let result = if remove {
                bridge::remove_document_tag_bridge(&client(&server), req, &access(None)).await
            } else {
                bridge::add_document_tag_bridge(&client(&server), req, &access(None))
                    .await
                    .map(|_| ())
            };
            assert!(matches!(result, Err(crate::error::Error::Parameter(_))));
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn tags_require_successful_detail_and_access_check_before_mutation() {
    for remove in [false, true] {
        for (detail_status, allowed) in [(200, true), (200, false), (404, false)] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path(format!("/api/v2/documents/{ID}")))
                .respond_with(ResponseTemplate::new(detail_status).set_body_json(document(1)))
                .expect(1)
                .mount(&server)
                .await;
            if detail_status == 200 {
                project_response(&server, "1", 1, if allowed { "TEST" } else { "OTHER" }).await;
            }
            Mock::given(method(if remove { "DELETE" } else { "POST" }))
                .and(path(format!("/api/v2/documents/{ID}/tags")))
                .respond_with(if remove {
                    ResponseTemplate::new(204)
                } else {
                    ResponseTemplate::new(200).set_body_json(json!([{"id":11,"name":"tag"}]))
                })
                .expect(if allowed { 1 } else { 0 })
                .mount(&server)
                .await;
            let req = DocumentTagsRequest {
                document_id: format!(" {ID} "),
                tag_names: vec!["tag".into()],
            };
            let result = if remove {
                bridge::remove_document_tag_bridge(
                    &client(&server),
                    req,
                    &access(Some(vec!["TEST"])),
                )
                .await
            } else {
                bridge::add_document_tag_bridge(&client(&server), req, &access(Some(vec!["TEST"])))
                    .await
                    .map(|_| ())
            };
            assert_eq!(result.is_ok(), allowed);
        }
    }
}

/// Serves `/api/v2/documents` with one project-1 document per given body.
async fn list_json(bodies: &[&str], keyword: Option<&str>) -> Value {
    let server = MockServer::start().await;
    let documents: Vec<_> = bodies
        .iter()
        .map(|plain| {
            let mut doc = document(1);
            doc["plain"] = json!(plain);
            doc
        })
        .collect();
    Mock::given(path("/api/v2/documents"))
        .respond_with(ResponseTemplate::new(200).set_body_json(documents))
        .expect(1)
        .mount(&server)
        .await;
    let result = bridge::list_documents_bridge(
        &client(&server),
        serde_json::from_value(json!({ "keyword": keyword })).unwrap(),
        &access(None),
    )
    .await
    .unwrap();
    serde_json::to_value(result).unwrap()
}

#[tokio::test]
async fn list_with_keyword_returns_matching_lines_instead_of_body() {
    let crlf = "intro\r\nother\r\nfirst BETA\r\nnone\r\nAlpha again\r\n";
    let many = (1..=8)
        .map(|n| format!("beta {n}"))
        .collect::<Vec<_>>()
        .join("\n");
    let json = list_json(&[crlf, &many], Some(" alpha  beta ")).await;
    for doc in json.as_array().unwrap() {
        assert!(doc.get("plain").is_none());
        assert!(doc.get("json").is_none());
        assert!(doc.get("attachments").is_none());
        assert_eq!(doc["title"], "設計");
    }
    assert_eq!(json[0]["matches"], "3\tfirst BETA\n5\tAlpha again\n");
    assert_eq!(
        json[1]["matches"],
        "1\tbeta 1\n2\tbeta 2\n3\tbeta 3\n4\tbeta 4\n5\tbeta 5\n"
    );
}

#[tokio::test]
async fn list_keyword_matching_only_title_returns_empty_matches() {
    let json = list_json(&["Document text"], Some("設計")).await;
    assert_eq!(json[0]["matches"], "");
}

#[tokio::test]
async fn list_without_keyword_omits_body_and_matches() {
    for keyword in [None, Some("   ")] {
        let json = list_json(&["Document text"], keyword).await;
        assert!(json[0].get("plain").is_none());
        assert!(json[0].get("matches").is_none());
    }
}

#[tokio::test]
async fn details_get_omits_prosemirror_json() {
    let server = content_server("# Title\nbody", "TEST").await;
    let detail = bridge::get_document_details(
        &client(&server),
        GetDocumentDetailsRequest {
            document_id: ID.into(),
        },
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
    let value = serde_json::to_value(detail).unwrap();
    assert!(value.get("json").is_none());
    assert_eq!(value["plain"], "# Title\nbody");
    assert_eq!(value["createdUser"]["id"], 1);
    assert_eq!(value["tags"], json!([{"id": 11, "name": "要確認"}]));
    assert!(value.get("attachments").is_none());
    assert_eq!(value["updated"], "2026-01-01T00:00:00+00:00");
}

#[tokio::test]
async fn comment_list_omits_prosemirror_content() {
    let server = content_server("body", "TEST").await;
    let user = json!({"id": 1, "userId": "test", "name": "Test", "roleType": 1, "lang": "ja",
        "mailAddress": "test@example.com", "lastLoginTime": null});
    let reply = json!({"id": "r1", "documentId": ID, "commentId": "c1",
        "content": "{\"type\":\"doc\"}", "plain": "reply", "createdUserId": 1,
        "created": "2026-01-02T00:00:00Z", "updatedUserId": 1, "updated": "2026-01-02T00:00:00Z",
        "createdUser": user});
    let comment = json!({"id": "c1", "documentId": ID, "statusId": 1,
        "content": "{\"type\":\"doc\"}", "plain": "hello", "commentType": "comment",
        "createdUserId": 1, "created": "2026-01-01T00:00:00Z", "updatedUserId": 1,
        "updated": "2026-01-01T00:00:00Z", "createdUser": user, "replies": [reply]});
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/documents/{ID}/comments")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([comment])))
        .expect(1)
        .mount(&server)
        .await;
    let comments = bridge::get_document_comments_bridge(
        &client(&server),
        GetDocumentCommentsRequest {
            document_id: ID.into(),
        },
        &access(Some(vec!["TEST"])),
    )
    .await
    .unwrap();
    let value = serde_json::to_value(comments).unwrap();
    assert_eq!(value[0]["plain"], "hello");
    assert!(value[0].get("content").is_none());
    assert_eq!(value[0]["createdUser"]["name"], "Test");
    assert_eq!(value[0]["replies"][0]["plain"], "reply");
    assert!(value[0]["replies"][0].get("content").is_none());
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn add_and_update_return_slim_write_result() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/documents/{ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(document(1)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/projects/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(project(1, "TEST")))
        .mount(&server)
        .await;
    let mut echoed = write_response(None);
    echoed["json"] = json!({"type": "doc"});
    echoed["plain"] = json!("echoed body");
    Mock::given(method("POST"))
        .and(path("/api/v2/documents"))
        .respond_with(ResponseTemplate::new(200).set_body_json(echoed.clone()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/api/v2/documents/{ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(echoed))
        .expect(1)
        .mount(&server)
        .await;
    let access = access(Some(vec!["TEST"]));
    let expected =
        json!({"document_id": ID, "title": "Doc", "updated": "2024-01-02T00:00:00+00:00"});

    let added = bridge::add_document_bridge(
        &client(&server),
        AddDocumentRequest {
            project_id: 1,
            title: Some("Doc".into()),
            content: Some("echoed body".into()),
            emoji: None,
            parent_id: None,
            add_last: None,
        },
        &access,
    )
    .await
    .unwrap();
    assert_eq!(serde_json::to_value(added).unwrap(), expected);

    let updated = bridge::update_document_bridge(
        &client(&server),
        UpdateDocumentRequest {
            document_id: ID.into(),
            title: Some("Doc".into()),
            emoji: None,
        },
        &access,
    )
    .await
    .unwrap();
    assert_eq!(serde_json::to_value(updated).unwrap(), expected);
}

#[cfg(feature = "document_writable")]
fn attachment_record(name: &str) -> Value {
    let user = json!({"id": 1, "userId": "test", "name": "Test", "roleType": 1, "lang": "ja",
        "mailAddress": "test@example.com", "lastLoginTime": null});
    json!({"id":586,"name":name,"size":3,"createdUser":user,"created":"2026-10-30T01:00:00Z"})
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn attachment_add_returns_image_markdown_under_the_document_project() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/documents/{ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(document(1)))
        .expect(1)
        .mount(&server)
        .await;
    project_response(&server, "1", 1, "PRJ").await;
    Mock::given(method("POST"))
        .and(path(format!("/api/v2/documents/{ID}/attachments")))
        .respond_with(ResponseTemplate::new(200).set_body_json(attachment_record("a]b\\c.png")))
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a]b\\c.png");
    std::fs::write(&file, b"png").unwrap();

    let added = bridge::add_document_attachment_bridge(
        &client(&server),
        AddDocumentAttachmentRequest {
            document_id: format!(" {ID} "),
            file_path: file.to_string_lossy().into_owned(),
        },
        &access(None),
        &[dir.path().canonicalize().unwrap()],
    )
    .await
    .unwrap();

    let url = format!("/document/backend/PRJ/{ID}/file/586");
    assert_eq!(
        serde_json::to_value(&added).unwrap(),
        json!({"attachment_id":586,"name":"a]b\\c.png","size":3,"url":url,
            "markdown":format!("![a\\]b\\\\c.png]({url})")})
    );
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn attachment_add_uploads_only_after_detail_and_access_check_succeed() {
    for (detail_status, allowed) in [(200, true), (200, false), (404, false)] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/api/v2/documents/{ID}")))
            .respond_with(ResponseTemplate::new(detail_status).set_body_json(document(1)))
            .expect(1)
            .mount(&server)
            .await;
        if detail_status == 200 {
            project_response(&server, "1", 1, if allowed { "TEST" } else { "OTHER" }).await;
        }
        Mock::given(method("POST"))
            .and(path(format!("/api/v2/documents/{ID}/attachments")))
            .respond_with(ResponseTemplate::new(200).set_body_json(attachment_record("f.txt")))
            .expect(if allowed { 1 } else { 0 })
            .mount(&server)
            .await;
        let file = tempfile::NamedTempFile::new().unwrap();

        let result = bridge::add_document_attachment_bridge(
            &client(&server),
            AddDocumentAttachmentRequest {
                document_id: ID.into(),
                file_path: file.path().to_string_lossy().into_owned(),
            },
            &access(Some(vec!["TEST"])),
            &[file.path().parent().unwrap().canonicalize().unwrap()],
        )
        .await;

        assert_eq!(result.is_ok(), allowed);
    }
}

#[cfg(feature = "document_writable")]
#[tokio::test]
async fn attachment_add_rejects_unusable_input_before_any_request() {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let allowed = dir.path().join("allowed");
    std::fs::create_dir(&allowed).unwrap();
    let allowed_dirs = [allowed.canonicalize().unwrap()];
    let file = allowed.join("f.txt");
    std::fs::write(&file, b"x").unwrap();
    let outside = dir.path().join("secret.txt");
    std::fs::write(&outside, b"x").unwrap();
    let link = allowed.join("link.txt");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    let oversized = allowed.join("big.bin");
    std::fs::File::create(&oversized)
        .unwrap()
        .set_len(50 * 1024 * 1024 + 1)
        .unwrap();
    let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let cases: [(&str, String, &[std::path::PathBuf]); 9] = [
        ("invalid", path(&file), &allowed_dirs),
        (ID, path(&file), &[]),
        (ID, "relative/f.txt".into(), &allowed_dirs),
        (ID, path(&allowed.join("absent.txt")), &allowed_dirs),
        (ID, path(&allowed), &allowed_dirs),
        (ID, path(&outside), &allowed_dirs),
        (ID, path(&link), &allowed_dirs),
        (ID, path(&oversized), &allowed_dirs),
        // Not trimmed: "f.txt " is absent even though "f.txt" exists.
        (ID, format!("{} ", path(&file)), &allowed_dirs),
    ];
    for (document_id, file_path, upload_dirs) in cases {
        let result = bridge::add_document_attachment_bridge(
            &client(&server),
            AddDocumentAttachmentRequest {
                document_id: document_id.into(),
                file_path: file_path.clone(),
            },
            &access(None),
            upload_dirs,
        )
        .await;
        assert!(
            matches!(result, Err(crate::error::Error::Parameter(_))),
            "{file_path}: {result:?}"
        );
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
