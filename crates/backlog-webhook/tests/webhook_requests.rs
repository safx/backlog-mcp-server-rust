use backlog_api_core::IntoRequest;
use backlog_core::{ProjectIdOrKey, ProjectKey, id::WebhookId};
use backlog_webhook::{GetWebhookListParams, GetWebhookParams};
use serde_json::{json, to_value};

fn assert_request(params: &impl IntoRequest, method: &str, path: &str, body: &str) {
    let base = "https://example.com/".parse().unwrap();
    let request = params.to_http_request(&base).unwrap();
    assert_eq!(request.method(), method);
    assert_eq!(request.uri().path(), path);
    assert_eq!(request.uri().query(), None);
    assert_eq!(request.body(), body.as_bytes());
    if method == "GET" {
        assert!(!request.headers().contains_key("content-type"));
    } else {
        assert_eq!(
            request.headers()["content-type"],
            "application/x-www-form-urlencoded"
        );
    }
}

#[test]
fn get_requests_preserve_query_shapes_and_project_identifiers() {
    let key = "00123".parse::<ProjectKey>().unwrap();
    let ambiguous = "00123".parse::<ProjectIdOrKey>().unwrap();
    for (project, segment) in [(key.into(), "00123"), (ambiguous, "123")] {
        let list = GetWebhookListParams {
            project_id_or_key: project.clone(),
        };
        let get = GetWebhookParams {
            project_id_or_key: project,
            webhook_id: WebhookId::new(456),
        };
        assert_eq!(to_value(list.to_query()).unwrap(), json!({}));
        assert_eq!(to_value(get.to_query()).unwrap(), json!([]));
        let path = format!("/api/v2/projects/{segment}/webhooks");
        assert_request(&list, "GET", &path, "");
        assert_request(&get, "GET", &format!("{path}/456"), "");
    }
}

#[cfg(feature = "writable")]
mod writable {
    use super::assert_request;
    use backlog_api_core::{Error, IntoRequest};
    use backlog_core::id::{ActivityTypeId, ProjectId, WebhookId};
    use backlog_webhook::{
        AddWebhookParamsBuilder, DeleteWebhookParams, UpdateWebhookParamsBuilder,
    };
    use serde_json::to_value;

    fn assert_form<'a, P: IntoRequest>(
        params: &'a P,
        public_form: Vec<(String, String)>,
        expected: &[(&str, &str)],
    ) where
        Vec<(String, String)>: From<&'a P>,
    {
        assert_eq!(public_form, Vec::from(params));
        let expected = to_value(expected).unwrap();
        assert_eq!(to_value(public_form).unwrap(), expected);
        assert_eq!(to_value(IntoRequest::to_form(params)).unwrap(), expected);
    }

    #[test]
    fn add_preserves_order_repeated_activity_ids_and_false() {
        let params = AddWebhookParamsBuilder::default()
            .project_id_or_key(ProjectId::new(123))
            .name("A + B")
            .hook_url("https://example.com/?a=1&b=2")
            .description("")
            .all_event(false)
            .activity_type_ids(vec![4.into(), 1.into(), 4.into()])
            .build()
            .unwrap();

        assert_form(
            &params,
            params.to_form(),
            &[
                ("name", "A + B"),
                ("hookUrl", "https://example.com/?a=1&b=2"),
                ("description", ""),
                ("allEvent", "false"),
                ("activityTypeId[]", "4"),
                ("activityTypeId[]", "1"),
                ("activityTypeId[]", "4"),
            ],
        );
        assert_request(
            &params,
            "POST",
            "/api/v2/projects/123/webhooks",
            concat!(
                "name=A+%2B+B&hookUrl=https%3A%2F%2Fexample.com%2F%3Fa%3D1%26b%3D2",
                "&description=&allEvent=false&activityTypeId%5B%5D=4",
                "&activityTypeId%5B%5D=1&activityTypeId%5B%5D=4",
            ),
        );
    }

    #[test]
    fn add_omits_unset_fields_and_empty_activity_lists() {
        let mut builder = AddWebhookParamsBuilder::default();
        builder
            .project_id_or_key(ProjectId::new(123))
            .name("n")
            .hook_url("url");
        let minimal = builder.build().unwrap();
        let empty = builder.activity_type_ids(Vec::new()).build().unwrap();
        for params in [minimal, empty] {
            assert_form(
                &params,
                params.to_form(),
                &[("name", "n"), ("hookUrl", "url")],
            );
            assert_request(
                &params,
                "POST",
                "/api/v2/projects/123/webhooks",
                "name=n&hookUrl=url",
            );
        }
    }

    #[test]
    fn update_preserves_its_own_field_order_and_all_event_with_ids() {
        let params = UpdateWebhookParamsBuilder::default()
            .project_id_or_key("TEST".parse().unwrap())
            .webhook_id(WebhookId::new(123))
            .name("Updated")
            .description("A & B")
            .hook_url("https://example.com")
            .all_event(true)
            .activity_type_ids(vec![ActivityTypeId::new(2), ActivityTypeId::new(2)])
            .build()
            .unwrap();
        assert_form(
            &params,
            params.to_form(),
            &[
                ("name", "Updated"),
                ("description", "A & B"),
                ("hookUrl", "https://example.com"),
                ("allEvent", "true"),
                ("activityTypeId[]", "2"),
                ("activityTypeId[]", "2"),
            ],
        );
        assert_request(
            &params,
            "PATCH",
            "/api/v2/projects/TEST/webhooks/123",
            concat!(
                "name=Updated&description=A+%26+B&hookUrl=https%3A%2F%2Fexample.com",
                "&allEvent=true&activityTypeId%5B%5D=2&activityTypeId%5B%5D=2",
            ),
        );
    }

    #[test]
    fn update_distinguishes_omitted_fields_from_empty_strings_and_false() {
        let path = "/api/v2/projects/456/webhooks/789";
        let mut builder = UpdateWebhookParamsBuilder::default();
        builder
            .project_id_or_key(ProjectId::new(456).into())
            .webhook_id(789.into());
        let empty = builder.build().unwrap();
        assert_form(&empty, empty.to_form(), &[]);
        assert_request(&empty, "PATCH", path, "");

        let rename = builder.clone().name("New Name").build().unwrap();
        assert_form(&rename, rename.to_form(), &[("name", "New Name")]);
        assert_request(&rename, "PATCH", path, "name=New+Name");

        let clear = builder
            .description("")
            .all_event(false)
            .activity_type_ids(vec![])
            .build()
            .unwrap();
        assert_form(
            &clear,
            clear.to_form(),
            &[("description", ""), ("allEvent", "false")],
        );
        assert_request(&clear, "PATCH", path, "description=&allEvent=false");
    }

    #[test]
    fn builders_report_missing_fields_as_api_errors() {
        let add = AddWebhookParamsBuilder::default()
            .project_id_or_key(ProjectId::new(1))
            .name("n")
            .build();
        assert!(matches!(add, Err(Error::BuilderFieldMissing { field }) if field == "hook_url"));
        let update = UpdateWebhookParamsBuilder::default()
            .project_id_or_key(ProjectId::new(1).into())
            .build();
        assert!(
            matches!(update, Err(Error::BuilderFieldMissing { field }) if field == "webhook_id")
        );
    }

    #[test]
    fn delete_uses_the_item_path_and_an_empty_body() {
        let params = DeleteWebhookParams::new(ProjectId::new(456), 789);
        assert!(to_value(params.to_form()).unwrap().is_null());
        assert_request(&params, "DELETE", "/api/v2/projects/456/webhooks/789", "");
    }
}
