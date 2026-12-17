use backlog_api_core::{parse_response, IntoDownloadRequest, IntoRequest, Result};
use backlog_core::id::{TeamId, UserId};
use backlog_team::{
    GetTeamIconParams, GetTeamParams, GetTeamResponse, ListTeamsOrder, ListTeamsParams,
    ListTeamsResponse,
};
use serde_json::{json, to_value};

#[test]
fn team_id_is_only_in_the_request_path() -> Result<()> {
    let base = "https://example.com".parse()?;
    let team_id = TeamId::new(123);
    let params = GetTeamParams { team_id };
    assert_eq!(to_value(&params)?, json!({"team_id": 123}));
    let team = params.to_http_request(&base)?;
    let icon = GetTeamIconParams { team_id }.to_http_request(&base)?;

    for (request, path) in [
        (team, "/api/v2/teams/123"),
        (icon, "/api/v2/teams/123/icon"),
    ] {
        assert_eq!(request.method(), "GET");
        assert_eq!(request.uri().path(), path);
        assert_eq!(request.uri().query(), None);
        assert!(request.body().is_empty());
    }
    Ok(())
}

#[test]
fn listing_omits_unset_filters_and_preserves_explicit_values() -> Result<()> {
    let base = "https://example.com".parse()?;
    let params = ListTeamsParams::default();
    assert_eq!(to_value(params.to_query())?, json!({}));
    let request = params.to_http_request(&base)?;
    assert_eq!(request.method(), "GET");
    assert_eq!(request.uri().path(), "/api/v2/teams");
    assert_eq!(request.uri().query(), None);

    let params = ListTeamsParams {
        order: Some(ListTeamsOrder::Desc),
        offset: Some(0),
        count: Some(101),
    };
    assert_eq!(
        to_value(params.to_query())?,
        json!({"order": "desc", "offset": 0, "count": 101})
    );
    let request = params.to_http_request(&base)?;
    assert_eq!(request.uri().query(), Some("order=desc&offset=0&count=101"));
    Ok(())
}

#[test]
fn list_keeps_display_order_and_member_extras_at_their_original_levels() -> Result<()> {
    let body = json!([{
        "id": 7,
        "name": "Support",
        "displayOrder": 0,
        "members": [{
            "id": 3,
            "userId": null,
            "name": "Alex",
            "roleType": 2,
            "lang": "ja",
            "mailAddress": "alex@example.com",
            "lastLoginTime": "2024-01-01T08:15:00Z",
            "nulabAccount": {"nulabId": "abc"},
            "keyword": null
        }],
        "createdUser": null,
        "created": "2023-12-01T12:00:00Z",
        "updatedUser": null,
        "updated": "2024-01-02T00:00:00Z"
    }]);
    let teams: ListTeamsResponse = parse_response(200, &serde_json::to_vec(&body)?)?;
    let entry = &teams[0];
    assert_eq!(entry.team.id, TeamId::new(7));
    assert_eq!(entry.display_order, Some(0));
    let member = &entry.team.members[0];
    assert_eq!(member.id, UserId::new(3));
    assert_eq!(member.extra["nulabAccount"]["nulabId"], "abc");
    assert_eq!(member.extra.get("keyword"), Some(&serde_json::Value::Null));
    assert_eq!(to_value(&teams)?, body);
    Ok(())
}

#[test]
fn missing_or_null_metadata_is_optional() -> Result<()> {
    let team = json!({
        "id": 1, "name": "Synced", "members": [],
        "created": "2024-01-01T00:00:00Z",
        "updated": "2024-01-02T00:00:00Z"
    });
    let detail: GetTeamResponse = serde_json::from_value(team.clone())?;
    assert_eq!(detail.created_user, None);
    assert_eq!(detail.updated_user, None);
    let mut with_nulls = team.clone();
    with_nulls["displayOrder"] = json!(null);
    with_nulls["createdUser"] = json!(null);
    with_nulls["updatedUser"] = json!(null);
    let list: ListTeamsResponse = serde_json::from_value(json!([team, with_nulls]))?;
    assert_eq!(list.len(), 2);
    for entry in list {
        assert_eq!(entry.team, detail);
        assert_eq!(entry.display_order, None);
    }
    Ok(())
}
