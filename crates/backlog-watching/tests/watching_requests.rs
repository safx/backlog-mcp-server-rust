use backlog_api_core::IntoRequest;
use backlog_watching::GetWatchingParams;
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
fn get_omits_the_empty_query() {
    let params = GetWatchingParams::new(123);
    assert_eq!(to_value(params.to_query()).unwrap(), json!({}));
    assert_request(&params, "GET", "/api/v2/watchings/123", "");
}

#[cfg(feature = "writable")]
mod writable {
    use super::assert_request;
    use backlog_api_core::IntoRequest;
    use backlog_core::{identifier::IssueId, IssueKey};
    use backlog_watching::{
        AddWatchingParams, DeleteWatchingParams, MarkAsReadParams, UpdateWatchingParams,
    };
    use serde_json::{json, to_value};

    fn assert_form<'a, P: IntoRequest>(params: &'a P, expected: &[(&str, &str)])
    where
        Vec<(String, String)>: From<&'a P>,
    {
        let expected = to_value(expected).unwrap();
        assert_eq!(to_value(Vec::from(params)).unwrap(), expected);
        assert_eq!(to_value(params.to_form()).unwrap(), expected);
    }

    #[test]
    fn add_encodes_the_issue_before_the_optional_note() {
        let path = "/api/v2/watchings";
        let params = AddWatchingParams::new(IssueId::new(456));
        assert_form(&params, &[("issueIdOrKey", "456")]);
        assert_request(&params, "POST", path, "issueIdOrKey=456");

        let blank = params.with_note("");
        assert_form(&blank, &[("issueIdOrKey", "456"), ("note", "")]);
        assert_request(&blank, "POST", path, "issueIdOrKey=456&note=");

        let key = "PROJ-123".parse::<IssueKey>().unwrap();
        let params = AddWatchingParams::new(key).with_note("A + B & 課題");
        assert_form(
            &params,
            &[("issueIdOrKey", "PROJ-123"), ("note", "A + B & 課題")],
        );
        assert_request(
            &params,
            "POST",
            path,
            "issueIdOrKey=PROJ-123&note=A+%2B+B+%26+%E8%AA%B2%E9%A1%8C",
        );
    }

    #[test]
    fn update_distinguishes_omitted_and_empty_notes() {
        let path = "/api/v2/watchings/456";
        let params = UpdateWatchingParams::new(456);
        assert_form(&params, &[]);
        assert_request(&params, "PATCH", path, "");

        let clear = params.with_note("");
        assert_form(&clear, &[("note", "")]);
        assert_request(&clear, "PATCH", path, "note=");

        let replace = clear.with_note("x=y & z");
        assert_form(&replace, &[("note", "x=y & z")]);
        assert_request(&replace, "PATCH", path, "note=x%3Dy+%26+z");
    }

    #[test]
    fn delete_and_mark_as_read_keep_their_empty_parameter_shapes() {
        let delete = DeleteWatchingParams::new(123);
        assert_eq!(to_value(delete.to_query()).unwrap(), json!({}));
        assert!(to_value(delete.to_form()).unwrap().is_null());
        assert_request(&delete, "DELETE", "/api/v2/watchings/123", "");

        let read = MarkAsReadParams::new(123);
        assert!(to_value(read.to_query()).unwrap().is_null());
        assert_eq!(to_value(read.to_form()).unwrap(), json!([]));
        assert_request(&read, "POST", "/api/v2/watchings/123/markAsRead", "");
    }
}
