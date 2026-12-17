use super::{GetWatchingListParams, GetWatchingListRequest, Order, WatchingSort};
use backlog_api_core::{IntoRequest, Result};
use backlog_core::identifier::{IssueId, UserId};

#[test]
fn test_default_params_form_serialization() {
    let params = GetWatchingListParams::default();
    let form_params: Vec<(String, String)> = (&params).into();
    assert!(form_params.is_empty());
}

#[test]
fn test_full_params_serialization() -> Result<()> {
    let request = GetWatchingListRequest {
        user_id: UserId::from(42),
        params: GetWatchingListParams::builder()
            .order(Order::Desc)
            .sort(WatchingSort::IssueUpdated)
            .count(0)
            .offset(0)
            .resource_already_read(false)
            .issue_ids(vec![IssueId::from(7), IssueId::from(2), IssueId::from(7)])
            .build()?,
    };
    let pairs = Vec::<(String, String)>::from(&request.params);
    assert_eq!(
        serde_json::to_value(pairs)?,
        serde_json::to_value(request.to_query())?
    );
    let http = request.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(
        http.uri().query(),
        Some(concat!(
            "order=desc&sort=issueUpdated&count=0&offset=0&resourceAlreadyRead=false",
            "&issueId%5B%5D=7&issueId%5B%5D=2&issueId%5B%5D=7"
        ))
    );
    Ok(())
}

#[test]
fn test_order_serialization() -> Result<()> {
    for (order, expected) in [(Order::Asc, "asc"), (Order::Desc, "desc")] {
        assert_eq!(order.to_string(), expected);
        assert_eq!(serde_json::to_value(order)?, expected);
    }
    Ok(())
}

#[test]
fn test_watching_sort_serialization() -> Result<()> {
    for (sort, expected) in [
        (WatchingSort::Created, "created"),
        (WatchingSort::Updated, "updated"),
        (WatchingSort::IssueUpdated, "issueUpdated"),
    ] {
        assert_eq!(sort.to_string(), expected);
        assert_eq!(serde_json::to_value(sort)?, expected);
    }
    Ok(())
}

#[test]
fn test_request_path() {
    let request = GetWatchingListRequest {
        user_id: UserId::from(123),
        params: GetWatchingListParams::default(),
    };

    assert_eq!(request.path(), "/api/v2/users/123/watchings");
}

#[test]
fn test_partial_params() -> Result<()> {
    let params = GetWatchingListParams::builder().count(10).build()?;
    let pairs = Vec::<(String, String)>::from(&params);
    assert_eq!(pairs, [("count".to_owned(), "10".to_owned())]);
    Ok(())
}

#[test]
fn empty_issue_ids_omit_the_query() -> Result<()> {
    let request = GetWatchingListRequest {
        user_id: UserId::from(42),
        params: GetWatchingListParams::builder().issue_ids(vec![]).build()?,
    };
    assert!(Vec::<(String, String)>::from(&request.params).is_empty());
    let http = request.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(http.uri().query(), None);
    Ok(())
}
