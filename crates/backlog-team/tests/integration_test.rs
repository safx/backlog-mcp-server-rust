//! These live tests require an administrator account and a team with a downloadable icon.
//! Set `BACKLOG_BASE_URL`, `BACKLOG_API_KEY` and `BACKLOG_TEST_TEAM_ID`, then run
//! `cargo test -p backlog-team --test integration_test -- --ignored --nocapture`.
//! Set `BACKLOG_TEST_OUTPUT_DIR` to save the icon for inspection.

#![cfg(feature = "client")]

use backlog_api_core::Result;
use backlog_client::Client;
use backlog_core::id::TeamId;
use backlog_team::{GetTeamIconParams, GetTeamParams, TeamApi};
use std::{env, path::Path};

fn skip_if_no_env() -> Option<(TeamApi, TeamId)> {
    let (Ok(base_url), Ok(api_key), Ok(team_id)) = (
        env::var("BACKLOG_BASE_URL"),
        env::var("BACKLOG_API_KEY"),
        env::var("BACKLOG_TEST_TEAM_ID"),
    ) else {
        eprintln!("Skipping live team test. Set BACKLOG_BASE_URL, BACKLOG_API_KEY and BACKLOG_TEST_TEAM_ID.");
        return None;
    };
    let client = Client::new(&base_url)
        .expect("invalid Backlog URL")
        .with_api_key(api_key);
    Some((
        TeamApi::new(client),
        team_id.parse().expect("invalid team ID"),
    ))
}

#[tokio::test]
#[ignore = "requires a live Backlog space and administrator credentials"]
async fn test_get_team_integration() -> Result<()> {
    let Some((api, team_id)) = skip_if_no_env() else {
        return Ok(());
    };
    let team = api.get_team(GetTeamParams { team_id }).await?;
    assert_eq!(team.id, team_id);
    assert!(!team.name.is_empty());
    Ok(())
}

#[tokio::test]
#[ignore = "requires a live Backlog space and a team with an icon"]
async fn test_get_team_icon_integration() -> Result<()> {
    let Some((api, team_id)) = skip_if_no_env() else {
        return Ok(());
    };
    let icon = api.get_team_icon(GetTeamIconParams { team_id }).await?;
    assert!(!icon.filename.is_empty());
    assert!(!icon.content_type.is_empty());
    assert!(!icon.bytes.is_empty());

    if let Some(dir) = env::var_os("BACKLOG_TEST_OUTPUT_DIR") {
        let filename = Path::new(&icon.filename)
            .file_name()
            .expect("invalid icon filename");
        let path = Path::new(&dir).join(filename);
        match std::fs::write(&path, &icon.bytes) {
            Ok(()) => println!("Icon saved to {}", path.display()),
            Err(error) => eprintln!("Failed to save icon to file, {error}"),
        }
    }
    Ok(())
}
