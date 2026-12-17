use backlog_api_core::IntoRequest;
use backlog_issue::{
    CommentOrder, CountIssueParams, GetIssueListParams, GetRecentlyViewedIssuesParams,
};

#[test]
fn empty_searches_omit_the_query_string() -> backlog_api_core::Result<()> {
    let base = "https://example.com".parse()?;
    let requests = [
        CountIssueParams::new().to_http_request(&base)?,
        GetIssueListParams::default().to_http_request(&base)?,
        GetRecentlyViewedIssuesParams::builder()
            .build()?
            .to_http_request(&base)?,
    ];
    for request in requests {
        assert_eq!(request.uri().query(), None, "request {}", request.uri());
    }
    Ok(())
}

#[test]
fn comment_order_is_case_insensitive_and_preserves_invalid_input_errors() {
    assert_eq!("aSc".parse(), Ok(CommentOrder::Asc));
    assert_eq!("DESC".parse(), Ok(CommentOrder::Desc));
    assert_eq!(
        " asc".parse::<CommentOrder>(),
        Err(backlog_core::Error::InvalidParameter("CommentOrder".into()))
    );
}

#[cfg(feature = "client")]
#[test]
fn issue_api_debug_omits_client_credentials() -> backlog_api_core::Result<()> {
    use backlog_client::Client;
    use backlog_issue::IssueApi;

    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<IssueApi>();
    let client = Client::new("https://example.com")?
        .with_api_key("test-api-key")
        .with_auth_token("test-auth-token");
    let api = IssueApi::new(client);
    let debug = format!("{api:?}");
    assert!(debug.contains("IssueApi"));
    assert!(!debug.contains("test-api-key"));
    assert!(!debug.contains("test-auth-token"));
    Ok(())
}
