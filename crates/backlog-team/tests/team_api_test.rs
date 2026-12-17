#![cfg(feature = "client")]

mod common;

use backlog_api_core::{Error, Result};
use backlog_core::id::TeamId;
use backlog_team::api::{GetTeamIconParams, GetTeamParams, ListTeamsOrder, ListTeamsParams};
use common::setup_team_api;
use pretty_assertions::assert_eq;
use serde_json::{json, Value};
use wiremock::{
    matchers::{method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

fn member(id: u32, name: &str, role: u8) -> Value {
    json!({
        "id": id,
        "userId": id.to_string(),
        "roleType": role,
        "lang": "ja",
        "name": name,
        "mailAddress": format!("{name}@example.com"),
        "nulabAccount": {
            "nulabId": format!("account-{id}"),
            "name": name,
            "uniqueId": format!("{name}-unique")
        },
        "keyword": name
    })
}

fn team(id: u32, name: &str, members: Vec<Value>) -> Value {
    json!({
        "id": id,
        "name": name,
        "members": members,
        "createdUser": member(1, "admin", 1),
        "created": "2024-01-01T00:00:00Z",
        "updatedUser": member(2, "user1", 2),
        "updated": "2024-01-02T00:00:00Z"
    })
}

#[tokio::test]
async fn test_get_team_success() -> Result<()> {
    let (server, api) = setup_team_api().await;
    let members = vec![member(1, "admin", 1), member(2, "user1", 2)];
    Mock::given(method("GET"))
        .and(path("/api/v2/teams/123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(team(
            123,
            "Marketing Team",
            members,
        )))
        .expect(1)
        .mount(&server)
        .await;

    let team_id = TeamId::new(123);
    let result = api.get_team(GetTeamParams { team_id }).await?;
    assert_eq!(result.id, team_id);
    assert_eq!(result.name, "Marketing Team");
    assert_eq!(result.members.len(), 2);
    assert_eq!(result.members[0].name, "admin");
    assert_eq!(result.members[1].name, "user1");
    assert_eq!(
        result.members[0].extra["nulabAccount"]["nulabId"],
        "account-1"
    );
    assert_eq!(result.members[1].extra["keyword"], "user1");
    assert_eq!(
        result.created_user.as_ref().map(|u| u.name.as_str()),
        Some("admin")
    );
    assert_eq!(
        result.updated_user.as_ref().map(|u| u.name.as_str()),
        Some("user1")
    );
    Ok(())
}

#[tokio::test]
async fn test_get_team_without_creator_and_updater() -> Result<()> {
    let (server, api) = setup_team_api().await;
    let mut body = team(124, "Synced Team", vec![]);
    body["displayOrder"] = Value::Null;
    body["createdUser"] = Value::Null;
    body["updatedUser"] = Value::Null;
    Mock::given(method("GET"))
        .and(path("/api/v2/teams/124"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;

    let result = api
        .get_team(GetTeamParams {
            team_id: TeamId::new(124),
        })
        .await?;
    assert_eq!(result.name, "Synced Team");
    assert_eq!(result.created_user, None);
    assert_eq!(result.updated_user, None);
    Ok(())
}

#[tokio::test]
async fn test_list_teams_success() -> Result<()> {
    let (server, api) = setup_team_api().await;
    let mut engineering = team(1, "Engineering Team", vec![member(1, "admin", 1)]);
    engineering["displayOrder"] = json!(1);
    let mut marketing = team(2, "Marketing Team", vec![member(2, "user1", 2)]);
    marketing["displayOrder"] = json!(2);
    Mock::given(method("GET"))
        .and(path("/api/v2/teams"))
        .respond_with(ResponseTemplate::new(200).set_body_json([engineering, marketing]))
        .expect(1)
        .mount(&server)
        .await;

    let teams = api.list_teams(ListTeamsParams::default()).await?;
    assert_eq!(teams.len(), 2);
    assert_eq!(teams[0].team.id, TeamId::new(1));
    assert_eq!(teams[0].team.name, "Engineering Team");
    assert_eq!(teams[0].display_order, Some(1));
    assert_eq!(teams[1].team.id, TeamId::new(2));
    assert_eq!(teams[1].team.name, "Marketing Team");
    assert_eq!(teams[1].display_order, Some(2));
    Ok(())
}

#[tokio::test]
async fn test_list_teams_with_params() -> Result<()> {
    let (server, api) = setup_team_api().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/teams"))
        .and(query_param("order", "asc"))
        .and(query_param("offset", "10"))
        .and(query_param("count", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let params = ListTeamsParams {
        order: Some(ListTeamsOrder::Asc),
        offset: Some(10),
        count: Some(50),
    };
    assert!(api.list_teams(params).await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn test_get_team_icon_success() -> Result<()> {
    let (server, api) = setup_team_api().await;
    let icon_data = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xff\xff\xff\x00\x00\x00!";
    Mock::given(method("GET"))
        .and(path("/api/v2/teams/168/icon"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(icon_data.to_vec())
                .insert_header("content-type", "image/gif")
                .insert_header(
                    "content-disposition",
                    r#"attachment; filename="team_168.gif""#,
                ),
        )
        .expect(1)
        .mount(&server)
        .await;

    let icon = api
        .get_team_icon(GetTeamIconParams {
            team_id: TeamId::new(168),
        })
        .await?;
    assert_eq!(icon.bytes.as_ref(), icon_data);
    assert_eq!(icon.content_type, "image/gif");
    assert_eq!(icon.filename, "team_168.gif");
    Ok(())
}

async fn mock_error(server: &MockServer, endpoint: &str, status: u16, code: i64, message: &str) {
    let body = json!({"errors": [{"message": message, "code": code, "moreInfo": ""}]});
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .expect(1)
        .mount(server)
        .await;
}

fn assert_api_error(error: Error, expected_status: u16, code: i64, message: &str) {
    let Error::HttpStatus { status, errors, .. } = error else {
        panic!("expected a Backlog HTTP error, got {error:?}");
    };
    assert_eq!(status, expected_status);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, code);
    assert_eq!(errors[0].message, message);
}

async fn check_get_team_error(id: u32, status: u16, code: i64, message: &str) {
    let (server, api) = setup_team_api().await;
    mock_error(
        &server,
        &format!("/api/v2/teams/{id}"),
        status,
        code,
        message,
    )
    .await;
    let params = GetTeamParams {
        team_id: TeamId::new(id),
    };
    let error = api
        .get_team(params)
        .await
        .expect_err("get_team should fail");
    assert_api_error(error, status, code, message);
}

async fn check_list_teams_error(status: u16, code: i64, message: &str) {
    let (server, api) = setup_team_api().await;
    mock_error(&server, "/api/v2/teams", status, code, message).await;
    let error = api
        .list_teams(ListTeamsParams::default())
        .await
        .expect_err("list_teams should fail");
    assert_api_error(error, status, code, message);
}

async fn check_get_team_icon_error(id: u32, status: u16, code: i64, message: &str) {
    let (server, api) = setup_team_api().await;
    mock_error(
        &server,
        &format!("/api/v2/teams/{id}/icon"),
        status,
        code,
        message,
    )
    .await;
    let params = GetTeamIconParams {
        team_id: TeamId::new(id),
    };
    let error = api
        .get_team_icon(params)
        .await
        .expect_err("get_team_icon should fail");
    assert_api_error(error, status, code, message);
}

#[tokio::test]
async fn test_get_team_not_found() {
    check_get_team_error(999, 404, 3, "No team found.").await;
}

#[tokio::test]
async fn test_get_team_forbidden() {
    check_get_team_error(
        123,
        403,
        11,
        "You do not have permission to view this team.",
    )
    .await;
}

#[tokio::test]
async fn test_list_teams_forbidden() {
    check_list_teams_error(403, 11, "You do not have permission to view teams.").await;
}

#[tokio::test]
async fn test_get_team_icon_not_found() {
    check_get_team_icon_error(999, 404, 3, "No team found.").await;
}

#[tokio::test]
async fn test_get_team_icon_forbidden() {
    check_get_team_icon_error(
        123,
        403,
        11,
        "You do not have permission to access this team.",
    )
    .await;
}

#[tokio::test]
async fn test_get_team_unauthorized() {
    check_get_team_error(123, 401, 1, "Authentication required").await;
}

#[tokio::test]
async fn test_list_teams_unauthorized() {
    check_list_teams_error(401, 1, "Authentication required").await;
}

#[tokio::test]
async fn test_get_team_icon_unauthorized() {
    check_get_team_icon_error(123, 401, 1, "Authentication required").await;
}

#[tokio::test]
async fn test_get_team_server_error() {
    check_get_team_error(123, 500, 0, "Internal server error").await;
}

#[tokio::test]
async fn test_list_teams_server_error() {
    check_list_teams_error(500, 0, "Internal server error").await;
}

#[tokio::test]
async fn test_get_team_icon_server_error() {
    check_get_team_icon_error(123, 500, 0, "Internal server error").await;
}
