mod get_team;
mod get_team_icon;
mod list_teams;
#[cfg(feature = "client")]
mod team_api;

pub use get_team::{GetTeamParams, GetTeamResponse};
pub use get_team_icon::GetTeamIconParams;
pub use list_teams::{ListTeamResponse, ListTeamsOrder, ListTeamsParams, ListTeamsResponse};
#[cfg(feature = "client")]
pub use team_api::TeamApi;

const TEAMS_PATH: &str = "/api/v2/teams";
